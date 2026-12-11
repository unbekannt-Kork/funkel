//! Kleine Bausteine für das Fenster: eine Fläche, die Linien und Farbe zeichnet und
//! Klicks meldet, dazu Hilfen für Text, Zeichen und Farben. Gestaltung nach dem CRM:
//! hell, Linien statt Kästen, Markenlila als einziger Akzent.
use std::cell::Cell;
use std::sync::OnceLock;

use objc2::rc::Retained;
use objc2::{define_class, msg_send, AnyThread, DefinedClass, MainThreadOnly};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSBezierPath, NSColor, NSEvent, NSFont, NSImage, NSImageView, NSLineBreakMode,
    NSTextAlignment, NSTextField, NSView,
};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};

pub type Rgba = [f64; 4];

pub const TEXT: u32 = 0x17171a;
pub const ZWEIT: u32 = 0x4a4a50;
pub const LEISE: u32 = 0x6a6969;
pub const FEIN: u32 = 0xdcd9d1;
pub const LILA: u32 = 0x24205f;
pub const ROT: u32 = 0xbf3c26;
pub const GRUEN: u32 = 0x277850;
pub const STILL: u32 = 0xf3f1ec;
pub const AKTIV: u32 = 0xf0efea;
pub const FELD: u32 = 0x8c887e;

pub fn rgba(hex: u32) -> Rgba {
    [((hex >> 16) & 255) as f64 / 255.0, ((hex >> 8) & 255) as f64 / 255.0, (hex & 255) as f64 / 255.0, 1.0]
}

pub fn farbe(hex: u32) -> Retained<NSColor> {
    let c = rgba(hex);
    NSColor::colorWithSRGBRed_green_blue_alpha(c[0], c[1], c[2], 1.0)
}

fn setzen(c: Rgba) {
    NSColor::colorWithSRGBRed_green_blue_alpha(c[0], c[1], c[2], c[3]).set();
}

#[derive(Default)]
pub struct FlaecheDaten {
    fuell: Cell<Option<Rgba>>,
    unten: Cell<Option<(Rgba, f64)>>,
    links: Cell<Option<(Rgba, f64)>>,
    rahmen: Cell<Option<Rgba>>,
    ecke: Cell<f64>,
    klick: Cell<isize>,
}

/// Wer Klicks auf Flächen bekommt (Nummer der Fläche)
pub static KLICK: OnceLock<Box<dyn Fn(isize) + Send + Sync>> = OnceLock::new();

define_class!(
    #[unsafe(super = NSView)]
    #[thread_kind = MainThreadOnly]
    #[ivars = FlaecheDaten]
    pub struct Flaeche;

    unsafe impl NSObjectProtocol for Flaeche {}

    impl Flaeche {
        #[unsafe(method(isFlipped))]
        fn ist_oben_links(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn erster_klick(&self, _e: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn maus(&self, _e: &NSEvent) {
            let k = self.ivars().klick.get();
            if k != 0 {
                if let Some(f) = KLICK.get() {
                    f(k);
                }
            }
        }

        #[unsafe(method(drawRect:))]
        fn zeichnen(&self, _r: NSRect) {
            let d = self.ivars();
            let b = self.bounds();
            if let Some(f) = d.fuell.get() {
                setzen(f);
                if d.ecke.get() > 0.0 {
                    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(b, d.ecke.get(), d.ecke.get()).fill();
                } else {
                    NSBezierPath::fillRect(b);
                }
            }
            if let Some((c, st)) = d.unten.get() {
                setzen(c);
                NSBezierPath::fillRect(NSRect::new(NSPoint::new(0.0, b.size.height - st), NSSize::new(b.size.width, st)));
            }
            if let Some((c, st)) = d.links.get() {
                setzen(c);
                NSBezierPath::fillRect(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(st, b.size.height)));
            }
            if let Some(c) = d.rahmen.get() {
                setzen(c);
                let p = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
                    NSRect::new(NSPoint::new(0.5, 0.5), NSSize::new(b.size.width - 1.0, b.size.height - 1.0)),
                    4.0,
                    4.0,
                );
                p.setLineWidth(1.0);
                p.stroke();
            }
        }
    }
);

