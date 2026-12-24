use crate::helpers::*;
use crate::ids::RAMPANT_ELEPHANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rampant Elephant: {G}: Target creature blocks this creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPANT_ELEPHANT,
        "Rampant Elephant",
        "{3}{W}",
        &["Elephant"],
        2,
        2,
    )
    .with_ability(
        // Rule 509.1c.
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::creature()],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("{G}: Target creature blocks this creature this turn if able."),
    )
}
