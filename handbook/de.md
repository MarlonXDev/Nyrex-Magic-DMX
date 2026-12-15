# Handbuch Nyrex Magic DMX

Nyrex Magic DMX steuert Licht über DMX direkt vom Desktop. Du baust eine Show aus Fixtures, Szenen, Chasern und Effekten und spielst sie mit Maus, Tastatur und Hotkeys auf der Virtual Console. Ein Hardware-Controller ist nicht nötig. Shows werden als `.nmdx`-Dateien gespeichert.

## Schnellstart

1. Öffne **Ein- / Ausgänge**. Universum 1 sendet schon **Art-Net an 127.0.0.1**, das erreicht HNode oder jeden anderen Art-Net-Empfänger auf diesem PC.
2. Öffne **Fixtures** und klick auf **+ Fixture hinzufügen**. Wähle Fixture, Modus, Anzahl und Startadresse.
3. Öffne **Funktionen** und lege eine **Szene** an. Hake die Fixtures an, stell die Kanalwerte ein und drück **▶ Testen**, um es live zu sehen.
4. Öffne **Virtual Console**, klick auf **Bearbeiten** und dann auf **Buttons für alle Funktionen**. Klick auf **Fertig**.
5. Klick die Buttons, um deine Show zu spielen. Speichern mit **Strg+S**.

## Das Hauptfenster

- **Menüleiste:** Datei (neu, öffnen, speichern, QLC+-Import) und Hilfe (Handbuch, Fehler & Konflikte, Updates, Über).
- **Tab-Leiste:** die Arbeitsbereiche des Programms.
- **Master-Leiste:** BPM mit **TAP** und Beat-LED, der **Grand Master**, die Zahl der **aktiven** Funktionen, **BLACKOUT** und **ALLES STOPP**.
- **Statusleiste:** wie viele Ausgänge aktiv sind, gesendete Pakete, Engine-Rate und ein roter oder gelber Zähler, wenn es Fehler oder Konflikte gibt. Ein Klick auf den Zähler öffnet sie.
- Ein **?** erklärt den Bereich daneben. Fahr mit der Maus darüber oder über ein Element, um einen Tooltip zu sehen.

## Universen, Ein- und Ausgänge

Ein Universum sind 512 DMX-Kanäle. Eine neue Show hat vier Universen; mit **+ Universum** kommen mehr dazu, **− Universum** entfernt das ausgewählte (nur wenn keine Fixtures darin liegen).

Jedes Universum kann **mehrere Ausgänge** gleichzeitig haben, zum Beispiel Art-Net an HNode und sACN an einen echten Node.

### Art-Net

- **Netzwerkadapter:** der Adapter, über den die Pakete rausgehen. `127.0.0.1` heißt nur dieser PC.
- **Zieladresse:** wohin die Pakete gehen. `127.0.0.1` für Programme auf diesem PC, der Knopf **Broadcast** für alle Nodes in dem Netz, oder die IP eines Nodes.
- **Art-Net-Universum:** die Universumsnummer im Netz. Universum 1 der Show ist standardmäßig Art-Net-Universum 0, wie in QLC+.
- **Port:** 6454 ist der Art-Net-Standard.

### HNode und VRSL

HNode hört auf allen Adaptern auf Art-Net an Port 6454. So fütterst du es von diesem PC aus:

1. In **Ein- / Ausgänge** Universum 1 wählen und **Art-Net 127.0.0.1 für dieses Universum nehmen** drücken.
2. In HNode die Art-Net-Adresse `0.0.0.0` und Port `6454` lassen, Serializer **VRSL**.
3. Weitere Universen: Universum 2 bekommt Art-Net-Universum 1, Universum 3 Art-Net-Universum 2 und so weiter.

Lass den **Art-Net-Eingang** dieses Programms auf dem HNode-PC aus. Meist kann nur ein Programm auf Port 6454 hören, und HNode braucht ihn. Sind beide an, warnt das Programm unter **Fehler & Konflikte**.

### E1.31 (sACN)

