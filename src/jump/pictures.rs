use super::*;
use crate::{game::Game, gpu::Gpu, ui::Canvas};

// Spiele beide Durchgänge mit zeitgesteuerten Eingaben. Keine Profildateien schreiben.
pub fn pictures(low: bool) {
    std::fs::create_dir_all("captures/Springen").unwrap();
    let mut c = Canvas::new(1440, 810);
    let mut gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, low)).unwrap();
    let mut g = Game::new(false);
    let mut shot = |g: &mut Game, name: &str| {
        g.draw(&mut c);
        gpu.sync_course();
        let v = &g.view;
        eprintln!("{name}  {} vertices  {} ui", v.mesh.v.len(), c.v.len());
        gpu.capture(
            &format!("captures/Springen/{name}.png"),
            &v.scene,
            &v.mesh,
            &c,
            v.s,
        );
    };
    shot(&mut g, "Hauptmenue");
    g.key(Key::Digit5, None);
    for (hill, prefix) in [(Hill::Bergisel, ""), (Hill::Kulm, "Kulm")] {
        if hill == Hill::Kulm {
            g.key(Key::ArrowRight, None);
        }
        shot(&mut g, &format!("{prefix}Menue"));
        for rnd in 0..2 {
            g.key(Key::Enter, None);
            if rnd == 0 {
                shot(&mut g, &format!("{prefix}Start"));
            }
            let mut stage = 0;
            for _ in 0..1600 {
                let r = g.jumping.as_ref().unwrap().run;
                if r.stage == Stage::Done {
                    break;
                }
                if (r.stage == Stage::Inrun && r.s >= -2.6 && r.pop.is_none())
                    || (r.stage == Stage::Air && r.eta < 0.32 && r.tele.is_none())
                {
                    g.key(Key::Space, None);
                }
                if rnd == 0 {
                    match stage {
                        0 if r.s > hill.start() * 0.5 => {
                            shot(&mut g, &format!("{prefix}Anlauf"));
                            stage += 1;
                        }
                        1 if r.s > -4.5 => {
                            shot(&mut g, &format!("{prefix}Tisch"));
                            stage += 1;
                        }
                        2 if r.s > hill.k() * 0.34 => {
                            shot(&mut g, &format!("{prefix}Flug"));
                            g.key(Key::KeyC, None);
                            shot(&mut g, &format!("{prefix}TV"));
                            g.key(Key::KeyC, None);
                            stage += 1;
                        }
                        3 if r.eta < 0.45 => {
                            shot(&mut g, &format!("{prefix}Anflug"));
                            stage += 1;
                        }
                        4 if r.out > 0.15 => {
                            shot(&mut g, &format!("{prefix}Landung"));
                            g.key(Key::KeyC, None);
                            shot(&mut g, &format!("{prefix}Telemark"));
                            g.key(Key::KeyC, None);
                            stage += 1;
                        }
                        _ => {}
                    }
                }
                g.update(
                    1. / 60.,
                    Input {
                        tuck: true,
                        steer: r.correction(),
                        ..Default::default()
                    },
                );
            }
            let j = g.jumping.as_ref().unwrap();
            assert_eq!(j.page, Page::Board);
            assert_eq!(j.round, rnd);
            eprintln!("{:?} {:?}", hill, j.run.result);
            shot(&mut g, &format!("{prefix}Ergebnis{rnd}"));
        }
        g.key(Key::Escape, None);
    }
    g.key(Key::Escape, None);
    assert!(g.jumping.is_none());
    shot(&mut g, "Zurueck");
}
