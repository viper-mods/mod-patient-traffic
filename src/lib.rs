//! Patient Traffic: AI cars queued behind the player's stopped car wait there instead of
//! overtaking or bumping it (see `traffic.rs` for why the game is impatient and what the fix is).
//!
//! One menu page (the launcher gives it a free F5-F12 key; View + D-pad Down on a controller):
//! the on/off switch and how long the cars behind wait. Both are saved in the mod's store.

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec;
use core::sync::atomic::Ordering;

use viper::menu::{Event, Menu, MenuHandler, Page, Row};
use viper::{Flow, Game, Mod, Result};

mod traffic;

viper::register!(register);

const MOD_VERSION: &str = env!("CARGO_PKG_VERSION");
const PAGE_MAIN: u32 = 0;
const ROW_ENABLED: usize = 0;
const ROW_PATIENCE: usize = 1;

/// Store keys (`mods\viper-patient-traffic\store.txt`).
const KEY_ENABLED: &str = "traffic.patient";
const KEY_PATIENCE: &str = "traffic.patience_s";

fn register(m: &mut Mod) {
    m.author("VIper")
        .description("Patient Traffic: AI cars wait behind your stopped car instead of overtaking or bumping it.");
    m.mod_menu(TrafficMenu);
    m.on_start(|g| {
        load(g);
        viper::log!(
            "patient-traffic v{MOD_VERSION}: {}, patience {}",
            if traffic::ENABLED.load(Ordering::Relaxed) { "on" } else { "off" },
            traffic::patience_label(traffic::PATIENCE_S.load(Ordering::Relaxed))
        );
        let mut t = traffic::Traffic::default();
        g.every(500, move |g| {
            traffic::run(g, &mut t);
            Ok(Flow::Continue)
        });
        Ok(())
    });
}

fn load(g: &Game<'_>) {
    let s = g.store();
    traffic::ENABLED.store(s.get_bool(KEY_ENABLED).unwrap_or(false), Ordering::Relaxed);
    traffic::PATIENCE_S.store(
        s.get_i64(KEY_PATIENCE).map_or(60, |v| v.clamp(0, 3_600) as u32),
        Ordering::Relaxed,
    );
}

fn save(g: &Game<'_>) {
    let s = g.store();
    let _ = s.set(KEY_ENABLED, traffic::ENABLED.load(Ordering::Relaxed));
    let _ = s.set(KEY_PATIENCE, i64::from(traffic::PATIENCE_S.load(Ordering::Relaxed)));
}

struct TrafficMenu;

impl TrafficMenu {
    fn rows(&self) -> alloc::vec::Vec<Row> {
        vec![
            Row::toggle("Patient Traffic Behind You", traffic::ENABLED.load(Ordering::Relaxed))
                .description("AI cars queued behind your stopped car wait like they wait behind another AI car (red lights, stop signs, jams) instead of pulling around you or nudging into you"),
            Row::action("Their Patience")
                .detail(traffic::patience_label(traffic::PATIENCE_S.load(Ordering::Relaxed)))
                .description("How long they wait behind you before they may go around (so a car you leave parked in a lane does not block the road forever)"),
        ]
    }
}

impl MenuHandler for TrafficMenu {
    fn open(&mut self, _g: &Game<'_>) -> Result<Page> {
        Ok(Page::new(PAGE_MAIN, String::from(format!("Patient Traffic v{MOD_VERSION}")), self.rows()))
    }

    fn event(&mut self, g: &Game<'_>, menu: &mut Menu, ev: Event) -> Result<()> {
        match ev {
            Event::Toggled { page: PAGE_MAIN, row: ROW_ENABLED, on } => {
                traffic::ENABLED.store(on, Ordering::Relaxed);
            }
            Event::Selected { page: PAGE_MAIN, row: ROW_PATIENCE } => {
                let next = traffic::next_patience(traffic::PATIENCE_S.load(Ordering::Relaxed));
                traffic::PATIENCE_S.store(next, Ordering::Relaxed);
            }
            _ => return Ok(()),
        }
        save(g);
        if let Some(page) = menu.page_mut() {
            page.set_rows(self.rows());
        }
        Ok(())
    }
}