Mit **Multicast** geht es an die Standard-Multicast-Adresse, ohne Multicast an eine Ziel-IP. sACN-Universen beginnen bei 1. Priorität 100 ist Standard; ein höherer Wert gewinnt bei Empfängern, die Quellen zusammenführen.

### OSC

Sendet jeden geänderten Kanal als OSC-Float (0,0–1,0). Der Standardpfad `/{u}/dmx/{c}` und Port 9000 + Universum passen zu QLC+. `{U}` und `{C}` zählen ab 1 statt ab 0.

### Loopback

Ein Loopback-Ausgang kopiert ein Universum auf eine Loopback-Leitung. Ein anderes Universum kann diese Leitung als **Eingang** nutzen. So lässt sich ein Universum in ein anderes leiten.

### Eingänge

Ein Eingang empfängt DMX (Art-Net, sACN, OSC oder Loopback). Mit **Durchreichen** werden die empfangenen Werte ins Universum gemischt (höchster Wert gewinnt). Eingangskanäle lassen sich auch Widgets der Virtual Console anlernen.

## Fixtures

**+ Fixture hinzufügen** öffnet die Bibliothek:

- **Generische** Fixtures: Dimmer, RGB, RGBW, RGBA, RGBWAUV, Moving Heads, Strobo, Nebel und allgemeine Geräte mit 2–32 Kanälen.
- **VRSL**-Fixtures für VRChat-Welten.
- **★ eigene** Fixtures aus `.qxf`-Dateien (Datei → QLC+-Fixture importieren).
- **QLC+**-Fixtures: ist QLC+ installiert, werden die ganze Fixture-Bibliothek und deine eigenen QLC+-Fixtures automatisch gefunden.

Stell Anzahl, Universum und Startadresse ein. **Nächste freie** sucht eine freie Adresse. **Abstand dazwischen** lässt leere Kanäle zwischen den Fixtures.

Klick ein Fixture in der Liste an, um es zu bearbeiten. Du kannst es umbenennen, verschieben und den **Typ** jedes Kanals ändern. Der Typ ist wichtig: Dimmer- und Farbkanäle mischen den höchsten Wert (HTP) und folgen dem Grand Master; alle anderen Kanäle nehmen den neuesten Wert (LTP). Effekte finden über die Typen Farben, Dimmer, Pan und Tilt.

**Hervorheben** setzt ein Fixture auf voll, damit du es findest. Die **Adress-Karte** unten zeigt, welche Kanäle belegt sind.

## Funktionen

### Szenen

Eine Szene ist eine Sammlung von Kanalwerten. Nur **angehakte** Kanäle gehören zur Szene. Nutz den Farbknopf bei RGB-Fixtures, die Auswahlliste bei Fixtures aus QLC+, **Aktuelle Ausgabe übernehmen**, um den aktuellen Look zu kopieren (zum Beispiel vom Simple Desk), und **▶ Testen**, um Änderungen live zu sehen. **Einblenden** und **Ausblenden** machen Start und Stopp weich.

### Chaser

Ein Chaser spielt Szenen Schritt für Schritt ab. Jeder Schritt hat einen **Fade** (Überblenden in den Schritt) und ein **Halten** (wie lange er stehen bleibt). Mit **Zeit in Beats** zählen beide in Beats des globalen BPM. Reihenfolge: Schleife, hin und her, einmal oder Zufall. Ein Schritt mit Fade 0 und Halten 0 wartet, bis du **Weiter** drückst (Cue-Liste oder ein Weiter-Button).

### Effekte

Effekte erzeugen Werte live. Wähle die Fixtures in der Reihenfolge, in der der Effekt über sie laufen soll.

- **Helligkeit:** Pulsieren, Sägezahn, Rampe runter, Blinken, Stroboskop, Lauflicht, Lauflicht hin und her, Flackern, Funkeln, Feuer, Blitze, Atmen.
- **Farbe:** Regenbogen, Farbübergang, Farb-Lauflicht, Polizei, Farb-Strobo, Zufallsfarben.
- **Bewegung:** Kreis, Acht, Linie waagerecht und senkrecht, Quadrat, Raute, Fächer, Zufallsbewegung.

