//! Auswahl und Austausch von Geistern ohne Änderungen am eigenen Fahrerprofil.
use super::*;
use crate::records::{Entry, Origin, Removal};
use std::path::PathBuf;
use std::thread::JoinHandle;

type Destination = (Sport, Track, Weather, bool, u64);
enum Completed {
    Package(PathBuf, usize, usize),
    Import(usize, usize, Option<Destination>),
    Preview(Removal, bool),
    Removed(Result<usize, String>),
}

#[derive(Default)]
pub(super) struct Scores {
    entries: Vec<Entry>,
    visible: Vec<usize>,
    index: usize,
    all: bool,
    first: Option<Records>,
    status: String,
    pick: bool,
    confirm: Option<(Removal, bool)>,
    job: Option<JoinHandle<Result<Completed, String>>>,
}

const PAGE: usize = 8;

impl Scores {
    pub(super) fn confirming(&self) -> bool {
        self.confirm.is_some()
    }

    pub(super) fn busy(&self) -> bool {
        self.job.is_some()
    }
    fn filter(&mut self, all: bool) {
        self.all = all;
        self.visible = if all {
            (0..self.entries.len()).collect()
        } else {
            Entry::top(&self.entries)
        };
    }
    fn current(&self) -> Option<&Entry> {
        self.visible
            .get(self.index)
            .and_then(|&i| self.entries.get(i))
    }
}

impl Game {
    pub(super) fn restore_scores(&mut self) {
        if let Some(first) = self.scores.first.take() {
            self.records = first;
        }
        course::set_second_run(false);
        self.scores = Scores::default();
    }

    fn set_score_layout(&mut self, second: bool) {
        if second == self.scores.first.is_some() {
            return;
        }
        course::set_second_run(second);
        if second {
            let other = if self.interactive {
                Records::load(self.setup.weather)
            } else {
                Records::default()
            };
            self.scores.first = Some(std::mem::replace(&mut self.records, other));
        } else if let Some(first) = self.scores.first.take() {
            self.records = first;
        }
    }

    pub(super) fn open_scores(&mut self, target: Option<u64>) {
        self.go(Page::Scores);
        let s = &mut self.scores;
        s.entries = self.records.entries(Run::rival(self.setup.weather));
        let wanted = target
            .and_then(|id| s.entries.iter().position(|row| row.id == id))
            .or_else(|| s.entries.iter().position(|r| r.origin == Origin::BuiltIn));
        s.filter(false);
        if (s.visible.is_empty() && !s.entries.is_empty())
            || wanted.is_some_and(|i| !s.visible.contains(&i))
        {
            s.filter(true);
        }
        let index = wanted
            .and_then(|i| s.visible.iter().position(|&n| n == i))
            .unwrap_or(0);
        self.select_run(index);
    }

    fn select_run(&mut self, index: usize) {
        self.scores.index = index;
        self.selected = 0;
        self.exported = None;
        self.error.clear();
        self.scores.status.clear();
        self.rival = self.scores.current().and_then(Entry::load);
        if self.rival.is_none() && self.scores.current().is_some() {
            self.error = "Fahrt nicht mehr verfügbar.".into();
        }
        self.buttons.clear();
    }

    fn single_export(&self) -> Option<&Run> {
        if self.scores.current().is_some_and(|entry| {
            entry.local && entry.name.to_lowercase() == self.name.to_lowercase()
        }) {
            self.rival.as_ref()
        } else {
            self.records.personal(&self.name)
        }
    }

    fn prepare_removal(&mut self, root: PathBuf, all: bool) {
        let Some(row) = self.scores.current().filter(|row| row.imported) else {
            self.error = "Wähle eine importierte Fahrt aus.".into();
            return;
        };
        let name = row.name.clone();
        let single = (!all).then_some((
            self.sport,
            self.track,
            self.setup.weather,
            course::second_run(),
            row.id,
        ));
        self.scores.status = "Prüfe Importe …".into();
        self.scores.job = Some(std::thread::spawn(move || {
            let plan = Records::plan_removal(&root, &name, single)?;
            Ok(Completed::Preview(plan, all))
        }));
    }

