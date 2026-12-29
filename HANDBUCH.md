# Gipfelsturm · Handbuch

[Zum Spiel](README.md) · [Kurzanleitung](SPIELEN.txt) · [Abfahrten](ABFAHRTEN.md) · [Entwicklung](#entwicklung)

## Sieben Slaloms und der Slalom-Weltcup

Mit **L** im Hauptmenü zum Slalom wechseln. Ein weiteres **L** oder **T** öffnet die sieben Hänge. Mit den Pfeiltasten auswählen und mit **Enter** bestätigen. **Enter** im Hauptmenü startet das Zeitfahren, **K** öffnet die KI-Auswahl. Ein Klick auf **Schi** oder **Rodel** führt zur vorherigen Abfahrt zurück.

| Slalom und Geländedaten | Länge | Tore | Direktwahl |
| --- | ---: | ---: | --- |
| [Schladming · Planai](art/schladming/DATEN.txt) | 596 m | 65 | `--schladming` |
| [Kitzbühel · Ganslern](art/ganslern/DATEN.txt) | 590 m | 59 | `--ganslern` |
| [Madonna di Campiglio · Canalone Miramonti](art/campiglio/DATEN.txt) | 470 m | 50 | `--campiglio` |
| [Levi · Levi Black](art/levi/DATEN.txt) | 652 m | 69 | `--levi` |
| [Adelboden · Chuenisbärgli](art/adelboden/DATEN.txt) | 622 m | 62 | `--adelboden` |
| [Wengen · Lauberhorn Slalom](art/wengen_slalom/DATEN.txt) | 644 m | 64 | `--wengen-slalom` |
| [Flachau · Hermann-Maier-Weltcupstrecke](art/flachau/DATEN.txt) | 637 m | 65 | `--flachau` |

**W** öffnet den Slalom-Weltcup gegen die KI. Die Saison beginnt in Schladming und endet in Flachau. Auf jedem Hang erwarten dich zwei unterschiedliche Torsetzungen. Mit einer gültigen Zeit im ersten Lauf qualifizierst du dich für den zweiten. Beide Zeiten samt Strafen zählen zusammen. Scheidest du im ersten Lauf aus, steigst du am nächsten Ort wieder ein.

Mit **H** wechselst du zwischen der **goldenen Linie** auf dem Schnee und der Minikarte mit Torvorschau. Pfeile auf der Linie zeigen die Fahrtrichtung. Eine gestrichelte Markierung zeigt dir, wo du das Tor durchqueren musst. Unter **Optionen → Grafik, Kamera & Rennen → Goldene Linie im Slalom** kannst du die Anzeige ebenfalls umschalten. Die Hilfe hat keinen Einfluss auf Lenkung oder Zeitwertung.

Nach einer langsamen Kurve auf der Geraden **Shift halten**. Unter 25 km/h unterstützen beide Stöcke jeden Schlittschuhschritt. Darüber schiebst du mit den Beinen an, bis die Wirkung bei 40 km/h ausläuft. Mit gedrücktem **W** wechselst du dabei zurück in die Slalomhocke. Lenken und Bremsen unterbrechen den Schub. Der Start bleibt automatisch.

Auf der Planai folgen auf 596 m mit 214 Höhenmetern 65 Tore und 63 Richtungswechsel. Mit **A** und **D** kurz umkanten, **W** auf offenen Passagen für die Slalomhocke halten und bei Bedarf mit **S** bremsen. Vor engen Torfolgen **W** lösen. Fährst du eng an der Drehstange vorbei, schneidet der Oberkörper nach innen und die Außenhand räumt die Stange automatisch weg. Sobald beide Schispitzen innen durch sind, kannst du querstellen. Ein Torfehler kostet zwei Sekunden. Das Zeitfahren hat je Hang eigene Bestzeiten und Geister.

Auf allen sieben Slalomhängen federn die Beine bei hohem Druck ein. Beim Entlasten können die Schi nach vorn schnellen. In **Rücklage** greift die Schaufel kurz schwächer. **W** oder **↑** kurz neu drücken, um die Füße unter den Körper zu ziehen. Auch der Wechsel auf die Gegenkante hilft. Gehaltenes W bleibt die Hocke.

Auf der **Planai** fährst du pro Lauf durch drei Haarnadeln, auf den übrigen sechs Hängen durch je zwei. Jeder Lauf enthält außerdem eine Dreiervertikale und zwei verzögerte Schwünge. Fahre längs gesteckte Tore von außen an und wechsle mit beiden Schispitzen zwischen den gleichfarbigen Stangen die Seite. Für die neuen Torsetzungen liegen Bestzeiten und Geister je Hang im Unterordner `Haarnadeln`. Die bisherigen Dateien bleiben erhalten.

Höhenraster und kartierte Pisten bilden die Grundlage für die Hangprofile. Start, Ziel, Fahrwege und Rennlängen sind für das Spiel aufeinander abgestimmt. Die Quellen und Abweichungen sind pro Hang dokumentiert. Die beiden Planai-Läufe stehen in `src/slalom/planai.rs`, die übrigen Setzungen und die KI-Linie in `src/slalom.rs`.

## Schi und Rodel

Auf **allen zwölf Schiabfahrten und sieben Slalomstrecken** wechselt **C** von der Verfolgerkamera zur Nahansicht, dann zur Helmkamera und zurück. Das geht schon im Countdown. Mit `Gipfelsturm.exe --schi --wengen --helmkamera` startest du zum Beispiel in Wengen mit Helmkamera. Auf der Rodel gibt es die Helmkamera auf der Streif. Auf den übrigen Rodelstrecken wechselst du zwischen Verfolgerkamera und Nahansicht. Mit `--schladming --helmkamera` ist die Helmsicht auf der Planai vorausgewählt. Im Slalom schaltet **H** auch in der Helmsicht zwischen goldener Linie und Minikarte mit Torvorschau um. Die Kamerawahl beeinflusst weder Fahrphysik noch Zeiten.

Auf den zwölf Schiabfahrten führen seitlich versetzte Tore auch auf flachen Gleitstücken zu Richtungswechseln. In **Beaver Creek** beschleunigst du auf Schi direkt aus dem Starthaus über die steilere Rampe im Flyway. Früh links zum ersten Tor ziehen und zum zweiten Tor rechts umlegen. Bis zum Steilhang bei The Brink geht die Rampe ins bisherige Profil über. In Kvitfjell vor dem Russisprung die Seite wechseln und die Schi vor dem Absprung gerade stellen.

**Lenkung auf den zwölf Schiabfahrten**

Unter **Optionen → Grafik, Kamera & Rennen** findest du das Kästchen **Essig**. Das Spiel speichert deine Wahl für alle Schiabfahrten. Slalom, Rodel und KI bleiben unverändert.

**Essig aus (Standard)** lässt die klassische Lenkung aktiv. Auf schnellen Geraden **W** für die Hocke halten und **A** oder **D** für eine feine Korrektur kurz antippen. Vor engen Kurven **W** lösen. Zum Andriften kurz **S** mit **A** oder **D** drücken, dann **S** lösen und den Bogen fertig fahren.

Mit einem Häkchen bei **Essig** aktivierst du **drei Lenkstufen**.

| Bogen | Tasten | Fahrweise |
| --- | --- | --- |
| Weit | **W** mit **A** oder **D** | Für einen weiten Carvingbogen halten, für eine feine Korrektur die Richtungstaste kurz antippen. |
| Mittel | **A** oder **D** allein | Ohne **W** oder **S** lenkst du so stark wie in der klassischen Hocke. |
| Eng | **S** mit **A** oder **D** | Beim Einlenken zum Andriften kurz **S** dazunehmen. **S** hat Vorrang, auch wenn du **W** hältst. |

**Fein aufkanten** geht in beiden Modi. Halte auf langen Geraden **W** oder **↑** und tippe **←** oder **→** kurz an. Hältst du den Pfeil länger, bleibt der Kantendruck leicht. Für einen stärkeren Bogen wechselst du zu **A/D**.

Außerhalb der Hocke und beim Bremsen lenkst du mit **←/→** wie mit **A/D**. **↓** bremst wie **S**. Auf Eis greifen die Kanten später wieder. Die Anzeige über dem Tacho zeigt den Drift an.

Je nach Linie triffst du auf andere Rillen. Beide Schi federn einzeln, die Beine fangen die Schläge ab. Du hörst die stärker belastete Kante. Beim Carven ziehen die Schi zwei schmale Spuren, beim Driften schaben sie den Schnee breit auf. Gegen Ende der Fahrt wird der Atem schneller.

**Grafikqualität** stellst du mit **O** im Hauptmenü oder in der Pause ein. Klicke auf eine Stufe oder wähle die Zeile mit **↑/↓** und wechsle mit **←/→**. Die Auswahl wird gespeichert. Beim Wechsel auf oder von Niedrig lädt das Spiel die Streckendetails und Texturen einmal neu. **Auto** verwendet auf integrierten Grafikchips und beim Software-Rendering Niedrig, auf separaten Grafikkarten Ultra. Das Spiel startet mit 1.920 × 1.080 Pixeln, sofern der Bildschirm genug Platz bietet. Alle Stufen zeichnen die Szene in der aktuellen Fensterauflösung. Die Wahl der Stufe ändert weder die Fahrphysik noch die Torwertung.

| Stufe | 3D-Auflösung | Schattenkarten | Bildqualität |
| --- | --- | --- | --- |
| Ultra | Fenstergröße | 3072 / 1536 | 4× MSAA, weiche Schatten und alle Bildfilter |
| Hoch | Fenstergröße | 2048 / 1024 | Weiche Schatten und volle Bildfilter ohne MSAA |
| Mittel | Fenstergröße | 1536 / 768 | Einfachere Schatten, weniger Bildfilter und reduzierte Gegnerdetails |
| Niedrig | Fenstergröße | Nur Nahbereich (512) | Weniger Bäume und Zuschauer, einfacheres Fernrelief und Schneematerial |

Die Helmkamera folgt der Blickrichtung mit leichter Verzögerung und beim Absprung der Flugbahn. Auf Schi gleichen die Beine die Schläge aus, der Blick bleibt ruhig. Auf der Rodel federt die Kamera bei der Landung ein. Im Zeitfahren bleiben Zeit, Tempo und Abschnitt am Bildrand. Unter **Optionen → Grafik, Kamera & Rennen** kannst du **Torzähler** und **Zählton am Tor** einzeln einschalten. Beide sind anfangs aus. Torfehler kosten weiter zwei Sekunden und werden sofort gemeldet. Stangenkontakte bleiben hörbar. Die Streif behält ihre Bodenwellen, Eisstellen und engen Passagen. Auf den übrigen Abfahrten liegen die Wellen vor allem in den Kurven und an den Landestellen. In allen drei Ansichten reagieren Fahrer und Fahrgeräusch auf die Belastung durch Kuppen, Mulden und Landungen.

Alle zwölf Schiabfahrten und alle sieben Slaloms haben ein eigenes Zielstadion mit Tribünen und Auslauf. Die Stadionuhr stoppt an der Ziellinie. Danach schwingst du automatisch aus. Auf der Streif bremst die Rodel in einem flacheren Bogen. Mit **Enter** kannst du den Auslauf überspringen.

Im Hauptmenü **S** drücken oder oben auf **Schi** bzw. **Rodel** klicken. Beim Doppelklick startet das Spiel mit Rodel, mit `Gipfelsturm.exe --schi` direkt im Schimodus. Für Schi und Rodel stehen jeweils zwölf Abfahrten, verschiedene Wetterlagen, Outfits, Zeitfahren, KI-Rennen und ein eigener KI-Weltcup zur Verfügung.

Auf Schi stößt du dich beim Startsignal automatisch mit beiden Stöcken ab. Zwei kurze Schübe und Schlittschuhschritte folgen. Du kannst **W** schon beim Start halten. Die Figur geht nach dem Antauchen in die Hocke.

Sobald beide Schispitzen die Torlinie beim ersten Durchtritt zwischen den Innenstangen überquert haben, zählt das Tor. Die Spitzen dürfen zeitversetzt durchfahren. Späteres Drehen oder Bremsen ändert daran nichts. **Auf allen zwölf Schiabfahrten** zählt das Tor auch dann, wenn beim Andriften die Spitzen ausschwenken und beide Bindungen durchs Tor fahren. Ein Streifer am Stangenfuß ist dabei erlaubt. Mit dem Körper darfst du die Stange ohne Tempoverlust umlegen. Berührt ein Schi die Stange, kann dich das abbremsen. Ein verpasstes Tor kostet einmalig zwei Sekunden. Die Meldung zeigt die Nummer des verpassten Tors. Für Rodel gilt wie bisher die Mitte der Rodel.

Mit **W** in die Abfahrtshocke gehen und mit **A/D** aufkanten. Vor engen Toren aufrichten und mit **S** kurz querstellen. **Shift** kurz vor der Kante verkürzt die Flugphase. Nur beim Seidlalmsprung auf der Streif kannst du **Shift** auf Schi schon bis zu 1,2 Sekunden vor der Kante drücken. Auf allen Schiabfahrten fangen die Beine auch Landungen mit vollem Lenkeinschlag ab. Die Schi können kurz seitlich wegrutschen und greifen beim Strecken der Beine wieder. Ein harter Treffer gegen die Bande kann weiterhin zum Sturz führen. Beim Sturz lösen sich Schi und Stöcke, der Lauf endet sofort.

**R** öffnet die Schiwerkstatt. Zur Auswahl stehen Allround (184 cm), Super-G (198 cm) und Abfahrt (218 cm). Universal eignet sich für wechselnde Bedingungen, Rennschliff für Eis und Neuschnee für weichen Schnee. Mit **P** die Feinabstimmung wählen. Schi haben eigene Spielstände unter `%LOCALAPPDATA%\Gipfelsturm` in den Ordnern `Schi`, `Bestzeiten-Schi` und `Weltcup-Schi`. Die bisherigen Rodeldaten bleiben erhalten. Die Outfits werden gemeinsam genutzt.

## Spiel

**T** öffnet die Streckenauswahl mit Höhenprofil und bewegter 3D-Vorschau. Mit **↑/↓** durch die Strecken blättern, mit **←/→** die Spalte wechseln oder direkt anklicken. Mit **Enter** übernehmen und mit **Esc** abbrechen. Die Auswahl gilt für das Zeitfahren und einzelne Rennen gegen die KI.

| Abfahrt | Ort | Länge | Höhenunterschied | Tore | Zwischenzeiten |
| --- | --- | ---: | ---: | ---: | --- |
| Streif | Kitzbühel | 3.200 m | 858 m | 36 | 1.060 und 2.140 m |
| Lauberhorn | Wengen | 4.480 m | 1.028 m | 48 | 1.460 und 3.030 m |
| Saslong | Gröden | 3.446 m | 839 m | 43 | 1.060 und 2.140 m |
| Stelvio | Bormio | 3.250 m | 1.010 m | 43 | 1.085 und 2.265 m |
| Kandahar | Garmisch | 3.330 m | 920 m | 45 | 1.090 und 2.200 m |
| Corviglia | St. Moritz | 3.050 m | 800 m | 39 | 1.015 und 2.045 m |
| Nationale | Crans-Montana | 3.600 m | 954 m | 39 | 1.160 und 2.230 m |
| Birds of Prey | Beaver Creek | 2.623 m | 753 m | 35 | 880 und 1.745 m |
| Olympiabakken | Kvitfjell | 3.035 m | 838 m | 30 | 1.090 und 2.080 m |
| Olympia delle Tofane | Cortina d’Ampezzo | 2.660 m | 760 m | 37 | 791 und 1.715 m |
| L’Éclipse | Courchevel | 3.100 m | 945 m | 40 | 1.050 und 2.140 m |
| Kälberloch | Zauchensee | 3.005 m | 796 m | 40 | 997 und 1.926 m |

Alle zwölf Abfahrten haben vier präparierte Absprungkanten. Die Platzierung im Ziel ergibt sich aus der Fahrzeit plus zwei Sekunden pro verpasstem Tor. Im KI-Einzelrennen vergleichst du an jeder Zwischenzeit die Fahrzeiten bis zu dieser Messstelle. Erst wenn dort mindestens zwei Zeiten vorliegen, erscheint eine Platzierung. Das Feld fährt ohne gegenseitige Kollisionen.

- **KI-Rennen** mit einem bis sieben Gegnern. Du kannst einen einzelnen Hang fahren oder im Weltcup über die gesamte Saison Punkte sammeln.
- **Zeitfahren** startet gegen deine persönliche Bestfahrt. Für eine Runde am selben Rechner im Menü mit **N** den Namen wechseln.
- **Bestzeiten → Fahrten** zeigt auch langsamere Zielfahrten und eigene Läufe aus KI-Rennen und Weltcup. Mit **← / →** wählst du eine Fahrt, mit **Bild ↑ / ↓** blätterst du. Beim Slalom wechselst du zwischen **Lauf 1** und **Lauf 2**.
- **Duell starten** vergleicht dich an den Zwischenzeiten und im Ziel mit dem gewählten Geist. **G** blendet ihn ein oder aus. **R** wiederholt das Duell.
- **E** exportiert eine eigene Fahrt mit Geist, Zeit und Strafen als `.gst`. Ist ein fremder Geist gewählt, gilt die angezeigte eigene Bestzeit. **B** exportiert alle eigenen Bestzeiten, **A** alle eigenen gespeicherten Zielfahrten über alle Strecken und Wetterlagen als `.gstpack`. **Ordner öffnen** führt zu den Dateien.
- **I** importiert eine Einzeldatei oder ein Paket. Du kannst die Datei auch ins Hauptmenü oder auf **Bestzeiten** ziehen. Importierte Geister bleiben von deinen Rekorden getrennt. Nur bei alten Einzeldateien muss der ursprüngliche Dateiname erhalten bleiben.
- Unter **Bestzeiten → Fahrten** einen Eintrag mit **IMPORT** auswählen. **Entf** entfernt diese einzelne Fahrt, **X** alle Importe mit genau diesem Fahrernamen auf allen Strecken. Prüfe die Auswahl und bestätige mit **Löschen**. **Esc** bricht ab. Eigene Zeiten, mitgelieferte Geister und die ursprüngliche Importdatei bleiben erhalten.

## KI-Rennen und Werkstatt

- **K** öffnet die Gegnerauswahl. Einsteiger, Sport und Profi unterscheiden sich bei Linienwahl, Reaktionszeit, Bremsreserve und Hocke. Alle fahren mit der regulären Physik. **Enter** wählt ein Einzelrennen, **W** den KI-Weltcup. Vor dem Rennen startet **Enter** den Countdown. Nur im Einzelrennen kannst du mit **Enter** im Ziel die übrigen KI-Fahrten vorspulen.
- Der lokale KI-Weltcup speichert Teilnehmerzahl, Schwierigkeit und Wertung in einer eigenen `*.ki.cup` je Fahrer. Für eine andere Stufe oder Teilnehmerzahl unter **K** neu wählen, **W** drücken und eine neue Saison beginnen.
- **R** öffnet im Menü, vor dem Start und beim Abstimmen die Werkstatt. Bei den Rodeln gilt Folgendes. Klassik lenkt direkt, die Tourenrodel stabilisiert Landungen und die Rennrodel gleitet schneller. Universal, Eiskante und Pulver verändern Haftung und Widerstand. **A/D** oder die Maus drehen das Modell. **E** empfiehlt zum Wetter passende Ausrüstung, **Enter** montiert sie und **Esc** verwirft den Entwurf. Die Rodelauswahl liegt je Fahrer unter `Rodel\<Profil>\Werkstatt.cfg`. Die 100 Abstimmungspunkte unter **P** bleiben unabhängig davon.
- Bei harten seitlichen Einschlägen oder schiefen Landungen können sich Rodel und Fahrer überschlagen und getrennt weiterrutschen. Ein Sturz beendet den Lauf sofort als **DNF**. Die Uhr stoppt beim Einschlag. Der Fahrer rollt über die Schulter ab und bleibt liegen. Ein Rutschen über die Ziellinie bringt keine Zeit. Im Zeitfahren gibt es keinen neuen Geist oder Rekord. **R** startet einen neuen Versuch. Im KI-Einzelrennen spult das Spiel nach einem Sturz die übrigen Fahrten vor. Im Weltcup kostet dich ein Sturz bei der Schiabfahrt oder im Slalom die Punkte für diesen Ort. Auf der Rodel genügt ein gültiger Lauf.

## KI-Weltcup

Mit **N** wählst du deinen Fahrernamen. **W** öffnet im Hauptmenü den Kalender der aktuellen Disziplin. Dort startest du eine neue Saison oder setzt eine gespeicherte fort. Zum Wechseln der Gegnerzahl oder Schwierigkeit zuerst unter **K** das Feld zusammenstellen und mit **W** zum Kalender gehen.

Vor dem Start siehst du das Startfeld. Mit **P** öffnest du die Abstimmung und mit **Enter** bestätigst du sie. Die KI hat ihre Fahrten bereits beendet, wenn du startest. Du hast die Piste für dich. Die Rangliste erscheint im Ziel. **G** wechselt in der Vorbereitung und im Ergebnis zur Gesamtwertung und zurück.

| Disziplin | Rennen | Wertung pro Ort |
| --- | ---: | --- |
| Schiabfahrt | 12 | Ein Lauf. Die Punkte stehen im Ziel fest. |
| Slalom | 7 | Zwei verschiedene Läufe. Beide gültigen Zeiten werden addiert. |
| Rodel | 12 | Zwei Läufe. Die bessere gültige Zeit zählt. |

Jeder Ort bekommt eine der sieben Wettervarianten. Nach sieben Orten wird neu gemischt. Zwei aufeinanderfolgende Orte haben immer unterschiedliches Wetter. Im Slalom und auf der Rodel bleibt das Wetter für beide Läufe gleich.

Alle Zeiten enthalten die Torstrafen. Gewertet wird auf Hundertstel. Die Punktefolge ist **100 / 80 / 60 / 50 / 45 / 40 / 36 / 32**. Zeitgleiche teilen sich den Rang und erhalten dieselben Punkte. Bei Punktegleichstand zählen Siege, dann zweite Plätze und die weiteren Platzierungen. Nach dem Finale zeigt das Spiel die drei Bestplatzierten mit ihren eigenen Figuren und ihrer Ausrüstung.

Bei älteren Schi-Weltcups übernimmt das Spiel für jeden abgeschlossenen Ort die bisherige Bestzeit jedes Fahrers. War erst der erste Lauf gespeichert, zählt er beim Laden als vollständige Abfahrt. Du setzt die Saison am nächsten Ort fort. Ältere Kalender mit fünf, sechs oder sieben Abfahrten ergänzt das Spiel um die fehlenden Stationen. Teilnehmer und ausgelostes Wetter bleiben erhalten.

Auf dem Mac liegen die Spielstände standardmäßig in `~/Library/Application Support/Gipfelsturm`.

Unter Linux liegen Profile, persönliche Bestzeiten und KI-Saisons in `$XDG_DATA_HOME/Gipfelsturm`, normalerweise in `~/.local/share/Gipfelsturm`. Ein vorhandener absoluter Pfad in `LOCALAPPDATA` hat Vorrang. Die Optionen bleiben am bisherigen Speicherort.

Unter Windows findest du deine Saisons in `%LOCALAPPDATA%\Gipfelsturm`. Die Ordner heißen `Weltcup` für die Rodel, `Weltcup-Schi` für die Schiabfahrt und `Weltcup-Slalom` für den Slalom. Der Spielstand enthält Wetterplan, abgeschlossene Läufe, Namen, Outfits und Zeiten. Das Spiel speichert beim Erstellen und nach jedem vollständig abgeschlossenen Lauf. Eine unterbrochene Fahrt beginnt erneut. Eine neue Saison archiviert die vorherige nach Bestätigung als Datei.

## Wetter und Abstimmung

**P** öffnet die Vorbereitung im Hauptmenü oder vor dem Rennen. Für jede Abfahrt gibt es Original, Sonnig, Vereist, Schneefall, Nebel, Tiefschnee, Flutlicht und Dynamisch. **Z** lost einmal eine neue Wetterlage aus. **Enter** übernimmt die Auswahl, **Esc** bricht ab. Das Spiel startet mit Original. Bestzeiten und Geister gehören zur jeweiligen Torsetzung. Bei der Schiabfahrt liegen neue Fahrten unter `Bestzeiten-Schi/<Strecke>/Linienwahl`. Die bisherigen Dateien bleiben im alten Ordner erhalten.

Im dynamischen Rennen beginnt die Fahrt in der Sonne, führt durch eine eisige Nebelbank und endet im Schneefall. Die Übergänge richten sich nach dem Streckenfortschritt jedes Fahrers. Die Vorschau zeigt den Wechsel im Zeitraffer. Auf Eis verlängert sich der Bremsweg. Im Tiefschnee lohnt sich die verdichtete Spur zwischen den Tormitten. Im lockeren Schnee kostet eine weite Linie Tempo. Die Kufen und Schikanten kratzen auf Eis heller und klingen im Neuschnee gedämpft.

**E** lädt die Empfehlung für die gewählte Kombination aus Strecke und Wetter. Die fünf Presets lassen sich mit der Maus oder den Zifferntasten übernehmen und durch Ziehen der Balken, mit den Pfeiltasten oder per Plus und Minus ändern.

| Taste | Preset | Gleiten | Kantengriff | Stabilität |
| --- | --- | ---: | ---: | ---: |
| 1 | Allround | 35 | 35 | 30 |
| 2 | Tempo | 60 | 25 | 15 |
| 3 | Eis | 25 | 55 | 20 |
| 4 | Sprünge | 25 | 20 | 55 |
| 5 | Tiefschnee | 45 | 10 | 45 |

Gleiten reduziert den Fahrwiderstand. Kantengriff verbessert Seitenführung und Bremswirkung. Stabilität hilft beim Abfangen von Drifts, Landungen und im weichen Schnee. Verteile 100 Punkte in Fünferschritten. Bei vollem Budget zieht Plus fünf Punkte vom größten anderen Wert ab. Minus gibt gezielt Punkte frei. Die letzte bestätigte Verteilung für die Rodel liegt pro Fahrername, Strecke und Wetter unter `%LOCALAPPDATA%\Gipfelsturm\Rodel`.

Im Weltcup steht das Wetter im Rennkalender. Deine Abstimmung kannst du vor jedem Lauf ändern.

## Fahrer und Outfit

**F** im Hauptmenü oder `Gipfelsturm.exe --outfit` öffnet die 3D-Vorschau. Max, Lena, Toni und Nora stehen zur Wahl. Es gibt neun feste Jackenfarben, eine automatische Startfarbe, sechs Helme und fünf Brillenfarben. Die Pfeiltasten wechseln Kategorie und Auswahl. Mit A und D oder mit gedrückter linker Maustaste lässt sich die Figur drehen. C wechselt die Entfernung, Enter speichert und Esc verwirft die Vorschau. Die Einstellungen gelten pro lokalem Spielernamen. Die Fahrphysik bleibt gleich.

Das Spiel speichert vier Indizes je Name unter `%LOCALAPPDATA%\Gipfelsturm\Outfits`. Auch bei identischen Outfits hat jeder Fahrer eine eigene Startnummer.

## Spurrillen und Querwellen

Auf den zwölf Schiabfahrten und sieben Slalomstrecken beeinflusst der Schnee jeden Schi einzeln. Auf der glatten, glänzenden Linie gleitest du schneller. Die Seitenwände der Rillen drücken seitlich gegen die Kanten. Im aufgeschobenen Schnee daneben kostet ein weiter Schwung Tempo. Unter hoher Last rattert der Außenschi auf Eis, kann kurz wegrutschen und greift dann wieder. Die Stellen sind für dieselbe Strecke und Torsetzung reproduzierbar.

Bei **WELLE [E]** vor der Kuppe **E kurz antippen**. Die Knie ziehen ein, und die Schi laufen nach der Welle weniger weit nach vorne. Das hilft besonders beim Umkanten. Zu frühes Entlasten verringert kurz die Seitenführung. Halten wiederholt die Bewegung nicht. Lenken und Hocke bleiben möglich. **Shift** drückt weiterhin Sprünge oder schiebt im Slalom an. Die Rodel bleibt unverändert.

## Strecke und Fahrweise

Die [Daten der Streif](art/streif/DATEN.txt), die [Daten des Lauberhorns](art/wengen/DATEN.txt), die [Daten der Saslong](art/saslong/DATEN.txt), die [Daten der Stelvio](art/stelvio/DATEN.txt), die [Daten der Kandahar](art/kandahar/DATEN.txt), die [Daten der Corviglia](art/corviglia/DATEN.txt) sowie die [Daten der Nationale](art/nationale/DATEN.txt) liefern Höhen, Kurven und Querneigung. Das Spiel berechnet aus dem geglätteten Profil die Längsbeschleunigung und die in der Kurve nötige Seitenführung. Die simulierten Geschwindigkeiten beider Disziplinen orientieren sich an den Weltcup-Abfahrten.

In der Hocke (W) sinken Luftwiderstand und Seitenführung. Vor engen Kurven aufrichten, mit S anbremsen und früh mit A oder D einlenken. Kurz vor der Mausefalle, dem Seidlalmsprung, der Hausbergkante und dem Zielsprung erlaubt ein Druck auf Shift eine flachere Flugbahn. Die Tests in src/race.rs prüfen Geschwindigkeiten, Tastatursteuerung, Linienwahl und Sprungweite.

In Wengen vor dem Kernen-S anbremsen, zum Ausgang der Wasserstation beschleunigen und die Hocke durch den Hanneggschuss halten. Die vier Kanten liegen am Russisprung, Hundschopf, an der Minschkante und am Silberhornsprung.

In Gröden vor den Kamelbuckeln gerade ausrichten. Shift an der zweiten Kante verkürzt die Flugphase. Markierungen im Schnee stehen im Abstand von zehn Metern. Die eingeblendete Sprungweite ist die Differenz der Rennmeter zwischen Absprung und Landung. Die 17 Wellen der Ciaslat wirken direkt auf die Kufen. Vor der Nucia-Kurve rechtzeitig aufrichten und anbremsen.

In Bormio vor der eisigen Carcentina die Hocke lösen und früh umlegen. Vom Ciuk durch den Bogen nach San Pietro gerade an die Kante fahren. Mit Shift den Sprung drücken, um am Steilhang früher wieder beschleunigen zu können. Nach der langen Kurve auf den Richtungswechsel am Muro Finale vorbereiten. Der Zielsprung führt direkt ins beleuchtete Stadion.

In Garmisch die S-Kurve am Seele früh anfahren. Im Stegerwald wechseln die Tore schnell die Seite. Am Eishang die Rodel zum Seilbahnsprung gerade ausrichten und Shift drücken. Das Spiel zeigt anschließend die Flugweite. Nach dem weiß-blauen Portal zeigt die Anzeige das Gefälle unter der Rodel. Im Freien Fall beschleunigen und vor der Linkskurve zum Tauber-Schuss kurz anbremsen.

Beim Rodeln bleiben Bestzeiten und Geister pro Strecke und Wetterlage unter `%LOCALAPPDATA%\Gipfelsturm\Bestzeiten` getrennt. Der bisherige Streif-Ordner bleibt erhalten. Die Streckendaten werden beim Kompilieren eingebettet.

In St. Moritz direkt im Starthaus in die Hocke gehen. Der Free Fall beginnt mit 100 % Gefälle. Vor der Haarnadel aufrichten, die Rodel auf der Traverse für den Seesprung ausrichten und die Kante mit Shift drücken. Vor dem Doppel-S kurz bremsen, damit du das zweite Tor noch erreichst.

In Crans-Montana auf der Traverse Tempo mitnehmen. Die Kante bei Cry d’Er mit Shift drücken. Noch vor der Holzbrücke bei den Marmottes kurz bremsen. Bei L’Étoile die Kurve eng anfahren, damit du gerade auf den Saut des 4000 kommst.

In Beaver Creek die Hocke vor The Brink lösen und auf dem steilen Talon früh einlenken. Über den Golden Eagle Jump beide Kufen oder Schi parallel halten. Die letzte Kuppe vor dem Ziel ist länger, als sie aussieht.

In Kvitfjell vor dem Russisprung die Richtung festlegen. Mit Shift die Kante drücken und flacher springen. Schon in der Luft auf die Landung und das nächste Tor achten.

In Cortina zwischen den Felswänden des Tofana-Schuss mittig bleiben. Vor dem Richtungswechsel nach Duca d’Aosta kurz bremsen.

In Courchevel noch vor dem Saut des Jockeys durch den Bogen am Bouc Blanc lenken. Im Wald vor dem Mur de la Bux die Hocke lösen.

In Zauchensee im oberen Teil früh auf die Linie zum Hot Air achten. Die Kante mit Shift drücken und vor dem engen Schlussabschnitt bremsen.

## Starthaus, Publikum und Musik

**Hörposition wechseln** – drücke im Countdown oder im Rennen zweimal **C**, um von der Verfolgerkamera über die Nahansicht in den Helm zu wechseln. Ein weiterer Druck auf **C** bringt dich zurück. Beim Wechsel blendet der Ton in 160 Millisekunden über. Im Helm hörst du den Atem dichter am Ohr und den tieferen Wind an der Helmschale. Die Hocke nimmt dem Luftstrom die Schärfe. Die Umgebung klingt gedämpft, die Schläge kommen über die Bindung durch. Das funktioniert auf allen zwölf Schiabfahrten, allen sieben Slaloms und auf der Streif auch mit der Rodel.

Die Rennuhr gibt den Start frei. Beim Abstoß hörst du den Startstab und die Spitzen beider Stöcke. Der Druck auf jedem Schi bestimmt, wie laut seine Kante auf Eis rattert oder durch aufgeschobenen Schnee schneidet. Beim Abheben verstummt der Schneekontakt. Im Slalom kommt bei einem kräftigen Treffer nach dem Klack am Handschutz noch der Aufschlag der Stange im Schnee.

Im Starthaus gibt es eine einzelne, mittig ausgerichtete Startspur. Die Uhr steht am Pistenrand. Auf Schi schwenkt beim Losfahren der Startstab zur Seite. Auf der Rodel stößt du dich an zwei Griffen ab. Im Einzelrennen nutzen die KI-Fahrer dieselbe Spur und starten im Abstand von einer Sekunde. Für die Wertung zählt die persönliche Fahrzeit ab dem jeweiligen Startsignal.

Auf der **Streif** hörst du bei Schi und Rodel **„Herzschlag am Hahnenkamm“** in der zweiten Suno-Fassung. Der Countdown führt zum kräftigen Einsatz beim Startsignal. Die Musik folgt auch der Streckenvorschau.

Auf der **Lauberhorn-Abfahrt in Wengen** läuft automatisch **„Lauberhorn – Ruf ins Tal“** in der ersten Fassung, wenn das Spiel beim Start `assets/lauberhorn-ruf-ins-tal.mp3` laden kann. Der erste kräftige Takt fällt auf das Startsignal. Im Wengener Slalom bleibt Mix 2 aktiv.

Auf der **Saslong in Gröden** läuft **„Saslong – Alza la voce“** in der zweiten Fassung aus `assets/saslong-alza-la-voce.mp3`. Im Countdown ruft der Sänger, beim Startsignal antwortet die Tribüne.

Auf der **Stelvio in Bormio** läuft **„Stelvio – Trema la valle“** in der zweiten Fassung aus `assets/stelvio-trema-la-valle.mp3`. Der Ruf „Bormio!“ führt im Countdown zum Beat beim Startsignal.

Auf der **Kandahar in Garmisch** läuft **„Kandahar – Stahlkante“** in der Rennfassung Nr. 10 aus `assets/kandahar-stahlkante.mp3`. In der Streckenvorschau hörst du den Titel von Anfang an. Beim Startsignal setzt der volle Beat ein.

Auf der **Corviglia in St. Moritz** läuft **„Corviglia – Engadiner Sturm“** in der fünften Fassung aus `assets/corviglia-engadiner-sturm.mp3`. In der Streckenvorschau hörst du den Titel von Anfang an. Die Zuschauer jubeln hier ohne zusätzliche Kuhglocken.

Auf der **Nationale in Crans-Montana** läuft **„Nationale – Vent du Valais“** in der Walliser Fassung Nr. 4 aus `assets/nationale-vent-du-valais.mp3`. In der Streckenvorschau hörst du den Titel von Anfang an. Beim Startsignal setzt der kräftige Takt bei 18,8 Sekunden ein.

In **Beaver Creek** läuft **„Birds of Prey – Above the Divide“** in der fünften Fassung aus `assets/beaver-creek-above-the-divide.mp3`. In der Streckenvorschau hörst du das Intro. Beim Rennen fällt der erste kräftige Takt aufs Startsignal.

Auf der **Olympiabakken in Kvitfjell** läuft **„Kvitfjell – Fjellet kaller“** in der zweiten Fassung aus `assets/kvitfjell-fjellet-kaller.mp3`. In der Streckenvorschau hörst du das Intro. Der zweite kräftige Einsatz fällt auf Grün.

Auf der **Olympia delle Tofane in Cortina** läuft **„Cortina – Vola sulle Tofane“** in der zweiten Fassung aus `assets/cortina-vola-sulle-tofane.mp3`. In der Streckenvorschau hörst du das Intro. Bei Grün setzt der erste „Cortina!“-Ruf ein.

In **Courchevel** läuft auf der Abfahrt **L’Éclipse** die vierte Fassung von **„Les Tambours de l’Éclipse“** aus `assets/courchevel-les-tambours-de-leclipse.mp3`. In der Streckenvorschau hörst du die Fanfare von Anfang an. Der Chor setzt rund zwölf Sekunden nach dem Start ein.

Auf der **Kälberloch-Abfahrt in Zauchensee** läuft **„Zauchensee – Eisenwind“** in Fassung 26 aus `assets/zauchensee-eisenwind.mp3`. In der Streckenvorschau hörst du den Titel von Anfang an. Bei Grün setzt der kräftige Schlag nach der kurzen Pause ein.

Beim **Slalom am Ganslern in Kitzbühel** hörst du in beiden Läufen **„Ganslern – Kitz kocht“** über die Lautsprecher im Ziel. Die erste Fassung liegt im Originalmix in der optionalen Datei `assets/ganslern-kitz-kocht.mp3`. Die Abfahrt auf der Streif behält ihr eigenes Lied.

In **Schladming** hörst du die Stadionmusik schon beim Countdown. Sie wird auf dem Weg ins Tal lauter. Musik, Publikum und Sprecher sind im Ziel etwas leiser abgestimmt. Wenn das Spiel beim Start die optionale Datei `assets/wer-geht-heit-hoam.mp3` laden kann, wählt es dort automatisch **„Wer geht heit hoam? (Koana!)“** in der ersten Suno-Fassung. Fehlt eine der optionalen MP3-Dateien, läuft auf der jeweiligen Strecke „Gipfelsturm – Hundertvierzig“ in Mix 2.

Der Schladminger Stadionsprecher ruft ab dem unteren Streckenteil über die Zielanlage. Pro Fahrt hörst du bis zu vier der sechs Rufe. Die Lautstärke regelst du über die **Effekte**.

Mit **B** oder einem Klick auf den Titel im Hauptmenü wechselst du vom jeweiligen Streckenlied zu Mix 2 und Mix 1 von „Hundertvierzig“, dann zu „Musik aus“ und wieder zur automatischen Streckenmusik. Die manuelle Wahl bleibt beim Streckenwechsel erhalten. **M** schaltet den gesamten Ton stumm. Die Musik funktioniert offline und die Auswahl gilt nur auf deinem Rechner.

Auf den Abfahrten und im Slalom stehen einzelne Gruppen am Netz und im Ziel. Die Ränge antworten auf die Anfeuerungsrufe aus den Lautsprechern. Ortsnamen aus Schladming hörst du nur auf der Planai. In Stereo hörst du Rufe, Applaus und Kuhglocken aus der jeweiligen Richtung. Die Tonhöhe folgt der Geschwindigkeit, mit der sich der Fahrer der Gruppe nähert oder von ihr entfernt. Nach einer gültigen Zieleinfahrt gibt es fünf Sekunden Schlussjubel. Bei einem Sturz bleibt der aus. Zum Probehören mit **B** die Musik ausschalten.

## Entwicklung

Die fertigen Pakete liegen bei den [GitHub Releases](https://github.com/LeDaniii/Gipfelsturm/releases/latest). Alle Spielressourcen sind in die Programme eingebettet.

Zum Bauen brauchst du Rust ab 1.90. Auf Windows benötigst du zusätzlich die Visual Studio C++ Build Tools, das Windows SDK und die MSVC-Toolchain. Auf dem Mac brauchst du die Xcode Command Line Tools. Unter Ubuntu installiere vorher `build-essential pkg-config libasound2-dev libx11-dev libxkbcommon-x11-dev`.

```powershell
cargo build --release --locked
cargo run --release --locked
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
```

Der erste Build lädt die Pakete aus Cargo.lock. Die Konfiguration in .cargo/config.toml bindet die MSVC-Laufzeit statisch ein. Das fertige Programm liegt unter Windows in `target/release/gipfelsturm.exe` und auf Linux und macOS in `target/release/gipfelsturm`.

```powershell
cargo run --release --locked -- --smoke
cargo run --release --locked -- --smoke --dx12 --sparmodus
cargo run --release --locked -- --schi
cargo run --release --locked -- --schi --helmkamera
cargo run --release --locked -- --schi-bilder
cargo run --release --locked -- --bilder
cargo run --release --locked -- --benchmark
cargo run --release --locked -- --schi --benchmark-grafik
cargo run --release --locked -- --schi --benchmark --grafik=hoch
cargo run --release --locked -- --schladming --benchmark
cargo run --release --locked -- --schladming-bilder --folge
cargo run --release --locked -- --slalom-bilder
cargo run --release --locked -- --schladming --weltcup-bilder
cargo run --release --locked -- --wengen --strecken
cargo run --release --locked -- --wengen-bilder
cargo run --release --locked -- --wengen --benchmark
cargo run --release --locked -- --saslong --strecken
cargo run --release --locked -- --saslong-bilder
cargo run --release --locked -- --saslong --benchmark
cargo run --release --locked -- --bormio --strecken
cargo run --release --locked -- --bormio-bilder
cargo run --release --locked -- --bormio --benchmark
cargo run --release --locked -- --garmisch --strecken
cargo run --release --locked -- --ki
cargo run --release --locked -- --werkstatt
cargo run --release --locked -- --werkstatt-bilder
cargo run --release --locked -- --weltcup
cargo run --release --locked -- --weltcup-bilder
cargo run --release --locked -- --garmisch --wetter
cargo run --release --locked -- --garmisch --wetter-bilder
cargo run --release --locked -- --garmisch-bilder
cargo run --release --locked -- --stmoritz
cargo run --release --locked -- --schi --crans
cargo run --release --locked -- --schi --beaver
cargo run --release --locked -- --kvitfjell
cargo run --release --locked -- --cortina
cargo run --release --locked -- --courchevel
cargo run --release --locked -- --zauchensee
cargo run --release --locked -- --stmoritz-bilder
cargo run --release --locked -- --schi --crans-bilder
cargo run --release --locked -- --garmisch --benchmark
```

Mit `--grafik=auto`, `--grafik=niedrig`, `--grafik=mittel`, `--grafik=hoch` oder `--grafik=ultra` lässt sich für einen Start eine Stufe vorgeben. `--sparmodus` wählt Niedrig. Erst wenn du selbst eine Stufe im Menü wählst, ändert sich die gespeicherte Einstellung. `--benchmark-grafik` testet alle vier Stufen nacheinander auf der aktiven Grafikkarte. Mit `--bilder` speichert der Test vor jeder Messung je ein Bild von Menü und Fahrt in `captures`.

Ohne weitere Optionen startet das Spiel mit der Streif. `--wengen` wählt das Lauberhorn vor, `--saslong` die Saslong, `--bormio` die Stelvio, `--garmisch` die Kandahar, `--stmoritz` die Corviglia und `--crans` die Nationale. Für die fünf weiteren Abfahrten gibt es `--beaver`, `--kvitfjell`, `--cortina`, `--courchevel` und `--zauchensee`. Jeweils `-bilder` an die Option anhängen, um die Streckenansichten mit einem KI-Rennen zu rendern. `--strecken` öffnet die Streckenauswahl. `--ki` öffnet die KI-Auswahl und `--werkstatt` die Rodelwerkstatt. `--werkstatt-bilder` rendert die Rodeln, ein volles KI-Feld und die Phasen eines Sturzes. `--weltcup` öffnet den KI-Weltcup. `--weltcup-bilder` simuliert eine lokale Saison mit KI-Gegnern und speichert die Ansichten einschließlich der Siegerehrung in `captures`. `--wetter` öffnet die Vorbereitung. `--wetter-bilder` rendert die acht Bedingungen, die dynamischen Übergänge und ein KI-Rennen auf Eis. `cargo test --release weather -- --nocapture` protokolliert die Fahrten auf allen 96 Kombinationen. Der Fenstertest startet verdeckt, wechselt die Strecke, startet ein Rennen, pausiert, kehrt zum Menü zurück und endet selbstständig. Der Bildtest speichert GPU-Aufnahmen in captures und simuliert den Einzelstart und ein KI-Rennen. Der Benchmark rendert nach 15 Aufwärmbildern 300 Bilder einer Solofahrt mit 1.920 × 1.080 Pixeln ohne Fenster und ohne VSync. Mit `--helmkamera` misst der Benchmark aus der Fahrerperspektive. Die Messung umfasst Szene, Modellanimation und HUD. Alle drei Modi arbeiten ohne die persönliche Rangliste.

## Aufbau

| Datei | Aufgabe |
| --- | --- |
| src/main.rs, src/game.rs, src/game/screens.rs | Fenster, Eingaben, Spielzustände und Anzeigen |
| src/course.rs, src/game/courses.rs | Verzeichnis der Abfahrten, Streckendaten und Auswahl |
| src/wengen.rs | Hundschopf, Bahnbrücke und Zug |
| src/saslong.rs | Kamelbuckel-Tor, animierte Tribünen und Zielort Ruacia |
| src/stelvio.rs | Flutlicht, San-Pietro-Bogen, Tribünen und Altstadt von Bormio |
| src/kandahar.rs | Kreuzeckbahn, Dorf, Freier Fall und Zielstadion |
| src/corviglia.rs | St. Moritzersee, Ort, Schweizer Fahnen, Portale und Heißluftballons |
| src/nationale.rs | Crans-Montana, Nationale Express, Portale, Holzbrücke und Zieltribünen |
| src/tour.rs | Gemeinsames Höhenraster, Torfolge, Kurven, Banden, Fahnen und Portale der fünf neuen Orte |
| src/beaver.rs, src/kvitfjell.rs, src/cortina.rs, src/eclipse.rs, src/zauchensee.rs | Profile und lokale Bauwerke |
| src/streif.rs | Höhenraster, Streckenverlauf und Geländeneigung |
| src/view/streif_camera.rs, src/geometry/hahnenkamm.rs, src/kitzbuehel.rs | Kamerabewegung auf den Schiabfahrten sowie Pistensicherung und Talansicht auf der Streif |
| src/race.rs | Physik in festen 1/120-Sekunden-Schritten, Tore und Testfahrer |
| src/session.rs | Lokales KI-Rennen, Startreihenfolge, Zeitmessung und Ergebnisse |
| src/look.rs, src/game/wardrobe.rs | Outfit-Daten, lokale Speicherung und 3D-Auswahl |
| src/bots.rs, src/kit.rs, src/game/extras.rs | Fahrstil der KI, Ausrüstung, Werkstatt und Gegnerauswahl |
| src/cup.rs, src/game/worldcup.rs | Rennkalender, Punkte, Saisonstand, Weltcup-Menüs und KI-Saisontest |
| src/weather.rs, src/game/garage.rs | Wetterverlauf, Presets, Abstimmung und lokale Fahrerprofile |
| src/sport.rs, src/rodel/fahrer/schi.rs | Disziplin, Haltung, Schi, Stöcke und Bindungen |
| src/records.rs | Lokale Bestzeiten und interpolierte Geister |
| src/geometry.rs, src/huette.rs, src/baeume.rs, src/alpen.rs | Gelände, Wald, Hütten, Felsen und Seilbahn |
| src/rodel.rs, src/rodel/fahrer.rs, src/view.rs | Holzrodel, Gelenke, Kameras, Kufen und Partikel |
| src/gpu.rs, src/ui.rs und *.wgsl | wgpu, Schattenkarten, Text, Schnee und Beleuchtung |
| src/start.rs | Einzelstart, seitliche Uhr, Startstab, Rodelgriffe und Kameraführung |
| src/audio.rs, src/audio/music.rs, src/audio/mp3.rs | CPAL-Mischer, Fahrgeräusche, Musik und MP3-Dekodierung mit Symphonia |
| src/audio/perspective.rs, src/audio/sample.rs | Hörposition, Wind und Abspielen der eingebetteten Aufnahmen |
| src/audio/ski.rs, src/audio/foley.rs, src/audio/pole.rs | Schikontakt, Atmung, Ausrüstung und Kippstangen |
| src/audience.rs, src/audio/crowd.rs, src/audio/announcer.rs, src/audio/stadium.rs | Standorte der Fans, räumliche Wiedergabe und Jubel im Ziel |
| art/ | Blender-Szenen, Skripte und Referenzbilder für die 3D-Modelle |

## Eine weitere Abfahrt ergänzen

1. Geländeraster und Verlauf mit Quellen im Ordner `art` hinterlegen. Die Koordinaten und die Zuordnung der Rennmeter in `src/streif.rs` ergänzen.
2. In `src/course.rs` eine neue fortlaufende ID an `Track` und `ALL` anhängen. Bestehende IDs für ältere Spielstände beibehalten. In `Track::info()` die neue `CourseInfo` mit Höhe, Splits, Abschnitten, Sprüngen und Kamerapositionen hinterlegen.
3. Tore und Fahrverhalten in `src/race.rs` festlegen. Landschaft und Landmarken in `src/geometry.rs`, Zuschauergruppen in `src/audience.rs`, Schilder in `src/ui.rs` und `src/start.rs`, Flagge in `src/game/courses.rs` ergänzen.
4. Eine eigene Streckenkennung für Geister in `src/records.rs` vergeben, Saisonformat prüfen und das Windows-Paket mit den neuen Daten und Quellen aktualisieren. Testfahrer, KI-Rennen, Streckenwechsel und Ansichten prüfen.

## Grafik und Modelle

Die Spiellogik, die Audiowiedergabe, die Animation und die Ansteuerung der GPU sind in Rust geschrieben. Auf der GPU laufen WGSL-Shader. Alle fertigen Modelle und Texturen aus assets sind in der EXE enthalten. Für Cargo-Build und Spiel werden weder Blender noch Unreal Engine benötigt.

- Für den Schistart liegen 17 manuell erfasste Schlüsselposen in `art/fahrer/schistart.csv`. Die zweite Spalte ist die Spielzeit relativ zum Startsignal. `src/rodel/fahrer/motion.rs` berechnet daraus relative Bewegungen. Die Gelenkwinkel und die Stockführung entstehen zur Laufzeit. `cargo run --release -- --schi-technik` rendert Start, Seitenansicht, Hocke und eine enge Torfahrt in Viertelgeschwindigkeit als Bildfolge mit 30 Bildern pro Sekunde nach `captures/Technik`. Die Datei `Fahrton.pcm` enthält den zugehörigen Stereoton mit 48 kHz und 16 Bit je Kanal (Little Endian).
- Die vier Figuren haben jeweils zwei Detailstufen. Zöpfe und Pferdeschwanz reagieren auf Bewegung. Blender berechnet die Umgebungsverdeckung für die Kleidung vor. Das Spiel verformt das Modell für Lenkung, Hocke und Bremsen. Die eigene Rodel und bis zu drei nahe Konkurrenten nutzen die hohe Detailstufe. Auf Mittel bleibt diese dem eigenen Fahrer vorbehalten. Auf Niedrig nutzt auch der eigene Fahrer in der weiten Verfolgerkamera das einfachere Modell. In der Helmkamera bleibt das sichtbare Modell vollständig detailliert. Der verdeckte Oberkörper wirft einen vereinfachten Schatten.
- Der nahe Wald besteht aus räumlich ausgerichteten Zweigen. Weiter entfernte Bäume verwenden in Blender gerenderte Baumkronen. Auf der Streif ergänzen die [Höhendaten rund um den Ganslern](art/ganslern/DATEN.txt) das Hahnenkamm-Gelände. Häuser und Kirchtürme im Tal sind eine Spielkulisse. Dahinter liegt das Fotopanorama von Hintertux. Wengen, Gröden und Bormio verwenden 3D-Panoramen aus den Höhendaten von swisstopo, der Provinz Bozen und dem italienischen HR-DTM-5m. Auf der Stelvio beleuchten 93 Masten die Strecke. Der Shader berücksichtigt jeweils bis zu zwölf nahe Lichtquellen.
- Die Kandahar verwendet ein 1-m-Geländemodell am Kreuzjoch und ein aus dem DGM5 der Bayerischen Vermessungsverwaltung berechnetes Panorama. Die Lage der Häuser im Tal und die Trasse der animierten Kreuzeckbahn folgen OpenStreetMap. Der Schneefall ändert sich entlang der Strecke.
- Die Corviglia führt vom Free Fall nach Salastrains. Das 2-m-Höhenmodell und das Panorama des Engadins stammen von swisstopo. Die Rennlinie verbindet mehrere Pistenabschnitte aus OpenStreetMap. Tore, Sprünge und Kurven sind für die Rodel angepasst.
- Die Nationale führt von Bella Lui ins Ziel bei Les Barzettes. Das Wallis und die gegenüberliegenden Alpengipfel verwenden swissALTI3D und DHM25 von swisstopo. Die Streckenlinie, 1.242 Gebäude und die Achse des Sessellifts beruhen auf OpenStreetMap. Die vier Sprünge, Bremspunkte und Tore sind für Schi und Rodel gesetzt.
- Die fünf weiteren Orte verwenden lokale Koordinaten und je zwei Höhenraster. Die bearbeiteten Daten samt Quellen, Lizenzen und den Abweichungen zwischen Pistenlinie und Rennkurs sind für [Beaver Creek](art/beaver/DATEN.txt), [Kvitfjell](art/kvitfjell/DATEN.txt), [Cortina](art/cortina/DATEN.txt), [Courchevel](art/eclipse/DATEN.txt) und [Zauchensee](art/zauchensee/DATEN.txt) dokumentiert.
- Die Szene verwendet je nach Grafikstufe eine oder zwei Schattenkarten, spiegelnde Visier- und Glasflächen, beleuchteten Pulverschnee und ein 16-Bit-Gleitkomma-Zwischenbild pro Farbkanal. Das HUD folgt nach der optischen Nachbearbeitung. Niedrig lädt nur das vereinfachte Streckenmodell, kleinere Landschaftstexturen und eine Schattenkarte für den Nahbereich. Pistenmarkierungen und Tore behalten ihre Positionen.

### Rennschnee und Geländelicht

Die fertigen Karten in `assets` sind im Spiel eingebettet. Blender 5.3.1 und Unreal Engine 5.9 werden nur zum Neuberechnen gebraucht. Die folgenden Befehle laufen unter Linux im Projektverzeichnis und überschreiben die erzeugten Dateien.

- [piste.py](art/piste/piste.py) erzeugt das vier mal vier Meter große Relief in [piste.blend](art/piste/piste.blend) und die kachelbare Datenkarte `assets/piste.png` mit 2048 × 2048 Pixeln. R und G beschreiben die Normalen quer und längs zur Piste, B die lokale Abschattung und A die Rauheit. Alle Kanäle sind linear. Mit `-- --probe` am Ende des Blender-Befehls lässt sich die gespeicherte Szene erneut öffnen und rendern.
- `--lichtmodell` exportiert das Höhenprofil, die Böschungen, vereinfachte Baumkronen und Messpunkte nach `art/alpinlicht/Intermediate/Input`. [licht.py](art/alpinlicht/licht.py) nutzt Geometry Script in einem eigenständigen Unreal-Projekt. Die Sicht zum Himmel wird aus 18 Richtungen geschätzt. Drei weitere Strahlen messen die Sicht zur Sonne für die Originalbeleuchtung und zwei Wetterlagen. Die Lichtkarte `assets/alpinlicht.png` enthält pro Strecke 33 Spalten und eine Zeile je zwei Rennmeter. Bei Änderungen am Verlauf, am Wald oder am Sonnenstand den Export und die Berechnung wiederholen.
- Im Rennen kombiniert der Shader die Karte mit den beiden Echtzeit-Schattenkarten. Der Schnee folgt der Querneigung. Auf der Streif zeichnen zusätzliche Fichten, Felsrippen und Dunst die Entfernung ins Tal nach. Der Rennkorridor ist vom zusätzlichen Felsrelief ausgenommen. Der Schifahrer trägt in der Helmansicht genähte Handschuhe und abgerundete Stockgriffe.

```bash
blender -b -t 3 -noaudio --factory-startup --python-exit-code 1 --python art/piste/piste.py
cargo run --release --locked -- --lichtmodell
# UnrealEditor-Cmd liegt im Ordner Engine/Binaries/Linux der Unreal-Installation.
UnrealEditor-Cmd "$PWD/art/alpinlicht/Alpinlicht.uproject" \
  -run=pythonscript -script="$PWD/art/alpinlicht/licht.py" \
  -nullrhi -unattended -NoSound -NoSplash -NoP4 -NoShaderCompile -NoPythonPipInstall
cargo build --release --locked
```

### Modelle erneut erzeugen

Die folgenden Befehle überschreiben die jeweiligen generierten Blender-Szenen und Spielmodelle. Vor eigenen Modelländerungen eine Kopie anlegen. Die Skripte laufen ausschließlich in Blender. Getestet mit Blender 5.3.1 unter Windows.

```powershell
$blender = 'C:\Program Files\Blender Foundation\Blender 5.3\blender.exe'
& $blender --background --factory-startup --python-exit-code 1 --python art\fahrer\build.py -- --preview
foreach ($figur in 'lena','toni','nora') {
    & $blender --background --factory-startup --python-exit-code 1 --python art\fahrer\build.py -- --racer $figur
}
& $blender --background --factory-startup --python-exit-code 1 --python art\huette\huette.py
& $blender --background --factory-startup --python-exit-code 1 --python art\huette\starthaus.py
& $blender --background --factory-startup --python-exit-code 1 --python art\wald\fichten.py
& $blender --background --factory-startup --python-exit-code 1 --python art\alpen\gebirge.py
cargo build --release --locked
```

[Anleitung zum Bearbeiten des Fahrers](art/fahrer/README.md)

Die editierbaren Szenen liegen in [Alpin.blend](art/fahrer/Alpin.blend), [Lena.blend](art/fahrer/Lena.blend), [Toni.blend](art/fahrer/Toni.blend), [Nora.blend](art/fahrer/Nora.blend), [Starthaus.blend](art/huette/Starthaus.blend), [Fichtenalm.blend](art/huette/Fichtenalm.blend), [Sonnenkogel.blend](art/huette/Sonnenkogel.blend), [Alpenwald.blend](art/wald/Alpenwald.blend) und [Gebirge.blend](art/alpen/Gebirge.blend).
