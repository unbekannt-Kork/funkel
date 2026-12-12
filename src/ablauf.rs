//! Bereit → hört zu → erkennt → fertig. Hier laufen Taste, Aufnahme,
//! Erkennung, Zwischenablage und Anzeige zusammen.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::anzeige::{self, Zeigt};
use crate::daten::{self, protokoll, Einstellungen};
use crate::kern::aufnahme::{self, Aufnahme};
use crate::kern::erkennung::{self, Abschnitt, Erkenner};
use crate::kern::mitlauf::{Mitlauf, Vorab};
use crate::kern::{ablage, mikrofon, modell};
use crate::tasten;

/// Kürzer ist ein versehentlicher Doppeltipp, kein Diktat
const MINDESTDAUER: Duration = Duration::from_millis(400);
/// Leiser als das ist Stille (Effektivwert)
const STILLE: f32 = 0.002;
/// So lange bleibt „Fertig“ stehen
const FERTIG_ZEIGEN: Duration = Duration::from_millis(1800);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Bereit,
    Hoert,
    Erkennt,
}

pub struct Ablauf {
    phase: Mutex<Phase>,
    aufnahme: Mutex<Option<(Aufnahme, Instant)>>,
    mitlauf: Mutex<Option<Mitlauf>>,
    pub erkenner: Arc<Erkenner>,
    /// Für den Abgriff: läuft gerade eine Aufnahme? Dann beendet ein einzelner Tipp.
    pub laeuft: Arc<AtomicBool>,
    pub einstellungen: Mutex<Einstellungen>,
    gestoppt: Mutex<Option<Instant>>,
    /// Hält den Mac wach, solange aufgenommen wird
    wach: Mutex<Option<mikrofon::Wachhalter>>,
    /// Rettung nach Absturz: Text nur ablegen, nichts einfügen und die Zwischenablage nicht anfassen
    still: AtomicBool,
}

impl Ablauf {
    pub fn neu(werte: Einstellungen) -> Arc<Self> {
        Arc::new(Self {
            phase: Mutex::new(Phase::Bereit),
            aufnahme: Mutex::new(None),
            mitlauf: Mutex::new(None),
            erkenner: Arc::new(Erkenner::neu()),
            laeuft: Arc::new(AtomicBool::new(false)),
            einstellungen: Mutex::new(werte),
            gestoppt: Mutex::new(None),
            still: AtomicBool::new(false),
            wach: Mutex::new(None),
        })
    }

    /// Doppeltipp oder Tipp: starten, beenden oder (während der Erkennung) übergehen.
    pub fn umschalten(self: &Arc<Self>) {
        let phase = *self.phase.lock().unwrap();
        match phase {
            Phase::Bereit => self.starten(),
            Phase::Hoert => self.beenden(),
            Phase::Erkennt => protokoll("Taste übergangen: voriger Text wird noch erkannt"),
        }
    }

    fn starten(self: &Arc<Self>) {
        match Aufnahme::starten(ablage::neue_aufnahme()) {
            Ok(a) => {
                let sprache = self.einstellungen.lock().unwrap().sprache.clone();
                *self.mitlauf.lock().unwrap() = Some(Mitlauf::starten(a.pfad.clone(), self.erkenner.clone(), sprache));
                *self.aufnahme.lock().unwrap() = Some((a, Instant::now()));
                *self.phase.lock().unwrap() = Phase::Hoert;
                self.laeuft.store(true, Ordering::SeqCst);
                *self.wach.lock().unwrap() = mikrofon::Wachhalter::neu("Funkel nimmt auf");
                protokoll("Aufnahme gestartet");
                let ich = self.clone();
                std::thread::spawn(move || ich.anzeige_laufen_lassen());
            }
            Err(e) => self.fehler(&format!("Mikrofon: {e}")),
        }
    }

