//! Mikrofon aufnehmen, solange diktiert wird — ohne Zeitgrenze. Der Ton geht
//! laufend auf 16 kHz umgerechnet in eine WAV-Datei (`ablage`), im Speicher
//! liegt nur, was seit dem letzten Schreiben kam. So übersteht eine Aufnahme
//! auch einen Absturz, und eine Stunde braucht nicht eine Stunde Arbeitsspeicher.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub const RATE: u32 = 16_000;

/// Virtuelle Geräte nehmen nie das Mikrofon auf, sondern den Tonausgang.
/// Im Vorgänger schrieb das Diktat so einmal ein Kursvideo mit statt der Stimme.
const VIRTUELL: [&str; 7] = ["blackhole", "loopback", "soundflower", "vb-audio", "cable output", "zoomaudio", "teams audio"];

/// So oft geht der Puffer auf die Platte
const SCHREIBTAKT: std::time::Duration = std::time::Duration::from_millis(500);

/// Ab so viel lückenloser Null gilt das Mikrofon als stumm. Echte Mikrofone rauschen
/// immer ein wenig; exakt 0 liefert macOS, wenn das Gerät gar nicht bei uns ist.
/// Am 04.12.2026 hingen die AirPods am iPhone, Funkel schrieb 17 min nur Nullen.
const STUMM_AB: usize = 2 * RATE as usize;
/// Frühestens so oft ein anderes Mikrofon (oder dasselbe neu) versuchen
const WECHSEL_TAKT: std::time::Duration = std::time::Duration::from_secs(4);

/// Zählt, wie lange der Ton ohne Unterbrechung exakt null ist (16 kHz).
#[derive(Default)]
pub struct Stummwaechter {
    nullen: usize,
}

impl Stummwaechter {
    pub fn sehen(&mut self, stueck: &[f32]) {
        match stueck.iter().rposition(|x| *x != 0.0) {
            Some(i) => self.nullen = stueck.len() - 1 - i,
            None => self.nullen += stueck.len(),
        }
    }

    /// Ein Takt ganz ohne Ton (Gerät weg, Strom steht) zählt wie Stille.
    pub fn nichts_gekommen(&mut self, dauer: std::time::Duration) {
        self.nullen += (dauer.as_secs_f32() * RATE as f32) as usize;
    }

    pub fn stumm(&self) -> bool {
        self.nullen >= STUMM_AB
    }

    pub fn neu_anfangen(&mut self) {
        self.nullen = 0;
    }
}

/// Rechnet einen laufenden Strom auf 16 kHz um, Stück für Stück (linear).
pub struct Umrechner {
    schritt: f64,
    pos: f64,
    letzter: f32,
}

impl Umrechner {
    pub fn neu(von: u32) -> Self {
        Self { schritt: von as f64 / RATE as f64, pos: 0.0, letzter: 0.0 }
    }

    pub fn weiter(&mut self, eingang: &[f32], ausgang: &mut Vec<f32>) {
        for &x in eingang {
            while self.pos <= 1.0 {
                ausgang.push(self.letzter + (x - self.letzter) * self.pos as f32);
                self.pos += self.schritt;
            }
            self.pos -= 1.0;
            self.letzter = x;
        }
    }
}

pub struct Aufnahme {
    stopp: mpsc::Sender<()>,
    ergebnis: mpsc::Receiver<Result<(), String>>,
    pub pfad: std::path::PathBuf,
    /// Lautstärke 0…1, für die Farbe des Rands
    pub pegel: Arc<AtomicU32>,
    /// Kommt gerade nur Stille (exakt null) vom Mikrofon?
    pub stumm: Arc<AtomicBool>,
}

fn virtuell(name: &str) -> bool {
    let n = name.to_lowercase();
    VIRTUELL.iter().any(|v| n.contains(v))
}

