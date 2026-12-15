# Handbuch Nyrex Magic DMX

Nyrex Magic DMX steuert Licht über DMX direkt vom Desktop. Du patchst deine Fixtures, baust Looks als Szenen, Chaser und Effekte und spielst die Show mit Maus, Tastatur und Hotkeys auf der Virtual Console. Ein Hardware-Controller ist nicht nötig. Das DMX geht als Art-Net, sACN oder OSC ins Netzwerk, zum Beispiel an echte DMX-Nodes oder an HNode für VRSL-Welten in VRChat. Shows werden als `.nmdx`-Dateien gespeichert.

Dieses Handbuch öffnest du jederzeit mit **F1** oder **Help > Handbook**. Klick links auf ein Kapitel, um hinzuspringen; das Kapitel, das du gerade liest, ist markiert. Das Suchfeld über den Kapiteln filtert sie.

## Schnellstart

1. Öffne **Ein- / Ausgänge**. Universum 1 sendet schon **Art-Net an 127.0.0.1**. Das erreicht HNode oder jeden anderen Art-Net-Empfänger auf demselben PC. Für Lampen im Netzwerk siehe das Kapitel Universen, Ein- und Ausgänge.
2. Öffne **Fixtures** und drück **+ Fixture hinzufügen**. Wähle links ein Fixture, dann Modus, Anzahl und Startadresse, und drück **Hinzufügen**.
3. Öffne **Funktionen** und drück **+ Szene**. Hake die Fixtures an, die dazugehören, stell die Werte ein und drück **▶ Testen**, um es an den Lampen zu sehen.
4. Öffne **Virtual Console**, drück **Bearbeiten** und dann **Buttons für alle Funktionen**. Drück **Fertig**.
5. Klick die Buttons, um deine Show zu spielen. Speichern mit **Strg+S**.

## Das Fenster

### Menüleiste und Tabs

Die oberste Zeile enthält die zwei Menüs und die Arbeitsbereiche.

- **File** (Datei) hat Neue Show, Öffnen, die zuletzt geöffneten Shows, Speichern, Speichern unter, den Import von QLC+-Shows, Einstellungen und Beenden.
- **Help** (Hilfe) öffnet dieses Handbuch und das Fenster Über.
- Die Tabs **Fixtures**, **Funktionen**, **Virtual Console**, **Simple Desk**, **Ein- / Ausgänge** und **Monitor** sind die Arbeitsbereiche. Fahr mit der Maus über einen Tab, um zu sehen, wofür er ist.

Wenn eine neue Version da ist, erscheint über den Menüs eine lila Leiste. **Jetzt aktualisieren** installiert sie, **Was ist neu** zeigt die Release-Notizen, das X blendet die Leiste bis später aus (ein kleiner oranger Knopf oben rechts holt sie zurück).

Einstellungen, Handbuch und Über öffnen sich als Fenster in der Mitte des Bildschirms. Das Programm dahinter wird dunkler. Schließen mit dem **X** oben rechts, mit **Esc** oder mit einem Klick daneben.

### Master-Leiste

Die Leiste unter den Tabs ist immer sichtbar:

- **BPM** ist das globale Tempo. Zahl ziehen, Wert tippen oder **TAP** im Takt der Musik drücken. Das kleine Licht daneben blinkt auf jedem Beat.
- **GM** ist der Grand Master. Er regelt alle Dimmer- und Farbkanäle. 100 % ist voll, bei 0 % ist alles dunkel.
- **AKTIV** zeigt, wie viele Funktionen laufen.
- **BLACKOUT** setzt alle Dimmer- und Farbkanäle auf null, bis du nochmal drückst. Positionen und andere Kanäle bleiben, Moving Heads springen also nicht.
- **ALLES STOPP** stoppt jede laufende Funktion.

### Statusleiste

Die unterste Zeile zeigt, wie viele Ausgänge aktiv sind, wie viele Pakete gesendet wurden, die Engine-Rate und den Namen der offenen Show (ein Punkt heißt: ungespeicherte Änderungen). Wenn etwas nicht stimmt, erscheint ein roter oder gelber Zähler; ein Klick darauf öffnet Fehler & Konflikte.

### Hilfe-Zeichen und Tooltips

Ein kleines **?** neben einer Überschrift erklärt diesen Bereich. Fahr mit der Maus darüber, oder über fast jeden Knopf, Fader oder Tab, um eine kurze Erklärung zu sehen.

## Shows und Dateien

- **File > Neue Show** (Strg+N) startet eine leere Show mit vier Universen. Universum 1 sendet Art-Net an 127.0.0.1.
- **File > Öffnen** (Strg+O) öffnet eine `.nmdx`-Datei. Ein Doppelklick auf eine `.nmdx`-Datei in Windows öffnet sie auch.
- **File > Speichern** (Strg+S) und **Speichern unter** (Strg+Shift+S) schreiben die Show. Hat die Show noch keinen Namen, wird der Dateiname ihr Name.
- Die letzte Show öffnet sich beim nächsten Start wieder. Das lässt sich unter Einstellungen > Allgemein abschalten.
- Bevor ein Update installiert wird, bleiben ungespeicherte Änderungen erhalten und werden nach dem Neustart wieder geöffnet.

