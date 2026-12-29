#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod alpen;
mod baeume;
mod huette;

mod adelboden;
mod audience;
mod audio;
mod beaver;
mod bots;
mod campiglio;
mod clouds;
mod cortina;
mod corviglia;
mod course;
mod cup;
mod eclipse;
mod flachau;
mod game;
mod ganslern;
mod geometry;
mod gpu;
mod graphics;
mod kandahar;
mod kit;
mod kitzbuehel;
mod kvitfjell;
mod levi;
mod look;
mod nationale;
mod pointer;
mod profile;
mod race;
mod records;
mod rodel;
mod saslong;
mod schladming;
mod session;
#[cfg(test)]
mod ski_gate_tests;
mod slalom;
mod sport;
mod start;
mod stelvio;
mod streif;
mod tour;
mod ui;
mod view;
mod weather;
mod wengen;
mod wengen_slalom;
mod zauchensee;

use game::Game;
use gpu::Gpu;
use graphics::Quality;
use race::Input;
use std::{collections::HashSet, sync::Arc, time::Instant};
use ui::Canvas;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, Window, WindowId},
};

struct Play {
    window: Arc<Window>,
    pointer: pointer::Pointer,
    gpu: Gpu,
    canvas: Canvas,
    game: Game,
    keys: HashSet<KeyCode>,
    press_buffer: f32,
    ease_buffer: f32,
    last: Instant,
    smoke: bool,
    frames: usize,
}
#[derive(Default)]
struct App {
    play: Option<Play>,
    graphics: Option<Quality>,
    smoke: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.play.is_some() {
            return;
        }
        let mut size = PhysicalSize::new(1920u32, 1080u32);
        let mut fullscreen = None;
        if let Some(m) = el.primary_monitor() {
            let scr = m.size();
            if scr == size && !self.smoke {
                fullscreen = Some(Fullscreen::Borderless(Some(m)));
            } else if scr.width < size.width || scr.height < size.height {
                let scale = (scr.width as f32 / 1984.).min(scr.height as f32 / 1170.);
                size.width = (1920. * scale) as u32;
                size.height = (1080. * scale) as u32;
            }
        }
        let attrs = Window::default_attributes()
            .with_title("Gipfelsturm · Alpinrennen")
            .with_window_icon(
                winit::window::Icon::from_rgba(
                    include_bytes!(concat!(env!("OUT_DIR"), "/logo.rgba")).to_vec(),
                    64,
                    64,
                )
                .ok(),
            )
            .with_inner_size(size)
            .with_fullscreen(fullscreen)
            .with_min_inner_size(PhysicalSize::new(800, 450))
            .with_visible(false);
        let window = Arc::new(el.create_window(attrs).expect("Spielfenster"));
        let size = window.inner_size();
        eprintln!("Spielfenster: {} × {}", size.width, size.height);
        let canvas = Canvas::new(size.width, size.height);
        let mut game = Game::new(!self.smoke);
        if let Some(q) = self.graphics {
            game.set_graphics_quality(q);
        }
        let gpu = pollster::block_on(Gpu::new(
            Some(window.clone()),
            size.width,
            size.height,
            &canvas,
            game.graphics_quality(),
        ))
        .expect("Grafikstart");
        game.render_quality = gpu.quality();
        if !self.smoke && std::env::args().any(|arg| arg == "--helmkamera") {
            game.select_helmet();
        }
        if !self.smoke && std::env::args().any(|arg| arg == "--outfit") {
            game.key(KeyCode::KeyF, None);
        }
        if !self.smoke && std::env::args().any(|arg| arg == "--strecken") {
            game.key(KeyCode::KeyT, None);
        }
        if !self.smoke && std::env::args().any(|arg| arg == "--wetter") {
            game.key(KeyCode::KeyP, None);
        }
        if !self.smoke && std::env::args().any(|arg| arg == "--weltcup") {
            game.key(KeyCode::KeyW, None);
        }
        if !self.smoke && std::env::args().any(|arg| arg == "--werkstatt") {
            game.key(KeyCode::KeyR, None);
        }
        if !self.smoke && std::env::args().any(|arg| arg == "--ki") {
            game.key(KeyCode::KeyK, None);
        }
        let pointer = pointer::Pointer::new(&window, game.cursor_visible());
        window.set_visible(!self.smoke);
        self.play = Some(Play {
            window,
            pointer,
            gpu,
            canvas,
            game,
            keys: HashSet::new(),
            press_buffer: 0.,
            ease_buffer: 0.,
            last: Instant::now(),
            smoke: self.smoke,
            frames: 0,
        });
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, evt: WindowEvent) {
        let Some(p) = &mut self.play else { return };
        p.pointer.observe(&evt);
        match evt {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(sz) if sz.width > 0 && sz.height > 0 => {
                p.gpu.resize(sz.width, sz.height);
                p.canvas.resize(sz.width, sz.height);
            }
            WindowEvent::Focused(false) if !p.smoke => {
                p.keys.clear();
                p.press_buffer = 0.;
                p.ease_buffer = 0.;
                p.game.focus_lost();
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    if event.state == ElementState::Pressed {
                        p.keys.insert(k);
                        // Beim Fokuswechsel meldet winit bereits gehaltene Tasten
                        // erneut. Keine zweite Menüaktion (z. B. Esc → Weiter).
                        if is_synthetic {
                            return;
                        }
                        // Kurze Tastendrücke auch zwischen zwei Simulationsschritten mitnehmen.
                        if !course::slalom()
                            && !event.repeat
                            && matches!(k, KeyCode::ShiftLeft | KeyCode::ShiftRight)
                        {
                            p.press_buffer = 0.07;
                        }
                        if !event.repeat && k == KeyCode::KeyE {
                            p.ease_buffer = 0.07;
                        }
                        if !event.repeat || k == KeyCode::Backspace {
                            if k == KeyCode::F11 {
                                let fs = if p.window.fullscreen().is_some() {
                                    None
                                } else {
                                    Some(Fullscreen::Borderless(None))
                                };
                                p.window.set_fullscreen(fs);
                            } else {
                                p.game.key(k, event.text.as_deref());
                            }
                        }
                    } else {
                        p.keys.remove(&k);
                    }
                }
            }
            WindowEvent::DroppedFile(path) if !p.smoke => p.game.import_file(path),
            WindowEvent::CursorLeft { .. } => p.game.mouse_left(),
            WindowEvent::CursorMoved { position, .. } => {
                let size = p.window.inner_size();
                p.game.mouse(glam::vec2(
                    position.x as f32 * p.canvas.w / size.width as f32,
                    position.y as f32 * p.canvas.h / size.height as f32,
                ));
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => p.game.click(),
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => p.game.release(),
            WindowEvent::RedrawRequested => {
                use KeyCode::*;
                let now = Instant::now();
                let dt = now.duration_since(p.last).as_secs_f32().min(0.25);
                p.last = now;
                let down = |k| p.keys.contains(&k);
                let input = Input {
                    // Ein Impuls pro Tastendruck. Auch über eine Landung
                    // hinweg darf gehaltenes E die Knie nicht erneut anziehen.
                    ease: p.ease_buffer > 0.,
                    press: p.press_buffer > 0. || down(ShiftLeft) || down(ShiftRight),
                    ..p.game.steering_input(down)
                };
                p.press_buffer = (p.press_buffer - dt).max(0.);
                p.ease_buffer = (p.ease_buffer - dt).max(0.);
                if p.smoke {
                    match p.frames {
                        0 => p.game.key(KeyT, None),
                        1 => p.game.key(ArrowLeft, None),
                        2 | 4 => p.game.key(Enter, None),
                        8 => p.game.preview(2822.),
                        22 => p.game.key(Escape, None),
                        // Im Pausenbild einmal MSAA ausschalten und wiederherstellen.
                        23 => p.game.set_graphics_quality(Quality::Low),
                        24 => {
                            p.game
                                .set_graphics_quality(self.graphics.unwrap_or_default());
                            p.game.key(Enter, None);
                        }
                        27 => p.game.key(Escape, None),
                        28 => p.game.key(ArrowDown, None),
                        29 => p.game.key(ArrowDown, None),
                        30 => p.game.key(Enter, None),
                        31 => p.game.key(KeyT, None),
                        32 => p.game.key(ArrowLeft, None),
                        33 => p.game.key(Enter, None),
                        35 | 39 => p.game.key(KeyP, None),
                        36 => p.game.key(ArrowRight, None),
                        37 => p.game.key(Digit2, None),
                        38 => p.game.key(Enter, None),
                        40 => p.game.key(KeyZ, None),
                        41 => p.game.key(Escape, None),
                        43 => p.game.key(KeyW, None),
                        45 => p.game.key(Escape, None),
                        47 => p.game.key(KeyR, None),
                        48 => p.game.key(ArrowRight, None),
                        49 | 51 | 53 => p.game.key(Enter, None),
                        50 => p.game.key(KeyK, None),
                        55 => p.game.key(Escape, None),
                        57 => {
                            el.exit();
                            return;
                        }
                        _ => {}
                    }
                }
                p.gpu.set_quality(p.game.graphics_quality());
                p.game.render_quality = p.gpu.quality();
                p.game.update(dt, input);
                p.game.draw(&mut p.canvas);
                p.gpu.sync_course();
                let v = &p.game.view;
                if p.window.is_minimized() != Some(true) {
                    p.gpu.show(&v.scene, &v.mesh, &p.canvas, v.s);
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(16));
                }
                p.frames += 1;
            }
            _ => {}
        }
        let dialog = p.game.take_import_request();
        if dialog {
            let file = rfd::FileDialog::new()
                .set_parent(p.window.as_ref())
                .set_title("Fahrt oder Fahrtenpaket importieren")
                .add_filter("Gipfelsturm", &["gst", "gstpack"])
                .pick_file();
            p.keys.clear();
            p.last = Instant::now();
            if let Some(path) = file {
                p.game.import_file(path);
            }
        }
        p.pointer.sync(&p.window, p.game.cursor_visible(), dialog);
        if p.game.done {
            el.exit();
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(p) = &self.play {
            if p.smoke {
                let id = p.window.id();
                el.set_control_flow(winit::event_loop::ControlFlow::Poll);
                self.window_event(el, id, WindowEvent::RedrawRequested);
            } else {
                p.window.request_redraw();
            }
        }
    }
}
fn captures(quality: Quality) {
    std::fs::create_dir_all("captures").unwrap();
    let mut c = Canvas::new(1440, 810);
    let gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, quality)).unwrap();
    let mut game = Game::new(false);
    game.render_quality = gpu.quality();
    for (i, s) in [-1., 0., 178., 388., 628., 2518., 3173.]
        .into_iter()
        .enumerate()
    {
        if i == 1 {
            game.key(KeyCode::Enter, None);
        }
        if s > 0. {
            game.preview(s);
        }
        game.draw(&mut c);
        let v = &game.view;
        gpu.capture(&format!("captures/v{i}.png"), &v.scene, &v.mesh, &c, v.s);
    }
    let mut home = Game::new(false);
    home.key(KeyCode::KeyC, None);
    home.draw(&mut c);
    let v = &home.view;
    gpu.capture("captures/Holzrodel.png", &v.scene, &v.mesh, &c, v.s);
    let mut help = Game::new(false);
    help.key(KeyCode::F1, None);
    help.draw(&mut c);
    let v = &help.view;
    gpu.capture("captures/Hilfe.png", &v.scene, &v.mesh, &c, v.s);
    let mut solo = Game::new(false);
    solo.preview_result();
    solo.draw(&mut c);
    let v = &solo.view;
    gpu.capture("captures/Zeitfahren.png", &v.scene, &v.mesh, &c, v.s);
    let mut start = Game::new(false);
    start.draw(&mut c);
    start.key(KeyCode::Enter, None);
    for _ in 0..43 {
        start.update(0.04, Input::default());
    }
    for name in ["StartSolo", "StartNah"] {
        start.draw(&mut c);
        let v = &start.view;
        gpu.capture(&format!("captures/{name}.png"), &v.scene, &v.mesh, &c, v.s);
        start.key(KeyCode::KeyC, None);
    }
    let mut outfits = Game::new(false);
    for i in 0..4 {
        for (pose, angle, zoom) in [
            ("Outfit", 2.5, false),
            ("Detail", 2.84, true),
            ("Ruecken", 0.48, false),
            ("Profil", std::f32::consts::FRAC_PI_2, false),
            ("Rueckennummer", 0.0, true),
            ("Dreiviertel", 2.24, true),
        ] {
            outfits.preview_outfit(i, angle, zoom);
            outfits.draw(&mut c);
            let v = &outfits.view;
            gpu.capture(
                &format!("captures/{pose}{i}.png"),
                &v.scene,
                &v.mesh,
                &c,
                v.s,
            );
        }
    }
    // Inspect the waist, the rope grip and the bib in the three extreme poses.
    for i in [1, 3] {
        for (pose, angle, lean, tuck, brake) in [
            ("Hocke", 0.15, 0., 1., 0.),
            ("HockeProfil", 1.24, 0., 1., 0.),
            ("Kurve", 0.18, -1., 0.23, 0.),
            ("Bremsen", -0.36, 0.86, 0., 1.),
        ] {
            outfits.preview_outfit(i, angle, false);
            outfits.draw(&mut c);
            let v = &mut outfits.view;
            let rider = race::Rider {
                s: v.s,
                speed: 32.,
                lean,
                tuck,
                brake,
                ..Default::default()
            };
            v.mesh.v.clear();
            v.mesh.i.clear();
            v.mesh.translucent.clear();
            v.model(&rider, 0, 1.3, true, true, false);
            gpu.capture(
                &format!("captures/{pose}{i}.png"),
                &v.scene,
                &v.mesh,
                &c,
                v.s,
            );
        }
    }
    outfits.preview_outfit(1, 2.52, true);
    for key in [
        KeyCode::ArrowDown,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
        KeyCode::ArrowLeft,
        KeyCode::ArrowLeft,
    ] {
        outfits.key(key, None);
    }
    outfits.draw(&mut c);
    let v = &outfits.view;
    gpu.capture("captures/Zielflagge.png", &v.scene, &v.mesh, &c, v.s);
    outfits.key(KeyCode::Enter, None);
    outfits.preview(370.);
    outfits.draw(&mut c);
    let v = &outfits.view;
    gpu.capture("captures/OutfitRennen.png", &v.scene, &v.mesh, &c, v.s);
    outfits.preview_result();
    outfits.draw(&mut c);
    let v = &outfits.view;
    gpu.capture("captures/OutfitZiel.png", &v.scene, &v.mesh, &c, v.s);
    let mut tour = Game::new(false);
    for marker in [
        63., 105., 148., 211., 270., 349., 370., 407., 445., 475., 499., 550., 585., 688., 763.,
        875., 1051., 1182., 1311., 1408., 1514., 1614., 1807., 1975., 2219., 2398., 2479., 2531.,
        2570., 2677., 2773., 2831., 2947., 2964., 3047., 3112., 3195.,
    ] {
        tour.preview(marker);
        tour.draw(&mut c);
        let v = &tour.view;
        gpu.capture(
            &format!("captures/Abschnitt{marker}.png"),
            &v.scene,
            &v.mesh,
            &c,
            v.s,
        );
    }
    let mut near = Game::new(false);
    near.preview(201.);
    near.key(KeyCode::KeyC, None);
    for marker in [288., 592., 1651., 2534., 3052.] {
        near.preview(marker);
        near.draw(&mut c);
        let v = &near.view;
        gpu.capture(
            &format!("captures/Nah{marker}.png"),
            &v.scene,
            &v.mesh,
            &c,
            v.s,
        );
    }
    let mut full = Game::new(false);
    full.preview_start(&mut c, |v, c, name| {
        gpu.capture(&format!("captures/{name}.png"), &v.scene, &v.mesh, c, v.s);
    });
    game.preview_ai(&mut c, |v, c, name| {
        gpu.capture(&format!("captures/{name}.png"), &v.scene, &v.mesh, c, v.s);
    });
}
fn downhill_pictures(quality: Quality) {
    let saslong = course::saslong();
    let stelvio = course::stelvio();
    let kandahar = course::kandahar();
    let corviglia = course::corviglia();
    let nationale = course::nationale();
    let tour = crate::tour::active();
    let prefix = if let Some(v) = tour {
        v.slug
    } else if nationale {
        "Cr"
    } else if corviglia {
        "Cor"
    } else if kandahar {
        "K"
    } else if stelvio {
        "B"
    } else if saslong {
        "S"
    } else {
        "W"
    };
    std::fs::create_dir_all("captures").unwrap();
    let mut c = Canvas::new(1440, 810);
    let mut gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, quality)).unwrap();
    let mut game = Game::new(false);
    game.render_quality = gpu.quality();
    game.key(KeyCode::KeyT, None);
    game.draw(&mut c);
    gpu.capture(
        "captures/Streckenauswahl.png",
        &game.view.scene,
        &game.view.mesh,
        &c,
        game.view.s,
    );
    game.key(KeyCode::Enter, None);
    game.draw(&mut c);
    gpu.capture(
        if let Some(t) = tour {
            match t.slug {
                "beaver" => "captures/Beaver.png",
                "kvitfjell" => "captures/Kvitfjell.png",
                "cortina" => "captures/Cortina.png",
                "eclipse" => "captures/Courchevel.png",
                _ => "captures/Zauchensee.png",
            }
        } else if nationale {
            "captures/Crans.png"
        } else if corviglia {
            "captures/StMoritz.png"
        } else if kandahar {
            "captures/Garmisch.png"
        } else if stelvio {
            "captures/Bormio.png"
        } else if saslong {
            "captures/Saslong.png"
        } else {
            "captures/Wengen.png"
        },
        &game.view.scene,
        &game.view.mesh,
        &c,
        game.view.s,
    );
    game.key(KeyCode::Enter, None);
    let mut tour_markers = vec![0., 40., 110.];
    let markers: &[f32] = if let Some(v) = tour {
        let info = course::info();
        for (at, _, _) in info.ramps {
            tour_markers.extend([at - 33., at + 11.]);
        }
        for at in v.arches {
            tour_markers.push(at - 38.);
        }
        for (at, _, _) in v.bends {
            tour_markers.push(at - 47.);
        }
        tour_markers.extend([info.length - 97., info.length - 39., info.preview]);
        tour_markers.sort_by(f32::total_cmp);
        &tour_markers
    } else if nationale {
        &[
            0., 28., 93., 133., 241., 352., 481., 585., 605., 676., 805., 927., 972., 1031., 1079.,
            1109., 1131., 1211., 1390., 1500., 1570., 1598., 1660., 1774., 1888., 1979., 2109.,
            2216., 2282., 2307., 2351., 2411., 2578., 2710., 2835., 2940., 3012., 3050., 3195.,
            3330., 3425., 3502., 3566., 3595.,
        ]
    } else if corviglia {
        &[
            0., 8., 33., 66., 92., 137., 159., 201., 267., 325., 371., 453., 539., 614., 678.,
            715., 804., 856., 943., 1060., 1180., 1291., 1367., 1406., 1424., 1543., 1620., 1689.,
            1886., 1957., 2111., 2162., 2248., 2355., 2462., 2504., 2610., 2694., 2780., 2870.,
            2950., 3039.,
        ]
    } else if kandahar {
        &[
            0., 62., 155., 204., 251., 311., 417., 478., 574., 728., 839., 924., 973., 1012.,
            1140., 1295., 1450., 1580., 1682., 1855., 1997., 2075., 2115., 2149., 2206., 2240.,
            2303., 2353., 2440., 2536., 2611., 2662., 2698., 2728., 2744., 2777., 2808., 2825.,
            2835., 2886., 2938., 2980., 3027., 3120., 3180., 3221., 3255., 3287., 3325.,
        ]
    } else if stelvio {
        &[
            0., 38., 86., 170., 212., 248., 302., 415., 570., 680., 736., 880., 948., 974., 1042.,
            1140., 1172., 1370., 1450., 1540., 1620., 1682., 1770., 1853., 1912., 1930., 1967.,
            1991., 2011., 2048., 2136., 2218., 2320., 2480., 2605., 2728., 2860., 2980., 3060.,
            3118., 3156., 3199., 3242.,
        ]
    } else if saslong {
        &[
            0., 46., 156., 275., 407., 486., 703., 835., 899., 1060., 1270., 1468., 1511., 1555.,
            1650., 1690., 1711., 1730., 1747., 1764., 1785., 1808., 1837., 1870., 1932., 2085.,
            2161., 2250., 2371., 2490., 2538., 2735., 2867., 2895., 2920., 3002., 3095., 3138.,
            3220., 3295., 3364., 3417., 3441.,
        ]
    } else {
        &[
            0., 43., 201., 322., 404., 660., 1030., 1365., 1410., 1468., 1496., 1515., 1611.,
            1750., 1990., 2056., 2102., 2152., 2250., 2295., 2315., 2336., 2347., 2360., 2460.,
            2770., 3030., 3245., 3410., 3478., 3700., 3797., 3950., 4126., 4250., 4360., 4440.,
            4475.,
        ]
    };
    for &marker in markers {
        if marker > 0. {
            game.preview(marker);
        }
        game.draw(&mut c);
        let v = &game.view;
        gpu.capture(
            &format!("captures/{prefix}{marker}.png"),
            &v.scene,
            &v.mesh,
            &c,
            v.s,
        );
    }
    game.preview_result();
    game.draw(&mut c);
    gpu.capture(
        &format!("captures/{prefix}Ziel.png"),
        &game.view.scene,
        &game.view.mesh,
        &c,
        game.view.s,
    );
    let mut full = Game::new(false);
    full.preview_start(&mut c, |v, c, name| {
        gpu.capture(
            &format!("captures/{prefix}{name}.png"),
            &v.scene,
            &v.mesh,
            c,
            v.s,
        );
    });
    let mut race = Game::new(false);
    race.preview_ai(&mut c, |v, c, name| {
        gpu.capture(
            &format!("captures/KI{prefix}{name}.png"),
            &v.scene,
            &v.mesh,
            c,
            v.s,
        );
    });
    if let Some(v) = tour {
        let mut menu = Game::new(false);
        menu.key(KeyCode::KeyT, None);
        menu.draw(&mut c);
        gpu.capture(
            &format!("captures/{}Auswahl.png", v.slug),
            &menu.view.scene,
            &menu.view.mesh,
            &c,
            menu.view.s,
        );
        return;
    }
    let mut change = Game::new(false);
    change.key(KeyCode::KeyT, None);
    for _ in course::ALL {
        change.key(KeyCode::ArrowDown, None);
        change.draw(&mut c);
        gpu.sync_course();
        let name = match course::active() {
            course::Track::Streif => "StreifAuswahl",
            course::Track::Lauberhorn => "WengenAuswahl",
            course::Track::Saslong => "SaslongAuswahl",
            course::Track::Stelvio => "StelvioAuswahl",
            course::Track::Kandahar => "KandaharAuswahl",
            course::Track::Corviglia => "CorvigliaAuswahl",
            course::Track::Nationale => "NationaleAuswahl",
            course::Track::Beaver => "BeaverAuswahl",
            course::Track::Kvitfjell => "KvitfjellAuswahl",
            course::Track::Cortina => "CortinaAuswahl",
            course::Track::Eclipse => "CourchevelAuswahl",
            course::Track::Zauchensee => "ZauchenseeAuswahl",
            course::Track::Schladming => "SchladmingAuswahl",
            course::Track::Ganslern => "GanslernAuswahl",
            course::Track::Campiglio => "CampiglioAuswahl",
            course::Track::Levi => "LeviAuswahl",
            course::Track::Adelboden => "AdelbodenAuswahl",
            course::Track::WengenSlalom => "WengenSlalomAuswahl",
            course::Track::Flachau => "FlachauAuswahl",
        };
        gpu.capture(
            &format!("captures/{name}.png"),
            &change.view.scene,
            &change.view.mesh,
            &c,
            change.view.s,
        );
    }
}
fn weather_pictures(quality: Quality) {
    std::fs::create_dir_all("captures").unwrap();
    let mut c = Canvas::new(1440, 810);
    let gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, quality)).unwrap();
    for (i, w) in weather::OPTIONS.iter().enumerate() {
        let mut game = Game::new(false);
        game.key(KeyCode::KeyP, None);
        for _ in 0..i {
            game.key(KeyCode::ArrowRight, None);
        }
        let mut capture = |game: &mut Game, suffix: &str| {
            game.draw(&mut c);
            let v = &game.view;
            gpu.capture(
                &format!("captures/Wetter{i}{suffix}.png"),
                &v.scene,
                &v.mesh,
                &c,
                v.s,
            );
        };
        capture(&mut game, "");
        if *w == weather::Weather::Alpine {
            for tag in ["Nebel", "Schnee"] {
                for _ in 0..120 {
                    game.update(0.05, crate::race::Input::default());
                }
                capture(&mut game, tag);
            }
        }
        game.key(KeyCode::Enter, None);
        if *w == weather::Weather::Ice {
            capture(&mut game, "Menü");
            let mut race = Game::new(false);
            race.key(KeyCode::KeyP, None);
            for _ in 0..i {
                race.key(KeyCode::ArrowRight, None);
            }
            race.key(KeyCode::Enter, None);
            let mut prepare_grid = Canvas::new(1440, 810);
            race.preview_ai(&mut prepare_grid, |v, c, tag| {
                if matches!(tag, "Vorbereitung" | "Ziel" | "Starthaus") {
                    gpu.capture(
                        &format!("captures/Wetter{i}{tag}.png"),
                        &v.scene,
                        &v.mesh,
                        c,
                        v.s,
                    );
                }
            });
        }
        game.preview(384.);
        capture(&mut game, "Fahrt");
        if *w == weather::Weather::Alpine {
            for (p, name) in [(0.46, "Mitte"), (0.86, "Tal")] {
                game.preview(course::length() * p);
                capture(&mut game, name);
            }
        }
    }
}
fn main() {
    let has = |s: &str| std::env::args().any(|a| a == s);
    if has("--lichtmodell") {
        geometry::daylight::export().expect("Lichtmodell");
        return;
    }
    let graphics = Quality::from_args(std::env::args().skip(1));
    let quality = graphics.unwrap_or_default();
    if let Some(track) = course::SLALOMS.into_iter().find(|&t| {
        (t == course::Track::Schladming && (has("--slalom") || has("--schladming-bilder")))
            || has(&format!(
                "--{}",
                tour::venue(t).unwrap().slug.replace('_', "-")
            ))
    }) {
        track.activate();
        sport::Sport::Schi.activate();
    }
    if has("--slalom-bilder") {
        use winit::keyboard::KeyCode;
        std::fs::create_dir_all("captures/Slalom").unwrap();
        sport::Sport::Schi.activate();
        course::Track::Schladming.activate();
        let mut c = Canvas::new(1440, 810);
        let mut gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, quality)).unwrap();
        let mut shot = |g: &mut Game, name: &str| {
            g.draw(&mut c);
            gpu.sync_course();
            gpu.capture(
                &format!("captures/Slalom/{name}.png"),
                &g.view.scene,
                &g.view.mesh,
                &c,
                g.view.s,
            );
        };
        let mut menu = Game::new(false);
        menu.key(KeyCode::KeyL, None);
        menu.key(KeyCode::ArrowDown, None);
        shot(&mut menu, "Auswahl");
        menu.key(KeyCode::Enter, None);
        menu.key(KeyCode::KeyK, None);
        menu.key(KeyCode::KeyW, None);
        shot(&mut menu, "Weltcup");
        for track in course::SLALOMS {
            track.activate();
            let mut game = Game::new(false);
            let suffix = tour::venue(track).unwrap().slug;
            game.preview(1.);
            shot(&mut game, &format!("{suffix}-Start"));
            game.preview(track.info().preview);
            shot(&mut game, suffix);
            game.preview(track.info().length - 46.);
            shot(&mut game, &format!("{suffix}-Ziel"));
        }
        return;
    }
    if has("--schladming-bilder") {
        std::fs::create_dir_all("captures").unwrap();
        let mut c = Canvas::new(1440, 810);
        let gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, quality)).unwrap();
        let mut game = Game::new(false);
        if has("--folge") {
            std::fs::create_dir_all("target/Tempo").unwrap();
            let samples = game.preview_speed(&mut c, |v, c, index| {
                gpu.capture(
                    &format!("target/Tempo/{index:04}.png"),
                    &v.scene,
                    &v.mesh,
                    c,
                    v.s,
                );
            });
            std::fs::write("target/Tempo/Fahrton.pcm", bytemuck::cast_slice(&samples)).unwrap();
            return;
        }
        let shot = |g: &mut Game, c: &mut Canvas, name: &str| {
            g.draw(c);
            gpu.capture(
                &format!("captures/Schladming{name}.png"),
                &g.view.scene,
                &g.view.mesh,
                c,
                g.view.s,
            );
        };
        shot(&mut game, &mut c, "Menu");
        game.key(winit::keyboard::KeyCode::KeyT, None);
        shot(&mut game, &mut c, "Auswahl");
        game.key(winit::keyboard::KeyCode::Enter, None);
        game.draw(&mut c);
        game.key(winit::keyboard::KeyCode::Enter, None);
        game.update(0.01, Input::default());
        shot(&mut game, &mut c, "Start");
        for _ in 0..45 {
            game.update(0.04, Input::default());
        }
        shot(&mut game, &mut c, "Bereit");
        for at in [12., 62., 185., 311., 481., 559., 581.] {
            // Für die Kippstangen den letzten Teil der Anfahrt in kleinen Schritten zeigen.
            for step in (1..=15).rev() {
                game.preview(at - step as f32 * 0.25);
                game.draw(&mut c);
            }
            game.preview(at);
            shot(&mut game, &mut c, &format!("{at}"));
            if at == 311. {
                game.key(winit::keyboard::KeyCode::KeyH, None);
                shot(&mut game, &mut c, "OhneSpur");
                game.key(winit::keyboard::KeyCode::KeyH, None);
                game.key(winit::keyboard::KeyCode::KeyC, None);
                shot(&mut game, &mut c, "Nah");
                game.key(winit::keyboard::KeyCode::KeyC, None);
            }
        }
        return;
    }
    if has("--schi") || has("--ski") || has("--schi-bilder") {
        sport::Sport::Schi.activate();
    }
    if has("--schi-technik") {
        sport::Sport::Schi.activate();
        std::fs::create_dir_all("captures/Technik").unwrap();
        let mut c = Canvas::new(1280, 720);
        let gpu = pollster::block_on(Gpu::new(None, 1280, 720, &c, quality)).unwrap();
        let stride = if has("--probe") { 5 } else { 1 };
        let samples = Game::preview_technique(&mut c, |v, c, index| {
            if index.is_multiple_of(stride) {
                gpu.capture(
                    &format!("captures/Technik/{index:04}.png"),
                    &v.scene,
                    &v.mesh,
                    c,
                    v.s,
                );
            }
        });
        std::fs::write(
            "captures/Technik/Fahrton.pcm",
            bytemuck::cast_slice(&samples),
        )
        .unwrap();
        return;
    }
    if has("--schi-bilder") {
        std::fs::create_dir_all("captures").unwrap();
        let mut c = Canvas::new(1440, 810);
        let mut gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, quality)).unwrap();
        let mut shot = |v: &view::View, c: &Canvas, name: &str| {
            gpu.sync_course();
            gpu.capture(
                &format!("captures/Schi{name}.png"),
                &v.scene,
                &v.mesh,
                c,
                v.s,
            );
        };
        Game::new(false).preview_extras(&mut c, &mut shot);
        for i in 0..4 {
            let mut g = Game::new(false);
            g.preview_outfit(i, 2.54 + i as f32 * 0.775, false);
            g.draw(&mut c);
            shot(&g.view, &c, &format!("Figur{i}"));
        }
        let mut g = Game::new(false);
        for distance in [
            3., 128., 167., 214., 361., 427., 505., 557., 712., 1055., 1630., 1791., 2220., 2519.,
            2616., 2940., 3038., 3180.,
        ] {
            g.preview(distance);
            g.draw(&mut c);
            shot(&g.view, &c, &format!("{distance}"));
        }
        g.preview_result();
        g.draw(&mut c);
        shot(&g.view, &c, "Ziel");
        Game::new(false).preview_start(&mut c, &mut shot);
        Game::new(false).preview_ai(&mut c, &mut shot);
        return;
    }
    if has("--wengen") {
        course::Track::Lauberhorn.activate();
    }
    if has("--saslong") || has("--saslong-bilder") {
        course::Track::Saslong.activate();
    }
    if has("--wengen-bilder") {
        course::Track::Lauberhorn.activate();
    }
    if has("--bormio") || has("--bormio-bilder") {
        course::Track::Stelvio.activate();
    }
    for (track, flag) in [
        (course::Track::Beaver, "--beaver"),
        (course::Track::Kvitfjell, "--kvitfjell"),
        (course::Track::Cortina, "--cortina"),
        (course::Track::Eclipse, "--courchevel"),
        (course::Track::Zauchensee, "--zauchensee"),
    ] {
        let pictures = has(&format!("{flag}-bilder"));
        if has(flag) || pictures {
            track.activate();
            if pictures {
                downhill_pictures(quality);
                return;
            }
        }
    }
    if has("--crans") || has("--nationale") || has("--crans-bilder") {
        course::Track::Nationale.activate();
    }
    if has("--crans-bilder") {
        downhill_pictures(quality);
        return;
    }
    if has("--stmoritz") || has("--corviglia") || has("--stmoritz-bilder") {
        course::Track::Corviglia.activate();
    }
    if has("--stmoritz-bilder") {
        downhill_pictures(quality);
        return;
    }
    if has("--garmisch") || has("--garmisch-bilder") || has("--kandahar") {
        course::Track::Kandahar.activate();
    }
    if has("--garmisch-bilder")
        || has("--wengen-bilder")
        || has("--saslong-bilder")
        || has("--bormio-bilder")
    {
        downhill_pictures(quality);
        return;
    }
    if has("--werkstatt-bilder") {
        std::fs::create_dir_all("captures").unwrap();
        let mut c = Canvas::new(1440, 810);
        let mut gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, quality)).unwrap();
        Game::new(false).preview_extras(&mut c, |v, c, tag| {
            gpu.sync_course();
            gpu.capture(
                &format!("captures/Werkstatt{tag}.png"),
                &v.scene,
                &v.mesh,
                c,
                v.s,
            );
        });
        return;
    }
    if has("--weltcup-bilder") {
        let dir = if course::slalom() {
            "captures/Slalom"
        } else {
            "captures"
        };
        std::fs::create_dir_all(dir).unwrap();
        let mut c = Canvas::new(1440, 810);
        let mut gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, quality)).unwrap();
        Game::new(false).preview_cup(&mut c, |v, c, tag| {
            gpu.sync_course();
            gpu.capture(
                &format!("{dir}/Weltcup{tag}.png"),
                &v.scene,
                &v.mesh,
                c,
                v.s,
            );
        });
        return;
    }
    if has("--wetter-bilder") {
        weather_pictures(quality);
        return;
    }
    if has("--benchmark") || has("--benchmark-grafik") {
        let mut c = Canvas::new(1920, 1080);
        let levels = if has("--benchmark-grafik") {
            &Quality::ALL[1..]
        } else {
            std::slice::from_ref(&quality)
        };
        let mut gpu = pollster::block_on(Gpu::new(None, 1920, 1080, &c, levels[0])).unwrap();
        let helmet = has("--helmkamera");
        let make_run = |quality| {
            let mut game = Game::new(false);
            game.render_quality = quality;
            if helmet {
                game.select_helmet();
            }
            game
        };
        for &level in levels {
            gpu.set_quality(level);
            if has("--bilder") {
                std::fs::create_dir_all("captures").unwrap();
                let mut preview = make_run(gpu.quality());
                preview.set_graphics_quality(level);
                for (name, menu) in [("Optionen", true), ("Fahrt", false)] {
                    preview.key(KeyCode::KeyO, None);
                    if !menu {
                        preview.preview(178.);
                    }
                    preview.draw(&mut c);
                    let v = &preview.view;
                    gpu.capture(
                        &format!("captures/{name}-{}.png", level.key()),
                        &v.scene,
                        &v.mesh,
                        &c,
                        v.s,
                    );
                }
            }
            let mut game = make_run(gpu.quality());
            let mut s = 140.;
            eprintln!("Solofahrt");
            gpu.benchmark(|render| {
                game.preview(s);
                game.draw(&mut c);
                let v = &game.view;
                render(&v.scene, &v.mesh, &c, v.s);
                s += 0.36;
            });
        }
        return;
    }
    if has("--bilder") {
        captures(quality);
        return;
    }
    let mut app = App {
        graphics,
        smoke: has("--smoke"),
        ..Default::default()
    };
    if !app.smoke {
        std::panic::set_hook(Box::new(|err| {
            let detail = err.to_string();
            if let Some(path) = profile::data_dir() {
                let _ = std::fs::create_dir_all(&path);
                let _ = std::fs::write(path.join("Fehler.txt"), &detail);
            }
            eprintln!("{detail}");
            #[cfg(windows)]
            report_error();
        }));
    }
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
}

#[cfg(windows)]
fn report_error() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            owner: *mut std::ffi::c_void,
            text: *const u16,
            title: *const u16,
            flags: u32,
        ) -> i32;
    }
    let title: Vec<u16> = "Gipfelsturm\0".encode_utf16().collect();
    let text:Vec<u16>="Das Spiel wurde unerwartet beendet.\n\nBei Grafikproblemen mit --dx12 --sparmodus starten.\nFehlerdetails unter %LOCALAPPDATA%\\Gipfelsturm\\Fehler.txt\0".encode_utf16().collect();
    // Beide nullterminierten Puffer bleiben während des synchronen Aufrufs gültig.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), 0x10);
    }
}
