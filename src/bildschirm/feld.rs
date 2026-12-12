//! Das Anzeigefeld unten in der Mitte: dunkle Fläche, roter Punkt, „Hört zu“ mit
//! Laufzeit; bei der Erkennung läuft ein grüner Balken, am Ende steht „✓ Fertig“.
use objc2::rc::Retained;
use objc2_app_kit::NSFont;
use objc2_core_foundation::{CFType, CGFloat};
use objc2_foundation::{NSString, NSPoint};
use objc2_quartz_core::{kCAAlignmentCenter, kCAAlignmentLeft, CALayer, CATextLayer};

use super::hilfen::{als_objekt, durchlaufen, flaeche, hex, pendeln, rechteck, sanft, sofort};
use super::rand::GRUEN;

const BREITE: f64 = 220.0;
const HOEHE: f64 = 56.0;
const ABSTAND_UNTEN: f64 = 56.0;
const SCHRIFT: f64 = 16.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modus {
    Aus,
    Hoert,
    Stumm,
    Erkennt,
    Fertig,
    Satz,
}

fn text(schrift: Retained<NSFont>, farbe: u32, alpha: f64, massstab: f64) -> Retained<CATextLayer> {
    let t = CATextLayer::new();
    unsafe { t.setFont(Some(&*(&*schrift as *const NSFont as *const CFType))) };
    t.setFontSize(SCHRIFT as CGFloat);
    t.setForegroundColor(Some(&hex(farbe, alpha)));
    t.setContentsScale(massstab as CGFloat);
    t
}

fn setzen(t: &CATextLayer, s: &str) {
    unsafe { t.setString(Some(als_objekt(&*NSString::from_str(s)))) };
}

pub struct Feld {
    pub wurzel: Retained<CALayer>,
    punkt: Retained<CALayer>,
    titel: Retained<CATextLayer>,
    uhr: Retained<CATextLayer>,
    spur: Retained<CALayer>,
    balken: Retained<CALayer>,
    haken: Retained<CATextLayer>,
    satz: Retained<CATextLayer>,
    pub modus: Modus,
    schirm_breite: f64,
}

impl Feld {
    pub fn neu(schirm_breite: f64, massstab: f64) -> Self {
        // Theo dunkel: Fläche #111114, Rahmen #37373b, Radius 4
        let wurzel = flaeche(rechteck(0.0, ABSTAND_UNTEN, BREITE, HOEHE), &hex(0x111114, 0.96), 4.0);
        wurzel.setBorderWidth(1.0);
        wurzel.setBorderColor(Some(&hex(0x37373b, 1.0)));
        wurzel.setShadowOpacity(0.35);
        wurzel.setShadowRadius(15.0);
        wurzel.setShadowOffset(objc2_foundation::NSSize::new(0.0, -10.0));
        wurzel.setOpacity(0.0);

        let punkt = flaeche(rechteck(44.0, 22.0, 12.0, 12.0), &hex(0xff5248, 1.0), 6.0);
        wurzel.addSublayer(&punkt);

        let titel = text(NSFont::systemFontOfSize_weight(SCHRIFT, 0.3), 0xffffff, 1.0, massstab);
        titel.setFrame(rechteck(66.0, 15.0, 90.0, 22.0));
        titel.setAlignmentMode(unsafe { kCAAlignmentLeft });
        setzen(&titel, "Hört zu");
        wurzel.addSublayer(&titel);
        let uhr = text(NSFont::monospacedDigitSystemFontOfSize_weight(SCHRIFT, 0.0), 0xffffff, 0.85, massstab);
        uhr.setFrame(rechteck(66.0 + 76.0, 15.0, 60.0, 22.0));
        uhr.setAlignmentMode(unsafe { kCAAlignmentLeft });
        setzen(&uhr, "0:00");
        wurzel.addSublayer(&uhr);

        let spur = flaeche(rechteck(22.0, 26.0, BREITE - 44.0, 4.0), &hex(0xffffff, 0.14), 2.0);
        spur.setMasksToBounds(true);
        spur.setOpacity(0.0);
        let balken = flaeche(rechteck(0.0, 0.0, (BREITE - 44.0) * 0.34, 4.0), &hex(GRUEN, 1.0), 2.0);
        spur.addSublayer(&balken);
        wurzel.addSublayer(&spur);

        let haken = text(NSFont::systemFontOfSize_weight(SCHRIFT, 0.3), 0xffffff, 1.0, massstab);
        haken.setFrame(rechteck(0.0, 15.0, BREITE, 22.0));
        haken.setAlignmentMode(unsafe { kCAAlignmentCenter });
        setzen(&haken, "✓ Fertig");
        haken.setOpacity(0.0);
        wurzel.addSublayer(&haken);

        let satz = text(NSFont::systemFontOfSize(13.0), 0xffffff, 1.0, massstab);
        satz.setFontSize(13.0);
        satz.setAlignmentMode(unsafe { kCAAlignmentCenter });
        satz.setWrapped(true);
        satz.setOpacity(0.0);
        wurzel.addSublayer(&satz);

        Self { wurzel, punkt, titel, uhr, spur, balken, haken, satz, modus: Modus::Aus, schirm_breite }
    }