Das Programm kann nur einmal gleichzeitig laufen, damit nie zwei Kopien unterschiedliche Werte an dieselben Lampen senden. Ein zweiter Start holt das offene Fenster nach vorne; eine per Doppelklick geöffnete `.nmdx`-Datei öffnet sich in diesem Fenster.

## Universen, Ein- und Ausgänge

### Universen

Ein Universum sind 512 DMX-Kanäle. Eine neue Show hat vier. Unter **Ein- / Ausgänge** zeigt die Liste links jedes Universum mit seinen Ausgängen (OUT) und dem Eingang (IN). **+ Universum** fügt eins hinzu, **− Universum** entfernt das ausgewählte; das geht nur, wenn keine Fixtures darauf liegen. Umbenennen im Feld oben rechts.

Jedes Universum kann **mehrere Ausgänge gleichzeitig** haben, zum Beispiel Art-Net an HNode und sACN an einen Node auf der Bühne. Hinzufügen mit den Knöpfen unter den Ausgängen, an- und ausschalten mit dem Schalter, entfernen mit dem X. Die Liste links zeigt in Worten, wohin jedes Universum sendet.

### Art-Net

Art-Net ist der verbreitetste Weg, DMX über ein Netzwerk zu schicken.

- **Senden an**: **Dieser PC** für Programme auf diesem Computer wie HNode, **Broadcast ins Netzwerk** für alle Art-Net-Geräte im Netzwerk, oder **Ein Gerät** für einen einzelnen Node; dann seine Adresse eintragen.
- **Netzwerkadapter**: die Netzwerkkarte, über die die Daten rausgehen, angezeigt mit ihrem Namen, zum Beispiel *Ethernet* (Kabel) oder *WLAN*. Angezeigt werden nur die Namen. **Netzwerk-Adressen anzeigen** unten blendet die Adressen ein; das sind Adressen in deinem Heimnetz, nicht deine Internet-Adresse.
- **Art-Net-Universum**: die Universumsnummer im Netz. Universum 1 der Show ist Art-Net-Universum 0, wie in QLC+. Net, Sub und Uni stehen daneben.
- **Port**: 6454 ist der Art-Net-Standard. Nur ändern, wenn ein Empfänger es verlangt.

### HNode und VRSL

HNode hört auf allen Adaptern auf Art-Net an Port 6454 und macht daraus das Videoraster, das VRSL-Welten lesen. So fütterst du es vom selben PC:

1. Unter **Ein- / Ausgänge** Universum 1 wählen und **Art-Net 127.0.0.1 für dieses Universum nehmen** drücken.
2. In HNode die Art-Net-Adresse `0.0.0.0` und Port `6454` lassen, Serializer **VRSL** wählen.
3. Weitere Universen: Universum 2 bekommt Art-Net-Universum 1, Universum 3 Art-Net-Universum 2 und so weiter.
4. Statusleiste prüfen: der Paketzähler muss steigen.

Lass den **Art-Net-Eingang** von Nyrex Magic DMX auf dem HNode-PC aus. Meist kann nur ein Programm auf Port 6454 hören, und HNode braucht ihn. Sind beide an, zeigt Fehler & Konflikte eine Warnung.

### E1.31 (sACN)

sACN nutzen viele neuere Nodes und LED-Controller. Mit **Multicast** gehen die Pakete an die Standard-Multicast-Adresse des Universums; ohne Multicast eine Ziel-IP eintragen. sACN-Universen beginnen bei 1. **Priorität** 100 ist normal; ein Empfänger, der mehrere Quellen zusammenführt, nimmt die höhere Priorität.

### OSC

OSC sendet jeden geänderten Kanal als Wert von 0,0 bis 1,0, zum Beispiel an TouchDesigner. Der Standardpfad `/{u}/dmx/{c}` und Port 9000 + Universum passen zu QLC+. Im Pfad zählen `{u}` und `{c}` Universum und Kanal ab 0, `{U}` und `{C}` ab 1. Alle paar Sekunden werden alle Kanäle nochmal gesendet.

### Loopback

Ein Loopback-Ausgang kopiert ein Universum auf eine nummerierte Loopback-Leitung. Ein anderes Universum kann diese Leitung als Eingang nutzen. So lässt sich ein Universum im Programm in ein anderes leiten.

### Eingänge und Durchreichen

Jedes Universum kann einen Eingang haben: Art-Net, sACN, OSC oder Loopback. Wähle Typ, Adapter, Port und die Universumsnummer, auf die gehört wird. Mit **Durchreichen** werden die empfangenen Werte ins Universum gemischt; pro Kanal gewinnt der höhere Wert. Der Text unter dem Eingang zeigt, ob Daten ankommen. Eingangskanäle können auch Widgets der Konsole steuern (siehe Externe Steuerung).

