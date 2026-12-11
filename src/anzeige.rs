//! Menüleiste und kleine Anzeige am unteren Rand, nativ (AppKit), ohne WebView.
//! Alle Fenster und Menüs gehören dem Hauptfaden; von anderen Fäden aus wird
//! nur `melden` aufgerufen, das die Arbeit dorthin schickt.
use std::cell::RefCell;
use std::sync::OnceLock;

use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, AnyThread, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEventMask, NSEventType, NSBackingStoreType, NSColor, NSControlStateValueOn, NSFont,
    NSImage, NSMenu, NSMenuDelegate, NSMenuItem, NSPanel, NSScreen, NSStatusBar, NSStatusItem, NSTextAlignment,
    NSTextField, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{
    ns_string, MainThreadMarker, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString,
};

/// Was die Anzeige gerade zeigt
#[derive(Clone, Debug, PartialEq)]
pub enum Zeigt {
    Bereit,
    Hoert { sekunden: u32, pegel: f32 },
    Stumm,
    Erkennt,
    Fertig,
    Fehler(String),
    Hinweis(String),
}

/// Menüpunkte, nach Nummer im Menü
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aktion {
    Sprache(&'static str),
    Einfuegen,
    Ton,
    TasteAendern,
    Verlauf,
    Protokoll,
    Woerterbuch,
    Freigabe,
    Modell,
    Wiederherstellen,
    Beenden,
    Fenster,
    Umschalten,
    Aufbewahren(u32),
}

const SPRACHEN: [(&str, &str); 3] = [("auto", "Automatisch (Deutsch, Englisch)"), ("de", "Deutsch"), ("en", "Englisch")];

impl Aktion {
    fn nummer(self) -> isize {
        match self {
            Aktion::Sprache(k) => 100 + SPRACHEN.iter().position(|(s, _)| *s == k).unwrap_or(0) as isize,
            Aktion::Einfuegen => 1,
            Aktion::Ton => 2,
            Aktion::TasteAendern => 3,
            Aktion::Verlauf => 4,
            Aktion::Protokoll => 5,
            Aktion::Woerterbuch => 6,
            Aktion::Freigabe => 7,
            Aktion::Modell => 8,
            Aktion::Wiederherstellen => 9,
            Aktion::Beenden => 10,
            Aktion::Fenster => 11,
            Aktion::Umschalten | Aktion::Aufbewahren(_) => 0,
        }
    }

    fn aus_nummer(n: isize) -> Option<Self> {
        Some(match n {
            100..=102 => Aktion::Sprache(SPRACHEN[(n - 100) as usize].0),
            1 => Aktion::Einfuegen,
            2 => Aktion::Ton,
            3 => Aktion::TasteAendern,
            4 => Aktion::Verlauf,
            5 => Aktion::Protokoll,
            6 => Aktion::Woerterbuch,
            7 => Aktion::Freigabe,
            8 => Aktion::Modell,
            9 => Aktion::Wiederherstellen,
            10 => Aktion::Beenden,
            11 => Aktion::Fenster,
            _ => return None,
        })
    }
}

/// Was das Menü beim Öffnen wissen muss
pub struct MenueStand {
    pub sprache: String,
    pub einfuegen: bool,
    pub ton: bool,
    pub taste: String,
    pub freigabe: bool,
    pub modell_fehlt: bool,
    /// z. B. „15:51, 2:30 min“, wenn eine Aufnahme unfertig liegt
    pub unfertig: Option<String>,
}

struct Anschluss {
    stand: Box<dyn Fn() -> MenueStand + Send + Sync>,
    aktion: Box<dyn Fn(Aktion) + Send + Sync>,
}

static ANSCHLUSS: OnceLock<Anschluss> = OnceLock::new();

/// Löst eine Aktion aus, als hätte man sie im Menü gewählt.
pub fn tue(a: Aktion) {
    if let Some(an) = ANSCHLUSS.get() {
        (an.aktion)(a);
    }
}

pub fn anschliessen(
    stand: impl Fn() -> MenueStand + Send + Sync + 'static,
    aktion: impl Fn(Aktion) + Send + Sync + 'static,
) {
    let _ = ANSCHLUSS.set(Anschluss { stand: Box::new(stand), aktion: Box::new(aktion) });
}

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    struct Menue;

    unsafe impl NSObjectProtocol for Menue {}

    unsafe impl NSMenuDelegate for Menue {
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menue: &NSMenu) {
            menue_fuellen(self, menue);
        }
    }

    impl Menue {
        #[unsafe(method(symbolKlick:))]
        fn symbol_klick(&self, _sender: &NSMenuItem) {
            symbol_gedrueckt(self.mtm());
        }

        #[unsafe(method(gewaehlt:))]
        fn gewaehlt(&self, punkt: &NSMenuItem) {
            if let (Some(a), Some(an)) = (Aktion::aus_nummer(punkt.tag()), ANSCHLUSS.get()) {
                (an.aktion)(a);
            }
        }
    }
);

