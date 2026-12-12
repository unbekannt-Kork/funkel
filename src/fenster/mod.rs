//! Das Fenster: links die Seitenleiste, rechts die Seite. Hell, Archivo, Linien statt
//! Kästen, Markenlila als einziger Akzent (Gestaltung nach dem CRM).
mod bausteine;
mod seiten;

use std::cell::RefCell;
use std::time::Duration;

use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, MainThreadOnly};
use objc2_app_kit::{NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSApplication, NSBackingStoreType, NSWindow, NSWindowStyleMask};
use objc2_foundation::{MainThreadMarker, NSObject, NSObjectProtocol, NSSize, NSString};

use crate::anzeige::{self, Aktion, Zeigt};
use bausteine::*;
use seiten::{Seite, FRISTEN, SPRACHEN};

const SEITENLEISTE: f64 = 232.0;
const NAMEN: [(&str, &str); 3] = [("Diktate", "text.alignleft"), ("Einstellungen", "slider.horizontal.3"), ("Wörterbuch", "character.book.closed")];

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    struct Ziel;

    unsafe impl NSObjectProtocol for Ziel {}

    impl Ziel {
        #[unsafe(method(geaendert:))]
        fn geaendert(&self, sender: &AnyObject) {
            let tag: isize = unsafe { msg_send![sender, tag] };
            let auswahl: isize = unsafe { msg_send![sender, indexOfSelectedItem] };
            match tag {
                1 => anzeige::tue(Aktion::Einfuegen),
                2 => anzeige::tue(Aktion::Ton),
                3 => anzeige::tue(Aktion::Sprache(SPRACHEN[auswahl.clamp(0, 2) as usize].0)),
                4 => anzeige::tue(Aktion::Aufbewahren(FRISTEN[auswahl.clamp(0, 3) as usize].0)),
                5 => anzeige::tue(Aktion::BeendenDoppelt),
                6 => anzeige::tue(Aktion::Mikrofon(auswahl.max(0) as usize)),
                _ => {}
            }
        }
    }
);

struct Fenster {
    fenster: Retained<NSWindow>,
    wurzel: Retained<Flaeche>,
    leiste: Retained<Flaeche>,
    host: Retained<Flaeche>,
    ziel: Retained<Ziel>,
    seite: usize,
    aktuell: Option<Seite>,
}

thread_local! {
    static FENSTER: RefCell<Option<Fenster>> = const { RefCell::new(None) };
}

#[link(name = "CoreText", kind = "framework")]
extern "C" {
    fn CTFontManagerRegisterFontsForURL(url: *const std::ffi::c_void, bereich: u32, fehler: *mut *const std::ffi::c_void) -> bool;
}

/// Archivo aus dem Programmpaket, nur für dieses Programm
pub fn schriften_laden() {
    use core_foundation::base::TCFType;
    let Some(ordner) = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.parent()?.join("Resources"))) else { return };
    for datei in ["archivo-normal.ttf", "archivo-fett.ttf"] {
        if let Some(url) = core_foundation::url::CFURL::from_path(ordner.join(datei), false) {
            unsafe { CTFontManagerRegisterFontsForURL(url.as_concrete_TypeRef() as *const _, 1, std::ptr::null_mut()) };
        }
    }
}

fn leiste_bauen(mtm: MainThreadMarker, leiste: &Flaeche, gewaehlt: usize) {
    for v in leiste.subviews().iter() {
        v.removeFromSuperview();
    }
    match bild_aus_paket(mtm, "logo.png", 20.0, 16.0, 36.0) {
        Some(logo) => leiste.addSubview(&logo),
        None => leiste.addSubview(&zeichen(mtm, "mic", LILA, 24.0, 22.0, 24.0)),
    }
    leiste.addSubview(&text(mtm, "Funkel", &Schrift::titel(20.0), TEXT, rahmen(64.0, 22.0, 150.0, 26.0)));
    for (i, (name, sym)) in NAMEN.iter().enumerate() {
        let p = Flaeche::neu(mtm, 0.0, 72.0 + i as f64 * 44.0, SEITENLEISTE, 44.0);
        p.klickbar(1 + i as isize);
        if i == gewaehlt {
            p.fuellen(AKTIV).kante_links(LILA, 3.0);
        }
        p.addSubview(&zeichen(mtm, sym, if i == gewaehlt { TEXT } else { ZWEIT }, 24.0, 12.0, 20.0));
        p.addSubview(&text(mtm, name, &Schrift::text(15.0, i == gewaehlt), if i == gewaehlt { TEXT } else { ZWEIT }, rahmen(56.0, 12.0, 160.0, 20.0)));
        leiste.addSubview(&p);
    }
    let fuss = text(mtm, &format!("Version {}\nLäuft offline auf diesem Mac", env!("CARGO_PKG_VERSION")), &Schrift::text(13.0, false), LEISE, rahmen(24.0, 0.0, 200.0, 36.0));
    fuss.setMaximumNumberOfLines(2);
    fuss.setFrame(rahmen(24.0, leiste.bounds().size.height - 56.0, 200.0, 36.0));
    fuss.setAutoresizingMask(objc2_app_kit::NSAutoresizingMaskOptions::ViewMinYMargin);
    leiste.addSubview(&fuss);
}

