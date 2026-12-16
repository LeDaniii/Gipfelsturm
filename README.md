# Gipfelsturm

Ein natives 3D-Wintersportspiel mit Holzrodel, Schiabfahrt, Slalom, Biathlon, Skispringen und Skifliegen für Windows x64.

**[Gipfelsturm.exe für Windows herunterladen](https://github.com/LeDaniii/Gipfelsturm/raw/refs/heads/main/Gipfelsturm-Windows/Gipfelsturm.exe)** · ca. 152 MB

Die EXE enthält alle Spielressourcen. Einfach herunterladen und starten. Für eine LAN-Partie sollten alle dieselbe Version verwenden. Zum Weitergeben das Windows-Paket mit den Lizenzhinweisen verwenden.

[Kurzanleitung und LAN-Einrichtung](SPIELEN.txt) · [Bildnachweise und Recherche](QUELLEN.txt) · [Rust-Lizenzen](LIZENZEN-RUST.txt)

## Skispringen und Skifliegen

Im Hauptmenü **5** drücken. **1** wählt den Bergisel in Innsbruck (K 120, HS 128), **2** den Kulm in Bad Mitterndorf (K 200, HS 235). Direktstart mit `--bergisel` oder `--kulm`. Die Profile und Stadien sind frei nach den realen Schanzen modelliert. Quellen und Referenzvideos stehen in [QUELLEN.txt](QUELLEN.txt).

**Enter** startet zwei Durchgänge gegen fünf KI-Springer. **W** im Anlauf halten, **Leertaste** am grünen Balken kurz vor dem Tisch antippen. Im V-Stil mit **A / D** in kleinen Schritten die Balance halten. Kurz vor dem Aufsetzen nochmals **Leertaste** im grünen Bereich für den Telemark drücken. **C** schaltet die Seitenkamera für Flug und Auslauf um. **Esc** pausiert im Einzelspiel, **R** wiederholt den aktuellen Sprung. Nach dem ersten Durchgang startet **Enter** das Finale, danach die Revanche.

Zur Weite entlang des Hangs kommen Haltungspunkte und eine Windkorrektur. Ein Sturz zählt null Punkte im betreffenden Durchgang. Persönliche Bestweiten werden je Name und Schanze in `%LOCALAPPDATA%\Gipfelsturm\Springen` gespeichert.

**H** eröffnet eine LAN-Partie für zwei bis acht Spieler, **J** sucht offene Partien oder nimmt die IPv4-Adresse des Hosts entgegen. Der Host startet jeden Durchgang mit **Enter**. Alle springen parallel bei gleicher Windfolge. Jeder Rechner berechnet den eigenen Sprung, die gemeinsame Tabelle zeigt die gemeldeten Ergebnisse. Nur in einem vertrauenswürdigen LAN verwenden. Der Host braucht UDP 42738. Im LAN gibt es weder Pause noch Neustart einzelner Sprünge.

`--sprung-bilder` spielt beide Schanzen ohne Profilspeicherung durch und erzeugt Ansichten in `captures/Springen`.

## Biathlon in Hochfilzen

Im Hauptmenü **4** drücken oder mit `Gipfelsturm.exe --biathlon` direkt nach Hochfilzen wechseln. **Enter** startet den Massenstart. Mit **← / →** wählst du null bis sieben KI-Gegner und mit **K** ihre Stärke. Für ein LAN-Rennen mit zwei bis acht Personen erstellt einer mit **H** die Lobby. Die anderen treten mit **J** über die Spielsuche oder die IPv4-Adresse bei. Der Host startet mit **Enter**.

Die frei modellierte Kurzstrecke führt dreimal über je 700 m durch das Stadion, den Wald und die gewölbte Unterführung. Die Figur folgt der Loipe. **A** und **D** abwechselnd im Halbsekundentakt drücken, **W** für Stockschübe halten und mit **Shift** sprinten. Bergab erholst du dich mit **S** in der Hocke.

In den ersten beiden Runden führt die türkisfarbene Spur rechts zum **Schießstand**. Die Figur gleitet auf die Matte mit deiner Startnummer. Beim ersten Stopp geht sie in die liegende Pose, beim zweiten bleibt sie stehen. **C** wechselt zwischen der Sicht auf die Tafel und der seitlichen Nahaufnahme. Die dritte Runde führt direkt ins Ziel.

Drücke für jede der fünf Scheiben einmal die **Leertaste**, sobald der weiße Ring im grünen Bereich liegt. Hoher Puls macht das Zeitfenster kleiner. Die sechs Sekunden für den ersten Versuch beginnen erst nach der Animation. Jeder Fehler und jede abgelaufene Scheibe kostet eine Strafrunde von 80 m. Die Ausfahrt führt automatisch zur Strafrunde oder zurück auf die Loipe.

Für den neuen Stadionkurs brauchen alle Teilnehmer dieselbe Version (Biathlon-Protokoll 2). Die Zeiten sind mit der ersten Version ohne Einfahrt nicht vergleichbar. Die bisherigen Rekorde bleiben erhalten und neue Bestzeiten liegen je Name unter `%LOCALAPPDATA%\Gipfelsturm\Biathlon\Stadion`.

[Strecke und Vorbilder](art/hochfilzen/DATEN.txt) · `--biathlon-bilder` erzeugt Spielansichten in `captures/Biathlon`. `--biathlon --benchmark` prüft die Grafik mit acht Läufern.

## Sieben Slaloms und der Slalom-Weltcup

Mit **L** im Hauptmenü zum Slalom wechseln. Ein weiteres **L** oder **T** öffnet die sieben Hänge. Mit den Pfeiltasten auswählen und mit **Enter** bestätigen. **Enter** im Hauptmenü startet das Zeitfahren, **K** öffnet die KI-Auswahl. Für ein einzelnes LAN-Rennen zuerst den Hang wählen und dann eine Lobby erstellen. Ein Klick auf **Schi** oder **Rodel** führt zur vorherigen Abfahrt zurück.

| Slalom und Geländedaten | Länge | Tore | Direktwahl |
| --- | ---: | ---: | --- |
| [Schladming · Planai](art/schladming/DATEN.txt) | 596 m | 65 | `--schladming` |
| [Kitzbühel · Ganslern](art/ganslern/DATEN.txt) | 590 m | 59 | `--ganslern` |
| [Madonna di Campiglio · Canalone Miramonti](art/campiglio/DATEN.txt) | 470 m | 50 | `--campiglio` |
| [Levi · Levi Black](art/levi/DATEN.txt) | 652 m | 69 | `--levi` |
| [Adelboden · Chuenisbärgli](art/adelboden/DATEN.txt) | 622 m | 62 | `--adelboden` |
| [Wengen · Lauberhorn Slalom](art/wengen_slalom/DATEN.txt) | 644 m | 64 | `--wengen-slalom` |
| [Flachau · Hermann-Maier-Weltcupstrecke](art/flachau/DATEN.txt) | 637 m | 65 | `--flachau` |

**W** öffnet im Slalom den Büro-Weltcup, **K** und dann **W** den KI-Weltcup. Die Saison führt von Schladming bis Flachau. Auf jedem Hang erwarten dich zwei unterschiedliche Torsetzungen. Im ersten Lauf startet ihr gemeinsam, im zweiten mit einer Sekunde Abstand in umgekehrter Reihenfolge der gültigen Zeiten. Die schnellste Person startet zuletzt. Die Uhr läuft erst ab dem eigenen Startsignal. Beide Zeiten samt Strafen zählen. Nach einem Ausfall in Lauf eins geht es für dich am nächsten Ort weiter.

Die **goldene Spur** führt auf allen sieben Hängen durch die nächsten Tore. Die zwei goldmarkierten Stangen gehören zum aktuellen Tor. **H** wechselt zwischen dieser Einsteigeransicht und der Minikarte mit Richtungspfeilen. Die Anzeige lässt sich auch im LAN für jeden Fahrer einzeln umschalten. Sie verändert weder Lenkung noch Zeitwertung.

Nach einer langsamen Kurve auf der Geraden **Shift halten**. Unter 25 km/h unterstützen beide Stöcke jeden Schlittschuhschritt. Darüber schiebst du mit den Beinen an, bis die Wirkung bei 40 km/h ausläuft. Mit gedrücktem **W** wechselst du dabei zurück in die Slalomhocke. Lenken und Bremsen unterbrechen den Schub. Der Start bleibt automatisch.

Auf der Planai folgen auf 596 m mit 214 Höhenmetern 65 Tore und 63 Richtungswechsel. Mit **A** und **D** kurz umkanten, **W** auf offenen Passagen für die Slalomhocke halten und bei Bedarf mit **S** bremsen. Vor engen Torfolgen **W** lösen. Fährst du eng an der Drehstange vorbei, schneidet der Oberkörper nach innen und die Außenhand räumt die Stange automatisch weg. Sobald beide Schispitzen innen durch sind, kannst du querstellen. Ein Torfehler kostet zwei Sekunden. Das Zeitfahren hat je Hang eigene Bestzeiten und Geister.

Höhenraster und kartierte Pisten bilden die Grundlage für die Hangprofile. Start, Ziel, Fahrwege und Rennlängen sind für das Spiel aufeinander abgestimmt. Die Quellen und Abweichungen sind pro Hang dokumentiert. `src/slalom.rs` enthält beide Torsetzungen je Ort und die KI-Linie.

## Schi und Rodel

**C** wechselt im Rennen zwischen Verfolgerkamera und Nahansicht. Mit dem Tempo wird das Sichtfeld weiter und die Kamera senkt sich. Die Bewegungsunschärfe an den Bildrändern folgt der Fahrtrichtung und der Entfernung zur Kamera. Der Fahrtwind reagiert bis 162 km/h auf die Geschwindigkeit. Die Schikanten werfen Schnee an ihren tatsächlichen Kontaktpunkten auf. Die Effekte verändern weder die Fahrphysik noch die Zeiten.

Im Hauptmenü **S** drücken oder oben auf **Schi** bzw. **Rodel** klicken. Beim Doppelklick startet das Spiel mit Rodel, mit `Gipfelsturm.exe --schi` direkt im Schimodus. Alle zwölf Abfahrten, Wetterlagen, Outfits, das Zeitfahren, KI-Rennen und beide Weltcups stehen in beiden Disziplinen zur Verfügung. Im LAN wählt der Host die Disziplin vor dem Erstellen der Lobby. Gäste übernehmen sie beim Beitritt und kehren danach zur eigenen Auswahl zurück.

Auf Schi stößt du dich bei Grün automatisch mit beiden Stöcken ab. Zwei kurze Schübe und Schlittschuhschritte folgen. Du kannst **W** schon beim Start halten. Die Figur geht nach dem Antauchen in die Hocke.

Jede Schispitze zählt beim ersten Überqueren der Torlinie zwischen den Innenstangen. Auch wenn die Spitzen zeitversetzt durchfahren, bleibt der erste Durchtritt jeder Spitze gültig. Späteres Drehen oder Bremsen ändert die Wertung nicht. Mit dem Körper darfst du die Stange ohne Tempoverlust umlegen. Berührt ein Schi die Stange, kann dich das abbremsen. Geht mindestens eine Spitze außen vorbei, kostet das einmalig zwei Sekunden. Die Meldung zeigt die Nummer des verpassten Tors. Für Rodel gilt wie bisher die Mitte der Rodel. Im LAN sollten alle dieselbe Spielversion verwenden.

Mit **W** in die Abfahrtshocke gehen und mit **A/D** aufkanten. Vor engen Toren aufrichten und mit **S** kurz querstellen. **Shift** kurz vor der Kante verkürzt die Flugphase. Zur Landung die Schi wieder in Fahrtrichtung stellen. Beim Sturz lösen sich Schi und Stöcke, der Lauf endet sofort.

**R** öffnet die Schiwerkstatt. Zur Auswahl stehen Allround (184 cm), Super-G (198 cm) und Abfahrt (218 cm). Universal eignet sich für wechselnde Bedingungen, Rennschliff für Eis und Neuschnee für weichen Schnee. Mit **P** die Feinabstimmung wählen. Schi haben eigene Spielstände unter `%LOCALAPPDATA%\Gipfelsturm` in den Ordnern `Schi`, `Bestzeiten-Schi` und `Weltcup-Schi`. Die bisherigen Rodeldaten bleiben erhalten. Die Outfits werden gemeinsam genutzt.

## Spiel

**T** öffnet die Streckenauswahl mit Höhenprofil und bewegter 3D-Vorschau. Mit **↑/↓** durch die Strecken blättern, mit **←/→** die Spalte wechseln oder direkt anklicken. Mit **Enter** übernehmen und mit **Esc** abbrechen. Die Auswahl gilt für das Zeitfahren und neu erstellte LAN-Rennen. In der Lobby kann der Host die Strecke mit T wechseln. Gäste übernehmen die bestätigte Strecke automatisch.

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

Alle zwölf Abfahrten haben vier präparierte Absprungkanten. Die Platzierung im Ziel ergibt sich aus der Fahrzeit plus zwei Sekunden pro verpasstem Tor. Die Live-Reihenfolge vor dem Ziel richtet sich nach dem Streckenfortschritt. Das Feld fährt ohne gegenseitige Kollisionen.

- **LAN** für zwei bis acht Spieler mit automatischer Suche, direkter IPv4-Eingabe, gemeinsamem Start, Live-Positionen und Revanche. Ein Mitspieler übernimmt die Simulation. Der Host empfängt bei Biathlon auf UDP 42737 und bei den alpinen Rennen auf UDP 42736. Es gibt keine Benutzerkonten, Authentifizierung oder Verschlüsselung.
- **Zeitfahren** mit lokaler Top 8, persönlichem Geist und Vergleich an den Zwischenzeiten. Für eine Runde am selben Rechner im Menü mit N den Namen wechseln.

## KI-Rennen und Werkstatt

- **K** öffnet die Auswahl für ein bis sieben KI-Gegner. Einsteiger, Sport und Profi unterscheiden sich bei Linienwahl, Reaktionszeit, Bremsreserve und Hocke. Alle fahren mit der regulären Physik. **Enter** wählt ein Einzelrennen, **W** den KI-Weltcup. In der Lobby startet **Enter** ohne Vorbereitungstimer. Im Ziel spult **Enter** die restlichen KI-Fahrten vor.
- Der lokale KI-Weltcup speichert Teilnehmerzahl, Schwierigkeit und Wertung in einer eigenen `*.ki.cup` je Fahrer. Für eine andere Stufe oder Teilnehmerzahl unter **K** neu wählen, **W** drücken und eine neue Saison beginnen. Für die separate LAN-Saison direkt im Hauptmenü **W** wählen. Die KI fährt nur im lokalen Modus.
- **R** öffnet im Menü, in der Lobby und beim Abstimmen die Werkstatt. Bei den Rodeln gilt Folgendes. Klassik lenkt direkt, die Tourenrodel stabilisiert Landungen und die Rennrodel gleitet schneller. Universal, Eiskante und Pulver verändern Haftung und Widerstand. **A/D** oder die Maus drehen das Modell. **E** empfiehlt zum Wetter passende Ausrüstung, **Enter** montiert sie und **Esc** verwirft den Entwurf. Die Rodelauswahl liegt je Fahrer unter `Rodel\<Profil>\Werkstatt.cfg`. Die 100 Abstimmungspunkte unter **P** bleiben unabhängig davon.
- Bei harten seitlichen Einschlägen oder schiefen Landungen können sich Rodel und Fahrer überschlagen und getrennt weiterrutschen. Ein Sturz beendet den Lauf sofort als **DNF**. Die Uhr stoppt beim Einschlag. Der Fahrer rollt über die Schulter ab und bleibt liegen. Ein Rutschen über die Ziellinie bringt keine Zeit. Im Zeitfahren gibt es keinen neuen Geist oder Rekord. **R** startet einen neuen Versuch. Im KI-Rennen simuliert das Spiel die restlichen Fahrten nach dem Sturz bis zum Ergebnis. Im LAN fahren die anderen weiter. Im Slalom-Weltcup kostet ein Ausfall die Punkte für diesen Ort. In der Abfahrt genügt ein gültiger Lauf.

## Büro-Weltcup

Mit **N** wählt jeder einen eindeutigen Fahrernamen. Der Host wählt mit **W** den Büro-Weltcup, sieht den Wetterkalender und erstellt die Lobby. Die Kollegen wählen **Beitreten** und suchen den Eintrag mit „Cup“. Die normale LAN-Lobby bleibt für Einzelrennen verfügbar.

Der Kalender umfasst zwölf Abfahrten oder sieben Slalomorte. Die sieben Wettervarianten werden gemischt und der Reihe nach gezogen. Sobald alle sieben vergeben sind, wird ohne direkte Wiederholung neu gemischt. Für beide Läufe eines Ortes gilt dasselbe Wetter. Vor jedem Lauf startet der Host die 60 Sekunden für die Abstimmung. Mit **P** einstellen und **Enter** bestätigen. Der Host kann früher starten, wenn alle fertig sind. Nach Ablauf fährt jeder mit der letzten bestätigten Einstellung. Mit **G** zwischen der Gesamtwertung und dem Startfeld oder den Laufzeiten wechseln.

In der Abfahrt zählt die bessere Zeit pro Ort. Im Slalom zählt die Summe beider gültigen Läufe. Torstrafen fließen in beide Wertungen ein. Gewertet wird auf Hundertstel. Die Punktefolge ist **100 / 80 / 60 / 50 / 45 / 40 / 36 / 32**. Zeitgleiche teilen sich den Rang und erhalten dieselben Punkte. Bei Punktegleichstand zählen Siege, dann zweite Plätze und die weiteren Platzierungen. Nach dem Finale zeigt das Spiel die drei Bestplatzierten mit ihren eigenen Figuren und ihrer Ausrüstung.

Ältere Abfahrtsspielstände mit fünf, sechs oder sieben Rennen behalten Zeiten, Teilnehmer und Wetter. Das Spiel ergänzt nur fehlende Stationen. Das gilt auch für abgeschlossene Saisons.

Die Rodelsaison liegt unter `%LOCALAPPDATA%\Gipfelsturm\Weltcup` beim Host. Daneben liegen die Schiabfahrt unter `Weltcup-Schi` und der Slalom unter `Weltcup-Slalom`. Der Spielstand enthält Wetterplan, abgeschlossene Läufe, Namen, Outfits und Zeiten. Das Spiel speichert beim Erstellen und nach jedem vollständig abgeschlossenen Lauf. Eine unterbrochene Fahrt beginnt erneut. Für die Fortsetzung braucht ihr denselben Host-PC, dasselbe Windows-Konto und dieselben Fahrernamen. Der Host öffnet **W → Fortsetzen**, die anderen treten wieder bei. Die Saison hat acht Plätze, die unabhängig von der aktuellen Startnummer über den Namen zugeordnet werden. Die Namen sind im LAN nicht authentifiziert. Ein Wechsel zu einer neuen Saison archiviert die vorherige nach Bestätigung als Datei.

## Wetter und Abstimmung

**P** öffnet die Vorbereitung im Hauptmenü oder in der Lobby. Für jede Abfahrt gibt es Original, Sonnig, Vereist, Schneefall, Nebel, Tiefschnee, Flutlicht und Dynamisch. **Z** lost einmal eine neue Wetterlage aus. **Enter** übernimmt die Auswahl, **Esc** bricht ab. Das Spiel startet mit Original. Die bisherigen Zeiten und Geister findest du weiterhin dort.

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

Im LAN legt der Host die Bedingungen fest. Jeder stellt seine eigene Ausrüstung ein. Während jemand noch abstimmt, wartet der Start. Die Lobby zeigt die drei Werte neben der Figur an. Der Host simuliert jeden Teilnehmer mit diesen Werten. Die Revanche behält die Einstellungen bei. Für andere Bedingungen geht der Host zurück in die Lobby.

## Fahrer und Outfit

**F** im Hauptmenü oder `Gipfelsturm.exe --outfit` öffnet die 3D-Vorschau. Max, Lena, Toni und Nora stehen zur Wahl. Es gibt neun feste Jackenfarben, eine automatische Startfarbe, sechs Helme und fünf Brillenfarben. Die Pfeiltasten wechseln Kategorie und Auswahl. Mit A und D oder mit gedrückter linker Maustaste lässt sich die Figur drehen. C wechselt die Entfernung, Enter speichert und Esc verwirft die Vorschau. Die Einstellungen gelten pro lokalem Spielernamen. Die Fahrphysik bleibt gleich.

Das Spiel speichert vier Indizes je Name unter `%LOCALAPPDATA%\Gipfelsturm\Outfits`. Im LAN werden diese Indizes beim Verbindungsaufbau und mit der Teilnehmerliste übertragen. Alle brauchen dieselbe Version mit Nachtslalom (LAN-Protokoll 16). Auch mit identischen Outfits behalten alle ihre eigene Startnummer.

## Strecke und Fahrweise

Die [Daten der Streif](art/streif/DATEN.txt), die [Daten des Lauberhorns](art/wengen/DATEN.txt), die [Daten der Saslong](art/saslong/DATEN.txt), die [Daten der Stelvio](art/stelvio/DATEN.txt), die [Daten der Kandahar](art/kandahar/DATEN.txt), die [Daten der Corviglia](art/corviglia/DATEN.txt) sowie die [Daten der Nationale](art/nationale/DATEN.txt) liefern Höhen, Kurven und Querneigung. Das Spiel berechnet aus dem geglätteten Profil die Längsbeschleunigung und die in der Kurve nötige Seitenführung. Die simulierten Geschwindigkeiten beider Disziplinen orientieren sich an den Weltcup-Abfahrten.

In der Hocke (W) sinken Luftwiderstand und Seitenführung. Vor engen Kurven aufrichten, mit S anbremsen und früh mit A oder D einlenken. Kurz vor der Mausefalle, dem Seidlalmsprung, der Hausbergkante und dem Zielsprung erlaubt ein Druck auf Shift eine flachere Flugbahn. Die Tests in src/race.rs prüfen Geschwindigkeiten, Tastatursteuerung, Linienwahl und Sprungweite.

In Wengen vor dem Kernen-S anbremsen, zum Ausgang der Wasserstation beschleunigen und die Hocke durch den Hanneggschuss halten. Die vier Kanten liegen am Russisprung, Hundschopf, an der Minschkante und am Silberhornsprung.

In Gröden vor den Kamelbuckeln gerade ausrichten. Shift an der zweiten Kante verkürzt die Flugphase. Markierungen im Schnee stehen im Abstand von zehn Metern. Die eingeblendete Sprungweite ist die Differenz der Rennmeter zwischen Absprung und Landung. Im LAN kann die Anzeige durch das Intervall zwischen zwei Spielständen leicht abweichen. Die 17 Wellen der Ciaslat wirken direkt auf die Kufen. Vor der Nucia-Kurve rechtzeitig aufrichten und anbremsen.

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

Die Verfolgerkamera zeigt zunächst das gesamte Feld, dann die Ausfahrt. Die Boxen sind in den Farben der Fahrer markiert. Der Host gibt die Rennzeit für die Klappen und die Ampeln vor. Die eigene Position entscheidet über die Ansicht auf jedem Rechner.

**B** wechselt zwischen den beiden Fassungen von „Gipfelsturm – Hundertvierzig“ und ausgeschalteter Musik. Im Hauptmenü ist der Titel auch anklickbar. **M** schaltet die gesamte Ausgabe stumm. Die Musik ist im Spiel enthalten, wird vor der Tonausgabe in Rust dekodiert und mit den Fahrgeräuschen gemischt. Der Musikwechsel wirkt nur auf den eigenen Rechner.

Auf allen zwölf Abfahrten stehen einzelne Gruppen am Netz und im Ziel. In Stereo hörst du Rufe, Applaus und Kuhglocken aus der jeweiligen Richtung. Die Tonhöhe folgt der Geschwindigkeit, mit der sich der Fahrer der Gruppe nähert oder von ihr entfernt. Nach einer gültigen Zieleinfahrt gibt es fünf Sekunden Schlussjubel. Bei einem Sturz bleibt der aus. Zum Probehören mit **B** die Musik ausschalten.

## Entwicklung

Die fertige Windows-EXE liegt in Git LFS. Falls nach dem Klonen nur eine kleine Textdatei im Ordner `Gipfelsturm-Windows` liegt, mit installiertem Git LFS im Projektordner `git lfs pull` ausführen. Für einen eigenen Build reichen die Quelldateien und Ressourcen im Repository.

Im Projektordner mit Rust 1.90 oder neuer, dem MSVC-Toolchain für Windows x64 und den Visual Studio C++ Build Tools einschließlich Windows SDK ausführen.

```powershell
cargo build --release --locked
cargo run --release --locked
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
```

Der erste Build lädt die Pakete aus Cargo.lock. Die Konfiguration in .cargo/config.toml bindet die MSVC-Laufzeit statisch ein. Das fertige Programm liegt in target/release/gipfelsturm.exe.

```powershell
cargo run --release --locked -- --smoke
cargo run --release --locked -- --smoke --dx12 --sparmodus
cargo run --release --locked -- --schi
cargo run --release --locked -- --schi-bilder
cargo run --release --locked -- --bilder
cargo run --release --locked -- --benchmark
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

Ohne weitere Optionen startet das Spiel mit der Streif. `--wengen` wählt das Lauberhorn vor, `--saslong` die Saslong, `--bormio` die Stelvio, `--garmisch` die Kandahar, `--stmoritz` die Corviglia und `--crans` die Nationale. Für die fünf weiteren Abfahrten gibt es `--beaver`, `--kvitfjell`, `--cortina`, `--courchevel` und `--zauchensee`. Jeweils `-bilder` an die Option anhängen, um die Streckenansichten mit einem lokalen LAN-Lauf zu rendern. `--strecken` öffnet die Streckenauswahl. `--ki` öffnet die KI-Auswahl und `--werkstatt` die Rodelwerkstatt. `--werkstatt-bilder` rendert die Rodeln, ein volles KI-Feld und die Phasen eines Sturzes. `--weltcup` öffnet den Kalender. `--weltcup-bilder` simuliert alle 24 Läufe mit vier Spielern über Loopback und speichert die Ansichten einschließlich der Siegerehrung in `captures`. `--wetter` öffnet die Vorbereitung. `--wetter-bilder` rendert die acht Bedingungen, die dynamischen Übergänge und ein lokales LAN-Rennen auf Eis. `cargo test --release weather -- --nocapture` protokolliert die Fahrten auf allen 96 Kombinationen. Der Fenstertest startet verdeckt, wechselt die Strecke, startet ein Rennen, pausiert, kehrt zum Menü zurück und endet selbstständig. Der Bildtest speichert GPU-Aufnahmen in captures und simuliert einen Start mit acht Fahrern und ein Vierer-Rennen über Loopback. Der Benchmark rendert nach 15 Aufwärmbildern je 300 Bilder einer Solofahrt und einer Szene mit vier Fahrern mit 1.440 × 810 Pixeln ohne Fenster und ohne VSync. Er umfasst Szene, Modellanimation und HUD. Alle drei Modi arbeiten ohne die persönliche Rangliste. Die Tests ersetzen keinen Test zwischen getrennten Rechnern im jeweiligen Netzwerk.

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
| src/race.rs | Physik in festen 1/120-Sekunden-Schritten, Tore und Testfahrer |
| src/lan.rs und src/lan/ | UDP-Sitzung, Spielstände, Steuerdaten, Lobby und Tests |
| src/biathlon.rs und src/biathlon/ | Skating, Puls, Scheiben, Strafrunden, KI, Ansicht und eigenes LAN-Rennen |
| src/jump.rs und src/jump/ | Schanzen, Flugphysik, Wertung, KI und LAN-Wettkampf |
| src/hochfilzen.rs und src/hochfilzen/ | Rundloipe, Gelände, Stadion und Publikum |
| src/look.rs, src/game/wardrobe.rs | Outfit-Daten, lokale Speicherung und 3D-Auswahl |
| src/bots.rs, src/kit.rs, src/game/extras.rs | Fahrstil der KI, Ausrüstung, Werkstatt und Gegnerauswahl |
| src/cup.rs, src/game/worldcup.rs | Rennkalender, Punkte, Saisonstand, Weltcup-Menüs und LAN-Saisontest |
| src/weather.rs, src/game/garage.rs | Wetterverlauf, Presets, Abstimmung und lokale Fahrerprofile |
| src/sport.rs, src/rodel/fahrer/schi.rs | Disziplin, Haltung, Schi, Stöcke und Bindungen |
| src/records.rs | Lokale Bestzeiten und interpolierte Geister |
| src/geometry.rs, src/huette.rs, src/baeume.rs, src/alpen.rs | Gelände, Wald, Hütten, Felsen und Seilbahn |
| src/rodel.rs, src/rodel/fahrer.rs, src/view.rs | Holzrodel, Gelenke, Kameras, Kufen und Partikel |
| src/gpu.rs, src/ui.rs und *.wgsl | wgpu, Schattenkarten, Text, Schnee und Beleuchtung |
| src/start.rs | Starthaus, Startplätze und Animation der Schranken und Ampeln |
| src/audio.rs, src/audio/music.rs, src/audio/mp3.rs | CPAL-Mischer, Fahrgeräusche, Musik und MP3-Dekodierung mit Symphonia |
| src/audience.rs, src/audio/crowd.rs | Standorte der Fans, räumliche Wiedergabe und Jubel im Ziel |
| art/ | Blender-Szenen, Skripte und Referenzbilder für die 3D-Modelle |

## Eine weitere Abfahrt ergänzen

1. Geländeraster und Verlauf mit Quellen im Ordner `art` hinterlegen. Die Koordinaten und die Zuordnung der Rennmeter in `src/streif.rs` ergänzen.
2. In `src/course.rs` eine neue fortlaufende ID an `Track` und `ALL` anhängen. Vorhandene IDs bleiben im Netzwerk stabil. In `Track::info()` die neue `CourseInfo` mit Höhe, Splits, Abschnitten, Sprüngen und Kamerapositionen hinterlegen.
3. Tore und Fahrverhalten in `src/race.rs` festlegen. Landschaft und Landmarken in `src/geometry.rs`, Zuschauergruppen in `src/audience.rs`, Schilder in `src/ui.rs` und `src/start.rs`, Flagge in `src/game/courses.rs` ergänzen.
4. Eine eigene Streckenkennung für Geister in `src/records.rs` vergeben, Saisonformat und LAN-Kompatibilität prüfen und das Windows-Paket mit den neuen Daten und Quellen aktualisieren. Testfahrer, kompletten LAN-Lauf, Streckenwechsel und Ansichten prüfen.

## Grafik und Modelle

Die Spiellogik, das Netzwerk, die Audiowiedergabe, die Animation und die Ansteuerung der GPU sind in Rust geschrieben. Auf der GPU laufen WGSL-Shader. Alle fertigen Modelle und Texturen aus assets sind in der EXE enthalten. Für Cargo-Build und Spiel wird kein Blender benötigt.

- Für den Schistart liegen 17 manuell erfasste Schlüsselposen in `art/fahrer/schistart.csv`. Die zweite Spalte ist die Spielzeit relativ zum Startsignal. `src/rodel/fahrer/motion.rs` berechnet daraus relative Bewegungen. Die Gelenkwinkel und die Stockführung entstehen zur Laufzeit. `cargo run --release -- --schi-technik` rendert Start, Seitenansicht, Hocke und eine enge Torfahrt in Viertelgeschwindigkeit als Bildfolge mit 30 Bildern pro Sekunde nach `captures/Technik`. Die Datei `Fahrton.pcm` enthält den zugehörigen Stereoton mit 48 kHz und 16 Bit je Kanal (Little Endian).
- Die vier Figuren haben jeweils zwei Detailstufen. Zöpfe und Pferdeschwanz reagieren auf Bewegung. Blender berechnet die Umgebungsverdeckung für die Kleidung vor. Das Spiel verformt das Modell für Lenkung, Hocke und Bremsen. Die eigene Rodel und bis zu drei nahe Konkurrenten nutzen die hohe Detailstufe. Im Sparmodus bleibt diese dem eigenen Fahrer vorbehalten.
- Der nahe Wald besteht aus räumlich ausgerichteten Zweigen. Weiter entfernte Bäume verwenden in Blender gerenderte Baumkronen. Die Streif nutzt eine Fotokulisse von Hintertux. Wengen, Gröden und Bormio verwenden 3D-Panoramen aus den Höhendaten von swisstopo, der Provinz Bozen und dem italienischen HR-DTM-5m. Auf der Stelvio beleuchten 93 Masten die Strecke. Der Shader berücksichtigt jeweils bis zu zwölf nahe Lichtquellen.
- Die Kandahar verwendet ein 1-m-Geländemodell am Kreuzjoch und ein aus dem DGM5 der Bayerischen Vermessungsverwaltung berechnetes Panorama. Die Lage der Häuser im Tal und die Trasse der animierten Kreuzeckbahn folgen OpenStreetMap. Der Schneefall ändert sich entlang der Strecke.
- Die Corviglia führt vom Free Fall nach Salastrains. Das 2-m-Höhenmodell und das Panorama des Engadins stammen von swisstopo. Die Rennlinie verbindet mehrere Pistenabschnitte aus OpenStreetMap. Tore, Sprünge und Kurven sind für die Rodel angepasst.
- Die Nationale führt von Bella Lui ins Ziel bei Les Barzettes. Das Wallis und die gegenüberliegenden Alpengipfel verwenden swissALTI3D und DHM25 von swisstopo. Die Streckenlinie, 1.242 Gebäude und die Achse des Sessellifts beruhen auf OpenStreetMap. Die vier Sprünge, Bremspunkte und Tore sind für Schi und Rodel gesetzt.
- Die fünf weiteren Orte verwenden lokale Koordinaten und je zwei Höhenraster. Die bearbeiteten Daten samt Quellen, Lizenzen und den Abweichungen zwischen Pistenlinie und Rennkurs sind für [Beaver Creek](art/beaver/DATEN.txt), [Kvitfjell](art/kvitfjell/DATEN.txt), [Cortina](art/cortina/DATEN.txt), [Courchevel](art/eclipse/DATEN.txt) und [Zauchensee](art/zauchensee/DATEN.txt) dokumentiert.
- Die Szene verwendet zwei Schattenkarten, spiegelnde Visier- und Glasflächen, beleuchteten Pulverschnee und ein 16-Bit-Gleitkomma-Zwischenbild pro Farbkanal. Das HUD folgt nach der optischen Nachbearbeitung. Der Sparmodus senkt die Schattenauflösung und deaktiviert MSAA und aufwendige Bildfilter.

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
