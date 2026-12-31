use crate::helpers::*;
use crate::ids::FALKENRATH_PIT_FIGHTER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Falkenrath Pit Fighter: {1}{R}, Discard a card, Sacrifice a Vampire: Draw two cards. Activate only if an opponent lost life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALKENRATH_PIT_FIGHTER,
        "Falkenrath Pit Fighter",
        "{R}",
        &["Vampire", "Warrior"],
        2,
        1,
    )
    .with_ability(
        activated(
            vec![
                mana("{1}{R}"),
                Cost::DiscardCard,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Vampire").you_control()),
            ],
            vec![],
            Effect::draw(2),
            false,
            false,
            Some(Condition::opponent_lost_life_this_turn()),
        )
        .with_text("{1}{R}, Discard a card, Sacrifice a Vampire: Draw two cards. Activate only if an opponent lost life this turn."),
    )
}
