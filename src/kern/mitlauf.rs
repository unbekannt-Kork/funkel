//! Erkennt schon während der Aufnahme: Stücke von gut 20 s, geschnitten an der
//! leisesten Stelle, damit kein Wort zerteilt wird. Nach dem Stopp bleibt nur der
//! Rest — bei langen Aufnahmen der Unterschied zwischen Sekunden und Minuten.
//! Werte aus dem Vorgänger, dort am 04.11.2026 gemessen: 20 s je Stück war
//! schneller und genauer als 15 s und 30 s.
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::kern::aufnahme::RATE;
use crate::kern::erkennung::{sprache_zu_ende, Abschnitt, Erkenner};

const STUECK_S: usize = 20;
const SUCHFENSTER_S: usize = 8;
const TAKT: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Vorab {
    pub abschnitte: Vec<Abschnitt>,
    /// Bis zu diesem Abtastwert ist erkannt
    pub fertig_bis: usize,
    /// Bei „automatisch“: schon während der Aufnahme erkannte Sprache
    pub sprache: Option<String>,
    /// Der Rest ist schon erkannt, weil die Sprache vor dem Stopp zu Ende war
    pub vorab_rest: Option<VorabRest>,
}

/// Erkannter Rest ab `ab` bis `bis` (Abtastwerte, absolut), mit der Sprache, in der erkannt wurde
pub struct VorabRest {
    pub ab: usize,
    pub bis: usize,
    pub sprache: String,
    pub abschnitte: Vec<Abschnitt>,
}

/// Ab so viel Ton wird bei „automatisch“ die Sprache bestimmt (Deutsch oder Englisch);
/// unsicher → mit mehr Ton noch einmal, höchstens so oft, dann Deutsch
const SPRACHE_AB_S: usize = 3;
const SPRACHE_VERSUCHE: usize = 3;

/// Erkannte Sprache übernehmen? Englisch erst ab dem zweiten Versuch (6 s): am
/// 09.12.2026 begann ein deutsches Diktat mitten im Satz, nach 3 s hieß es Englisch,
/// nach 6 und 9 s Deutsch — das ganze Diktat kam als Englisch. Deutsch gilt sofort;
/// bleibt es unsicher, gilt nach dem letzten Versuch Deutsch.
pub fn sprache_uebernehmen(erkannt: Option<&str>, versuch: usize) -> Option<String> {
    match erkannt {
        Some("en") if versuch < 2 => None,
        Some(s) => Some(s.to_string()),
        None if versuch >= SPRACHE_VERSUCHE => Some("de".into()),
        None => None,
    }
}

/// So oft darf dasselbe Stück scheitern, dann hört der Mitlauf auf; nach dem
/// Stopp wird der Rest am Stück erkannt.
pub const FEHLER_HOECHSTENS: usize = 2;

pub struct Mitlauf {
    stopp: Arc<AtomicBool>,
    faden: JoinHandle<Vorab>,
}

/// Abtastwerte ab Index `ab` aus der wachsenden WAV (Kopf 44 Byte)
fn lesen_ab(pfad: &PathBuf, ab: usize) -> Vec<f32> {
    let Ok(mut f) = fs::File::open(pfad) else { return vec![] };
    if f.seek(SeekFrom::Start(44 + 2 * ab as u64)).is_err() {
        return vec![];
    }
    let mut roh = Vec::new();
    let _ = f.read_to_end(&mut roh);
    let (paare, _) = roh.as_chunks::<2>();
    paare.iter().map(|b| i16::from_le_bytes(*b) as f32 / 32768.0).collect()
}

/// Index der leisesten Zehntelsekunde im Bereich `von..bis`
pub fn leiseste_stelle(ton: &[f32], von: usize, bis: usize) -> usize {
    let fenster = RATE as usize / 10;
    (von..bis.saturating_sub(fenster))
        .step_by(fenster / 2)
        .min_by(|&a, &b| {
            let e = |s: usize| ton[s..s + fenster].iter().map(|x| x * x).sum::<f32>();
            e(a).total_cmp(&e(b))
        })
        .map(|s| s + fenster / 2)
        .unwrap_or(bis)
}

