# Gipfelsturm auf zwei Raspberry Pis

## Geprüfte Rangliste und Geisterrennen

**Vorschlag für Rennen gegen andere.** Unter **Bestzeiten** eine Person wählen, **Gegen Geist fahren** drücken und an jeder Zwischenzeit sowie im Ziel den Abstand sehen. Der ausgewählte Geist fährt auf derselben Strecke unter denselben Bedingungen. Die eigene Bestzeit bleibt getrennt gespeichert. Für diesen Modus müssen die Spieler nicht gleichzeitig online sein.

**Wer ermittelt die Zeit?** Pi 1 rechnet die Fahrt mit der offiziellen Physik nach. Er speichert die gewertete Zeit, alle Zwischenzeiten, die Strafen und den zugehörigen Geist. Pi 2 sichert die Ergebnisse. Das Prinzip der [serverseitigen Spielwertung](https://docs.unity.com/en-us/cloud-code/3.2/server-authority) funktioniert auch bei offenem Quellcode. Ein vom Spieler gemeldeter Datei-Hash belegt weder die ausgeführte Spielversion noch eine gültige Fahrt.

### Erster Test auf der Corviglia

1. **Start freigeben.** Nach der Anmeldung gibt der Server eine einmalige, befristete Lauf-ID aus. Er bindet sie an Profil, Disziplin, Strecke, Torsetzung, Wetter, Physikversion, Essig-Modus und zulässige Ausrüstung. Er prüft die Werte einschließlich des 100-Punkte-Budgets. Für den ersten Versuch gelten feste Bedingungen.
2. **Tasten aufzeichnen.** Im Zeitfahren pro aktivem Physikschritt vor [Steering::apply](src/game/steering.rs) die effektiven Eingaben aus [Game::update](src/game.rs) erfassen. Zwei Bits für links, rechts oder neutral und je ein Bit für Kantenmodus, Hocke, Bremsen, Shift und E genügen. Die kurzen Eingabepuffer aus [main.rs](src/main.rs) sind dann schon berücksichtigt. Ein Byte je Schritt ergibt bei 120 Hz für zwei Minuten 14.400 Bytes plus Kopfzeile. Pausen und Neustarts müssen eindeutig geregelt sein. Für den Prototyp beendet beides den gewerteten Versuch. Das lokale Training bleibt verfügbar.
3. **Auf dem Pi nachfahren.** Einen gemeinsamen Rust-Simulationskern ohne Grafik oder Audio aus dem Spiel herauslösen. Der Server akzeptiert nur bekannte Eingabekombinationen und begrenzt Laufdauer, Datenmenge und Prüfanfragen. Er startet aus dem definierten Startzustand und berechnet Lenkung, Tore, Stürze und Zieleinlauf mit [Rider::step](src/race.rs). Nur ein vollständig beendeter Lauf erhält eine Platzierung. Die Gesamtzeit samt Strafen wird einmal auf Hundertstel gerundet.
4. **Bestzeit und Geist gemeinsam speichern.** Je Lauf-ID nur ein Ergebnis zulassen. Wiederholte Übertragungen derselben Daten liefern dasselbe Ergebnis. Der Server bildet einen [SHA-256-Prüfwert](https://csrc.nist.gov/pubs/fips/180-4/upd1/final) über das eindeutig kodierte Regelpaket und die Eingaben, um Aufzeichnungen wiederzuerkennen. Die Zeit kommt aus der Simulation. Der Server erzeugt die Geisterspur aus den berechneten Zuständen und liefert sie mit den Vergleichszeiten aus. Die örtlichen [`.gst`-Dateien](src/records.rs) enthalten Stichproben der Fahrt und reichen für diese Prüfung nicht aus.
5. **Freigabe prüfen.** Identische Eingaben auf x86-64 und ARM64 testen, besonders an Toren, Sprungkanten und bei Landungen. Die [Rust-Dokumentation zu Gleitkommafunktionen](https://doc.rust-lang.org/std/primitive.f32.html#method.sin) beschreibt mögliche Plattformunterschiede. Bei abweichenden Entscheidungen zuerst die Simulation vereinheitlichen. Vorher keine plattformübergreifende Wertung freigeben. Mit einem Testclient zusätzlich falsche Endzeiten, ungültige Ausrüstung und doppelte Uploads prüfen.

Die Prüfung belegt, dass eine Eingabefolge unter den Serverregeln die Zeit erreicht. Sie erkennt automatisierte, aber physikalisch gültige Eingaben nicht zuverlässig. Die folgenden Abschnitte beschreiben die einfachere Hausrangliste. Deren Zeitmeldungen dürfen niemals in die geprüfte Wertung gelangen.

**Vorschlag für eine Hausrangliste.** Ein Pi nimmt die Zeiten entgegen und zeigt sie im Browser an. Der zweite Pi verwahrt die Sicherungen. Die erste Version umfasst das Zeitfahren. Der Laptop kann auch bei ausgeschalteten Pis Rennen fahren.

Die Rollen, Namen und Adressen unten sind Beispiele. Auf den Pis wurde nichts eingerichtet.

## 1. Einen Pi als Server auswählen

1. Auf beiden Pis Betriebssystem und freien Platz mit `cat /etc/os-release`, `uname -m` und `df -h` prüfen. Als Server den dauerhaft laufenden Pi mit stabiler Verbindung zum Router und möglichst einer SSD wählen. Der Sicherungs-Pi braucht einen eigenen Datenträger.
2. Im Router die Adresse des Servers reservieren. Wenn der Router lokale Namen unterstützt, etwa `zeiten.home.arpa` dafür anlegen. Die Endung [home.arpa](https://www.rfc-editor.org/rfc/rfc8375.html) ist für Heimnetze vorgesehen. Andernfalls die reservierte Adresse verwenden. Die gewählte Adresse muss zum Zertifikat passen.
3. Einen kleinen Rust-Dienst unter einem eigenen Systembenutzer per `systemd` starten. Er liefert die Webseite und die API aus und ist der einzige Schreiber der lokalen SQLite-Datei `/var/lib/gipfelsturm/zeiten.sqlite3`. Die Datenbank bleibt auf dem Server. Im [WAL-Modus](https://www.sqlite.org/wal.html) müssen alle Zugriffe auf die Datei auf demselben Rechner erfolgen. Der zweite Pi greift nur auf abgeschlossene Sicherungen zu.
4. HTTPS im Heimnetz einrichten, zum Beispiel mit [Caddy und lokalem HTTPS](https://caddyserver.com/docs/automatic-https#local-https) vor dem Dienst auf `127.0.0.1:8787`. Bei der Einrichtung `tls internal` wählen. Das öffentliche Stammzertifikat des eigenen Servers nach Prüfung auf Laptop und Handy als vertrauenswürdig einrichten. Der private Schlüssel bleibt auf dem Server. Zugriff auf das eigene Netz begrenzen, im Router keine Internetfreigabe einrichten. Für externen Zugriff später ein VPN verwenden.
5. In den Spieloptionen die Serveradresse einmal hinterlegen, etwa `https://zeiten.home.arpa`. Ein Verbindungstest fragt `GET /v1/health` ab und prüft die unterstützte API-Version.

## 2. Die erste Wertung festlegen

Für jede Kombination aus **Disziplin, Strecke, Torsetzung, Wetter und Regelversion** gibt es eine eigene Liste. Disziplinen sind Schiabfahrt, Slalom und Rodel. Interne Strecken- und Wetterkennungen stehen in [course.rs](src/course.rs) und [weather.rs](src/weather.rs). Eine neue Torsetzung oder veränderte Fahrphysik beginnt eine neue Wertung. Reine Grafikänderungen behalten die bisherige Liste.

Jedes Profil erhält eine feste ID und einen frei wählbaren Anzeigenamen. Ein widerrufbarer Zugang pro Spielgerät legt fest, welche Profile es melden darf. Der Server zeigt im Heimnetz nur Rang, Anzeigename, Zeit und Torfehler an. Pro Profil zählt die beste Zeit. Gleiche Hundertstel ergeben denselben Platz, etwa 1, 1, 3. Geister und Bewegungsdaten bleiben auf dem Spielgerät.

### Beispiel einer Zielmeldung

Die folgenden Werte sind erfunden. Das Spiel schickt sie als `POST /v1/runs`. Der Zugangsnachweis gehört in die HTTP-Kopfzeile und bleibt außerhalb der angezeigten Daten.

```json
{
  "run_id": "aaab417c-cf49-44ad-95c9-b2d220e6d830",
  "profile_id": "profil-07",
  "discipline": "slalom",
  "track": "Schladming",
  "layout": "haarnadeln-lauf-1",
  "weather": "Original",
  "ruleset": "beispiel-1",
  "elapsed_seconds": 48.216,
  "missed_gates": 1
}
```

Der Server prüft Profilzuordnung, bekannte Kombinationen, positive endliche Fahrzeit und Torfehler zwischen null und der Torzahl. Er berechnet die gewertete Zeit in Hundertsteln mit derselben `f32`-Rechnung wie das Spiel.

```rust
let result_cs = ((elapsed_seconds + 2.0_f32 * missed_gates as f32) * 100.0).round() as u32;
```

Das Beispiel ergibt **50,22 Sekunden**. Die Fahrzeit stammt aus `r.time` und wird ohne Vorrundung übertragen. [Rider::result](src/race.rs) enthält die Strafe bereits. [stamp](src/game.rs) rundet erst die Gesamtzeit. Lokale Bestzeiten vergleichen intern noch ungerundete Werte. Die Hausrangliste vertraut den zugelassenen Spielgeräten. Eine Prüfung der gemeldeten Werte beweist keinen tatsächlich gefahrenen Lauf.

## 3. Spiel und Browser verbinden

- **Zieleinlauf.** In [Game::update](src/game.rs) bei `self.r.finished()` neben `self.records.finish(...)` eine Meldung je interaktivem Zeitfahren erzeugen. Auch ein zweiter gültiger Lauf darf übertragen werden. Der Rückgabewert von `Records::finish` betrifft die lokale Bestzeit. Ausfälle, Abbrüche, Testfahrten und KI bleiben draußen.
- **Lokale Ablage.** [Records::load](src/records.rs) nutzt die Profilordner `Bestzeiten-Schi` und `Bestzeiten`, getrennt nach Hang, Torsetzung und Wetter. Die persönlichen Zeitfahrrekorde liegen direkt dort. Weitere eigene Zielfahrten liegen unter `Fahrten`, empfangene Geister unter `Importe`. [Der Dateiaustausch](src/records/transfer.rs) bündelt nur eigene Aufzeichnungen. Die Prüfsumme erkennt beschädigte Daten. Sie beweist keine regelkonforme Fahrt.
- **Linux.** [Das Profilverzeichnis](src/profile.rs) bevorzugt einen absoluten Pfad in `LOCALAPPDATA`. Sonst nutzt das Spiel `$XDG_DATA_HOME/Gipfelsturm` oder `~/.local/share/Gipfelsturm`. Die geplante Sendewarteschlange erhält einen eigenen Unterordner.
- **Ausfälle.** Jede Meldung mit stabiler `run_id` lokal ablegen. Ein Hintergrundprozess sendet sie nach dem Zieleinlauf, bei Fehlern mit wachsenden Abständen und nach dem nächsten Start erneut. Erst nach bestätigter Speicherung lokal entfernen. Bei identischen Wiederholungen dieselbe Bestätigung senden. Bei widersprüchlichem Inhalt zur selben ID den Eintrag zur Prüfung zurückhalten. Fehlende Berechtigung oder voller Speicher müssen im Spiel sichtbar sein.
- **Anzeige.** In [Page::Scores](src/game/screens.rs) neben der lokalen Liste den Reiter „Hausrangliste“ ergänzen. `GET /v1/leaderboard` liefert für die gewählte Klasse die ersten acht Plätze und den eigenen Rang. Die Webseite zeigt dieselben Daten. Bei Ausfall den letzten Stand mit Zeitpunkt und Anzahl ausstehender Meldungen anzeigen.

## 4. In drei Schritten umsetzen

1. **Pi und Handy verbinden.** Die Listen der erlaubten Strecken, Läufe und Wetterlagen aus dem Spiel übernehmen. Zwei Tabellen anlegen, `profiles` für ID und Anzeigename und `runs` für die Zielmeldungen mit `run_id` als Primärschlüssel. Ein Index über die Wertungsklasse, Profil-ID und gewertete Zeit beschleunigt die Abfrage. In der jeweiligen Klasse pro Profil die kleinste Zeit nehmen und erst dann mit `RANK()` nach Hundertsteln reihen. Bei Gleichstand nur für die Darstellung nach Namen sortieren. Die Anzeige mit den Beispieldaten in einer separaten Testdatenbank prüfen.
2. **Das Spiel anbinden.** Die optionale Serveradresse, eine lokale Warteschlange und die Übertragung im Hintergrund ergänzen. Den Empfang quittieren, sobald die Transaktion abgeschlossen ist. Danach die Hausrangliste in der Ergebnisansicht einblenden.
3. **Den zweiten Pi einrichten.** Die Sicherung und einen vollständigen Wiederherstellungstest einrichten. Dann erst die Hausrangliste für die Spieler freigeben. Falls nur ein Pi verfügbar ist, bis dahin einen separaten Datenträger für Sicherungen verwenden.

## 5. Wiederanlauf und Abnahme

Den Dienst bei einem Fehler automatisch neu starten lassen. Nachts mit der [SQLite Online Backup API](https://www.sqlite.org/backup.html) eine konsistente Sicherung erstellen. Der zweite Pi holt sie per [SCP oder rsync über SSH](https://www.raspberrypi.com/documentation/computers/remote-access.html) mit einem auf die Sicherungen beschränkten Lesezugang ab. Dort sieben tägliche und vier wöchentliche Stände aufbewahren. Einen Stand regelmäßig in einem getrennten Verzeichnis wiederherstellen und mit der Rangliste vergleichen. Beim Ausfall des Servers zuerst den alten Dienst stilllegen, dann den letzten geprüften Stand auf dem Ersatzgerät starten und die reservierte Adresse oder den lokalen Namen umstellen. Bereits bestätigte Zeiten seit der letzten Sicherung können dabei verloren gehen.

Die erste Version ist abgenommen, wenn diese Prüfungen gelingen.

- Zwei Spielgeräte sehen auf dem Handy und im Spiel dieselben Plätze. Eine Zeit mit einem Torfehler erhält genau zwei Sekunden Zuschlag. Ein Sturz erzeugt keinen Eintrag.
- Beide Planai-Läufe, unterschiedliche Wetterlagen und Rodel bleiben getrennt. Gleichstände stimmen bis auf die Hundertstel.
- Ein Rennen bei abgeschaltetem Pi läuft flüssig. Nach Neustart von Spiel und Pi erscheint die Zeit genau einmal, auch wenn die erste Empfangsbestätigung verloren geht.
- Ein unberechtigter Schreibversuch scheitert. Eine Sicherung vom zweiten Pi stellt die erwarteten Zeiten wieder her.

**Später denkbar.** Eine eigene Rangliste für die lokalen KI-Weltcups könnte ausschließlich Zeiten des menschlichen Fahrers übernehmen. Es gelten die Regeln aus [Cup::race_time](src/cup.rs). Bei der Schiabfahrt zählt ein Lauf, bei der Rodel der bessere gültige Lauf und im Slalom die Summe zweier gültiger Läufe inklusive Strafen.