## Fixtures

### Fixtures hinzufügen

1. **+ Fixture hinzufügen** drücken.
2. Links nach Hersteller oder Modell suchen oder eine Hersteller-Gruppe per Klick aufklappen, und das Fixture anklicken.
3. Den **Modus** wählen (die Kanalbelegung, auf die dein Fixture eingestellt ist).
4. **Name**, **Anzahl**, **Universum** und **Startadresse** einstellen. **Nächste freie** findet die erste freie Adresse. **Abstand dazwischen** lässt leere Kanäle zwischen mehreren Fixtures.
5. Die Zeile darunter zeigt, welche Kanäle belegt werden, die Liste zeigt die Belegung. **Hinzufügen** drücken.

Mehrere Fixtures bekommen Nummern hinter dem Namen, zum Beispiel Par 1, Par 2.

### Die Fixture-Bibliothek

- **Generische** Fixtures: Dimmer, RGB, RGBW, RGBA, RGBWAUV, Moving Head Spot und Wash, Strobo, Nebelmaschine, Laser und allgemeine Geräte mit 2 bis 32 Kanälen.
- **VRSL** Moving Head und Static Light für VRChat-Welten.
- **Eigenes** markiert deine eigenen Fixtures. Hinzufügen mit **Bibliothek > Fixture-Datei importieren (.qxf)**, oder `.qxf`-Dateien in den Fixture-Ordner legen (**Fixture-Ordner öffnen** im Fenster Fixtures hinzufügen oder im Menü Bibliothek) und **Neu laden** drücken.
- **QLC+** markiert Fixtures aus der QLC+-Bibliothek auf diesem PC. Ist QLC+ installiert, werden seine Bibliothek und deine eigenen QLC+-Fixtures beim Start gefunden. **Bibliothek > QLC+-Fixtures neu suchen** sucht nochmal, zum Beispiel nachdem du in QLC+ ein neues Fixture angelegt hast.

Alle Gruppen sind zuerst zugeklappt, damit die Liste kurz bleibt; ein Klick klappt eine Gruppe auf. Beim Suchen ist jede Gruppe mit Treffer offen. Ein Klick auf den **Stern** vor einem Fixture legt es in die **Favoriten**, die immer die erste Gruppe sind. Dasselbe Fixture steht nie doppelt in der Liste, auch wenn es eingebaut ist und zusätzlich in deiner QLC+-Bibliothek liegt.

### Fixtures bearbeiten und Kanaltypen

Klick ein Fixture in der Liste an, um es rechts zu bearbeiten. Du kannst Name, Universum und Adresse ändern, Kanäle umbenennen, hinzufügen oder entfernen und den **Typ** jedes Kanals festlegen.

Der Typ ist wichtig:

- **Dimmer** und die Farben (Rot, Grün, Blau, Weiß, Amber, UV, Lime) mischen den höchsten Wert (HTP) und folgen Grand Master und Blackout.
- Alle anderen Typen (Pan, Tilt, Gobo, Farbrad, Strobo und so weiter) nehmen den neuesten Wert (LTP).
- Effekte finden über die Typen Farben, Dimmer, Pan und Tilt. Ein Farbeffekt braucht Rot-, Grün- und Blaukanäle; ein Bewegungseffekt braucht Pan und Tilt.

Fixtures aus QLC+, deren Definition fehlt, bekommen allgemeine Kanäle. Stell hier die Typen ein, dann funktionieren auch Effekte mit ihnen.

**Hervorheben** setzt ein Fixture auf volles Weiß, damit du es findest; nochmal drücken gibt es frei. **Löschen** entfernt das Fixture und seine Werte aus Szenen, Effekten und Widgets.

### Adress-Karte

Die Leiste unten zeigt jedes Universum von Kanal 1 bis 512. Graue Blöcke sind Fixtures, das ausgewählte ist orange. Mit der Maus darüber siehst du, welches Fixture einen Kanal belegt. Überlappende Fixtures stehen unter Fehler & Konflikte.

## Funktionen

Der Tab Funktionen listet alles, was deine Show abspielen kann, nach Typ sortiert. Das Licht vor einem Namen ist grün, solange die Funktion läuft. Ein Klick auf den Namen öffnet sie zum Bearbeiten, das kleine ▶ rechts oder ein Doppelklick startet oder stoppt sie. Suchen mit dem Feld oben.

### Szenen

Eine Szene ist ein fester Look: bestimmte Werte für bestimmte Kanäle.

1. **+ Szene** drücken und einen Namen geben.
2. **Fixtures in dieser Szene** öffnen und die Fixtures anhaken.
3. Jedes Fixture zeigt seine Kanäle. Nur **angehakte Kanäle** gehören zur Szene; Kanäle ohne Haken bleiben unberührt, wenn die Szene läuft.
4. Werte mit den Schiebern einstellen. RGB-Fixtures haben einen Farbknopf, Kanäle aus QLC+-Definitionen eine Liste ihrer Funktionen (zum Beispiel Gobo- oder Farbnamen).
5. **▶ Testen** drücken, um es live zu sehen.

