use crate::helpers::*;
use crate::ids::VOTARY_OF_THE_CONCLAVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Votary of the Conclave: {2}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOTARY_OF_THE_CONCLAVE,
        "Votary of the Conclave",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{G}: Regenerate this creature."),
    )
}
