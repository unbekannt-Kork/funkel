# Anforderungen an Funkel

Stand: Funkel 1.1.1, Zweig `fix/funkel-aufnahme`, Commit `fe423aa`, 12.12.2026. Quelle ist ausschließlich der Code. Jede Anforderung hat ein Soll, einen Prüfweg und einen Stand. Der Stand ist „erfüllt“ mit Beleg (Datei:Zeile) oder „offen“ mit Grund. Wer nur dieses Dokument und `docs/REGELWERK.md` kennt, kann Funkel daraus nachbauen.

Allgemeine Prüfbefehle (Stand 12.12.2026, im Arbeitsbaum ausgeführt):
- `cargo clippy -- -D warnings` endet mit Rückgabewert 0.
- `cargo test` meldet 53 bestanden, 0 fehlgeschlagen, 6 ignoriert (59 Tests). Die 6 ignorierten Tests brauchen das echte Modell und erfundenen Ton, siehe README.
- Sichtprüfung der Anzeige ohne Mikrofon: `FUNKEL_VORSCHAU=1 target/release/funkel`.

Schreibweise: Zeitangaben in Millisekunden (ms) oder Sekunden (s), Längen in Punkten (pt) des macOS-Koordinatensystems, Farben als sRGB-Hexwerte. „Faden“ ist ein Programmfaden (Thread).

## 1. Funktionen

F-01 Menüleistenprogramm. Soll: Funkel hat kein Dock-Symbol und keine eigene Menüleiste. Es läuft als Zubehörprogramm (Activation Policy Accessory) mit einem Eintrag in der Menüleiste. Prüfweg: Start, Dock beobachten. Stand: erfüllt, `src/anzeige.rs:218`, `scripts/bauen.sh:30` (`LSUIElement` = wahr).

F-02 Menüleistensymbol. Soll: Variable Breite (`statusItemWithLength(-1.0)`). Linksklick und Rechtsklick lösen beide die Aktion `symbolKlick:` aus (`sendActionOn` LeftMouseUp und RightMouseUp). Linksklick öffnet das Fenster; läuft eine Aufnahme (Zustand Hört zu oder Kein Ton), beendet der Linksklick sie stattdessen. Rechtsklick zeigt das Menü (F-03). Das Symbol je Zustand steht in D-11. Prüfweg: von Hand klicken. Stand: erfüllt, `src/anzeige.rs:220-231`, `285-306`.

F-03 Menü. Soll: Das Menü wird bei jedem Öffnen neu gefüllt (`menuNeedsUpdate:`). Die Punkte stehen in dieser Reihenfolge, Titel wörtlich:
1. „Funkel öffnen …“ (Aktion Fenster).
2. „Taste ^, zweimal tippen“ (der Tastenname steht anstelle von `^`; der Punkt hat keine Aktion).
3. Nur wenn die Bedienungshilfen fehlen: „Freigabe fehlt: Bedienungshilfen öffnen …“.
4. Nur wenn das Modell fehlt: „Sprachmodell laden (574 MB) …“.
5. Nur wenn eine unfertige Aufnahme liegt: „Unfertige Aufnahme erkennen (13:40, 2:13 min)“ (Uhrzeit, Länge als m:ss; die neueste unfertige Aufnahme, ohne die laufende).
6. Trennlinie.
7. „Sprache: Automatisch (Deutsch, Englisch)“, „Sprache: Deutsch“, „Sprache: Englisch“; die gewählte Sprache hat ein Häkchen.
8. Trennlinie.
9. „Text sofort einfügen“ (Häkchen wenn an), „Ton, wenn fertig“ (Häkchen wenn an), „Andere Taste wählen …“.
10. Trennlinie.
11. „Aufnahmen zeigen“ (öffnet den Aufnahmeordner im Finder), „Wörterbuch bearbeiten“, „Protokoll zeigen“ (öffnet `funkel.log`).
12. Trennlinie.
13. „Funkel beenden“.
Prüfweg: Rechtsklick auf das Symbol. Stand: erfüllt, `src/anzeige.rs:182-213`, `src/main.rs:164-230`.

F-04 Menüaktionen. Soll: Jeder Menüpunkt hat eine feste Nummer (`Aktion::nummer`, `src/anzeige.rs:52-69`): Einfügen 1, Ton 2, TasteAendern 3, Verlauf 4, Protokoll 5, Woerterbuch 6, Freigabe 7, Modell 8, Wiederherstellen 9, Beenden 10, Fenster 11, Sprache 100 (Automatisch), 101 (Deutsch), 102 (Englisch). Umschalten und Aufbewahren haben die Nummer 0 und kommen nur aus dem Fenster. Beenden ruft `terminate`. Stand: erfüllt, `src/anzeige.rs:52-87`.

F-05 Einstellungen und ihr Speicherort. Soll: Alle Einstellungen liegen in `~/Library/Application Support/funkel/einstellungen.json` (schön formatiertes JSON, `serde_json::to_string_pretty`). `dirs::config_dir()` und `dirs::data_dir()` zeigen auf macOS beide auf `~/Library/Application Support`; Einstellungen und Daten teilen sich so den Ordner `funkel`. Fehlt die Datei oder ist sie unlesbar, gelten alle Standardwerte; fehlende Felder bekommen ihren Standard (`#[serde(default)]`), unbekannte Felder werden ignoriert. Gespeichert wird bei jeder Änderung über Menü oder Fenster und beim Lernen einer Taste. Fehler beim Schreiben werden still ignoriert. Prüfweg: `cargo test alte_einstellungsdatei_mit_vielen_feldern_wird_gelesen`. Stand: erfüllt, `src/daten.rs:8-58`.

Die Felder:
- `taste`: Zahl oder `null`, Standard `null` (= Taste unter Escape, F-06). Der Wert ist der macOS-Tastencode. Änderbar über „Andere Taste wählen …“ und „Ändern →“.
- `einfuegen`: Wahrheitswert, Standard `true`. Menü „Text sofort einfügen“ und Schalter im Fenster.
- `sprache`: Text, Standard `"auto"`. Werte `auto`, `de`, `en` (F-07).
- `doppeltipp_ms`: Zahl, Standard 550. Zeitfenster des Doppeltipps (T-01). Keine Bedienung dafür; nur durch Bearbeiten der Datei änderbar, gelesen wird sie beim Programmstart.
- `aufbewahren_tage`: Zahl, Standard 7. Werte im Fenster: 1, 7, 30 und 0 (= unbegrenzt). Ton und Text werden beim Programmstart nach dieser Frist gelöscht (F-12).
- `ton`: Wahrheitswert, Standard `true`. Menü „Ton, wenn fertig“ und Schalter im Fenster.
- `anzeige`: Text, Standard `"beides"`. Werte `beides` (Rand und Feld), `rahmen`, `feld`, `nichts`; jeder andere Wert zeigt wie `beides`. Keine Bedienung dafür; sie wird nur beim Start gelesen (`src/main.rs:82`).

F-06 Standardtaste. Soll: Ist `taste` leer, gilt die Taste unter Escape. Funkel liest das Zeichen der Codes 10 und 50 im aktuellen Layout: ergibt Code 10 `^` oder `` ` ``, gilt 10; sonst ergibt Code 50 `^` oder `` ` ``, gilt 50; sonst 10. Prüfweg: Start, Protokollzeile „Start 1.1, Taste ^ (Code 10) …“. Stand: erfüllt, `src/tasten/mac.rs:412-419`.

F-07 Sprachen. Soll: Es gibt drei Werte. `auto` erkennt Deutsch oder Englisch (W-07). `de` und `en` erkennen fest diese Sprache. Das Fenster zeigt „Automatisch“, „Deutsch“, „Englisch“, das Menü „Automatisch (Deutsch, Englisch)“, „Deutsch“, „Englisch“. Steht in der Datei ein anderes Sprachkürzel, gibt Funkel es unverändert an Whisper; das Menü zeigt dann keine Auswahl mit Häkchen. Das Fenster wählt bei unbekanntem Wert „Automatisch“ als angezeigten Eintrag. Stand: erfüllt, `src/anzeige.rs:50`, `src/fenster/seiten.rs:199`, `221`.

F-08 Wörterbuch. Soll: Die Datei `~/Library/Application Support/funkel/woerterbuch.txt` enthält einen Begriff pro Zeile. Leere Zeilen und Zeilen mit `#` am Anfang zählen nicht, jede Zeile wird gekürzt (trim). Der Menüpunkt „Wörterbuch bearbeiten“ legt die Datei bei Bedarf mit der Zeile `# Ein Begriff pro Zeile: Namen und Fachwörter, die richtig geschrieben werden sollen` an und öffnet sie mit `open -t`. Das Fenster hat dieselbe Datei als Seite (D-16). Die Begriffe gehen als Anfangsvorlage (Initial Prompt) an Whisper: Begriffe mit „, “ verbunden und mit einem Punkt beendet, dahinter für Deutsch die Zeile `Ähm, also, ja, äh, ich mein, ne? Genau, ähm, warte mal, äh, also so ungefähr, ja genau, mhm, öhm, halt, quasi, sozusagen, weißt du, ne.`, für Englisch `Um, so, yeah, uh, I mean, right? Exactly, um, hold on, uh, like, sort of, you know, I guess, kind of, well, anyway, yeah.`. Für jede andere Sprache stehen nur die Begriffe in der Vorlage. Die Vorlage hat höchstens 900 Zeichen; die Begriffe stehen zuerst, weil Whisper nur etwa 224 Marken nutzt. Prüfweg: `cargo test fremde_sprache_bekommt_keine_deutschen_fuellwoerter`. Stand: erfüllt, `src/daten.rs:60-87`, `src/main.rs:186-193`.

F-09 Verlauf. Soll: Das Fenster zeigt die 80 neuesten Aufnahmen (Dateien `*.wav` mit gültigem Zeitnamen), neueste zuerst, gruppiert nach Tag. Der Menüpunkt „Aufnahmen zeigen“ öffnet den Ordner `aufnahmen`. Die Fenstertexte stehen in D-16. Ein Klick auf eine Zeile mit Text kopiert den Text und zeigt „Text kopiert“ im Feld (2 s); ein Klick auf eine unfertige Zeile startet die Erkennung (F-10). Aufnahmen mit 0 Sekunden Länge erscheinen nicht. Stand: erfüllt, `src/kern/ablage.rs:111-129`, `src/fenster/seiten.rs:72-152`, `src/fenster/mod.rs:194-221`.

F-10 Wiederherstellen. Soll: Eine unfertige Aufnahme (WAV mit mehr als 0 Sekunden und ohne `.txt`) wird auf Wunsch erkannt: über den Menüpunkt „Unfertige Aufnahme erkennen (…)“, über Klick im Verlauf und automatisch beim Start (W-13). Die Erkennung läuft nur, wenn die Phase „Bereit“ ist, sonst passiert nichts. Eine Aufnahme, die nicht lesbar ist, meldet „Aufnahme nicht lesbar: …“. Stand: erfüllt, `src/ablauf.rs:135-151`, `src/kern/ablage.rs:131-133`.

