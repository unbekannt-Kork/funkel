//! Funkel: zweimal tippen, sprechen, zweimal tippen, der Text ist da. Offline.
mod ablauf;
mod anzeige;
mod bildschirm;
mod daten;
mod fenster;
mod kern;
mod tasten;

use std::sync::Arc;
use std::time::Duration;

use anzeige::{Aktion, MenueStand, Zeigt};
use daten::protokoll;
use kern::{ablage, modell};
use objc2_foundation::MainThreadMarker;

fn aktuelle_taste(w: &daten::Einstellungen) -> u32 {
    w.taste.unwrap_or_else(tasten::standard_taste)
}

/// Nur ein Funkel zugleich: zwei hörten beide auf dieselbe Taste.
fn einzeln() -> bool {
    use std::os::unix::io::AsRawFd;
    let _ = std::fs::create_dir_all(daten::daten_ordner());
    let Ok(datei) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(daten::daten_ordner().join("funkel.sperre")) else {
        return true;
    };
    let ok = unsafe { libc::flock(datei.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0;
    std::mem::forget(datei); // die Sperre hält, bis das Programm endet
    ok
}

fn in_finder_zeigen(pfad: &std::path::Path) {
    let _ = std::process::Command::new("open").arg(pfad).spawn();
}

/// Nur zum Ansehen: zeigt alle Zustände der Anzeige nacheinander, ohne Taste und ohne Mikrofon.
fn vorschau(mtm: MainThreadMarker) {
    bildschirm::art_setzen("beides");
    anzeige::aufbauen(mtm);
    bildschirm::vorschau_grund(mtm);
    std::thread::spawn(|| {
        let warte = |s: f32| std::thread::sleep(Duration::from_secs_f32(s));
        warte(1.0);
        for i in 0..50u32 {
            let s = i / 5;
            anzeige::melden(Zeigt::Hoert { sekunden: s, pegel: if i % 10 < 5 { 0.2 } else { 0.8 } });
            warte(0.2);
        }
        anzeige::melden(Zeigt::Stumm);
        warte(2.0);
        anzeige::melden(Zeigt::Erkennt);
        warte(3.0);
        anzeige::melden(Zeigt::Fertig);
        warte(2.0);
        anzeige::melden(Zeigt::Fehler("Nichts gehört. Mikrofon stumm oder AirPods an anderem Gerät?".into()));
        warte(3.0);
        anzeige::melden(Zeigt::Bereit);
        warte(1.5);
        anzeige::beenden();
    });
    anzeige::laufen(mtm);
}

fn main() {
    if std::env::var_os("FUNKEL_VORSCHAU").is_some() {
        if let Some(mtm) = MainThreadMarker::new() {
            return vorschau(mtm);
        }
    }
    if !einzeln() {
        eprintln!("Funkel läuft schon.");
        return;
    }
    let Some(mtm) = MainThreadMarker::new() else { return };
    let werte = daten::laden();
    let weg = ablage::aufraeumen(werte.aufbewahren_tage);
    if weg > 0 {
        protokoll(&format!("{weg} alte Aufnahme(n) nach {} Tagen gelöscht", werte.aufbewahren_tage));
    }
    bildschirm::art_setzen(&werte.anzeige);
    let taste = aktuelle_taste(&werte);
    tasten::ausloeser::BEENDEN_DOPPELT.store(werte.beenden_doppelt, std::sync::atomic::Ordering::SeqCst);
    kern::aufnahme::mikrofon_waehlen(Some(werte.mikrofon.clone()));
    let ablauf = ablauf::Ablauf::neu(werte.clone());

    let a = ablauf.clone();
    let b = ablauf.clone();
    tasten::tot_merken(taste);
    let abgriff = tasten::ausloeser::starten(
        taste,
        werte.doppeltipp_ms,
        tasten::ausloeser::Rueckrufe {
            ausloesen: Box::new(move || a.umschalten()),
            gelernt: Box::new(move |code| {
                let mut w = b.einstellungen.lock().unwrap();
                w.taste = Some(code);
                daten::speichern(&w);
                anzeige::melden(Zeigt::Hinweis(format!("Taste {} gespeichert", tasten::tasten_name(code))));
                std::thread::spawn(|| {
                    std::thread::sleep(Duration::from_secs(2));
                    anzeige::melden(Zeigt::Bereit);
                });
            }),
            laeuft: ablauf.laeuft.clone(),
        },
    );
    protokoll(&format!(
        "Start 1.2, Taste {} (Code {taste}), Tastatur {}",
        tasten::tasten_name(taste),
        if abgriff { "wird gelesen" } else { "ohne Freigabe" }
    ));
    if !abgriff {
        tasten::freigabe_anfragen();
    }

    protokoll(&format!("Mikrofon: {}", kern::mikrofon::status_text()));
    kern::mikrofon::freigabe_anfragen();

    // Modell im Hintergrund laden, damit das erste Diktat nicht wartet
    if modell::vorhanden() {
        let erkenner = ablauf.erkenner.clone();
        std::thread::spawn(move || {
            match erkenner.laden(&modell::pfad()) {
                Err(e) => protokoll(&e),
                Ok(()) => {
                    // Der erste Lauf übersetzt die Grafik-Programme (Metal): eine Sekunde Stille vorab,
                    // sonst wartet das erste echte Diktat 8 s statt 1 s (gemessen am 11.12.2026)
                    let beginn = std::time::Instant::now();
                    let _ = erkenner.erkennen(&vec![0.0; 20_000], "de", "", false);
                    protokoll(&format!("Modell bereit, Aufwärmen {:.1} s", beginn.elapsed().as_secs_f32()));
                }
            }
        });
    }

    // Wächter: Abgriff wach halten, nachträglich erteilte Freigabe übernehmen
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(5));
        if !tasten::abgriff_wach_halten() && tasten::freigabe() && tasten::ausloeser::neu_anhaengen() {
            protokoll("Freigabe erteilt, Tastatur wird gelesen");
        }
        tasten::ausloeser::hardware_nachholen();
        if tasten::abgriff_taub() && tasten::ausloeser::neu_anhaengen() {
            protokoll("Tastatur kam nicht mehr an, Abgriff neu angehängt");
        }
    });

    let fuer_menue = ablauf.clone();
    let fuer_aktion = ablauf.clone();
    anzeige::anschliessen(
        move || {
            let w = fuer_menue.einstellungen.lock().unwrap().clone();
            let laufende = fuer_menue.laufende();
            MenueStand {
                taste: tasten::tasten_name(aktuelle_taste(&w)),
                sprache: w.sprache,
                einfuegen: w.einfuegen,
                ton: w.ton,
                freigabe: tasten::freigabe(),
                modell_fehlt: !modell::vorhanden(),
                unfertig: ablage::unfertige(laufende.as_deref()).first().map(ablage::kurz),
                beenden_doppelt: w.beenden_doppelt,
                mikrofone: kern::aufnahme::mikrofon_namen(),
                mikrofon: w.mikrofon,
            }
        },
        move |aktion| match aktion {
            Aktion::Sprache(k) => {
                let mut w = fuer_aktion.einstellungen.lock().unwrap();
                w.sprache = k.into();
                daten::speichern(&w);
            }
            Aktion::Einfuegen => {
                let mut w = fuer_aktion.einstellungen.lock().unwrap();
                w.einfuegen = !w.einfuegen;
                daten::speichern(&w);
            }
            Aktion::BeendenDoppelt => {
                let mut w = fuer_aktion.einstellungen.lock().unwrap();
                w.beenden_doppelt = !w.beenden_doppelt;
                tasten::ausloeser::BEENDEN_DOPPELT.store(w.beenden_doppelt, std::sync::atomic::Ordering::SeqCst);
                daten::speichern(&w);
            }
            Aktion::Mikrofon(i) => {
                let mut w = fuer_aktion.einstellungen.lock().unwrap();
                w.mikrofon = if i == 0 { String::new() } else { kern::aufnahme::mikrofon_namen().get(i - 1).cloned().unwrap_or_default() };
                kern::aufnahme::mikrofon_waehlen(Some(w.mikrofon.clone()));
                daten::speichern(&w);
            }
            Aktion::Ton => {
                let mut w = fuer_aktion.einstellungen.lock().unwrap();
                w.ton = !w.ton;
                daten::speichern(&w);
            }
            Aktion::TasteAendern => {
                tasten::ausloeser::lernen();
                anzeige::melden(Zeigt::Hinweis("Neue Taste drücken …".into()));
            }
            Aktion::Verlauf => in_finder_zeigen(&ablage::ordner()),
            Aktion::Protokoll => in_finder_zeigen(&daten::daten_ordner().join("funkel.log")),
            Aktion::Woerterbuch => {
                let datei = daten::woerterbuch_datei();
                let _ = std::fs::create_dir_all(daten::konfig_ordner());
                if !datei.exists() {
                    let _ = std::fs::write(&datei, "# Ein Begriff pro Zeile: Namen und Fachwörter, die richtig geschrieben werden sollen\n");
                }
                let _ = std::process::Command::new("open").args(["-t"]).arg(datei).spawn();
            }
            Aktion::Freigabe => tasten::freigabe_oeffnen(),
            Aktion::Modell => {
                let erkenner = fuer_aktion.erkenner.clone();
                std::thread::spawn(move || {
                    let mut zuletzt = 0;
                    let ergebnis = modell::herunterladen(|geladen, gesamt| {
                        let prozent = (geladen * 100).checked_div(gesamt).unwrap_or(0);
                        if prozent != zuletzt {
                            zuletzt = prozent;
                            anzeige::melden(Zeigt::Hinweis(format!("Sprachmodell wird geladen: {prozent} %")));
                        }
                    });
                    match ergebnis {
                        Ok(()) => {
                            let _ = erkenner.laden(&modell::pfad());
                            anzeige::melden(Zeigt::Hinweis("Sprachmodell geladen".into()));
                        }
                        Err(e) => anzeige::melden(Zeigt::Fehler(format!("Modell laden: {e}"))),
                    }
                    std::thread::sleep(Duration::from_secs(3));
                    anzeige::melden(Zeigt::Bereit);
                });
            }
            Aktion::Wiederherstellen => {
                if let Some(e) = ablage::unfertige(fuer_aktion.laufende().as_deref()).first() {
                    fuer_aktion.wiederherstellen(std::path::PathBuf::from(&e.pfad));
                }
            }
            Aktion::Beenden => anzeige::beenden(),
            Aktion::Fenster => anzeige::fenster_oeffnen(),
            Aktion::Umschalten => fuer_aktion.umschalten(),
            Aktion::Aufbewahren(tage) => {
                let mut w = fuer_aktion.einstellungen.lock().unwrap();
                w.aufbewahren_tage = tage;
                daten::speichern(&w);
            }
        },
    );
    fenster::schriften_laden();
    anzeige::aufbauen(mtm);
    ablauf.retten();
    let _: Arc<ablauf::Ablauf> = ablauf;
    // Für Prüfläufe: Fenster gleich beim Start öffnen
    if std::env::var_os("FUNKEL_FENSTER").is_some() {
        anzeige::fenster_oeffnen();
    }
    anzeige::laufen(mtm);
}
