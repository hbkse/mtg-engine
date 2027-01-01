//! What takes long in the positions `fuzz` kept: each card in hand and
//! graveyard timed, or the choices at a decision.
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --features jemalloc --example slow -- <file>...
//! ```
use mtg_engine::queries;
use mtg_engine::*;
use std::time::Instant;
fn main() {
    mtg_engine::visibility::unchecked(times)
}

fn times() {
    for f in std::env::args().skip(1) {
        let text = std::fs::read_to_string(&f).unwrap();
        let (key, _, s): (String, Option<GameAction>, GameState) =
            serde_json::from_str(&text).unwrap();
        println!("{f} {key}");
        let Some(me) = s.priority else {
            let start = Instant::now();
            let found = mtg_engine_solver::options::options(&s);
            println!("  {} answers in {:?}", found.len(), start.elapsed());
            if let Some(last) = found.last() {
                let start = Instant::now();
                let _ = apply(&s, last.clone(), &ApplyFlags::default());
                println!("  the last of them carried out in {:?}", start.elapsed());
            }
            continue;
        };
        for o in s.permanents().filter(|o| o.controller == me) {
            let known = o
                .card
                .oracle_id
                .as_ref()
                .is_some_and(|id| s.card_table.contains(id));
            println!(
                "  on the battlefield: {} (in the table: {known})",
                o.card.name
            );
        }
        for m in queries::mana_sources(&s, me) {
            let o = s.object(m.object).unwrap();
            println!(
                "    {} {} {:?} {:?}",
                o.card.name, m.ability, m.options, m.produces
            );
        }
        for (_, card) in s.card_table.iter() {
            let text = serde_json::to_string(&**card).unwrap();
            for word in [
                "TappedForMana",
                "TapsForManaThisTurn",
                "ColoredManaAdded",
                "ManaAbilityResolved",
            ] {
                if text.contains(word) {
                    println!("  {word}: {}", card.name);
                }
            }
        }
        for o in s.permanents() {
            for i in 0..s.ability_list(o.id).len() {
                let start = Instant::now();
                let can = queries::can_activate(&s, me, o.id, i);
                if start.elapsed().as_millis() > 50 {
                    println!("  {:?} {} {i} -> {can}", start.elapsed(), o.card.name);
                }
            }
        }
        let p = s.player(me);
        for id in p.hand.iter().chain(&p.graveyard).copied() {
            let start = Instant::now();
            let a = queries::can_cast(&s, id, false, None);
            let o = s.object(id).unwrap();
            let cost = o
                .card
                .mana_cost
                .as_ref()
                .map_or(String::new(), |c| c.to_string());
            println!("  {:?} {} {cost} -> {a}", start.elapsed(), o.card.name);
        }
    }
}
