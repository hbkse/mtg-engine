//! `why <position.json>...`: for plays that core accepts but doesn't list, as
//! `random_games compare` keeps them with `MISSED=<folder>`, what core's
//! queries say of each.
use mtg_engine_core::*;

fn main() {
    for path in std::env::args().skip(1) {
        let text = std::fs::read_to_string(&path).unwrap();
        let Ok((of, a, s)) = serde_json::from_str::<(String, GameAction, GameState)>(&text) else {
            eprintln!("{path}: no such play");
            continue;
        };
        println!("{path} {of}: {:?}\n  {a:?}", s.turn);
        println!(
            "  accepted: {:?}",
            apply(&s, a.clone(), &ApplyFlags::NONE).map(|_| ())
        );
        match &a {
            GameAction::CastSpell { player, card, .. } => {
                let id = card.object().unwrap();
                let listed = queries::playable_cards(&s, *player).cards;
                println!("  zone: {:?}", s.object(id).unwrap().zone);
                println!("  can_cast: {:?}", queries::can_cast(&s, id, false, None));
                println!("  listed: {}", listed.iter().any(|x| x.object == id));
            }
            GameAction::ActivateAbility {
                player,
                source,
                ability,
                ..
            } => {
                let can = queries::can_activate(&s, *player, *source, *ability);
                println!("  can_activate: {can:?}");
                for x in queries::abilities(&s, *source, None) {
                    if x.index == *ability {
                        println!("  costs: {:?}", x.costs);
                    }
                }
            }
            _ => {}
        }
        println!(
            "  auto_payment: {:?}",
            queries::auto_payment(&s, &a).map(|_| ())
        );
        for p in &s.players {
            println!("  life {} mana {:?}", p.life, p.mana_pool);
        }
    }
}