/// Reihenfolge der Mikrofone: zuerst das ausdrücklich gewählte, dann alle, die weder Bluetooth
/// noch der Klinkeneingang sind, unter ihnen das Standardgerät vorn; dann das Standardgerät,
/// dann alle übrigen echten. Virtuelle Geräte nie, jeder Name nur einmal.
fn reihenfolge(namen: &[String], standard: Option<&str>, gewaehlt: Option<&str>) -> Vec<usize> {
    use crate::kern::geraete::{bluetooth, ist_klinke};
    let mut reihe: Vec<usize> = Vec::new();
    let mut nehmen = |i: usize| {
        if !virtuell(&namen[i]) && !reihe.iter().any(|&j| namen[j] == namen[i]) {
            reihe.push(i);
        }
    };
    let std_i = standard.and_then(|s| namen.iter().position(|n| n == s));
    let bevorzugt = |i: usize| !bluetooth(&namen[i]) && !ist_klinke(&namen[i]);
    if let Some(i) = gewaehlt.and_then(|g| namen.iter().position(|n| n == g)) {
        nehmen(i);
    }
    if let Some(i) = std_i.filter(|&i| bevorzugt(i)) {
        nehmen(i);
    }
    (0..namen.len()).filter(|&i| bevorzugt(i)).for_each(&mut nehmen);
    if let Some(i) = std_i {
        nehmen(i);
    }
    (0..namen.len()).for_each(nehmen);
    reihe
}

static GEWAEHLT: Mutex<Option<String>> = Mutex::new(None);

/// Ausdrücklich gewähltes Mikrofon (`None` = automatisch)
pub fn mikrofon_waehlen(name: Option<String>) {
    *GEWAEHLT.lock().unwrap() = name.filter(|n| !n.is_empty());
}

fn gewaehlt_mikrofon() -> Option<String> {
    GEWAEHLT.lock().unwrap().clone()
}

/// Namen aller echten Mikrofone für das Menü
pub fn mikrofon_namen() -> Vec<String> {
    let host = cpal::default_host();
    let mut namen: Vec<String> = host.input_devices().map(|d| d.filter_map(|d| d.name().ok()).filter(|n| !virtuell(n)).collect()).unwrap_or_default();
    namen.dedup();
    namen
}

/// Alle echten Mikrofone, das Standardgerät vorn.
fn geraete() -> Result<Vec<(String, cpal::Device)>, String> {
    let host = cpal::default_host();
    let standard = host.default_input_device().and_then(|d| d.name().ok());
    let alle: Vec<(String, cpal::Device)> = host
        .input_devices()
        .map_err(|e| e.to_string())?
        .map(|d| (d.name().unwrap_or_default(), d))
        .collect();
    let namen: Vec<String> = alle.iter().map(|(n, _)| n.clone()).collect();
    let reihe = reihenfolge(&namen, standard.as_deref(), gewaehlt_mikrofon().as_deref());
    let mut alle: Vec<Option<(String, cpal::Device)>> = alle.into_iter().map(Some).collect();
    let liste: Vec<_> = reihe.into_iter().filter_map(|i| alle[i].take()).collect();
    if liste.is_empty() {
        return Err("Kein Mikrofon gefunden".into());
    }
    Ok(liste)
}

