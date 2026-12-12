//! Doppeltipp auf eine Taste — beim Beenden reicht ein Tipp.
//!
//! Jede Regel hier ist an einem echten Fehler gelernt:
//! * Der erste Tipp wird zurückgehalten und nachgeschickt, wenn kein zweiter
//!   kommt. Durchlassen geht nicht: `^` ist auf deutschen Tastaturen eine tote
//!   Taste, eine Rücktaste träfe das Zeichen davor.
//! * Läuft eine Aufnahme, beendet ein einzelner Tipp sie, ohne Zeitfenster.
//! * Nach Start und Stopp werden Tipps 1,6 s lang verschluckt: wer zum Beenden
//!   aus Gewohnheit zweimal tippt, bekommt sonst ein `^` in den Text.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::mac as plattform;

pub const TOTZEIT: Duration = Duration::from_millis(1600);

#[derive(Debug, PartialEq)]
pub enum Entscheid {
    /// Verschlucken, nichts auslösen
    Schlucken,
    /// Verschlucken und Aufnahme starten oder beenden
    Ausloesen,
    /// Verschlucken; kommt binnen Zeitfenster kein zweiter Tipp, Taste mit dieser Nummer nachschicken
    Zurueckhalten(u64),
}

/// Reine Logik, ohne Betriebssystem — damit testbar.
pub struct Doppeltipp {
    pub fenster: Duration,
    letzter: Option<Instant>,
    tot_bis: Option<Instant>,
    nummer: u64,
}

impl Doppeltipp {
    pub fn neu(fenster: Duration) -> Self {
        Self { fenster, letzter: None, tot_bis: None, nummer: 0 }
    }

    /// Start und Ende sind beide ein Doppeltipp: ein einzelner Tipp löst nie aus, auch während
    /// der Aufnahme nicht (sonst schaltet bei Funktionstasten das Mikrofon um).
    pub fn tipp(&mut self, jetzt: Instant, _laeuft: bool) -> Entscheid {
        if self.tot_bis.is_some_and(|t| jetzt < t) {
            return Entscheid::Schlucken;
        }
        self.nummer += 1;
        let zweiter = self.letzter.is_some_and(|l| jetzt.duration_since(l) <= self.fenster);
        if zweiter {
            self.letzter = None;
            self.tot_bis = Some(jetzt + TOTZEIT);
            return Entscheid::Ausloesen;
        }
        self.letzter = Some(jetzt);
        Entscheid::Zurueckhalten(self.nummer)
    }

    /// Ist der zurückgehaltene Tipp `nummer` noch der letzte? Dann nachschicken.
    pub fn nachschicken(&mut self, nummer: u64) -> bool {
        if nummer == self.nummer && self.letzter.is_some() {
            self.letzter = None;
            true
        } else {
            false
        }
    }
}

struct Abgriff {
    logik: Doppeltipp,
    taste: u32,
    lernen: bool,
}

pub struct Rueckrufe {
    pub ausloesen: Box<dyn Fn() + Send + Sync>,
    pub gelernt: Box<dyn Fn(u32) + Send + Sync>,
    pub laeuft: Arc<AtomicBool>,
}

static ABGRIFF: OnceLock<Mutex<Abgriff>> = OnceLock::new();
static RUECKRUFE: OnceLock<Rueckrufe> = OnceLock::new();

/// Hängt den Abgriff an. `false` = keine Freigabe (Mac: Bedienungshilfen).
pub fn starten(taste: u32, fenster_ms: u64, rueckrufe: Rueckrufe) -> bool {
    let _ = ABGRIFF.set(Mutex::new(Abgriff {
        logik: Doppeltipp::neu(Duration::from_millis(fenster_ms.max(250))),
        taste,
        lernen: false,
    }));
    let _ = RUECKRUFE.set(rueckrufe);
    let ok = plattform::abgriff_starten(taste_gedrueckt);
    hardware_nachholen();
    ok
}