    fn breite_setzen(&self, breite: f64, hoehe: f64) {
        let x = ((self.schirm_breite - breite) / 2.0).round();
        self.wurzel.setFrame(rechteck(x, ABSTAND_UNTEN, breite, hoehe));
    }

    fn einblenden(&self) {
        sofort(|| self.wurzel.setPosition(NSPoint::new(self.wurzel.position().x, self.wurzel.position().y - 14.0)));
        sanft(0.36, || {
            self.wurzel.setOpacity(1.0);
            self.wurzel.setPosition(NSPoint::new(self.wurzel.position().x, self.wurzel.position().y + 14.0));
        });
    }

    pub fn hoert(&mut self, sekunden: u32) {
        if self.modus != Modus::Hoert && self.modus != Modus::Stumm {
            sofort(|| {
                self.breite_setzen(BREITE, HOEHE);
                self.punkt.setOpacity(1.0);
                self.punkt.setBackgroundColor(Some(&hex(0xff5248, 1.0)));
                self.titel.setOpacity(1.0);
                self.uhr.setOpacity(1.0);
                self.spur.setOpacity(0.0);
                self.haken.setOpacity(0.0);
                self.satz.setOpacity(0.0);
            });
            setzen(&self.titel, "Hört zu");
            self.titel.setForegroundColor(Some(&hex(0xffffff, 1.0)));
            pendeln(&self.punkt, "transform.scale", 1.0, 0.62, 0.7, "atmen");
            self.einblenden();
        }
        self.modus = Modus::Hoert;
        setzen(&self.titel, "Hört zu");
        self.titel.setForegroundColor(Some(&hex(0xffffff, 1.0)));
        setzen(&self.uhr, &format!("{}:{:02}", sekunden / 60, sekunden % 60));
    }

    /// Kein Ton vom Mikrofon: Bernstein, sofort sichtbar
    pub fn stumm(&mut self, sekunden: u32) {
        if self.modus == Modus::Aus {
            self.hoert(sekunden);
        }
        self.modus = Modus::Stumm;
        setzen(&self.titel, "Kein Ton");
        self.titel.setForegroundColor(Some(&hex(0xffb340, 1.0)));
        setzen(&self.uhr, &format!("{}:{:02}", sekunden / 60, sekunden % 60));
    }

    pub fn erkennt(&mut self) {
        if self.modus == Modus::Erkennt {
            return;
        }
        if self.modus == Modus::Aus {
            sofort(|| self.breite_setzen(BREITE, HOEHE));
            self.einblenden();
        }
        self.modus = Modus::Erkennt;
        sanft(0.15, || {
            self.punkt.setOpacity(0.0);
            self.titel.setOpacity(0.0);
            self.uhr.setOpacity(0.0);
            self.haken.setOpacity(0.0);
            self.spur.setOpacity(1.0);
        });
        self.punkt.removeAnimationForKey(&NSString::from_str("atmen"));
        let breite = BREITE - 44.0;
        durchlaufen(&self.balken, "position.x", -breite * 0.17, breite * 1.17, 1.1, "laufen");
    }

    pub fn fertig(&mut self) {
        if self.modus == Modus::Aus {
            sofort(|| self.breite_setzen(BREITE, HOEHE));
            self.einblenden();
        }
        self.modus = Modus::Fertig;
        sanft(0.12, || {
            self.punkt.setOpacity(0.0);
            self.titel.setOpacity(0.0);
            self.uhr.setOpacity(0.0);
            self.spur.setOpacity(0.0);
            self.satz.setOpacity(0.0);
            self.haken.setOpacity(1.0);
        });
    }

    /// Fehler oder Hinweis: ein Satz, das Feld wird breiter und bei Bedarf höher
    pub fn satz(&mut self, s: &str) {
        let neu = self.modus == Modus::Aus;
        self.modus = Modus::Satz;
        let breite = 320.0;
        setzen(&self.satz, s);
        sofort(|| {
            self.satz.setFrame(rechteck(16.0, 0.0, breite - 32.0, 20.0));
            let hoch = self.satz.preferredFrameSize().height.ceil().max(18.0);
            let hoehe = (hoch + 28.0).max(HOEHE);
            self.satz.setFrame(rechteck(16.0, (hoehe - hoch) / 2.0, breite - 32.0, hoch));
            self.breite_setzen(breite, hoehe);
        });
        if neu {
            self.einblenden();
        } else {
            sanft(0.2, || self.wurzel.setOpacity(1.0));
        }
        sanft(0.15, || {
            self.punkt.setOpacity(0.0);
            self.titel.setOpacity(0.0);
            self.uhr.setOpacity(0.0);
            self.spur.setOpacity(0.0);
            self.haken.setOpacity(0.0);
            self.satz.setOpacity(1.0);
        });
    }

    pub fn aus(&mut self) {
        if self.modus == Modus::Aus {
            return;
        }
        self.modus = Modus::Aus;
        sanft(0.3, || self.wurzel.setOpacity(0.0));
        self.punkt.removeAnimationForKey(&NSString::from_str("atmen"));
        self.balken.removeAnimationForKey(&NSString::from_str("laufen"));
    }
}