    pub(super) fn score_action(&mut self, action: Act) {
        if self.page != Page::Scores || self.scores.job.is_some() {
            return;
        }
        self.error.clear();
        self.exported = None;
        self.scores.status.clear();
        match action {
            Act::RemoveImport | Act::RemoveDriverImports if self.interactive => {
                if let Some(root) = self.records.profile_root() {
                    self.prepare_removal(root.to_owned(), action == Act::RemoveDriverImports);
                } else {
                    self.error = "Kein Profilordner verfügbar.".into();
                }
            }
            Act::Back | Act::ConfirmRemoval => {
                let Some((plan, _)) = self.scores.confirm.take() else {
                    return;
                };
                self.selected = 0;
                self.buttons.clear();
                if action == Act::ConfirmRemoval {
                    self.scores.status = "Lösche Importe …".into();
                    self.scores.job = Some(std::thread::spawn(move || {
                        Ok(Completed::Removed(plan.apply()))
                    }));
                }
            }
            Act::PickRun(i) => self.select_run(i),
            Act::ChangeRun(step) => {
                let n = self.scores.visible.len();
                if n != 0 {
                    let index = if step.unsigned_abs() == PAGE {
                        self.scores.index.saturating_add_signed(step).min(n - 1)
                    } else {
                        (self.scores.index as isize + step).rem_euclid(n as isize) as usize
                    };
                    self.select_run(index);
                }
            }
            Act::History(all) => {
                let selected = self.scores.visible.get(self.scores.index).copied();
                self.scores.filter(all);
                let idx = self
                    .scores
                    .visible
                    .iter()
                    .position(|i| Some(*i) == selected)
                    .unwrap_or(0);
                self.select_run(idx);
            }
            Act::Layout if course::slalom() => {
                self.set_score_layout(!course::second_run());
                self.open_scores(None);
            }
            Act::Import if self.interactive => self.scores.pick = true,
            Act::Pack(best_only) if self.interactive => {
                let name = self.name.clone();
                self.scores.status = "Export läuft …".into();
                self.scores.job = Some(std::thread::spawn(move || {
                    let root = crate::profile::data_dir().ok_or("Kein Profilordner verfügbar.")?;
                    let (file, n, skipped) = Records::export_all(&root, &name, best_only)?;
                    Ok(Completed::Package(file, n, skipped))
                }));
            }
            Act::Export if self.interactive => {
                let Some(run) = self.single_export() else {
                    self.error = "Wähle eine eigene Fahrt aus.".into();
                    return;
                };
                let result = crate::profile::data_dir()
                    .ok_or_else(|| "Kein Profilordner verfügbar.".to_owned())
                    .and_then(|dir| run.export_one(&dir, self.setup.weather));
                match result {
                    Ok(file) => {
                        self.exported = Some(file);
                        self.scores.status = "Fahrt exportiert".into();
                    }
                    Err(e) => self.error = e,
                }
            }
            _ => {}
        }
    }

    pub fn take_import_request(&mut self) -> bool {
        std::mem::take(&mut self.scores.pick)
    }

    pub fn import_file(&mut self, path: PathBuf) {
        if !self.interactive || self.options.open || self.scores.busy() || self.scores.confirming()
        {
            return;
        }
        if self.page == Page::Home
            && path.extension().is_some_and(|ext| {
                ext.eq_ignore_ascii_case("gst") || ext.eq_ignore_ascii_case("gstpack")
            })
        {
            self.open_scores(None);
        }
        if self.page != Page::Scores {
            return;
        }
        self.exported = None;
        self.error.clear();
        self.scores.status = "Import läuft …".into();
        self.scores.job = Some(std::thread::spawn(move || {
            let root = crate::profile::data_dir().ok_or("Kein Profilordner verfügbar.")?;
            let (new, known, selection) = Records::import_path(&root, &path)?;
            Ok(Completed::Import(new, known, selection))
        }));
    }

