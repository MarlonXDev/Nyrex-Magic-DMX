# Changelog

## [0.8.0] - 2026-12-23
- Neu: Gemeinsame Sitzung: mehrere PCs arbeiten gleichzeitig an einer Show, über das Internet mit einem Link (Cloudflare-Tunnel, direkt aus dem Programm gestartet) oder im selben Netzwerk
- Neu: Passwort, Warteraum und Rechte für Gäste: Zuschauen, Bedienen, Bearbeiten oder jedes Recht einzeln; Gäste lassen sich jederzeit rauswerfen, und alles wird verschlüsselt übertragen
- Neu: Mauszeiger der anderen mit Name und Farbe, Striche über den Tabs und eine Sperre auf allem, was jemand gerade verschiebt oder ausfüllt
- Neu: Blind-Modus: Änderungen vorbereiten, während die Ausgabe gleich bleibt, und dann übernehmen, auch mit Überblendung auf den vorbereiteten Look
- Neu: Ersatz-PC im selben Netzwerk: läuft bei der Show mit und übernimmt die Ausgabe, wenn der PC des Hosts ausfällt
- Neu: Import aus Unity: VRSL-Lampen mit Adresse, Position und Richtung und die Welt als Modell für die 3D-Bühne; das Modell bleibt auf deinem PC
- Neu: Automatische Versionen der Show zum Wiederherstellen, auch nachdem das Programm nicht richtig beendet wurde
- Neu: Änderungsverlauf mit Uhrzeit, Person und Änderung; einzelne Änderungen lassen sich zurücknehmen, ohne die neueren zu verlieren
- Neu: Rückgängig und Wiederholen mit Strg+Z und Strg+Y in jedem Tab
- Neu: VRChat-Modus und eine Einstellungsseite Leistung: im Hintergrund zeichnet das Programm fast nichts, solange VRChat läuft, DMX behält die volle Rate
- Neu: Pan umkehren und Tilt umkehren für jede Lampe auf der 3D-Bühne
- Änderung: Das Fenster zeichnet nur noch so oft wie nötig und spart damit viel Rechenleistung, auch wenn sich nichts bewegt
- Änderung: Die DMX-Ausgabe läuft mit höherer Priorität und wird im Hintergrund nicht mehr von Windows gebremst
- Änderung: MIDI-, OSC- und DMX-Eingänge wirken sofort statt erst mit dem nächsten Bild
- Fix: Das Fenster wurde ständig neu gezeichnet, weil sein Titel mit jedem Bild neu gesetzt wurde

## [0.7.1] - 2026-12-15
- Fix: PIN eintippen oder Port ändern macht die Web-Fernbedienung nicht mehr kaputt; die PIN gilt ohne Neustart, ein Portwechsel wartet, bis du fertig getippt hast, und ein belegter Port wird automatisch erneut versucht
- Neu: Login für die Web-Fernbedienung mit PIN-Kästchen, Ziffernfeld und Tastatureingabe, "Dieses Gerät merken" und einer kurzen Sperre nach 5 falschen Versuchen
- Neu: Desk in der Web-Fernbedienung: Fader für jeden Kanal jeder Lampe, Voll, Aus und Freigeben pro Lampe, Schnellfarben, Paletten, Suche und Universums-Filter
- Neu: PC-Layout für die Web-Fernbedienung mit Seitenleiste, einer Statusleiste mit BPM, Grand Master, BLACKOUT und ALLES STOPP und Tastenkürzeln (Leertaste GO, Shift+Leertaste zurück, T Tap, 1 bis 5 Ansichten, F Vollbild)
- Neu: App-Symbol und Startbildschirm-Unterstützung für die Web-Fernbedienung
- Änderung: GO startet die erste Cue-Liste der Konsole, wenn noch keine gelaufen ist

