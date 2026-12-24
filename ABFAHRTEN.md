# Von der Streif zu den zwölf Schiabfahrten

**S** wählt im Hauptmenü Schi oder Rodel, **T** öffnet die Streckenauswahl. Beim Countdown oder während der Fahrt schaltet **C** von der Verfolgerkamera zur Nahansicht, zur Helmkamera und wieder zurück. Die Ansicht kannst du auch in den Optionen wählen.

Für eine Probefahrt in Wengen mit Helmkamera unter Linux im Spielordner starten.

```sh
./target/release/gipfelsturm --schi --wengen --helmkamera
```

## Was wir in Kitzbühel erarbeitet haben

| Bereich | So wirkt es jetzt auf allen zwölf Schiabfahrten |
| --- | --- |
| Starthaus | Auf Schi startest du durch einen seitlich schwenkenden Stab, auf der Rodel an zwei Griffen. Im KI-Rennen starten alle im Sekundenabstand auf derselben Spur. Die Wartezeit zählt nicht zur Fahrzeit. |
| Kamera | Der Blick folgt dem Gefälle und der Flugbahn. Kurze Schläge fangen überwiegend die Beine ab. |
| Schnee | Die blauen Linien folgen den Toren. Vor den vier Hauptsprüngen markieren kurze Striche die Anfahrt und Querlinien die Kante und Landezone. |
| Schi und Beine | Jeder Schi reagiert auf die Wellen unter seiner Kante. Die beiden Spuren setzen bei fehlendem Bodenkontakt einzeln aus. Beim Rutschen werden sie breiter. |
| Andriften | W lösen und kurz S mit A oder D drücken. Der Fahrer geht tief zum Schnee und nimmt mehr Tempo mit als beim geraden Bremsen. S lösen und den Bogen ausfahren. |
| Sprung | Shift lässt sich mit Lenken und Andriften kombinieren. Die Knie fangen auch schräge Landungen ab. Ein harter Einschlag an der Bande kann die Fahrt weiterhin beenden. |
| Knappe Tore | Sind beide Spitzen im Tor, zählt es. Schwenken die Spitzen beim Drift aus, zählen auch beide Bindungen im Tor. Ein Stangenkontakt bleibt hörbar und spürbar. |
| Ton | Die belastete Kante, der Fahrtwind und der Atem reagieren auf die Fahrt. Im Auslauf ziehen die Zuschauergruppen links und rechts am Fahrer vorbei. |
| Ziel | Die Stadionuhr zeigt die gewertete Zeit einschließlich Torstrafen. Auf der Linie stoppt die Zeit, danach schwingt der Fahrer zwischen den Tribünen aus. Enter überspringt den Auslauf. |

## Wo du in der Hocke lenken musst

In den langen Gleitstücken sind 82 der 475 Tore anders gesetzt. Die Seitenwechsel orientieren sich daran, wohin dich Hang und Kurve tragen, wenn du nur W hältst. Die Fahrphysik bleibt gleich. In Beaver Creek fällt der Flyway auf Schi direkt aus dem Starthaus steiler ab. Zieh schon vor Tor 1 nach links und leg für Tor 2 bei 112 m nach rechts um. Ab 570 m folgst du wieder dem bisherigen Höhenprofil. Die Rodelstrecke bleibt unverändert. In Kvitfjell legst du dich vor der Anfahrt zum Russisprung auf die andere Seite. Die Tore unmittelbar an den vier Hauptsprüngen jeder Abfahrt bleiben stehen.

## Was den einzelnen Hang ausmacht

Kitzbühel behält die eigens abgestimmten Bodenwellen, den Hahnenkamm-Zielraum und „Herzschlag am Hahnenkamm“ in Fassung 2. Nur am Seidlalmsprung lässt sich Shift auf Schi schon bis zu 1,2 Sekunden vor der Kante drücken. Auf den elf weiteren Abfahrten richten sich die Wellen nach den örtlichen Kurven und Landungen. Die Zielbögen tragen Strecken- und Ortsnamen, dazu kommen Landesflaggen und die jeweilige Farbgebung.

| Ort | Strecke | Wo sich eine Probefahrt lohnt | Startoption zusätzlich zu `--schi` |
| --- | --- | --- | --- |
| Kitzbühel | Streif | Mausefalle, Seidlalm und Hausbergkante | voreingestellt |
| Wengen | Lauberhorn | Von der Helmansicht am Hundschopf bis zum Ziel-S | `--wengen` |
| Gröden | Saslong | An den Kamelbuckeln drücken und in der Ciaslat die Beine arbeiten lassen | `--saslong` |
| Bormio | Stelvio | Der Zieleinlauf bei Flutlicht vor dem beleuchteten Turm | `--bormio` |
| Garmisch | Kandahar | Der Lastwechsel am Freien Fall und das Zielhaus hinter der Uhr | `--garmisch` |
| St. Moritz | Corviglia | Seesprung und die hohen Zuschauerterrassen am Ziel | `--stmoritz` |
| Crans-Montana | Nationale | Cry d’Er, die Brücke bei den Marmottes und die flachen Zielterrassen | `--crans` |
| Beaver Creek | Birds of Prey | Die steile Startrampe im Flyway, der Golden Eagle und der Schlusssprung ins Red Tail Stadium | `--beaver` |
| Kvitfjell | Olympiabakken | Russispranget und der Blick ins Tal neben der Zieluhr | `--kvitfjell` |
| Cortina | Olympia delle Tofane | Der Blick zwischen den Felswänden im Tofana-Schuss | `--cortina` |
| Courchevel | L’Éclipse | Der Saut des Jockeys und die Tribünen in Le Praz | `--courchevel` |
| Zauchensee | Kälberloch | Hot Air und die letzten Meter vor der Weltcuparena | `--zauchensee` |

Beim Rodeln siehst du dieselben Berge und Stadien. Helmkamera und Ausschwingen gibt es beim Rodeln weiterhin auf der Streif. Die sieben Slaloms behalten ihre eigene Fahrphysik und Torwertung. Die Planai behält ihren Stadionsound und Auslauf. Die bisherige Musikauswahl bleibt auf allen Strecken erhalten.

Die geplante [Hausrangliste](LEADERBOARD.md) trennt Ergebnisse nach Regelstand. Frühere Bestzeiten und Geister bleiben auf der Festplatte. Wegen der veränderten Torsetzung startet die Schiabfahrt mit einer eigenen Wertung im Unterordner `Linienwahl`.