F-11 Taste ändern. Soll: Der Menüpunkt „Andere Taste wählen …“ und der Verweis „Ändern →“ im Fenster zeigen im Feld „Neue Taste drücken …“. Der nächste Anschlag ohne Zusatztaste (Shift, Strg, Option, Cmd) wird die neue Taste, wird verschluckt, in `einstellungen.json` gespeichert und im Feld als „Taste <Name> gespeichert“ für 2 s bestätigt. Prüfweg: von Hand. Stand: erfüllt, `src/tasten/ausloeser.rs:126-135`, `src/main.rs:94-103`, `180-183`. Grenze: Nach dem Lernen kennt `ist_tot` die neue Taste nicht; siehe T-08.

F-12 Aufbewahrung. Soll: Beim Programmstart löscht Funkel Aufnahmen (`.wav`, `.txt`, `.roh.txt`), deren Zeit im Dateinamen mehr als `aufbewahren_tage` Tage zurückliegt; bei 0 wird nie gelöscht. Jede Löschung wird als „N alte Aufnahme(n) nach T Tagen gelöscht“ protokolliert. Eine Änderung der Einstellung wirkt beim nächsten Start. Prüfweg: Aufnahme mit altem Namen anlegen, Programm starten. Stand: erfüllt, `src/kern/ablage.rs:136-153`, `src/main.rs:78-81`.

F-13 Zwischenablage und Einfügen. Soll: Der erkannte Text wird mit `arboard` in die Zwischenablage gelegt und bleibt dort (Funkel stellt den alten Inhalt nicht wieder her). Ist „Text sofort einfügen“ an, wartet Funkel 80 ms und sendet Cmd+V (Tastencode 9 mit Cmd-Merkmal). Schlägt die Zwischenablage fehl, erscheint „Zwischenablage: <Fehler>“. Stand: erfüllt, `src/ablauf.rs:260-266`, `src/tasten/mac.rs:376-378`.

F-14 Ton bei Fertig. Soll: Ist „Ton, wenn fertig“ an, startet Funkel `afplay -v 0.35 /System/Library/Sounds/Glass.aiff`, nachdem der Text eingefügt wurde. Stand: erfüllt, `src/tasten/mac.rs:381-383`, `src/ablauf.rs:267-269`.

F-15 Protokoll. Soll: `~/Library/Application Support/funkel/funkel.log` bekommt je Ereignis eine Zeile im Format `<Unix-Sekunden>  <Text>` (zwei Leerzeichen). Dieselbe Zeile geht an Standardfehler. Das Protokoll enthält nie diktierten Text oder Ton. Es wird nicht gekürzt oder gedreht und wächst mit. Feste Zeilen (Auswahl): „Start 1.1, Taste <Name> (Code <n>), Tastatur wird gelesen“ oder „… ohne Freigabe“; „Mikrofon: <Status>“; „Modell bereit, Aufwärmen <s> s“; „Aufnahme gestartet“; „Erkannt: <s> s Ton, <s> s vorab (<n> Abschnitte), Sprache <de|en>, Rest in <s> s“; „Fertig nach <s> s ab Stopp“; „Fehler: <Text>“; „Rettung: unfertige Aufnahme von <Uhrzeit, Länge> wird erkannt“; „Gerettet: <Pfad>“; „Taste übergangen: voriger Text wird noch erkannt“. Stand: erfüllt, `src/daten.rs:89-98`.

F-16 Sprachmodell laden. Soll: Das Modell `ggml-large-v3-turbo-q5_0.bin` liegt unter `~/Library/Application Support/funkel/modelle/`. Es zählt als vorhanden ab 500.000.000 Byte. Der Download kommt von `https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin`, geht erst in `ggml-large-v3-turbo-q5_0.teil` und wird erst nach vollständigem Empfang umbenannt. Weicht die geladene Größe von `Content-Length` ab oder liegt sie unter 500.000.000 Byte, wird die Teildatei gelöscht und „Download unvollständig“ gemeldet. Der Fortschritt wird je ganzem Prozent gemeldet („Sprachmodell wird geladen: N %“); danach „Sprachmodell geladen“, drei Sekunden später Ruhezustand. Fehler: „Modell laden: <Fehler>“. Ein Prüfwert wie eine Prüfsumme wird nicht verwendet. Stand: erfüllt, `src/kern/modell.rs:10-59`, `src/main.rs:195-216`.

F-17 Modell beim Start laden. Soll: Ist das Modell vorhanden, lädt Funkel es im Hintergrund und rechnet danach 20.000 Abtastwerte Stille (1,25 s) als Aufwärmen, weil der erste Lauf die Metal-Programme übersetzt. Das Protokoll hält „Modell bereit, Aufwärmen <s> s“ fest. Prüfweg: `FUNKEL_TESTTON=/tmp/probe.wav cargo test --release -- --ignored aufwaermen`. Stand: erfüllt, `src/main.rs:119-134`.

F-18 Mikrofon-Freigabe. Soll: Beim Start schreibt Funkel „Mikrofon: <Status>“ ins Protokoll mit einem von „noch nicht gefragt“ (0), „gesperrt“ (1), „verweigert“ (2), „erlaubt“ (3), „unbekannt“. Nur beim Status 0 fragt es nach und protokolliert „Mikrofon-Freigabe erteilt“ oder „Mikrofon-Freigabe abgelehnt“. Stand: erfüllt, `src/kern/mikrofon.rs:16-43`, `src/main.rs:116-117`.

F-19 Eine Instanz. Soll: Beim Start sperrt Funkel die Datei `~/Library/Application Support/funkel/funkel.sperre` mit `flock` (exklusiv, nicht blockierend). Gelingt das nicht, schreibt es „Funkel läuft schon.“ nach Standardfehler und beendet sich. Stand: erfüllt, `src/main.rs:22-32`, `72-75`.

F-20 Umgebungsvariablen für Prüfläufe. Soll: `FUNKEL_VORSCHAU` (beliebiger Wert) zeigt alle Zustände der Anzeige nacheinander ohne Taste und Mikrofon (Reihenfolge: 1,0 s warten; 50 Mal Hört zu im Takt 0,2 s mit Sekundenzähler i/5 und Pegel 0,2 für 5 Takte, 0,8 für 5 Takte; Kein Ton 2,0 s; Erkennt 3,0 s; Fertig 2,0 s; Fehler „Nichts gehört. Mikrofon stumm oder AirPods an anderem Gerät?“ 3,0 s; Ruhezustand 1,5 s; Ende) mit hellem Grund `#ede9e6` (sRGB 0,93/0,92/0,90). `FUNKEL_FENSTER` öffnet das Fenster beim Start. `FUNKEL_SEITE=n` wählt die erste Seite (0, 1, 2). `FUNKEL_PROBE=<Pfad>` schreibt den erkannten Text zusätzlich in diese Datei. `FUNKEL_AUDIOCTX=0` schaltet das verkürzte Tonfenster aus (W-08). `FUNKEL_ZERTIFIKAT` wählt das Signaturzertifikat beim Bau (S-02). Stand: erfüllt, `src/main.rs:38-71`, `237-239`, `src/fenster/mod.rs:154-156`, `src/ablauf.rs:244-247`.

## 2. Tasten

T-01 Doppeltipp-Logik (Stand 1.2.0: Start immer Doppeltipp; Beenden per Einzeltipp, wenn `beenden_doppelt` aus ist (Standard), sonst Doppeltipp; Funktionstasten werden bei einem einzelnen Tipp ohne Aufnahme nie nachgeschickt). Soll: Das Zeitfenster ist `doppeltipp_ms` (Standard 550 ms), mindestens 250 ms. Die Logik ist eine reine Zustandsmaschine (`Doppeltipp`) mit den Zuständen „letzter Tipp“ und „tot bis“:
1. Ist die Totzeit nicht abgelaufen, wird der Tipp verschluckt (Entscheid Schlucken).
2. Läuft eine Aufnahme oder liegt der vorige Tipp höchstens ein Zeitfenster zurück, löst der Tipp aus (Entscheid Ausloesen): Der letzte Tipp wird gelöscht, die Totzeit beginnt.
3. Sonst wird der Tipp zurückgehalten (Entscheid Zurueckhalten mit laufender Nummer). Nach einem Zeitfenster schickt ein Faden die Taste als normalen Anschlag nach, falls die Nummer noch die letzte ist und kein zweiter Tipp kam. Ein ausgelöster Doppeltipp schickt nichts nach.
Die Totzeit nach jedem Auslösen (Start und Stopp) beträgt 1600 ms. Tipps in dieser Zeit werden verschluckt, damit aus Gewohnheit doppelt getippte Stopps kein `^` in den Text bringen. Prüfweg: `cargo test tasten::ausloeser` (7 Tests: `zwei_tipps_im_fenster_loesen_aus`, `einzelner_tipp_wird_nachgeschickt`, `zu_langsam_ist_kein_doppeltipp`, `waehrend_der_aufnahme_beendet_ein_tipp`, `nach_dem_ausloesen_wird_verschluckt`, `ausgeloester_doppeltipp_schickt_nichts_nach`, `rucktasten_nach_ungeschluckten_tipps`). Stand: erfüllt, `src/tasten/ausloeser.rs:16-65`, `83-93`.

T-02 Welche Anschläge zählen. Soll: Ein Anschlag zählt nur, wenn sein Code gleich der Auslösetaste ist, keine der Zusatztasten Shift, Strg, Option, Cmd gedrückt ist und es keine Tastenwiederholung (Autorepeat) ist. Die Fn-Taste zählt nicht als Zusatztaste, weil macOS sie bei jeder Funktionstaste setzt. Während des Lernens (F-11) zählt jeder Anschlag ohne Zusatztaste. Während einer Erkennung (Phase „Erkennt“) wird ein auslösender Tipp zwar verschluckt, startet aber nichts. Stand: erfüllt, `src/tasten/ausloeser.rs:123-142`, `src/tasten/mac.rs:33-34`, `src/ablauf.rs:61-68`.

T-03 Abgriff des Systems. Soll: Funkel hängt einen Event-Tap an (`CGEventTapCreate`, Sitzungsebene `kCGSessionEventTap`, `kCGHeadInsertEventTap`, Option „Default“, also verschluckend) auf die Ereignisse Taste unten (Code 10) und Zusatztasten-Wechsel (Code 12). Der Tap läuft auf einem eigenen Faden „funkel-tastatur“ mit eigener Ereignisschleife, weil jeder Anschlag am ganzen Mac auf den Rückruf wartet. Ein Anschlag wird verschluckt, wenn der Rückruf `true` liefert (Rückgabe leerer Zeiger). Schaltet macOS den Tap wegen Zeitüberschreitung oder Nutzereingabe ab (`0xFFFFFFFE`, `0xFFFFFFFF`), schaltet der Rückruf ihn sofort wieder an. Selbst erzeugte Anschläge tragen die Kennung `0x464B4C31` im Feld „Source User Data“ (Feld 42) und werden nicht wieder abgefangen. Das Anhängen wartet höchstens 2 s auf das Ergebnis und liefert „keine Freigabe“, wenn der Tap nicht entsteht. Ein alter Tap wird vor dem Neuanhängen abgeschaltet und ungültig gemacht. Stand: erfüllt, `src/tasten/mac.rs:16-37`, `173-254`.

