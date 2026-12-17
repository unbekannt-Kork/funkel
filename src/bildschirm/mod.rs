//! Rand und Feld über allem: je Bildschirm ein durchsichtiges, mausdurchlässiges
//! Fenster. Der Farbrand liegt auf jedem Bildschirm, das Feld nur auf dem, wo die
//! Maus beim Start stand. Alles läuft im Hauptfaden (`zeigen` wird von `anzeige` gerufen).
mod feld;
mod hilfen;
mod rand;

use std::cell::RefCell;
use std::sync::Mutex;
use std::time::Instant;

use objc2::rc::Retained;
use objc2::MainThreadOnly as _;
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSPanel, NSScreen, NSView, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect};

use crate::anzeige::Zeigt;
use feld::Feld;
use rand::Rand;

/// Was gezeigt wird: `beides`, `rahmen`, `feld` oder `nichts`
static ART: Mutex<String> = Mutex::new(String::new());

pub fn art_setzen(art: &str) {
    *ART.lock().unwrap() = art.to_string();
}

/// (Feld, Rahmen) je Einstellung „Anzeige“
fn sichtbar(art: &str) -> (bool, bool) {
    match art {
        "rahmen" => (false, true),
        "feld" => (true, false),
        "nichts" => (false, false),
        _ => (true, true),
    }
}

struct Schirm {
    rahmen: NSRect,
    tafel: Retained<NSPanel>,
    rand: Rand,
    feld: Feld,
}

struct Zustand {
    schirme: Vec<Schirm>,
    /// Index des Bildschirms mit dem Feld
    feld_auf: usize,
    beginn: Option<Instant>,
}

thread_local! {
    static Z: RefCell<Option<Zustand>> = const { RefCell::new(None) };
}

fn gleich(a: NSRect, b: NSRect) -> bool {
    a.origin.x == b.origin.x && a.origin.y == b.origin.y && a.size.width == b.size.width && a.size.height == b.size.height
}

fn bauen(mtm: MainThreadMarker, schirm: &NSScreen) -> Schirm {
    let rahmen = schirm.frame();
    let massstab = schirm.backingScaleFactor();
    let tafel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        rahmen,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    unsafe { tafel.setReleasedWhenClosed(false) };
    tafel.setLevel(101);
    tafel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    tafel.setIgnoresMouseEvents(true);
    tafel.setOpaque(false);
    tafel.setHasShadow(false);
    tafel.setBackgroundColor(Some(&NSColor::clearColor()));
    let ansicht = NSView::initWithFrame(NSView::alloc(mtm), NSRect::new(NSPoint::new(0.0, 0.0), rahmen.size));
    ansicht.setWantsLayer(true);
    let (b, h) = (rahmen.size.width, rahmen.size.height);
    let rand = Rand::neu(b, h, massstab);
    let feld = Feld::neu(b, massstab);
    if let Some(wurzel) = ansicht.layer() {
        wurzel.addSublayer(&rand.wurzel);
        wurzel.addSublayer(&rand.kante);
        wurzel.addSublayer(&feld.wurzel);
    }
    tafel.setContentView(Some(&ansicht));
    tafel.setFrame_display(rahmen, true);
    tafel.orderFrontRegardless();
    Schirm { rahmen, tafel, rand, feld }
}

/// Je Bildschirm ein Fenster; bei geänderter Anordnung neu aufbauen.
fn sicherstellen(mtm: MainThreadMarker, z: &mut Option<Zustand>) {
    let aktuell = NSScreen::screens(mtm);
    let passt = z.as_ref().is_some_and(|zu| {
        zu.schirme.len() == aktuell.len() && zu.schirme.iter().zip(aktuell.iter()).all(|(s, n)| gleich(s.rahmen, n.frame()))
    });
    if !passt {
        // Das alte Fenster bleibt sonst samt Animation sichtbar, auch wenn wir es nicht mehr halten
        if let Some(alt) = z.take() {
            alt.schirme.iter().for_each(|s| s.tafel.close());
        }
        let schirme = aktuell.iter().map(|s| bauen(mtm, &s)).collect();
        *z = Some(Zustand { schirme, feld_auf: 0, beginn: None });
    }
}