**Aktuelle Ausgabe übernehmen** kopiert, was die Lampen gerade zeigen, in die Szene, zum Beispiel einen Look vom Simple Desk. **Alle auf 0** und **Dimmer auf voll** sind Abkürzungen. **Einblenden** und **Ausblenden** machen Start und Stopp weich.

### Chaser

Ein Chaser spielt Szenen nacheinander ab.

1. Zuerst die Szenen anlegen.
2. **+ Chaser** drücken, dann **+ Schritt** oder **Alle Szenen hinzufügen**.
3. Für jeden Schritt die Szene wählen, den **Fade** (Zeit zum Überblenden in den Schritt) und das **Halten** (wie lange der Schritt stehen bleibt).
4. Reihenfolge wählen: Schleife, hin und her, einmal oder Zufall.

Mit **Zeit in Beats** zählen Fade und Halten in Beats des globalen BPM, der Chaser folgt also TAP. Ein Schritt mit Fade 0 und Halten 0 wartet, bis du Weiter drückst (in einer Cue-Liste oder mit einem Weiter-Button). **Zeiten auf alle anwenden** übernimmt die Zeiten des letzten Schritts für alle. Mit den Pfeilen sortieren, mit X einen Schritt entfernen.

### Effekte

Effekte erzeugen Werte live. Wähle den Effekttyp, dann die Fixtures, in der Reihenfolge, in der der Effekt über sie laufen soll. Es gibt 44 Effekttypen:

- **Helligkeit**: Pulsieren, Sägezahn, Rampe runter, Blinken, Stroboskop, Lauflicht, Lauflicht hin und her, Flackern, Funkeln, Feuer, Blitze, Atmen, Herzschlag, Zufalls-Strobo.
- **Farbe**: Regenbogen, Farbübergang, Farb-Lauflicht, Polizei, Farb-Strobo, Zufallsfarben, zwei Farben im Wechsel, Farb-Funkeln.
- **Bewegung**: Kreis, Acht, Linie waagerecht und senkrecht, Quadrat, Raute, Fächer, Zufallsbewegung, Ballyhoo, Tilt-Welle, Pan-Schwenk, Tilt-Schwenk, Spirale, Kreuz, Pendel, Blume, Dreieck, Stern, Lissajous-Schleife, Schere, Tilt-Fächer, Hüpfen.

Der Editor ist von oben nach unten aufgebaut:

- **Effekt**: der Typ, mit kurzer Beschreibung und einer **Vorschau** darunter.
- **Lampen**: Es stehen nur Fixtures da, die diesen Effekt können (Moving Heads bei Movements, RGB-Lampen bei Farben). Klick eine Lampe an, um sie hinzuzufügen oder zu entfernen; die Zahl zeigt die Reihenfolge, in der Lauflichter und Wellen laufen. **Alle passenden nutzen** fügt alle hinzu. Wechselst du zu einem Effekt einer anderen Art, werden die passenden Lampen automatisch gewählt, und eine gelbe Zeile sagt dir, wenn keine Lampe gewählt ist.
- **Timing**: **Eigenes Tempo** mit Langsam, Normal oder Schnell (oder dem Schieber), oder **Im Takt**, dann dauert ein Durchlauf ½ bis 16 Beats des globalen BPM.
- **Lampen alle zusammen / nacheinander**: wie stark die Lampen gegeneinander versetzt sind. Nacheinander ergibt Wellen und Lauflichter.
- **Größe** von klein bis groß bei Movements, **Farben** bei Farbeffekten, **Farbe** für RGB-Lampen bei Helligkeitseffekten.
- **Weitere Einstellungen**: Richtung umdrehen, Breite (wie lange ein Licht bei Blinken, Lauflicht und Funkeln an bleibt), die Mitte von Bewegungsfiguren, **Licht automatisch an** und der Weiß-Kanal.

**Licht automatisch an** ist standardmäßig an. Solange der Effekt läuft, dreht es den Dimmer auf, bei Moving Heads auch Weiß, solange nichts anderes Helligkeit oder Farbe steuert. So fährt ein Movement nie im Dunkeln, und ein Lauflicht auf RGB-Lampen ist sichtbar, ohne vorher eine Farbe zu setzen. Sobald eine Szene, ein Preset oder Effekt Helligkeit oder Farbe setzt, gilt diese.

### Effekt-Vorlagen

