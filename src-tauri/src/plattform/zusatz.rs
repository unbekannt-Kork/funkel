//! Halbe Tastenkombinationen ergänzen.
//!
//! Logi Options+ schickt eine Mausbelegung „Cmd+V“ als einzelnes V, an dem
//! Cmd nur als Merkmal hängt; die Cmd-Taste selbst wird nie gedrückt. Manche
//! Programme achten auf die gedrückte Taste und tippen dann ein nacktes „v“
//! (Louis, 09.12.2026, nachgemessen: Tastatur Cmd↓ V Cmd↑, Maus nur V mit Merkmal).
//! Funkel sieht jeden Anschlag und schickt solche Anschläge vollständig neu:
//! Zusatztasten drücken, Taste, Zusatztasten loslassen.

pub const SHIFT: u64 = 0x0002_0000;
pub const CONTROL: u64 = 0x0004_0000;
pub const OPTION: u64 = 0x0008_0000;
pub const COMMAND: u64 = 0x0010_0000;

/// Zusatztaste und ihr Tastencode (linke Taste), in Drückreihenfolge
const TASTEN: [(u64, u16); 4] = [(CONTROL, 59), (OPTION, 58), (SHIFT, 56), (COMMAND, 55)];

/// Welche Zusatztasten müssen vor diesem Anschlag gedrückt werden?
///
/// * `merkmale`: Zusatztasten, die am Anschlag hängen
/// * `gedrueckt`: Zusatztasten, die das System gerade für gedrückt hält
/// * `prozess`: Absender; 0 = echte Tastatur
///
/// Leer = Anschlag durchlassen. Nur künstliche Anschläge mit mindestens Cmd,
/// Ctrl oder Option werden ergänzt; Shift allein ist ein Großbuchstabe.
pub fn fehlende(merkmale: u64, gedrueckt: u64, prozess: i64) -> Vec<(u64, u16)> {
    if prozess == 0 || merkmale & (COMMAND | CONTROL | OPTION) == 0 {
        return Vec::new();
    }
    TASTEN.iter().copied().filter(|(m, _)| merkmale & m != 0 && gedrueckt & m == 0).collect()
}

/// Maustasten ohne Zusatz: Logi Options+ schickt Cmd+C/V/A manchmal als
/// nackten Buchstaben über ein künstliches Tastaturgerät, Cmd fehlt dann ganz
/// (09.12.2026, 11 von 11 Fehlversuchen). Eine F-Taste ohne Zusatz kann nichts
/// verlieren: die Maus schickt F17/F18/F19, Funkel macht Cmd+C/V/A daraus.
/// Rückgabe: Buchstabentaste, die mit Cmd geschickt wird.
pub fn ersatz(code: u16, merkmale: u64) -> Option<u16> {
    if merkmale & (SHIFT | CONTROL | OPTION | COMMAND) != 0 {
        return None;
    }
    match code {
        64 => Some(8), // F17 → C
        79 => Some(9), // F18 → V
        80 => Some(0), // F19 → A
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f17_f18_f19_werden_kopieren_einfuegen_alles() {
        assert_eq!(ersatz(64, 0), Some(8), "F17 = Cmd+C");
        assert_eq!(ersatz(79, 0), Some(9), "F18 = Cmd+V");
        assert_eq!(ersatz(80, 0), Some(0), "F19 = Cmd+A");
    }

    #[test]
    fn andere_tasten_und_mit_zusatz_bleiben() {
        assert_eq!(ersatz(8, 0), None);
        assert_eq!(ersatz(105, 0), None, "F13 bleibt");
        assert_eq!(ersatz(64, SHIFT), None, "Shift+F17 bleibt");
    }

    const LOGI: i64 = 69408;

    #[test]
    fn logi_cmd_v_bekommt_cmd() {
        assert_eq!(fehlende(COMMAND, 0, LOGI), vec![(COMMAND, 55)]);
    }

    #[test]
    fn echte_tastatur_bleibt_unberuehrt() {
        assert!(fehlende(COMMAND, 0, 0).is_empty());
    }

    #[test]
    fn schon_gedrueckt_wird_nicht_doppelt_gedrueckt() {
        assert!(fehlende(COMMAND, COMMAND, LOGI).is_empty());
    }

    #[test]
    fn cmd_shift_z_in_reihenfolge() {
        assert_eq!(fehlende(COMMAND | SHIFT, 0, LOGI), vec![(SHIFT, 56), (COMMAND, 55)]);
    }

    #[test]
    fn shift_allein_und_ohne_zusatz_bleiben() {
        assert!(fehlende(SHIFT, 0, LOGI).is_empty());
        assert!(fehlende(0, 0, LOGI).is_empty());
    }

    #[test]
    fn fremde_merkmalbits_zaehlen_nicht() {
        // 0x100 = „nicht zusammengefasst“, 0x8 = linke Cmd-Taste (Gerätebits)
        assert_eq!(fehlende(COMMAND | 0x108, 0x100, LOGI), vec![(COMMAND, 55)]);
    }
}