/// Der Bildschirm, auf dem die Maus steht
fn maus_schirm(mtm: MainThreadMarker) -> usize {
    let maus = NSEvent::mouseLocation();
    NSScreen::screens(mtm)
        .iter()
        .position(|s| {
            let r = s.frame();
            maus.x >= r.origin.x && maus.x < r.origin.x + r.size.width && maus.y >= r.origin.y && maus.y < r.origin.y + r.size.height
        })
        .unwrap_or(0)
}

pub fn zeigen(mtm: MainThreadMarker, zeigt: &Zeigt) {
    let (mit_feld, mit_rand) = sichtbar(&ART.lock().unwrap());
    Z.with(|zelle| {
        let mut zelle = zelle.borrow_mut();
        // Während einer Anzeige kein Neuaufbau: er nähme dem Rand mitten im Diktat die Sichtbarkeit
        if !matches!(zeigt, Zeigt::Hoert { .. } | Zeigt::Stumm | Zeigt::Erkennt) || zelle.is_none() {
            sicherstellen(mtm, &mut zelle);
        }
        let Some(z) = zelle.as_mut() else { return };
        let neu_hoert = matches!(zeigt, Zeigt::Hoert { .. }) && z.beginn.is_none();
        if neu_hoert {
            z.feld_auf = maus_schirm(mtm).min(z.schirme.len().saturating_sub(1));
            z.beginn = Some(Instant::now());
            if mit_rand {
                z.schirme.iter_mut().for_each(|s| s.rand.an());
            }
        }
        let feld_auf = z.feld_auf;
        let vergangen = z.beginn.map(|b| b.elapsed().as_secs_f32()).unwrap_or(0.0);
        for (i, s) in z.schirme.iter_mut().enumerate() {
            let hier = mit_feld && i == feld_auf;
            match zeigt {
                Zeigt::Bereit => {
                    s.rand.aus(false);
                    s.feld.aus();
                }
                Zeigt::Hoert { sekunden, pegel } => {
                    if mit_rand {
                        if vergangen >= 1.3 {
                            s.rand.schmal_jetzt();
                        }
                        s.rand.pegel(*pegel);
                    }
                    if hier {
                        s.feld.hoert(*sekunden);
                    }
                }
                Zeigt::Stumm => {
                    if hier {
                        s.feld.stumm(vergangen as u32);
                    }
                }
                Zeigt::Erkennt => {
                    if mit_rand {
                        s.rand.erkennt();
                    }
                    if hier {
                        s.feld.erkennt();
                    }
                }
                Zeigt::Fertig => {
                    s.rand.aus(true);
                    if hier {
                        s.feld.fertig();
                    }
                }
                Zeigt::Fehler(t) | Zeigt::Hinweis(t) => {
                    s.rand.aus(true);
                    if mit_feld && i == maus_schirm_gemerkt(feld_auf, neu_hoert) {
                        s.feld.satz(t);
                    }
                }
            }
        }
        if matches!(zeigt, Zeigt::Bereit | Zeigt::Fertig | Zeigt::Fehler(_) | Zeigt::Hinweis(_)) {
            z.beginn = None;
        }
    });
}

fn maus_schirm_gemerkt(feld_auf: usize, _neu: bool) -> usize {
    feld_auf
}

/// Nur für die Vorschau: ein einfarbiger Grund hinter dem Rand, damit Bildschirmfotos nichts Fremdes zeigen.
pub fn vorschau_grund(mtm: MainThreadMarker) {
    let Some(schirm) = NSScreen::screens(mtm).iter().next() else { return };
    let f = schirm.frame();
    let w = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        f,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    unsafe { w.setReleasedWhenClosed(false) };
    w.setLevel(100);
    w.setBackgroundColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(0.93, 0.92, 0.90, 1.0)));
    w.setFrame_display(f, true);
    w.orderFrontRegardless();
    std::mem::forget(w);
}

#[cfg(test)]
mod tests {
    use super::sichtbar;

    #[test]
    fn anzeige_stufen() {
        assert_eq!(sichtbar("beides"), (true, true));
        assert_eq!(sichtbar("rahmen"), (false, true));
        assert_eq!(sichtbar("feld"), (true, false));
        assert_eq!(sichtbar("nichts"), (false, false));
        assert_eq!(sichtbar(""), (true, true), "alte Einstellungen ohne Wert zeigen alles");
    }
}