impl Flaeche {
    pub fn neu(mtm: MainThreadMarker, x: f64, y: f64, b: f64, h: f64) -> Retained<Self> {
        let roh = Self::alloc(mtm).set_ivars(FlaecheDaten::default());
        let v: Retained<Self> = unsafe { msg_send![super(roh), init] };
        v.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(b, h)));
        v
    }

    pub fn fuellen(&self, hex: u32) -> &Self {
        self.ivars().fuell.set(Some(rgba(hex)));
        self
    }
    pub fn linie_unten(&self, hex: u32, staerke: f64) -> &Self {
        self.ivars().unten.set(Some((rgba(hex), staerke)));
        self
    }
    pub fn kante_links(&self, hex: u32, staerke: f64) -> &Self {
        self.ivars().links.set(Some((rgba(hex), staerke)));
        self
    }
    pub fn umrandet(&self, hex: u32) -> &Self {
        self.ivars().rahmen.set(Some(rgba(hex)));
        self
    }
    pub fn rund(&self, radius: f64) -> &Self {
        self.ivars().ecke.set(radius);
        self
    }
    pub fn klickbar(&self, nummer: isize) -> &Self {
        self.ivars().klick.set(nummer);
        self
    }
}

pub fn masken(breit: bool, rechts: bool) -> NSAutoresizingMaskOptions {
    let mut m = NSAutoresizingMaskOptions::empty();
    if breit {
        m |= NSAutoresizingMaskOptions::ViewWidthSizable;
    }
    if rechts {
        m |= NSAutoresizingMaskOptions::ViewMinXMargin;
    }
    m
}

pub struct Schrift;

impl Schrift {
    /// Archivo (aus dem Programmpaket geladen), sonst die Systemschrift
    pub fn titel(groesse: f64) -> Retained<NSFont> {
        NSFont::fontWithName_size(&NSString::from_str("ArchivoRoman-Bold"), groesse)
            .unwrap_or_else(|| NSFont::boldSystemFontOfSize(groesse))
    }
    pub fn text(groesse: f64, fett: bool) -> Retained<NSFont> {
        if fett {
            NSFont::systemFontOfSize_weight(groesse, 0.3)
        } else {
            NSFont::systemFontOfSize(groesse)
        }
    }
    pub fn ziffern(groesse: f64) -> Retained<NSFont> {
        NSFont::monospacedDigitSystemFontOfSize_weight(groesse, 0.0)
    }
}

/// Text in einer Zeile, abgeschnitten mit „…“ wenn er nicht passt.
pub fn text(mtm: MainThreadMarker, s: &str, font: &NSFont, hex: u32, rahmen: NSRect) -> Retained<NSTextField> {
    let t = NSTextField::labelWithString(&NSString::from_str(s), mtm);
    t.setFont(Some(font));
    t.setTextColor(Some(&farbe(hex)));
    t.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    t.setFrame(rahmen);
    t
}

pub fn rechtsbuendig(t: &NSTextField) {
    t.setAlignment(NSTextAlignment::Right);
}

/// Strichzeichen aus den Systemsymbolen, in der Textfarbe
pub fn zeichen(mtm: MainThreadMarker, name: &str, hex: u32, x: f64, y: f64, groesse: f64) -> Retained<NSImageView> {
    let bild = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None);
    let v = NSImageView::imageViewWithImage(&bild.unwrap_or_default(), mtm);
    v.setContentTintColor(Some(&farbe(hex)));
    v.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(groesse, groesse)));
    v
}

pub fn rahmen(x: f64, y: f64, b: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(b, h))
}

/// Bild aus dem Programmpaket (Ordner „Resources“), z. B. das Funkel-Logo
pub fn bild_aus_paket(mtm: MainThreadMarker, name: &str, x: f64, y: f64, groesse: f64) -> Option<Retained<NSImageView>> {
    let pfad = std::env::current_exe().ok()?.parent()?.parent()?.join("Resources").join(name);
    let bild = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(pfad.to_str()?))?;
    let v = NSImageView::imageViewWithImage(&bild, mtm);
    v.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(groesse, groesse)));
    Some(v)
}
