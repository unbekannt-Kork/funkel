//! Kleine Bausteine für Ebenen: Farben, Rechtecke, Animationen.
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_foundation::{CFRetained, CGFloat};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction, kCAMediaTimingFunctionEaseInEaseOut};

pub fn farbe(r: f64, g: f64, b: f64, a: f64) -> CFRetained<CGColor> {
    CGColor::new_srgb(r as CGFloat, g as CGFloat, b as CGFloat, a as CGFloat)
}

pub fn hex(rgb: u32, a: f64) -> CFRetained<CGColor> {
    farbe(((rgb >> 16) & 255) as f64 / 255.0, ((rgb >> 8) & 255) as f64 / 255.0, (rgb & 255) as f64 / 255.0, a)
}

pub fn rechteck(x: f64, y: f64, b: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(b, h))
}

/// Ein Core-Foundation-Wert als Objekt, wie ihn Ebenen-Eigenschaften nehmen.
pub fn als_objekt<T>(wert: &T) -> &AnyObject {
    unsafe { &*(wert as *const T as *const AnyObject) }
}

pub fn zahl(x: f64) -> Retained<NSNumber> {
    NSNumber::new_f64(x)
}

/// Neue Ebene mit Farbfläche
pub fn flaeche(rahmen: NSRect, grund: &CGColor, radius: f64) -> Retained<CALayer> {
    let e = CALayer::new();
    e.setFrame(rahmen);
    e.setBackgroundColor(Some(grund));
    e.setCornerRadius(radius as CGFloat);
    e
}

/// Endlos wiederholte Pendelbewegung eines Werts (Atmen, Pulsieren)
pub fn pendeln(ebene: &CALayer, pfad: &str, von: f64, nach: f64, sekunden: f64, schluessel: &str) {
    let a = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str(pfad)));
    unsafe {
        a.setFromValue(Some(&zahl(von)));
        a.setToValue(Some(&zahl(nach)));
    }
    a.setDuration(sekunden);
    a.setAutoreverses(true);
    a.setRepeatCount(f32::INFINITY);
    a.setTimingFunction(Some(&*unsafe { CAMediaTimingFunction::functionWithName(kCAMediaTimingFunctionEaseInEaseOut) }));
    ebene.addAnimation_forKey(&a, Some(&NSString::from_str(schluessel)));
}

/// Endlos wiederholter Durchlauf von `von` nach `nach`, danach von vorn
pub fn durchlaufen(ebene: &CALayer, pfad: &str, von: f64, nach: f64, sekunden: f64, schluessel: &str) {
    let a = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str(pfad)));
    unsafe {
        a.setFromValue(Some(&zahl(von)));
        a.setToValue(Some(&zahl(nach)));
    }
    a.setDuration(sekunden);
    a.setRepeatCount(f32::INFINITY);
    ebene.addAnimation_forKey(&a, Some(&NSString::from_str(schluessel)));
}

/// Werte in Sekunden animiert setzen: alles, was in `f` an Ebenen geändert wird.
pub fn sanft(sekunden: f64, f: impl FnOnce()) {
    objc2_quartz_core::CATransaction::begin();
    objc2_quartz_core::CATransaction::setAnimationDuration(sekunden);
    f();
    objc2_quartz_core::CATransaction::commit();
}

/// Werte sofort setzen, ohne Übergang
pub fn sofort(f: impl FnOnce()) {
    objc2_quartz_core::CATransaction::begin();
    objc2_quartz_core::CATransaction::setDisableActions(true);
    f();
    objc2_quartz_core::CATransaction::commit();
}