fn seite_zeigen(mtm: MainThreadMarker, n: usize) {
    FENSTER.with(|f| {
        let mut f = f.borrow_mut();
        let Some(f) = f.as_mut() else { return };
        for v in f.host.subviews().iter() {
            v.removeFromSuperview();
        }
        let (w, h) = (f.host.bounds().size.width, f.host.bounds().size.height);
        let ziel: &AnyObject = &f.ziel;
        let seite = match n {
            0 => seiten::diktate(mtm, w, h),
            1 => seiten::einstellungen(mtm, w, h, ziel),
            _ => seiten::woerterbuch(mtm, w, h),
        };
        f.host.addSubview(&seite.ansicht);
        f.seite = n;
        f.aktuell = Some(seite);
        leiste_bauen(mtm, &f.leiste, n);
        f.wurzel.setNeedsDisplay(true);
    });
}

/// Öffnet das Fenster (oder holt es nach vorn).
pub fn oeffnen(mtm: MainThreadMarker) {
    let schon = FENSTER.with(|f| f.borrow().is_some());
    if !schon {
        let rahmen_f = rahmen(0.0, 0.0, 1040.0, 940.0);
        let stil = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable | NSWindowStyleMask::Resizable;
        let fenster = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), rahmen_f, stil, NSBackingStoreType::Buffered, false) };
        unsafe { fenster.setReleasedWhenClosed(false) };
        fenster.setTitle(&NSString::from_str("Funkel"));
        fenster.setMinSize(NSSize::new(860.0, 520.0));
        // Hell, auch wenn der Mac dunkel eingestellt ist: Schalter und Felder passen zur Gestaltung
        fenster.setAppearance(NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua }).as_deref());
        let wurzel = Flaeche::neu(mtm, 0.0, 0.0, 1040.0, 660.0);
        wurzel.fuellen(0xffffff);
        let leiste = Flaeche::neu(mtm, 0.0, 0.0, SEITENLEISTE, 660.0);
        leiste.fuellen(STILL);
        leiste.setAutoresizingMask(objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
        let host = Flaeche::neu(mtm, SEITENLEISTE, 0.0, 1040.0 - SEITENLEISTE, 660.0);
        host.setAutoresizingMask(masken(true, false) | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
        wurzel.addSubview(&leiste);
        wurzel.addSubview(&host);
        fenster.setContentView(Some(&wurzel));
        fenster.center();
        let ziel: Retained<Ziel> = unsafe { msg_send![Ziel::alloc(mtm), init] };
        let _ = KLICK.set(Box::new(|nr| {
            if let Some(mtm) = MainThreadMarker::new() {
                klick(mtm, nr);
            }
        }));
        FENSTER.with(|f| *f.borrow_mut() = Some(Fenster { fenster, wurzel, leiste, host, ziel, seite: 0, aktuell: None }));
        // Für Prüfläufe: FUNKEL_SEITE=1 startet auf der zweiten Seite
        let start = std::env::var("FUNKEL_SEITE").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        seite_zeigen(mtm, start);
    } else {
        aktualisieren(mtm);
    }
    FENSTER.with(|f| {
        if let Some(f) = f.borrow().as_ref() {
            f.fenster.makeKeyAndOrderFront(None);
        }
    });
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
}

/// Verlauf neu zeichnen, wenn das Fenster offen ist
pub fn aktualisieren(mtm: MainThreadMarker) {
    let n = FENSTER.with(|f| f.borrow().as_ref().filter(|f| f.fenster.isVisible() && f.seite == 0).map(|f| f.seite));
    if let Some(n) = n {
        seite_zeigen(mtm, n);
    }
}

/// Aus jedem Faden: ein Diktat ist dazugekommen
pub fn verlauf_neu() {
    DispatchQueue::main().exec_async(|| {
        if let Some(mtm) = MainThreadMarker::new() {
            aktualisieren(mtm);
        }
    });
}

fn hinweis(s: &str) {
    anzeige::melden(Zeigt::Hinweis(s.into()));
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(2));
        anzeige::melden(Zeigt::Bereit);
    });
}

fn klick(mtm: MainThreadMarker, nr: isize) {
    match nr {
        1..=3 => seite_zeigen(mtm, (nr - 1) as usize),
        10 => anzeige::tue(Aktion::Umschalten),
        11 => anzeige::tue(Aktion::TasteAendern),
        12 => anzeige::tue(Aktion::Freigabe),
        13 => {
            let text = FENSTER.with(|f| f.borrow().as_ref().and_then(|f| f.aktuell.as_ref()?.woerterbuch.as_ref().map(|t| t.string().to_string())));
            if let Some(t) = text {
                let _ = std::fs::create_dir_all(crate::daten::konfig_ordner());
                match std::fs::write(crate::daten::woerterbuch_datei(), t) {
                    Ok(()) => hinweis("Wörterbuch gespeichert"),
                    Err(e) => anzeige::melden(Zeigt::Fehler(format!("Wörterbuch: {e}"))),
                }
            }
        }
        15 => anzeige::tue(Aktion::Wiederherstellen),
        n if n >= 1000 => {
            let t = FENSTER.with(|f| f.borrow().as_ref().and_then(|f| f.aktuell.as_ref()?.texte.get((n - 1000) as usize).cloned()));
            if let Some(t) = t {
                if arboard::Clipboard::new().and_then(|mut c| c.set_text(t)).is_ok() {
                    hinweis("Text kopiert");
                }
            }
        }
        _ => {}
    }
}