impl Aufnahme {
    pub fn starten(pfad: std::path::PathBuf) -> Result<Self, String> {
        let (stopp_tx, stopp_rx) = mpsc::channel::<()>();
        let (ergebnis_tx, ergebnis_rx) = mpsc::channel();
        let (bereit_tx, bereit_rx) = mpsc::channel::<Result<(), String>>();
        let pegel = Arc::new(AtomicU32::new(0));
        let pegel_faden = pegel.clone();
        let stumm = Arc::new(AtomicBool::new(false));
        let stumm_faden = stumm.clone();
        let datei_pfad = pfad.clone();

        // Der Strom lebt auf eigenem Faden: er ist nicht auf jedem System übertragbar
        std::thread::spawn(move || {
            // Nur 16-kHz-Ton seit dem letzten Schreiben
            let gesammelt = Arc::new(Mutex::new(Vec::<f32>::new()));
            let start = |geraet: &cpal::Device| -> Result<(cpal::Stream, u32), String> {
                let konfig = geraet.default_input_config().map_err(|e| e.to_string())?;
                let kanaele = konfig.channels() as usize;
                let rate = konfig.sample_rate().0;
                let fehler = |e| eprintln!("Aufnahme: {e}");
                let ziel = gesammelt.clone();
                let pegel = pegel_faden.clone();
                let mut umrechner = Umrechner::neu(rate);
                let mut mono_puffer = Vec::<f32>::new();
                let annehmen = move |mono: &mut dyn Iterator<Item = f32>| {
                    mono_puffer.clear();
                    mono_puffer.extend(mono);
                    let neu = &mono_puffer;
                    umrechner.weiter(neu, &mut ziel.lock().unwrap());
                    if !neu.is_empty() {
                        let rms = (neu.iter().map(|x| x * x).sum::<f32>() / neu.len() as f32).sqrt();
                        // grob: Raum leiser als −50 dB, Sprache nah am Mikrofon um −30…−15 dB
                        let db = 20.0 * rms.max(1e-6).log10();
                        let wert = ((db + 50.0) / 32.0).clamp(0.0, 1.0);
                        pegel.store(wert.to_bits(), Ordering::Relaxed);
                    }
                };
                let mut annehmen = annehmen;
                let strom = match konfig.sample_format() {
                    cpal::SampleFormat::F32 => geraet.build_input_stream(
                        &konfig.into(),
                        move |d: &[f32], _| annehmen(&mut d.chunks(kanaele).map(|k| k.iter().sum::<f32>() / k.len() as f32)),
                        fehler,
                        None,
                    ),
                    cpal::SampleFormat::I16 => geraet.build_input_stream(
                        &konfig.into(),
                        move |d: &[i16], _| {
                            annehmen(&mut d.chunks(kanaele).map(|k| k.iter().map(|&s| s as f32 / 32768.0).sum::<f32>() / k.len() as f32))
                        },
                        fehler,
                        None,
                    ),
                    cpal::SampleFormat::U16 => geraet.build_input_stream(
                        &konfig.into(),
                        move |d: &[u16], _| {
                            annehmen(&mut d.chunks(kanaele).map(|k| {
                                k.iter().map(|&s| (s as f32 - 32768.0) / 32768.0).sum::<f32>() / k.len() as f32
                            }))
                        },
                        fehler,
                        None,
                    ),
                    andere => return Err(format!("Tonformat {andere:?} nicht unterstützt")),
                }
                .map_err(|e| e.to_string())?;
                strom.play().map_err(|e| e.to_string())?;
                Ok((strom, rate))
            };
            let mut datei = match crate::kern::ablage::wav_anlegen(&datei_pfad) {
                Ok(f) => f,
                Err(e) => {
                    let _ = bereit_tx.send(Err(format!("Aufnahme lässt sich nicht speichern: {e}")));
                    return;
                }
            };
            let liste = match geraete() {
                Ok(l) => l,
                Err(e) => {
                    let _ = bereit_tx.send(Err(e));
                    return;
                }
            };
            match start(&liste[0].1) {
                Ok((strom, _rate)) => {
                    let _ = bereit_tx.send(Ok(()));
                    let mut strom = Some(strom);
                    let mut nr = 0;
                    let mut waechter = Stummwaechter::default();
                    let mut gewechselt = std::time::Instant::now();
                    let mut fehler = None;
                    // Bis zum Stopp alle halbe Sekunde auf die Platte
                    while let Err(mpsc::RecvTimeoutError::Timeout) = stopp_rx.recv_timeout(SCHREIBTAKT) {
                        let stueck = std::mem::take(&mut *gesammelt.lock().unwrap());
                        if stueck.is_empty() {
                            waechter.nichts_gekommen(SCHREIBTAKT);
                        } else {
                            waechter.sehen(&stueck);
                        }
                        if let Err(e) = crate::kern::ablage::wav_anhaengen(&mut datei, &stueck) {
                            fehler.get_or_insert(e.to_string());
                        }
                        let war_stumm = stumm_faden.swap(waechter.stumm(), Ordering::Relaxed);
                        if war_stumm && !waechter.stumm() {
                            crate::daten::protokoll(&format!("Ton kommt wieder an ({})", liste[nr].0));
                        }
                        // Stumm: nächstes Mikrofon versuchen, bei nur einem dasselbe neu öffnen
                        // (holt die AirPods oft vom anderen Gerät zurück)
                        if waechter.stumm() && gewechselt.elapsed() >= WECHSEL_TAKT {
                            let alt = nr;
                            nr = (nr + 1) % liste.len();
                            drop(strom.take());
                            gesammelt.lock().unwrap().clear();
                            crate::daten::protokoll(&format!(
                                "Mikrofon {} liefert nur Stille, versuche {}",
                                liste[alt].0, liste[nr].0
                            ));
                            match start(&liste[nr].1) {
                                Ok((s, _)) => strom = Some(s),
                                Err(e) => crate::daten::protokoll(&format!("{}: {e}", liste[nr].0)),
                            }
                            waechter.neu_anfangen();
                            gewechselt = std::time::Instant::now();
                        }
                    }
                    drop(strom);
                    let rest = std::mem::take(&mut *gesammelt.lock().unwrap());
                    let ergebnis = crate::kern::ablage::wav_anhaengen(&mut datei, &rest)
                        .and_then(|_| crate::kern::ablage::wav_abschliessen(&mut datei))
                        .map_err(|e| e.to_string());
                    let _ = ergebnis_tx.send(match fehler {
                        Some(f) => Err(f),
                        None => ergebnis,
                    });
                }
                Err(e) => {
                    let _ = bereit_tx.send(Err(e));
                }
            }
        });

        bereit_rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .map_err(|_| "Mikrofon antwortet nicht".to_string())??;
        Ok(Self { stopp: stopp_tx, ergebnis: ergebnis_rx, pfad, pegel, stumm })
    }

