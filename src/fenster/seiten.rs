//! Die drei Seiten des Fensters: Diktate, Einstellungen, Wörterbuch.
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{msg_send, sel};
use objc2_app_kit::{NSComboBox, NSScrollView, NSSwitch, NSTextView, NSControlStateValueOn};
use objc2_foundation::{MainThreadMarker, NSArray, NSString};

use super::bausteine::*;
use crate::kern::ablage;
use crate::{daten, tasten};

pub const RAND_INNEN: f64 = 44.0;

pub struct Seite {
    pub ansicht: Retained<Flaeche>,
    /// Texte der Verlaufszeilen, Nummer = Klick 1000 + Index
    pub texte: Vec<String>,
    pub woerterbuch: Option<Retained<NSTextView>>,
}

fn ohne(ansicht: Retained<Flaeche>) -> Seite {
    Seite { ansicht, texte: vec![], woerterbuch: None }
}

fn kopf(mtm: MainThreadMarker, s: &Flaeche, w: f64, titel: &str, unter: &str) {
    s.addSubview(&text(mtm, titel, &Schrift::titel(30.0), TEXT, rahmen(RAND_INNEN, 32.0, w - 2.0 * RAND_INNEN - 200.0, 38.0)));
    let u = text(mtm, unter, &Schrift::text(14.0, false), ZWEIT, rahmen(RAND_INNEN, 74.0, w - 2.0 * RAND_INNEN, 20.0));
    u.setAutoresizingMask(masken(true, false));
    s.addSubview(&u);
}

fn abschnitt(mtm: MainThreadMarker, s: &Flaeche, w: f64, y: f64, name: &str) -> f64 {
    let k = Flaeche::neu(mtm, RAND_INNEN, y, w - 2.0 * RAND_INNEN, 30.0);
    k.linie_unten(TEXT, 2.0);
    k.setAutoresizingMask(masken(true, false));
    k.addSubview(&text(mtm, name, &Schrift::titel(14.0), ZWEIT, rahmen(0.0, 0.0, 400.0, 22.0)));
    s.addSubview(&k);
    y + 30.0
}

/// Gefüllter Hauptknopf in Markenlila, Zeichen links, Verb mit Gegenstand
pub fn hauptknopf(mtm: MainThreadMarker, zeichen_name: &str, s: &str, x: f64, y: f64, b: f64, nr: isize) -> Retained<Flaeche> {
    let k = Flaeche::neu(mtm, x, y, b, 44.0);
    k.fuellen(LILA).rund(4.0).klickbar(nr);
    k.addSubview(&zeichen(mtm, zeichen_name, 0xffffff, 16.0, 12.0, 20.0));
    k.addSubview(&text(mtm, s, &Schrift::text(14.0, true), 0xffffff, rahmen(44.0, 12.0, b - 56.0, 20.0)));
    k
}

fn verweis(mtm: MainThreadMarker, s: &str, x: f64, y: f64, b: f64, nr: isize) -> Retained<Flaeche> {
    let v = Flaeche::neu(mtm, x, y, b, 24.0);
    v.klickbar(nr);
    let t = text(mtm, s, &Schrift::text(14.0, true), LILA, rahmen(0.0, 2.0, b, 20.0));
    rechtsbuendig(&t);
    v.addSubview(&t);
    v
}

fn dauer(sek: u32) -> String {
    format!("{}:{:02}", sek / 60, sek % 60)
}

fn erste_woerter(t: &str) -> String {
    let w: Vec<&str> = t.split_whitespace().take(7).collect();
    let mut s = w.join(" ");
    if t.split_whitespace().count() > 7 {
        s.push_str(" …");
    }
    s
}