    /// Zeit und Pegel, solange aufgenommen wird; „Kein Ton“ sofort, nicht erst nach dem Stopp.
    fn anzeige_laufen_lassen(&self) {
        while *self.phase.lock().unwrap() == Phase::Hoert {
            let zeigt = self.aufnahme.lock().unwrap().as_ref().map(|(a, seit)| {
                if a.stumm() {
                    Zeigt::Stumm
                } else {
                    Zeigt::Hoert { sekunden: seit.elapsed().as_secs() as u32, pegel: a.pegel() }
                }
            });
            if let Some(z) = zeigt {
                anzeige::melden(z);
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    fn beenden(self: &Arc<Self>) {
        let Some((aufnahme, seit)) = self.aufnahme.lock().unwrap().take() else { return };
        *self.phase.lock().unwrap() = Phase::Erkennt;
        self.laeuft.store(false, Ordering::SeqCst);
        *self.gestoppt.lock().unwrap() = Some(Instant::now());
        if seit.elapsed() < MINDESTDAUER {
            let pfad = aufnahme.pfad.clone();
            let _ = aufnahme.stoppen();
            let _ = ablage::text_speichern(&pfad, ""); // versehentlich, nicht wiederherstellen
            if let Some(m) = self.mitlauf.lock().unwrap().take() {
                m.stoppen();
            }
            self.zurueck();
            anzeige::melden(Zeigt::Bereit);
            return;
        }
        anzeige::melden(Zeigt::Erkennt);
        let ich = self.clone();
        let mitlauf = self.mitlauf.lock().unwrap().take();
        std::thread::spawn(move || {
            let pfad = aufnahme.pfad.clone();
            let ergebnis = aufnahme.stoppen();
            let vorab = mitlauf.map(|m| m.stoppen()).unwrap_or_default();
            match ergebnis {
                Ok(ton) => ich.erkennen(ton, vorab, &pfad),
                Err(e) => ich.fehler(&format!("Aufnahme: {e}. Der Ton liegt in {}", pfad.display())),
            }
        });
    }

    /// Eine liegengebliebene Aufnahme (Absturz, Abbruch) nachträglich erkennen.
    pub fn wiederherstellen(self: &Arc<Self>, pfad: PathBuf) {
        {
            let mut phase = self.phase.lock().unwrap();
            if *phase != Phase::Bereit {
                return;
            }
            *phase = Phase::Erkennt;
        }
        let ton = match ablage::wav_lesen(&pfad) {
            Ok(t) => t,
            Err(e) => return self.fehler(&format!("Aufnahme nicht lesbar: {e}")),
        };
        anzeige::melden(Zeigt::Erkennt);
        protokoll(&format!("Wiederherstellen: {}", pfad.display()));
        let ich = self.clone();
        std::thread::spawn(move || ich.erkennen(ton, Vorab::default(), &pfad));
    }

    /// Liegengebliebene Aufnahmen (Absturz, Neustart, Stromausfall) ohne Zutun erkennen und im
    /// Verlauf ablegen. Einfügen und Zwischenablage bleiben unberührt, die Aufnahme kann Stunden alt sein.
    pub fn retten(self: &Arc<Self>) {
        let ich = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(4));
            let mut versucht: Vec<String> = Vec::new();
            for _ in 0..20 {
                let offen = ablage::unfertige(ich.laufende().as_deref());
                let Some(e) = offen.into_iter().filter(|e| e.sekunden >= 2).find(|e| !versucht.contains(&e.pfad)) else { return };
                // Läuft gerade etwas anderes, später wieder versuchen
                let mut gewartet = 0;
                while *ich.phase.lock().unwrap() != Phase::Bereit && gewartet < 600 {
                    std::thread::sleep(Duration::from_secs(1));
                    gewartet += 1;
                }
                versucht.push(e.pfad.clone());
                protokoll(&format!("Rettung: unfertige Aufnahme von {} wird erkannt", ablage::kurz(&e)));
                ich.still.store(true, Ordering::SeqCst);
                ich.wiederherstellen(PathBuf::from(&e.pfad));
                // wiederherstellen kehrt sofort zurück; auf das Ende warten
                std::thread::sleep(Duration::from_secs(1));
                while *ich.phase.lock().unwrap() == Phase::Erkennt {
                    std::thread::sleep(Duration::from_secs(1));
                }
                ich.still.store(false, Ordering::SeqCst);
            }
        });
    }

    /// `vorab` ist schon während der Aufnahme erkannt: nur der Rest bleibt.
    fn erkennen(self: &Arc<Self>, ton: Vec<f32>, mut vorab: Vorab, pfad: &Path) {
        let sekunden = ton.len() as f32 / aufnahme::RATE as f32;
        if aufnahme::lautheit(&ton) < STILLE {
            let _ = ablage::text_speichern(pfad, "");
            return self.fehler("Nichts gehört. Mikrofon stumm oder AirPods an anderem Gerät?");
        }
        if !self.erkenner.bereit() {
            if !modell::vorhanden() {
                return self.fehler("Sprachmodell fehlt. Im Menü laden.");
            }
            if let Err(e) = self.erkenner.laden(&modell::pfad()) {
                return self.fehler(&e);
            }
        }
        let werte = self.einstellungen.lock().unwrap().clone();
        let beginn = Instant::now();
        let rest_ab = vorab.fertig_bis.min(ton.len());
        let versatz = rest_ab as f32 / aufnahme::RATE as f32;
        // Stille am Ende nicht an Whisper geben: dort erfindet es Schlusssätze
        let rest_bis = (rest_ab + erkennung::sprechen_endet(&ton[rest_ab..], aufnahme::RATE as usize)).max(rest_ab);
        let stuecke_vorab = vorab.abschnitte.len();
        // Kurze Diktate: der Mitlauf kam nicht dazu, die Sprache zu bestimmen
        let sprache = match vorab.sprache.clone() {
            Some(s) => s,
            None if werte.sprache == "auto" => self.erkenner.sprache_erkennen(&ton[..rest_bis]).unwrap_or_else(|| "de".into()),
            None => werte.sprache.clone(),
        };
        // Weniger als 0,3 s Sprache im Rest: nichts mehr zu erkennen, nur das Vorab zählt
        let rest_erkennen = rest_bis.saturating_sub(rest_ab) >= aufnahme::RATE as usize * 3 / 10;
        // Schon vor dem Stopp erkannt, weil die Sprache zu Ende war? Dann gibt es nichts mehr zu warten.
        let fertig_vorab = vorab.vorab_rest.take().filter(|v| {
            v.ab == rest_ab && v.sprache == sprache && v.bis.abs_diff(rest_bis) <= aufnahme::RATE as usize * 3 / 10
        });
        let rest = if let Some(v) = fertig_vorab {
            protokoll("Rest war schon vor dem Stopp erkannt");
            Ok(v.abschnitte.into_iter().map(|a| Abschnitt { von: a.von - versatz, bis: a.bis - versatz, text: a.text }).collect())
        } else if rest_erkennen {
            self.erkenner.erkennen(&ton[rest_ab..rest_bis], &sprache, &daten::vorlage(&sprache), false).map(|(_, r)| r)
        } else {
            Ok(Vec::new())
        };
        match rest {
            Err(e) => self.fehler(&e),
            Ok(rest) => {
                let mut alle = vorab.abschnitte;
                alle.extend(rest.into_iter().map(|a| Abschnitt { von: a.von + versatz, bis: a.bis + versatz, text: a.text }));
                let alle = erkennung::nachlauf_streichen(alle, &ton, aufnahme::RATE as usize);
                let text = erkennung::text_aus(&alle);
                if text.is_empty() {
                    let _ = ablage::text_speichern(pfad, "");
                    return self.fehler("Nichts erkannt");
                }
                protokoll(&format!(
                    "Erkannt: {sekunden:.1} s Ton, {versatz:.1} s vorab ({stuecke_vorab} Abschnitte), Sprache {sprache}, Rest in {:.1} s",
                    beginn.elapsed().as_secs_f32()
                ));
                self.abliefern(pfad, text, &werte);
            }
        }
    }

