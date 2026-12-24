use crate::ids::KEEPER_OF_THE_QUIET_HOUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;

// Keeper of the Quiet Hour: When this creature enters, empower Jace 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_THE_QUIET_HOUR,
        "Keeper of the Quiet Hour",
        "{3}",
        &["Chimera"],
        3,
        2,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::when_enters(Effect::empower_jace(2))
            .with_text("When this creature enters, empower Jace 2."),
    )
}
