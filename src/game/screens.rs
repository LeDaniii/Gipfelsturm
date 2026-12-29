use super::*;

impl Game {
    pub(super) fn music_label(&self) -> &'static str {
        match self.selected_music() {
            Song::KitzKocht => "B   Ganslern – Kitz kocht",
            Song::VentDuValais => "B   Nationale – Vent du Valais",
            Song::EngadinerSturm => "B   Corviglia – Engadiner Sturm",
            Song::Stahlkante => "B   Kandahar – Stahlkante",
            Song::Eisenwind => "B   Zauchensee – Eisenwind",
            Song::TamboursEclipse => "B   Les Tambours de l’Éclipse",
            Song::VolaSulleTofane => "B   Cortina – Vola sulle Tofane",
            Song::FjelletKaller => "B   Kvitfjell – Fjellet kaller",
            Song::AboveTheDivide => "B   Birds of Prey – Above the Divide",
            Song::TremaLaValle => "B   Stelvio – Trema la valle",
            Song::AlzaLaVoce => "B   Saslong – Alza la voce",
            Song::RufInsTal => "B   Lauberhorn – Ruf ins Tal",
            Song::Koana => "B   Wer geht heit hoam? (Koana!)",
            Song::Herzschlag => "B   Herzschlag am Hahnenkamm",
            Song::Mix1 => "B   Hundertvierzig    /    Mix 1",
            Song::Mix2 => "B   Hundertvierzig    /    Mix 2",
            Song::Off => "B   Musik aus",
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn button(
        &mut self,
        c: &mut Canvas,
        act: Act,
        label: &str,
        hint: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) {
        let focus = self.selected == self.buttons.len();
        self.buttons.push(Button {
            act,
            pos: vec2(x, y),
            size: vec2(w, h),
        });
        c.plate(
            x,
            y,
            w,
            h,
            if focus { FIRE } else { 0x0e2b45 },
            if focus { 1. } else { 0.87 },
        );
        if !focus {
            c.plate(x, y, 4., h, 0x6593ae, 0.64);
        }
        let size = h * 0.54;
        c.big(label, x + 25., y + h * 0.69, size, WHITE);
        c.right(
            0,
            hint,
            x + w - 16.,
            y + h * 0.61,
            16.,
            if focus { WHITE } else { ICE },
        );
    }
    fn action(&mut self, c: &mut Canvas, act: Act, txt: &str, x: f32, y: f32, w: f32) {
        let focus = self.selected == self.buttons.len();
        self.buttons.push(Button {
            act,
            pos: vec2(x, y - 26.),
            size: vec2(w, 36.),
        });
        if focus {
            c.plate(x - 6., y - 26., w, 36., FIRE, 0.97);
        }
        c.fit(txt, x + 7., y, 19., w - 16., WHITE);
    }
    fn race_modes(&mut self, c: &mut Canvas, x: f32, top: f32) {
        let trial = self.records.best(&self.name).map_or_else(
            || "Erste Bestzeit setzen".into(),
            |t| format!("Persönliche Bestzeit    {}", stamp(t)),
        );
        let season = if course::slalom() {
            format!("{} Slaloms   ·   Zwei Läufe pro Ort", course::SLALOMS.len())
        } else if ski() {
            format!("{} Abfahrten   ·   Ein Lauf pro Ort", course::ALL.len())
        } else {
            format!(
                "{} Abfahrten   ·   Der bessere Lauf zählt",
                course::ALL.len()
            )
        };
        let modes = [
            (Act::Solo, "ZEITFAHREN", trial, ""),
            (
                Act::Extra(Extra::Bots),
                "KI-RENNEN",
                self.extras.field.label(),
                "K",
            ),
            (Act::Extra(Extra::Championship), "WELTCUP", season, "W"),
        ];
        for (i, (act, mode, detail, key)) in modes.into_iter().enumerate() {
            let y = top + i as f32 * 87.;
            let focus = self.buttons.len() == self.selected;
            self.buttons.push(Button {
                act,
                pos: vec2(x, y),
                size: vec2(498., 77.),
            });
            let stripe = if i == 2 { GOLD } else { ICE };
            c.plate(x, y, 498., 77., if focus { FIRE } else { 0x102f4b }, 0.96);
            c.plate(x, y, 5., 77., if focus { WHITE } else { stripe }, 1.);
            c.big(mode, x + 28., y + 37., 36., WHITE);
            c.fit(
                &detail,
                x + 27.,
                y + 61.,
                18.,
                360.,
                if focus { WHITE } else { ICE },
            );
            let hint = if focus { "ENTER" } else { key };
            if !hint.is_empty() {
                c.right(
                    0,
                    hint,
                    x + 476.,
                    y + 45.,
                    18.,
                    if focus { WHITE } else { ICE },
                );
            }
        }
        let y = top + 263.;
        self.button(c, Act::Scores, "BESTZEITEN", "", x, y, 240., 55.);
        self.button(c, Act::Options, "OPTIONEN", "O", x + 258., y, 240., 55.);
    }

    pub(super) fn menu(&mut self, c: &mut Canvas) {
        let (w, h) = (c.w, c.h);
        let y = (h - 810.) * 0.5;
        let x = 72.;
        c.grad(0., 0., w * 0.36, h, 0x041831, 0.985, 0.89);
        c.grad(w * 0.36, 0., w * 0.28, h, 0x041831, 0.89, 0.);
        c.peak(x, y + 47., 33.);
        let info = course::info();
        if self.page != Page::Home {
            c.label(
                if ski() { "SCHI ALPIN" } else { "ALPINRODELN" },
                x + 63.,
                y + 72.,
                21.,
                WHITE,
            );
            c.rect(x + 208., y + 55., 2., 17., FIRE, 1.);
            c.label(&info.region.to_uppercase(), x + 227., y + 72., 21., ICE);
        }
        if self.page == Page::Home {
            let size = 116.;
            c.big("GIPFEL", x - 3., y + 205., size, WHITE);
            c.big(
                "STURM",
                x - 3. + c.width(1, "GIPFEL", size),
                y + 205.,
                size,
                FIRE,
            );
            let track_label = format!(
                "{}   /   {}   /   {}",
                info.name,
                info.town,
                course::metres(info.length as i32)
            );
            c.fit(&track_label, x + 138., y + 254., 22., 361., WHITE);
            let name = format!("{}   ·   Name ändern   [N]", self.name);
            c.plate(x + 3., y + 295., 9., 24., FIRE, 1.);
            c.fit(&name, x + 28., y + 315., 22., 395., WHITE);
            self.race_modes(c, x, y + 340.);
            if self.buttons.len() == self.selected {
                c.rect(x + 28., y + 322., 278., 2., FIRE, 1.);
            }
            self.buttons.push(Button {
                act: Act::Edit,
                pos: vec2(x, y + 282.),
                size: vec2(435., 52.),
            });
            let focused = self.selected == self.buttons.len();
            self.buttons.push(Button {
                act: Act::Courses,
                pos: vec2(x, y + 223.),
                size: vec2(494., 47.),
            });
            c.plate(
                x,
                y + 225.,
                122.,
                41.,
                if focused { FIRE } else { 0x234e72 },
                1.,
            );
            c.plate(x, y + 225., 4., 41., FIRE, 1.);
            c.mid(0, "T   STRECKE", x + 62., y + 253., 18., WHITE);
            self.action(c, Act::Music, self.music_label(), x, y + 701., 338.);
            self.action(
                c,
                Act::Sound,
                if self.muted {
                    "M   Ton aus"
                } else {
                    "M   Ton an"
                },
                x + 368.,
                y + 701.,
                130.,
            );
            c.rect(x, y + 721., 498., 1., ICE, 0.26);
            self.action(c, Act::Help, "F1   Hilfe", x, y + 757., 108.);
            c.label("F11   Vollbild", x + 183., y + 757., 19., ICE);
            self.action(c, Act::Quit, "Esc   Beenden", x + 360., y + 757., 148.);
            let focus = self.selected == self.buttons.len();
            self.buttons.push(Button {
                act: Act::Outfit,
                pos: vec2(w - 687., h - 69.),
                size: vec2(317., 40.),
            });
            c.plate(
                w - 687.,
                h - 69.,
                317.,
                40.,
                if focus { FIRE } else { DARK },
                0.95,
            );
            c.plate(w - 687., h - 69., 7., 40., self.look.paint(0), 1.);
            c.mid(0, "[F]   FAHRER & OUTFIT", w - 527., h - 42., 18., WHITE);
            let focus = self.selected == self.buttons.len();
            self.buttons.push(Button {
                act: Act::Showcase,
                pos: vec2(w - 348., h - 69.),
                size: vec2(291., 40.),
            });
            c.plate(
                w - 348.,
                h - 69.,
                291.,
                40.,
                if focus { FIRE } else { DARK },
                0.87,
            );
            c.mid(
                0,
                if self.sled_only {
                    "[C]   FAHRER ANZEIGEN"
                } else if ski() {
                    "[C]   SCHI ANSEHEN"
                } else {
                    "[C]   HOLZRODEL ANSEHEN"
                },
                w - 201.,
                h - 42.,
                18.,
                WHITE,
            );
            self.garage_badge(c);
            for (i, sport) in [Sport::Rodel, Sport::Schi].into_iter().enumerate() {
                let bx = x + 65. + i as f32 * 130.;
                let active = sport == self.sport && !course::slalom();
                let focus = self.selected == self.buttons.len();
                self.buttons.push(Button {
                    act: Act::Sport(sport),
                    pos: vec2(bx, y + 41.),
                    size: vec2(125., 48.),
                });
                c.plate(
                    bx,
                    y + 41.,
                    125.,
                    48.,
                    if active {
                        FIRE
                    } else if focus {
                        0x326894
                    } else {
                        0x173b5b
                    },
                    1.,
                );
                if focus {
                    c.plate(bx, y + 41., 5., 48., WHITE, 1.);
                }
                c.mid(
                    1,
                    if i == 0 { "RODEL" } else { "SCHI" },
                    bx + 62.,
                    y + 75.,
                    30.,
                    WHITE,
                );
            }
            let sl = Button {
                act: Act::Slalom,
                pos: vec2(x + 325., y + 41.),
                size: vec2(174., 48.),
            };
            let focus = self.selected == self.buttons.len();
            let color = if course::slalom() {
                FIRE
            } else if focus {
                0x326894
            } else {
                0x173b5b
            };
            c.plate(sl.pos.x, sl.pos.y, 174., 48., color, 1.);
            c.mid(1, "SLALOM   [L]", x + 412., y + 75., 30., WHITE);
            self.buttons.push(sl);
            return;
        }
        let title = match self.page {
            Page::Name => "FAHRERNAME",
            Page::Waiting => "KI-RENNEN",
            Page::Scores => "BESTZEITEN",
            Page::Help => "SO GEHT'S",
            _ => "",
        };
        c.big(title, x, y + 179., 85., WHITE);
        match self.page {
            Page::Help => {
                let staged = self.options.essig && ski() && !course::slalom();
                for (i, (key, what)) in [
                    ("T / P", "Strecke / Wetter und Ausrüstung"),
                    (
                        "A / D",
                        if staged {
                            "Mittlerer Carvingbogen"
                        } else if ski() {
                            "Zum Carven die Kante wechseln"
                        } else {
                            "Nach links oder rechts lenken"
                        },
                    ),
                    (
                        "W",
                        if course::slalom() {
                            "Slalomhocke, vor engen Torfolgen lösen"
                        } else if staged {
                            "Hocke, mit A oder D weit carven"
                        } else {
                            "Hocke auf Geraden, vor Kurven lösen"
                        },
                    ),
                    (
                        "S",
                        if staged {
                            "Bremsen, mit A oder D eng andriften"
                        } else if ski() && !course::slalom() {
                            "Bremsen, mit A oder D andriften"
                        } else if ski() {
                            "Zum Bremsen die Schi querstellen"
                        } else {
                            "Vor der Kurve bremsen und früh einlenken"
                        },
                    ),
                    if course::slalom() {
                        ("H", "Goldene Linie ein- oder ausblenden")
                    } else {
                        ("L", "Zum Slalom, nochmals L zur Streckenwahl")
                    },
                    if self.helmet_available() {
                        ("C / M", "Kamera inkl. Helmsicht / Ton umschalten")
                    } else {
                        ("C / M", "Kamera wechseln / Ton umschalten")
                    },
                    ("B / K", "Musik wechseln / KI-Rennen im Menü"),
                    ("R / G", "Werkstatt im Menü, Neustart im Solo / Geist"),
                    ("Esc", "Pause, Optionen und Rennen verlassen"),
                ]
                .iter()
                .enumerate()
                {
                    let yy = y + 222. + i as f32 * 29.;
                    c.big(key, x, yy, 30., WHITE);
                    c.label(what, x + 103., yy, 20., ICE);
                }
                for (i, line) in [
                    if course::slalom() {
                        "Beide Schi durchs Tor. Stangen darfst du wegdrücken."
                    } else {
                        "Shift vor der Kante verkürzt den Sprung."
                    },
                    "Jedes verpasste Tor kostet zwei Sekunden.",
                    if ski() {
                        "Vor Querwellen E antippen und die Beine einziehen."
                    } else {
                        "Bei einem Sturz ist dein Lauf sofort vorbei."
                    },
                    if course::slalom() {
                        "Shift halten zum Anschieben auf Geraden bis 40 km/h."
                    } else {
                        "Im Hauptmenü mit S zwischen Schi und Rodel wechseln."
                    },
                ]
                .iter()
                .enumerate()
                {
                    c.label(line, x, y + 501. + i as f32 * 29., 20., WHITE);
                }
                let details = format!(
                    "{}   /   {}   /   {} Höhenmeter   /   {} Tore",
                    info.town,
                    course::metres(info.length as i32),
                    info.start - info.finish,
                    info.gates.len()
                );
                c.label(
                    if course::slalom() {
                        &details
                    }else if crate::tour::active().is_some(){
                        "Streckenführung   ·   © OpenStreetMap-Mitwirkende, ODbL"
                    }else if kandahar(){
                        "DGM1 und DGM5   ·   Bayerische Vermessungsverwaltung – www.geodaten.bayern.de"
                    }else if stelvio() {
                        "Höhen Panza et al., CC BY 4.0   ·   © OpenStreetMap-Mitwirkende, ODbL"
                    } else if saslong() {
                        "Höhen Provinz Bozen, CC0   ·   © OpenStreetMap-Mitwirkende, ODbL"
                    } else if wengen() || corviglia() || nationale() {
                        "Höhen © swisstopo   ·   © OpenStreetMap-Mitwirkende, ODbL"
                    } else {
                        "Höhen © Land Tirol, CC BY 4.0  ·  © OpenStreetMap-Mitwirkende, ODbL"
                    },
                    x,
                    y + 625.,
                    16.,
                    ICE,
                );
                c.label(
                    if let Some(v)=crate::tour::active(){v.credit}else if kandahar() {
                        "Höhen bearbeitet, CC BY 4.0   ·   © OpenStreetMap-Mitwirkende, ODbL"
                    }else if stelvio(){"Stelvio und Valtellina    /    HR-DTM-5m    /    doi.org/10.5281/zenodo.18872933"}else if saslong() {
                        "Saslong und Dolomiten   /   Geländemodell Südtirol 2,5 m"
                    } else if nationale(){"Nationale und Wallis   /   swissALTI3D"} else if corviglia(){"Corviglia und Oberengadin   /   swissALTI3D"} else if wengen() {
                        "Lauberhorn und Berner Alpen   /   swissALTI3D"
                    } else {
                        "Hintertux Glacier view  ·  Tiia Monto  ·  CC BY-SA 3.0"
                    },
                    x,
                    y + 650.,
                    17.,
                    ICE,
                );
                c.label(
                    "Snow 01  ·  Rob Tuytel  ·  CC0     /     Barlow  ·  SIL OFL",
                    x,
                    y + 675.,
                    17.,
                    ICE,
                );
            }
            Page::Name => {
                c.label(
                    "Unter diesem Namen fährst du und speicherst deine Zeit.",
                    x,
                    y + 233.,
                    19.,
                    ICE,
                );
                field(c, &self.edit, x, y + 272., self.time);
                c.label(
                    "Bis zu 16 Zeichen    /    Entf leert das Feld",
                    x,
                    y + 374.,
                    19.,
                    ICE,
                );
                self.button(c, Act::Save, "ÜBERNEHMEN", "ENTER", x, y + 417., 470., 63.);
            }
            Page::Waiting => {
                let session = self.session.as_ref().unwrap();
                c.label("GEGNER   /   SCHWIERIGKEIT", x, y + 229., 18., ICE);
                c.fit(&session.computer.label(), x, y + 267., 31., 470., WHITE);
                c.label("STARTFELD", x, y + 328., 19., ICE);
                c.right(
                    0,
                    &format!("{}   /   {}", info.name, session.weather.title()),
                    x + 465.,
                    y + 328.,
                    21.,
                    WHITE,
                );
                for (i, p) in session.players.iter().enumerate() {
                    let yy = y + 365. + i as f32 * 32.;
                    c.plate(x, yy - 19., 10., 20., p.look.marker(p.id), 1.);
                    c.fit(&p.name, x + 28., yy, 23., 182., WHITE);
                    let [a, b, d] = p.tune.bytes();
                    c.fit(
                        &format!("{}   {a}/{b}/{d}", p.look.name()),
                        x + 222.,
                        yy,
                        17.,
                        137.,
                        ICE,
                    );
                    let who = if p.id == session.me { "DU" } else { "KI" };
                    c.right(
                        0,
                        if p.editing { "RÜSTET" } else { who },
                        x + 462.,
                        yy,
                        17.,
                        if p.editing { GOLD } else { ICE },
                    );
                }
                self.button(
                    c,
                    Act::Start,
                    "RENNEN STARTEN",
                    "ENTER",
                    x,
                    y + 619.,
                    470.,
                    58.,
                );
                self.garage_badge(c);
                self.action(c, Act::Courses, "T   Strecke wechseln", x, y + 711., 240.);
            }
            Page::Scores => {
                c.label(
                    &format!(
                        "{}    /    {}    /    Auf diesem PC",
                        info.name,
                        self.setup.weather.title()
                    ),
                    x,
                    y + 231.,
                    21.,
                    ICE,
                );
                let list = self.records.leaders();
                if list.is_empty() {
                    c.label("Noch keine Zeit eingetragen.", x, y + 322., 26., WHITE);
                    c.label(
                        "Wechselt den Namen, um euch am selben PC zu messen.",
                        x,
                        y + 360.,
                        19.,
                        ICE,
                    );
                }
                for (i, (name, time)) in list.iter().enumerate() {
                    let yy = y + 299. + i as f32 * 45.;
                    c.big(
                        &format!("{:02}", i + 1),
                        x,
                        yy,
                        32.,
                        if i == 0 { FIRE } else { ICE },
                    );
                    c.fit(name, x + 56., yy, 24., 267., WHITE);
                    c.right(1, &stamp(*time), x + 463., yy, 33., WHITE);
                    c.rect(x, yy + 12., 463., 1., ICE, 0.22);
                }
                self.button(c, Act::Solo, "ZEITFAHREN", "ENTER", x, y + 634., 470., 54.);
            }
            _ => {}
        }
        self.action(c, Act::Back, "Esc   Zurück", x, y + 759., 221.);
    }
    pub(super) fn pause(&mut self, c: &mut Canvas) {
        c.rect(0., 0., c.w, c.h, DARK, 0.73);
        let x = c.w * 0.5 - 239.;
        let y = c.h * 0.5 - 207.;
        c.big("PAUSE", x, y + 84., 78., WHITE);
        self.button(c, Act::Resume, "WEITER", "ENTER", x, y + 145., 464., 58.);
        let mut next = y + 213.;
        if !(self.cpu() && (self.r.out() || self.r.finished())) {
            self.button(c, Act::Solo, "NEUSTART", "R", x, next, 464., 58.);
            next += 68.;
        }
        self.button(c, Act::Options, "OPTIONEN", "O", x, next, 464., 58.);
        self.button(
            c,
            Act::Leave,
            "RENNEN VERLASSEN",
            "",
            x,
            next + 68.,
            464.,
            58.,
        );
    }
    pub(super) fn results(&mut self, c: &mut Canvas) {
        let x = 69.;
        let y = (c.h - 810.) * 0.5;
        c.grad(0., 0., c.w * 0.47, c.h, DARK, 0.99, 0.90);
        c.grad(c.w * 0.47, 0., c.w * 0.26, c.h, DARK, 0.90, 0.);
        c.peak(x, y + 65., 30.);
        c.label(
            &format!(
                "{}    /    {}    /    {}    /    {}",
                course::info().name.to_uppercase(),
                course::info().town.to_uppercase(),
                self.active_setup().weather.title().to_uppercase(),
                if self.r.out() { "STURZ" } else { "ZIEL" }
            ),
            x + 60.,
            y + 88.,
            20.,
            ICE,
        );
        if let Some(n) = &self.session {
            let mut list = n.players.clone();
            list.sort_by(|a, b| a.rider.standing(&b.rider));
            let place = list.iter().position(|p| p.id == n.me).unwrap_or_default() + 1;
            if self.r.out() {
                c.big("AUSGESCHIEDEN", x, y + 192., 83., WHITE);
            } else {
                c.big(&format!("PLATZ {place}"), x, y + 198., 106., WHITE);
            }
            c.label("FAHRER", x + 56., y + 262., 18., ICE);
            c.right(0, "MAX. KM/H", x + 329., y + 262., 18., ICE);
            c.right(0, "STRAFE", x + 438., y + 262., 18., ICE);
            c.right(0, "GESAMT", x + 605., y + 262., 18., ICE);
            for (i, p) in list.iter().enumerate() {
                let yy = y + 308. + i as f32 * 41.;
                if p.id == n.me {
                    c.plate(x - 9., yy - 28., 632., 36., FIRE, 0.87);
                }
                if !p.rider.out() {
                    c.big(&format!("{:02}", i + 1), x, yy, 31., WHITE);
                }
                c.fit(&p.name, x + 56., yy, 22., 177., WHITE);
                c.right(
                    0,
                    &format!("{:.1}", p.rider.top_speed * 3.6).replace('.', ","),
                    x + 329.,
                    yy,
                    21.,
                    WHITE,
                );
                c.right(
                    0,
                    &format!("+{:.0} s", p.rider.penalty),
                    x + 438.,
                    yy,
                    21.,
                    WHITE,
                );
                if p.rider.out() {
                    c.right(1, "DNF", x + 605., yy, 31., WHITE);
                } else {
                    c.right(1, &stamp(p.rider.result()), x + 605., yy, 33., WHITE);
                }
            }
            self.button(c, Act::Start, "REVANCHE", "ENTER", x, y + 633., 288., 54.);
            self.button(
                c,
                Act::Ready,
                "VORBEREITUNG",
                "",
                x + 312.,
                y + 633.,
                288.,
                54.,
            );
        } else if self.r.out() {
            c.big("AUSGESCHIEDEN", x, y + 212., 83., WHITE);
            c.plate(x, y + 245., 480., 5., FIRE, 1.);
            c.label("STURZ    /    KEINE WERTUNG", x + 4., y + 298., 22., GOLD);
            c.fit(section(self.r.s), x, y + 373., 31., 505., WHITE);
            c.label(
                &format!("{} von {} Toren passiert", self.r.next_gate, gates().len()),
                x,
                y + 418.,
                23.,
                ICE,
            );
            c.label(
                &format!("{:.0} km/h Spitze", self.r.top_speed * 3.6),
                x,
                y + 462.,
                23.,
                ICE,
            );
            self.button(c, Act::Solo, "NOCH EINMAL", "R", x, y + 601., 458., 63.);
        } else {
            c.big(&stamp(self.r.result()), x, y + 217., 121., WHITE);
            c.label(
                if self.personal {
                    "NEUE PERSÖNLICHE BESTZEIT"
                } else {
                    "GESAMTZEIT"
                },
                x + 4.,
                y + 263.,
                23.,
                if self.personal { MINT } else { ICE },
            );
            for (i, (label, value)) in [
                ("1. Zwischenzeit", stamp(self.splits[0])),
                ("2. Zwischenzeit", stamp(self.splits[1])),
                (
                    "Höchsttempo",
                    format!("{:.1} km/h", self.r.top_speed * 3.6).replace('.', ","),
                ),
                ("Fahrzeit", stamp(self.r.time)),
                (
                    "Tore verpasst",
                    format!("{}   /   +{:.0} s", self.r.missed, self.r.penalty),
                ),
                (
                    "Persönliche Bestzeit",
                    self.records
                        .best(&self.name)
                        .map(stamp)
                        .unwrap_or_else(|| "–".into()),
                ),
            ]
            .iter()
            .enumerate()
            {
                let yy = y + 320. + i as f32 * 46.;
                c.label(label, x, yy, 23., ICE);
                c.right(1, value, x + 458., yy, 34., WHITE);
                c.rect(x, yy + 12., 460., 1., ICE, 0.16);
            }
            self.button(c, Act::Solo, "NOCH EINMAL", "R", x, y + 601., 458., 63.);
        }
        self.action(c, Act::Back, "Esc   Hauptmenü", x, y + 753., 180.);
    }
    // Der nächste Durchlass, danach zwei kleinere Vorschauen. Das zeigt
    // auch den Doppelrhythmus, ohne den Blick auf die Stangen zu verdecken.
    fn slalom_guide(&self, c: &mut Canvas) {
        let r = &self.r;
        if r.next_gate == gates().len() {
            return;
        }
        let x = c.w - 317.;
        let y = c.h - 261.;
        c.plate(x, y, 262., 61., DARK, 0.91);
        for (i, g) in gates().iter().enumerate().skip(r.next_gate).take(3) {
            let j = i - r.next_gate;
            let color = if i.is_multiple_of(2) {
                0xf13930
            } else {
                0x1663c3
            };
            let side = g.x.signum();
            let (cx, h) = match j {
                0 => (x + 38., 47.),
                1 => (x + 180., 36.),
                _ => (x + 230., 30.),
            };
            let mid = vec2(cx, y + 30.);
            if j == 1 && gates()[r.next_gate].s - r.s <= r.speed * 0.18 {
                c.plate(
                    cx - h * 0.56 - 3.,
                    mid.y - h * 0.5 - 3.,
                    h * 1.12 + 6.,
                    h + 6.,
                    WHITE,
                    1.,
                );
            }
            c.plate(cx - h * 0.56, mid.y - h * 0.5, h * 1.12, h, color, 1.);
            for dy in [-1., 1.] {
                c.line(
                    mid + vec2(-side * 0.11, dy * 0.26) * h,
                    mid + vec2(side * 0.16, 0.) * h,
                    4.,
                    WHITE,
                    1.,
                );
            }
            if j == 0 {
                c.label(
                    if side < 0. { "LINKS" } else { "RECHTS" },
                    x + 75.,
                    if self.cup_session() { y + 36. } else { y + 27. },
                    16.,
                    WHITE,
                );
                if !self.cup_session() {
                    c.label(&format!("{:.0} m", g.s - r.s), x + 75., y + 47., 16., ICE);
                }
            }
        }
    }

    fn pace(&self, c: &mut Canvas) {
        let r = self.r;
        if r.time < 1. {
            return;
        }
        let (cap, point) = approach(r.s);
        let mut at = point;
        for i in 0..=48 {
            let s = r.s + 2. * i as f32;
            if limit(s) < limit(at) && s - point < 45. {
                at = s;
            }
        }
        let braking = r.speed > cap - 3.4 && r.speed > limit(at) + 0.35 && cap < 34.;
        let slip =
            slide(r.s, r.speed, r.tuck, r.brake) > 0.52 || r.ski_feedback().skid.abs() > 0.53;
        let corner = limit(at) < 29. && at - r.s < r.speed * 3.1;
        let icy = ice(r.s) > 0.28;
        let lip = lips()
            .into_iter()
            .find(|&at| at >= r.s && at - r.s < r.speed * 1.6);
        let mut turn = false;
        let (label, color) = if r.air > 0.14 {
            (format!("FLUGHÖHE    {:.1} m", r.air).replace('.', ","), ICE)
        } else if r.x.abs() > half_width(r.s) - 1.48 {
            ("TIEFSCHNEE".into(), GOLD)
        } else if let Some(at) =
            lip.filter(|&at| !braking || at - r.s < r.speed * r.press_window(at).max(0.62))
        {
            if r.flex() > 0.2 {
                ("KANTE DRÜCKEN".into(), 0x83ffc8)
            } else if r.shift > 0.6 {
                ("ZU FRÜH".into(), GOLD)
            } else if at - r.s < r.speed * r.press_window(at) {
                ("JETZT    [ SHIFT ]".into(), 0x83ffc8)
            } else {
                (format!("KANTE   {:.0} m    [ SHIFT ]", at - r.s), GOLD)
            }
        } else if slip && r.tuck > 0.4 {
            ("DRIFT   /   W LÖSEN".into(), FIRE)
        } else if corner || braking {
            turn = true;
            let side = if frame(at).curvature < 0. {
                "LINKS"
            } else {
                "RECHTS"
            };
            let action = if braking {
                "BREMSEN"
            } else if r.tuck > 0.45 {
                "W LÖSEN"
            } else {
                side
            };
            let text = format!("{action}    {:.0} km/h", limit(at) * 3.6);
            (text, if braking { FIRE } else { GOLD })
        } else if self.active_setup().weather.at(r.s).fresh > 0.28
            && (r.x - racing_line(r.s)).abs() > 3.5
        {
            ("LOCKERER SCHNEE".into(), GOLD)
        } else if icy {
            ("EIS    /    WENIG GRIP".into(), 0x75eaff)
        } else {
            return;
        };
        let (w, h) = (c.w, c.h);
        c.plate(w - 316., h - 248., 261., 42., DARK, 0.9);
        c.plate(w - 316., h - 248., 6., 42., color, 1.);
        if turn {
            let d = frame(at).curvature.signum();
            let start = vec2(w - 285., h - 227.);
            for dy in [-1., 1.] {
                c.line(
                    start + vec2(-4. * d, dy * 9.),
                    start + vec2(5. * d, 0.),
                    4.,
                    color,
                    1.,
                );
            }
        }
        c.mid(
            0,
            &label,
            if turn { w - 171. } else { w - 183. },
            h - 220.,
            20.,
            if color == FIRE { 0xff7855 } else { color },
        );
    }
    pub(super) fn hud(&self, c: &mut Canvas) {
        let (w, h) = (c.w, c.h);
        let r = self.r;
        if self
            .session
            .as_ref()
            .is_some_and(|n| self.grid.delay(n.me).is_none())
        {
            c.plate(36., 31., 234., 50., DARK, 0.9);
            c.label("AUS IN LAUF 1", 56., 63., 21., GOLD);
            return;
        }
        // Die Uhr sitzt am Rand, die Sicht auf Startstab und Piste bleibt frei.
        if self.phase == Phase::Countdown {
            let info = course::info();
            let discipline = if self.cup_session() {
                "WELTCUP"
            } else if self.cpu() {
                "KI-RENNEN"
            } else {
                "ZEITFAHREN"
            };
            let town = info.town.to_uppercase();
            let fs = 31. * (223. / c.width(1, &town, 31.).max(1.)).min(1.);
            c.plate(36., 31., 308., 65., DARK, 0.84);
            c.plate(36., 31., 61., 65., FIRE, 1.);
            c.mid(
                1,
                &format!("{:.0}", self.countdown.ceil().max(1.)),
                72.,
                81.,
                47.,
                WHITE,
            );
            c.big(&town, 115., 62., fs, WHITE);
            c.fit(
                &format!("{discipline}   ·   {}", info.name),
                115.,
                84.,
                16.,
                217.,
                ICE,
            );
            let hint = if course::slalom() {
                match (self.race_view, self.slalom_help) {
                    (RaceView::Chase, true) => "2× C   Helmkamera     H   Linie aus",
                    (RaceView::Chase, false) => "2× C   Helmkamera     H   Linie ein",
                    (RaceView::Near, true) => "C   Helmkamera     H   Linie aus",
                    (RaceView::Near, false) => "C   Helmkamera     H   Linie ein",
                    (RaceView::Helmet, true) => "C   Verfolger     H   Linie aus",
                    (RaceView::Helmet, false) => "C   Verfolger     H   Linie ein",
                }
            } else if self.helmet_available() {
                match self.race_view {
                    RaceView::Chase => "C   Nahansicht     2× C   Helmkamera",
                    RaceView::Near => "C   Zur Helmkamera",
                    RaceView::Helmet => "C   Zur Verfolgerkamera",
                }
            } else {
                "C   Kamera wechseln"
            };
            c.plate(36., 100., 308., 31., DARK, 0.74);
            c.fit(hint, 53., 121., 16., 278., ICE);
            return;
        }
        let timing_color = if r.time < 0.7 { MINT } else { FIRE };
        // Freie Sicht im Weltcup, auch in den beiden Außenansichten.
        // Die vollständige Wertung kommt nach dem Auslauf.
        if self.cup_session() && r.out() {
            c.plate(36., 31., 287., 50., DARK, 0.9);
            c.label("AUSGESCHIEDEN    /    DNF", 54., 63., 19., GOLD);
            return;
        }
        if (self.cup_session() || self.helmet() && self.session.is_none())
            && !r.finished()
            && self.phase == Phase::Racing
        {
            c.plate(36., 31., 202., 56., DARK, 0.78);
            c.plate(36., 31., 5., 56., timing_color, 1.);
            c.big(&stamp(r.time), 57., 70., 36., WHITE);
            if r.penalty > 0. {
                c.label(&format!("+{:.0} s", r.penalty), 174., 67., 19., GOLD);
            }
            c.plate(w - 227., 31., 185., 56., DARK, 0.78);
            c.right(
                1,
                &format!("{:.0}", r.speed * 3.6),
                w - 122.,
                73.,
                44.,
                WHITE,
            );
            c.label("km/h", w - 110., 68., 19., ICE);
            let width = if self.options.gate_counter {
                286.
            } else {
                212.
            };
            c.plate(36., h - 77., width, 44., DARK, 0.78);
            c.fit(section(r.s), 54., h - 48., 21., 174., WHITE);
            if self.options.gate_counter {
                c.right(
                    0,
                    &format!(
                        "{:02}/{}",
                        (r.next_gate + 1).min(gates().len()),
                        gates().len()
                    ),
                    303.,
                    h - 48.,
                    17.,
                    ICE,
                );
            }
            if course::slalom() && !self.slalom_help {
                self.slalom_guide(c);
            }
            self.race_feedback(c);
            return;
        }
        // Die Vorschau zeigt die nächsten 170 Meter in Fahrtrichtung.
        let assisted = course::slalom() && self.slalom_help;
        if self.phase == Phase::Racing && !r.finished() && !r.out() && !assisted {
            let base = vec2(162., h - 163.);
            let origin = frame(r.s);
            // Bei Spitzkehren die Vorschau etwas in den Kurvenausgang drehen.
            let rotation = (frame(r.s + 79.).angle - origin.angle) * 0.41;
            let (sin, cos) = rotation.sin_cos();
            let zoom = if course::slalom() { 3.2 } else { 1. };
            let path = |s: f32, x: f32| {
                let p = track(s, x) - origin.p;
                let lateral = p.dot(origin.right());
                let ahead = p.dot(origin.forward());
                base + zoom
                    * vec2(
                        (lateral * cos - ahead * sin) * 0.92,
                        -(ahead * cos + lateral * sin) * 0.9 - (s - r.s) * 0.3,
                    )
            };
            let end = (length() - r.s).min(170. / zoom);
            for (width, col, a) in [(5., 0x223e59, 1.), (0., 0xe7f5ff, 1.)] {
                for j in 0..(end / 5.).ceil() as usize {
                    let s = r.s + j as f32 * 5.;
                    let from = path(s, 0.);
                    let to = path((s + 5.).min(length()), 0.);
                    let over = (to - from).normalize_or_zero() * 0.72;
                    c.line(
                        from - over,
                        to + over,
                        1.88 * half_width(s) * zoom + width,
                        if width == 0. && ice(s) > 0.3 {
                            0x85e2ff
                        } else {
                            col
                        },
                        a,
                    );
                }
            }
            for (j, g) in gates().iter().enumerate().skip(r.next_gate) {
                if g.s > r.s + end && !crate::slalom::closed(g) {
                    break;
                }
                let col = if j % 2 == 0 { FIRE } else { 0x0067c8 };
                for side in [-1., 1.] {
                    let post = crate::slalom::post(g, side);
                    if post.s > r.s + end || post.s < r.s {
                        continue;
                    }
                    let p = path(post.s, post.x + side * post.half);
                    c.rect(p.x - 3.5, p.y - 4., 7., 8., col, 1.);
                }
            }
            if let Some(n) = &self.session {
                for p in &n.players {
                    if p.id != n.me && p.on_course() && (r.s..r.s + end).contains(&p.rider.s) {
                        let at = path(p.rider.s, p.rider.x);
                        c.plate(at.x - 4., at.y - 4., 8., 8., p.look.marker(p.id), 1.);
                    }
                }
            }
            let p = path(r.s, r.x);
            for (size, col) in [(14., DARK), (10., GOLD)] {
                c.polygon(
                    [
                        p - vec2(sin, cos) * size,
                        p + (vec2(cos, -sin) * 0.82 + vec2(sin, cos) * 0.72) * size,
                        p + vec2(sin, cos) * 0.42 * size,
                        p + (-vec2(cos, -sin) * 0.82 + vec2(sin, cos) * 0.72) * size,
                    ],
                    col,
                    1.,
                );
            }
        }
        if r.out() {
            let x = w * 0.5;
            c.plate(x - 230., h - 129., 460., 83., DARK, 0.96);
            c.plate(x - 230., h - 129., 7., 83., FIRE, 1.);
            c.mid(1, "AUSGESCHIEDEN", x, h - 86., 40., WHITE);
            c.mid(
                0,
                if r.done() {
                    "DNF    /    Die anderen fahren noch"
                } else {
                    "STURZ    /    KEINE WERTUNG"
                },
                x,
                h - 60.,
                17.,
                GOLD,
            );
        } else if !r.finished() {
            c.plate(41., h - 87., 297., 50., DARK, 0.89);
            c.plate(41., h - 87., 5., 50., FIRE, 1.);
            c.fit(section(r.s), 66., h - 54., 24., 249., WHITE);
            let mode = self.active_setup().weather;
            if mode != Weather::Original {
                c.plate(48., h - 121., 176., 31., DARK, 0.86);
                c.label(&mode.stage(r.s).to_uppercase(), 64., h - 99., 16., MINT);
            }
            if self.phase == Phase::Racing {
                if assisted {
                    let y = h - if mode == Weather::Original {
                        121.
                    } else {
                        155.
                    };
                    c.plate(48., y, 176., 31., DARK, 0.88);
                    c.label("[H]   TORHILFE", 64., y + 22., 16., GOLD);
                } else if course::slalom() {
                    self.slalom_guide(c);
                } else {
                    self.pace(c);
                }
            }
        }
        if self.cpu() && r.finished() {
            c.plate(w * 0.5 - 216., h - 142., 432., 44., DARK, 0.94);
            c.mid(
                0,
                "ENTER    Restliche KI-Fahrten vorspulen",
                w * 0.5,
                h - 114.,
                20.,
                MINT,
            );
        }
        let timer = stamp(r.time);
        c.plate(39., 33., 244., 100., DARK, 0.87);
        c.plate(39., 33., 6., 100., timing_color, 1.);
        c.label(
            if self.cup_session() {
                "WELTCUP"
            } else if self.cpu() {
                "KI-RENNEN"
            } else {
                "ZEITFAHREN"
            },
            80.,
            64.,
            18.,
            ICE,
        );
        c.big(&timer, 69., 115., 55., WHITE);
        if r.penalty > 0. {
            c.plate(34., 138., 165., 35., FIRE, 1.);
            c.mid(
                0,
                &format!("+{:.0} s  Strafe", r.penalty),
                120.,
                162.,
                20.,
                WHITE,
            );
        }
        let x = w * 0.5;
        let distance = format!("{:.0} m bis Ziel", length() - r.s);
        let bar = if self.options.gate_counter {
            304.
        } else {
            154.
        };
        let left = x - bar * 0.5;
        c.plate(left - 24., 33., bar + 48., 55., DARK, 0.81);
        if self.options.gate_counter {
            c.label(
                &format!(
                    "TOR  {:02} / {}",
                    (r.next_gate + 1).min(gates().len()),
                    gates().len()
                ),
                left,
                64.,
                19.,
                WHITE,
            );
            c.right(0, &distance, left + bar, 64., 19., ICE);
        } else {
            c.mid(0, &distance, x, 64., 19., ICE);
        }
        c.rect(left, 76., bar, 4., 0x668097, 1.);
        c.rect(left, 76., bar * r.s / length(), 4., FIRE, 1.);
        for s in splits() {
            c.rect(left - 1. + bar * s / length(), 74., 2., 8., WHITE, 1.);
        }
        if let Some(n) = &self.session {
            use crate::session::TimingPoint;
            let (point, standings) = n.standings();
            let header = match point {
                TimingPoint::Split(0) => "ZWISCHENZEIT 1",
                TimingPoint::Split(_) => "ZWISCHENZEIT 2",
                TimingPoint::Finish => "ZIELZEIT",
            };
            c.plate(w - 291., 33., 244., 26., DARK, 0.94);
            c.label(header, w - 278., 52., 15., ICE);
            c.right(0, "LIVE", w - 57., 52., 15., MINT);
            for (i, row) in standings.iter().enumerate() {
                let p = row.player;
                let yy = 62. + i as f32 * 35.;
                c.plate(
                    w - 291.,
                    yy,
                    244.,
                    32.,
                    if p.id == n.me { FIRE } else { DARK },
                    0.88,
                );
                if let Some(rank) = row.rank {
                    c.big(&rank.to_string(), w - 278., yy + 24., 25., WHITE);
                }
                c.fit(&p.name, w - 249., yy + 23., 18., 107., WHITE);
                let label = if let Some(time) = row.time {
                    worldcup::time(time)
                } else if p.rider.out() {
                    "DNF".into()
                } else if p.rider.time == 0. {
                    "Start".into()
                } else {
                    "unterwegs".into()
                };
                c.right(0, &label, w - 57., yy + 22., 15., WHITE);
            }
            let mut labels: Vec<Vec2> = Vec::new();
            for p in n.players.iter().rev() {
                let d = p.rider.s - r.s;
                if p.id == n.me || !p.on_course() || !(1.6..=82.).contains(&d) {
                    continue;
                }
                let pos = track(p.rider.s, p.rider.x)
                    + Vec3::Y * (if ski() { 2.02 } else { 1.59 } + p.rider.air);
                let pt = self.view.scene.vp * (pos - self.view.scene.eye.truncate()).extend(1.);
                if pt.w <= 0. {
                    continue;
                }
                let ndc = self
                    .view
                    .scene
                    .screen_ndc((pt.truncate() / pt.w).truncate());
                let mut at = ndc * vec2(w * 0.5, -h * 0.5) + vec2(x, h * 0.5);
                while labels
                    .iter()
                    .any(|other| (other.x - at.x).abs() < 131. && (other.y - at.y).abs() < 29.)
                {
                    at.y -= 30.;
                }
                let top = if at.x > w - 358. {
                    98. + 35. * standings.len() as f32
                } else if self.ttl > 0. || self.gate_flash > 0. {
                    190.
                } else {
                    142.
                };
                if at.y > top && at.x > 64. && at.x < w - 64. {
                    labels.push(at);
                    c.plate(at.x - 64., at.y - 27., 126., 25., DARK, 0.84);
                    c.plate(at.x - 64., at.y - 27., 5., 25., p.look.marker(p.id), 1.);
                    c.fit(&p.name, at.x - 51., at.y - 9., 15., 108., WHITE);
                }
            }
        } else {
            c.plate(w - 279., 33., 226., 65., DARK, 0.83);
            c.label("BESTZEIT", w - 252., 58., 16., ICE);
            let record = self
                .records
                .best(&self.name)
                .map(stamp)
                .unwrap_or_else(|| "–".into());
            c.big(&record, w - 257., 88., 34., WHITE);
            c.right(
                0,
                if self.ghost { "GEIST AN" } else { "GEIST AUS" },
                w - 64.,
                86.,
                14.,
                ICE,
            );
        }
        if r.out() {
            return;
        }
        c.plate(w - 289., h - 153., 222., 110., DARK, 0.90);
        c.right(
            1,
            &format!("{:.0}", r.speed * 3.6),
            w - 147.,
            h - 72.,
            93.,
            if r.speed * 3.6 >= 130. { GOLD } else { WHITE },
        );
        c.label("km/h", w - 134., h - 74., 24., ICE);
        for i in 0..21 {
            c.plate(
                w - 268. + i as f32 * 9.,
                h - 60.,
                6.,
                8.,
                if (i as f32) < r.speed * if course::slalom() { 1.28 } else { 0.52 } {
                    FIRE
                } else {
                    0x3e586c
                },
                1.,
            );
        }
        let stride = if course::slalom() {
            crate::slalom::Stride::new(&r)
        } else {
            Default::default()
        };
        let mode = if r.air > 0.03 {
            "IN DER LUFT"
        } else if r.flex() > 0.2 {
            "DRÜCKEN"
        } else if r.ski_feedback().skid.abs() > 0.44 {
            "DRIFT"
        } else if r.brake > 0.5 {
            if ski() {
                "QUERSTELLEN"
            } else {
                "BREMSE"
            }
        } else if stride.weight > 0.1 {
            if stride.poles > 0. {
                "STOCKSCHUB"
            } else {
                "SKATING"
            }
        } else if slide(r.s, r.speed, r.tuck, r.brake) > 0.4 {
            "DRIFT"
        } else if course::slalom() && r.rebound.amount > 0.60 {
            "RÜCKLAGE"
        } else if course::slalom() && r.tuck > 0.5 {
            "SLALOMHOCKE"
        } else if r.tuck > 0.5 {
            "HOCKE"
        } else if ski() && r.lean.abs() > 0.16 {
            "CARVING"
        } else {
            "GLEITEN"
        };
        c.plate(
            w - 208.,
            h - 188.,
            148.,
            31.,
            if r.brake > 0.5 { FIRE } else { DARK },
            0.86,
        );
        c.mid(0, mode, w - 132., h - 166., 17., WHITE);
        if (kandahar() && (2750. ..2970.).contains(&r.s)) || (corviglia() && r.s < 156.) {
            let percent = (-100. * frame(r.s).grade).clamp(0., 100.);
            c.plate(x - 157., h - 91., 314., 53., DARK, 0.91);
            c.label("GEFÄLLE", x - 129., h - 58., 20., WHITE);
            c.right(
                1,
                &format!("{percent:.0} %"),
                x + 123.,
                h - 51.,
                38.,
                if percent >= 75. { GOLD } else { MINT },
            );
            c.plate(x - 157., h - 41., 314. * percent * 0.01, 4., GOLD, 1.);
        }
        if saslong() || kandahar() || corviglia() || nationale() || crate::tour::active().is_some()
        {
            if let Some((distance, _)) = self
                .flight
                .result
                .filter(|&(_, at)| r.time >= at && r.time - at < 2.65)
            {
                c.plate(x - 181., h - 91., 362., 53., DARK, 0.91);
                let colors = if let Some(t) = crate::tour::active() {
                    [t.colors[0], WHITE, t.colors[1]]
                } else if corviglia() || nationale() {
                    [0xe82039, WHITE, 0xe82039]
                } else if kandahar() {
                    [0x168cdc, WHITE, 0x168cdc]
                } else {
                    [0x00a172, WHITE, 0xe4223b]
                };
                for (i, col) in colors.iter().enumerate() {
                    c.plate(x - 181. + i as f32 * 120.67, h - 41., 120.67, 4., *col, 1.);
                }
                c.fit(
                    if let Some(t) = crate::tour::active() {
                        t.jump_name
                    } else if nationale() {
                        "CRY D’ER"
                    } else if corviglia() {
                        "SEESPRUNG"
                    } else if kandahar() {
                        "SEILBAHNSPRUNG"
                    } else {
                        "KAMELBUCKEL"
                    },
                    x - 153.,
                    h - 58.,
                    19.,
                    202.,
                    WHITE,
                );
                c.right(1, &format!("{distance:.0} m"), x + 146., h - 51., 38., MINT);
            }
        }
        if (1.45..5.).contains(&r.time) && !corviglia() {
            c.plate(x - 276., h - 87., 557., 50., DARK, 0.86);
            c.label(
                if course::slalom() {
                    "A/D   Kurve    W   Hocke    S   Bremse    Shift   Anschieben    C   Kamera"
                } else {
                    "A/D   Lenken     W   Hocke     S   Bremse     Shift   Kante     C   Kamera"
                },
                x - 255.,
                h - 54.,
                17.,
                WHITE,
            );
        }
        if r.finished() {
            c.plate(x - 280., h * 0.29, 550., 94., DARK, 0.86);
            c.mid(
                1,
                &format!("ZIEL   {}", stamp(r.result())),
                x,
                h * 0.29 + 48.,
                48.,
                WHITE,
            );
            c.mid(0, "Die KI ist noch unterwegs", x, h * 0.29 + 77., 20., ICE);
        } else {
            self.race_feedback(c);
        }
    }
    pub(super) fn runout_hud(&self, c: &mut Canvas, run: &Runout) {
        c.plate(39., 33., 244., 100., DARK, 0.87);
        c.plate(39., 33., 6., 100., MINT, 1.);
        c.label("ZIELZEIT", 63., 63., 19., MINT);
        c.big(&stamp(self.r.result()), 61., 112., 46., WHITE);
        let speed = run.rider.speed.hypot(run.rider.vx) * 3.6;
        c.plate(c.w - 227., 33., 185., 56., DARK, 0.78);
        c.right(1, &format!("{speed:.0}"), c.w - 122., 75., 44., WHITE);
        c.label("km/h", c.w - 110., 70., 19., ICE);
        if self.phase == Phase::Racing && self.cpu() {
            c.plate(39., c.h - 80., 378., 42., DARK, 0.86);
            c.label(
                "ENTER    Restliche KI-Fahrten vorspulen",
                56.,
                c.h - 52.,
                18.,
                MINT,
            );
        }
    }

    fn race_feedback(&self, c: &mut Canvas) {
        // Seitlich unter der Zeit bleiben die Stangen und die Einfahrt frei.
        if ski() && !self.r.out() && (self.r.easing() || self.r.wave_ahead()) {
            let (label, color) = if self.r.easing() {
                ("ENTLASTET", MINT)
            } else {
                ("WELLE    [ E ]", GOLD)
            };
            let y = if self.cup_session() || self.helmet() && self.session.is_none() {
                94.
            } else if self.r.penalty > 0. {
                178.
            } else {
                139.
            };
            c.plate(39., y, 162., 31., DARK, 0.88);
            c.plate(39., y, 5., 31., color, 1.);
            c.label(label, 59., y + 22., 17., color);
        }
        if self.ttl > 0. || self.gate_flash > 0. {
            let x = c.w * 0.5;
            let count;
            let (message, warning) = if self.ttl > 0. {
                (self.feedback.as_str(), self.warning.is_some())
            } else {
                count = format!("TOR {:02}   /   {:02}", self.r.next_gate, gates().len());
                (count.as_str(), false)
            };
            if self.cup_session() {
                let color = if warning { 0xff794d } else { MINT };
                let y = if ski() && (self.r.easing() || self.r.wave_ahead()) {
                    132.
                } else {
                    94.
                };
                c.plate(36., y, 275., 36., DARK, 0.86);
                c.plate(36., y, 5., 36., color, 1.);
                c.fit(message, 54., y + 25., 19., 239., color);
                return;
            }
            c.plate(
                x - 177.,
                115.,
                348.,
                44.,
                if warning { 0xe23418 } else { DARK },
                0.91,
            );
            c.mid(1, message, x, 147., 30., if warning { WHITE } else { MINT });
        }
    }
}
fn field(c: &mut Canvas, txt: &str, x: f32, y: f32, time: f32) {
    c.rect(x, y, 476., 62., WHITE, 0.12);
    c.rect(x, y + 60., 476., 2., FIRE, 1.);
    c.label(txt, x + 17., y + 41., 29., WHITE);
    if time.fract() < 0.58 {
        c.rect(x + 19. + c.width(0, txt, 29.), y + 15., 2., 31., WHITE, 1.);
    }
}
