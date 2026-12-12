//! Welche Mikrofone sind Bluetooth, welches ist der Klinkeneingang?
//! Bluetooth-Mikrofone (AirPods) zwingen die Kopfhörer in die schlechte Headset-Qualität:
//! die Musik klingt dumpf, solange aufgenommen wird. Ein anderes Mikrofon ist deshalb besser.
//! Ob am Klinkeneingang etwas steckt, meldet der Mac mini nicht (geprüft 12.12.2026: keine
//! Eigenschaft `jack`); der Klinkeneingang wird deshalb nur auf ausdrückliche Wahl genommen.

/// Bluetooth-Kopfhörer und -Headsets erkennt man am Namen.
pub fn bluetooth(name: &str) -> bool {
    let n = name.to_lowercase();
    ["airpods", "beats", "bluetooth", "headset", "hands-free", "wh-1000", "wf-1000", "buds", "bose"].iter().any(|k| n.contains(k))
}

/// Der Klinkeneingang des Macs: er steht in der Liste, auch wenn nichts steckt oder nur Kopfhörer.
pub fn ist_klinke(name: &str) -> bool {
    let n = name.to_lowercase();
    ["externes mikrofon", "external microphone", "line in", "line-in", "line-eingang"].iter().any(|k| n.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_werden_erkannt() {
        assert!(bluetooth("AirPods Pro") && bluetooth("Louis' AirPods"));
        assert!(!bluetooth("Blue Yeti") && !bluetooth("Externes Mikrofon"));
        assert!(ist_klinke("Externes Mikrofon") && !ist_klinke("Blue Yeti"));
    }
}
