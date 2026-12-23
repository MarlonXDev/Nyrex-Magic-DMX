# Handbuch Nyrex Magic DMX

Nyrex Magic DMX steuert Licht über DMX direkt vom Desktop. Du patchst deine Fixtures, baust Looks als Szenen, Chaser und Effekte und spielst die Show mit Maus, Tastatur und Hotkeys auf der Virtual Console. Ein Hardware-Controller ist nicht nötig. Das DMX geht als Art-Net, sACN oder OSC ins Netzwerk, zum Beispiel an echte DMX-Nodes oder an HNode für VRSL-Welten in VRChat. Shows werden als `.nmdx`-Dateien gespeichert.

Dieses Handbuch öffnest du jederzeit mit **F1** oder **Help > Handbook**. Klick links auf ein Kapitel, um hinzuspringen; das Kapitel, das du gerade liest, ist markiert.

Blau unterstrichene Wörter sind Links. Sie springen zu einem anderen Kapitel oder öffnen den Tab, den sie nennen, und **Zurück** oben links bringt dich wieder dahin, wo du warst. Das Suchfeld findet jedes Kapitel, in dem alle eingetippten Wörter vorkommen, markiert sie gelb und zeigt die Trefferzahl neben jedem Kapitel; Enter springt zum ersten Treffer. Was die kleinen Kanal-Icons bedeuten, steht unter [Kanal-Icons](#Kanal-Icons).

![Das Hauptfenster mit der Virtual Console](img:main)

## Schnellstart

1. Öffne [Ein- / Ausgänge](tab:io). Universum 1 sendet schon **Art-Net an 127.0.0.1**. Das erreicht HNode oder jeden anderen Art-Net-Empfänger auf demselben PC. Für Lampen im Netzwerk siehe [Universen, Ein- und Ausgänge](#Universen, Ein- und Ausgänge).
2. Öffne [Fixtures](tab:fixtures) und drück **+ Fixture hinzufügen**. Wähle links ein Fixture, dann Modus, Anzahl und Startadresse, und drück **Hinzufügen**.
3. Öffne [Funktionen](tab:functions) und drück **+ Szene**, oder nimm einen fertigen Effekt aus der [Effekt-Galerie](#Effekt-Galerie). Hake die Fixtures an, die dazugehören, stell die Werte ein und drück **▶ Testen**, um es an den Lampen zu sehen.
4. Öffne [Virtual Console](tab:console), drück **Bearbeiten** und dann **Buttons für alle Funktionen**. Drück **Fertig**.
5. Klick die Buttons, um deine Show zu spielen. Speichern mit **Strg+S**.
6. Um ein ganzes Set vorher zu planen, leg es auf der [Show-Zeitleiste](#Show-Zeitleiste) an.

## Das Fenster

### Menüleiste und Tabs

Die oberste Zeile enthält die zwei Menüs und die Arbeitsbereiche.

- **File** (Datei) hat Neue Show, Öffnen, die zuletzt geöffneten Shows, Speichern, Speichern unter, Versionen, Änderungsverlauf, den Import aus QLC+ und Unity, das Bühnenfenster, Einstellungen und Beenden.
- **Help** (Hilfe) öffnet dieses Handbuch und das Fenster Über.
- Die Tabs **Fixtures**, **Funktionen**, **Virtual Console**, **Simple Desk**, **Ein- / Ausgänge**, **Monitor**, **Show** und **Bühne** sind die Arbeitsbereiche. Fahr mit der Maus über einen Tab, um zu sehen, wofür er ist.

**Sitzung** oben rechts öffnet die gemeinsame Sitzung. Sind Leute verbunden, zeigt der Knopf für jede Person ein farbiges Kästchen mit dem ersten Buchstaben, und kleine Striche über den Tabs zeigen, wo gerade wer arbeitet.

Wenn eine neue Version da ist, erscheint über den Menüs eine lila Leiste. **Jetzt aktualisieren** installiert sie, **Was ist neu** zeigt die Release-Notizen, das X blendet die Leiste bis später aus (ein kleiner oranger Knopf oben rechts holt sie zurück).

Einstellungen, Handbuch und Über öffnen sich als Fenster in der Mitte des Bildschirms. Das Programm dahinter wird dunkler. Schließen mit dem **X** oben rechts, mit **Esc** oder mit einem Klick daneben.

### Master-Leiste

Die Leiste unter den Tabs ist immer sichtbar:

- **BPM** ist das globale Tempo. Zahl ziehen, Wert tippen oder **TAP** im Takt der Musik drücken. Das kleine Licht daneben blinkt auf jedem Beat.
- **GM** ist der Grand Master. Er regelt alle Dimmer- und Farbkanäle. 100 % ist voll, bei 0 % ist alles dunkel.
- **AKTIV** zeigt, wie viele Funktionen laufen.
- **BLACKOUT** setzt alle Dimmer- und Farbkanäle auf null, bis du nochmal drückst. Positionen und andere Kanäle bleiben, Moving Heads springen also nicht.
- **ALLES STOPP** stoppt jede laufende Funktion.
- **BLIND** startet den Blind-Modus, siehe das Kapitel Blind-Modus.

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

### Versionen

Das Programm sichert deine Show im Hintergrund, alle 2 Minuten, wenn sich etwas geändert hat, und jedes Mal beim Speichern. **File > Versionen** listet diese Versionen mit Uhrzeit und Größe. Wähl eine aus und drück **Diese Version wiederherstellen**; der jetzige Stand wird vorher selbst als Version gesichert, es geht also nichts verloren. In der Liste stellst du auch den Abstand ein (1, 2, 5 oder 10 Minuten, oder aus) und kannst **Jetzt eine Version sichern**.

Ältere Versionen werden ausgedünnt: Die neuesten 30 bleiben, danach drei Tage lang eine pro Stunde, danach zwei Monate lang eine pro Tag. Wurde das Programm nicht richtig beendet, bietet der nächste Start die letzte automatische Version an.

### Änderungsverlauf und Rückgängig

**Strg+Z** und **Strg+Y** funktionieren in jedem Tab. **File > Änderungsverlauf** listet alle Änderungen seit dem Öffnen der Show, mit Uhrzeit, Person und was geändert wurde. **Zurücknehmen** macht nur diese eine Änderung rückgängig und behält alles, was danach kam; **Wiederherstellen** holt sie zurück.

Das Programm kann nur einmal gleichzeitig laufen, damit nie zwei Kopien unterschiedliche Werte an dieselben Lampen senden. Ein zweiter Start holt das offene Fenster nach vorne; eine per Doppelklick geöffnete `.nmdx`-Datei öffnet sich in diesem Fenster.

## Universen, Ein- und Ausgänge

### Universen

Ein Universum sind 512 DMX-Kanäle. Eine neue Show hat vier. Unter **Ein- / Ausgänge** zeigt die Liste links jedes Universum mit seinen Ausgängen (OUT) und dem Eingang (IN). **+ Universum** fügt eins hinzu, **− Universum** entfernt das ausgewählte; das geht nur, wenn keine Fixtures darauf liegen. Umbenennen im Feld oben rechts.

Jedes Universum kann **mehrere Ausgänge gleichzeitig** haben, zum Beispiel Art-Net an HNode und sACN an einen Node auf der Bühne. Hinzufügen mit den Knöpfen unter den Ausgängen, an- und ausschalten mit dem Schalter, entfernen mit dem X. Die Liste links zeigt in Worten, wohin jedes Universum sendet.


### Übersicht aller Anschlüsse

**Übersicht** ganz oben in der Universenliste zeigt alles auf einmal, wie die Ein-/Ausgabe-Seite von QLC+:

- Eine Tabelle mit jedem Universum, seinen Fixtures, wohin es sendet, worauf es hört und wie viele seiner 512 Kanäle über null sind. Ein grüner Punkt heißt, der Ausgang ist an, ein blauer Punkt, dass gerade Daten reinkommen. Klick eine Zeile an, um das Universum zu ändern.
- **Netzwerkadapter** listet die Adapter dieses PCs und welche Universen auf welchem senden oder hören.
- **MIDI-Geräte** listet die eingesteckten MIDI-Ein- und Ausgänge und wofür sie benutzt werden: als Controller oder als Ein- oder Ausgang eines Universums. **Aktualisieren** sucht nochmal, nachdem du etwas eingesteckt hast.
- **Loopback-Leitungen** zeigt, welches Universum auf eine Leitung schreibt und welches sie liest.
- **Echte Controller** zeigt auf einen Blick, ob MIDI-Controller, OSC-Steuerung und DMX-Eingänge bereit sind. **Controller-Einstellungen** öffnet die Seite, auf der du Controller einschaltest.

![Die Übersicht unter Ein- / Ausgänge](img:io)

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

### MIDI

Ein Universum kann auch MIDI senden und empfangen, genauso wie das MIDI-Plugin von QLC+. Wähle das **MIDI-Gerät** und den **MIDI-Kanal** (1 bis 16):

- DMX-Kanäle 1 bis 128 sind Control Changes 0 bis 127.
- DMX-Kanäle 129 bis 256 sind Noten 0 bis 127.
- MIDI-Werte 0 bis 127 werden zu DMX-Werten 0 bis 255, und umgekehrt.

Als **Ausgang** steuert das Motorfader, LED-Controller oder ein anderes Programm über MIDI; es werden nur geänderte Kanäle gesendet. Als **Eingang** kann eine Faderbox oder ein Lichtpult mit MIDI ein Universum direkt spielen. Unter Windows kann nur ein Programm, und nur eine Stelle in diesem Programm, ein MIDI-Gerät öffnen. Nutz ein Gerät entweder hier oder als Controller unter [Controller (MIDI)](#Controller (MIDI)), nicht an beiden Stellen.

### Eingänge und Durchreichen

Jedes Universum kann einen Eingang haben: Art-Net, sACN, OSC, MIDI oder Loopback. Wähle Typ, Adapter, Port und die Universumsnummer, auf die gehört wird. Mit **Durchreichen** werden die empfangenen Werte ins Universum gemischt; pro Kanal gewinnt der höhere Wert. Der Text unter dem Eingang zeigt, ob Daten ankommen. Eingangskanäle können auch Widgets der Konsole steuern (siehe Externe Steuerung).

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
- **Eigenes** markiert deine eigenen Fixtures. Hinzufügen mit **Bibliothek > Fixture-Datei importieren**, oder `.nmdxf`- oder `.qxf`-Dateien in den Fixture-Ordner legen (**Fixture-Ordner öffnen** im Fenster Fixtures hinzufügen oder im Menü Bibliothek) und **Neu laden** drücken. Siehe [Fixture-Dateien (.nmdxf)](#Fixture-Dateien (.nmdxf)).
- **QLC+** markiert Fixtures aus der QLC+-Bibliothek auf diesem PC. Ist QLC+ installiert, werden seine Bibliothek und deine eigenen QLC+-Fixtures beim Start gefunden. **Bibliothek > QLC+-Fixtures neu suchen** sucht nochmal, zum Beispiel nachdem du in QLC+ ein neues Fixture angelegt hast.

Alle Gruppen sind zuerst zugeklappt, damit die Liste kurz bleibt; ein Klick klappt eine Gruppe auf. Beim Suchen ist jede Gruppe mit Treffer offen. Ein Klick auf den **Stern** vor einem Fixture legt es in die **Favoriten**, die immer die erste Gruppe sind. Dasselbe Fixture steht nie doppelt in der Liste, auch wenn es eingebaut ist und zusätzlich in deiner QLC+-Bibliothek liegt.

### Fixture-Dateien (.nmdxf)

Nyrex Magic DMX hat ein eigenes Fixture-Format, `.nmdxf`. Es ist einfacher JSON-Text, lässt sich also in jedem Texteditor lesen und ändern, mit Freunden teilen oder auf GitHub ablegen. Eine Datei enthält Hersteller, Modell und jeden Modus mit seinen Kanälen, jeder mit Name, Typ und optionalen Bereichen:

```
{
  "format": "nyrex-magic-dmx-fixture",
  "format_version": 1,
  "manufacturer": "Generic",
  "model": "RGBW Par",
  "modes": [
    { "name": "5 channel", "channels": [
      { "name": "Dimmer", "kind": "Dimmer" },
      { "name": "Red", "kind": "Red" },
      { "name": "Green", "kind": "Green" },
      { "name": "Blue", "kind": "Blue" },
      { "name": "White", "kind": "White" }
    ] }
  ]
}
```

- **In meine Bibliothek speichern** im Fixture-Editor legt ein Fixture als `.nmdxf` in deinen Fixture-Ordner, so taucht es beim nächsten Mal unter Eigenes auf.
- **Als Datei speichern (.nmdxf)** schreibt es an einen beliebigen Ort, zum Beispiel um es jemandem zu schicken.
- **Fixture-Datei importieren** liest `.nmdxf`- und QLC+-`.qxf`-Dateien. Ein Doppelklick auf eine `.nmdxf`-Datei in Windows fügt sie auch zu deiner Bibliothek hinzu.

Die Kanaltypen sind die, die unter [Kanal-Icons](#Kanal-Icons) aufgelistet sind.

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

**Cue-Listen mit GO.** Setz bei einem Schritt den Haken **GO**, dann bleibt der Chaser nach dem Fade dieses Schritts stehen und wartet, bis du GO drückst. So wird aus einem Chaser eine Cue-Liste wie im Theater: manche Cues laufen von selbst weiter, andere warten auf dich. GO drückst du mit dem GO-Knopf einer Cue-Liste, mit **Strg+G** (Strg+Shift+G geht zurück), mit einem MIDI- oder OSC-Knopf oder in der Web-Fernbedienung. Die Cue-Liste in der Konsole zeigt einen großen GO-Knopf, Zurück und Stopp, den laufenden Cue mit Fortschrittsbalken und grün den Cue, der als nächstes kommt. Ein Klick auf einen Cue springt direkt dorthin.

### Effekte

Effekte erzeugen Werte live. Wähle den Effekttyp, dann die Fixtures, in der Reihenfolge, in der der Effekt über sie laufen soll. Am schnellsten geht es mit der [Effekt-Galerie](#Effekt-Galerie). Es gibt 55 Effekttypen:

- **Helligkeit**: Pulsieren, Sägezahn, Rampe runter, Blinken, Stroboskop, Lauflicht, Lauflicht hin und her, Flackern, Funkeln, Feuer, Blitze, Atmen, Herzschlag, Zufalls-Strobo, Scanner, Strobo-Salve, Build-up, von der Mitte, gerade / ungerade.
- **Farbe**: Regenbogen, Farbübergang, Farb-Lauflicht, Polizei, Farb-Strobo, Zufallsfarben, zwei Farben im Wechsel, Farb-Funkeln, Verlaufs-Welle, Regenbogen-Strobo, Farbe von der Mitte.
- **Bewegung**: Kreis, Acht, Linie waagerecht und senkrecht, Quadrat, Raute, Fächer, Zufallsbewegung, Ballyhoo, Tilt-Welle, Pan-Schwenk, Tilt-Schwenk, Spirale, Kreuz, Pendel, Blume, Dreieck, Stern, Lissajous-Schleife, Schere, Tilt-Fächer, Hüpfen, Chaos, Kreis-Fächer, Schaukel.

![Der Effekt-Editor](img:effect)

Der Editor ist von oben nach unten aufgebaut:

- **Effekt**: der Typ, mit kurzer Beschreibung und einer **Vorschau** darunter.
- **Lampen**: Es stehen nur Fixtures da, die diesen Effekt können (Moving Heads bei Movements, RGB-Lampen bei Farben). Klick eine Lampe an, um sie hinzuzufügen oder zu entfernen; die Zahl zeigt die Reihenfolge, in der Lauflichter und Wellen laufen. **Alle passenden nutzen** fügt alle hinzu. Wechselst du zu einem Effekt einer anderen Art, werden die passenden Lampen automatisch gewählt, und eine gelbe Zeile sagt dir, wenn keine Lampe gewählt ist.
- **Timing**: **Eigenes Tempo** mit Langsam, Normal oder Schnell (oder dem Schieber), oder **Im Takt**, dann dauert ein Durchlauf ½ bis 16 Beats des globalen BPM.
- **Lampen alle zusammen / nacheinander**: wie stark die Lampen gegeneinander versetzt sind. Nacheinander ergibt Wellen und Lauflichter.
- **Größe** von klein bis groß bei Movements, **Farben** bei Farbeffekten, **Farbe** für RGB-Lampen bei Helligkeitseffekten.
- **Weitere Einstellungen**: Richtung umdrehen, Breite (wie lange ein Licht bei Blinken, Lauflicht und Funkeln an bleibt), die Mitte von Bewegungsfiguren, **Licht automatisch an** und der Weiß-Kanal.

**Licht automatisch an** ist standardmäßig an. Solange der Effekt läuft, dreht es den Dimmer auf, bei Moving Heads auch Weiß, solange nichts anderes Helligkeit oder Farbe steuert. So fährt ein Movement nie im Dunkeln, und ein Lauflicht auf RGB-Lampen ist sichtbar, ohne vorher eine Farbe zu setzen. Sobald eine Szene, ein Preset oder Effekt Helligkeit oder Farbe setzt, gilt diese.

### Effekt-Galerie

**Effekt-Galerie** unter den Knöpfen für neue Funktionen zeigt über 45 fertige Effekte als Karten, jede mit bewegter Vorschau, damit du siehst, was ein Effekt macht, bevor du ihn nimmst. Die Reiter oben filtern nach **Bewegung**, **Farbe** und **Licht und Strobo**. Fahr mit der Maus über eine Karte für eine kurze Beschreibung; die Zeile unter dem Namen sagt, wie viele Lampen deiner Show passen.

Dabei sind große Movements wie Ballyhoo, Chaos, Kreis-Fächer, Schaukel oder Kreuzende Strahlen, Farbeffekte wie die Pink / Blau-Welle oder der Regenbogen-Strobo und Helligkeitseffekte wie Scanner, Strobo-Salve, Von der Mitte und der Build-up über 16 Beats, der bis zum Drop immer schneller wird. Ein Klick legt den Effekt an, alle passenden Lampen deiner Show sind schon gewählt: Moving Heads bei Movements, RGB-Fixtures bei Farben. Danach lässt er sich wie jeder andere Effekt ändern. Dieselben Effekte stehen auch in der Bibliothek der [Show-Zeitleiste](#Show-Zeitleiste).

![Die Effekt-Galerie](img:gallery)

### Collections

Eine Collection startet und stoppt mehrere Funktionen zusammen, zum Beispiel eine Farbszene plus einen Bewegungseffekt. Hake die Funktionen an, die dazugehören.

### Pixel-Maps

Ein Pixel-Map behandelt deine RGB-Lampen als Pixel eines Bildes und spielt ein Muster darüber: Regenbogen, Verlauf, Welle, Ringe, Plasma, laufender Balken, Funkeln, Regen, Feuer oder eine Bilddatei (PNG oder JPG).

1. **+ Pixel-Map** drücken. Das Raster wird mit allen Lampen gefüllt, die Rot, Grün und Blau haben.
2. Die Rastergröße so einstellen, wie die Lampen hängen, zum Beispiel 8 Spalten × 2 Reihen. **Mit allen RGB-Lampen füllen** füllt Reihe für Reihe; **Im Zickzack füllen** lässt jede zweite Reihe rückwärts laufen, so wie LED-Bars oft verkabelt sind.
3. Um eine Lampe selbst zu setzen, wähle sie in der Reihe **Setzen** und klick in eine Zelle. Rechtsklick leert eine Zelle.
4. Muster, Farben, Tempo (oder **BPM folgen** mit einer Länge in Beats), Richtung und Größe wählen. Das Raster zeigt eine Live-Vorschau.

**Dimmer öffnen** stellt die Dimmer auf voll, solange das Pixel-Map läuft, **Weiß-Kanal nutzen** schickt den Weißanteil einer Farbe an eine weiße LED. Ein Pixel-Map kann wie jede andere Funktion auf einen Konsolen-Knopf, in eine Collection oder in die Show-Timeline.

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
- **XY-Pad**: der Kasten mit dem Punkt, wie bei QLC+. Klick oder zieh darin, und die gewählten Moving Heads folgen: links und rechts ist Pan, hoch und runter ist Tilt, mit 16 Bit, wenn das Fixture Fein-Kanäle hat. Shift+ziehen bewegt fein, ein Doppelklick gibt die Heads an die Show zurück. **Fächer** in den Einstellungen verteilt die Heads links und rechts um den Punkt. Das **+** unter dem Pad speichert die aktuelle Position als nummerierten Knopf; ein Klick darauf fährt die Heads wieder dorthin.
- **Speed Dial**: ein Drehregler für das globale Tempo. Zieh ihn hoch oder runter oder nutze das Mausrad (Shift für kleine Schritte). Die Knöpfe darunter halbieren, senken, tappen, erhöhen und verdoppeln das BPM; das Licht blinkt im Takt.
- **Uhr**: Uhrzeit, Stoppuhr oder Countdown, zum Beispiel für Set-Zeiten. Ein Klick startet oder stoppt, **Zurück** setzt zurück. Ein abgelaufener Countdown blinkt rot.
- **Rahmen**: ein Kasten mit Titel, der Widgets gruppiert. Im Bearbeiten-Modus ziehst du ihn an seiner Titelleiste, und alles, was ganz darin liegt, wandert mit. Als **Solo-Rahmen** läuft darin immer nur ein Button: Startest du einen, stoppen die anderen.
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

Jedes Fixture hat einen Rahmen um seine Fader mit Name und Kanalbereich oben, und ein heller Strich markiert, wo das Fixture endet. Jeder Fader zeigt Kanalnummer, ein Icon für den Kanaltyp, Kanalname und eine farbige Linie für den Typ.

- Fader ziehen, oder das **Mausrad** darüber nutzen (Shift für 10er-Schritte).
- **Rechtsklick** auf einen Fader für voll, halb, null oder freigeben.
- **Doppelklick** gibt den Kanal frei.
- **Doppelklick auf die Zahl** unter einem Fader, um einen Wert einzutippen, dann Enter (Esc bricht ab).

**Werte als** oben rechts schaltet alle Desk-Zahlen zwischen DMX-Werten (0–255) und Prozent um; eingetippte Werte nutzen dieselbe Einheit.

Ein Kanal, den du am Desk angefasst hast, **überschreibt die ganze Show** und ist orange markiert; der Zähler in der Leiste zeigt, wie viele gehalten werden. **Universum freigeben** und **Alle Universen freigeben** geben sie zurück. Die graue Füllung im Fader zeigt, was wirklich rausgeht.

![Das Simple Desk mit seinen Kanal-Icons](img:desk)

### Kanal-Icons

Jeder Kanaltyp hat am Simple Desk sein eigenes kleines Icon. Der Typ kommt aus der Fixture-Definition und lässt sich im Fixture-Editor ändern (siehe [Fixtures bearbeiten und Kanaltypen](#Fixtures bearbeiten und Kanaltypen)).

[[icons]]

Farbkanäle zeigen einen Punkt in ihrer Farbe. Dimmer ist ein halb gefüllter Kreis, Pan und Tilt sind Pfeile in ihre Richtung, und die Fein-Kanäle von Pan und Tilt haben kleine Striche am Pfeil. Shutter oder Strobo ist ein Blitz, Geschwindigkeit ein Doppelpfeil, Gobo eine Scheibe mit Löchern, Prisma ein Dreieck, Beam oder Zoom ein Lichtkegel, und ein Zahnrad markiert Wartungskanäle wie Lampe an oder Reset.

### Paletten

Eine Palette ist ein gespeicherter Look für deine Lampen: eine Farbe, eine Position, eine Beam-Einstellung (Gobo, Prisma, Shutter) oder eine Intensität. Der Paletten-Pool liegt unten im Simple Desk.

1. Die Kanäle am Desk einstellen, zum Beispiel die Rot-, Grün- und Blau-Fader deiner Pars.
2. **Palette speichern…** drücken, einen Namen geben, die Art wählen und **Speichern** drücken. Die Palette übernimmt nur die Desk-Kanäle dieser Art.
3. Ein Klick auf eine Palette legt sie auf den Desk; solange sie auf den Lampen liegt, hat sie einen orangen Rahmen. Nochmal klicken nimmt sie wieder weg.

Rechtsklick auf eine Palette: **Vom Desk aktualisieren** (durch die aktuellen Desk-Werte ersetzen), umbenennen (oder Doppelklick), einen Knopf dafür in die Konsole legen oder löschen.

Paletten wirken überall: In einer Szene fügt **+ Palette** eine Palette hinzu, die Szene übernimmt dann deren Werte. Aktualisierst du die Palette später, ändern sich alle Szenen und Knöpfe mit, die sie nutzen; du änderst "Rot" also einmal statt in zwanzig Szenen. Werte, die du in der Szene selbst auf demselben Kanal setzt, gewinnen gegen die Palette. In der Konsole legt der **Paletten-Knopf** (im Bearbeiten-Modus) eine Palette wie ein Preset auf die Lampen und nimmt sie wieder weg.

## Monitor

- **Kanäle** zeigt alle 512 Werte eines Universums als Raster. Die Legende oben erklärt Farben und Kürzel (DIM, R, G, B, PAN, TILT, STRB und so weiter), ein heller Strich markiert, wo ein Fixture beginnt, und benachbarte Fixtures haben unterschiedliche Töne. Mit der Maus über einem Feld siehst du Fixture, Kategorie und Kanal.
- **Fixtures** zeigt jedes Fixture als Karte mit aktueller Farbe und Helligkeit, sortiert in Kategorien: Moving Heads, Farbe / LED, Dimmer, Strobos, Effekte und Sonstige.
- **Liste** zeigt jedes Fixture in einer Zeile mit allen Kanälen und Werten, genauso sortiert.

## Show-Zeitleiste

Der Tab [Show](tab:show) plant ein ganzes Set im Voraus, auf einer Zeitleiste wie in einem Videoschnittprogramm. Szenen, Effekte, Movements und Farben werden zu Clips auf Spuren, und die Show spielt sie im richtigen Moment ab, eine Stunde lang, zwei oder drei.

![Eine Show mit drei Spuren](img:show)

### Eine Show bauen

1. Drück **+ Neue Show**. Gib ihr neben der Liste einen Namen und wähl die **Länge**; **1 h**, **2 h** und **3 h** setzen sie mit einem Klick. Die Show wächst auch von selbst, wenn du einen Clip hinter das Ende legst.
2. Die **Bibliothek** links enthält alles, was du platzieren kannst: Farben, deine Effekte, Szenen und Chaser und die Effekt-Vorlagen. Such mit dem Feld oben.
3. Zieh einen Eintrag auf eine Spur, oder doppelklick ihn, um ihn am Abspielkopf auf der gewählten Spur einzufügen. Eine Farbe oder Vorlage legt die passende Szene oder den Effekt mit allen passenden Lampen für dich an.
4. **+ Spur** fügt eine Spur hinzu. Spuren laufen gleichzeitig, so kann eine Farben halten, eine Movements und eine Strobos. **M** schaltet eine Spur stumm, X entfernt sie.

### Clips, Blenden und Farben

- Zieh einen Clip mit der linken Maustaste, um ihn zu verschieben, zur Seite in der Zeit und hoch oder runter auf eine andere Spur. Zieh seine linke oder rechte Kante, um ihn kürzer oder länger zu machen. Mit **Einrasten** rasten Clips am Anfang, am Abspielkopf und an den Kanten anderer Clips ein, eine orange Linie zeigt wo.
- Zieh die kleinen weißen Quadrate oben an den Ecken eines Clips, um **Einblenden** und **Ausblenden** einzustellen; die Schrägen zeigen die Blenden.
- **Mehrere Clips auswählen**: auf einer freien Stelle ziehen, um einen Rahmen darum zu ziehen, oder Clips einzeln mit Shift+Klick oder Strg+Klick anklicken. Zieh einen davon, um alle zusammen zu verschieben. **Strg+A** wählt alles aus.
- **Schneiden** (Strg+K) teilt die ausgewählten Clips am Abspielkopf, oder die Clips der gewählten Spur, wenn keiner ausgewählt ist.
- **Strg+C**, **Strg+X** und **Strg+V** kopieren, ausschneiden und fügen am Abspielkopf auf der gewählten Spur ein. **Strg+Z** macht rückgängig, **Strg+Y** wiederholt, auch über die Knöpfe Rückgängig und Wiederholen.
- Jeder Clip zeigt, was er macht: Farbeffekte als farbige Blöcke, Lichteffekte als Pegelkurve wie eine Audio-Welle, Movements als Pan- und Tilt-Linien, Szenen und Chaser mit ihren Farben.
- Die Leiste rechts bearbeitet den angeklickten Clip: Funktion, Start, Länge, Einblenden und Ausblenden. Ist nichts ausgewählt, zeigt sie die Tasten.
- Ein Farb-Clip hat eine eigene Palette und ein Feld **Eigene Farbe**. Darunter wählst du, welche Lampen die Farbe bekommen.
- Doppelklick auf einen Clip öffnet seine Funktion im Tab Funktionen.
- **Entf** entfernt die ausgewählten Clips, **Strg+D** dupliziert sie, **Esc** hebt die Auswahl auf.
- Im Spurkopf markieren **T1**, **T2** … die Zielspur zum Einfügen und Hinzufügen. Das Auge schaltet eine Spur aus und an, das Schloss schützt sie vor Änderungen, ein Doppelklick auf den Namen benennt sie um, und das X beim Drüberfahren entfernt sie.

### Eine Show abspielen

- **Leertaste** spielt und pausiert, **Pos1** springt zum Anfang, das Quadrat stoppt. Die blaue Zeitanzeige zeigt, wo du bist.
- Klick oder zieh auf dem Zeitlineal, um an eine Stelle zu springen; die Show spielt von dort, Effekte laufen in der richtigen Phase weiter.
- Das Mausrad scrollt durch die Zeit, **Strg+Mausrad** zoomt an der Maus, **Shift+Mausrad** scrollt die Spuren, und mit der rechten Maustaste ziehst du die Ansicht. **Ganze Show** passt alles auf den Bildschirm.
- Eine laufende Show arbeitet mit der Konsole zusammen. Wenn du auf der Konsole etwas startest, übernimmt es diese Lampen; **ALLES STOPP** stoppt auch die Show.

### Audio-Spur

Jede Show hat unten in der Timeline eine Audio-Spur für den Song oder das DJ-Set, zu dem die Show gehört.

- Klick auf die leere Audio-Spur oder zieh eine Datei ins Fenster, um sie zu laden: MP3, WAV, FLAC, OGG und M4A gehen. Die Wellenform zeigt laute und leise Stellen, so kannst du Clips auf Drops und Breaks legen.
- Zieh die Wellenform, um den Song zeitlich zu verschieben; er rastet bei 0:00, am Abspielkopf und an Clip-Anfängen ein. Rechtsklick für **Am Abspielkopf starten**, **Showlänge = Songende**, eine andere Datei oder Entfernen.
- Ein Klick wählt die Wellenform aus; rechts stehen dann Startzeit, Lautstärke, Stumm und dieselben Knöpfe.

Beim Abspielen läuft der Song mit und das Licht folgt der Musik: die Show-Uhr hängt am Song, und wenn du in der Show springst, springt der Song mit. Das Augen-Symbol schaltet den Song stumm, ohne ihn zu entfernen. Die Audiodatei wird nicht in die Show-Datei kopiert; sie wird neben der Show-Datei wiedergefunden, also leg beide zusammen, wenn du sie auf einen anderen PC bringst.

## Bühne

Der Tab [Bühne](tab:stage) zeigt deine Lampen in 3D, wie die Visualizer großer Lichtprogramme. Moving Heads drehen sich mit Pan und Tilt, Farben und Helligkeit folgen live der Ausgabe, und Strahlen und Lichtkegel zeigen, wohin jede Lampe zeigt. Deine Location oder VRChat-Welt lässt sich als 3D-Modell laden, und die Lampen beleuchten sie.

![Die Bühne mit Moving Heads, Washes und Pars](img:stage)

Das Panel rechts arbeitet in drei Schritten: **1 Bühnenmodell**, **2 Lampen**, **3 Ansicht**. Den ersten kannst du überspringen und die Lampen auf den leeren Boden stellen. Das kleine Kreuz unten rechts in der Ansicht zeigt die Richtungen: **X** (rot) ist links und rechts, **Y** (grün) die Höhe, **Z** (blau) vorne und hinten.

### Ein 3D-Modell laden

Drück **Modell laden…** und wähl eine Datei:

- Eine **geschützte Bühne** (`.nmdxstage`), siehe [Die Bühne ohne FBX weitergeben](#Die Bühne ohne FBX weitergeben).

- **FBX** (binär, Version 7 oder neuer). Eine VRChat-Welt lässt sich aus Unity mit dem Paket FBX Exporter exportieren: die Weltobjekte auswählen, Rechtsklick, **Export To FBX**.
- **glTF / GLB**, zum Beispiel aus Blender oder aus Unity mit UniGLTF.
- **OBJ** mit seiner MTL-Datei für die Farben.

Das Modell wird im Hintergrund eingelesen, das Programm läuft also weiter, während eine große Welt lädt. Die Farben kommen aus den Materialien; Texturen werden als ihre Durchschnittsfarbe gezeigt. **Größe** stellt die Größe ein: Ist das Modell hundertmal zu groß, wurde es in Zentimetern gebaut, drück **×0.01**. **Drehen**, **Verschieben** und **Raumlicht** platzieren das Modell und stellen ein, wie hell es ohne deine Lampen ist. **Entfernen** nimmt es wieder raus. Wirkt die Größe falsch, erscheint ein gelber Hinweis. Das Modell wird nicht in die Show kopiert; lass die Datei, wo sie ist.

### Die Bühne ohne FBX weitergeben

Du musst deine FBX niemandem geben. Ist eine FBX, glTF oder OBJ geladen, macht **Geschützte Bühne erstellen…** daraus eine eigene Bühnen-Datei (`.nmdxstage`):

- Sie enthält nur Form und Farben, zu einem Stück verschmolzen, ohne Objekte, Materialien, Texturen oder UVs. Sie lässt sich nicht in Blender oder Unity öffnen und nicht zurück in FBX wandeln.
- Sie ist verschlüsselt. Mit **Nur mit Passwort öffnen** kann sie ohne das Passwort niemand öffnen, auch nicht in Nyrex Magic DMX. Ohne Passwort kann jedes Nyrex Magic DMX sie zeigen, aber sonst nichts sie lesen.
- **Name** und **Erstellt von** sieht jeder, der sie öffnet.

Nach dem Speichern nutzt die Show die geschützte Bühne statt deiner FBX. Gib deinem Team die Show und die `.nmdxstage`-Datei; die FBX bleibt bei dir. Eine geschützte Bühne lässt sich nicht nochmal speichern oder exportieren. Braucht eine Bühne ein Passwort, fragt das Panel danach; **Auf diesem PC merken** speichert es, damit nicht nochmal gefragt wird. Ein vergessenes Passwort lässt sich nicht wiederherstellen, behalte also die FBX.

Gut zu wissen: Was ein Programm auf dem Bildschirm zeigt, lässt sich mit viel Aufwand und Spezialwerkzeugen von der Grafikkarte abgreifen. Der Schutz verhindert einfaches Kopieren und Bearbeiten, nicht einen entschlossenen Experten.

### Die Lampen platzieren

Jedes Fixture der Show erscheint in der 3D-Ansicht und in der Liste, sortiert nach Moving Heads und anderen Lampen. Der Punkt vor dem Namen zeigt die aktuelle Farbe, **auto** heißt, dass sie noch ihren automatischen Platz hat: Moving Heads hängen in einer Reihe an einer Traverse, die anderen Lampen davor. Klick eine Lampe in der Liste oder in der Ansicht an, um sie zu ändern; sie wird orange markiert und zeigt ihre X-, Y- und Z-Pfeile:

- **Position** in Metern und **Drehung** in Grad. In der Ansicht verschiebt **Shift+ziehen** die gewählte Lampe über den Boden und **Alt+ziehen** ändert ihre Höhe.
- **Hängend** dreht die Lampe auf den Kopf, wie an einer Traverse.
- **Abstrahlwinkel** ist die Öffnung des Lichtkegels. **Pan-Bereich** und **Tilt-Bereich** müssen zum Fixture passen (oft 540° und 270°), damit die Heads in dieselbe Richtung zeigen wie die echten.
- **Test-Licht** schaltet die Lampe weiß an, damit du siehst, wohin sie zeigt; nochmal klicken gibt sie an die Show zurück. **Auf Mitte** dreht einen Moving Head auf die Mitte von Pan und Tilt; vergleich ihn mit dem echten Head, um Richtung und Bereiche zu prüfen.
- Ist die Lampe gewählt und die Maus über der Ansicht, verschieben die **Pfeiltasten** sie um 10 cm, **Bild hoch / Bild runter** ändern ihre Höhe, mit Shift um 50 cm.
- **Zurück auf automatisch** gibt der Lampe wieder ihren automatischen Platz, **Automatisch anordnen** macht das für alle Lampen.

In der Ansicht drehst du die Kamera mit der linken Maustaste, verschiebst sie mit der rechten und zoomst mit dem Mausrad. **Vorne**, **Oben**, **Seite** und **Schräg** springen zu festen Ansichten, ein Doppelklick auf eine Lampe holt sie in die Mitte. **Strahlen**, **Boden und Raster**, **Lampennamen** und **Nebel** stellen ein, was gezeigt wird und wie stark die Strahlen in der Luft zu sehen sind. **Diese Ansicht merken** speichert die Kamera in der Show, damit die Bühne immer so aufgeht; **Zur gemerkten Ansicht** kehrt dorthin zurück.

### Import aus Unity

Übernimmt die VRSL-Lampen deiner VRChat-Welt, damit du sie nicht von Hand patchen und platzieren musst.

1. **File > Aus Unity importieren > Skript speichern** und das Skript in deinem Unity-Projekt in einem Ordner namens `Editor` ablegen, zum Beispiel `Assets/Editor`.
2. Deine Welt in Unity öffnen und **Nyrex Systems > Magic DMX Export** wählen. Lampen, Weltmodell oder beides anhaken und exportieren. Du bekommst eine `.nmdxunity`-Datei und mit Weltmodell daneben eine `.glb`-Datei.
3. Im Import-Fenster **Datei wählen** drücken. Du siehst, wie viele Lampen gefunden wurden, bevor sich etwas ändert; **Importieren** patcht die neuen und platziert alle auf der 3D-Bühne.

Eine Lampe, die auf demselben Universum und derselben Adresse schon gepatcht ist, behält ihren Namen und wird nur platziert. Mehrere Lampen mit gleicher Adresse, zum Beispiel gespiegelte Mover, werden ein Fixture, das an jeder Position angezeigt wird. Moving Heads bekommen ihre Pan- und Tilt-Richtung aus den VRSL-Einstellungen; bei festen Lampen die Richtung kurz prüfen und bei Bedarf korrigieren.

Das Weltmodell bleibt auf diesem PC. Gäste einer Sitzung bekommen nie das Modell oder seinen Dateipfad, sie sehen nur die Lampen.

### Bühnenfenster auf einem zweiten Bildschirm

**Eigenes Fenster** in der Ansicht, **Datei > Bühnenfenster öffnen** oder **Shift+F9** öffnet die 3D-Ansicht in einem eigenen Fenster. Zieh es auf einen zweiten Bildschirm und behalte das Programm auf dem Hauptbildschirm; **Vollbild** oder **F11** füllt diesen Bildschirm, **Esc** beendet das Vollbild. Schließen wie jedes andere Fenster. Das Fenster hat seine eigene Kamera, Tab und Fenster können also verschiedene Ansichten zeigen.

## Blind-Modus

Mit **BLIND** in der Leiste oben bereitest du etwas vor, ohne dass es jemand merkt. Die Ausgabe läuft genau so weiter, wie sie ist. Du arbeitest an einem Entwurf: Fixtures, Funktionen, Konsole und Shows ändern, Looks starten und sie auf der 3D-Bühne und im Monitor ansehen. Das alles ist nur hier zu sehen.

Eine gelbe Leiste zeigt, dass der Blind-Modus an ist:

- **Änderungen übernehmen** setzt deine Änderungen in die Live-Show. Was gerade läuft, läuft weiter.
- **Übernehmen und zeigen** blendet zusätzlich die Ausgabe auf den vorbereiteten Look über. Die Zeit daneben ist die Überblendzeit.
- **Verwerfen** beendet den Blind-Modus und wirft den Entwurf weg.

BLACKOUT, Grand Master und ALLES STOPP bleiben immer live, genauso MIDI-Controller, OSC und die Web-Fernbedienung. In einer Sitzung sehen die anderen weder deinen Entwurf noch deinen Mauszeiger, solange du im Blind-Modus bist.

## Sitzung

Mehrere PCs arbeiten gleichzeitig an derselben Show. Die Show bleibt auf dem PC des **Hosts**, und nur dieser PC sendet DMX. Die anderen sind **Gäste**: Sie öffnen die Sitzung in ihrem eigenen Nyrex Magic DMX und sehen und benutzen dieselbe Show.

### Eine Sitzung starten

1. Oben rechts **Sitzung** drücken und deinen Namen eintragen.
2. Wählen, wie die anderen dich erreichen: **Über das Internet** öffnet einen kostenlosen Cloudflare-Tunnel auf deinem PC und gibt dir einen Link, ohne Portfreigabe und ohne Konto. **Im eigenen Netzwerk** ist für PCs im selben Netzwerk. Beides kann an sein.
3. Einstellen, was neue Gäste dürfen, und **Sitzung starten** drücken.
4. **Einladung kopieren** kopiert Link und Passwort. Schick das den Leuten, die du einladen willst.

Für die erste Sitzung über das Internet lädt das Programm einmalig das kleine Programm cloudflared von Cloudflare und prüft es. Es läuft nur, solange die Sitzung offen ist. Der Link ist bei jeder Sitzung ein anderer. Cloudflare bietet diese Tunnel kostenlos und ohne Garantie an; ist der Tunnel weg, läuft die Show auf deinem PC einfach weiter.

### Beitreten

**Sitzung** drücken, unter **Sitzung beitreten** die Einladung oder den Link einfügen, Passwort und Namen eintragen und **Beitreten** drücken. Der Host sieht deinen Namen und nimmt dich an. Deine eigene Show wird zur Seite gelegt und ist wieder offen, sobald du die Sitzung verlässt.

Beide PCs brauchen die gleiche Version des Programms.

### Zusammen arbeiten

- Jede Person hat eine Farbe, der Host ist orange. Du siehst die Mauszeiger der anderen mit ihrem Namen, und Striche über den Tabs zeigen, wer wo arbeitet.
- Was jemand gerade verschiebt oder ausfüllt, bekommt einen Rahmen in seiner Farbe und ist für die anderen gesperrt, bis er loslässt.
- **Strg+Z** nimmt nur deine eigenen Änderungen zurück. Der Änderungsverlauf zeigt, wer was geändert hat.
- Ein Gast kann mit seinem eigenen MIDI-Controller die Show bedienen.

### Passwort, Warteraum und Rechte

- Ohne Passwort kommt niemand rein. Nach 5 falschen Versuchen ist die Adresse eine Minute gesperrt.
- Mit dem richtigen Passwort landet die Person im Warteraum. Erst wenn du **Annehmen** drückst, sieht sie etwas. Die Rechte wählst du direkt dort.
- **Zuschauen** sieht alles und ändert nichts, **Bedienen** benutzt Buttons, Fader und Shows, **Bearbeiten** ändert auch die Show. Unter **Details** stellst du jedes Recht einzeln ein, zum Beispiel BLACKOUT oder die Ein- und Ausgänge. Die Rechte lassen sich jederzeit ändern.
- **Rauswerfen** beendet die Verbindung sofort. Dieser PC kommt nicht mehr in die Sitzung, und du kannst gleich ein neues Passwort setzen.
- Alles, was übertragen wird, ist mit einem Schlüssel aus dem Passwort verschlüsselt, auch im Cloudflare-Tunnel.
- Dateien, Programmeinstellungen und das Bühnenmodell sind für Gäste immer gesperrt. Von Audiodateien sehen sie nur den Namen, und Ausgänge mit ihren Adressen nur, wenn du es erlaubst.

### Ersatz-PC

Ein zweiter PC im selben Netzwerk kann übernehmen, wenn der PC des Hosts ausfällt. Auf diesem PC **Als Ersatz-PC beitreten** anhaken. Er läuft bei der Show mit allen laufenden Funktionen mit, sendet aber nicht.

Ist der PC des Hosts 3 Sekunden weg, sendet der Ersatz-PC DMX und macht an derselben Stelle weiter. Mit **Lokale Ausgaben an den PC des Hosts senden** gehen Ausgaben an 127.0.0.1 an die Netzwerkadresse des Host-PCs. Das hilft, wenn dort nur das Programm abgestürzt ist und VRChat noch läuft. Ist die automatische Übernahme aus, drückst du selbst auf **Übernehmen**.

Startet das Programm auf dem PC des Hosts wieder, sendet es nicht, solange der Ersatz-PC sendet. **Steuerung zurückholen** gibt die Ausgabe ohne Lücke in der Show zurück. Beendet der Host die Sitzung normal, wird nichts übernommen.

## Web-Fernbedienung

Steuere das Programm von Handy, Tablet oder einem anderen PC im selben Netzwerk, im Browser, ohne etwas zu installieren.

1. Einstellungen > Web-Fernbedienung öffnen und **Handys und Tablets dürfen dieses Programm steuern** anhaken. Eine PIN mit 4 bis 8 Ziffern setzen; ohne PIN kann jeder im Netzwerk dein Licht steuern. Die PIN gilt, sobald sie 4 Ziffern hat, ohne dass etwas neu gestartet wird.
2. Den QR-Code mit dem Handy scannen oder die dort gezeigte Adresse (zum Beispiel http://192.168.0.10:8787) im Browser eintippen. Fragt Windows nach der Firewall, den Zugriff für private Netzwerke erlauben.
3. Die PIN im Login eingeben, mit dem Ziffernfeld oder der Tastatur. Mit **Dieses Gerät merken** behält das Gerät die PIN. Nach 5 falschen Versuchen wartet der Login 30 Sekunden.

Die Fernbedienung hat fünf Teile:

- **Konsole**: deine Konsolenseiten mit Knöpfen, Presets, Paletten, Fadern, XY-Pads, Farbfeldern, Cue-Listen, Uhren und dem Tempo-Rad. Auf dem Handy werden sie nach ihren Überschriften in ein Raster sortiert, auf Tablet und PC erscheinen sie wie im Programm. Das Zahnrad schaltet zwischen den beiden Layouts um.
- **Cues**: jede Cue-Liste mit großem GO, dazu ein GO für die zuletzt benutzte Cue-Liste. Lief noch keine Cue-Liste, startet GO die erste in der Konsole.
- **Show**: Shows abspielen, pausieren und stoppen, die Zeit sehen und auf den Balken tippen, um zu springen.
- **Desk**: jede Lampe mit ihren Kanälen als Fader, wie im Simple Desk. Fader ziehen (oder Mausrad) setzt einen Kanal, ✕ oder Doppelklick gibt ihn frei. **Voll** und **Aus** stellen den Dimmer, **Freigeben** gibt die Lampe frei, die Schnellfarben setzen Rot, Grün und Blau mit einem Tipp. Oben liegen die Paletten: antippen legt sie auf die Lampen, nochmal antippen nimmt sie weg. Suchfeld und Universums-Knöpfe finden Lampen schnell.
- **Master**: Grand Master, BPM mit TAP, GO und Zurück, BLACKOUT, ALLES STOPP und Desk freigeben.

Die Leiste oben zeigt immer BPM (antippen für Tap-Tempo), Grand Master, BLACKOUT und ALLES STOPP. Am PC liegen die Teile in einer Seitenleiste, und die Tastatur geht: Leertaste ist GO, Shift+Leertaste geht zurück, T ist Tap, 1 bis 5 wechseln die Teile und F ist Vollbild.

Über das Zahnrad schaltest du das Design zwischen Hell, Dunkel und Midnight um, öffnest den Vollbildmodus und vergisst die PIN auf diesem Gerät. Im Browser-Menü legt **Zum Startbildschirm hinzufügen** die Fernbedienung wie eine App aufs Handy. Die Fernbedienung nutzt die Sprache des Programms. Mehrere Geräte können gleichzeitig verbunden sein; die Einstellungsseite zeigt, wie viele. Änderst du den Port, zieht die Fernbedienung auf den neuen Port um, sobald du fertig getippt hast; ist der Port belegt, versucht es das Programm von selbst erneut.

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
- **Strg+Z / Strg+Y**: eigene Änderungen rückgängig machen und wiederholen, in jedem Tab
- **Strg+B**: Blackout
- **Shift+Esc**: alles stoppen
- **Strg+T**: Tap-Tempo
- **Strg+Rücktaste**: zuletzt gestartete Funktion stoppen
- **Alt+Hoch / Alt+Runter**: BPM hoch oder runter
- **Strg+Hoch / Strg+Runter**: Grand Master hoch oder runter, **Strg+Pos1 / Strg+Ende**: Grand Master auf 100 % oder 0 %
- **Strg+R**: alle Simple-Desk-Kanäle freigeben
- **Bild hoch / Bild runter**: vorherige oder nächste Konsolen-Seite, **Strg+1 … Strg+5**: Konsolen-Seite 1 bis 5
- **Strg+G**: GO in der zuletzt benutzten Cue-Liste, **Strg+Shift+G**: einen Cue zurück
- **Strg+E**: Konsole Bearbeiten an oder aus
- **F2 … F9**: Fixtures, Funktionen, Virtual Console, Simple Desk, Ein- / Ausgänge, Monitor, Show, Bühne
- **Shift+F9**: Bühnenfenster öffnen oder schließen, **F11** im Bühnenfenster: Vollbild
- Im Tab Show: **Leertaste** abspielen und pausieren, **Pos1** zurück zum Anfang, **Links / Rechts** Abspielkopf um 1 s (Shift 10 s), **Entf** Clips entfernen, **Strg+D** duplizieren, **Strg+K** am Abspielkopf schneiden, **Strg+C / X / V** kopieren, ausschneiden, einfügen, **Strg+A** alles auswählen, **Strg+Z / Strg+Y** rückgängig und wiederholen, **+ / −** zoomen, `\` ganze Show
- **F11**: Vollbild

Diese Show-Hotkeys lassen sich unter Einstellungen > Hotkeys ändern. Shows aus älteren Versionen starten mit weniger Hotkeys; **Standard-Hotkeys hinzufügen** ergänzt die fehlenden, ohne schon belegte Tasten anzufassen. Hotkeys sind pausiert, während du in ein Textfeld tippst oder ein Fenster wie dieses offen ist.

## Import aus QLC+

**File > QLC+-Workspace importieren (.qxw)** wandelt eine QLC+-Show um:

- Universen mit Art-Net-, E1.31-, OSC-, MIDI- und Loopback-Aus- und -Eingängen, mit IP-Adressen und Universumsnummern (MIDI ist erst aus, bis du das Gerät wählst)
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

### Web-Fernbedienung

Schaltet die Web-Fernbedienung ein und aus, legt den Port (8787, solange kein anderes Programm ihn braucht) und die PIN fest und zeigt Adresse, QR-Code und wie viele Geräte verbunden sind. Siehe das Kapitel Web-Fernbedienung.

### Sitzung

Eine gemeinsame Sitzung starten, beitreten und verwalten, siehe das Kapitel Sitzung.

### Leistung

- **VRChat-Modus** gibt VRChat die Rechenleistung. Im Hintergrund wird das Fenster nur einmal pro Sekunde neu gezeichnet, das Bühnenfenster zehnmal pro Sekunde. Normalerweise schaltet er sich von selbst ein, wenn VRChat läuft; die Statusleiste zeigt es an. DMX, MIDI und OSC laufen immer mit voller Geschwindigkeit.
- **Bilder pro Sekunde** für das Fenster und die 3D-Bühne. Wenn sich nichts bewegt, zeichnet das Programm von selbst weniger.

### Fehler und Konflikte

Diese Seite listet Probleme, durch die etwas nicht funktionieren kann: überlappende Fixtures, Universen mit Fixtures aber ohne Ausgang, zwei Universen mit demselben Ziel, doppelt belegte Tasten, Buttons ohne Funktion, Effekte ohne passende Kanäle, Netzwerkfehler und mehr.

- **Bericht kopieren** kopiert eine Zusammenfassung mit Version, Konflikten und letzten Fehlern.
- **Auf GitHub melden** öffnet ein neues GitHub-Issue mit dieser Zusammenfassung. Schreib dazu, was passiert ist, und schick es dort ab.
- **Log-Ordner öffnen** zeigt die Log-Datei.
- **Absturzberichte öffnen** zeigt die gespeicherten Absturzberichte.

Das Programm ist so gebaut, dass ein Fehler es nicht schließt. Geht trotzdem etwas schief, erscheint unten rechts ein kleiner Hinweis und das Programm läuft weiter. Wird es doch einmal unerwartet beendet, öffnet sich beim nächsten Start ein Fenster mit dem Absturzbericht und den Knöpfen **Bericht kopieren**, **Auf GitHub melden** und **Absturzberichte öffnen**. Der Bericht enthält die Version, was passiert ist und wo im Programm, und die letzten Log-Zeilen. Er enthält nie deinen Computernamen, Benutzernamen, Ordner oder Netzwerkadressen, du kannst ihn also so wie er ist in ein GitHub-Issue stellen.

### Über

Version, Autor (NyrexFur / MarlonXDev), Links zur GitHub-Seite, zu allen Versionen und zur Fehlermeldung, die MIT-Lizenz mit vollem Text und die Open-Source-Bibliotheken, die das Programm nutzt.

## Updates

Wird ein Update installiert, schließt sich das Programm, das Setup läuft und das Programm startet mit deiner Show neu. Nach dem Neustart zeigt das Update-Log, was **neu**, **geändert**, **behoben** oder **entfernt** ist.

## Sprachen

Englisch ist Standard. Das Programm hat 63 Sprachen eingebaut, von Französisch, Spanisch, Portugiesisch, Russisch und Polnisch bis Türkisch, Griechisch, Japanisch, Chinesisch, Koreanisch, Arabisch, Persisch, Urdu und Hebräisch. Umschalten unter Einstellungen > Allgemein; die Änderung gilt sofort. Ein Klick auf das Sprachfeld öffnet die Liste mit Suchfeld: Sie filtert nach dem eigenen Namen der Sprache, dem englischen oder deutschen Namen und dem Code (zum Beispiel „japanisch", „日本語" oder „ja"). Enter nimmt den ersten Treffer, Esc schließt die Liste. Handbuch und Update-Log gibt es auf Englisch und Deutsch; in den anderen Sprachen werden sie auf Englisch gezeigt.

Arabisch, Persisch, Urdu und Hebräisch werden von rechts nach links geschrieben. Ihre Buchstaben werden richtig verbunden und angeordnet, der Text bleibt aber links ausgerichtet. Schriften, die aufwendiges Zusammensetzen der Buchstaben brauchen, wie Hindi, Bengali oder Tamil, gibt es noch nicht, weil die Oberfläche sie nicht richtig zeichnen kann.

Für eine weitere oder bessere Sprache **Sprachvorlage erstellen** drücken, die Datei im selben Ordner als `xx.json` speichern (zum Beispiel `fr.json`), `_code` und `_name` setzen, die Texte übersetzen und neu starten. Eine `handbook.xx.md` daneben übersetzt dieses Handbuch.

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
- **Ein MIDI-Universum tut nichts**: Gerät und MIDI-Kanal unter Ein- / Ausgänge wählen, und darauf achten, dass dasselbe Gerät nicht auch unter Einstellungen > Controller eingeschaltet ist.
- **Die Show-Zeitleiste bleibt dunkel**: prüfen, dass die Spur nicht stummgeschaltet ist (M) und die Clips Lampen haben; der Abspielkopf muss über einem Clip stehen.
- **Ein Gast kann nicht beitreten**: Ist die Sitzung noch offen und der Link der aktuelle? Jeder Tunnel hat einen neuen Link. Im eigenen Netzwerk den Zugriff für private Netzwerke erlauben, falls Windows nach der Firewall fragt.
- **Der Tunnel öffnet sich nicht**: Vielleicht blockiert eine Firewall cloudflared. Auf Erneut versuchen drücken oder die Sitzung im eigenen Netzwerk nutzen.
- **Beim erneuten Starten passiert nichts**: das Programm ist schon offen; das offene Fenster kommt nach vorne.