    pub(super) fn score_update(&mut self) {
        if !self
            .scores
            .job
            .as_ref()
            .is_some_and(JoinHandle::is_finished)
        {
            return;
        }
        let result = self
            .scores
            .job
            .take()
            .unwrap()
            .join()
            .unwrap_or_else(|_| Err("Übertragung fehlgeschlagen.".into()));
        self.scores.status.clear();
        match result {
            Err(e) => self.error = e,
            Ok(Completed::Preview(plan, all)) => {
                self.scores.confirm = Some((plan, all));
                self.selected = 0;
                self.buttons.clear();
            }
            Ok(Completed::Removed(result)) => {
                // Auch bei einem Schreibfehler den echten Stand von der Platte zeigen.
                let s = &mut self.scores;
                s.entries = self.records.entries(Run::rival(self.setup.weather));
                s.filter(s.all || Entry::top(&s.entries).is_empty());
                let index = s.index.min(s.visible.len().saturating_sub(1));
                self.select_run(index);
                match result {
                    Ok(1) => self.scores.status = "1 Import gelöscht".into(),
                    Ok(n) => self.scores.status = format!("{n} Importe gelöscht"),
                    Err(error) => self.error = error,
                }
            }
            Ok(Completed::Package(file, count, skipped)) => {
                self.exported = Some(file);
                self.scores.status = if skipped != 0 {
                    format!("{count} exportiert   ·   {skipped} unlesbar")
                } else if count == 1 {
                    "1 Fahrt exportiert".into()
                } else {
                    format!("{count} Fahrten exportiert")
                };
            }
            Ok(Completed::Import(new, known, target)) => {
                if let Some((sport, track, weather, second, id)) = target {
                    self.set_score_layout(false);
                    if sport != self.sport {
                        std::mem::swap(&mut self.season, &mut self.alternate_season);
                    }
                    sport.activate();
                    let setup = self.garage.load(&self.name, track, weather);
                    self.change_profile(sport, track, setup);
                    self.set_score_layout(second);
                    self.open_scores(Some(id));
                }
                self.scores.status = match (new, known) {
                    (0, 1) => "Fahrt bereits vorhanden".into(),
                    (1, 0) => "Fahrt importiert".into(),
                    (_, 0) => format!("{new} Fahrten importiert"),
                    _ => format!("{new} neu   ·   {known} bereits vorhanden"),
                };
            }
        }
    }

