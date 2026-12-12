//! macOS: Tastatur zusätzlich über die Hardware-Schnittstelle (IOHID) lesen.
//! Hält ein Programm die „sichere Eingabe“ (jedes Textfeld in Claude oder Chrome),
//! sieht der normale Abgriff keine Taste mehr. IOHID bleibt offen; Funkel kann
//! dann weiter starten und stoppen, nur nicht mehr den Tastendruck verschlucken.
#![allow(non_upper_case_globals, non_snake_case)]
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Once;

use super::Rueckruf;

/// (Mac-Tastencode, HID-Nutzungscode auf Seite 7). Nur Tasten, die als Auslöser taugen.
const TABELLE: &[(u32, u32)] = &[
    (0, 0x04), (1, 0x16), (2, 0x07), (3, 0x09), (4, 0x0B), (5, 0x0A), (6, 0x1D), (7, 0x1B),
    (8, 0x06), (9, 0x19), (10, 0x64), (11, 0x05), (12, 0x14), (13, 0x1A), (14, 0x08), (15, 0x15),
    (16, 0x1C), (17, 0x17), (18, 0x1E), (19, 0x1F), (20, 0x20), (21, 0x21), (22, 0x23), (23, 0x22),
    (24, 0x2E), (25, 0x26), (26, 0x24), (27, 0x2D), (28, 0x25), (29, 0x27), (30, 0x30), (31, 0x12),
    (32, 0x18), (33, 0x2F), (34, 0x0C), (35, 0x13), (36, 0x28), (37, 0x0F), (38, 0x0D), (39, 0x34),
    (40, 0x0E), (41, 0x33), (42, 0x31), (43, 0x36), (44, 0x38), (45, 0x11), (46, 0x10), (47, 0x37),
    (48, 0x2B), (49, 0x2C), (50, 0x35), (51, 0x2A), (53, 0x29),
    (122, 0x3A), (120, 0x3B), (99, 0x3C), (118, 0x3D), (96, 0x3E), (97, 0x3F), (98, 0x40),
    (100, 0x41), (101, 0x42), (109, 0x43), (103, 0x44), (111, 0x45),
    (105, 0x68), (107, 0x69), (113, 0x6A), (106, 0x6B), (64, 0x6C), (79, 0x6D), (80, 0x6E), (90, 0x6F),
];

pub fn tastencode(nutzung: u32) -> Option<u32> {
    TABELLE.iter().find(|(_, n)| *n == nutzung).map(|(c, _)| *c)
}

#[cfg(test)]
pub fn nutzung(code: u32) -> Option<u32> {
    TABELLE.iter().find(|(c, _)| *c == code).map(|(_, n)| *n)
}

/// Bit je Zusatztaste (links und rechts zusammen): Strg, Umschalt, Option, Cmd
pub fn zusatz_bit(nutzung: u32) -> Option<u32> {
    match nutzung {
        0xE0 | 0xE4 => Some(1),
        0xE1 | 0xE5 => Some(2),
        0xE2 | 0xE6 => Some(4),
        0xE3 | 0xE7 => Some(8),
        _ => None,
    }
}

type Manager = *mut c_void;

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOHIDManagerCreate(alloc: *const c_void, optionen: u32) -> Manager;
    fn IOHIDManagerSetDeviceMatching(m: Manager, abgleich: *const c_void);
    fn IOHIDManagerRegisterInputValueCallback(
        m: Manager,
        rueckruf: extern "C" fn(*mut c_void, i32, *mut c_void, *mut c_void),
        kontext: *mut c_void,
    );
    fn IOHIDManagerScheduleWithRunLoop(m: Manager, schleife: *mut c_void, modus: *const c_void);
    fn IOHIDManagerOpen(m: Manager, optionen: u32) -> i32;
    fn IOHIDValueGetElement(wert: *mut c_void) -> *mut c_void;
    fn IOHIDValueGetIntegerValue(wert: *mut c_void) -> isize;
    fn IOHIDElementGetUsagePage(element: *mut c_void) -> u32;
    fn IOHIDElementGetUsage(element: *mut c_void) -> u32;
    fn IOHIDCheckAccess(art: u32) -> u32;
    fn IOHIDRequestAccess(art: u32) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRunLoopGetCurrent() -> *mut c_void;
    fn CFRunLoopRun();
    static kCFRunLoopCommonModes: *const c_void;
}

const SEITE_TASTATUR: u32 = 7;
const EINGABEUEBERWACHUNG: u32 = 1; // kIOHIDRequestTypeListenEvent
const ERTEILT: u32 = 0; // kIOHIDAccessTypeGranted
const NOCH_NICHT_GEFRAGT: u32 = 2; // kIOHIDAccessTypeUnknown

