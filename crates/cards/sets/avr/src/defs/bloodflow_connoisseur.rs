use crate::helpers::*;
use crate::ids::BLOODFLOW_CONNOISSEUR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bloodflow Connoisseur: Sacrifice a creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODFLOW_CONNOISSEUR,
        "Bloodflow Connoisseur",
        "{2}{B}",
        &["Vampire"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Sacrifice a creature: Put a +1/+1 counter on this creature."),
    )
}
