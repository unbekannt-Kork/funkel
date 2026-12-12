# Zielbild von Funkel

Stand: Funkel 1.1.1, 12.12.2026. Quelle ist der Code im Zweig `fix/funkel-aufnahme`. Die festen Regeln stehen in `docs/REGELWERK.md`, die prüfbaren Anforderungen mit allen Zahlen in `docs/ANFORDERUNGEN.md`.

## 1. Zweck

Funkel ist ein Diktierprogramm für den Mac. Man tippt zweimal eine Taste, spricht, tippt einmal, und der gesprochene Text steht an der Schreibmarke in dem Programm, in dem man gerade schreibt. Die Spracherkennung läuft vollständig auf dem eigenen Mac (Whisper, Modell `large-v3-turbo` in 5-Bit-Fassung, 574 MB), ohne Internetverbindung außer dem einmaligen Laden des Modells. Der Ton verlässt den Rechner nie.

Funkel ist ein Programm in der Menüleiste ohne Dock-Symbol (`LSUIElement`). Es ist ein einziges Rust-Programm mit nativer Oberfläche (AppKit über `objc2`), ohne WebView und ohne Hilfsprozess. Sein Vorgänger 0.3.9 war eine Tauri-Anwendung mit 684 MB Speicher und drei Programmteilen (`docs/entscheidungen.md`, 11.12.2026); der Neubau 1.x ist 3,2 MB groß statt 29,6 MB (`STAND.md`, 11.12.2026).

## 2. Nutzer

Der Nutzer ist Louis. Er arbeitet im Handwerks- und Büroalltag und diktiert in jedes Textfeld jedes Programms, auch in Claude und Chrome, die in jedem Textfeld die sichere Eingabe halten (`docs/entscheidungen.md`, 11.12.2026). Er schreibt dort, wo gerade der Schreibcursor steht, und will dafür nie das Programm wechseln. Er diktiert Sätze von wenigen Sekunden bis zu langen Berichten von mehr als zehn Minuten (ein Diktat vom 09.12.2026 dauerte 13 Minuten, ein gerettetes 150,8 Sekunden). Er spricht Deutsch und gelegentlich Englisch.

Er bedient Funkel ohne Erklärung. Handwerker und ältere Menschen müssen mit Doppeltipp und Einzeltipp zurechtkommen (`STANDARDS.md`, 19.11.2026). Er will nie vor der Frage stehen, ob Funkel zuhört: Rand und Feld zeigen es.

## 3. Geräte

Mac mit Apple Silicon. Das Whisper-Modell rechnet über Metal auf dem Grafikprozessor (`Cargo.toml`: Feature `metal`). Mindestens macOS 13.0 (`LSMinimumSystemVersion` in `scripts/bauen.sh:29`).

Mikrofon: Funkel nimmt das Standardmikrofon des Mac. Gibt es keinen Ton, probiert es alle echten Mikrofone der Reihe nach durch. Virtuelle Geräte (BlackHole, Loopback, Soundflower, VB-Audio, Cable Output, ZoomAudio, Teams Audio) nimmt es nie. Der Wechsel zwischen eingebautem Mikrofon und AirPods, die am iPhone hängen, ist der bekannte Fehlerfall: Liefert das Gerät 2 Sekunden lang exakt null, zeigt Funkel „Kein Ton“ und öffnet alle 4 Sekunden das nächste Mikrofon beziehungsweise dasselbe neu.