    pub fn pegel(&self) -> f32 {
        f32::from_bits(self.pegel.load(Ordering::Relaxed))
    }

    pub fn stumm(&self) -> bool {
        self.stumm.load(Ordering::Relaxed)
    }

    /// Beendet die Aufnahme, schließt die Datei ab und liefert Mono-Ton mit 16 kHz.
    pub fn stoppen(self) -> Result<Vec<f32>, String> {
        let _ = self.stopp.send(());
        self.ergebnis
            .recv_timeout(std::time::Duration::from_secs(10))
            .map_err(|_| "Aufnahme reagiert nicht".to_string())??;
        crate::kern::ablage::wav_lesen(&self.pfad).map_err(|e| e.to_string())
    }
}

/// Lineare Umrechnung am Stück — Vergleich für den Test des laufenden Umrechners.
#[cfg(test)]
pub fn umrechnen(ton: &[f32], von: u32, nach: u32) -> Vec<f32> {
    if von == nach || ton.is_empty() {
        return ton.to_vec();
    }
    let schritt = von as f64 / nach as f64;
    let laenge = (ton.len() as f64 / schritt) as usize;
    (0..laenge)
        .map(|i| {
            let pos = i as f64 * schritt;
            let a = pos.floor() as usize;
            let b = (a + 1).min(ton.len() - 1);
            let t = (pos - a as f64) as f32;
            ton[a] * (1.0 - t) + ton[b] * t
        })
        .collect()
}

