use crate::helpers::*;
use crate::ids::PEGGY_CARTER_SECRET_AGENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Peggy Carter, Secret Agent: Whenever a creature you control attacks alone, it gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEGGY_CARTER_SECRET_AGENT,
        "Peggy Carter, Secret Agent",
        "{1}{W}",
        &["Human", "Spy", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 506.5.
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control()),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::Indestructible),
        )
        .with_text("Whenever a creature you control attacks alone, it gains indestructible until end of turn."),
    )
}
