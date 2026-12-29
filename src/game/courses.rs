use super::*;

impl Game {
    fn switch_list(&self) -> Track {
        if self.draft_course.is_slalom() {
            self.downhill
        } else if self.track.is_slalom() {
            self.track
        } else {
            Track::Schladming
        }
    }

    pub(super) fn may_select(&self) -> bool {
        self.page == Page::Home
            || (self.page == Page::Waiting
                && self.phase == Phase::Ready
                && !self.cup_session()
                && self.session.is_some())
    }
    pub(super) fn active_course(&self) -> Track {
        if let Some((track, _)) = self.cup_preview() {
            track
        } else if self.page == Page::Courses {
            self.draft_course
        } else {
            self.session.as_ref().map_or(self.track, |n| n.course)
        }
    }

    pub(super) fn course_key(&mut self, key: Key) -> bool {
        use Key::*;
        let slalom = self.draft_course.is_slalom();
        let list: &[Track] = if slalom {
            &course::SLALOMS
        } else {
            &course::ALL
        };
        let n = list.len();
        let rows = n.div_ceil(2);
        let k = list.iter().position(|&t| t == self.draft_course).unwrap();
        let action = match key {
            KeyL if ski() => Act::Preview(self.switch_list()),
            ArrowLeft | ArrowRight => Act::Preview(
                list[if k < rows {
                    (k + rows).min(n - 1)
                } else {
                    k - rows
                }],
            ),
            ArrowUp | KeyA => Act::Preview(list[(k + n - 1) % n]),
            ArrowDown | Tab | KeyD => Act::Preview(list[(k + 1) % n]),
            Enter | NumpadEnter | Space => Act::ConfirmTrack,
            _ => return false,
        };
        self.act(action);
        true
    }
    pub(super) fn close_courses(&mut self, apply: bool) {
        if apply && self.draft_course != self.track {
            let setup = self
                .garage
                .load(&self.name, self.draft_course, self.setup.weather);
            self.set_combo(self.draft_course, setup);
        }
        self.track.activate();
        self.go(if self.session.is_some() {
            Page::Waiting
        } else {
            Page::Home
        });
    }

