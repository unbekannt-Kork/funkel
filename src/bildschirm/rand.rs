//! Der leuchtende Farbrand um den Bildschirm (wie Apple Intelligence) und die
//! grüne Kante während der Erkennung. Beides sind Core-Animation-Ebenen: ein
//! drehender Kegelverlauf, ausgeschnitten durch eine Maske, die nur aus den vier
//! Ecken eines kleinen Bildes besteht und auf Bildschirmgröße gedehnt wird.
use objc2::rc::Retained;
use objc2_core_foundation::{CFRetained, CGFloat};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGImage, CGImageAlphaInfo,
};
use objc2_foundation::{NSArray, NSPoint};
use objc2_quartz_core::{kCAGradientLayerConic, CAGradientLayer, CALayer};

use super::hilfen::{als_objekt, durchlaufen, hex, pendeln, rechteck, sanft};

/// Ein Radius für Farbrand und grüne Kante, damit das Band rundum gleich dick ist
pub const RADIUS: f64 = 28.0;
/// Sichtbare Breite und Weichzeichner in Punkten: kurz breit, dann schmal
const SCHMAL: (f64, f64) = (11.0, 14.0);
const BREIT: (f64, f64) = (17.0, 20.0);
pub const GRUEN: u32 = 0x3fbf7f;