**Tempo** ist in Durchläufen pro Sekunde, oder schalte **Dem BPM folgen** ein und stell Beats pro Durchlauf ein. **Versatz** verschiebt die Fixtures gegeneinander (0 = zusammen, 1 = gleichmäßig über einen Durchlauf). **Breite** bestimmt, wie lange ein Licht an bleibt. Bewegungseffekte nutzen **Größe** und **Mitte**. Farbeffekte öffnen standardmäßig den Dimmer, damit die Farben sichtbar sind. Die Vorschau zeigt das Ergebnis, bevor es an die Lampen geht.

### Collections

Eine Collection startet und stoppt mehrere Funktionen zusammen.

## Virtual Console

Auf der Virtual Console spielst du die Show. Sie kann mehrere Seiten haben.

Klick auf **Bearbeiten**, um sie zu ändern:

- **Hinzufügen** von Buttons, Fadern, XY-Pads, Farbwählern, Cue-Listen und Texten.
- Ein Widget **ziehen**, um es zu verschieben, an der **Ecke** ziehen, um die Größe zu ändern. Alles rastet am Raster ein.
- Rechts stellst du Beschriftung, Farbe, Aktion, Funktion, Hotkey und externe Steuerung ein.
- **Buttons für alle Funktionen** legt für jede Funktion ohne Button einen an.

Widgets:

- **Button:** Funktion an/aus, Flash solange gedrückt, Blackout, alles stoppen, Tap-Tempo, nächster oder vorheriger Chaser-Schritt.
- **Fader:** Funktions-Intensität, Kanalwert, Grand Master, BPM oder Effekt-Tempo.
- **XY-Pad:** Pan und Tilt für die gewählten Moving Heads.
- **Farbwähler:** setzt die Farbe der gewählten RGB-Fixtures. **Aus** gibt sie wieder frei.
- **Cue-Liste:** zeigt die Schritte eines Chasers; ein Klick auf einen Schritt springt hin, dazu ◀ ▶ ■.
- **Text:** eine Überschrift oder Notiz.

Laufende Funktionen sind orange umrandet.

## Hotkeys

- Im Bearbeiten-Modus ein Widget wählen, auf den Hotkey-Knopf klicken und die Taste drücken (Strg-, Shift- und Alt-Kombinationen gehen). **Esc** bricht ab, **Entf** entfernt ihn.
- Flash-Buttons bleiben an, solange die Taste gedrückt ist.
- Globale Hotkeys (Blackout, alles stoppen, Tap, Seite hoch/runter, Grand Master hoch/runter) stehen unter **Einstellungen → Hotkeys**. Standard: Strg+B Blackout, Shift+Esc alles stoppen, Strg+T Tap, Bild hoch/runter wechselt die Konsolen-Seite.
- Doppelt belegte Tasten stehen unter **Fehler & Konflikte**.

## Externe Steuerung

Im Bearbeiten-Modus auf den Knopf **Externe Steuerung** eines Widgets klicken, dann einen Regler in deiner OSC-App oder am DMX-Eingang bewegen. Das Widget lernt ihn an.

- **OSC:** **OSC-Steuereingang** unter **Einstellungen → Allgemein** einschalten (Standard Port 7701).
- **DMX:** unter **Ein- / Ausgänge** einem Universum einen Eingang geben.

Buttons reagieren ab der Hälfte, Fader folgen dem Wert.

## Simple Desk

Das Simple Desk zeigt rohe Fader für jeden Kanal eines Universums. Fader ziehen oder Mausrad benutzen (Shift = 10er-Schritte). Angefasste Kanäle überschreiben alles und leuchten orange. Doppelklick auf einen Fader gibt ihn frei, oder nimm die Freigabe-Knöpfe.

## Monitor

**Kanäle** zeigt alle 512 Werte eines Universums; Fixture-Anfänge sind markiert. **Fixtures** zeigt jedes Fixture mit aktueller Farbe, Helligkeit und Position.

## Tempo, Grand Master und Blackout

