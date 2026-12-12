# Regelwerk von Funkel

Stand: Funkel 1.1.1, 12.12.2026. Dieses Regelwerk ist klein und fest. Es wird nur mit Louis' Wort geändert. Neue Wünsche gehören in `docs/ANFORDERUNGEN.md`, nie hierher. Wo ein Wert genannt ist, gilt genau dieser Wert; die vollständigen Werte stehen in `docs/ANFORDERUNGEN.md`. Das Ziel steht in `docs/ZIELBILD.md`.

## 1. Datenschutz

R-01 Alles bleibt auf dem Mac. Funkel hat weder Konto noch Telemetrie noch Analyse noch Server. Grund: Gesprochenes kann personenbezogene Daten enthalten, und ohne Dritte entsteht keine Auftragsverarbeitung (Art. 28 DSGVO; `docs/datenschutz.md`).

R-02 Der einzige Netzabruf ist der einmalige Download des Sprachmodells `ggml-large-v3-turbo-q5_0.bin` von `huggingface.co` (`src/kern/modell.rs:10-11`). Wer ihn vermeiden will, legt die Datei von Hand nach `~/Library/Application Support/funkel/modelle/`. Danach baut Funkel keine Verbindung mehr auf. Grund: Hugging Face sieht beim Download die IP-Adresse, mehr darf nie hinausgehen. Das Paket `ureq` darf nur in `modell.rs` vorkommen.

R-03 Aufnahmen und Texte liegen nur unter `~/Library/Application Support/funkel/`. Dort liegen auch `einstellungen.json`, `woerterbuch.txt`, `funkel.log`, `funkel.sperre` und der Ordner `modelle/`. Ausnahme ist die Zwischenablage, in die der erkannte Text gelegt wird. Grund: Ein einziger Ordner lässt sich vollständig exportieren und löschen (Art. 15 und 17 DSGVO).

R-04 Die Aufbewahrung ist einstellbar auf 1 Tag, 7 Tage, 30 Tage oder unbegrenzt. Der Standard ist 7 Tage. Beim Programmstart löscht Funkel Ton und Text, die älter sind. Grund: Datensparsamkeit (Art. 5 Abs. 1 lit. c DSGVO); eine Frist hat jede gespeicherte Aufnahme.

R-05 Das Protokoll `funkel.log` enthält nie diktierten Text und nie Ton, nur Abläufe, Zeiten, Zahlen, Dateipfade und Fehler. Grund: Das Protokoll wird zur Fehlersuche weitergegeben.

R-06 Prüfläufe verwenden nur erfundenen Ton (`say`-Ausgabe), nie echte Diktate. Die Umgebungsvariable `FUNKEL_PROBE` schreibt Text in eine Datei und ist nur für solche Läufe da. Grund: echte Diktate sind Daten Dritter.

## 2. Zuverlässigkeit

R-07 Die Aufnahme geht alle 0,5 Sekunden auf die Platte, mit Schreibzwang (`sync_data`), und hat keine Zeitgrenze. Grund: Eine Aufnahme übersteht Absturz, Neustart und Stromausfall, und im Arbeitsspeicher liegt nur, was seit dem letzten Schreiben kam (`src/kern/aufnahme.rs:1-4`).

R-08 Ein Fehler lässt den Ton auf der Platte liegen. Aufnahmen ohne zugehörigen Text gelten als unfertig. Beim Start erkennt Funkel jede unfertige Aufnahme ab 2 Sekunden selbst und legt sie im Verlauf ab, ohne einzufügen und ohne die Zwischenablage zu ändern. Grund: Ein Diktat darf nie durch einen technischen Fehler verloren gehen.

R-09 Jeder Fehler ist sichtbar: im Anzeigefeld als Satz und im Protokoll. Funkel scheitert nie stumm. Grund: Das Vertrauen in ein Diktierprogramm bricht, wenn man nicht weiß, ob es hört.

R-10 Liefert das Mikrofon 2 Sekunden lang exakt null, zeigt Funkel sofort „Kein Ton“ und versucht alle 4 Sekunden das nächste Mikrofon. Grund: Am 04.12.2026 enthielt eine Aufnahme 17,5 Minuten nur Nullen, weil die AirPods am iPhone hingen (`STAND.md`, 04.12.2026).

R-11 Nur ein Funkel läuft zugleich (Dateisperre `funkel.sperre`). Grund: Zwei Funkel hörten beide auf dieselbe Taste (`src/main.rs:22`).

R-12 Ein Wächter prüft alle 5 Sekunden, ob die Tastaturanbindung lebt, und hängt sie bei Bedarf neu an. Grund: Funkel stand am 12. und 13.11.2026 eine Nacht lang still, obwohl das System den Abgriff als eingeschaltet meldete.

## 3. Bedienung