struct Oberflaeche {
    symbol: Retained<NSStatusItem>,
    menue: Retained<NSMenu>,
    /// Der Menüpunkt-Empfänger; das Menü hält ihn nur schwach
    _menue: Retained<Menue>,
    feld: Retained<NSTextField>,
    tafel: Retained<NSPanel>,
}

thread_local! {
    static UI: RefCell<Option<Oberflaeche>> = const { RefCell::new(None) };
}

fn punkt(mtm: MainThreadMarker, ziel: &Menue, titel: &str, aktion: Option<Aktion>, haken: bool) -> Retained<NSMenuItem> {
    let p = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(titel),
            if aktion.is_some() { Some(sel!(gewaehlt:)) } else { None },
            ns_string!(""),
        )
    };
    if let Some(a) = aktion {
        unsafe { p.setTarget(Some(ziel)) };
        p.setTag(a.nummer());
    }
    if haken {
        p.setState(NSControlStateValueOn);
    }
    p
}

fn menue_fuellen(ziel: &Menue, menue: &NSMenu) {
    let mtm = ziel.mtm();
    menue.removeAllItems();
    let Some(an) = ANSCHLUSS.get() else { return };
    let s = (an.stand)();
    let neu = |titel: &str, a: Option<Aktion>, haken: bool| menue.addItem(&punkt(mtm, ziel, titel, a, haken));
    neu("Funkel öffnen …", Some(Aktion::Fenster), false);
    neu(&format!("Taste {}, zweimal tippen", s.taste), None, false);
    if !s.freigabe {
        neu("Freigabe fehlt: Bedienungshilfen öffnen …", Some(Aktion::Freigabe), false);
    }
    if s.modell_fehlt {
        neu("Sprachmodell laden (574 MB) …", Some(Aktion::Modell), false);
    }
    if let Some(u) = &s.unfertig {
        neu(&format!("Unfertige Aufnahme erkennen ({u})"), Some(Aktion::Wiederherstellen), false);
    }
    menue.addItem(&NSMenuItem::separatorItem(mtm));
    for (k, name) in SPRACHEN {
        neu(&format!("Sprache: {name}"), Some(Aktion::Sprache(k)), s.sprache == k);
    }
    menue.addItem(&NSMenuItem::separatorItem(mtm));
    neu("Text sofort einfügen", Some(Aktion::Einfuegen), s.einfuegen);
    neu("Ton, wenn fertig", Some(Aktion::Ton), s.ton);
    neu("Andere Taste wählen …", Some(Aktion::TasteAendern), false);
    menue.addItem(&NSMenuItem::separatorItem(mtm));
    neu("Aufnahmen zeigen", Some(Aktion::Verlauf), false);
    neu("Wörterbuch bearbeiten", Some(Aktion::Woerterbuch), false);
    neu("Protokoll zeigen", Some(Aktion::Protokoll), false);
    menue.addItem(&NSMenuItem::separatorItem(mtm));
    neu("Funkel beenden", Some(Aktion::Beenden), false);
}

/// Baut Menüleistensymbol und Anzeige. Nur im Hauptfaden.
pub fn aufbauen(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let symbol = NSStatusBar::systemStatusBar().statusItemWithLength(-1.0);
    let roh = Menue::alloc(mtm).set_ivars(());
    let menue_objekt: Retained<Menue> = unsafe { msg_send![super(roh), init] };
    let menue = NSMenu::new(mtm);
    menue.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*menue_objekt)));
    if let Some(knopf) = symbol.button(mtm) {
        unsafe {
            knopf.setTarget(Some(&menue_objekt));
            knopf.setAction(Some(sel!(symbolKlick:)));
        }
        knopf.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
    }

    let feld = NSTextField::labelWithString(ns_string!(""), mtm);
    feld.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(15.0, 0.3)));
    feld.setTextColor(Some(&NSColor::whiteColor()));
    feld.setAlignment(NSTextAlignment::Center);
    feld.setDrawsBackground(true);
    feld.setBackgroundColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(0.07, 0.07, 0.09, 0.92)));

    let tafel = {
        NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(220.0, 34.0)),
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { tafel.setReleasedWhenClosed(false) };
    tafel.setLevel(101); // über der Menüleiste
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
    tafel.setContentView(Some(&feld));

    UI.with(|u| *u.borrow_mut() = Some(Oberflaeche { symbol, menue, _menue: menue_objekt, feld, tafel }));
    zeichnen(mtm, &Zeigt::Bereit);
}