**Effekt-Vorlagen** unter den Knöpfen für neue Funktionen enthält über 30 fertige Effekte: Movements wie Ballyhoo, Publikums-Schwenk, Kreuzende Strahlen, Auffächern oder Hüpfen im Takt, Farbeffekte wie Regenbogen-Welle, Polizei oder Ozean und Helligkeitseffekte wie Lauflicht im Takt, Zufalls-Strobo oder Herzschlag. Ein Klick legt den Effekt an, alle passenden Fixtures deiner Show sind schon angehakt: Moving Heads bei Movements, RGB-Fixtures bei Farben. Danach lässt er sich wie jeder andere Effekt ändern.

### Collections

Eine Collection startet und stoppt mehrere Funktionen zusammen, zum Beispiel eine Farbszene plus einen Bewegungseffekt. Hake die Funktionen an, die dazugehören.

## Virtual Console

Auf der Virtual Console spielst du die Show. Sie kann mehrere Seiten haben; umschalten mit den Seitenknöpfen oder Bild hoch und Bild runter.

### Spielen

- Klick einen **Button**, um seine Funktion zu starten oder zu stoppen. Eine laufende Funktion hat ein leuchtendes Licht und einen farbigen Rahmen.
- Einen **Fader** hoch oder runter ziehen.
- In einem **XY-Pad** ziehen, um Moving Heads zu bewegen.
- Mit gedrückter **rechter Maustaste** ziehen, um dich auf der Seite zu bewegen; die Seite geht nach rechts und unten so weit weiter, wie du brauchst. Das Mausrad scrollt (mit Shift seitwärts), **Zurück zum Anfang** unten rechts springt zurück. Das geht auch im Bearbeiten-Modus.
- In einem **Farbwähler** eine Farbe klicken; **Aus** gibt die Fixtures an die Show zurück.
- In einer **Cue-Liste** einen Schritt anklicken, um hinzuspringen, ◀ ▶ für zurück und weiter, ■ für Stopp.

### Bearbeiten-Modus

Drück oben rechts **Bearbeiten**. Jetzt kannst du:

- Widgets mit den Knöpfen in der zweiten Zeile **hinzufügen**.
- Ein Widget durch Ziehen **verschieben** und an der Ecke unten rechts in der **Größe ändern**. Alles rastet am Raster ein (Rastergröße daneben).
- Ein Widget **auswählen** und rechts einstellen: Beschriftung, Farbe, Position, Größe, was es tut, Hotkey und externe Steuerung. Bei einem Button, der einen Effekt startet, stehen rechts auch die Fixtures dieses Effekts, so lassen sich die Moving Heads für ein Movement direkt dort anhaken; **Für alle Movement-Buttons auf dieser Seite nutzen** kopiert die Liste auf die anderen Effekt-Buttons derselben Art.
- Seiten mit **+** hinzufügen, unter **Seitenname** umbenennen und mit **Seite löschen** entfernen.
- **Buttons für alle Funktionen** legt für jede Funktion, die auf dieser Seite noch keinen Button hat, einen an.

Tastenkürzel im Bearbeiten-Modus: **Strg+C** kopieren, **Strg+X** ausschneiden, **Strg+V** einfügen, **Strg+D** duplizieren, **Strg+Z** rückgängig, **Strg+Y** oder **Strg+Shift+Z** wiederholen, **Entf** oder **Rücktaste** löscht das gewählte Widget, die **Pfeiltasten** verschieben es um einen Rasterschritt (mit Shift um fünf), **Esc** hebt die Auswahl auf. Kopierte Widgets lassen sich auch in eine andere Show einfügen. **Rückgängig** und **Wiederholen** gibt es auch als Knöpfe in der Bearbeiten-Zeile.

Mit **Fertig** wieder spielen.

### Widgets

- **Button**: Funktion an und aus, Flash solange gedrückt, Blackout, alles stoppen, Tap-Tempo oder nächster/vorheriger Schritt eines Chasers.
- **Fader**: Funktions-Intensität (startet und stoppt die Funktion auch), Kanalwert für gewählte Kanäle, Grand Master, BPM (60 bis 200) oder Effekt-Tempo (0,25× bis 4×).
- **XY-Pad**: Pan und Tilt der gewählten Moving Heads, mit 16 Bit, wenn das Fixture Fein-Kanäle hat.
- **Farbwähler**: zwölf Farben und Aus für die gewählten RGB-Fixtures.
- **Cue-Liste**: die Schritte eines Chasers mit ihren Zeiten.
- **Text**: eine Überschrift, um die Seite zu gliedern.
- **Preset**: ein Klick setzt eine Helligkeit, eine Farbe oder eine Position für gewählte Fixtures (siehe Presets).

### Presets

Presets sind fertige Button-Reihen. Im Bearbeiten-Modus in der zweiten Zeile **Presets** öffnen:

- **Helligkeits-Reihe**: 100 %, 75 %, 50 %, 25 %, 10 % und Aus für jedes Fixture mit Dimmer.
- **Farb-Reihe**: zwölf Farben für jedes RGB-Fixture.
- **Positions-Reihe**: Mitte, Publikum, Boden, Nach oben, Links, Rechts und Decke für Moving Heads.
- **Movement-Reihe**: zehn Movements als Effekte für deine Moving Heads.
- **Effekt-Reihe**: zehn Farb- und Helligkeitseffekte.
- **Neue Seite mit allen Presets** legt eine Seite mit allen fünf Reihen an.