/// Hardware-Mitlesen für gesperrte Eingabe; sicher bei jedem Aufruf, läuft nur einmal.
pub fn hardware_nachholen() {
    plattform::hid_starten(taste_hardware);
}

/// Erneut anhängen, z. B. nachdem die Freigabe erst nach dem Start erteilt wurde.
pub fn neu_anhaengen() -> bool {
    ABGRIFF.get().is_some() && plattform::abgriff_starten(taste_gedrueckt)
}

pub fn lernen() {
    if let Some(a) = ABGRIFF.get() {
        a.lock().unwrap().lernen = true;
    }
}

/// Rückruf aus dem Abgriff des Betriebssystems. Muss schnell sein: das System
/// wartet mit jedem Anschlag darauf. Rückgabe `true` = Anschlag verschlucken.
fn taste_gedrueckt(code: u32, mit_zusatztaste: bool, gehalten: bool) -> bool {
    taste_verarbeiten(code, mit_zusatztaste, gehalten, false)
}

/// Aus dem Hardware-Mitlesen: die Taste ist schon beim Programm angekommen,
/// sie wird weder verschluckt noch später nachgeschickt.
fn taste_hardware(code: u32, mit_zusatztaste: bool, gehalten: bool) -> bool {
    taste_verarbeiten(code, mit_zusatztaste, gehalten, true)
}

fn taste_verarbeiten(code: u32, mit_zusatztaste: bool, gehalten: bool, schon_getippt: bool) -> bool {
    let (Some(abgriff), Some(rueck)) = (ABGRIFF.get(), RUECKRUFE.get()) else { return false };
    let mut a = abgriff.lock().unwrap();
    if a.lernen {
        if mit_zusatztaste {
            return false;
        }
        a.lernen = false;
        a.taste = code;
        drop(a);
        (rueck.gelernt)(code);
        return true;
    }
    if code != a.taste || mit_zusatztaste || gehalten {
        if code == a.taste {
            crate::daten::protokoll(&format!("Taste: ignoriert (Zusatztaste {mit_zusatztaste}, gehalten {gehalten})"));
        }
        return false;
    }
    let laeuft = rueck.laeuft.load(Ordering::SeqCst);
    let entscheid = a.logik.tipp(Instant::now(), laeuft);
    let fenster = a.logik.fenster;
    let taste = a.taste;
    drop(a);
    crate::daten::protokoll(&format!("Taste: {} ({}, Aufnahme {})", match &entscheid { Entscheid::Ausloesen => "ausgelöst", Entscheid::Schlucken => "verschluckt", Entscheid::Zurueckhalten(_) => "erster Tipp" }, if schon_getippt { "Hardware" } else { "Abgriff" }, if laeuft { "läuft" } else { "aus" }));
    if schon_getippt {
        let n = zu_loeschen(&entscheid, plattform::ist_tot(taste));
        if n > 0 {
            std::thread::spawn(move || zeichen_zurueck(n));
        }
    }
    match entscheid {
        Entscheid::Schlucken => true,
        Entscheid::Ausloesen => {
            std::thread::spawn(|| (RUECKRUFE.get().unwrap().ausloesen)());
            true
        }
        Entscheid::Zurueckhalten(_) if schon_getippt => false,
        Entscheid::Zurueckhalten(nummer) => {
            std::thread::spawn(move || {
                std::thread::sleep(fenster);
                let faellig = ABGRIFF.get().unwrap().lock().unwrap().logik.nachschicken(nummer);
                // Funktionstasten haben ohne Funkel eine Systemwirkung (Helligkeit, Mikrofon): nie nachschicken
                if faellig && !ist_funktionstaste(taste) {
                    plattform::taste_senden(taste);
                }
            });
            true
        }
    }
}