    pub(super) fn course_menu(&mut self, c: &mut Canvas) {
        let x = 70.;
        let y = (c.h - 810.) * 0.5;
        let w = 754.;
        let spec = self.draft_course.info();
        c.grad(0., 0., 858., c.h, 0x04172a, 0.995, 0.935);
        c.grad(858., 0., 223., c.h, 0x04172a, 0.935, 0.);
        let slalom = self.draft_course.is_slalom();
        let list: &[Track] = if slalom {
            &course::SLALOMS
        } else {
            &course::ALL
        };
        let rows = list.len().div_ceil(2);
        c.peak(x, y + 47., 41.);
        c.big(
            if slalom {
                "SLALOM"
            } else if ski() {
                "ABFAHRT"
            } else {
                "RODELN"
            },
            x + 78.,
            y + 92.,
            75.,
            WHITE,
        );
        if self.session.is_some() {
            c.right(0, "KI-RENNEN", x + w, y + 91., 20., ICE);
        }
        let step = if slalom { 87. } else { 58. };
        let height = step - if slalom { 7. } else { 4. };
        for (i, dest) in list.iter().copied().enumerate() {
            let t = dest.info();
            let top = y + 133. + (i % rows) as f32 * step;
            let current = self.draft_course == dest;
            let act = Act::Preview(dest);
            let left = x + (i / rows) as f32 * 383.;
            let cell = 371.;
            let b = Button {
                act,
                pos: vec2(left, top),
                size: vec2(cell, height),
            };
            let hover = b.hit(self.cursor);
            self.buttons.push(b);
            let edge = if current {
                FIRE
            } else if hover {
                0x75b9df
            } else {
                0x244562
            };
            c.plate(left, top, cell, height, edge, 1.);
            c.plate(
                left + 3.,
                top + 3.,
                cell - 6.,
                height - 6.,
                if current {
                    0x143653
                } else if hover {
                    0x173550
                } else {
                    0x0b243c
                },
                1.,
            );
            c.plate(
                left,
                top,
                8.,
                height,
                if current { FIRE } else { 0x436681 },
                1.,
            );
            flag(c, left + 22., top + (height - 30.) * 0.5, dest);
            let (title, subtitle, size) = if slalom {
                (t.town, t.name, 31.)
            } else {
                (t.name, t.town, 26.)
            };
            let distance = course::metres(t.length as i32);
            let name_x = left + 83.;
            let distance_x = left + cell - 16.;
            let available = distance_x - c.width(1, &distance, 27.) - 16. - name_x;
            let title = title.to_uppercase();
            let title_size = (size * available / c.width(1, &title, size)).min(size);
            c.big(
                &title,
                name_x,
                top + if slalom { 37. } else { 26. },
                title_size,
                WHITE,
            );
            c.fit(
                subtitle,
                name_x + 1.,
                top + if slalom { 61. } else { 46. },
                if slalom { 19. } else { 17. },
                available - 1.,
                ICE,
            );
            c.right(
                1,
                &distance,
                distance_x,
                top + height * 0.5 + 9.,
                27.,
                if current { WHITE } else { ICE },
            );
        }
        if slalom {
            let left = x + 383.;
            let top = y + 394.;
            c.plate(left, top, 371., 80., 0x102c45, 1.);
            c.plate(left, top, 7., 80., GOLD, 1.);
            c.big(
                if self.draft_course.floodlit() {
                    "FLUTLICHT"
                } else {
                    "TAGESLICHT"
                },
                left + 23.,
                top + 50.,
                29.,
                GOLD,
            );
        }
        c.label("HÖHENPROFIL", x, y + 511., 19., ICE);
        c.right(
            0,
            &format!(
                "{} Tore    ·    {} Höhenmeter",
                spec.gates.len(),
                spec.start - spec.finish
            ),
            x + w,
            y + 511.,
            19.,
            WHITE,
        );
        let scale = 50. / (spec.start - spec.finish) as f32;
        let graph = |s: f32| vec2(x + w * s / spec.length, y + 528. - frame(s).p.y * scale);
        for i in 0..140 {
            let a = graph(spec.length * i as f32 / 140.);
            let b = graph(spec.length * (i + 1) as f32 / 140.);
            c.rect(
                a.x,
                a.y,
                w / 140. + 0.5,
                (y + 586. - a.y).max(0.),
                0x4788b9,
                0.26,
            );
            c.line(a, b, 3., WHITE, 1.);
        }
        for at in spec.splits {
            let p = graph(at);
            c.rect(p.x - 1., p.y, 2., y + 586. - p.y, FIRE, 1.);
            c.plate(p.x - 4., p.y - 5., 9., 10., FIRE, 1.);
        }
        c.label(
            &format!("Start   {}", course::metres(spec.start)),
            x,
            y + 612.,
            19.,
            ICE,
        );
        c.right(
            0,
            &format!("Ziel   {}", course::metres(spec.finish)),
            x + w,
            y + 612.,
            19.,
            ICE,
        );
        c.fit(spec.highlights, x, y + 646., 21., w, WHITE);
        self.selected = self.buttons.len();
        self.button(
            c,
            Act::ConfirmTrack,
            "ÜBERNEHMEN",
            "ENTER",
            x,
            y + 672.,
            325.,
            61.,
        );
        self.button(c, Act::Back, "ZURÜCK", "ESC", x + 340., y + 672., 180., 61.);
        if ski() {
            let b = Button {
                act: Act::Preview(self.switch_list()),
                pos: vec2(x + 535., y + 672.),
                size: vec2(219., 61.),
            };
            let color = if b.hit(self.cursor) {
                0x326894
            } else {
                0x153961
            };
            c.plate(b.pos.x, b.pos.y, b.size.x, b.size.y, color, 1.);
            c.big(
                if slalom { "ABFAHRT" } else { "SLALOM" },
                b.pos.x + 25.,
                b.pos.y + 42.,
                33.,
                WHITE,
            );
            c.right(0, "L", b.pos.x + b.size.x - 16., b.pos.y + 37., 16., ICE);
            self.buttons.push(b);
        }
        let px = c.w - 510.;
        c.plate(px, c.h - 133., 448., 88., 0x041c34, 0.9);
        c.plate(px, c.h - 133., 7., 88., FIRE, 1.);
        c.label(
            &format!("{}   /   {}", spec.region, spec.country).to_uppercase(),
            px + 29.,
            c.h - 104.,
            17.,
            ICE,
        );
        c.fit(
            &section(spec.preview).to_uppercase(),
            px + 24.,
            c.h - 60.,
            34.,
            397.,
            WHITE,
        );
    }
}
fn flag(c: &mut Canvas, x: f32, y: f32, t: Track) {
    match t {
        Track::Lauberhorn
        | Track::Corviglia
        | Track::Nationale
        | Track::Adelboden
        | Track::WengenSlalom => {
            c.rect(x + 5., y - 4., 37., 37., 0xde2131, 1.);
            c.rect(x + 12., y + 11., 23., 7., WHITE, 1.);
            c.rect(x + 20., y + 3., 7., 23., WHITE, 1.);
        }
        Track::Saslong | Track::Stelvio | Track::Cortina | Track::Eclipse | Track::Campiglio => {
            let first = if t == Track::Eclipse {
                0x17449b
            } else {
                0x00a172
            };
            for (i, color) in [first, WHITE, 0xe4223b].iter().enumerate() {
                c.rect(x + i as f32 * 16., y, 16., 30., *color, 1.);
            }
        }
        Track::Kandahar => {
            for (row, color) in [0x10141d, 0xe72030, 0xffcb16].into_iter().enumerate() {
                c.rect(x, y + row as f32 * 10., 47., 10., color, 1.);
            }
        }
        Track::Beaver => {
            c.rect(x, y, 48., 30., WHITE, 1.);
            for k in 0..7 {
                c.rect(x, y + k as f32 * 60. / 13., 48., 30. / 13., 0xc92741, 1.);
            }
            c.rect(x, y, 21., 16., 0x19346d, 1.);
            for k in 0..5 {
                for j in 0..4 {
                    c.rect(
                        x + 2. + k as f32 * 3.9,
                        y + 1.6 + j as f32 * 3.8,
                        1.5,
                        1.5,
                        WHITE,
                        1.,
                    );
                }
            }
        }
        Track::Kvitfjell => {
            c.rect(x, y, 48., 30., 0xce1438, 1.);
            for (size, col) in [(9., WHITE), (5., 0x002868)] {
                c.rect(x + 16. - size / 2., y, size, 30., col, 1.);
                c.rect(x, y + 15. - size / 2., 48., size, col, 1.);
            }
        }
        Track::Levi => {
            c.rect(x, y, 48., 30., WHITE, 1.);
            c.rect(x + 13., y, 8., 30., 0x003580, 1.);
            c.rect(x, y + 11., 48., 8., 0x003580, 1.);
        }
        Track::Streif
        | Track::Zauchensee
        | Track::Schladming
        | Track::Ganslern
        | Track::Flachau => {
            c.rect(x, y, 47., 30., 0xe4223b, 1.);
            c.rect(x, y + 10., 47., 10., WHITE, 1.);
        }
    }
}