Ein Klick schaltet ein Preset ein, nochmal klicken gibt die Fixtures an die Show zurück. In jeder Reihe ist immer nur ein Preset an, so lassen sich Helligkeit, Farbe und Position kombinieren. Eine Reihe nutzt beim Anlegen alle passenden Fixtures deiner Show. Zum Ändern **Bearbeiten** drücken, das Preset anklicken und rechts die Fixtures anhaken; **Diese Fixtures für die ganze Reihe nutzen** kopiert die Liste auf die anderen Buttons der Reihe. Movement- und Effekt-Buttons starten Effekte; wähl so einen Button im Bearbeiten-Modus aus und hak rechts seine Moving Heads oder Lampen an, oder nutze den Tab Funktionen. Die letzte Aktion gewinnt immer: Eine Szene, ein Chaser oder Effekt, den du startest, übernimmt die Kanäle, die er nutzt, von den Presets. Ein Farbeffekt ersetzt also ein Farb-Preset und ein Movement eine Position. **Aus** endet, sobald du eine Farbe wählst oder auf diesen Lampen etwas startest. **ALLES STOPP** stoppt alle Funktionen und gibt alle Presets frei. Ein gelbes **!** auf einem Preset heißt, dass es noch keine Fixtures hat. Das **?** neben Presets zeigt diese Erklärung nochmal.

### Hotkeys für Widgets

Im Bearbeiten-Modus das Widget auswählen, auf den Hotkey-Knopf klicken und die Taste drücken. Kombinationen mit Strg, Shift und Alt gehen. **Esc** bricht ab, **Entf** entfernt den Hotkey. Flash-Buttons bleiben an, solange die Taste gedrückt ist. Eine doppelt belegte Taste erscheint unter Fehler & Konflikte.

### Externe Steuerung

Widgets lassen sich auch von einem MIDI-Controller, einer OSC-App (zum Beispiel TouchOSC) oder einem DMX-Eingang spielen.

1. Für MIDI den Controller unter Einstellungen > Controller einschalten. Für OSC unter Einstellungen > Allgemein **OSC-Steuereingang** einschalten (Standard Port 7701). Für DMX unter Ein- / Ausgänge einem Universum einen Eingang geben.
2. Im Bearbeiten-Modus das Widget auswählen und den Knopf unter **Externe Steuerung** klicken.
3. Das Pad drücken, den Fader bewegen oder die OSC-Nachricht senden. Das Widget lernt sie an.

Buttons reagieren ab der Hälfte, Fader folgen dem Wert. Flash-Buttons bleiben an, solange ein MIDI-Pad gedrückt ist.

## Controller (MIDI)

Jeder USB-MIDI-Controller funktioniert, zum Beispiel ein APC mini, ein Launchpad, ein X-Touch oder eine Faderbox.

1. Controller einstecken und **Einstellungen > Controller** öffnen. Steht er nicht in der Liste, **Neu suchen** drücken.
2. Mit seinem Schalter einschalten. Ein grüner Punkt zeigt, dass er verbunden ist.
3. **Letzte Nachricht** zeigt, was der Controller sendet; so siehst du, ob er funktioniert.
4. Pads und Fader wie unter Externe Steuerung beschrieben an Konsolen-Widgets anlernen.

Mit **Controller-Knöpfe leuchten lassen** leuchten bei Controllern mit LEDs die Pads, solange ihre Funktion läuft. Unter Windows kann immer nur ein Programm ein MIDI-Gerät nutzen; zeigt ein Gerät einen Fehler, andere Programme schließen, die es nutzen, und das Gerät aus- und wieder einschalten.

## Simple Desk

Das Simple Desk zeigt für jeden der 512 Kanäle des gewählten Universums einen Fader. Seitlich scrollen mit der Scrollleiste unten, oder springen mit **Zu Kanal** und den Bereichsknöpfen.

Jedes Fixture hat einen Rahmen um seine Fader mit Name und Kanalbereich oben, und ein heller Strich markiert, wo das Fixture endet. Jeder Fader zeigt Kanalnummer, Kanalname und eine farbige Linie für den Typ.

- Fader ziehen, oder das **Mausrad** darüber nutzen (Shift für 10er-Schritte).
- **Rechtsklick** auf einen Fader für voll, halb, null oder freigeben.
- **Doppelklick** gibt den Kanal frei.
- **Doppelklick auf die Zahl** unter einem Fader, um einen Wert einzutippen, dann Enter (Esc bricht ab).

**Werte als** oben rechts schaltet alle Desk-Zahlen zwischen DMX-Werten (0–255) und Prozent um; eingetippte Werte nutzen dieselbe Einheit.