impl Mitlauf {
    pub fn starten(pfad: PathBuf, erkenner: Arc<Erkenner>, sprache: String) -> Self {
        let stopp = Arc::new(AtomicBool::new(false));
        let halt = stopp.clone();
        let faden = std::thread::spawn(move || {
            let mut vorab = Vorab::default();
            let mut versuche = 0;
            let mut fehler_in_folge = 0;
            let noetig = (STUECK_S + SUCHFENSTER_S) * RATE as usize;
            while !halt.load(Ordering::SeqCst) {
                std::thread::sleep(TAKT);
                if halt.load(Ordering::SeqCst) || !erkenner.bereit() {
                    continue;
                }
                if sprache == "auto" && vorab.sprache.is_none() {
                    let bisher = lesen_ab(&pfad, 0);
                    if bisher.len() >= SPRACHE_AB_S * (versuche + 1) * RATE as usize {
                        versuche += 1;
                        vorab.sprache = sprache_uebernehmen(erkenner.sprache_erkennen(&bisher).as_deref(), versuche);
                    }
                }
                let sprache = vorab.sprache.as_deref().unwrap_or(&sprache);
                let neu = lesen_ab(&pfad, vorab.fertig_bis);
                if neu.len() < noetig {
                    // Sprache zu Ende, Finger noch unterwegs: den Rest jetzt schon erkennen
                    if let Some(ende) = sprache_zu_ende(&neu, RATE as usize) {
                        let ab = vorab.fertig_bis;
                        let schon = vorab.vorab_rest.as_ref().is_some_and(|v| v.ab == ab && v.sprache == sprache && v.bis.abs_diff(ab + ende) < RATE as usize / 10);
                        if !schon && ende >= RATE as usize / 2 {
                            if let Ok((_, abschnitte)) = erkenner.erkennen(&neu[..ende], sprache, &crate::daten::vorlage(sprache), false) {
                                let versatz = ab as f32 / RATE as f32;
                                let abschnitte = abschnitte.into_iter().map(|a| Abschnitt { von: a.von + versatz, bis: a.bis + versatz, text: a.text }).collect();
                                vorab.vorab_rest = Some(VorabRest { ab, bis: ab + ende, sprache: sprache.to_string(), abschnitte });
                            }
                        }
                    }
                    continue;
                }
                let schnitt = leiseste_stelle(&neu, STUECK_S * RATE as usize, noetig);
                let versatz = vorab.fertig_bis as f32 / RATE as f32;
                match erkenner.erkennen(&neu[..schnitt], sprache, &crate::daten::vorlage(sprache), true) {
                    Ok((_, abschnitte)) => {
                        vorab.abschnitte.extend(abschnitte.into_iter().map(|a| Abschnitt { von: a.von + versatz, bis: a.bis + versatz, text: a.text }));
                        vorab.fertig_bis += schnitt;
                        fehler_in_folge = 0;
                    }
                    // Ein Fehler hier kostet nur Zeit: nach dem Stopp wird der Rest ab `fertig_bis` erkannt.
                    // Scheitert dasselbe Stück wieder, aufhören statt es die ganze Aufnahme lang zu versuchen.
                    Err(e) => {
                        crate::daten::protokoll(&format!("Mitlauf: {e}"));
                        fehler_in_folge += 1;
                        if fehler_in_folge >= FEHLER_HOECHSTENS {
                            crate::daten::protokoll("Mitlauf beendet, der Rest wird nach dem Stopp erkannt");
                            break;
                        }
                    }
                }
            }
            vorab
        });
        Self { stopp, faden }
    }