R-13 Zweimal die Taste tippen startet ein Diktat. Beenden: Standard ist ein einzelner Tipp (Einstellung „Zum Beenden doppelt tippen“, Standard aus, Louis 12.12.2026). Ist sie an, beendet erst der Doppeltipp. Linksklick auf das Menüleistensymbol startet und beendet; Rechtsklick öffnet das Menü mit „Funkel öffnen“. Ein Klick auf das Menüleistensymbol beendet eine laufende Aufnahme (Notausgang). Grund: Das ist die ganze Bedienung; sie muss in jedem Textfeld jedes Programms gleich funktionieren.

R-14 Die Standardtaste ist die Taste unter Escape. Funkel liest ihr Zeichen aus dem Tastaturlayout (`^` auf deutschen, `` ` `` auf US-Tastaturen). Eine andere Taste ist wählbar. Grund: Die Bauart, die macOS meldet, war falsch (08.11.2026).

R-15 Ein einzelner Tipp ohne zweiten Tipp wird nach dem Zeitfenster als normaler Tastendruck nachgeschickt, außer bei Funktionstasten F1 bis F20: dort wird er verschluckt. Grund: Die Taste darf Louis beim Schreiben nie wegnehmen.

R-16 Nach Start und Stopp ignoriert Funkel Tipps 1600 Millisekunden lang. Grund: Wer zum Beenden aus Gewohnheit zweimal tippt, bekommt sonst ein `^` im Text.

R-17 Funkel startet kein neues Diktat, solange das vorige erkannt wird. Grund: Der Ablauf kennt genau ein laufendes Diktat mit den Phasen Bereit, Hört zu und Erkennt (`src/ablauf.rs:23-28`); der Tipp wird protokolliert und übergangen.

## 4. Signatur und Freigaben

R-18 Funkel ist fest mit einem Apple-Development-Zertifikat signiert, mit der Kennung `de.theostudio.funkel`. Eine Wegwerf-Signatur (ad hoc) ist verboten. Grund: Bei ad hoc signierten Fassungen vergisst macOS die Freigaben bei jeder neuen Fassung, weil die Anforderung nur der Hash der Datei ist (`docs/entscheidungen.md`, 11.12.2026).

R-19 Das Programm braucht drei Freigaben: Bedienungshilfen (Taste sehen und verschlucken), Eingabeüberwachung (Taste bei gesperrter Eingabe) und Mikrofon. Funkel fragt beim Start selbst danach. Die Entitlements enthalten nur `com.apple.security.device.audio-input`. Grund: Ohne diese Berechtigung liefert das Mikrofon unter der gehärteten Laufzeit nur Stille; weitere Rechte hat Funkel nie.

## 5. Ablage und Auslieferung

R-20 Gebaut wird nur mit `bash scripts/bauen.sh`; das Ergebnis liegt in `target/bundle/Funkel.app`. Vor jedem Bau laufen `cargo clippy -- -D warnings` und `cargo test` grün. Dieselben zwei Befehle laufen in der CI (`.github/workflows/pruefen.yml`). Grund: Rot wird nie gebaut oder ausgeliefert.

R-21 Installiert wird nach `/Applications/Funkel.app`. Gestartet wird über den LaunchAgent `de.theostudio.funkel`; nach dem Ersetzen der App wird er neu gestartet. Grund: Eine Installation, ein Startweg.

R-22 Die Version steht nur in `Cargo.toml` (Feld `version`). Bundle und Fenster lesen sie von dort. Der Stand jeder Fassung steht als Zeile in `STAND.md`, jede Entscheidung mit Datum in `docs/entscheidungen.md`. Der Tauri-Vorgänger 0.3.9 bleibt unverändert in `_archiv/`; nichts wird gelöscht.

## 6. Gestaltung

R-23 Der Farbrand um den Bildschirm, die grüne Kante und das Anzeigefeld haben genau die Farben, Maße und Zeiten aus `docs/ANFORDERUNGEN.md`, Abschnitt Design. Logo, Farben und Schrift ändert nur Louis. Grund: Louis wollte Rand und Feld wie in 0.3.x zurück (`docs/entscheidungen.md`, 12.12.2026).

R-24 Im Fenster gibt es keine Kästen und Karten. Es besteht aus Linien, Text und Fläche. Außer dem dunklen Anzeigefeld unten am Bildschirm sind nur zwei Elemente flächig: der gefüllte Hauptknopf in Markenlila und das umrandete Feld mit dem Tastennamen. Grund: Gestaltung im Stil des CRM, Linien statt Kästen (`STANDARDS.md`).

R-25 Der einzige Akzent im Fenster ist Markenlila `#24205f`. Statusfarben sind nur Grün `#277850` (Fertig, Erteilt), Rot `#bf3c26` (Leer, Fehlt) und Braun `#8a5a00` (Unfertig), jeweils als Wort. Grund: ruhige Oberfläche, Status ohne Farbflächen.

R-26 Die Schrift im Fenster ist Archivo für Titel und die Systemschrift für Text. Archivo liegt im Programmpaket (SIL Open Font License, `ressourcen/OFL-archivo.txt`) und wird nur für Funkel geladen.