Ein Kanal, den du am Desk angefasst hast, **überschreibt die ganze Show** und ist orange markiert; der Zähler in der Leiste zeigt, wie viele gehalten werden. **Universum freigeben** und **Alle Universen freigeben** geben sie zurück. Die graue Füllung im Fader zeigt, was wirklich rausgeht.

## Monitor

- **Kanäle** zeigt alle 512 Werte eines Universums als Raster. Die Legende oben erklärt Farben und Kürzel (DIM, R, G, B, PAN, TILT, STRB und so weiter), ein heller Strich markiert, wo ein Fixture beginnt, und benachbarte Fixtures haben unterschiedliche Töne. Mit der Maus über einem Feld siehst du Fixture, Kategorie und Kanal.
- **Fixtures** zeigt jedes Fixture als Karte mit aktueller Farbe und Helligkeit, sortiert in Kategorien: Moving Heads, Farbe / LED, Dimmer, Strobos, Effekte und Sonstige.
- **Liste** zeigt jedes Fixture in einer Zeile mit allen Kanälen und Werten, genauso sortiert.

## Wie die Ausgabe gemischt wird

Für jeden Kanal berechnet das Programm etwa 44-mal pro Sekunde einen Wert:

1. Laufende Funktionen in der Reihenfolge, in der sie gestartet wurden. Dimmer- und Farbkanäle nehmen den höchsten Wert (HTP), alle anderen den Wert der neuesten Funktion (LTP). Fades blenden weich.
2. Eingänge mit Durchreichen kommen dazu (höchster Wert gewinnt).
3. Werte, die am Simple Desk, in XY-Pads, Farbwählern und Kanal-Fadern gehalten werden, ersetzen alles.
4. Der Grand Master regelt Dimmer- und Farbkanäle.
5. Blackout setzt Dimmer- und Farbkanäle auf null.

## Tastenkürzel

- **F1**: Handbuch
- **Strg+,**: Einstellungen
- **Strg+N / Strg+O / Strg+S / Strg+Shift+S**: neu, öffnen, speichern, speichern unter
- **Strg+B**: Blackout
- **Shift+Esc**: alles stoppen
- **Strg+T**: Tap-Tempo
- **Strg+Rücktaste**: zuletzt gestartete Funktion stoppen
- **Alt+Hoch / Alt+Runter**: BPM hoch oder runter
- **Strg+Hoch / Strg+Runter**: Grand Master hoch oder runter, **Strg+Pos1 / Strg+Ende**: Grand Master auf 100 % oder 0 %
- **Strg+R**: alle Simple-Desk-Kanäle freigeben
- **Bild hoch / Bild runter**: vorherige oder nächste Konsolen-Seite, **Strg+1 … Strg+5**: Konsolen-Seite 1 bis 5
- **Strg+E**: Konsole Bearbeiten an oder aus
- **F2 … F7**: Fixtures, Funktionen, Virtual Console, Simple Desk, Ein- / Ausgänge, Monitor
- **F11**: Vollbild

Diese Show-Hotkeys lassen sich unter Einstellungen > Hotkeys ändern. Shows aus älteren Versionen starten mit weniger Hotkeys; **Standard-Hotkeys hinzufügen** ergänzt die fehlenden, ohne schon belegte Tasten anzufassen. Hotkeys sind pausiert, während du in ein Textfeld tippst oder ein Fenster wie dieses offen ist.

## Import aus QLC+

**File > QLC+-Workspace importieren (.qxw)** wandelt eine QLC+-Show um:

- Universen mit Art-Net-, E1.31-, OSC- und Loopback-Aus- und -Eingängen, mit IP-Adressen und Universumsnummern
- Fixtures, mit ihrer echten Kanalbelegung, wenn die Fixture-Definition auf diesem PC gefunden wird
- Szenen, Chaser, Sequenzen, EFX (als Bewegungseffekte), RGB-Matrizen (als passendster Farbeffekt) und Collections
- die Virtual Console: Buttons mit Tasten und Farben, Fader, Cue-Listen, XY-Pads und Rahmentitel

Ein Bericht zeigt, was umgewandelt und was übersprungen wurde, zum Beispiel Shows, Audio, Skripte oder USB-DMX-Ausgänge. Ein importierter Art-Net-Eingang wird ausgeschaltet, damit er HNode nicht Port 6454 wegnimmt. Der Import ist noch nicht gespeichert: mit **File > Speichern** behältst du ihn als `.nmdx`-Datei.

## Einstellungen

Die Einstellungen öffnest du mit **File > Einstellungen** oder **Strg+,**.

### Allgemein

Sprache, Design (Hell, Dunkel oder Midnight), Größe der Oberfläche, DMX-Bildrate (44 Hz ist der DMX-Standard), letzte Show beim Start öffnen, QLC+-Fixture-Bibliothek nutzen und der OSC-Steuereingang. **Datenordner öffnen** zeigt, wo Einstellungen, Logs und deine Fixtures liegen.

### Updates