    pub(super) fn scores_menu(&mut self, c: &mut Canvas, x: f32, y: f32) {
        let w = 534.;
        let mut course = format!(
            "{}   /   {}",
            course::info().name,
            self.setup.weather.title()
        );
        if course::slalom() {
            course.push_str(if course::second_run() {
                "   /   Lauf 2"
            } else {
                "   /   Lauf 1"
            });
        }
        c.fit(&course, x, y + 224., 21., w, ICE);
        let focus = self.selected == 0;
        if self.rival.is_some() {
            self.button(
                c,
                Act::Duel,
                "DUELL STARTEN",
                if focus { "ENTER" } else { "" },
                x,
                y + 652.,
                286.,
                55.,
            );
        }
        let solo = self.rival.is_none();
        let hint = if self.selected == self.buttons.len() {
            "ENTER"
        } else {
            ""
        };
        self.button(
            c,
            Act::Solo,
            "ZEITFAHREN",
            hint,
            if solo { x } else { x + 301. },
            y + 652.,
            if solo { w } else { w - 301. },
            55.,
        );

        for (i, title) in ["TOP 8", "FAHRTEN"].iter().enumerate() {
            let tx = x + i as f32 * 127.;
            let active = self.scores.all == (i == 1);
            let hover = self.buttons.len() == self.selected;
            self.buttons.push(Button {
                act: Act::History(i == 1),
                pos: vec2(tx, y + 246.),
                size: vec2(119., 38.),
            });
            c.plate(
                tx,
                y + 246.,
                119.,
                38.,
                if hover {
                    FIRE
                } else if active {
                    0x205784
                } else {
                    0x102e49
                },
                1.,
            );
            if active {
                c.plate(tx, y + 246., 4., 38., MINT, 1.);
            }
            c.mid(1, title, tx + 62., y + 273., 24., WHITE);
        }
        if crate::course::slalom() {
            self.action(
                c,
                Act::Layout,
                if crate::course::second_run() {
                    "Lauf 1"
                } else {
                    "Lauf 2"
                },
                x + 256.,
                y + 273.,
                85.,
            );
        }
        let from = self.scores.index / PAGE * PAGE;
        let n = self.scores.visible.len();
        if n > 1 {
            for (step, edge) in [(-1, 347.), (1, 488.)] {
                self.button(
                    c,
                    Act::ChangeRun(step),
                    "",
                    "",
                    x + edge,
                    y + 246.,
                    46.,
                    38.,
                );
                // Die Schrift der Schaltflächen enthält keine Pfeile.
                let d = step as f32;
                let tip = vec2(x + edge + 27. + 4. * d, y + 265.);
                for dy in [-8., 8.] {
                    c.line(tip - vec2(d, 0.), tip + vec2(-8. * d, dy), 3., WHITE, 1.);
                }
            }
            let count = format!("{} / {}", self.scores.index + 1, n);
            let size = 16. * (80. / c.width(0, &count, 16.)).min(1.);
            c.mid(0, &count, x + 444., y + 271., size, ICE);
        }
        if n == 0 {
            c.label(
                if self.scores.all {
                    "Noch keine Fahrten"
                } else {
                    "Noch keine Bestzeit"
                },
                x,
                y + 342.,
                23.,
                ICE,
            );
        }
        for i in from..(from + PAGE).min(n) {
            let item = &self.scores.entries[self.scores.visible[i]];
            let selected = i == self.scores.index;
            let hover = self.buttons.len() == self.selected;
            let yy = y + 302. + (i - from) as f32 * 41.;
            self.buttons.push(Button {
                act: Act::PickRun(i),
                pos: vec2(x, yy),
                size: vec2(w, 39.),
            });
            if selected || hover {
                c.plate(x, yy, w, 39., if hover { 0x225d80 } else { 0x143c5c }, 0.95);
                c.plate(x, yy, 4., 39., if selected { MINT } else { FIRE }, 1.);
            }
            let rank = format!("{:02}", i + 1);
            let rank_size = 27. * (48. / c.width(1, &rank, 27.)).min(1.);
            c.big(
                &rank,
                x + 17.,
                yy + 29.,
                rank_size,
                if i == 0 { FIRE } else { ICE },
            );
            c.fit(&item.name, x + 72., yy + 28., 22., 207., WHITE);
            let tag = match item.origin {
                _ if item.imported => "IMPORT",
                Origin::BuiltIn => "DUELL",
                Origin::History => "FAHRT",
                Origin::Personal => "BESTZEIT",
                Origin::Import => "IMPORT",
            };
            c.right(
                0,
                tag,
                x + 374.,
                yy + 26.,
                15.,
                if selected { MINT } else { ICE },
            );
            c.right(1, &stamp(item.time), x + w - 11., yy + 29., 30., WHITE);
            c.rect(x, yy + 40., w, 1., ICE, 0.19);
        }
        let p = x + 614.;
        let top = y + 143.;
        let imported = self.scores.current().filter(|row| row.imported);
        let more = if imported.is_some() { 108. } else { 0. };
        let dx = more * 0.18;
        c.plate(p - 50. - dx, top, 488. + dx, 513. + more, DARK, 0.93);
        c.plate(p + 42., top, 488., 4., MINT, 1.);
        let tx = p + 68.;
        let width = 344.;
        c.label("GEIST UND ZEIT", tx, top + 49., 20., MINT);
        self.button(
            c,
            Act::Import,
            "IMPORTIEREN",
            "I",
            tx,
            top + 69.,
            width,
            50.,
        );
        c.fit(
            &format!("EXPORT   /   {}", self.name),
            tx,
            top + 171.,
            20.,
            width,
            ICE,
        );
        let one = self.single_export().map(Run::result);
        if let Some(time) = one {
            self.button(c, Act::Export, "FAHRT", "E", tx, top + 191., width, 50.);
            c.right(0, &stamp(time), tx + 273., top + 222., 20., WHITE);
        } else {
            c.fit(
                "Eigene Fahrt auswählen",
                tx + 7.,
                top + 224.,
                19.,
                width,
                ICE,
            );
        }
        self.button(
            c,
            Act::Pack(true),
            "ALLE BESTZEITEN",
            "B",
            tx,
            top + 252.,
            width,
            50.,
        );
        self.button(
            c,
            Act::Pack(false),
            "ALLE FAHRTEN",
            "A",
            tx,
            top + 313.,
            width,
            50.,
        );
        let has_import = self.scores.current().is_some_and(|row| row.imported);
        let status_width = if has_import && self.exported.is_some() {
            192.
        } else {
            width
        };
        if !self.error.is_empty() {
            c.fit(&self.error, tx, top + 408., 18., width, GOLD);
        } else if !self.scores.status.is_empty() {
            c.fit(&self.scores.status, tx, top + 408., 19., status_width, MINT);
        } else {
            c.fit(".gst   /   .gstpack", tx, top + 408., 18., width, ICE);
        }
        if let Some(row) = self.scores.current().filter(|row| row.imported) {
            c.rect(tx, top + 430., width, 1., ICE, 0.35);
            c.fit(
                &format!("IMPORTE   /   {}", row.name),
                tx,
                top + 465.,
                20.,
                width,
                GOLD,
            );
            self.button(
                c,
                Act::RemoveImport,
                "FAHRT LÖSCHEN",
                "ENTF",
                tx,
                top + 482.,
                width,
                48.,
            );
            self.button(
                c,
                Act::RemoveDriverImports,
                "ALLE VOM FAHRER LÖSCHEN",
                "X",
                tx,
                top + 541.,
                width,
                48.,
            );
        }
        if self.exported.is_some() && has_import {
            self.action(
                c,
                Act::OpenExports,
                "Ordner öffnen",
                tx + 206.,
                top + 408.,
                144.,
            );
        } else if self.exported.is_some() {
            self.button(
                c,
                Act::OpenExports,
                "ORDNER ÖFFNEN",
                "",
                tx,
                top + 431.,
                width,
                45.,
            );
        }
    }