## [0.7.0] - 2026-12-15
- Neu: Audio-Spur in der Show: Song oder DJ-Set laden (MP3, WAV, FLAC, OGG, M4A), Wellenform unter den Spuren, mit Einrasten verschieben, Lautstärke und Stumm; die Show bleibt im Takt mit dem Song und springt mit
- Neu: Chaser-Schritte können auf GO warten, so wird ein Chaser zur Cue-Liste; die Cue-Liste hat einen großen GO-Knopf, Zurück, Stopp, einen Fortschrittsbalken und zeigt den nächsten Cue
- Neu: GO und Zurück für die zuletzt benutzte Cue-Liste als Hotkeys (Strg+G, Strg+Shift+G)
- Neu: Paletten für Farbe, Position, Beam und Intensität, gespeichert aus dem Simple Desk; Szenen und Konsolen-Knöpfe nutzen sie und ändern sich mit, wenn eine Palette sich ändert
- Neu: Paletten-Pool unten im Simple Desk und Paletten-Knöpfe für die Konsole
- Neu: Funktion Pixel-Map: ein Raster aus RGB-Lampen mit Regenbogen, Verlauf, Welle, Ringen, Plasma, laufendem Balken, Funkeln, Regen, Feuer oder einem Bild, BPM-Sync und Live-Vorschau
- Neu: Web-Fernbedienung für Handys und Tablets im selben Netzwerk: Konsolenseiten, Cue-Listen mit GO, Show-Steuerung und Master-Regler im Browser, mit QR-Code, optionaler PIN und den Designs Hell, Dunkel und Midnight
- Neu: Einstellungsseite Web-Fernbedienung

## [0.6.0] - 2026-12-15
- Neu: 61 weitere Sprachen, insgesamt 63: europäische Sprachen von Französisch, Spanisch und Portugiesisch bis Polnisch, Ukrainisch, Griechisch und Isländisch, dazu Türkisch, Kasachisch, Usbekisch, Aserbaidschanisch, Mongolisch, Japanisch, Chinesisch (vereinfacht und traditionell), Koreanisch, Vietnamesisch, Indonesisch, Malaiisch, Filipino, Thai, Georgisch, Armenisch, Amharisch, Suaheli, Hausa, Zulu, Afrikaans, Arabisch, Persisch, Urdu und Hebräisch
- Neu: Suche in der Sprachliste nach eigenem Namen, englischem oder deutschem Namen oder Sprachcode; Enter nimmt den ersten Treffer
- Neu: Schriften für Japanisch, Chinesisch, Koreanisch, Arabisch, Hebräisch, Thai, Georgisch, Armenisch und äthiopische Schrift sind eingebaut
- Neu: Arabisch, Persisch, Urdu und Hebräisch werden von rechts nach links mit verbundenen Buchstaben angezeigt
- Änderung: Die Sprachliste zeigt neben jeder Sprache den englischen Namen

## [0.5.1] - 2026-12-15
- Neu: Geschützte Bühnen-Dateien (.nmdxstage): ein Modell wird verschlüsselt nur als Form und Farben gespeichert, wahlweise mit Passwort, damit die Bühne ohne FBX weitergegeben werden kann
- Neu: Knöpfe Test-Licht und Auf Mitte für die gewählte Lampe im Tab Bühne
- Neu: Die gewählte Lampe mit den Pfeiltasten und Bild hoch / Bild runter verschieben
- Neu: Lampennamen in der 3D-Ansicht, X/Y/Z-Pfeile an der gewählten Lampe und ein Richtungskreuz in der Ecke
- Neu: Kameraansicht in der Show merken
- Änderung: Das Bühnen-Panel ist in drei Schritte mit kurzen Erklärungen gegliedert, die Lampenliste zeigt die aktuelle Farbe jeder Lampe
- Änderung: Die erste Ansicht zeigt das ganze Modell und alle Lampen
- Änderung: Ein Hinweis erscheint, wenn ein Modell hundertmal zu groß oder zu klein wirkt