T-04 Hardware-Pfad bei gesperrter Eingabe. Soll: Zusätzlich liest Funkel die Tastatur über IOHID (`IOHIDManagerCreate`, alle Geräte, Rückruf für Eingabewerte), damit Start und Stopp auch gehen, wenn ein Programm die sichere Eingabe hält (Claude und Chrome in jedem Textfeld). Details:
- Nutzungsseite 7 (Tastatur). Zusatztasten (Strg, Umschalt, Option, Cmd, je links und rechts) setzen Bits 1, 2, 4, 8; jedes gesetzte Bit zählt als „Zusatztaste gedrückt“.
- Der Pfad wertet nur Tastendruck (nicht Loslassen) aus. Er wartet 30 ms. Hat der Systemabgriff denselben Code innerhalb der letzten 250 ms gesehen, tut der Hardware-Pfad nichts. Sonst ruft er die Logik mit `schon_getippt = wahr` auf (F-04 gilt nicht, der Tastendruck ist schon im Programm).
- Die Tabelle Mac-Tastencode zu HID-Nutzungscode hat 73 Einträge (Buchstaben, Ziffern, Zeichen, Tab, Leertaste, Rücktaste, Esc, F1 bis F15 mit Lücken, Pfeil- und Zahlenblocktasten) in `src/tasten/hid.rs:13-24`. Beispiele: Code 10 gleich Nutzung `0x64` (`^`), Code 50 gleich `0x35` (`` ` ``).
- Freigabe „Eingabeüberwachung“: `IOHIDCheckAccess(1)`; erteilt (0) startet den Pfad; noch nicht gefragt (2) fragt einmal an (`IOHIDRequestAccess`) und liefert „nicht gestartet“; jeder andere Wert liefert „nicht gestartet“.
- Der Pfad läuft einmal je Programmlauf auf einem Faden „funkel-hid“. Öffnet `IOHIDManagerOpen` nicht (Rückgabe ungleich 0), versucht er es alle 5 s erneut und protokolliert jeden 12. Versuch (also etwa jede Minute) als „Hardware-Tastatur: Öffnen scheitert (Code 0x…), neuer Versuch alle 5 s“ mit erneuter Anfrage. Nach Erfolg steht „Hardware-Tastatur wird mitgelesen (für gesperrte Eingabe)“ im Protokoll.
- Der Wächter (T-07) ruft den Start alle 5 s erneut auf; er ist sicher bei jedem Aufruf.
Prüfweg: `cargo test tasten::hid` (3 Tests), dazu von Hand in einem Chrome-Textfeld. Stand: erfüllt, `src/tasten/hid.rs:13-153`, `src/tasten/ausloeser.rs:95-98`.

T-05 Rücktasten-Regel. Soll: Beim Hardware-Pfad ist der Tipp schon im Zielprogramm angekommen. Funkel löscht ihn mit Rücktasten (Tastencode 51), nach 40 ms Wartezeit, mit 15 ms Abstand:
- Zurückhalten (erster Tipp): 0.
- Schlucken (in der Totzeit): 1.
- Auslösen beim Start (`laeuft` = falsch): 1 bei toter Taste, 2 bei normaler Taste.
- Auslösen beim Stopp (`laeuft` = wahr): 1.
Eine tote Taste (`^`) merkt nur einen Akzent vor, erst der zweite Tipp schreibt ein Zeichen. Prüfweg: `cargo test rucktasten_nach_ungeschluckten_tipps`. Stand: erfüllt, `src/tasten/ausloeser.rs:144-148`, `170-188`.

T-06 Tote Taste. Soll: `tot_merken(code)` fragt beim Start im Hauptfaden über `UCKeyTranslate` (Tastaturlayout des Systems, Aktion „gedrückt“, Option 0), ob die Auslösetaste im aktuellen Layout eine tote Taste ist (Totzustand ungleich 0), und speichert das Ergebnis zusammen mit dem Code in einem Merker. `ist_tot(code)` liefert den Merker, wenn er zu diesem Code gehört, sonst `code == 10` (deutsches Layout). Stand: erfüllt, `src/tasten/mac.rs:119-154`, `src/main.rs:88`. Offen: Nach dem Lernen einer neuen Taste (F-11) wird `tot_merken` nicht neu aufgerufen; `ist_tot` liefert für die neue Taste dann `code == 10`, also falsch. Beleg: `src/main.rs:94-103` ruft nur `daten::speichern`. Nur beim Hardware-Pfad relevant.

T-07 Wächter. Soll: Ein Faden prüft alle 5 s:
1. `abgriff_wach_halten`: Fehlt der Tap oder ist er ungültig, liefert es `false`; ist er abgeschaltet, schaltet es ihn an. Liefert es `false` und ist die Freigabe Bedienungshilfen inzwischen erteilt, hängt der Wächter den Tap neu an und protokolliert „Freigabe erteilt, Tastatur wird gelesen“.
2. `hardware_nachholen` (T-04).
3. `abgriff_taub`: Der Tap gilt als taub, wenn das System seit weniger als 5,0 s einen Anschlag meldet (`CGEventSourceSecondsSinceLastEventType`), der Tap aber seit mehr als der Systemzeit plus 30,0 s keinen sah. Bei aktiver sicherer Eingabe (`IsSecureEventInputEnabled`) ist der Tap nie taub (die Zeit wird zurückgesetzt). Ein tauber Tap wird neu angehängt und als „Tastatur kam nicht mehr an, Abgriff neu angehängt“ protokolliert.
Prüfweg: `cargo test tasten::mac` (3 Tests: `frischer_anschlag_ohne_abgriff_ist_taub`, `abgriff_sah_den_anschlag`, `niemand_tippt_ist_nicht_taub`). Stand: erfüllt, `src/main.rs:136-146`, `src/tasten/mac.rs:261-302`.

T-08 Zusatztasten ergänzen (Logi Options+). Soll: Anschläge mit Cmd, Strg oder Option als bloßem Merkmal, deren Absender ein Programm ist (Unix-Prozessnummer ungleich 0), werden verschluckt und neu geschickt: die fehlenden Zusatztasten drücken (Reihenfolge Strg 59, Option 58, Shift 56, Cmd 55; jeweils mit den bis dahin gesetzten Merkmalen), Taste unten, Taste oben, Zusatztasten in umgekehrter Reihenfolge loslassen. Jedes Ereignis wartet 4 ms und trägt die Kennung `0x464B4C31`. Eine Zusatztaste gilt als schon gedrückt, wenn Funkel sie aus den Wechsel-Ereignissen selbst mitgezählt hat (Maske Shift `0x20000`, Strg `0x40000`, Option `0x80000`, Cmd `0x100000`); der Systemzustand taugt nicht, weil er das bloße Merkmal übernimmt. Shift allein bleibt unberührt (Großbuchstabe). Prüfweg: `cargo test tasten::zusatz` (6 Tests). Stand: erfüllt, `src/tasten/zusatz.rs:10-31`, `src/tasten/mac.rs:326-370`.

T-09 Tasten senden und Tastennamen. Soll: Jede künstliche Taste wird mit `CGEventPost` an die HID-Ebene gesendet, erst unten, dann oben, je 4 ms Abstand, mit der Kennung `0x464B4C31`. Der angezeigte Tastenname steht in `tasten_name`: 10 `^`, 50 `` ` ``, 48 `⇥`, 53 `esc`, 57 `⇪`, 63 `fn`, 96 `F5`, 97 `F6`, 98 `F7`, 99 `F3`, 100 `F8`, 101 `F9`, 103 `F11`, 105 `F13`, 107 `F14`, 109 `F10`, 111 `F12`, 113 `F15`, 118 `F4`, 120 `F2`, 122 `F1`; jeder andere Code heißt „Taste <Code>“. Stand: erfüllt, `src/tasten/mac.rs:304-324`, `421-447`.

T-10 Freigabe Bedienungshilfen. Soll: `AXIsProcessTrusted` zeigt, ob die Freigabe da ist. Fehlt sie beim Start, zeigt Funkel den Systemdialog (`AXIsProcessTrustedWithOptions` mit `kAXTrustedCheckOptionPrompt`). Menü und Fenster öffnen `x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility`. Stand: erfüllt, `src/tasten/mac.rs:385-406`, `src/main.rs:112-114`.

## 3. Funktionsweise

W-01 Aufnahmeformat. Soll: Funkel nimmt mit `cpal` vom Standardformat des Geräts auf (F32, I16 oder U16; anderes Format führt zu „Tonformat <Format> nicht unterstützt“). Mehrere Kanäle werden zu Mono gemittelt, der Strom läuft linear auf 16.000 Hz (`RATE`), Abtastwerte als 16 Bit mit Vorzeichen, Little Endian, auf ±1 begrenzt und mit 32767 multipliziert. Die Datei ist eine WAV mit 44-Byte-Kopf: `RIFF`, Länge 36, `WAVEfmt `, Blocklänge 16, PCM (1), Mono (1), Rate 16.000, Byte-Rate 32.000, Blockgröße 2, Bits 16, `data`, Länge 0. Beim Beenden werden die beiden Längen nachgetragen (Dateilänge minus 8 und minus 44). Nach einem Absturz fehlt die Nachtragung; die Leser suchen die Marke `data` und lesen alles bis zum Dateiende. Prüfweg: `cargo test wav_hin_und_zurueck nach_absturz_ist_der_ton_noch_lesbar laufende_umrechnung_entspricht_der_ganzen`. Stand: erfüllt, `src/kern/aufnahme.rs:11`, `56-77`, `144-197`, `src/kern/ablage.rs:42-87`.

W-02 Schreibtakt. Soll: Der Aufnahmefaden schreibt alle 500 ms (`SCHREIBTAKT`) den gesammelten Ton an die Datei und erzwingt das Speichern (`sync_data`). Der Strom läuft auf einem eigenen Faden, weil er nicht auf jedem System übertragbar ist. Das Starten wartet höchstens 5 s auf das Mikrofon („Mikrofon antwortet nicht“). Das Beenden wartet höchstens 10 s („Aufnahme reagiert nicht“), schließt die Datei ab und liest den ganzen Ton als Mono 16 kHz zurück. Schreibfehler werden gemerkt und beim Beenden gemeldet. Stand: erfüllt, `src/kern/aufnahme.rs:18`, `130-292`.

W-03 Pegel. Soll: Aus jedem Block des Mikrofons berechnet Funkel den Effektivwert (RMS), rechnet in Dezibel (`20·log10`, untere Grenze 1e-6) und bildet `(dB + 50) / 32`, begrenzt auf 0 bis 1. Der Wert steuert die Wärme des Farbrands (D-04). Der Ablauf meldet Zeit und Pegel alle 200 ms an die Anzeige. Stand: erfüllt, `src/kern/aufnahme.rs:158-164`, `src/ablauf.rs:88-102`.

W-04 Mikrofonwahl. Soll: Das Standardgerät steht vorn, danach alle anderen Eingabegeräte, jeder Name nur einmal. Geräte, deren kleingeschriebener Name einen dieser Teile enthält, gelten als virtuell und werden nie genommen: `blackhole`, `loopback`, `soundflower`, `vb-audio`, `cable output`, `zoomaudio`, `teams audio`. Gibt es kein Gerät, lautet der Fehler „Kein Mikrofon gefunden“. Prüfweg: `cargo test standardmikrofon_zuerst_virtuelle_nie virtuelle_geraete_werden_erkannt`. Stand: erfüllt, `src/kern/aufnahme.rs:15`, `89-127`.

W-05 Stumm-Wächter. Soll: Der Wächter zählt Abtastwerte exakt 0,0 in Folge. Ab 32.000 Abtastwerten (2 s bei 16 kHz) gilt das Mikrofon als stumm: Die Anzeige zeigt „Kein Ton“ (D-09). Ein Takt ohne jeden Ton vom Gerät zählt wie Stille. Bei „stumm“ und mindestens 4 s seit dem letzten Wechsel (`WECHSEL_TAKT`) öffnet Funkel das nächste Mikrofon der Liste; gibt es nur eines, öffnet es dasselbe neu. Es protokolliert „Mikrofon <A> liefert nur Stille, versuche <B>“. Kommt wieder Ton, steht „Ton kommt wieder an (<Gerät>)“ im Protokoll. Prüfweg: `cargo test aufnahme::tests` (9 Tests, darunter `exakte_null_ueber_zwei_sekunden_ist_stumm`, `leises_rauschen_ist_nicht_stumm`, `ton_nach_stille_hebt_stumm_auf`, `kein_ton_gekommen_zaehlt_wie_stille`). Stand: erfüllt, `src/kern/aufnahme.rs:20-53`, `231-252`.

W-06 Mitlauf mit Stücken. Soll: Während der Aufnahme erkennt ein Faden schon Teile: Im Takt von 1000 ms liest er neuen Ton aus der wachsenden WAV (ab `fertig_bis`, Kopf 44 Byte). Sind mindestens 28 s neuer Ton da (`STUECK_S` 20 plus `SUCHFENSTER_S` 8), sucht er die Schnittstelle (W-07) und erkennt den Ton bis dorthin als Stück. Das Ergebnis (Abschnitte mit Zeit plus Versatz) wird gesammelt, `fertig_bis` rückt zur Schnittstelle. Der Mitlauf wartet, bis das Modell geladen ist. Die Erkennung läuft mit Temperatur-Rückfall (W-08, Rückfall wahr). Schlägt dasselbe Stück zweimal hintereinander fehl (`FEHLER_HOECHSTENS` 2), hört der Mitlauf auf und protokolliert „Mitlauf beendet, der Rest wird nach dem Stopp erkannt“; jeder Einzelfehler steht als „Mitlauf: <Fehler>“ im Protokoll. `stoppen` wartet, bis ein laufendes Stück fertig ist. Messwerte aus dem Vorgänger vom 04.11.2026: 20 s je Stück waren schneller und genauer als 15 s und 30 s. Prüfweg: `FUNKEL_LANG=datei.wav cargo test --release -- --ignored mitlauf --nocapture` (`mitlauf_spart_zeit`, verlangt mehr als 20 s vorab, schneller als am Stück und mehr als 90 % gleiche Wörter). Stand: erfüllt, `src/kern/mitlauf.rs:17-19`, `48-67`, `83-138`.

W-07 Schnittsuche. Soll: Die Schnittstelle liegt an der leisesten Zehntelsekunde (1600 Abtastwerte) im Bereich von 20 s bis 28 s des neuen Tons. Verglichen wird in Schritten von 800 Abtastwerten über die Summe der Quadrate; die Stelle ist die Mitte des leisesten Fensters. Prüfweg: `cargo test schnitt_liegt_in_der_pause`. Stand: erfüllt, `src/kern/mitlauf.rs:69-80`.

W-08 Sprachbestimmung. Soll: Nur bei `sprache` = `auto`. Das Modell berechnet die Sprachwahrscheinlichkeiten aus dem bisherigen Ton (`pcm_to_mel`, `lang_detect`). Entscheid: Englisch gilt, wenn Englisch mindestens 0,6 hat und größer als Deutsch ist; Deutsch gilt, wenn Deutsch mindestens 0,4 hat und mindestens so groß wie Englisch ist; sonst unsicher. Während der Aufnahme schaut der Mitlauf erstmals bei 3 s Ton (`SPRACHE_AB_S`), dann bei 6 s und 9 s (höchstens 3 Versuche, `SPRACHE_VERSUCHE`). Übernommen wird: Deutsch sofort; Englisch erst ab dem zweiten Versuch (6 s); unsicher nach dem dritten Versuch gilt Deutsch. Kurze Diktate, bei denen der Mitlauf keine Sprache bestimmt hat, bestimmen sie nach dem Stopp einmal aus dem Ton bis zum Sprechende; ist das unsicher, gilt Deutsch. Prüfweg: `cargo test automatisch_ist_deutsch_oder_englisch knappes_englisch_ist_unsicher englisch_erst_beim_zweiten_blick unsicher_bis_zum_schluss_heisst_deutsch`; mit Modell `leise_luft_ist_kein_englisch`. Stand: erfüllt, `src/kern/erkennung.rs:121-129`, `159-176`, `src/kern/mitlauf.rs:30-46`, `96-102`, `src/ablauf.rs:205-210`.

W-09 Whisper-Parameter. Soll: Die Erkennung nutzt `whisper-rs` 0.14 mit dem Merkmal `metal`, `WhisperContextParameters::default()` und je Aufruf einen neuen Zustand (`create_state`). Parameter: Greedy-Suche mit `best_of` 1; Fäden gleich `available_parallelism` (Rückfall 4), höchstens 8; Sprache gesetzt (immer ein Kürzel, nie leer); keine Übersetzung; ohne Kontext (`no_context`); `suppress_blank` an; alle Ausgaben an die Konsole aus; Anfangsvorlage nur, wenn nicht leer (F-08); Temperatur-Rückfall `temperature_inc` 0,2 beim Mitlauf (Rückfall wahr) und 0,0 beim Rest nach dem Stopp (aus, weil er dort 3 bis 8 s kostete und während der Aufnahme keine Wartezeit kostet). Zeiten der Abschnitte in Hundertstelsekunden geteilt durch 100. Die Texte der Abschnitte kommen als Bytes und werden nach W-11 zu Text. Stand: erfüllt, `src/kern/erkennung.rs:70-116`.

Kein verkürztes Tonfenster (`audio_ctx`): Whisper rechnet immer über das volle 30-s-Fenster. Grund: Am 12.12.2026 verglichen an 40 echten Aufnahmen (1 bis 23 s, 1067 Wörter, Wortabstand ohne Satzzeichen und Groß-/Kleinschreibung) 103 abweichende Wörter bei Reserve 200 Positionen, 43 bei Reserve 500, 33 bei Reserve 800; die Zeit sank dabei nur von 28 s auf 24,7 s (Reserve 800) bis 15 s (Reserve 200). Die Entscheidung vom 09.11.2026 bleibt: Genauigkeit geht vor Tempo.

W-10 Rest nach dem Stopp. Soll: Nach dem Stopp liest Funkel den ganzen Ton, prüft die Lautheit (Effektivwert der ganzen Aufnahme, Schwelle 0,002; darunter „Nichts gehört. Mikrofon stumm oder AirPods an anderem Gerät?“, Text bleibt leer). Es erkennt nur den Teil ab dem Abtastwert `fertig_bis` des Mitlaufs, aber nur bis zum Sprechende (W-11). Ist weniger als 0,3 s (4800 Abtastwerte) Sprache im Rest, wird nichts mehr erkannt und nur das Vorab zählt. Die Zeiten des Rests werden um den Versatz `fertig_bis / 16000` s verschoben. Danach folgt die Nachbearbeitung (W-12). Ist der Text leer, lautet die Meldung „Nichts erkannt“ und es wird ein leerer Text abgelegt. Stand: erfüllt, `src/ablauf.rs:184-236`.

W-11 Sprechende. Soll: `sprechen_endet` schneidet die Stille am Ende ab, weil Whisper dort Schlusssätze erfindet. Rahmen von 20 ms (320 Abtastwerte); unter 20 Rahmen (0,4 s) bleibt alles. Je Rahmen die mittlere Leistung über 15 Rahmen (7 davor, 7 danach, 300 ms) in Dezibel (`10·log10`, untere Grenze 1e-12). „Laut“ ist der Wert am 95-%-Rang der sortierten Werte; Schwelle ist `max(laut − 20 dB, −50 dB)`. Gesucht wird der letzte Rahmen über der Schwelle, ohne die letzten 20 Rahmen (0,4 s, Tastenklick); das Ende ist dieser Rahmen plus 25 Rahmen (0,5 s), höchstens die Länge; ohne Fund 0. Prüfweg: `cargo test stille_am_ende_wird_abgeschnitten klick_der_taste_haelt_die_stille_nicht_offen`. Stand: erfüllt, `src/kern/erkennung.rs:178-212`.

W-12 Nachbearbeitung. Soll:
- Nachlauf streichen (`nachlauf_streichen`): Bei mindestens 3 Abschnitten wird der Pegel (Leistung in dB) je Abschnitt aus dem Ton gemessen; Schlussabschnitte mit mehr als 20 dB unter dem Median werden gestrichen, solange mehr als 2 bleiben. Prüfweg: `cargo test leiser_schlusssatz_wird_gestrichen`.
- Schleifenkürzung (`schleifen_kuerzen`): Eine Wortgruppe von 1 bis 6 Wörtern (`SCHLEIFE_WOERTER`), die mindestens 4-mal (`SCHLEIFE_AB`) unmittelbar hintereinander kommt, wird auf ein Vorkommen gekürzt; verglichen wird in Kleinschreibung ohne Satzzeichen; das Satzzeichen der letzten Wiederholung bleibt. Gesprochenes wie „Ja, ja, ja, das passt.“ (3-mal) bleibt. Prüfweg: `cargo test wiederholschleife_wird_gekuerzt gesprochene_wiederholung_bleibt`.
- Aufräumen (`aufraeumen`): Leerraum glätten (Wörter mit einem Leerzeichen verbinden), Schleifen kürzen; der Text wird verworfen (leer), wenn er in Kleinschreibung, ohne alles außer Buchstaben, Ziffern, Leerraum und Punkt, mit einem dieser Anfänge beginnt und kürzer als 80 Zeichen ist: `untertitel`, `vielen dank fürs zuschauen`, `vielen dank für's zuschauen`, `thank you for watching`, `thanks for watching`, `amara.org`, `copyright`, `swr 20`. Prüfweg: `cargo test erfundene_untertitel_fliegen_raus echter_text_bleibt leerraum_wird_geglaettet`.
- Textbildung aus Bytes (`texte_aus_bytes`): Trennt Whisper mitten in einem Umlaut, wandert das unvollständige Ende in den nächsten Abschnitt; sonstige ungültige Bytes werden durch U+FFFD ersetzt, statt abzubrechen. Prüfweg: `cargo test umlaut_ueber_die_abschnittsgrenze kaputtes_byte_bricht_nicht_ab halbes_zeichen_ganz_am_ende_wird_ersetzt`.
- Zusammenführung: Abschnitte des Vorab und des Rests werden in dieser Reihenfolge mit Leerzeichen verbunden (`text_aus`).
Stand: erfüllt, `src/kern/erkennung.rs:34-37`, `132-157`, `214-286`.

W-13 Ablage-Dateinamen. Soll: Alles liegt in `~/Library/Application Support/funkel/aufnahmen/`. Der Name ist die Startzeit im Format `%Y-%m-%d_%H-%M-%S` (Ortszeit), etwa `2026-12-12_20-26-31`. Daneben liegen `<Name>.wav` (Ton), `<Name>.txt` (fertiger Text; leer bei Stille, versehentlichem Diktat unter 400 ms oder ohne Text; Fehlen heißt „unfertig“) und `<Name>.roh.txt` (derselbe Text, abgelegt bevor der Rest folgt). Nur Dateien mit einem Namen in diesem Format zählen als Aufnahme. Die Länge einer Aufnahme ist `(Dateigröße − 44) / 32000` ganze Sekunden. Prüfweg: `cargo test zeit_aus_dem_dateinamen`. Stand: erfüllt, `src/kern/ablage.rs:14-18`, `30-32`, `89-91`, `104-106`, `src/ablauf.rs:239-243`.

W-14 Rettung. Soll: Vier Sekunden nach dem Start sucht Funkel unfertige Aufnahmen (ohne die laufende) mit mindestens 2 s Länge und erkennt sie der Reihe nach, höchstens 20 je Start, jede nur einmal. Läuft gerade ein Diktat, wartet es bis zu 600 s auf Phase „Bereit“. Im Rettungsmodus legt Funkel den Text ab, fügt nichts ein, lässt die Zwischenablage unberührt, spielt keinen Ton und zeigt im Feld „Aufnahme gerettet, im Verlauf“ (3 s). Das Protokoll hält „Rettung: unfertige Aufnahme von <Uhrzeit, Länge> wird erkannt“ und „Gerettet: <Pfad>“ fest. Beleg aus dem Protokoll vom 12.12.2026, 20:31:45: Rettung einer Aufnahme vom 19.11.2026, 15:51, Länge 2:30 min, 150,8 s Ton, Rest in 5,7 s. Stand: erfüllt, `src/ablauf.rs:154-181`, `248-259`.

W-15 Phasen und feste Zeiten. Soll: Der Ablauf kennt drei Phasen: Bereit, Hört zu, Erkennt. `umschalten` startet in „Bereit“, beendet in „Hört zu“ und übergeht den Tipp in „Erkennt“. Unter 400 ms Aufnahme (`MINDESTDAUER`) gilt ein Diktat als versehentlich: leerer Text, Rückkehr nach „Bereit“, keine Erkennung. Das Feld „✓ Fertig“ bleibt 1800 ms (`FERTIG_ZEIGEN`). Fehlermeldungen bleiben 4 s. Während der Aufnahme hält Funkel den Mac wach (`NSProcessInfo beginActivityWithOptions` mit dem Wert `0x00FFFFFF`, Begründung „Funkel nimmt auf“, im Code als NSActivityUserInitiated bezeichnet) und beendet die Aktivität beim Rückkehren nach „Bereit“. Stand: erfüllt, `src/ablauf.rs:16-21`, `61-132`, `287-308`, `src/kern/mikrofon.rs:45-70`.

W-16 Fehlermeldungen. Soll: Jede Fehlermeldung steht wörtlich im Feld und im Protokoll („Fehler: …“). Vorkommen: „Mikrofon: <Fehler>“ (Start fehlgeschlagen), „Aufnahme: <Fehler>. Der Ton liegt in <Pfad>“, „Aufnahme nicht lesbar: <Fehler>“, „Nichts gehört. Mikrofon stumm oder AirPods an anderem Gerät?“, „Sprachmodell fehlt. Im Menü laden.“, „Sprachmodell lässt sich nicht laden: <Fehler>“, „Nichts erkannt“, „Zwischenablage: <Fehler>“, „Wörterbuch: <Fehler>“, „Modell laden: <Fehler>“, „Download: <Fehler>“, „Download unvollständig“, „Kein Mikrofon gefunden“, „Mikrofon antwortet nicht“, „Aufnahme reagiert nicht“, „Aufnahme lässt sich nicht speichern: <Fehler>“. Bei jedem Fehler im Ablauf wird die Aufnahme beendet, der Mitlauf gestoppt, die Phase auf „Bereit“ gesetzt, die Meldung 4 s gezeigt und das Fenster aktualisiert. Stand: erfüllt, `src/ablauf.rs:293-308`.

## 4. Design

Alle Maße in Punkten, Zeiten in Sekunden. Ebenen sind Core-Animation-Ebenen (`CALayer`).

D-01 Anzeigefenster. Soll: Je Bildschirm gibt es ein durchsichtiges, mausdurchlässiges Fenster (`NSPanel`, Stil Borderless und NonactivatingPanel) in der Größe des Bildschirms, Ebene (`level`) 101, sichtbar auf allen Spaces, auch über Vollbild (Verhalten CanJoinAllSpaces, Stationary, FullScreenAuxiliary, IgnoresCycle), ohne Schatten, nicht opak, Hintergrund durchsichtig. Die Ebenen in der Reihenfolge von unten: Farbrand, grüne Kante, Feld. Das Feld liegt nur auf dem Bildschirm, auf dem die Maus beim Beginn des Diktats stand; der Farbrand liegt auf jedem Bildschirm. Ändert sich die Anordnung der Bildschirme, werden die Fenster neu gebaut, aber nicht während „Hört zu“, „Kein Ton“ oder „Erkennt“. Stand: erfüllt, `src/bildschirm/mod.rs:62-122`, `124-135`.

D-02 Anzeigestufen. Soll: Die Einstellung `anzeige` bestimmt: `beides` zeigt Feld und Rand, `rahmen` nur den Rand, `feld` nur das Feld, `nichts` gar nichts; jeder andere Wert wie `beides`. Prüfweg: `cargo test anzeige_stufen`. Stand: erfüllt, `src/bildschirm/mod.rs:31-38`. Hinweis: Die Fehlerzeile (D-10) erscheint nur mit Feld, der „Fertig“-Rand wird immer ausgeblendet.

D-03 Farbrand, Form und Maske. Soll: Ein Rand mit Radius 28 pt (`RADIUS`) um den ganzen Bildschirm, in zwei Stufen:
- breit: Band 17 pt, Weichzeichner 20 pt;
- schmal: Band 11 pt, Weichzeichner 14 pt.
Die Maske ist ein Bild aus vier Ecken, auf Bildschirmgröße gedehnt: Kantenlänge `2 × (28 + Band + Weich + 6)` pt bei Auflösung des Bildschirms, Mitte (Dehnbereich) 2 Bildpunkte breit. Jeder Bildpunkt hat die Tiefe `t` vom runden Außenrand nach innen; die Deckkraft ist weiß vormultipliziert: außen eine glatte Kante (Deckkraft `clamp(t + 0,5, 0, 1)` in Bildpunkten), nach innen volle Deckkraft bis zur Tiefe `Band − Weich/2`, danach ein weicher Übergang (Smoothstep, `1 − s²(3 − 2s)`) über `Weich` Punkte bis null. Beispiel breit: volle Deckkraft bis 7 pt, null ab 27 pt Tiefe. Beispiel schmal: volle Deckkraft bis 4 pt, null ab 18 pt Tiefe. Prüfweg: `cargo test maske_hat_rand_aber_keine_mitte` (Bild 106 Bildpunkte bei Maßstab 1 für Band 7 und Weich 12). Stand: erfüllt, `src/bildschirm/rand.rs:15-70`.

D-04 Farbrand, Farbverlauf. Soll: Unter der Maske liegen zwei Kegelverläufe (`kCAGradientLayerConic`) übereinander, Seitenlänge `ceil(hypot(Breite, Höhe))` Punkte, Mittelpunkt in der Bildschirmmitte (Start 0,5/0,5, Ende 0,5/1,0), Drehung um die Z-Achse von 0 bis −2π in 5,0 s, endlos, ohne Pendeln (Schlüssel „drehen“). Farben (jeweils 7 Haltepunkte, gleichmäßig verteilt):
- kühl (immer sichtbar): `#8d9fff`, `#bc82f3`, `#f5b9ea`, `#ffba71`, `#ff6778`, `#c686ff`, `#8d9fff`.
- warm (Deckkraft gleich Pegel, W-03, Änderung in 0,12 s): `#ffba71`, `#ff6778`, `#f5b9ea`, `#ffba71`, `#c686ff`, `#ff6778`, `#ffba71`.
Der warme Verlauf startet mit Deckkraft 0. Stand: erfüllt, `src/bildschirm/rand.rs:72-93`, `163-165`.

D-05 Farbrand, Übergänge. Soll:
- Beginn von „Hört zu“: Breite Stufe an (Deckkraft 1), schmale aus; die Wurzel blendet in 0,35 s ein, die grüne Kante in 0,2 s aus.
- Ab 1,3 s nach Beginn: Wechsel zur schmalen Stufe: Die schmale Stufe wird sofort sichtbar und liegt unten (z-Position 0), die breite liegt oben (z-Position 1) und blendet in 0,6 s aus (nie dunkler beim Wechsel).
- „Erkennt“: Die Wurzel blendet in 0,35 s aus, die grüne Kante in 0,26 s ein.
- „Fertig“, „Fehler“, „Hinweis“: Wurzel in 0,35 s aus, grüne Kante in 0,48 s aus.
- „Bereit“: Wurzel in 0,9 s aus, Kante in 0,48 s aus.
Stand: erfüllt, `src/bildschirm/rand.rs:141-178`, `src/bildschirm/mod.rs:133-190`.

D-06 Grüne Kante. Soll: Ein Rahmen derselben Form (Radius 28 pt) mit 8 pt Dicke in `#3fbf7f` (Deckkraft anfangs 0). In „Erkennt“ atmet sie: Deckkraft 1,0 zu 0,55 und zurück, 1,6 s je Richtung (Pendeln, ease in, ease out, endlos, Schlüssel „atmen“). Beim Ausblenden wird die Atem-Animation entfernt. Stand: erfüllt, `src/bildschirm/rand.rs:130-136`, `168-178`, `src/bildschirm/hilfen.rs:39-51`.

D-07 Anzeigefeld, Form. Soll: Das Feld ist 220 pt breit und 56 pt hoch, waagerecht auf dem Bildschirm zentriert (x = gerundet `(Bildschirmbreite − Breite) / 2`), 56 pt über dem unteren Bildschirmrand. Fläche `#111114` bei Deckkraft 0,96, Radius 4 pt, Rand 1 pt in `#37373b`, Schatten mit Deckkraft 0,35, Radius 15 pt, Versatz 0 / −10. Anfangs unsichtbar. Einblenden: 14 pt tiefer starten, in 0,36 s auf Deckkraft 1 und die Zielhöhe steigen. Ausblenden in 0,3 s. Schrift: Systemschrift 16 pt. Stand: erfüllt, `src/bildschirm/feld.rs:12-15`, `54-62`, `107-113`, `214-222`.

D-08 Anzeigefeld, Inhalt je Zustand. Soll (Maße relativ zum Feld, Ursprung unten links; Texte wörtlich):
- Hört zu: roter Punkt `#ff5248`, Rechteck 12 × 12 bei (44, 22), Radius 6; er pulsiert (Skalierung 1,0 zu 0,62 und zurück, 0,7 s je Richtung). Titel „Hört zu“ (Systemschrift 16, Gewicht 0,3, weiß) bei (66, 15), Größe 90 × 22, linksbündig. Laufzeit als `m:ss`, Ziffern in fester Breite (Gewicht 0, weiß mit Deckkraft 0,85) bei (142, 15), Größe 60 × 22, linksbündig, anfangs „0:00“.
- Kein Ton: wie „Hört zu“, aber Titel „Kein Ton“ in `#ffb340`; die Laufzeit zählt die Sekunden seit Beginn des Diktats.
- Erkennt: Punkt, Titel und Laufzeit blenden in 0,15 s aus; eine Spur erscheint: Rechteck 176 × 4 bei (22, 26), Weiß mit Deckkraft 0,14, Radius 2. Darin läuft ein Balken von 59,84 × 4 in `#3fbf7f`, Radius 2, von x = −29,92 nach x = 205,92 in 1,1 s, linear, endlos (Schlüssel „laufen“).
- Fertig: alles blendet in 0,12 s aus; „✓ Fertig“ (Systemschrift 16, Gewicht 0,3, weiß, zentriert) bei (0, 15), Größe 220 × 22 wird eingeblendet.
- Fehler und Hinweis: Das Feld wird 320 pt breit, die Höhe ist Textgröße plus 28 pt, mindestens 56 pt. Der Text (Systemschrift 13, weiß, zentriert, umbrechend) steht bei x = 16 mit 288 pt Breite, senkrecht mittig. Ist das Feld schon sichtbar, blendet es in 0,2 s ein; andere Elemente blenden in 0,15 s aus.
Stand: erfüllt, `src/bildschirm/feld.rs:54-222`.

D-09 Zustandsfolge der Anzeige. Soll: Die Anzeige reagiert so (`src/bildschirm/mod.rs:124-192`):
- „Bereit“: Rand und Feld aus.
- „Hört zu“: Rand an (nur beim ersten Mal), ab 1,3 s schmal, Pegel steuert den warmen Verlauf; Feld mit Sekunden.
- „Kein Ton“: nur das Feld ändert sich.
- „Erkennt“: Rand wird zur grünen Kante, Feld mit Balken.
- „Fertig“: Rand aus, Feld „✓ Fertig“.
- „Fehler“ und „Hinweis“: Rand aus, Feld mit Satz.
Der Zeitzähler wird bei „Bereit“, „Fertig“, „Fehler“ und „Hinweis“ zurückgesetzt.

D-10 Texte im Feld. Soll (wörtlich): „Hört zu“, „Kein Ton“, „✓ Fertig“, die Fehlermeldungen aus W-16 und diese Hinweise: „Taste <Name> gespeichert“, „Neue Taste drücken …“, „Sprachmodell wird geladen: N %“, „Sprachmodell geladen“, „Aufnahme gerettet, im Verlauf“, „Text kopiert“, „Wörterbuch gespeichert“. Hinweise bleiben 2 s („Taste gespeichert“, „Text kopiert“, „Wörterbuch gespeichert“), 3 s („Sprachmodell geladen“, „Aufnahme gerettet, im Verlauf“); „Neue Taste drücken …“ bleibt, bis die Taste kommt, „Sprachmodell wird geladen: N %“ bis zum Abschluss. Stand: erfüllt, `src/main.rs:94-103`, `199-215`, `src/ablauf.rs:248-253`, `src/fenster/mod.rs:186-218`.

D-11 Menüleistensymbol. Soll: Das Symbol ist je Zustand: Ruhe und Hinweis die eigene Vorlage `menueleiste.png` (44 × 44 Bildpunkte, Größe 18 × 18 pt, einfarbige Vorlage, passt sich hell und dunkel an; Inhalt: ein Punkt und ein Haken, schwarz auf durchsichtig); sonst Systemsymbole: Hört zu `mic.fill` (rot, `systemRedColor`), Kein Ton `mic.slash` (rot), Erkennt `waveform`, Fertig `checkmark`, Fehler `exclamationmark.triangle` (rot). Fehlt die Datei, nimmt Funkel das Systemsymbol `mic`. Die Beschreibung fürs Bedienhilfe-System lautet „Funkel“. Stand: erfüllt, `src/anzeige.rs:241-282`.

D-12 Fenster, Aufbau. Soll: Das Fenster hat 1040 × 660 pt (Innenfläche), Mindestgröße 860 × 520, Titel „Funkel“, Stile Titled, Closable, Miniaturizable, Resizable; es ist immer hell (Appearance Aqua), auch wenn der Mac dunkel eingestellt ist. Links eine Seitenleiste von 232 pt Breite in `#f3f1ec`, rechts die Seite auf Weiß. Es öffnet zentriert, wird nach vorn geholt und die App aktiviert. Stand: erfüllt, `src/fenster/mod.rs:20-21`, `125-167`.

D-13 Fenster, Seitenleiste. Soll: Oben das Logo `logo.png` (36 × 36 bei (20, 16); fehlt es, das Symbol `mic` in Markenlila 24 × 24 bei (24, 22)), daneben der Text „Funkel“ in Archivo fett 20 bei (64, 22) in `#17171a`. Darunter drei Einträge der Höhe 44 ab y = 72 im Abstand 44: „Diktate“ (Symbol `text.alignleft`), „Einstellungen“ (`slider.horizontal.3`), „Wörterbuch“ (`character.book.closed`). Symbol 20 × 20 bei x = 24, y = 12; Text bei (56, 12), Größe 15. Der gewählte Eintrag hat Fläche `#f0efea`, links einen 3 pt breiten Streifen in `#24205f`, Text und Symbol in `#17171a` (Text mit Gewicht 0,3); die anderen in `#4a4a50`. Unten links bei x = 24, 56 pt über dem Fensterfuß, 200 × 36: „Version 1.1.1“ und „Läuft offline auf diesem Mac“ (zwei Zeilen, Größe 13, `#6a6969`). Die Versionsnummer kommt aus `Cargo.toml`. Stand: erfüllt, `src/fenster/mod.rs:76-100`.

D-14 Fenster, Farben und Schrift. Soll: Text `#17171a`, zweite Textfarbe `#4a4a50`, leise `#6a6969`, Haarlinie `#dcd9d1`, Markenlila `#24205f`, Rot `#bf3c26`, Grün `#277850`, Seitenleiste `#f3f1ec`, aktiver Eintrag `#f0efea`, Feldrand `#8c887e`, Status „Unfertig“ `#8a5a00`. Titel in Archivo (`ArchivoRoman-Bold`, geladen aus dem Paket per `CTFontManagerRegisterFontsForURL`, Fallback fette Systemschrift), Text in der Systemschrift, Zahlen mit Ziffern fester Breite. Stand: erfüllt, `src/fenster/bausteine.rs:17-26`, `162-180`, `src/fenster/seiten.rs:121`, `src/fenster/mod.rs:66-74`.

D-15 Fenster, Seitenkopf und Abschnitte. Soll: Jede Seite hat links 44 pt Rand (`RAND_INNEN`). Der Titel steht in Archivo fett 30 bei (44, 32), 38 pt hoch; die Unterzeile in Größe 14, `#4a4a50`, bei (44, 74), 20 pt hoch. Ein Abschnittskopf ist ein Streifen von 30 pt Höhe mit einer 2 pt dicken Linie in `#17171a` am unteren Rand und dem Namen in Archivo fett 14, `#4a4a50`. Hauptknopf: gefüllt `#24205f`, Radius 4, 44 pt hoch, weißes Symbol 20 × 20 bei (16, 12), weißer Text (Größe 14, Gewicht 0,3) bei x = 44. Verweise („Ändern →“, „Öffnen →“): Größe 14, Gewicht 0,3, `#24205f`, rechtsbündig. Stand: erfüllt, `src/fenster/seiten.rs:25-57`.

D-16 Fenster, Seite „Diktate“. Soll: Titel „Diktate“, Unterzeile „Zweimal ^ tippen, sprechen, wieder zweimal tippen. Ein Klick auf eine Zeile kopiert den Text.“ (der Tastenname ersetzt `^`). Hauptknopf „Diktat starten“ mit Symbol `mic`, 190 pt breit, rechts bei y = 36 (löst „Umschalten“ aus). Drei Kennzahlen bei y = 112 (Zahl, Archivo fett 30, 180 × 38) und y = 150 (Name, Größe 13, `#6a6969`, 180 × 18), Abstand 190 pt ab x = 44: Anzahl der Diktate von heute mit nichtleerem Text („Diktate heute“), Summe ihrer Sekunden als `m:ss` („Aufnahmezeit heute“), die längste Aufnahme unter den 80 geladenen als `m:ss` („längstes Diktat“). Darunter ab y = 188 die Liste (Rollfläche mit senkrechter Leiste, ohne Hintergrund). Ein Tagesabschnitt heißt „Heute“, „Gestern“ oder `TT.MM.`; 32 pt Abstand vor jedem weiteren Abschnitt. Eine Zeile ist 68 pt hoch mit 1 pt Linie `#dcd9d1`: Uhrzeit (Ziffern, Größe 13, `#6a6969`) bei (0, 24); Kopf (Größe 15, Gewicht 0,3, `#17171a`) bei (76, 14) mit den ersten 7 Wörtern, bei mehr als 7 Wörtern plus „ …“; darunter (Größe 14, `#4a4a50`) bei (76, 36) der ganze Text mit Leerzeichen statt Zeilenumbrüchen; Dauer `m:ss` rechtsbündig 150 pt vor dem rechten Rand; Status rechtsbündig am Rand (Größe 13, Gewicht 0,3): „Fertig“ in `#277850`, „Leer“ in `#bf3c26`, „Unfertig“ in `#8a5a00`. Texte der Sonderfälle: Unfertig: „Nicht fertig erkannt“ und „Aufnahme liegt auf der Platte.“; Leer: „Nichts erkannt“ und „Mikrofon stumm oder zu leise.“. Ohne Einträge: „Noch kein Diktat. Zweimal die Taste tippen und sprechen, dann erscheint der Text hier.“ (Größe 15, `#4a4a50`). Das Fenster zeichnet die Seite neu, wenn es sichtbar und auf „Diktate“ ist und ein Diktat endet oder ein Fehler auftritt. Stand: erfüllt, `src/fenster/seiten.rs:72-152`, `src/fenster/mod.rs:169-184`.

D-17 Fenster, Seite „Einstellungen“. Soll: Titel „Einstellungen“, Unterzeile „Änderungen gelten sofort.“. Abschnitt „Diktat“ (y = 118), vier Zeilen zu je 72 pt mit Linie unten:
- „Taste“, Unterzeile „Zweimal tippen startet, zweimal tippen beendet.“, Symbol `keyboard`; rechts ein umrandetes Feld (1 pt `#8c887e`, Radius 4, 150 × 32) mit dem Tastennamen (Größe 15) und der Verweis „Ändern →“.
- „Sprache“, „Automatisch erkennt Deutsch oder Englisch.“, Symbol `globe`; Auswahlfeld (nicht editierbar, 210 × 28) mit „Automatisch“, „Deutsch“, „Englisch“.
- „Text sofort einfügen“, „Aus: der Text liegt nur in der Zwischenablage.“, Symbol `doc.on.clipboard`; Schalter.
- „Ton, wenn fertig“, ohne Unterzeile, Symbol `speaker.wave.2`; Schalter.
Danach 32 pt Abstand und der Abschnitt „Daten und Freigaben“ mit:
- „Aufnahmen aufbewahren“, „Ton und Text bleiben nur auf diesem Mac.“, Symbol `clock`; Auswahlfeld „1 Tag“, „7 Tage“, „30 Tage“, „Unbegrenzt“ (Standardanzeige bei unbekanntem Wert: „7 Tage“).
- „Freigaben“, „Bedienungshilfen für die Taste, Mikrofon für den Ton.“, Symbol `checkmark.shield`; Status „Erteilt“ (`#277850`) oder „Fehlt“ (`#bf3c26`), nur für die Bedienungshilfen; Verweis „Öffnen →“.
Jede Änderung speichert sofort (F-05). Die Seite wird nicht neu gezeichnet, wenn sich der Zustand der Freigabe später ändert. Stand: erfüllt, `src/fenster/seiten.rs:154-245`.

D-18 Fenster, Seite „Wörterbuch“. Soll: Titel „Wörterbuch“, Unterzeile „Ein Begriff pro Zeile: Namen und Fachwörter, die richtig geschrieben werden sollen.“, Hauptknopf „Wörterbuch speichern“ (Symbol `checkmark`, 230 pt breit). Darunter ein Textfeld mit 1-pt-Rahmen und senkrechter Rolleiste, ab y = 118, Schrift Größe 15, gefüllt mit `woerterbuch.txt`. Speichern schreibt die Datei (legt den Ordner an) und zeigt „Wörterbuch gespeichert“ (2 s); bei Fehler „Wörterbuch: <Fehler>“. Stand: erfüllt, `src/fenster/seiten.rs:247-265`, `src/fenster/mod.rs:200-209`.

D-19 Logo. Soll: Das Logo ist ein Bild von 256 × 256 Bildpunkten: ein abgerundetes Quadrat (Eckenradius etwa 50 Bildpunkte, vollflächig) in `#111114`, links ein roter Punkt `#ff5248` (Durchmesser etwa 61, Mittelpunkt bei (65, 130)), rechts ein grüner Haken `#3fbf7f` mit runden Enden (Ausdehnung etwa von x 136 bis 238 und y 80 bis 168). Es entspricht dem Anzeigefeld mit Punkt und Haken (`docs/entscheidungen.md`, 12.12.2026). Das Programmsymbol `icon.icns` und die Menüleistenvorlage `menueleiste.png` (44 × 44, schwarz auf durchsichtig, Punkt links, Haken rechts) gehören dazu. Maße aus der Bilddatei gemessen, nicht aus Code. Offen: `scripts/logo.py` erzeugt ein anderes Zeichen (lila Kachel `#24205f` mit fünf weißen Schallbalken und einem vierzackigen Stern) und überschreibt beim Aufruf `ressourcen/logo.png`, `menueleiste.png` und `icon.icns`; das aktuelle Bild stammt nicht aus diesem Skript. Beleg: `scripts/logo.py:7-57` gegenüber `ressourcen/logo.png` (Änderung 12.12.2026, 20:16).

## 5. Geschwindigkeiten

Jede Zahl steht im Code, in Kommentaren, in `docs/`, im Commit oder im Protokoll. Was nirgends steht, heißt „nicht gemessen“.

G-01 Zielwert Rest nach dem Stopp. Soll: Der Text erscheint höchstens 0,5 s nach dem Ende des Diktats, solange der Rest hinter dem Mitlauf höchstens 20 s Ton umfasst. Prüfweg: `say -o /tmp/probe.wav --data-format=LEI16@16000 "…"`, dann `FUNKEL_TESTTON=/tmp/probe.wav cargo test --release -- --ignored`; im Betrieb steht „Fertig nach <s> s ab Stopp“ im Protokoll. Stand: offen, nur teilweise nachgewiesen (G-02, G-03). Stand: offen. Mit vollem Fenster liegt der Rest bei 0,67 s (2,5 s Ton) und 0,81 s (12,7 s Ton); der Zielwert wird verfehlt.

G-02 Messung des kurzen Tonfensters (verworfen). Mit `say`-Ton: 2,5 s Ton 0,20 s statt 0,67 s, 12,7 s Ton 0,46 s statt 0,81 s, gemessen am 12.12.2026. Verworfen wegen der Wortabweichungen in W-09. Die Zeiten gelten daher nicht für Funkel.

G-03 Messung im Betrieb (Protokoll `~/Library/Application Support/funkel/funkel.log`, vor der Einführung von `audio_ctx`, daher ohne verkürztes Fenster):
- 11.12.2026, 12:57:24: 3,1 s Ton, 0,0 s vorab, Rest in 8,0 s, fertig 8,9 s nach dem Stopp.
- 12.12.2026, 19:54:20: 13,3 s Ton, 0,0 s vorab, Rest in 2,8 s, fertig 3,4 s nach dem Stopp.
- 12.12.2026, 20:26:31: 54,6 s Ton, 27,1 s vorab (4 Abschnitte), Rest in 0,9 s, fertig 1,1 s nach dem Stopp.
- 12.12.2026, 20:31:45: Rettung, 150,8 s Ton, 0,0 s vorab, Rest in 5,7 s.
Im Protokoll stehen nur 3 Messungen mit „Fertig nach“ seit „Start 1.x“; der Zielwert G-01 ist damit nicht belegt.

G-04 Aufwärmen. Messwerte laut Protokoll 12.12.2026: „Modell bereit, Aufwärmen“ 0,6 s, 0,8 s, 0,8 s, 0,7 s, 0,2 s. Ohne Aufwärmen wartet das erste Diktat 8 s statt 1 s (Kommentar `src/main.rs:126-127`, gemessen am 11.12.2026). Stand: erfüllt.

G-05 Erkennung nach Sprechzeit. `docs/entscheidungen.md` (08.11.2026, Vorgänger): Etwa 1,4 s für 8 s Ton im Release-Build; 76 s Ton mit Mitlauf: 1,1 s nach dem Stopp statt 3,8 s, Wörter 100 % gleich; Sprachbestimmung während der Aufnahme: 0,66 bis 0,83 s statt 1,32 bis 1,61 s nach dem Stopp (09.11.2026). Diese Werte stammen aus dem Vorgänger 0.3.x und sind für 1.1.1 nicht neu gemessen.

G-06 Weitere Zeiten im Code. Mitlauf-Takt 1000 ms; Schreibtakt 500 ms; Anzeigetakt 200 ms; Wächter 5000 ms; Zeitfenster Doppeltipp 550 ms; Totzeit 1600 ms; Mindestdauer eines Diktats 400 ms; Einfügen 80 ms nach der Zwischenablage; Hardware-Pfad 30 ms Wartezeit. Nicht gemessen: Speicherverbrauch im Betrieb, Prozessorlast während der Aufnahme, Dauer des Programmstarts bis zum geladenen Modell, Dauer des Downloads.

## 6. Zuverlässigkeit

Z-01 Abstürze. Soll: Stürzt Funkel oder der Mac ab, fehlen höchstens die letzten 0,5 s Ton. Beim nächsten Start wird die Aufnahme erkannt (W-14). Stand: erfüllt, `src/kern/aufnahme.rs:18`, `src/ablauf.rs:154-181`.

Z-02 Stummes Mikrofon. Soll: Nach 2 s Nullen zeigt das Feld „Kein Ton“, nach 4 s beginnt der Gerätewechsel (W-05). Beim Beenden einer ganz stummen Aufnahme meldet Funkel „Nichts gehört. Mikrofon stumm oder AirPods an anderem Gerät?“. Stand: erfüllt.

Z-03 Fehlendes Modell. Soll: Beim ersten Diktat ohne Modell bleibt die Aufnahme als unfertig liegen und zeigt „Sprachmodell fehlt. Im Menü laden.“. Nach dem Laden erkennt Funkel sie über „Unfertige Aufnahme erkennen“ oder beim nächsten Start. Stand: erfüllt, `src/ablauf.rs:190-197`.

Z-04 Mitlauf-Fehler. Soll: Ein Fehler im Mitlauf kostet nur Zeit; nach zwei Fehlern am selben Stück hört der Mitlauf auf, der Rest wird nach dem Stopp am Stück erkannt. Stand: erfüllt, `src/kern/mitlauf.rs:116-125`.

Z-05 Ungültige Zeichen. Soll: Whisper-Abschnitte mit zerteilten Umlauten brechen die Erkennung nicht ab (W-12). Anlass: Diktat vom 09.12.2026, 13 Minuten, das zweite Stück brach 222-mal an „Invalid UTF-8“ ab (`docs/entscheidungen.md`). Stand: erfüllt.

Z-06 Taube Tastatur. Soll: Reagiert der Systemabgriff nicht mehr, hängt der Wächter ihn neu an (T-07); der Hardware-Pfad springt ein, wenn der Abgriff die Taste nicht binnen 30 ms gesehen hat (T-04). Stand: erfüllt.

Z-07 Tastaturwiederholung. Soll: Gehaltene Tasten (Autorepeat) lösen nie aus. Stand: erfüllt, `src/tasten/mac.rs:197`, `src/tasten/ausloeser.rs:136`.

Z-08 Absturz im Programm. Soll: Das Release-Profil bricht bei einem Programmfehler ab (`panic = "abort"`), damit kein halber Zustand weiterläuft; der Neustart über den LaunchAgent und die Rettung (W-14) holen den Ton zurück. Prüfweg: LaunchAgent von Hand beenden und beobachten. Stand: erfüllt für den Abbruch (`Cargo.toml:30-34`); der LaunchAgent liegt außerhalb des Repositorys (S-04).

Z-09 Dateisystemfehler. Soll: Kann der Text nicht gespeichert werden, steht „Text nicht gespeichert: <Fehler>“ im Protokoll, der Text kommt trotzdem in die Zwischenablage. Stand: erfüllt, `src/ablauf.rs:240-243`.

## 7. Berechtigungen

B-01 Bedienungshilfen (Accessibility). Soll: Notwendig für den Systemabgriff (Taste sehen und verschlucken). Fehlt sie, zeigt das Menü „Freigabe fehlt: Bedienungshilfen öffnen …“, das Fenster „Fehlt“. Der Dialog erscheint beim Start. Stand: erfüllt, `src/tasten/mac.rs:385-406`.

B-02 Eingabeüberwachung (Input Monitoring). Soll: Notwendig für den Hardware-Pfad (IOHID, `kIOHIDRequestTypeListenEvent`). Funkel fragt beim ersten Start einmal und danach alle 60 s beim wiederholten Öffnen. Es gibt keine Anzeige im Menü oder Fenster; der Zustand steht nur im Protokoll. Stand: erfüllt für Anfrage und Protokoll, `src/tasten/hid.rs:115-153`. Offen: keine sichtbare Anzeige in der Oberfläche.

B-03 Mikrofon. Soll: Funkel erfragt die Freigabe beim Start; Begründungstext in `Info.plist` (`NSMicrophoneUsageDescription`): „Funkel hört nur zu, solange du diktierst. Der Ton bleibt auf diesem Mac.“ Das Entitlement `com.apple.security.device.audio-input` ist gesetzt. Stand: erfüllt, `scripts/bauen.sh:31`, `Entitlements.plist`.

B-04 Keine weiteren Rechte. Soll: Funkel nutzt keine Netzwerk-, Kamera-, Kontakte- oder Dateizugriffsrechte; die Entitlements enthalten nur den Mikrofonzugriff. Stand: erfüllt, `Entitlements.plist`.

## 8. Build, Signatur, Installation

S-01 Abhängigkeiten. Soll: `Cargo.toml` (Paket `funkel` 1.1.1, Edition 2021, Lizenz MIT, Autor „Theo Studio“): `serde` 1 mit `derive`, `serde_json` 1, `cpal` 0.15, `whisper-rs` 0.14 mit `metal`, `arboard` 3, `ureq` 2, `dirs` 5, `chrono` 0.4 (nur `clock`, `std`), `core-foundation` 0.10, `objc2` 0.6, `objc2-foundation` 0.3, `objc2-app-kit` 0.3, `objc2-quartz-core` 0.3, `objc2-core-graphics` 0.3, `objc2-core-foundation` 0.3, `block2` 0.6, `dispatch2` 0.3, `libc` 0.2. Release-Profil: `codegen-units` 1, `lto` wahr, `opt-level` 3, `panic` „abort“, `strip` wahr. Versionen sind über `Cargo.lock` festgehalten. Stand: erfüllt, `Cargo.toml:1-34`.

S-02 Bauen. Soll: `bash scripts/bauen.sh` (mit `set -euo pipefail`) liest die Version aus `Cargo.toml`, wählt das Zertifikat aus `FUNKEL_ZERTIFIKAT` oder, wenn leer, das erste „Apple Development“-Zertifikat im Schlüsselbund (`security find-identity -v -p codesigning`); ohne Zertifikat bricht es mit „Kein Signier-Zertifikat gefunden (FUNKEL_ZERTIFIKAT setzen)“ ab. Dann `cargo build --release`, `target/bundle/Funkel.app` neu anlegen, `funkel` nach `Contents/MacOS/funkel`, nach `Contents/Resources/` die Dateien `menueleiste.png`, `icon.icns`, `logo.png`, `archivo-normal.ttf`, `archivo-fett.ttf`, `OFL-archivo.txt`, die `Info.plist` schreiben, Erweiterungsattribute entfernen (`xattr -cr`), signieren, mit `codesign -v` prüfen und die Anforderung (`codesign -dr -`) ausgeben. Stand: erfüllt, `scripts/bauen.sh:1-39`.

S-03 Info.plist und Signatur. Soll: `CFBundleIdentifier` `de.theostudio.funkel`; `CFBundleName` und `CFBundleDisplayName` „Funkel“; `CFBundleExecutable` `funkel`; `CFBundleIconFile` `icon`; `CFBundlePackageType` `APPL`; `CFBundleShortVersionString` und `CFBundleVersion` gleich der Version aus `Cargo.toml`; `LSMinimumSystemVersion` 13.0; `LSUIElement` wahr; `NSMicrophoneUsageDescription` siehe B-03. Signatur: `codesign --force --entitlements Entitlements.plist --sign <Zertifikat> --identifier de.theostudio.funkel`. Prüfweg: `codesign -dr - /Applications/Funkel.app` zeigt die feste Anforderung mit der Kennung, nicht den Hash. Stand: erfüllt, `scripts/bauen.sh:16-37`. Beleg Installation: `defaults read /Applications/Funkel.app/Contents/Info CFBundleShortVersionString` ergibt `1.1.1` (12.12.2026).

S-04 Installieren und Starten. Soll: Die gebaute App wird nach `/Applications/Funkel.app` kopiert. Gestartet wird über den LaunchAgent `de.theostudio.funkel` (Datei `~/Library/LaunchAgents/de.theostudio.funkel.plist`, liegt außerhalb des Repositorys); nach dem Ersetzen der App wird er neu gestartet. Stand: offen für den Inhalt des LaunchAgents: Er steht nicht im Repository und ist hier nicht beschrieben; vorhanden ist die Datei laut Verzeichnisliste vom 12.12.2026.

S-05 Prüfen und CI. Soll: Vor jedem Bau laufen `cargo clippy -- -D warnings` und `cargo test`. Die CI (`.github/workflows/pruefen.yml`, Name „Prüfen“) läuft bei jedem Push, jeder Pull-Anfrage und von Hand auf `macos-latest` mit der stabilen Rust-Werkzeugkette und Clippy, mit Zwischenspeicher (`swatinem/rust-cache@v2`) und denselben zwei Befehlen. Stand: erfüllt, `.github/workflows/pruefen.yml:1-17`.

S-06 Ressourcen. Soll: `ressourcen/` enthält `logo.png` (256 × 256), `menueleiste.png` (44 × 44), `icon.icns`, `archivo-normal.ttf` und `archivo-fett.ttf` (Archivo, Lizenz SIL OFL 1.1 in `OFL-archivo.txt`). Das Verzeichnis `_archiv/2026-12-11-tauri-0.3.9/` enthält den Vorgänger zum Nachschlagen. Stand: erfüllt.

## 9. Offene Punkte

- O-1 (W-09): erledigt, `audio_ctx` bleibt aus, Begründung in W-09 und `docs/entscheidungen.md`.
- O-2 (T-06): Nach dem Lernen einer neuen Taste bleibt der Merker für tote Tasten alt.
- O-3 (D-19): `scripts/logo.py` erzeugt nicht das aktuelle Logo.
- O-4 (B-02): Der Zustand der Eingabeüberwachung ist in der Oberfläche nicht sichtbar.
- O-5 (G-01): Der Zielwert 0,5 s ist mit vollem Fenster nicht erreichbar (0,67 bis 0,81 s Rest). Wege: kleineres Modell (schneller, ungenauer) oder kürzere Stücke im Mitlauf; Entscheidung bei Louis.
- O-6 (S-04): Der LaunchAgent ist nicht im Repository.
- O-7 (F-05): `doppeltipp_ms` und `anzeige` haben keine Bedienung im Programm; Änderungen an `anzeige` wirken erst nach einem Neustart.
- O-8 (F-15): Das Protokoll wird nicht gekürzt.

## 10. Modulkarte

- `Cargo.toml`: Paketbeschreibung, Abhängigkeiten und Release-Profil von Funkel 1.1.1.
- `Entitlements.plist`: Berechtigung für den Mikrofonzugriff unter der gehärteten Laufzeit.
- `scripts/bauen.sh`: Baut `Funkel.app`, schreibt die `Info.plist` und signiert fest mit der Kennung `de.theostudio.funkel`.
- `scripts/logo.py`: Zeichnet ein Zeichen aus Schallbalken und Stern und schreibt Logo, Menüleistenvorlage und Programmsymbol (stimmt nicht mit dem aktuellen Logo überein, siehe D-19).
- `ressourcen/`: Logo, Menüleistenvorlage, Programmsymbol und die Schrift Archivo mit Lizenz.
- `.github/workflows/pruefen.yml`: Führt Clippy und die Tests bei jedem Push aus.
- `STAND.md`: Eine Zeile je Fassung mit dem erreichten Stand.
- `docs/entscheidungen.md`: Entscheidungen mit Datum und Grund seit dem 08.11.2026.
- `docs/datenschutz.md`: Verzeichnis der verarbeiteten Daten, Zwecke, Orte und Fristen.
- `docs/REGELWERK.md`, `docs/ZIELBILD.md`, `docs/ANFORDERUNGEN.md`: Regeln, Zielbild und Anforderungen von Funkel.
- `docs/entwurf/`: Entwurfsbilder und HTML-Entwürfe der Fenster.
- `_archiv/2026-12-11-tauri-0.3.9/`: Der Vorgänger 0.3.9 mit Tauri, Modi und Sprechertrennung.
- `src/main.rs`: Startet das Programm, hängt Taste, Menü, Wächter und Modell zusammen und führt die Menüaktionen aus.
- `src/ablauf.rs`: Steuert den Ablauf Bereit, Hört zu, Erkennt mit Aufnahme, Erkennung, Zwischenablage, Rettung und Anzeige.
- `src/anzeige.rs`: Baut Menüleistensymbol und Menü und reicht Zustände an die Bildschirmanzeige.
- `src/daten.rs`: Einstellungen, Wörterbuch, Whisper-Vorlage, Ordnerpfade und Protokoll.
- `src/kern/mod.rs`: Führt die Module des Kerns zusammen.
- `src/kern/aufnahme.rs`: Nimmt das Mikrofon auf, rechnet auf 16 kHz um, schreibt alle 0,5 s auf die Platte und wacht über Stille.
- `src/kern/ablage.rs`: Schreibt und liest WAV-Dateien und Texte, listet den Verlauf und löscht alte Aufnahmen.
- `src/kern/erkennung.rs`: Kapselt Whisper, bestimmt Sprache und Sprechende und bereinigt Texte.
- `src/kern/mitlauf.rs`: Erkennt Stücke von etwa 20 s schon während der Aufnahme.
- `src/kern/mikrofon.rs`: Fragt die Mikrofon-Freigabe ab und hält den Mac während der Aufnahme wach.
- `src/kern/modell.rs`: Lädt das Sprachmodell einmalig herunter und prüft seine Größe.
- `src/tasten/mod.rs`: Führt die Tastaturmodule zusammen und definiert den Rückruftyp.
- `src/tasten/ausloeser.rs`: Doppeltipp-Logik, Totzeit, Lernen und Rücktasten-Regel.
- `src/tasten/mac.rs`: Systemabgriff, Tastensenden, tote Taste, Wächterfunktionen, Freigabe und Tastennamen.
- `src/tasten/hid.rs`: Liest die Tastatur über IOHID, wenn der Systemabgriff durch gesperrte Eingabe blind ist.
- `src/tasten/zusatz.rs`: Entscheidet, welche Zusatztasten bei künstlichen Anschlägen ergänzt werden.
- `src/bildschirm/mod.rs`: Baut je Bildschirm ein durchsichtiges Fenster und verteilt Zustände auf Rand und Feld.
- `src/bildschirm/rand.rs`: Farbrand mit drehendem Kegelverlauf, Maske und grüner Kante.
- `src/bildschirm/feld.rs`: Das dunkle Anzeigefeld mit Punkt, Titel, Laufzeit, Balken und Haken.
- `src/bildschirm/hilfen.rs`: Hilfen für Ebenen: Farben, Rechtecke, Pendel- und Durchlaufanimationen.
- `src/fenster/mod.rs`: Das Programmfenster mit Seitenleiste, Seitenwechsel und Klickverarbeitung.
- `src/fenster/bausteine.rs`: Gezeichnete Fläche mit Linien und Farbe, Schriften, Farben und Textfelder.
- `src/fenster/seiten.rs`: Die drei Seiten Diktate, Einstellungen und Wörterbuch.


F-30 Mikrofonwahl (1.2.0). Soll: Einstellung `mikrofon` (leer = automatisch). Automatisch: zuerst Mikrofone, die weder Bluetooth (Namensliste in `src/kern/geraete.rs`) noch der Klinkeneingang sind, dann das Standardgerät, dann der Rest; der Klinkeneingang („Externes Mikrofon“) nur auf ausdrückliche Wahl, weil der Mac mini nicht meldet, ob etwas steckt. Menü: Einträge „Mikrofon: …“; Fenster: Auswahlfeld „Mikrofon“. Prüfweg: `cargo test standardmikrofon_zuerst_virtuelle_nie`. Stand: erfüllt, `src/kern/aufnahme.rs`.

F-31 Einstellung „Zum Beenden doppelt tippen“ (`beenden_doppelt`, Standard aus). Menü und Fenster. Prüfweg: `cargo test einfaches_beenden_ein_tipp doppeltes_beenden_braucht_zwei_tipps`.

F-32 Linksklick aufs Menüleistensymbol startet und beendet das Diktat; Rechtsklick öffnet das Menü. Stand: erfüllt, `src/anzeige.rs` (`symbol_gedrueckt`).