fn zeichnen(mtm: MainThreadMarker, z: &Zeigt) {
    UI.with(|u| {
        let u = u.borrow();
        let Some(ui) = u.as_ref() else { return };
        let (symbol, tafel_text, rot) = match z {
            Zeigt::Bereit => ("mic", None, false),
            Zeigt::Hoert { sekunden, pegel } => {
                let stufen = ["▁", "▂", "▃", "▄", "▅", "▆", "▇"];
                let n = ((pegel.sqrt() * 14.0).round() as usize).min(stufen.len() - 1);
                ("mic.fill", Some(format!("●  {}:{:02}   {}", sekunden / 60, sekunden % 60, stufen[n].repeat(3))), false)
            }
            Zeigt::Stumm => ("mic.slash", Some("Kein Ton vom Mikrofon".to_string()), true),
            Zeigt::Erkennt => ("waveform", Some("Erkennt …".to_string()), false),
            Zeigt::Fertig => ("checkmark", Some("✓  Fertig".to_string()), false),
            Zeigt::Fehler(t) => ("exclamationmark.triangle", Some(t.clone()), true),
            Zeigt::Hinweis(t) => ("mic", Some(t.clone()), false),
        };
        if let Some(knopf) = ui.symbol.button(mtm) {
            let eigenes = (symbol == "mic").then(eigenes_symbol).flatten();
            let bild = eigenes.or_else(|| {
                NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(symbol), Some(ns_string!("Funkel")))
            });
            if let Some(b) = &bild {
                b.setTemplate(true);
            }
            knopf.setImage(bild.as_deref());
            let farbe = if matches!(z, Zeigt::Hoert { .. }) || rot { Some(NSColor::systemRedColor()) } else { None };
            knopf.setContentTintColor(farbe.as_deref());
        }
        match tafel_text {
            None => ui.tafel.orderOut(None),
            Some(t) => {
                ui.feld.setStringValue(&NSString::from_str(&t));
                let grund = if rot {
                    NSColor::colorWithSRGBRed_green_blue_alpha(0.55, 0.08, 0.08, 0.95)
                } else {
                    NSColor::colorWithSRGBRed_green_blue_alpha(0.07, 0.07, 0.09, 0.92)
                };
                ui.feld.setBackgroundColor(Some(&grund));
                ui.feld.sizeToFit();
                let breite = (ui.feld.frame().size.width + 36.0).max(150.0);
                let hoehe = 34.0;
                let rahmen = NSScreen::mainScreen(mtm).map(|s| s.visibleFrame()).unwrap_or(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1440.0, 900.0)));
                let x = rahmen.origin.x + (rahmen.size.width - breite) / 2.0;
                let y = rahmen.origin.y + 48.0;
                ui.tafel.setFrame_display(NSRect::new(NSPoint::new(x, y), NSSize::new(breite, hoehe)), true);
                ui.feld.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(breite, hoehe)));
                ui.tafel.orderFrontRegardless();
            }
        }
    });
}

/// Das Funkel-Zeichen aus dem Programmpaket (einfarbige Vorlage, passt sich hell und dunkel an).
fn eigenes_symbol() -> Option<Retained<NSImage>> {
    let pfad = std::env::current_exe().ok()?.parent()?.parent()?.join("Resources/menueleiste.png");
    let bild = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(pfad.to_str()?));
    let bild = bild?;
    bild.setSize(NSSize::new(18.0, 18.0));
    Some(bild)
}

/// Linksklick auf das Symbol öffnet das Fenster, Rechtsklick das Menü.
fn symbol_gedrueckt(mtm: MainThreadMarker) {
    let rechts = NSApplication::sharedApplication(mtm)
        .currentEvent()
        .is_some_and(|e| matches!(e.r#type(), NSEventType::RightMouseUp | NSEventType::RightMouseDown));
    if !rechts {
        return crate::fenster::oeffnen(mtm);
    }
    UI.with(|u| {
        if let Some(ui) = u.borrow().as_ref() {
            ui.symbol.setMenu(Some(&ui.menue));
            if let Some(k) = ui.symbol.button(mtm) {
                unsafe { k.performClick(None) };
            }
            ui.symbol.setMenu(None);
        }
    });
}

/// Aus jedem Faden: Fenster öffnen.
pub fn fenster_oeffnen() {
    DispatchQueue::main().exec_async(|| {
        if let Some(mtm) = MainThreadMarker::new() {
            crate::fenster::oeffnen(mtm);
        }
    });
}

/// Aus jedem Faden: zeigt den Zustand.
pub fn melden(z: Zeigt) {
    DispatchQueue::main().exec_async(move || {
        if let Some(mtm) = MainThreadMarker::new() {
            zeichnen(mtm, &z);
        }
    });
}

/// Aus jedem Faden: Programm beenden.
pub fn beenden() {
    DispatchQueue::main().exec_async(|| {
        if let Some(mtm) = MainThreadMarker::new() {
            NSApplication::sharedApplication(mtm).terminate(None);
        }
    });
}

/// Lässt die Ereignisschleife laufen; kehrt nicht zurück.
pub fn laufen(mtm: MainThreadMarker) {
    NSApplication::sharedApplication(mtm).run();
}

#[allow(dead_code)]
fn _typen(_: &AnyObject) {}