Tastatur: deutsche Tastatur mit `^` unter Escape (Tastencode 10), US-Tastatur mit `` ` `` (Code 50), jede andere Taste wählbar. Dazu Mäuse mit Tastenbelegung wie Logi Options+, die „Cmd+V“ als einzelnes V mit Cmd-Merkmal schicken; Funkel ergänzt dort die fehlende Cmd-Taste.

Bildschirme: Der Farbrand liegt auf jedem angeschlossenen Bildschirm, das Anzeigefeld nur auf dem, auf dem die Maus beim Start des Diktats stand.

## 4. Abläufe

### 4.1 Programmstart

1. Funkel prüft die Sperrdatei. Läuft schon ein Funkel, endet das neue Programm mit der Meldung „Funkel läuft schon.“.
2. Es lädt `einstellungen.json` und löscht Aufnahmen, die älter sind als die eingestellte Aufbewahrung. Gelöschte Aufnahmen stehen im Protokoll.
3. Es hängt den Tastaturabgriff an und schreibt „Start 1.1, Taste ^ (Code 10), Tastatur wird gelesen“ oder „… ohne Freigabe“ ins Protokoll. Fehlt die Freigabe Bedienungshilfen, zeigt macOS den Dialog „Funkel möchte diesen Computer steuern“.
4. Es erfragt die Mikrofon-Freigabe, wenn sie noch nie gefragt wurde, und protokolliert den Status.
5. Es lädt das Modell im Hintergrund und rechnet eine Sekunde Stille zum Aufwärmen, damit das erste Diktat nicht 8 Sekunden statt 1 Sekunde wartet.
6. Es baut das Menüleistensymbol auf und startet die Rettung unfertiger Aufnahmen (4.6).

### 4.2 Diktat starten und sprechen

1. Louis tippt zweimal die Taste, der zweite Tipp binnen 550 Millisekunden. Der erste Tipp wird zurückgehalten. Kommt kein zweiter, wird die Taste nach dem Zeitfenster als normaler Anschlag nachgeschickt.
2. Funkel öffnet das Mikrofon, legt die WAV-Datei `JJJJ-MM-TT_HH-MM-SS.wav` an und zeigt den Farbrand (kurz breit, nach 1,3 Sekunden schmal) und das Feld mit rotem Punkt, „Hört zu“ und der Laufzeit.
3. Während Louis spricht, schreibt Funkel alle 0,5 Sekunden Ton auf die Platte. Der Rand wird bei lauter Sprache wärmer (orange, rot). Das Menüleistensymbol wird rot und zeigt das gefüllte Mikrofon.
4. Parallel erkennt der Mitlauf Stücke von etwa 20 Sekunden, sobald 28 Sekunden Ton vorliegen, und schneidet an der leisesten Stelle. Bei „Automatisch“ bestimmt er nach 3, 6 und 9 Sekunden die Sprache.
5. Der Mac bleibt wach und ungedrosselt, solange die Aufnahme läuft.

### 4.3 Beenden, Erkennen, Einfügen

1. Louis tippt die Taste einmal. Ohne Zeitfenster zählt dieser eine Tipp als Ende. Alternativ klickt er auf das Menüleistensymbol.
2. Unter 400 Millisekunden Aufnahme gilt das Diktat als versehentlich: Funkel legt einen leeren Text ab und kehrt zum Ruhezustand zurück.
3. Sonst schaltet die Anzeige auf „Erkennt“: Der Farbrand verschwindet, eine grüne Kante atmet am Bildschirmrand, im Feld läuft ein grüner Balken.
4. Funkel schneidet die Stille am Ende ab, erkennt nur den Rest hinter dem Mitlauf und fügt die Abschnitte zusammen. Es kürzt Wiederholschleifen, streicht erfundene Schlusssätze und verwirft Texte, die nur aus Untertitel-Floskeln bestehen.
5. Der Text liegt als `.txt` und `.roh.txt` neben der WAV-Datei, in der Zwischenablage und, wenn „Text sofort einfügen“ an ist, 80 Millisekunden später per Cmd+V an der Schreibmarke.
6. Ist „Ton, wenn fertig“ an, spielt Funkel den Systemklang Glass leise (Lautstärke 0,35).
7. Das Feld zeigt „✓ Fertig“ für 1,8 Sekunden und blendet sich dann aus. Das Protokoll hält „Fertig nach X s ab Stopp“ fest.

### 4.4 Fehlerfälle

- Kein Ton (Mikrofon liefert 2 Sekunden exakt null): Feld „Kein Ton“ in Bernstein, Menüleistensymbol rot durchgestrichen; Funkel wechselt alle 4 Sekunden das Mikrofon. Kommt der Ton zurück, steht „Ton kommt wieder an (…)“ im Protokoll.
- Lautstärke der ganzen Aufnahme unter 0,002 (Effektivwert): „Nichts gehört. Mikrofon stumm oder AirPods an anderem Gerät?“ für 4 Sekunden; Text bleibt leer, die Aufnahme zählt nicht als unfertig.
- Modell fehlt: „Sprachmodell fehlt. Im Menü laden.“ Die Aufnahme bleibt unfertig auf der Platte; das Menü bietet „Sprachmodell laden (574 MB) …“ und „Unfertige Aufnahme erkennen (…)“.
- Erkennung liefert keinen Text: „Nichts erkannt“; die Aufnahme bleibt im Verlauf mit „Leer“.
- Zwischenablage nicht erreichbar: Fehler „Zwischenablage: …“; der Text liegt trotzdem im Verlauf.
- Aufnahme lässt sich nicht beenden: „Aufnahme: …. Der Ton liegt in <Pfad>“.
- Taste während der Erkennung: Funkel übergeht sie (Protokoll „Taste übergangen: voriger Text wird noch erkannt“).
- Taste kommt nicht an, weil ein Programm die sichere Eingabe hält (Claude, Chrome in jedem Textfeld): Funkel liest die Taste über die Hardware-Schnittstelle (IOHID, Freigabe Eingabeüberwachung). Es kann den Tastendruck dann nicht mehr verschlucken und löscht das Zeichen mit Rücktasten.
- Taste kommt nie an: Ein Klick auf das Menüleistensymbol beendet die Aufnahme.

### 4.5 Fenster

Linksklick auf das Menüleistensymbol öffnet das Fenster (Diktate, Einstellungen, Wörterbuch), außer es läuft eine Aufnahme; dann beendet der Klick sie. Rechtsklick öffnet das Menü. Das Fenster zeigt den Verlauf der letzten 80 Diktate, Kennzahlen von heute, alle Einstellungen und das Wörterbuch. Ein Klick auf eine Verlaufszeile kopiert den Text, bei unfertigen Aufnahmen startet er die Erkennung.

### 4.6 Neustart nach Absturz

Nach Absturz, Neustart oder Stromausfall liegt die WAV-Datei ohne Text im Aufnahmeordner. Vier Sekunden nach dem Start sucht Funkel solche Aufnahmen ab 2 Sekunden Länge, erkennt sie nacheinander (höchstens 20 je Start), legt den Text im Verlauf ab und zeigt für 3 Sekunden „Aufnahme gerettet, im Verlauf“. Es fügt nichts ein und ändert die Zwischenablage nicht, weil die Aufnahme Stunden alt sein kann. Das Menü zeigt „Unfertige Aufnahme erkennen (…)“, solange eine liegt, und man kann sie von Hand erkennen lassen.

### 4.7 Andere Taste wählen

Menüpunkt „Andere Taste wählen …“ oder „Ändern →“ im Fenster. Das Feld zeigt „Neue Taste drücken …“. Der nächste Anschlag ohne Zusatztaste wird gespeichert, verschluckt, und das Feld meldet „Taste <Name> gespeichert“ für 2 Sekunden.

### 4.8 Modell laden

Fehlt das Modell, steht im Menü „Sprachmodell laden (574 MB) …“. Das Feld zeigt „Sprachmodell wird geladen: N %“ (je ganzes Prozent), danach „Sprachmodell geladen“. Der Download geht über eine Zwischendatei und wird erst bei vollständiger Größe (mindestens 500.000.000 Byte) umbenannt.

## 5. Erfolgsmaß

Die Zahlen sind aus dem Code und den Entscheidungen abgeleitet; kein Wert ist neu erfunden.

- Der Text erscheint höchstens 0,5 Sekunden nach dem Ende des Diktats, wenn der Rest hinter dem Mitlauf höchstens 20 Sekunden Ton umfasst (Zielwert). Gemessen am 12.12.2026 mit `say`-Ton: Rest von 2,5 Sekunden Ton in 0,20 Sekunden statt 0,67 Sekunden.
- Bei Diktaten über 28 Sekunden bleibt nach dem Stopp nur der Rest hinter den vorab erkannten Stücken. Beispiel aus dem Protokoll vom 12.12.2026, 20:26:31: 54,6 Sekunden Ton, 27,1 Sekunden vorab, Rest in 0,9 Sekunden, fertig 1,1 Sekunden nach dem Stopp.
- Kein Diktat geht verloren: Bei Absturz fehlen höchstens die letzten 0,5 Sekunden Ton, alles davor liegt auf der Platte und wird beim nächsten Start erkannt.
- Ein stummes Mikrofon wird nach 2 Sekunden Ton gemeldet, nicht erst nach dem Stopp.
- Im Text steht nie das Auslösezeichen (`^^`), weder beim Start noch beim Stopp, auch bei gesperrter Eingabe.
- Das erste Diktat nach dem Programmstart ist nicht langsamer als das zweite (Aufwärmen mit 1 Sekunde Stille; Protokoll 12.12.2026: 0,2 bis 0,8 Sekunden).
- Die Freigaben bleiben bei jeder neuen Fassung erhalten (feste Signatur, Kennung `de.theostudio.funkel`).
- Die App ist 3,2 MB groß (`STAND.md`, 11.12.2026). Der Speicherverbrauch im Betrieb ist nicht gemessen.

## 6. Nicht-Ziele

- Keine Modi, kein Umformen des Texts mit einem Sprachmodell, keine Sprechertrennung. Whisper schreibt wortgetreu. Diese Funktionen des Vorgängers 0.3.9 sind mit dem Neubau entfallen (`docs/entscheidungen.md`, 11.12.2026).
- Kein Windows, kein Linux, keine Intel-Macs als Ziel (der Neubau ist ein reines macOS-Programm).
- Keine Cloud, kein Konto, keine Synchronisation, keine Telemetrie.
- Kein Mehrbenutzerbetrieb und keine Freigabe von Aufnahmen an Dritte.
- Keine Zeitgrenze für Aufnahmen und kein Streaming des Texts während des Sprechens: Der Text erscheint nach dem Ende in einem Stück.
- Kein Mac-App-Store und keine Notarisierung; `scripts/bauen.sh` enthält keinen Schritt dafür. Funkel ist mit einem Entwicklerzertifikat signiert.
- Keine weiteren Sprachen im Menü als Automatisch (Deutsch oder Englisch), Deutsch und Englisch.

## 7. Sicherheitsstufe

Funkel verarbeitet Gesprochenes und damit möglicherweise personenbezogene Daten und Betriebsinterna. Die Schutzstufe ist deshalb hoch, bei kleiner Angriffsfläche: Es gibt keinen Netzwerkdienst, kein Konto und keine Schnittstelle nach außen. Die Maßnahmen sind:

- Alles bleibt lokal; der einzige Netzabruf ist der einmalige Modell-Download (`docs/REGELWERK.md`, R-02).
- Aufnahmen werden nach der eingestellten Frist gelöscht (1, 7, 30 Tage oder unbegrenzt, Standard 7).
- Das Protokoll enthält nie Text oder Ton.
- Funkel sieht jeden Tastenanschlag des Mac, verwendet aber nur den Code der Auslösetaste und verschluckt nur diese. Es legt keine anderen Anschläge ab. Die Eingabeüberwachung und die Bedienungshilfen sind deshalb die sensibelsten Freigaben und werden nur diesem Programm erteilt.
- Die Entitlements enthalten nur den Mikrofonzugriff.
- Die Signatur ist fest, damit die Freigaben bei jeder neuen Fassung erhalten bleiben.

Eine Zielstufe wie GoBD oder ISO/IEC 27001 ist für Funkel nicht festgelegt. Maßgeblich sind Datenschutz durch Technikgestaltung (Art. 25 DSGVO) und die Datensparsamkeit (Art. 5 Abs. 1 lit. c DSGVO).