/// Das Maskenbild: ein Rechteck mit rundem Rand, dessen Band nach innen weich ausläuft.
/// Es ist so klein, dass nur die Ecken darin liegen; die Mitte wird gedehnt.
fn maske_bild(band: f64, weich: f64, massstab: f64) -> Option<CFRetained<CGImage>> {
    let k = RADIUS + band + weich + 6.0; // halbe Kantenlänge in Punkten
    let px = (2.0 * k * massstab).ceil() as usize;
    let mut daten = vec![0u8; px * px * 4];
    let halb = px as f64 / 2.0;
    let r = RADIUS * massstab;
    let (b, w) = (band * massstab, weich * massstab);
    for y in 0..px {
        for x in 0..px {
            let (qx, qy) = ((x as f64 + 0.5 - halb).abs() - (halb - r), (y as f64 + 0.5 - halb).abs() - (halb - r));
            let aussen = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
            let tiefe = -aussen; // Abstand vom runden Außenrand nach innen
            let rand = (tiefe + 0.5).clamp(0.0, 1.0); // glatte Außenkante
            let t = ((tiefe - (b - w / 2.0)) / w).clamp(0.0, 1.0);
            let innen = 1.0 - t * t * (3.0 - 2.0 * t);
            let a = (rand * innen * 255.0).round() as u8;
            let i = (y * px + x) * 4;
            daten[i..i + 4].copy_from_slice(&[a, a, a, a]); // vormultipliziertes Weiß
        }
    }
    let raum = CGColorSpace::new_device_rgb()?;
    let ctx = unsafe {
        CGBitmapContextCreate(
            daten.as_mut_ptr().cast(),
            px,
            px,
            8,
            px * 4,
            Some(&raum),
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }?;
    CGBitmapContextCreateImage(Some(&ctx))
}

fn maske(band: (f64, f64), massstab: f64, breite: f64, hoehe: f64) -> Retained<CALayer> {
    let m = CALayer::new();
    m.setFrame(rechteck(0.0, 0.0, breite, hoehe));
    if let Some(bild) = maske_bild(band.0, band.1, massstab) {
        unsafe { m.setContents(Some(als_objekt(&*bild))) };
    }
    let mitte = 1.0 / 2.0; // die Mitte (ein Bildpunkt breit) wird gedehnt
    let schmal = 1.0 / (2.0 * (RADIUS + band.0 + band.1 + 6.0) * massstab);
    m.setContentsScale(massstab as CGFloat);
    m.setContentsCenter(rechteck(mitte - schmal, mitte - schmal, 2.0 * schmal, 2.0 * schmal));
    m
}

/// Zwei Verläufe übereinander: kühl immer, warm je nach Lautstärke
fn kegel(seite: f64, warm: bool) -> Retained<CAGradientLayer> {
    let g = CAGradientLayer::new();
    g.setFrame(rechteck(0.0, 0.0, seite, seite));
    g.setType(unsafe { kCAGradientLayerConic });
    g.setStartPoint(NSPoint::new(0.5, 0.5));
    g.setEndPoint(NSPoint::new(0.5, 1.0));
    let (blau, violett, pink, orange, rot, lila) =
        (hex(0x8d9fff, 1.0), hex(0xbc82f3, 1.0), hex(0xf5b9ea, 1.0), hex(0xffba71, 1.0), hex(0xff6778, 1.0), hex(0xc686ff, 1.0));
    let folge: [&objc2_core_graphics::CGColor; 7] = if warm {
        [&orange, &rot, &pink, &orange, &lila, &rot, &orange]
    } else {
        [&blau, &violett, &pink, &orange, &rot, &lila, &blau]
    };
    let objekte: Vec<&objc2::runtime::AnyObject> = folge.iter().map(|c| als_objekt(*c)).collect();
    unsafe { g.setColors(Some(&NSArray::from_slice(&objekte))) };
    durchlaufen(&g, "transform.rotation.z", 0.0, -std::f64::consts::TAU, 5.0, "drehen");
    if warm {
        g.setOpacity(0.0);
    }
    g
}

pub struct Rand {
    pub wurzel: Retained<CALayer>,
    schmal: Retained<CALayer>,
    breit: Retained<CALayer>,
    warm: Vec<Retained<CAGradientLayer>>,
    pub kante: Retained<CALayer>,
    stufe_schmal: bool,
}

impl Rand {
    pub fn neu(breite: f64, hoehe: f64, massstab: f64) -> Self {
        let wurzel = CALayer::new();
        wurzel.setFrame(rechteck(0.0, 0.0, breite, hoehe));
        wurzel.setOpacity(0.0);
        let seite = breite.hypot(hoehe).ceil();
        let mut warm = Vec::new();
        let mut band = |maßen: (f64, f64)| {
            let b = CALayer::new();
            b.setFrame(rechteck(0.0, 0.0, breite, hoehe));
            unsafe { b.setMask(Some(&maske(maßen, massstab, breite, hoehe))) };
            b.setMasksToBounds(true);
            for w in [false, true] {
                let k = kegel(seite, w);
                k.setPosition(NSPoint::new(breite / 2.0, hoehe / 2.0));
                if w {
                    warm.push(k.clone());
                }
                b.addSublayer(&k);
            }
            wurzel.addSublayer(&b);
            b
        };
        let breit = band(BREIT);
        let schmal = band(SCHMAL);
        schmal.setOpacity(0.0);
        // Grüne Kante: dieselbe Form wie der Farbrand, 8 Punkte dick
        let kante = CALayer::new();
        kante.setFrame(rechteck(0.0, 0.0, breite, hoehe));
        kante.setCornerRadius(RADIUS as CGFloat);
        kante.setBorderWidth(8.0);
        kante.setBorderColor(Some(&hex(GRUEN, 1.0)));
        kante.setOpacity(0.0);
        Self { wurzel, schmal, breit, warm, kante, stufe_schmal: false }
    }

    /// Farbrand an: kurz breit; `schmal_jetzt` blendet in die schmale Stufe über.
    pub fn an(&mut self) {
        self.stufe_schmal = false;
        sanft(0.0, || {
            self.breit.setOpacity(1.0);
            self.schmal.setOpacity(0.0);
        });
        sanft(0.35, || self.wurzel.setOpacity(1.0));
        sanft(0.2, || self.kante.setOpacity(0.0));
    }

    pub fn schmal_jetzt(&mut self) {
        if self.stufe_schmal {
            return;
        }
        self.stufe_schmal = true;
        // Neue Stufe sofort darunter, die alte blendet darüber aus: nie dunkler beim Wechsel
        self.schmal.setOpacity(1.0);
        self.schmal.setZPosition(0.0);
        self.breit.setZPosition(1.0);
        sanft(0.6, || self.breit.setOpacity(0.0));
    }

    pub fn pegel(&self, wert: f32) {
        sanft(0.12, || self.warm.iter().for_each(|w| w.setOpacity(wert.clamp(0.0, 1.0))));
    }

    /// Farbrand weg, grüne Kante atmet bis der Text da ist
    pub fn erkennt(&self) {
        sanft(0.35, || self.wurzel.setOpacity(0.0));
        sanft(0.26, || self.kante.setOpacity(1.0));
        pendeln(&self.kante, "opacity", 1.0, 0.55, 1.6, "atmen");
    }

    pub fn aus(&self, schnell: bool) {
        sanft(if schnell { 0.35 } else { 0.9 }, || self.wurzel.setOpacity(0.0));
        sanft(0.48, || self.kante.setOpacity(0.0));
        self.kante.removeAnimationForKey(&objc2_foundation::NSString::from_str("atmen"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maske_hat_rand_aber_keine_mitte() {
        let bild = maske_bild(7.0, 12.0, 1.0).expect("Bild");
        let px = CGImage::width(Some(&bild));
        assert_eq!(px, (2.0 * (RADIUS + 7.0 + 12.0 + 6.0)) as usize);
        assert!(CGImage::height(Some(&bild)) == px);
    }
}
