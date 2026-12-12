//! Einstellungen, Wörterbuch, Pfade und das Protokoll. Alles liegt in zwei Ordnern
//! unter „Application Support“: `funkel` für Einstellungen und Wörterbuch, daneben
//! die Daten (Modell, Aufnahmen, Protokoll). Gleiche Orte wie bis Version 0.3.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Einstellungen {
    /// Tastencode des Auslösers; `None` = die Taste unter Escape
    pub taste: Option<u32>,
    /// Text nach dem Diktat sofort einfügen (sonst nur Zwischenablage)
    pub einfuegen: bool,
    /// `auto` (Deutsch oder Englisch) oder ein Sprachkürzel
    pub sprache: String,
    /// Zeitfenster für den Doppeltipp
    pub doppeltipp_ms: u64,
    /// Ton und Text so viele Tage behalten (0 = für immer)
    pub aufbewahren_tage: u32,
    /// Kleiner Ton, wenn der Text fertig ist
    pub ton: bool,
    /// `beides`, `rahmen`, `feld` oder `nichts`: was beim Diktat zu sehen ist
    pub anzeige: String,
    /// Zum Beenden doppelt tippen (sonst genügt ein Tipp)
    pub beenden_doppelt: bool,
    /// Gewähltes Mikrofon; leer = automatisch (Bluetooth zuletzt)
    pub mikrofon: String,
}

impl Default for Einstellungen {
    fn default() -> Self {
        Self { taste: None, einfuegen: true, sprache: "auto".into(), doppeltipp_ms: 800, aufbewahren_tage: 7, ton: true, anzeige: "beides".into(), beenden_doppelt: false, mikrofon: String::new() }
    }
}

pub fn konfig_ordner() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("funkel")
}

pub fn daten_ordner() -> PathBuf {
    dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("funkel")
}

fn datei() -> PathBuf {
    konfig_ordner().join("einstellungen.json")
}

pub fn woerterbuch_datei() -> PathBuf {
    konfig_ordner().join("woerterbuch.txt")
}

pub fn laden() -> Einstellungen {
    fs::read_to_string(datei()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn speichern(werte: &Einstellungen) {
    let _ = fs::create_dir_all(konfig_ordner());
    if let Ok(text) = serde_json::to_string_pretty(werte) {
        let _ = fs::write(datei(), text);
    }
}

pub const STIL_DE: &str = "Ähm, also, ja, äh, ich mein, ne? Genau, ähm, warte mal, äh, also so ungefähr, ja genau, mhm, öhm, halt, quasi, sozusagen, weißt du, ne.";
pub const STIL_EN: &str = "Um, so, yeah, uh, I mean, right? Exactly, um, hold on, uh, like, sort of, you know, I guess, kind of, well, anyway, yeah.";

/// Vorlage für Whisper: Begriffe aus dem Wörterbuch, dahinter Füllwörter,
/// damit wortgetreu mitgeschrieben wird. Begriffe zuerst, Whisper nimmt nur
/// etwa 224 Marken, der Rest fällt weg. Füllwörter nur für die eigene Sprache,
/// sonst zieht die Vorlage Whisper in diese Sprache.
pub fn vorlage(sprache: &str) -> String {
    let mut teile = vec![begriffe()];
    match sprache {
        "de" => teile.push(STIL_DE.into()),
        "en" => teile.push(STIL_EN.into()),
        _ => {}
    }
    let text = teile.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ");
    text.chars().take(900).collect()
}

fn begriffe() -> String {
    let liste: Vec<String> = fs::read_to_string(woerterbuch_datei())
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|z| !z.is_empty() && !z.starts_with('#'))
        .map(String::from)
        .collect();
    if liste.is_empty() { String::new() } else { format!("{}.", liste.join(", ")) }
}

/// Protokoll ohne Inhalte: nur Abläufe und Fehler, nie diktierter Text.
pub fn protokoll(zeile: &str) {
    use std::io::Write;
    let _ = fs::create_dir_all(daten_ordner());
    let stempel = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(daten_ordner().join("funkel.log")) {
        let _ = writeln!(f, "{stempel}  {zeile}");
    }
    eprintln!("{zeile}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fremde_sprache_bekommt_keine_deutschen_fuellwoerter() {
        assert!(!vorlage("fr").contains("Ähm"));
        assert!(vorlage("de").contains("Ähm"));
    }

    #[test]
    fn alte_einstellungsdatei_mit_vielen_feldern_wird_gelesen() {
        let alt = r#"{"taste":null,"einfuegen":false,"sprache":"auto","autostart":true,"modus":"wortgetreu","anzeige":"beides"}"#;
        let w: Einstellungen = serde_json::from_str(alt).unwrap();
        assert!(!w.einfuegen);
        assert_eq!(w.sprache, "auto");
    }
}