/// Effektivwert des ganzen Tons — fast null heißt: nichts gehört.
pub fn lautheit(ton: &[f32]) -> f32 {
    if ton.is_empty() {
        return 0.0;
    }
    (ton.iter().map(|x| x * x).sum::<f32>() / ton.len() as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umrechnen_halbiert_bei_doppelter_rate() {
        let ton: Vec<f32> = (0..48_000).map(|i| (i as f32 / 10.0).sin()).collect();
        assert_eq!(umrechnen(&ton, 48_000, 24_000).len(), 24_000);
        assert_eq!(umrechnen(&ton, 48_000, 16_000).len(), 16_000);
    }

    #[test]
    fn laufende_umrechnung_entspricht_der_ganzen() {
        let ton: Vec<f32> = (0..48_000).map(|i| (i as f32 / 30.0).sin()).collect();
        let mut u = Umrechner::neu(48_000);
        let mut aus = Vec::new();
        for stueck in ton.chunks(480) {
            u.weiter(stueck, &mut aus);
        }
        assert!((aus.len() as i64 - 16_000).abs() <= 1, "{}", aus.len());
        let ganz = umrechnen(&ton, 48_000, 16_000);
        assert!((aus[5000] - ganz[4999]).abs() < 0.05 || (aus[5000] - ganz[5000]).abs() < 0.05);
    }

    #[test]
    fn virtuelle_geraete_werden_erkannt() {
        assert!(virtuell("BlackHole 2ch"));
        assert!(virtuell("CABLE Output (VB-Audio Virtual Cable)"));
        assert!(!virtuell("MacBook Pro-Mikrofon"));
    }

    #[test]
    fn exakte_null_ueber_zwei_sekunden_ist_stumm() {
        let mut w = Stummwaechter::default();
        w.sehen(&vec![0.0; RATE as usize]);
        assert!(!w.stumm(), "eine Sekunde Null ist noch kein Ausfall");
        w.sehen(&vec![0.0; RATE as usize]);
        assert!(w.stumm(), "zwei Sekunden exakt null: Mikrofon ist nicht bei uns");
    }

    #[test]
    fn leises_rauschen_ist_nicht_stumm() {
        let mut w = Stummwaechter::default();
        let rauschen: Vec<f32> = (0..RATE as usize * 5).map(|i| if i % 7 == 0 { 1e-5 } else { 0.0 }).collect();
        w.sehen(&rauschen);
        assert!(!w.stumm(), "ein stiller Raum rauscht immer etwas");
    }

    #[test]
    fn ton_nach_stille_hebt_stumm_auf() {
        let mut w = Stummwaechter::default();
        w.sehen(&vec![0.0; RATE as usize * 3]);
        assert!(w.stumm());
        let mut stueck = vec![0.0; 100];
        stueck[50] = 0.1;
        w.sehen(&stueck);
        assert!(!w.stumm());
    }

    #[test]
    fn kein_ton_gekommen_zaehlt_wie_stille() {
        let mut w = Stummwaechter::default();
        for _ in 0..4 {
            w.nichts_gekommen(SCHREIBTAKT);
        }
        assert!(w.stumm(), "steht der Strom, kommt auch keine Stimme an");
    }

    #[test]
    fn standardmikrofon_zuerst_virtuelle_nie() {
        let namen: Vec<String> = ["BlackHole 2ch", "Externes Mikrofon", "AirPods Pro", "AirPods Pro"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        // AirPods als Standard und nichts anderes: AirPods bleiben vorn
        assert_eq!(reihenfolge(&namen, Some("AirPods Pro"), None), vec![2, 1]);
        assert_eq!(reihenfolge(&namen, Some("BlackHole 2ch"), None), vec![1, 2]);
        // Ausdrücklich gewählte Klinke geht vor alles
        assert_eq!(reihenfolge(&namen, Some("AirPods Pro"), Some("Externes Mikrofon")), vec![1, 2]);
        // Unbekannter Name wird ignoriert
        assert_eq!(reihenfolge(&namen, Some("AirPods Pro"), Some("Gibt es nicht")), vec![2, 1]);
        // USB-Mikrofon geht immer vor Bluetooth
        let usb: Vec<String> = ["AirPods Pro", "Blue Yeti"].iter().map(|s| s.to_string()).collect();
        assert_eq!(reihenfolge(&usb, Some("AirPods Pro"), None), vec![1, 0]);
    }

    #[test]
    fn stille_ist_leise() {
        assert_eq!(lautheit(&[0.0; 100]), 0.0);
        assert!(lautheit(&[0.5; 100]) > 0.4);
    }
}