- **Nach Updates suchen**: bei jedem Start, einmal am Tag, einmal pro Woche oder nie (dann nur mit **Jetzt prüfen**).
- **Während des Betriebs**: zusätzlich alle 15 Minuten leise nachsehen, damit eine neue Version ein paar Minuten nach der Veröffentlichung erscheint, ohne Neustart. Hat sich nichts geändert, wird nichts geladen.
- **Wenn ein Update gefunden wird**:
  - **In einem Fenster fragen**: beim Start fragt ein Fenster in der Mitte, ob jetzt aktualisiert werden soll; das Programm startet danach von selbst neu. Updates, die während des Betriebs gefunden werden, zeigen nur die Leiste, damit die Show nicht unterbrochen wird.
  - **Nur die Leiste oben zeigen**: kein Fenster, nur die lila Leiste; klick auf **Jetzt aktualisieren**, wenn du bereit bist.
  - **Im Hintergrund laden, beim Schließen installieren**: nichts unterbricht die Show; das Update wird beim Schließen des Programms installiert, der nächste Start nutzt die neue Version.
- **Update-Log**: nach einem Update zeigen, was neu ist.

Unter den Optionen steht das ganze Update-Log aller Versionen.

### Hotkeys

Die Show-Hotkeys mit ihrer Aktion. Auf die Taste klicken, um sie zu ändern, X zum Entfernen, **+ Hotkey** zum Hinzufügen. Darunter stehen alle Widget-Hotkeys der Konsole.

### Controller

MIDI-Controller, siehe das Kapitel Controller (MIDI).

### Fehler und Konflikte

Diese Seite listet Probleme, durch die etwas nicht funktionieren kann: überlappende Fixtures, Universen mit Fixtures aber ohne Ausgang, zwei Universen mit demselben Ziel, doppelt belegte Tasten, Buttons ohne Funktion, Effekte ohne passende Kanäle, Netzwerkfehler und mehr.

- **Bericht kopieren** kopiert eine Zusammenfassung mit Version, Konflikten und letzten Fehlern.
- **Auf GitHub melden** öffnet ein neues GitHub-Issue mit dieser Zusammenfassung. Schreib dazu, was passiert ist, und schick es dort ab.
- **Log-Ordner öffnen** zeigt die Log-Datei.

### Über

Version, Autor (NyrexFur / MarlonXDev), Links zur GitHub-Seite, zu allen Versionen und zur Fehlermeldung, die MIT-Lizenz mit vollem Text und die Open-Source-Bibliotheken, die das Programm nutzt.

## Updates

Wird ein Update installiert, schließt sich das Programm, das Setup läuft und das Programm startet mit deiner Show neu. Nach dem Neustart zeigt das Update-Log, was **neu**, **geändert**, **behoben** oder **entfernt** ist.

## Sprachen

Englisch ist Standard. Deutsch ist eingebaut; umschalten unter Einstellungen > Allgemein. Für eine weitere Sprache **Sprachvorlage erstellen** drücken, die Datei im selben Ordner als `xx.json` speichern (zum Beispiel `fr.json`), `_code` und `_name` setzen, die Texte übersetzen und neu starten. Eine `handbook.xx.md` daneben übersetzt dieses Handbuch.

## Dateien und Ordner

- Shows: `.nmdx`-Dateien, wo immer du sie speicherst.
- Einstellungen, Logs, eigene Fixtures und weitere Sprachen: Einstellungen > Allgemein > **Datenordner öffnen**.

## Wenn etwas nicht geht

- **HNode bekommt nichts**: Universum 1 braucht einen aktiven Art-Net-Ausgang an `127.0.0.1`, der Paketzähler in der Statusleiste muss steigen, und der Art-Net-Eingang dieses Programms muss aus sein.
- **Ein Farbeffekt bleibt dunkel**: das Fixture braucht Rot-, Grün- und Blaukanäle mit dem richtigen Typ, und **Dimmer öffnen** sollte an sein.
- **Moving Heads bewegen sich nicht**: das Fixture braucht Pan- und Tilt-Kanäle mit dem richtigen Typ.
- **Eine Lampe reagiert nicht auf die Show**: Simple Desk prüfen; ein gehaltener Kanal überschreibt die Show. Gib ihn frei.
- **Ein Hotkey tut nichts**: offene Fenster schließen und ins Programm klicken; während du tippst, sind Hotkeys pausiert.
- **An einem echten Node kommt nichts an**: den richtigen Netzwerkadapter wählen und die IP des Nodes oder die Broadcast-Adresse nehmen.
- **Ein MIDI-Controller tut nichts**: Einstellungen > Controller prüfen. Er muss eingeschaltet sein und einen grünen Punkt zeigen, und Letzte Nachricht muss sich ändern, wenn du ein Pad drückst. Dann das Pad an ein Widget anlernen.
- **Beim erneuten Starten passiert nichts**: das Programm ist schon offen; das offene Fenster kommt nach vorne.