    /// Text ablegen, in die Zwischenablage, wenn gewünscht einfügen, „Fertig“ zeigen.
    fn abliefern(&self, pfad: &Path, text: String, werte: &Einstellungen) {
        let _ = ablage::roh_speichern(pfad, &text);
        if let Err(e) = ablage::text_speichern(pfad, &text) {
            protokoll(&format!("Text nicht gespeichert: {e}"));
        }
        // Nur für Prüfläufe: FUNKEL_PROBE=/pfad schreibt den Text zusätzlich dorthin
        if let Some(probe) = std::env::var_os("FUNKEL_PROBE") {
            let _ = std::fs::write(probe, &text);
        }
        let still = self.still.load(Ordering::SeqCst);
        if still {
            protokoll(&format!("Gerettet: {}", pfad.display()));
            anzeige::melden(Zeigt::Hinweis("Aufnahme gerettet, im Verlauf".into()));
            crate::fenster::verlauf_neu();
            self.zurueck();
            std::thread::sleep(Duration::from_secs(3));
            if *self.phase.lock().unwrap() == Phase::Bereit {
                anzeige::melden(Zeigt::Bereit);
            }
            return;
        }
        if let Err(e) = arboard::Clipboard::new().and_then(|mut c| c.set_text(text)) {
            return self.fehler(&format!("Zwischenablage: {e}"));
        }
        if werte.einfuegen {
            std::thread::sleep(Duration::from_millis(80));
            tasten::einfuegen();
        }
        if werte.ton {
            tasten::ton_fertig();
        }
        anzeige::melden(Zeigt::Fertig);
        crate::fenster::verlauf_neu();
        if let Some(gestoppt) = self.gestoppt.lock().unwrap().take() {
            protokoll(&format!("Fertig nach {:.1} s ab Stopp", gestoppt.elapsed().as_secs_f32()));
        }
        self.zurueck();
        std::thread::sleep(FERTIG_ZEIGEN);
        if *self.phase.lock().unwrap() == Phase::Bereit {
            anzeige::melden(Zeigt::Bereit);
        }
    }

    /// Die gerade laufende Aufnahme, sie ist kein Absturz.
    pub fn laufende(&self) -> Option<PathBuf> {
        self.aufnahme.lock().unwrap().as_ref().map(|(a, _)| a.pfad.clone())
    }

    fn zurueck(&self) {
        *self.wach.lock().unwrap() = None;
        *self.phase.lock().unwrap() = Phase::Bereit;
        self.laeuft.store(false, Ordering::SeqCst);
    }

    fn fehler(&self, text: &str) {
        protokoll(&format!("Fehler: {text}"));
        if let Some((a, _)) = self.aufnahme.lock().unwrap().take() {
            let _ = a.stoppen();
        }
        if let Some(m) = self.mitlauf.lock().unwrap().take() {
            m.stoppen();
        }
        self.zurueck();
        anzeige::melden(Zeigt::Fehler(text.to_string()));
        crate::fenster::verlauf_neu();
        std::thread::sleep(Duration::from_secs(4));
        if *self.phase.lock().unwrap() == Phase::Bereit {
            anzeige::melden(Zeigt::Bereit);
        }
    }
}
