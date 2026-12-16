use super::*;

impl Game {
    pub(super) fn music_label(&self) -> &'static str {
        match self.music {
            1 => "B   Hundertvierzig    /    Mix 1",
            2 => "B   Hundertvierzig    /    Mix 2",
            _ => "B   Musik aus",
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
            self.button(c, Act::Solo, "ZEITFAHREN", "SOLO", x, y + 342., 456., 59.);
            self.button(
                c,
                Act::Host,
                "RENNEN ERSTELLEN",
                "LAN",
                x,
                y + 410.,
                456.,
                59.,
            );
            self.button(c, Act::Search, "BEITRETEN", "LAN", x, y + 478., 456., 59.);
            self.button(
                c,
                Act::Cup(CupAction::Open),
                if course::slalom() {
                    "SLALOM-WELTCUP"
                } else {
                    "BÜRO-WELTCUP"
                },
                "W   /   LAN",
                x,
                y + 546.,
                456.,
                59.,
            );
            c.plate(x, y + 546., 5., 59., GOLD, 1.);
            self.button(
                c,
                Act::Extra(Extra::Bots),
                "KI-RENNEN",
                "K",
                x,
                y + 614.,
                223.,
                54.,
            );
            self.button(
                c,
                Act::Scores,
                "BESTZEITEN",
                "",
                x + 234.,
                y + 614.,
                222.,
                54.,
            );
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
            self.action(c, Act::Music, self.music_label(), x, y + 706., 293.);
            self.action(
                c,
                Act::Sound,
                if self.muted {
                    "M   Ton aus"
                } else {
                    "M   Ton an"
                },
                x,
                y + 757.,
                127.,
            );
            self.action(c, Act::Help, "F1   Hilfe", x + 129., y + 757., 108.);
            c.label("F11   Vollbild", x + 253., y + 757., 19., ICE);
            self.action(c, Act::Quit, "Esc   Beenden", x + 388., y + 757., 148.);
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
                let bx = x + 65. + i as f32 * 105.;
                let active = sport == self.sport && !course::slalom();
                let focus = self.selected == self.buttons.len();
                self.buttons.push(Button {
                    act: Act::Sport(sport),
                    pos: vec2(bx, y + 41.),
                    size: vec2(99., 48.),
                });
                c.plate(
                    bx,
                    y + 41.,
                    99.,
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
                    bx + 49.,
                    y + 75.,
                    30.,
                    WHITE,
                );
            }
            let sl = Button {
                act: Act::Slalom,
                pos: vec2(x + 275., y + 41.),
                size: vec2(118., 48.),
            };
            let focus = self.selected == self.buttons.len();
            let color = if course::slalom() {
                FIRE
            } else if focus {
                0x326894
            } else {
                0x173b5b
            };
            c.plate(sl.pos.x, sl.pos.y, sl.size.x, 48., color, 1.);
            c.mid(1, "SLALOM [L]", x + 334., y + 75., 26., WHITE);
            self.buttons.push(sl);
            let bx = x + 542.;
            let focus = self.selected == self.buttons.len();
            c.plate(
                bx,
                y + 41.,
                134.,
                48.,
                if focus { FIRE } else { 0x0f5262 },
                1.,
            );
            c.plate(bx, y + 41., 4., 48., MINT, 1.);
            c.mid(1, "BIATHLON [4]", bx + 69., y + 75., 25., WHITE);
            self.buttons.push(Button {
                act: Act::Biathlon,
                pos: vec2(bx, y + 41.),
                size: vec2(134., 48.),
            });
            let bx = x + 399.;
            let focus = self.selected == self.buttons.len();
            c.plate(
                bx,
                y + 41.,
                137.,
                48.,
                if focus { FIRE } else { 0x18477d },
                1.,
            );
            c.plate(bx, y + 41., 4., 48., GOLD, 1.);
            c.mid(1, "SPRINGEN [5]", bx + 71., y + 75., 25., WHITE);
            self.buttons.push(Button {
                act: Act::Jump,
                pos: vec2(bx, y + 41.),
                size: vec2(137., 48.),
            });
            return;
        }
        let title = match self.page {
            Page::Name => "FAHRERNAME",
            Page::Search => "BEITRETEN",
            Page::Waiting if self.cpu() => "KI-RENNEN",
            Page::Waiting => "RENNLOBBY",
            Page::Scores => "BESTZEITEN",
            Page::Help => "SO GEHT'S",
            _ => "",
        };
        c.big(title, x, y + 179., 85., WHITE);
        match self.page {
            Page::Help => {
                for (i, (key, what)) in [
                    ("T / P", "Strecke / Wetter und Ausrüstung"),
                    (
                        "A / D",
                        if ski() {
                            "Zum Carven die Kante wechseln"
                        } else {
                            "Nach links oder rechts lenken"
                        },
                    ),
                    (
                        "W",
                        if course::slalom() {
                            "Slalomhocke, vor engen Torfolgen lösen"
                        } else {
                            "Hocke auf Geraden, vor Kurven lösen"
                        },
                    ),
                    (
                        "S",
                        if ski() {
                            "Zum Bremsen die Schi querstellen"
                        } else {
                            "Vor der Kurve bremsen und früh einlenken"
                        },
                    ),
                    if course::slalom() {
                        ("H", "Goldene Fahrspur ein- oder ausblenden")
                    } else {
                        ("L", "Zum Slalom, nochmals L zur Streckenwahl")
                    },
                    ("C / M", "Kamera wechseln / Ton umschalten"),
                    ("B / K", "Musik wechseln / KI-Rennen im Menü"),
                    ("R / G", "Werkstatt im Menü, Neustart im Solo / Geist"),
                    ("Esc", "Pause oder LAN-Ausstieg"),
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
                    "Bei einem Sturz ist dein Lauf sofort vorbei.",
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
            Page::Search => {
                c.label("IP-Adresse des Hosts", x, y + 225., 21., ICE);
                field(c, &self.addr, x, y + 242., self.time);
                self.button(
                    c,
                    Act::Connect,
                    "VERBINDEN",
                    "ENTER",
                    x,
                    y + 319.,
                    470.,
                    58.,
                );
                c.label("OFFENE RENNEN IM LAN", x, y + 445., 20., ICE);
                let rooms: Vec<_> = self
                    .discovery
                    .as_ref()
                    .map(|d| {
                        d.rooms
                            .iter()
                            .enumerate()
                            .filter(|(_, r)| {
                                r.phase == Phase::Lobby && r.players < lan::MAX_PLAYERS
                            })
                            .take(4)
                            .map(|(i, r)| {
                                (
                                    i,
                                    if r.cup {
                                        format!("Cup · {}", r.host)
                                    } else {
                                        r.host.clone()
                                    },
                                    r.players,
                                    format!("{} · {}", r.sport.name(), r.course.info().town),
                                    r.weather.title_for(r.course),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if rooms.is_empty() {
                    c.label("Suche läuft …", x, y + 490., 24., WHITE);
                    c.label(
                        "Alternativ oben die IP aus der Lobby eingeben.",
                        x,
                        y + 526.,
                        19.,
                        ICE,
                    );
                }
                for (j, (i, title, players, town, weather)) in rooms.iter().enumerate() {
                    self.button(
                        c,
                        Act::Room(*i),
                        &title.chars().take(12).collect::<String>(),
                        &format!("{town} · {weather}   {players} / 8"),
                        x,
                        y + 464. + j as f32 * 49.,
                        470.,
                        44.,
                    );
                }
            }
            Page::Waiting => {
                let net = self.net.as_ref().unwrap();
                let host = net.is_host();
                let count = net.players.len();
                let editing = net.players.iter().any(|p| p.editing);
                c.label(
                    if self.cpu() {
                        "GEGNER   /   SCHWIERIGKEIT"
                    } else if host {
                        "DEINE HOST-IP"
                    } else {
                        "VERBINDUNG ZU"
                    },
                    x,
                    y + 229.,
                    18.,
                    ICE,
                );
                c.fit(
                    if self.addresses.is_empty() {
                        "Lokales Netzwerk"
                    } else {
                        &self.addresses
                    },
                    x,
                    y + 267.,
                    31.,
                    575.,
                    WHITE,
                );
                c.label(&format!("FAHRER     {count} / 8"), x, y + 328., 19., ICE);
                if self.phase != Phase::Connecting {
                    c.right(
                        0,
                        &format!("{}   /   {}", info.name, net.weather.title()),
                        x + 465.,
                        y + 328.,
                        21.,
                        WHITE,
                    );
                }
                for (i, p) in net.players.iter().enumerate() {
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
                    let who = match (p.id == 0, p.id == net.me) {
                        (true, true) if self.cpu() => "DU",
                        (true, true) => "HOST   /   DU",
                        (true, false) => "HOST",
                        (false, true) => "DU",
                        _ => "",
                    };
                    c.right(
                        0,
                        if p.editing { "RÜSTET" } else { who },
                        x + 462.,
                        yy,
                        17.,
                        if p.editing { GOLD } else { ICE },
                    );
                }
                if host && count >= 2 && !editing {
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
                } else {
                    let t = if self.phase == Phase::Connecting {
                        "Verbindung wird aufgebaut …"
                    } else if editing {
                        "Abstimmung läuft …"
                    } else if host {
                        "Warte auf mindestens einen Mitfahrer …"
                    } else {
                        "Der Host startet das Rennen."
                    };
                    c.label(t, x, y + 651., 23., WHITE);
                }
                if self.phase == Phase::Lobby {
                    self.garage_badge(c);
                }
                if host {
                    self.action(c, Act::Courses, "T   Strecke wechseln", x, y + 711., 240.);
                }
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
        self.action(
            c,
            Act::Back,
            if self.page == Page::Waiting {
                "Esc   Lobby verlassen"
            } else {
                "Esc   Zurück"
            },
            x,
            y + 759.,
            221.,
        );
    }
    pub(super) fn pause(&mut self, c: &mut Canvas) {
        let net = self.page == Page::QuitRace;
        c.rect(0., 0., c.w, c.h, DARK, 0.73);
        let x = c.w * 0.5 - 239.;
        let y = c.h * 0.5 - 175.;
        c.big(
            if net { "AUSSTEIGEN?" } else { "PAUSE" },
            x,
            y + 65.,
            78.,
            WHITE,
        );
        if net {
            c.label(
                if self.net.as_ref().unwrap().is_host() {
                    "Als Host beendest du das Rennen für alle."
                } else {
                    "Das Rennen läuft weiter."
                },
                x,
                y + 111.,
                21.,
                ICE,
            );
        }
        self.button(c, Act::Resume, "WEITER", "ENTER", x, y + 145., 464., 58.);
        if !(net || self.cpu() && self.r.out()) {
            self.button(c, Act::Solo, "NEUSTART", "R", x, y + 213., 464., 58.);
        }
        self.button(
            c,
            Act::Leave,
            "RENNEN VERLASSEN",
            "",
            x,
            y + if net { 213. } else { 281. },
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
        if let Some(n) = &self.net {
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
            if n.is_host() {
                if list.len() > 1 {
                    self.button(c, Act::Start, "REVANCHE", "ENTER", x, y + 633., 288., 54.);
                }
                self.button(
                    c,
                    Act::Lobby,
                    "ZUR LOBBY",
                    "",
                    x + 312.,
                    y + 633.,
                    288.,
                    54.,
                );
            } else {
                c.label(
                    "Der Host kann die Revanche starten.",
                    x,
                    y + 661.,
                    22.,
                    WHITE,
                );
            }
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
                    y + 27.,
                    16.,
                    WHITE,
                );
                c.label(&format!("{:.0} m", g.s - r.s), x + 75., y + 47., 16., ICE);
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
        let slip = slide(r.s, r.speed, r.tuck, r.brake) > 0.52;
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
        } else if let Some(at) = lip.filter(|&at| !braking || at - r.s < r.speed * 0.62) {
            if r.flex() > 0.2 {
                ("KANTE DRÜCKEN".into(), 0x83ffc8)
            } else if r.shift > 0.6 {
                ("ZU FRÜH".into(), GOLD)
            } else if at - r.s < r.speed * 0.53 {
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
            .net
            .as_ref()
            .is_some_and(|n| self.grid.delay(n.me).is_none())
        {
            c.plate(w * 0.5 - 246., h - 129., 492., 83., DARK, 0.96);
            c.mid(1, "AUS IN LAUF 1", w * 0.5, h - 86., 40., WHITE);
            c.mid(
                0,
                if self.cpu() {
                    "Die KI fährt Lauf 2 automatisch zu Ende"
                } else {
                    "Lauf 2 läuft    /    Weiter am nächsten Hang"
                },
                w * 0.5,
                h - 60.,
                17.,
                GOLD,
            );
            return;
        }
        if self.phase == Phase::Countdown {
            let x = w * 0.5;
            let number = self.net.as_ref().map_or(0, |n| n.me);
            let col = self.view.looks[number as usize].marker(number);
            let title = if course::slalom() && self.cup_session() {
                format!(
                    "WELTCUP    /    LAUF {} VON 2",
                    if course::second_run() { 2 } else { 1 }
                )
            } else if let Some(net) = &self.net {
                format!(
                    "{}    /    {} FAHRER",
                    if self.cpu() {
                        "KI-RENNEN"
                    } else {
                        "LAN-RENNEN"
                    },
                    net.players.len()
                )
            } else {
                format!(
                    "ZEITFAHREN    /    {}",
                    crate::course::metres(length() as i32)
                )
            };
            c.plate(42., 35., 304., 75., DARK, 0.86);
            c.plate(42., 35., 6., 75., FIRE, 1.);
            let info = crate::course::info();
            let label = if course::slalom() {
                "SLALOM".into()
            } else {
                info.name.to_uppercase()
            };
            let fs = if wengen() { 36. } else { 43. };
            c.big(&label, 69., 77., fs, WHITE);
            c.fit(
                &info.town.to_uppercase(),
                82. + c.width(1, &label, fs),
                75.,
                20.,
                98.,
                ICE,
            );
            c.label(&title, 68., 97., 15., ICE);
            c.plate(w - 299., 35., 250., 55., DARK, 0.89);
            c.plate(w - 299., 35., 63., 55., col, 1.);
            c.mid(1, &format!("{:02}", number + 1), w - 268., 75., 37., WHITE);
            let name = self
                .net
                .as_ref()
                .and_then(|n| n.local())
                .map_or(&self.name, |p| &p.name);
            c.fit(name, w - 215., 70., 22., 145., WHITE);
            let y = h - 123.;
            c.plate(x - 210., y, 420., 80., DARK, 0.93);
            c.plate(x - 210., y, 94., 80., FIRE, 1.);
            c.mid(
                1,
                &format!("{:.0}", self.countdown.ceil().max(1.)),
                x - 163.,
                y + 64.,
                69.,
                WHITE,
            );
            if course::slalom() && self.slalom_help {
                c.big("GOLDENER SPUR FOLGEN", x - 98., y + 36., 27., GOLD);
            } else {
                c.big("BEREIT ZUM START", x - 93., y + 37., 32., WHITE);
            }
            c.label(
                if course::slalom() {
                    if self.slalom_help {
                        "A/D  Lenken    W  Hocke    H  Spur aus"
                    } else {
                        "A/D  Lenken    W  Hocke    H  Spur ein"
                    }
                } else if ski() {
                    "W   Hocke      A / D   Carven      S   Bremsen"
                } else {
                    "W   Hocke      A / D   Lenken      S   Bremse"
                },
                x - 93.,
                y + 61.,
                16.,
                ICE,
            );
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
                if g.s > r.s + end {
                    break;
                }
                let col = if j % 2 == 0 { FIRE } else { 0x0067c8 };
                for dx in [-g.half, g.half] {
                    let p = path(g.s, g.x + dx);
                    c.rect(p.x - 3.5, p.y - 4., 7., 8., col, 1.);
                }
            }
            if let Some(n) = &self.net {
                for p in &n.players {
                    if p.id != n.me && (r.s..r.s + end).contains(&p.rider.s) {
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
                    c.label("[H]   FAHRSPUR", 64., y + 22., 16., GOLD);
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
        c.plate(39., 33., 6., 100., FIRE, 1.);
        c.label(
            if self.cpu() {
                "KI-RENNEN"
            } else if self.net.is_some() {
                "LAN-RENNEN"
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
        c.plate(x - 180., 33., 350., 55., DARK, 0.81);
        c.label(
            &format!(
                "TOR  {:02} / {}",
                (r.next_gate + 1).min(gates().len()),
                gates().len()
            ),
            x - 151.,
            64.,
            19.,
            WHITE,
        );
        c.right(
            0,
            &format!("{:.0} m bis Ziel", length() - r.s),
            x + 149.,
            64.,
            19.,
            ICE,
        );
        c.rect(x - 156., 76., 304., 4., 0x668097, 1.);
        c.rect(x - 156., 76., 304. * r.s / length(), 4., FIRE, 1.);
        for s in splits() {
            c.rect(x - 157. + 304. * s / length(), 74., 2., 8., WHITE, 1.);
        }
        if let Some(n) = &self.net {
            let mut standings = n.players.clone();
            standings.sort_by(|a, b| a.rider.standing(&b.rider));
            for (i, p) in standings.iter().enumerate() {
                let yy = 35. + i as f32 * 35.;
                c.plate(
                    w - 291.,
                    yy,
                    244.,
                    32.,
                    if p.id == n.me { FIRE } else { DARK },
                    0.88,
                );
                if !p.rider.out() {
                    c.big(&(i + 1).to_string(), w - 278., yy + 24., 25., WHITE);
                }
                c.fit(&p.name, w - 249., yy + 23., 18., 121., WHITE);
                let delta = if p.rider.out() {
                    "DNF".into()
                } else if p.rider.finished() {
                    stamp(p.rider.result())
                } else if p.id == n.me {
                    "DU".into()
                } else {
                    format!("{:+.0} m", p.rider.s - r.s)
                };
                c.right(0, &delta, w - 57., yy + 22., 15., WHITE);
            }
            let mut labels: Vec<Vec2> = Vec::new();
            for p in standings.iter().rev() {
                let d = p.rider.s - r.s;
                if p.id == n.me || p.rider.out() || !(1.6..=82.).contains(&d) {
                    continue;
                }
                let pos = track(p.rider.s, p.rider.x)
                    + Vec3::Y * (if ski() { 2.02 } else { 1.59 } + p.rider.air);
                let pt = self.view.scene.vp * (pos - self.view.scene.eye.truncate()).extend(1.);
                let mut at =
                    (pt.truncate() / pt.w).truncate() * vec2(w * 0.5, -h * 0.5) + vec2(x, h * 0.5);
                while labels
                    .iter()
                    .any(|other| (other.x - at.x).abs() < 131. && (other.y - at.y).abs() < 29.)
                {
                    at.y -= 30.;
                }
                let top = if at.x > w - 358. {
                    71. + 35. * standings.len() as f32
                } else if self.ttl > 0. {
                    190.
                } else {
                    142.
                };
                if pt.w > 0. && at.y > top && at.x > 64. && at.x < w - 64. {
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
        if r.time < 5. && !corviglia() {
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
        if r.time < 0.7 {
            c.plate(x - 72., h * 0.255, 138., 62., DARK, 0.87);
            c.mid(1, "LOS!", x, h * 0.255 + 49., 53., MINT);
            c.plate(x - 72., h * 0.255 + 61., 138., 4., MINT, 1.);
        } else if r.finished() {
            c.plate(x - 280., h * 0.29, 550., 94., DARK, 0.86);
            c.mid(
                1,
                &format!("ZIEL   {}", stamp(r.result())),
                x,
                h * 0.29 + 48.,
                48.,
                WHITE,
            );
            c.mid(
                0,
                "Warte auf die anderen Fahrer …",
                x,
                h * 0.29 + 77.,
                20.,
                ICE,
            );
        } else if self.ttl > 0. {
            c.plate(
                x - 177.,
                115.,
                348.,
                44.,
                if self.warning.is_some() {
                    0xe23418
                } else {
                    DARK
                },
                0.91,
            );
            c.mid(
                1,
                &self.feedback,
                x,
                147.,
                30.,
                if self.warning.is_some() { WHITE } else { MINT },
            );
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