## [0.5.0] - 2026-12-15
- Neu: Tab Bühne mit einer Live-3D-Ansicht aller Lampen: Moving Heads folgen Pan und Tilt, Farben, Helligkeit, Strahlen und Lichtkegel folgen der Ausgabe
- Neu: 3D-Modell der Location oder einer VRChat-Welt als FBX, glTF/GLB oder OBJ laden; die Lampen beleuchten es
- Neu: Lampen in 3D platzieren mit Position, Drehung, hängend, Abstrahlwinkel und Pan- und Tilt-Bereich, per Zahl oder mit der Maus
- Neu: Bühnenfenster, das sich auf einen zweiten Bildschirm ziehen und auf Vollbild schalten lässt (Menü Datei, Shift+F9)
- Neu: XY-Pad mit Fächer, gespeicherten Positionen als Knöpfe, feinem Bewegen mit Shift und Freigeben per Doppelklick
- Neu: Widget Speed Dial für das globale Tempo mit Tap, halb, doppelt und feinen Schritten
- Neu: Widget Uhr mit Uhrzeit, Stoppuhr und Countdown
- Neu: Widget Rahmen, das Widgets gruppiert und mitnimmt, auch als Solo-Rahmen, in dem immer nur ein Button läuft
- Neu: F9 öffnet den Tab Bühne
- Änderung: Neue Konsolen-Widgets werden auf einen freien Platz der Seite gesetzt
- Änderung: Ein neues XY-Pad nimmt alle Moving Heads der Show

## [0.4.2] - 2026-12-15
- Neu: Show-Clips lassen sich mit der linken Maustaste auf andere Spuren ziehen
- Neu: Mehrere Clips per Rahmen oder Shift+Klick auswählen und zusammen verschieben, duplizieren oder löschen
- Neu: Clips am Abspielkopf schneiden (Strg+K), am Abspielkopf kopieren und einfügen, Rückgängig und Wiederholen in der Show
- Neu: Blend-Griffe an den Clips, eine Einrast-Linie und eine Vorschau von Farben, Pegeln und Bewegung in jedem Clip
- Neu: Spurköpfe mit Zielspur, Auge, Schloss und Umbenennen per Doppelklick
- Neu: Tasten im Tab Show für Zoom, Abspielkopf-Schritte und Alles auswählen
- Neu: Fehler werden abgefangen und das Programm läuft weiter; ein Absturzbericht ohne persönliche Daten wird gespeichert und beim nächsten Start gezeigt, fertig für ein GitHub-Issue
- Änderung: Die Clip-Leiste im Tab Show bleibt offen und zeigt die Tasten, wenn kein Clip gewählt ist
- Änderung: Fehlerberichte für GitHub lassen Ordner, Benutzer- und Computernamen und Netzwerkadressen weg
- Fix: Beim Verschieben eines Clips im Tab Show wurde er nur ausgewählt

## [0.4.1] - 2026-12-15
- Änderung: Ein neuer MIDI-Ausgang nimmt das erste gefundene MIDI-Gerät
- Fix: Ein MIDI-Ausgang ohne Gerät erschien als Fehler und füllte das Protokoll mit Warnungen; jetzt steht stattdessen ein Hinweis an seinem Kasten

