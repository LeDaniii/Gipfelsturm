# Gipfelsturm auf zwei Raspberry Pis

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
- **Lokale Ablage.** [Records::load](src/records.rs) nutzt dasselbe Profilverzeichnis wie die KI-Saisons. Darunter liegen `Gipfelsturm/Bestzeiten-Schi` und `Gipfelsturm/Bestzeiten`, weiter getrennt nach Hang und Wetter. Die aktuelle Torsetzung hat auf der Planai den Unterordner `Haarnadeln` und auf den zwölf Schiabfahrten `Linienwahl`. Die Dateien mit der Endung `.gst` enthalten persönliche Rekorde samt Geist. Sie erfassen keine vollständige Laufhistorie.
- **Linux.** [Das Profilverzeichnis](src/profile.rs) bevorzugt einen absoluten Pfad in `LOCALAPPDATA`. Sonst nutzt das Spiel `$XDG_DATA_HOME/Gipfelsturm` oder `~/.local/share/Gipfelsturm`. Die geplante Sendewarteschlange erhält einen eigenen Unterordner.
- **Ausfälle.** Jede Meldung mit stabiler `run_id` lokal ablegen. Ein Hintergrundprozess sendet sie nach dem Zieleinlauf, bei Fehlern mit wachsenden Abständen und nach dem nächsten Start erneut. Erst nach bestätigter Speicherung lokal entfernen. Bei identischen Wiederholungen dieselbe Bestätigung senden. Bei widersprüchlichem Inhalt zur selben ID den Eintrag zur Prüfung zurückhalten. Fehlende Berechtigung oder voller Speicher müssen im Spiel sichtbar sein.
- **Anzeige.** In [Page::Scores](src/game/screens.rs) neben „Auf diesem PC“ den Reiter „Hausrangliste“ ergänzen. `GET /v1/leaderboard` liefert für die gewählte Klasse die ersten acht Plätze und den eigenen Rang. Die Webseite zeigt dieselben Daten. Bei Ausfall den letzten Stand mit Zeitpunkt und Anzahl ausstehender Meldungen anzeigen.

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

**Später denkbar.** Eine eigene Rangliste für die lokalen KI-Weltcups könnte ausschließlich Zeiten des menschlichen Fahrers übernehmen. Es gelten die Regeln aus [Cup::race_time](src/cup.rs). In der Abfahrt zählt der bessere gültige Lauf, im Slalom die Summe zweier gültiger Läufe inklusive Strafen.