static RUECKRUF: AtomicUsize = AtomicUsize::new(0);
static ZUSATZ: AtomicU32 = AtomicU32::new(0);
static START: Once = Once::new();

extern "C" fn wert_rueckruf(_kontext: *mut c_void, _ergebnis: i32, _sender: *mut c_void, wert: *mut c_void) {
    unsafe {
        let element = IOHIDValueGetElement(wert);
        if IOHIDElementGetUsagePage(element) != SEITE_TASTATUR {
            return;
        }
        let nutzung = IOHIDElementGetUsage(element);
        let unten = IOHIDValueGetIntegerValue(wert) != 0;
        if let Some(bit) = zusatz_bit(nutzung) {
            if unten { ZUSATZ.fetch_or(bit, Ordering::SeqCst) } else { ZUSATZ.fetch_and(!bit, Ordering::SeqCst) };
            return;
        }
        if !unten {
            return;
        }
        let (Some(code), f) = (tastencode(nutzung), RUECKRUF.load(Ordering::SeqCst)) else { return };
        if f == 0 {
            return;
        }
        // Nur einspringen, wenn der normale Abgriff blind ist (gesperrte Eingabe, abgeschalteter
        // oder hängender Abgriff). Sonst sieht er die Taste selbst und kann sie verschlucken.
        std::thread::sleep(std::time::Duration::from_millis(30));
        if super::mac::abgriff_sah(code) {
            return;
        }
        let f: Rueckruf = std::mem::transmute(f);
        f(code, ZUSATZ.load(Ordering::SeqCst) != 0, false);
    }
}

/// Startet das Mitlesen über die Hardware (einmal je Programmlauf). `false` = keine
/// Freigabe „Eingabeüberwachung“; dann fragt macOS einmal nach.
pub fn starten(rueckruf: Rueckruf) -> bool {
    RUECKRUF.store(rueckruf as usize, Ordering::SeqCst);
    unsafe {
        let stand = IOHIDCheckAccess(EINGABEUEBERWACHUNG);
        match stand {
            ERTEILT => {}
            NOCH_NICHT_GEFRAGT => {
                IOHIDRequestAccess(EINGABEUEBERWACHUNG);
                return false;
            }
            _ => return false,
        }
    }
    START.call_once(|| {
        let _ = std::thread::Builder::new().name("funkel-hid".into()).spawn(|| unsafe {
            let m = IOHIDManagerCreate(std::ptr::null(), 0);
            IOHIDManagerSetDeviceMatching(m, std::ptr::null());
            IOHIDManagerRegisterInputValueCallback(m, wert_rueckruf, std::ptr::null_mut());
            IOHIDManagerScheduleWithRunLoop(m, CFRunLoopGetCurrent(), kCFRunLoopCommonModes);
            // Öffnen kann kurz nach dem Start oder nach einer neuen Freigabe scheitern: weiter versuchen
            let mut versuche = 0u32;
            loop {
                let r = IOHIDManagerOpen(m, 0);
                if r == 0 {
                    break;
                }
                if versuche.is_multiple_of(12) {
                    crate::daten::protokoll(&format!("Hardware-Tastatur: Öffnen scheitert (Code {r:#x}), neuer Versuch jede Sekunde, später alle 5 s"));
                    IOHIDRequestAccess(EINGABEUEBERWACHUNG);
                }
                versuche += 1;
                std::thread::sleep(std::time::Duration::from_secs(if versuche < 10 { 1 } else { 5 }));
            }
            crate::daten::protokoll("Hardware-Tastatur wird mitgelesen (für gesperrte Eingabe)");
            CFRunLoopRun();
        });
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taste_unter_escape_wird_gefunden() {
        // ISO (deutsch): ^ = Mac-Code 10 = HID 0x64; ANSI: ` = 50 = 0x35
        assert_eq!(tastencode(0x64), Some(10));
        assert_eq!(tastencode(0x35), Some(50));
    }

    #[test]
    fn tabelle_ist_eindeutig() {
        for (i, (c, n)) in TABELLE.iter().enumerate() {
            for (c2, n2) in &TABELLE[i + 1..] {
                assert!(c != c2 && n != n2, "doppelt: {c}/{n}");
            }
            assert_eq!(nutzung(*c), Some(*n));
        }
    }

    #[test]
    fn zusatztasten_links_und_rechts() {
        assert_eq!(zusatz_bit(0xE3), zusatz_bit(0xE7));
        assert_eq!(zusatz_bit(0x04), None);
    }
}