## [0.4.0] - 2026-12-15
- Neu: Tab Show mit einer Zeitleiste wie in einem Videoschnittprogramm: Spuren, Clips für Szenen, Chaser, Effekte und Farben, Blenden, Einrasten, Zoom und Shows von einer bis drei Stunden und länger
- Neu: Effekt-Galerie mit bewegter Vorschau jedes Effekts, gefiltert nach Bewegung, Farbe und Licht
- Neu: 11 neue Effekte: Scanner, Strobo-Salve, Build-up, von der Mitte, gerade / ungerade, Verlaufs-Welle, Regenbogen-Strobo, Farbe von der Mitte, Chaos, Kreis-Fächer und Schaukel
- Neu: 13 neue fertige Effekte in der Galerie, darunter Chaos, Schaukel, Ballyhoo und Publikums-Welle im Takt, Build-up über 16 Beats und eine Pink / Blau-Welle
- Neu: Eigenes Fixture-Dateiformat .nmdxf (JSON-Text), aus dem Fixture-Editor gespeichert, per Doppelklick geöffnet und aus dem Fixture-Ordner geladen
- Neu: Icons für jeden Kanaltyp am Simple Desk und im Fixture-Editor
- Neu: Übersicht unter Ein- / Ausgänge mit allen Universen, Netzwerkadaptern, MIDI-Geräten, Loopback-Leitungen und dem Stand echter Controller
- Neu: MIDI als Ein- und Ausgang eines Universums: Control Changes und Noten auf einem MIDI-Kanal werden zu DMX-Kanälen 1 bis 256
- Neu: Handbuch mit Links zwischen Kapiteln und zu den Tabs, Zurück-Knopf, Bildern, einer Legende der Kanal-Icons und Kapiteln zur Show-Zeitleiste, zu MIDI-Universen und zum Fixture-Format
- Neu: F8 öffnet den Tab Show
- Änderung: Die Handbuch-Suche findet Abschnitte mit allen eingetippten Wörtern, markiert sie, zählt die Treffer pro Kapitel und springt zum ersten
- Änderung: Der QLC+-Import übernimmt MIDI-Ein- und Ausgänge, ausgeschaltet bis ein Gerät gewählt ist

## [0.3.3] - 2026-12-15
- Neu: Effekte schalten ihr Licht selbst an, solange sie laufen und nichts anderes Helligkeit oder Farbe setzt, damit Movements und Lauflichter immer sichtbar sind
- Neu: Fixture-Ordner lässt sich im Fenster Fixtures hinzufügen und im Menü Bibliothek öffnen, dort abgelegte .qxf-Dateien werden mit Neu laden eingelesen
- Änderung: Effekt-Editor neu aufgebaut: nur passende Lampen werden gezeigt und beim Wechsel des Effekttyps automatisch gewählt, Tempo-Vorwahl Langsam, Normal und Schnell, Beat-Längen als Knöpfe, selten genutzte Einstellungen unter Weitere Einstellungen
- Fix: Movements auf Moving Heads mit Dimmer auf 0 oder ohne Farbe liefen unsichtbar
- Fix: Helligkeitseffekte auf RGB-Lampen mit Dimmer blieben ohne Farbe dunkel
- Fix: Beim Wechsel des Effekttyps blieben Lampen gewählt, die den neuen Effekt nicht können

## [0.3.2] - 2026-12-15
- Änderung: Die letzte Aktion gewinnt: Eine gestartete Szene, ein Chaser oder Effekt übernimmt seine Kanäle von Presets und Farbwählern
- Änderung: ALLES STOPP und Alle Universen freigeben geben auch alle Presets frei
- Fix: Nach dem Preset Aus blieben Farben, Effekte und Farb-Presets dunkel
- Fix: Preset-Buttons konnten weiter leuchten, obwohl ihre Werte schon freigegeben waren
- Fix: Ein Fehler in der Licht-Engine stoppt nicht mehr die Ausgabe und schließt nicht mehr das Programm

## [0.3.1] - 2026-12-15
- Neu: Kürzel im Bearbeiten-Modus der Konsole: Strg+C, Strg+X, Strg+V, Strg+D, Entf, Pfeiltasten und Esc
- Neu: Rückgängig und Wiederholen im Bearbeiten-Modus der Konsole mit Strg+Z und Strg+Y, auch als Knöpfe
- Neu: Kopierte Widgets lassen sich in eine andere Show einfügen
- Neu: Die Konsolen-Seite lässt sich mit der rechten Maustaste oder dem Mausrad verschieben und geht so weit weiter wie nötig, mit Knopf zurück zum Anfang
- Neu: Moving Heads und Lampen eines Effekts lassen sich direkt an seinem Konsolen-Button anhaken, auch für alle Movement-Buttons einer Seite auf einmal
- Neu: Simple-Desk-Werte lassen sich nach Doppelklick auf die Zahl eintippen
- Neu: Simple-Desk-Werte wahlweise in Prozent oder als 0–255
- Fix: Die rechte Maustaste drückt keine Konsolen-Buttons mehr und bewegt keine Fader

