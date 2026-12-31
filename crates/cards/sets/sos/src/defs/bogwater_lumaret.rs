use crate::helpers::*;
use crate::ids::BOGWATER_LUMARET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bogwater Lumaret: Whenever this creature or another creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGWATER_LUMARET,
        "Bogwater Lumaret",
        "{B}{G}",
        &["Spirit", "Frog"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text(
            "Whenever this creature or another creature you control enters, you gain 1 life.",
        ),
    )
}
