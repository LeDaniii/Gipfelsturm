# Fahrer in Blender bearbeiten

`Alpin.blend` (Max), `Lena.blend`, `Toni.blend` und `Nora.blend` enthalten jeweils die Figur in der Sitzhaltung, die Studioansichten und acht Varianten der Startnummer. Die Gelenkgewichte liegen in Vertex Groups. Die Laufzeit berechnet die Bewegung in `src/rodel/fahrer.rs`.

Die Gelenkpositionen in der Grundhaltung sind in `build.py` pro Figur festgelegt. Lena und Nora haben eigene Maße für Schulter, Ellenbogen, Griff, Hüfte und Knie. Die beiden Jacken verwenden eigene Querschnitte mit getrennten Vorder- und Rückentiefen. Am Saum geht die Gewichtung von der Wirbelsäule auf das Becken über. Bei Änderungen an diesen Maßen die Figur samt Kleidung und Startnummer neu erzeugen.

Die folgenden Befehle in PowerShell im Projektordner `gipfelsturm` ausführen. Für Änderungen an der vorhandenen Szene die Geometrie im Edit Mode bearbeiten, die Gruppennamen beibehalten und die Datei speichern.

```powershell
$blender = 'C:\Program Files\Blender Foundation\Blender 5.3\blender.exe'
& $blender --background --factory-startup --python-exit-code 1 --python art/fahrer/build.py -- --from-scene --preview
```

Der Befehl bearbeitet standardmäßig Max. Für die anderen Figuren im selben Befehl hinter `--from-scene` die Option `--racer lena`, `--racer toni` oder `--racer nora` ergänzen. Das Skript benennt auch die Exportdateien nach der Figur, beispielsweise `assets/fahrer_lena.bin` und `assets/fahrer_lena_fern.bin`. Das Spiel färbt Jacke, Helm und Skibrille beim Rendern. Die Vorschau im Spiel zeigt die endgültigen Farben.

Der Export für Max erzeugt `assets/fahrer.bin` und `assets/fahrer_fern.bin`. Beide enthalten die Gelenke in der Ausgangshaltung, die gewichteten Netze, Materialdaten und die vorberechnete Umgebungsverdeckung. Nach dem Export das Spiel neu kompilieren. Beim Spielen ist keine Blender-Installation erforderlich.

Mit `--from-scene --stats` werden die Geometriegrößen ohne Änderung der Binärdateien geprüft. **Ohne `--from-scene` erzeugt das Skript die Figur aus den parametrischen Schnittmustern neu und überschreibt die Blender-Datei.** Für diesen Aufbau wird die im Projekt enthaltene Schrift Barlow Condensed ExtraBold Italic verwendet.

`Rear.png`, `Finish.png` und `Profile.png` sind Blender-Studioansichten. Bei Lena und Nora tragen diese Bilder das Präfix `lena-` bzw. `nora-`. `Posen.png` zeigt ausgewählte Bewegungen des ursprünglichen Netzes mit vereinfachter Beleuchtung.

Mit `cargo run --release --locked -- --bilder` lassen sich die Figuren im Spiel überprüfen. Unter `captures` zeigen `Hocke1.png`, `HockeProfil1.png`, `Kurve1.png` und `Bremsen1.png` Lena in Bewegung. Die entsprechenden Dateien mit der Endziffer 3 zeigen Nora.