## [0.3.0] - 2026-12-15
- Neu: MIDI-Controller: Geräte unter Einstellungen > Controller einschalten, Pads und Fader an Konsolen-Widgets anlernen, Pads leuchten, solange ihre Funktion läuft
- Neu: Presets für die Virtual Console: fertige Reihen für Helligkeit, Farben, Positionen, Movements und Effekte oder eine ganze Preset-Seite, mit kurzer Erklärung beim ersten Mal
- Neu: Preset-Widget, das mit einem Klick Helligkeit, Farbe oder Position für gewählte Fixtures setzt
- Neu: 18 neue Effekte, darunter Ballyhoo, Tilt-Welle, Pan- und Tilt-Schwenk, Spirale, Kreuz, Pendel, Blume, Stern, Schere, Hüpfen, Herzschlag, Zufalls-Strobo und Farb-Funkeln
- Neu: Effekt-Vorlagen mit über 30 fertigen Effekten, die die passenden Fixtures der Show nutzen
- Neu: Designs Hell, Dunkel und Midnight unter Einstellungen > Allgemein
- Neu: Update-Leiste oben, wenn eine neue Version da ist, wahlweise leise Prüfung alle 15 Minuten im laufenden Betrieb
- Neu: 19 weitere Hotkey-Aktionen (BPM, Grand Master, zuletzt Gestartetes stoppen, Konsolen-Seiten, Tabs, Bearbeiten, Vollbild und mehr) und ein Knopf für die Standard-Hotkeys
- Neu: Seite Über in den Einstellungen mit Autor, Lizenz, Links und genutzten Bibliotheken
- Neu: Favoriten in der Fixture-Bibliothek
- Neu: Monitor zeigt Fixture-Kategorien, eine Legende für die Kanaltypen und eine neue Listen-Ansicht
- Änderung: Fenster Fixture hinzufügen ist größer, Hersteller sind gruppiert und zugeklappt, bis man sie öffnet
- Änderung: Simple Desk rahmt jedes Fixture mit Name, Kanalbereich und einem Strich am Ende ein
- Änderung: Seite Ein- / Ausgänge neu gestaltet; Netzwerkadapter erscheinen mit Namen, Adressen sind ausgeblendet, außer man schaltet sie ein
- Änderung: Ein zweiter Start holt das offene Fenster nach vorne, per Doppelklick geöffnete Shows öffnen sich darin
- Fix: Knöpfe und Felder wurden hell gezeichnet, wenn Windows im hellen Modus läuft
- Fix: Einträge unter File und Help wurden beim Drüberfahren nicht markiert, und das offene Menü folgte der Maus nicht
- Fix: VRSL-Fixtures konnten doppelt in der Fixture-Liste stehen
- Fix: Meldung „already running“ nach einem Update
- Entfernt: Liste der Netzwerkadapter mit Adressen auf der Seite Ein- / Ausgänge

