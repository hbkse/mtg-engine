use crate::helpers::*;
use crate::ids::ZAHUR_GLORYS_PAST;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

use crate::token_ids;

// Zahur, Glory's Past: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Sacrifice another creature: Surveil 1. Activate only once each turn.
// Max speed — Whenever a nontoken creature you control dies, create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAHUR_GLORYS_PAST,
        "Zahur, Glory's Past",
        "{W}{B}",
        &["Zombie", "Cat", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control().other(),
            )],
            vec![],
            Effect::Surveil(Amount::Fixed(1)),
        )
        .with_text("Sacrifice another creature: Surveil 1. Activate only once each turn."),
    )
    .with_ability(Ability::max_speed(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().token(false)),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("dft", token_ids::ZOMBIE_2_2_BLACK)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Max speed — Whenever a nontoken creature you control dies, create a tapped 2/2 black Zombie creature token."),
    ))
}