    pub(super) fn removal_dialog(&mut self, c: &mut Canvas) {
        let Some((plan, all)) = &self.scores.confirm else {
            return;
        };
        let Some(row) = self.scores.current() else {
            return;
        };
        let n = plan.len();
        let title = if *all {
            format!("{n} {} LÖSCHEN?", if n == 1 { "IMPORT" } else { "IMPORTE" })
        } else {
            "FAHRT LÖSCHEN?".into()
        };
        let details = if *all {
            "Alle Strecken und Wetterlagen".to_owned()
        } else {
            let leg = if course::second_run() {
                "   /   Lauf 2"
            } else if course::slalom() {
                "   /   Lauf 1"
            } else {
                ""
            };
            format!(
                "{}   /   {}{}   /   {}",
                course::info().name,
                self.setup.weather.title(),
                leg,
                stamp(row.time)
            )
        };
        let x = c.w * 0.5 - 266.;
        let y = c.h * 0.5 - 153.;
        self.buttons.clear();
        c.rect(0., 0., c.w, c.h, DARK, 0.79);
        c.plate(x - 64., y, 605., 306., DARK, 1.);
        c.plate(x - 9., y, 605., 5., GOLD, 1.);
        c.fit(
            &format!("IMPORTE   /   {}", row.name),
            x,
            y + 49.,
            22.,
            530.,
            GOLD,
        );
        let size = 56. * (524. / c.width(1, &title, 56.)).min(1.);
        c.big(&title, x, y + 115., size, WHITE);
        c.fit(&details, x, y + 161., 23., 534., ICE);
        c.label(
            "Eigene Fahrten und mitgelieferte Geister bleiben.",
            x,
            y + 193.,
            18.,
            ICE,
        );
        self.button(c, Act::Back, "ABBRECHEN", "ESC", x, y + 222., 252., 52.);
        self.button(
            c,
            Act::ConfirmRemoval,
            "LÖSCHEN",
            "",
            x + 275.,
            y + 222.,
            250.,
            52.,
        );
    }
}

