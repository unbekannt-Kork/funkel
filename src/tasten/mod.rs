//! Tastatur: Doppeltipp-Logik, Abgriff des Systems, Hardware-Mitlesen.
pub mod ausloeser;
mod hid;
mod mac;
mod zusatz;

pub use mac::{
    abgriff_taub, abgriff_wach_halten, tot_merken, einfuegen, freigabe, freigabe_anfragen, freigabe_oeffnen, standard_taste,
    tasten_name, ton_fertig,
};

/// Rückruf des Abgriffs: (Tastencode, mit Zusatztaste, gehalten) → verschlucken?
pub type Rueckruf = fn(u32, bool, bool) -> bool;