pub fn diktate(mtm: MainThreadMarker, w: f64, h: f64) -> Seite {
    let s = Flaeche::neu(mtm, 0.0, 0.0, w, h);
    s.setAutoresizingMask(masken(true, false) | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
    let taste = daten::laden().taste.unwrap_or_else(tasten::standard_taste);
    kopf(mtm, &s, w, "Diktate", &format!("Zweimal {} tippen, sprechen, wieder zweimal tippen. Ein Klick auf eine Zeile kopiert den Text.", tasten::tasten_name(taste)));
    let knopf = hauptknopf(mtm, "mic", "Diktat starten", w - RAND_INNEN - 190.0, 36.0, 190.0, 10);
    knopf.setAutoresizingMask(masken(false, true));
    s.addSubview(&knopf);

    let alle = ablage::eintraege(None, 80);
    let heute = chrono::Local::now().format("%d.%m.").to_string();
    let gestern = (chrono::Local::now() - chrono::Duration::days(1)).format("%d.%m.").to_string();
    let von_heute: Vec<_> = alle.iter().filter(|e| e.zeit.starts_with(&heute) && e.text.as_deref().is_some_and(|t| !t.is_empty())).collect();
    let summe: u32 = von_heute.iter().map(|e| e.sekunden).sum();
    let laengste = alle.iter().map(|e| e.sekunden).max().unwrap_or(0);
    for (i, (zahl, name)) in [(von_heute.len().to_string(), "Diktate heute"), (dauer(summe), "Aufnahmezeit heute"), (dauer(laengste), "längstes Diktat")].iter().enumerate() {
        let x = RAND_INNEN + i as f64 * 190.0;
        s.addSubview(&text(mtm, zahl, &Schrift::titel(30.0), TEXT, rahmen(x, 112.0, 180.0, 38.0)));
        s.addSubview(&text(mtm, name, &Schrift::text(13.0, false), LEISE, rahmen(x, 150.0, 180.0, 18.0)));
    }

    let liste_y = 188.0;
    let bl = NSScrollView::new(mtm);
    bl.setFrame(rahmen(0.0, liste_y, w, h - liste_y));
    bl.setAutoresizingMask(masken(true, false) | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
    bl.setHasVerticalScroller(true);
    bl.setDrawsBackground(false);
    let dok = Flaeche::neu(mtm, 0.0, 0.0, w, 100.0);
    dok.setAutoresizingMask(masken(true, false));
    let mut y = 0.0;
    let mut texte = vec![];
    let mut tag = String::new();
    if alle.iter().all(|e| e.sekunden == 0) {
        dok.addSubview(&text(mtm, "Noch kein Diktat. Zweimal die Taste tippen und sprechen, dann erscheint der Text hier.", &Schrift::text(15.0, false), ZWEIT, rahmen(RAND_INNEN, 12.0, w - 2.0 * RAND_INNEN, 20.0)));
        y = 44.0;
    }
    for e in alle.iter().filter(|e| e.sekunden > 0) {
        let (datum, uhr) = e.zeit.split_once(' ').unwrap_or(("", &e.zeit));
        if datum != tag {
            tag = datum.to_string();
            let name = if datum == heute { "Heute".to_string() } else if datum == gestern { "Gestern".to_string() } else { datum.to_string() };
            y += if y > 0.0 { 32.0 } else { 0.0 };
            y = abschnitt(mtm, &dok, w, y, &name);
        }
        let zeile = Flaeche::neu(mtm, RAND_INNEN, y, w - 2.0 * RAND_INNEN, 68.0);
        zeile.linie_unten(FEIN, 1.0);
        zeile.setAutoresizingMask(masken(true, false));
        let br = w - 2.0 * RAND_INNEN;
        let (kopf_text, unter, st, farbe_st) = match e.text.as_deref() {
            None => ("Nicht fertig erkannt".to_string(), "Aufnahme liegt auf der Platte.".to_string(), "Unfertig", 0x8a5a00),
            Some("") => ("Nichts erkannt".to_string(), "Mikrofon stumm oder zu leise.".to_string(), "Leer", ROT),
            Some(t) => (erste_woerter(t), t.replace('\n', " "), "Fertig", GRUEN),
        };
        zeile.addSubview(&text(mtm, uhr, &Schrift::ziffern(13.0), LEISE, rahmen(0.0, 24.0, 60.0, 18.0)));
        let t1 = text(mtm, &kopf_text, &Schrift::text(15.0, true), TEXT, rahmen(76.0, 14.0, br - 76.0 - 160.0, 20.0));
        t1.setAutoresizingMask(masken(true, false));
        let t2 = text(mtm, &unter, &Schrift::text(14.0, false), ZWEIT, rahmen(76.0, 36.0, br - 76.0 - 160.0, 20.0));
        t2.setAutoresizingMask(masken(true, false));
        let d = text(mtm, &dauer(e.sekunden), &Schrift::ziffern(14.0), ZWEIT, rahmen(br - 150.0, 24.0, 56.0, 18.0));
        rechtsbuendig(&d);
        d.setAutoresizingMask(masken(false, true));
        let sm = text(mtm, st, &Schrift::text(13.0, true), farbe_st, rahmen(br - 84.0, 24.0, 84.0, 18.0));
        rechtsbuendig(&sm);
        sm.setAutoresizingMask(masken(false, true));
        for v in [&t1, &t2, &d, &sm] {
            zeile.addSubview(v);
        }
        if let Some(t) = e.text.as_deref().filter(|t| !t.is_empty()) {
            zeile.klickbar(1000 + texte.len() as isize);
            texte.push(t.to_string());
        } else if e.text.is_none() {
            zeile.klickbar(15);
        }
        dok.addSubview(&zeile);
        y += 68.0;
    }
    dok.setFrame(rahmen(0.0, 0.0, w, y + 24.0));
    bl.setDocumentView(Some(&dok));
    s.addSubview(&bl);
    Seite { ansicht: s, texte, woerterbuch: None }
}

fn zeile_mit_text(mtm: MainThreadMarker, s: &Flaeche, w: f64, y: f64, sym: &str, titel: &str, unter: &str) -> Retained<Flaeche> {
    let z = Flaeche::neu(mtm, RAND_INNEN, y, w - 2.0 * RAND_INNEN, 72.0);
    z.linie_unten(FEIN, 1.0);
    z.setAutoresizingMask(masken(true, false));
    z.addSubview(&zeichen(mtm, sym, ZWEIT, 0.0, 26.0, 20.0));
    let ty = if unter.is_empty() { 26.0 } else { 14.0 };
    z.addSubview(&text(mtm, titel, &Schrift::text(15.0, true), TEXT, rahmen(36.0, ty, 360.0, 20.0)));
    if !unter.is_empty() {
        z.addSubview(&text(mtm, unter, &Schrift::text(13.0, false), ZWEIT, rahmen(36.0, 36.0, 420.0, 18.0)));
    }
    s.addSubview(&z);
    z
}

fn wahlfeld(mtm: MainThreadMarker, ziel: &AnyObject, tag: isize, werte: &[&str], aktuell: usize, x: f64) -> Retained<NSComboBox> {
    let c = NSComboBox::new(mtm);
    let namen: Vec<Retained<NSString>> = werte.iter().map(|w| NSString::from_str(w)).collect();
    let feld: Retained<NSArray<NSString>> = NSArray::from_retained_slice(&namen);
    let feld: &NSArray<AnyObject> = unsafe { &*(&*feld as *const NSArray<NSString> as *const NSArray<AnyObject>) };
    unsafe { c.addItemsWithObjectValues(feld) };
    c.selectItemAtIndex(aktuell as isize);
    c.setEditable(false);
    c.setTag(tag);
    unsafe {
        c.setTarget(Some(ziel));
        c.setAction(Some(sel!(geaendert:)));
    }
    c.setFrame(rahmen(x, 22.0, 210.0, 28.0));
    c.setAutoresizingMask(masken(false, true));
    c
}

fn schalter(mtm: MainThreadMarker, ziel: &AnyObject, tag: isize, an: bool, x: f64) -> Retained<NSSwitch> {
    let sw = NSSwitch::new(mtm);
    sw.setState(if an { NSControlStateValueOn } else { 0 });
    sw.setTag(tag);
    unsafe {
        sw.setTarget(Some(ziel));
        sw.setAction(Some(sel!(geaendert:)));
    }
    sw.setFrame(rahmen(x, 22.0, 40.0, 24.0));
    sw.setAutoresizingMask(masken(false, true));
    sw
}

pub const SPRACHEN: [(&str, &str); 3] = [("auto", "Automatisch"), ("de", "Deutsch"), ("en", "Englisch")];
pub const FRISTEN: [(u32, &str); 4] = [(1, "1 Tag"), (7, "7 Tage"), (30, "30 Tage"), (0, "Unbegrenzt")];

pub fn einstellungen(mtm: MainThreadMarker, w: f64, h: f64, ziel: &AnyObject) -> Seite {
    let s = Flaeche::neu(mtm, 0.0, 0.0, w, h);
    s.setAutoresizingMask(masken(true, false) | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
    kopf(mtm, &s, w, "Einstellungen", "Änderungen gelten sofort.");
    let e = daten::laden();
    let rechts = w - 2.0 * RAND_INNEN;
    let mut y = abschnitt(mtm, &s, w, 118.0, "Diktat");
    let taste = e.taste.unwrap_or_else(tasten::standard_taste);
    let z = zeile_mit_text(mtm, &s, w, y, "keyboard", "Taste", "Zweimal tippen startet. Beenden: siehe unten.");
    let feld = Flaeche::neu(mtm, rechts - 210.0 - 90.0, 20.0, 150.0, 32.0);
    feld.umrandet(FELD);
    feld.setAutoresizingMask(masken(false, true));
    feld.addSubview(&text(mtm, &tasten::tasten_name(taste), &Schrift::text(15.0, false), TEXT, rahmen(12.0, 6.0, 130.0, 20.0)));
    z.addSubview(&feld);
    let v = verweis(mtm, "Ändern →", rechts - 80.0, 24.0, 80.0, 11);
    v.setAutoresizingMask(masken(false, true));
    z.addSubview(&v);
    y += 72.0;
    let z = zeile_mit_text(mtm, &s, w, y, "globe", "Sprache", "Automatisch erkennt Deutsch oder Englisch.");
    let i = SPRACHEN.iter().position(|(k, _)| *k == e.sprache).unwrap_or(0);
    z.addSubview(&wahlfeld(mtm, ziel, 3, &SPRACHEN.map(|x| x.1), i, rechts - 210.0));
    y += 72.0;
    let z = zeile_mit_text(mtm, &s, w, y, "doc.on.clipboard", "Text sofort einfügen", "Aus: der Text liegt nur in der Zwischenablage.");
    z.addSubview(&schalter(mtm, ziel, 1, e.einfuegen, rechts - 40.0));
    y += 72.0;
    let z = zeile_mit_text(mtm, &s, w, y, "speaker.wave.2", "Ton, wenn fertig", "");
    z.addSubview(&schalter(mtm, ziel, 2, e.ton, rechts - 40.0));
    y += 72.0;
    let z = zeile_mit_text(mtm, &s, w, y, "hand.tap", "Zum Beenden doppelt tippen", "Aus: ein einzelner Tipp beendet das Diktat.");
    z.addSubview(&schalter(mtm, ziel, 5, e.beenden_doppelt, rechts - 40.0));
    y += 72.0;
    let z = zeile_mit_text(mtm, &s, w, y, "mic", "Mikrofon", "Automatisch nimmt Bluetooth zuletzt, damit die Musik klar bleibt.");
    let namen = crate::kern::aufnahme::mikrofon_namen();
    let mut liste: Vec<&str> = vec!["Automatisch"];
    liste.extend(namen.iter().map(|n| n.as_str()));
    let i = namen.iter().position(|n| *n == e.mikrofon).map_or(0, |p| p + 1);
    z.addSubview(&wahlfeld(mtm, ziel, 6, &liste, i, rechts - 210.0));
    y += 72.0 + 32.0;
    y = abschnitt(mtm, &s, w, y, "Daten und Freigaben");
    let z = zeile_mit_text(mtm, &s, w, y, "clock", "Aufnahmen aufbewahren", "Ton und Text bleiben nur auf diesem Mac.");
    let i = FRISTEN.iter().position(|(t, _)| *t == e.aufbewahren_tage).unwrap_or(1);
    z.addSubview(&wahlfeld(mtm, ziel, 4, &FRISTEN.map(|x| x.1), i, rechts - 210.0));
    y += 72.0;
    let z = zeile_mit_text(mtm, &s, w, y, "checkmark.shield", "Freigaben", "Bedienungshilfen für die Taste, Mikrofon für den Ton.");
    let ok = tasten::freigabe();
    let st = text(mtm, if ok { "Erteilt" } else { "Fehlt" }, &Schrift::text(14.0, true), if ok { GRUEN } else { ROT }, rahmen(rechts - 220.0, 26.0, 130.0, 20.0));
    rechtsbuendig(&st);
    st.setAutoresizingMask(masken(false, true));
    z.addSubview(&st);
    let v = verweis(mtm, "Öffnen →", rechts - 80.0, 24.0, 80.0, 12);
    v.setAutoresizingMask(masken(false, true));
    z.addSubview(&v);
    ohne(s)
}

pub fn woerterbuch(mtm: MainThreadMarker, w: f64, h: f64) -> Seite {
    let s = Flaeche::neu(mtm, 0.0, 0.0, w, h);
    s.setAutoresizingMask(masken(true, false) | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
    kopf(mtm, &s, w, "Wörterbuch", "Ein Begriff pro Zeile: Namen und Fachwörter, die richtig geschrieben werden sollen.");
    let knopf = hauptknopf(mtm, "checkmark", "Wörterbuch speichern", w - RAND_INNEN - 230.0, 36.0, 230.0, 13);
    knopf.setAutoresizingMask(masken(false, true));
    s.addSubview(&knopf);
    let bl = NSTextView::scrollableTextView(mtm);
    bl.setFrame(rahmen(RAND_INNEN, 118.0, w - 2.0 * RAND_INNEN, h - 118.0 - 32.0));
    bl.setAutoresizingMask(masken(true, false) | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
    bl.setBorderType(objc2_app_kit::NSBorderType::LineBorder);
    let tv: Option<Retained<NSTextView>> = unsafe { msg_send![&*bl, documentView] };
    if let Some(tv) = &tv {
        tv.setString(&NSString::from_str(&std::fs::read_to_string(daten::woerterbuch_datei()).unwrap_or_default()));
        tv.setFont(Some(&Schrift::text(15.0, false)));
    }
    s.addSubview(&bl);
    Seite { ansicht: s, texte: vec![], woerterbuch: tv }
}
