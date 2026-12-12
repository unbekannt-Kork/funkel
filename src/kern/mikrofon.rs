//! Freigabe fürs Mikrofon und Wachhalten während der Aufnahme.
//!
//! Die Freigabe wird beim Start erfragt, nicht erst mitten im ersten Diktat; ist sie
//! einmal erteilt, bleibt sie bei dieser Signatur bestehen. Während einer Aufnahme
//! hält Funkel den Mac wach (sonst legt macOS Programm und Mikrofon nach einer Weile
//! schlafen) und meldet sich beim System als Arbeit an, die nicht gedrosselt wird.
use block2::RcBlock;
use objc2::runtime::{AnyClass, Bool};
use objc2::msg_send;
use objc2_foundation::{ns_string, NSString};

#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {}

/// 0 = nicht gefragt, 1 = gesperrt, 2 = verweigert, 3 = erlaubt
pub fn status() -> isize {
    let Some(klasse) = AnyClass::get(c"AVCaptureDevice") else { return -1 };
    unsafe { msg_send![klasse, authorizationStatusForMediaType: ns_string!("soun")] }
}

pub fn status_text() -> &'static str {
    match status() {
        0 => "noch nicht gefragt",
        1 => "gesperrt",
        2 => "verweigert",
        3 => "erlaubt",
        _ => "unbekannt",
    }
}

/// Fragt einmal nach, wenn noch nie gefragt wurde. Meldet das Ergebnis ins Protokoll.
pub fn freigabe_anfragen() {
    let Some(klasse) = AnyClass::get(c"AVCaptureDevice") else { return };
    if status() != 0 {
        return;
    }
    let antwort = RcBlock::new(|erteilt: Bool| {
        crate::daten::protokoll(&format!("Mikrofon-Freigabe {}", if erteilt.as_bool() { "erteilt" } else { "abgelehnt" }));
    });
    unsafe {
        let _: () = msg_send![klasse, requestAccessForMediaType: ns_string!("soun"), completionHandler: &*antwort];
    }
}

/// Hält den Mac wach und das Programm ungedrosselt, solange das Objekt lebt
/// (NSActivityUserInitiated schließt „System nicht schlafen legen“ ein).
pub struct Wachhalter(objc2::rc::Retained<objc2::runtime::AnyObject>);

impl Wachhalter {
    pub fn neu(grund: &str) -> Option<Self> {
        let info = objc2_foundation::NSProcessInfo::processInfo();
        let optionen: u64 = 0x00FF_FFFF;
        let g = NSString::from_str(grund);
        let aktivitaet: Option<objc2::rc::Retained<objc2::runtime::AnyObject>> =
            unsafe { msg_send![&*info, beginActivityWithOptions: optionen, reason: &*g] };
        aktivitaet.map(Self)
    }
}

// Die Aktivität ist ein Zählmarken-Objekt des Systems und von jedem Faden aus beendbar.
unsafe impl Send for Wachhalter {}
unsafe impl Sync for Wachhalter {}

impl Drop for Wachhalter {
    fn drop(&mut self) {
        let info = objc2_foundation::NSProcessInfo::processInfo();
        unsafe {
            let _: () = msg_send![&*info, endActivity: &*self.0];
        }
    }
}