    /// Hält an; wartet, bis ein laufendes Stück fertig ist.
    pub fn stoppen(self) -> Vorab {
        self.stopp.store(true, Ordering::SeqCst);
        self.faden.join().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn englisch_erst_beim_zweiten_blick() {
        assert_eq!(sprache_uebernehmen(Some("en"), 1), None);
        assert_eq!(sprache_uebernehmen(Some("en"), 2).as_deref(), Some("en"));
        assert_eq!(sprache_uebernehmen(Some("de"), 1).as_deref(), Some("de"));
    }

    #[test]
    fn unsicher_bis_zum_schluss_heisst_deutsch() {
        assert_eq!(sprache_uebernehmen(None, 1), None);
        assert_eq!(sprache_uebernehmen(None, SPRACHE_VERSUCHE).as_deref(), Some("de"));
        assert_eq!(sprache_uebernehmen(Some("en"), SPRACHE_VERSUCHE).as_deref(), Some("en"));
    }

    #[test]
    fn schnitt_liegt_in_der_pause() {
        let r = RATE as usize;
        // 10 s laut, 0,3 s still bei 12,0 s, dann wieder laut
        let mut ton: Vec<f32> = (0..20 * r).map(|i| (i as f32 / 7.0).sin() * 0.5).collect();
        for x in &mut ton[12 * r..12 * r + 3 * r / 10] {
            *x = 0.0;
        }
        let s = leiseste_stelle(&ton, 10 * r, 18 * r);
        assert!(s >= 12 * r && s <= 12 * r + 3 * r / 10, "Schnitt bei {:.2} s", s as f32 / r as f32);
    }

    #[test]
    fn sprache_zu_ende_nur_bei_stille_am_ende() {
        let r = RATE as usize;
        let laut: Vec<f32> = (0..3 * r).map(|i| (i as f32 / 7.0).sin() * 0.5).collect();
        assert_eq!(sprache_zu_ende(&laut, r), None, "es wird noch gesprochen");
        let mut mit_pause = laut.clone();
        mit_pause.extend(std::iter::repeat_n(0.0, r));
        let ende = sprache_zu_ende(&mit_pause, r).expect("Pause erkannt");
        assert!(ende >= 3 * r && ende <= 3 * r + r * 6 / 10, "Ende bei {ende}");
    }

    /// Mit echtem Modell: Sprache, dann 1 s Stille; der Rest muss vor dem Stopp erkannt sein.
    /// `FUNKEL_TESTTON=/tmp/ft/b.wav cargo test --release -- --ignored rest_vorab --nocapture`
    #[test]
    #[ignore]
    fn rest_vorab_ist_beim_stopp_da() {
        let quelle = std::env::var("FUNKEL_TESTTON").expect("FUNKEL_TESTTON setzen");
        let mut ton = crate::kern::ablage::wav_lesen(std::path::Path::new(&quelle)).unwrap();
        let sprech_ende = ton.len();
        ton.extend(std::iter::repeat_n(0.0, RATE as usize * 3 / 2));
        let e = Arc::new(Erkenner::neu());
        e.laden(&crate::kern::modell::pfad()).unwrap();
        let ziel = std::env::temp_dir().join(format!("funkel-vorab-{}.wav", std::process::id()));
        let mut datei = crate::kern::ablage::wav_anlegen(&ziel).unwrap();
        let m = Mitlauf::starten(ziel.clone(), e.clone(), "de".into());
        for stueck in ton.chunks(RATE as usize / 4) {
            crate::kern::ablage::wav_anhaengen(&mut datei, stueck).unwrap();
            std::thread::sleep(Duration::from_millis(250));
        }
        std::thread::sleep(Duration::from_millis(500));
        let t = std::time::Instant::now();
        let vorab = m.stoppen();
        println!("Stopp wartete {:.2} s", t.elapsed().as_secs_f32());
        let v = vorab.vorab_rest.expect("kein Rest vorab erkannt");
        let text: String = v.abschnitte.iter().map(|a| a.text.as_str()).collect::<Vec<_>>().join(" ");
        println!("Sprechen bis {sprech_ende}, vorab bis {}: {text}", v.bis);
        assert!(v.bis + RATE as usize / 2 >= sprech_ende);
        assert!(!text.is_empty());
    }

    /// Lange Aufnahme simulieren: `FUNKEL_LANG=datei.wav cargo test --release -- --ignored mitlauf --nocapture`
    #[test]
    #[ignore]
    fn mitlauf_spart_zeit() {
        let quelle = std::env::var("FUNKEL_LANG").expect("FUNKEL_LANG setzen");
        let ton = crate::kern::ablage::wav_lesen(std::path::Path::new(&quelle)).unwrap();
        let e = Arc::new(Erkenner::neu());
        e.laden(&crate::kern::modell::pfad()).unwrap();
        let vorlage = crate::daten::vorlage("de");
        // Ganz am Stück, zum Vergleich
        let t = std::time::Instant::now();
        let (ganz, _) = e.erkennen(&ton, "de", &vorlage, false).unwrap();
        let dauer_ganz = t.elapsed().as_secs_f32();
        // Wachsende Datei, etwa 4-mal so schnell wie Sprechen
        let ziel = std::env::temp_dir().join(format!("funkel-mitlauf-{}.wav", std::process::id()));
        let mut datei = crate::kern::ablage::wav_anlegen(&ziel).unwrap();
        let m = Mitlauf::starten(ziel.clone(), e.clone(), "de".into());
        for stueck in ton.chunks(RATE as usize) {
            crate::kern::ablage::wav_anhaengen(&mut datei, stueck).unwrap();
            std::thread::sleep(Duration::from_millis(250));
        }
        let t = std::time::Instant::now();
        let vorab = m.stoppen();
        let rest_ab = vorab.fertig_bis.min(ton.len());
        let versatz = rest_ab as f32 / RATE as f32;
        let (_, rest) = e.erkennen(&ton[rest_ab..], "de", &vorlage, false).unwrap();
        let mut alle = vorab.abschnitte;
        alle.extend(rest.into_iter().map(|a| Abschnitt { von: a.von + versatz, bis: a.bis + versatz, text: a.text }));
        let dauer_rest = t.elapsed().as_secs_f32();
        let stueckweise = crate::kern::erkennung::text_aus(&alle);
        let woerter = |t: &str| t.to_lowercase().split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).collect::<Vec<_>>();
        let (a, b) = (woerter(&ganz), woerter(&stueckweise));
        let gemeinsam = a.iter().filter(|w| b.contains(w)).count() as f32 / a.len().max(1) as f32;
        println!("{:.0} s Ton: am Stück {dauer_ganz:.1} s, nach dem Stopp nur noch {dauer_rest:.1} s ({versatz:.0} s vorab); gleiche Wörter {:.0} %", ton.len() as f32 / RATE as f32, gemeinsam * 100.0);
        assert!(versatz > 20.0, "nichts vorab erkannt");
        assert!(dauer_rest < dauer_ganz, "nicht schneller");
        assert!(gemeinsam > 0.9, "Text weicht ab:\n{ganz}\n---\n{stueckweise}");
    }
}
