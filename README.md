# Funkel

**Zweimal tippen, sprechen, einmal tippen, der Text ist da.** Diktieren in jedem
Programm auf dem Mac, komplett offline. Ein Menüleistenprogramm mit Fenster (Diktate, Einstellungen, Wörterbuch im CRM-Look),
keine Internetverbindung außer dem einmaligen Laden des Sprachmodells.

## Bedienen

| | |
|---|---|
| Diktat starten | zweimal die Taste unter Escape (`^` auf deutschen, `` ` `` auf US-Tastaturen) |
| Diktat beenden | einmal dieselbe Taste |
| Ergebnis | Text in der Zwischenablage, auf Wunsch sofort an der Schreibmarke eingefügt |

Alles Weitere steht im Menü des Mikrofon-Symbols oben rechts: Sprache, Einfügen, Ton,
andere Taste, Aufnahmen, Wörterbuch, Protokoll.

Funkel liest die Taste auf zwei Wegen. Normal über den Systemabgriff (kann den Tastendruck
verschlucken). Hält ein Programm die „sichere Eingabe“ (Claude und Chrome tun das in jedem
Textfeld), ist dieser Weg blind; dann liest Funkel die Taste von der Hardware und kann sie nur
nicht mehr verschlucken, das `^` bleibt im Text stehen.

## Freigaben (macOS)

Einmalig: *Bedienungshilfen* (Taste sehen), *Eingabeüberwachung* (Taste bei gesperrter Eingabe)
und *Mikrofon*. Funkel ist mit einem festen Zertifikat signiert, deshalb gehen die Freigaben
bei einer neuen Fassung nicht verloren.

## Starten, Prüfen, Ausliefern

```sh
cargo run                # starten (Freigaben gehören dann dem Terminal)
cargo clippy -- -D warnings && cargo test
bash scripts/bauen.sh    # baut und signiert target/bundle/Funkel.app
```

Ausliefern: `Funkel.app` nach `/Applications` kopieren und den LaunchAgent
`de.theostudio.funkel` neu starten.

Test der Erkennung mit echtem Modell und erfundenem Ton:

```sh
say -o /tmp/probe.wav --data-format=LEI16@16000 "Morgen um zehn Uhr treffen wir uns."
FUNKEL_TESTTON=/tmp/probe.wav cargo test --release -- --ignored
```

## Aufbau

```
src/main.rs            Start, Menüaktionen, Wächter
src/ablauf.rs          bereit → hört zu → erkennt → fertig
src/anzeige.rs         Menüleiste und Anzeige am unteren Rand (AppKit, ohne WebView)
src/daten.rs           Einstellungen, Wörterbuch, Pfade, Protokoll
src/tasten/            Doppeltipp-Logik, Systemabgriff (mac.rs), Hardware-Mitlesen (hid.rs)
src/kern/              Mikrofon, Ablage, Whisper, Erkennung während der Aufnahme
_archiv/               die Fassung 0.3.9 mit Tauri, Modi, Sprechertrennung (zum Nachschlagen)
```
