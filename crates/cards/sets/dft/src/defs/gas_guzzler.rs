use crate::helpers::*;
use crate::ids::GAS_GUZZLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gas Guzzler: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// This creature enters tapped.
// Max speed — {B}, Sacrifice another creature or Vehicle: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAS_GUZZLER,
        "Gas Guzzler",
        "{B}",
        &["Vampire", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::max_speed(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(creature_or_vehicle().you_control().other()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("Max speed — {B}, Sacrifice another creature or Vehicle: Draw a card."),
    ))
}
