use crate::helpers::*;
use crate::ids::PHYREXIAN_BROODLINGS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Phyrexian Broodlings: {1}, Sacrifice a creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_BROODLINGS,
        "Phyrexian Broodlings",
        "{1}{B}{B}",
        &["Phyrexian", "Minion"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{1}, Sacrifice a creature: Put a +1/+1 counter on this creature."),
    )
}