/// Bei gesperrter Eingabe konnte der Tipp nicht verschluckt werden, das Zeichen steht schon im
/// Text (oder ist als Akzent vorgemerkt). So viele Rücktasten räumen es wieder weg.
/// Eine tote Taste (`^`) vermerkt nur, erst der zweite Tipp schreibt ein Zeichen.
fn ist_funktionstaste(code: u32) -> bool {
    matches!(code, 96..=101 | 103 | 105..=107 | 109 | 111 | 113 | 118 | 120 | 122 | 64 | 79 | 80 | 90)
}

fn zu_loeschen(e: &Entscheid, tot: bool) -> usize {
    match e {
        Entscheid::Zurueckhalten(_) => 0,
        Entscheid::Schlucken => 1,
        Entscheid::Ausloesen if tot => 1,
        Entscheid::Ausloesen => 2,
    }
}

fn zeichen_zurueck(n: usize) {
    std::thread::sleep(Duration::from_millis(40));
    for _ in 0..n {
        plattform::taste_senden(51); // Rücktaste
        std::thread::sleep(Duration::from_millis(15));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn zwei_tipps_im_fenster_loesen_aus() {
        let mut d = Doppeltipp::neu(ms(550));
        let t = Instant::now();
        assert!(matches!(d.tipp(t, false), Entscheid::Zurueckhalten(_)));
        assert_eq!(d.tipp(t + ms(300), false), Entscheid::Ausloesen);
    }

    #[test]
    fn einzelner_tipp_wird_nachgeschickt() {
        let mut d = Doppeltipp::neu(ms(550));
        let Entscheid::Zurueckhalten(n) = d.tipp(Instant::now(), false) else { panic!() };
        assert!(d.nachschicken(n));
        assert!(!d.nachschicken(n), "nur einmal");
    }

    #[test]
    fn zu_langsam_ist_kein_doppeltipp() {
        let mut d = Doppeltipp::neu(ms(550));
        let t = Instant::now();
        d.tipp(t, false);
        assert!(matches!(d.tipp(t + ms(900), false), Entscheid::Zurueckhalten(_)));
    }

    #[test]
    fn waehrend_der_aufnahme_beendet_erst_der_doppeltipp() {
        let mut d = Doppeltipp::neu(ms(550));
        let t = Instant::now();
        assert!(matches!(d.tipp(t, true), Entscheid::Zurueckhalten(_)), "ein Tipp allein beendet nicht");
        assert_eq!(d.tipp(t + ms(200), true), Entscheid::Ausloesen);
    }

    #[test]
    fn nach_dem_ausloesen_wird_verschluckt() {
        let mut d = Doppeltipp::neu(ms(550));
        let t = Instant::now();
        d.tipp(t, true);
        assert_eq!(d.tipp(t + ms(200), true), Entscheid::Ausloesen);
        assert_eq!(d.tipp(t + ms(800), true), Entscheid::Schlucken);
        assert!(matches!(d.tipp(t + ms(1900), true), Entscheid::Zurueckhalten(_)));
    }

    #[test]
    fn ausgeloester_doppeltipp_schickt_nichts_nach() {
        let mut d = Doppeltipp::neu(ms(550));
        let t = Instant::now();
        let Entscheid::Zurueckhalten(n) = d.tipp(t, false) else { panic!() };
        d.tipp(t + ms(200), false);
        assert!(!d.nachschicken(n));
    }

    #[test]
    fn rucktasten_nach_ungeschluckten_tipps() {
        assert_eq!(zu_loeschen(&Entscheid::Zurueckhalten(1), true), 0, "erster Tipp bleibt vorerst");
        assert_eq!(zu_loeschen(&Entscheid::Ausloesen, true), 1, "tote Taste: nur ein Zeichen");
        assert_eq!(zu_loeschen(&Entscheid::Ausloesen, false), 2, "normale Taste: zwei Zeichen");
        assert_eq!(zu_loeschen(&Entscheid::Schlucken, false), 1);
    }
}
