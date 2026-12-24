use crate::helpers::*;
use crate::ids::KHERU_BLOODSUCKER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Kheru Bloodsucker: Whenever a creature you control with toughness 4 or greater dies, each opponent loses 2 life and you gain 2 life.
// {2}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHERU_BLOODSUCKER,
        "Kheru Bloodsucker",
        "{2}{B}",
        &["Vampire"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().min_toughness(4)),
            vec![],
            drain(2),
        )
        .with_text("Whenever a creature you control with toughness 4 or greater dies, each opponent loses 2 life and you gain 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{2}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature."),
    )
}