#[test]
fn import_removal_requires_confirmation_and_preserves_shared_duel() {
    fn wait(game: &mut Game) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
        while game.scores.busy() {
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
            game.score_update();
        }
        assert!(game.error.is_empty(), "{}", game.error);
    }
    let temp = crate::records::tests::Temp::new();
    let w = Weather::Original;
    Sport::Schi.during(|| {
        Track::Corviglia.during(|| {
            let import = |track: Track| {
                track.during(|| {
                    let run = Run::rival(w).unwrap();
                    let file = run.export_one(&temp.0, w).unwrap();
                    assert_eq!(Records::import_path(&temp.0, &file).unwrap().0, 1);
                })
            };
            import(Track::Corviglia);
            import(Track::Streif);
            let mut game = Game::new(false);
            game.records = Records::load_at(&temp.0, w);
            game.interactive = true;
            game.act(Act::Scores);
            let mut c = Canvas::new(1152, 720);
            game.draw(&mut c);
            assert!(game.buttons.iter().any(|b| b.act == Act::RemoveImport));
            assert!(game
                .buttons
                .iter()
                .any(|b| b.act == Act::RemoveDriverImports));
            game.key(Key::KeyX, None);
            wait(&mut game);
            game.draw(&mut c);
            assert_eq!(game.scores.confirm.as_ref().unwrap().0.len(), 2);
            assert_eq!(game.buttons.len(), 2);
            assert_eq!(game.buttons[game.selected].act, Act::Back);
            game.key(Key::KeyI, None);
            assert!(!game.take_import_request());
            game.key(Key::Escape, None);
            assert!(game.page == Page::Scores && !game.scores.confirming());
            game.key(Key::Delete, None);
            wait(&mut game);
            game.draw(&mut c);
            assert_eq!(game.scores.confirm.as_ref().unwrap().0.len(), 1);
            let yes = game
                .buttons
                .iter()
                .find(|b| b.act == Act::ConfirmRemoval)
                .unwrap();
            game.mouse(yes.pos + yes.size * 0.5);
            game.click();
            wait(&mut game);
            game.draw(&mut c);
            assert!(game.rival.is_some());
            assert!(!game.scores.current().unwrap().imported);
            assert!(game
                .buttons
                .iter()
                .all(|b| b.act != Act::RemoveImport && b.act != Act::RemoveDriverImports));
            assert_eq!(
                Records::plan_removal(&temp.0, crate::records::RIVAL, None)
                    .unwrap()
                    .len(),
                1
            );
            import(Track::Corviglia);
            game.act(Act::Scores);
            game.key(Key::KeyX, None);
            wait(&mut game);
            game.draw(&mut c);
            game.key(Key::ArrowDown, None);
            game.key(Key::Enter, None);
            wait(&mut game);
            assert_eq!(game.scores.status, "2 Importe gelöscht");
            assert!(Records::plan_removal(&temp.0, crate::records::RIVAL, None).is_err());
            assert!(game.rival.is_some());
        })
    });
}

#[test]
fn own_export_and_duel_selection_are_independent() {
    Sport::Schi.during(|| {
        Track::Corviglia.during(|| {
            let mut game = Game::new(false);
            let mut rider = Rider::new(0.);
            game.records.begin(&game.name, None);
            for _ in 0..50000 {
                rider.step(autopilot(&rider));
                game.records.record(&rider);
                if rider.done() {
                    break;
                }
            }
            assert!(rider.finished());
            // Das Testprofil hat absichtlich kein Schreibverzeichnis.
            assert!(game.records.finish(&rider).is_err());
            game.act(Act::Scores);
            assert_eq!(game.scores.visible.len(), 2);
            assert_eq!(game.rival.as_ref().unwrap().name(), crate::records::RIVAL);
            assert_eq!(game.single_export().unwrap().result(), rider.result());
            game.key(Key::ArrowRight, None);
            assert_eq!(game.rival.as_ref().unwrap().name(), game.name);
            game.act(Act::History(true));
            assert_eq!(game.single_export().unwrap().result(), rider.result());
            game.key(Key::ArrowLeft, None);
            game.act(Act::Duel);
            assert!(game.page == Page::Run);
            assert_eq!(
                game.records.previous_result(),
                game.rival.as_ref().map(Run::result)
            );
        })
    });
}