- **TAP** in der Master-Leiste (oder Strg+T) setzt das BPM aus deinem Tippen. Effekte mit **Dem BPM folgen** und Chaser in Beats folgen ihm.
- Der **Grand Master** regelt alle Dimmer- und Farbkanäle.
- **BLACKOUT** setzt alle Dimmer- und Farbkanäle auf null, bis du es wieder ausschaltest.
- **ALLES STOPP** stoppt jede laufende Funktion.

## Import aus QLC+

**Datei → QLC+-Workspace importieren (.qxw)** wandelt eine QLC+-Show um:

- Universen mit Art-Net-, E1.31-, OSC- und Loopback-Aus- und -Eingängen
- Fixtures (mit echter Kanalbelegung, wenn die Fixture-Definition auf diesem PC gefunden wird)
- Szenen, Chaser, Sequenzen, EFX (als Bewegungseffekte), RGB-Matrizen (als passendster Farbeffekt) und Collections
- Buttons, Fader, Cue-Listen, XY-Pads und Texte der Virtual Console mit ihren Tasten

Nach dem Import zeigt ein Bericht, was umgewandelt und was übersprungen wurde (zum Beispiel Shows, Audio, Skripte oder USB-DMX-Ausgänge). Ein importierter Art-Net-Eingang wird ausgeschaltet, damit er HNode nicht Port 6454 wegnimmt. Speichere das Ergebnis als `.nmdx`.

## Fehler und Konflikte

**Einstellungen → Fehler & Konflikte** listet Probleme, durch die etwas nicht funktionieren kann: überlappende Fixtures, Universen ohne Ausgang, zwei Universen mit demselben Ziel, doppelte Hotkeys, Buttons ohne Funktion, Netzwerkfehler und mehr.

- **Bericht kopieren** legt eine Zusammenfassung in die Zwischenablage.
- **Auf GitHub melden** öffnet ein neues Issue mit dem Bericht. Beschreib dort, was passiert ist, und schick es ab.
- **Log-Ordner öffnen** zeigt die Log-Datei.

## Updates

Das Programm sucht bei jedem Start auf GitHub nach einer neuen Version. Gibt es eine, fragt ein Fenster, ob du updaten willst. **Jetzt updaten** lädt das Setup, prüft es und installiert es; danach **startet das Programm von selbst neu**. Ungespeicherte Arbeit bleibt erhalten und wird wieder geöffnet. Nach dem Neustart zeigt das **Update-Log**, was neu, geändert, behoben oder entfernt ist.

Unter **Einstellungen → Updates** kannst du die Suche ausschalten und das ganze Update-Log ansehen.

## Sprachen

Englisch und Deutsch sind eingebaut. Umschalten unter **Einstellungen → Allgemein → Sprache**. Für eine weitere Sprache **Sprachvorlage erstellen** drücken, die Vorlage im selben Ordner als `xx.json` speichern (zum Beispiel `fr.json`), `_code` und `_name` setzen, die Texte übersetzen und neu starten. Eine `handbook.xx.md` daneben übersetzt dieses Handbuch.

## Dateien und Ordner

- Shows: `.nmdx`-Dateien, speicherbar wo du willst. Ein Doppelklick öffnet sie im Programm.
- Einstellungen, Logs, eigene Fixtures und weitere Sprachen: **Einstellungen → Allgemein → Datenordner öffnen**.

## Wenn etwas nicht geht

- **HNode bekommt nichts:** prüfen, ob Universum 1 einen aktiven Art-Net-Ausgang an `127.0.0.1` hat, ob die Statusleiste Pakete zählt und ob der Art-Net-Eingang dieses Programms aus ist.
- **Ein Farbeffekt bleibt dunkel:** das Fixture braucht Rot/Grün/Blau-Kanäle mit dem richtigen Typ; **Dimmer öffnen** prüfen.
- **Moving Heads bewegen sich nicht:** das Fixture braucht Pan- und Tilt-Kanäle mit dem richtigen Typ.
- **Ein Hotkey tut nichts:** erst in den Konsolenbereich klicken; während du in ein Textfeld tippst, sind Hotkeys pausiert.
- **An einem echten Node passiert nichts:** den richtigen Netzwerkadapter wählen und die Broadcast-Adresse oder die IP des Nodes nehmen.