## [0.2.0] - 2026-12-15
- Neu: Simple Desk zeigt alle 512 Kanäle eines Universums mit waagerechter Scrollleiste, echten Fadern und Sprung zu jedem Kanal
- Neu: Klammern mit dem Fixture-Namen über den Desk-Kanälen, die zu einem Fixture gehören
- Neu: Desk-Fader reagieren auf Mausrad, Doppelklick und ein Rechtsklick-Menü (voll, halb, null, freigeben)
- Neu: Update-Einstellungen: wann gesucht wird, im Fenster fragen, nur einen kleinen Knopf zeigen oder beim Schließen installieren
- Neu: Das Update-Log nach einem Update lässt sich abschalten
- Neu: Tastenkürzel F1 (Handbuch), Strg+, (Einstellungen), Strg+N, Strg+O und Strg+Shift+S
- Neu: Das Programm kann nur einmal gleichzeitig laufen
- Neu: Tooltips an Tabs, Master-Reglern, Hinzufügen-Knöpfen und Ausgängen
- Änderung: Menüs und Tabs teilen sich oben eine Zeile, der Programmname steht nicht mehr doppelt da
- Änderung: Einstellungen, Handbuch und Über öffnen sich als Fenster in der Mitte mit dunklem Hintergrund und Schließen-Knopf
- Änderung: Handbuch ausführlicher neu geschrieben, mit nummerierten Kapiteln, Suche und Sprung zum Kapitel
- Änderung: Einstellungen haben eine Seitennavigation, Handbuch und Einstellungen sind keine Tabs mehr
- Änderung: Aktionen der Fixture-Bibliothek sind im Menü Bibliothek gebündelt
- Fix: Das Programm konnte sich nach einem Update doppelt öffnen
- Fix: Kapitel und Einstellungsseiten ließen sich nur direkt auf dem Text anklicken
- Fix: Pfeile in Ausgangsnamen und im Import-Hinweis wurden als leere Kästchen angezeigt
- Entfernt: Tabs Handbuch und Einstellungen

## [0.1.2] - 2026-12-15
- Änderung: Neues Logo und neues Datei-Symbol
- Fix: Der Lizenztext im Setup bricht nicht mehr mitten im Satz um
- Fix: Pfeil-Knöpfe zum Sortieren von Chaser-Schritten und Effekt-Fixtures wurden als leere Kästchen angezeigt
- Fix: Kanalnamen im Fixture-Editor waren abgeschnitten

## [0.1.1] - 2026-12-15
- Änderung: Setup nur noch auf Englisch, ohne Sprachauswahl
- Änderung: Die Lizenz im Setup muss bis zum Ende gescrollt werden, bevor man sie annehmen kann
- Fix: Einträge mit dem Label Änderung fehlten im deutschen Update-Log

## [0.1.0] - 2026-12-15
- Neu: DMX-Steuerung am Desktop mit Fixtures, Szenen, Chasern, Effekten und Collections
- Neu: Art-Net-, E1.31-(sACN)-, OSC- und Loopback-Ausgänge, mehrere Ausgänge pro Universum, Universen lassen sich hinzufügen und entfernen
- Neu: Art-Net-, E1.31-, OSC- und Loopback-Eingänge mit Durchreichen
- Neu: Art-Net 127.0.0.1 für HNode und VRSL mit einem Klick
- Neu: Virtual Console mit Seiten, Buttons, Fadern, XY-Pads, Farbwählern, Cue-Listen und Texten
- Neu: Hotkeys für Widgets und globale Aktionen, Anlernen von OSC und DMX für externe Steuerung
- Neu: 26 Effekte für Helligkeit, Farbe und Bewegung mit Live-Vorschau und BPM-Sync
- Neu: Simple Desk, Kanal- und Fixture-Monitor, Tap-Tempo, Grand Master und Blackout
- Neu: Fixture-Bibliothek mit generischen und VRSL-Fixtures, QLC+-Fixture-Bibliothek und .qxf-Import
- Neu: Import von QLC+-Workspaces (.qxw) mit Bericht, was umgewandelt wurde
- Neu: Eigenes Show-Format .nmdx mit eigenem Datei-Symbol
- Neu: Handbuch auf Englisch und Deutsch, Sprachwechsel, weitere Sprachen über Sprachdateien
- Neu: Seite Fehler & Konflikte mit Protokoll, Konfliktprüfung und Meldung als GitHub-Issue
- Neu: Automatische Update-Suche beim Start, Update mit automatischem Neustart und Update-Log
