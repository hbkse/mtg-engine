use crate::helpers::*;
use crate::ids::KOZILEKS_PREDATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kozilek's Predator: When this creature enters, create two 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOZILEKS_PREDATOR,
        "Kozilek's Predator",
        "{3}{G}",
        &["Eldrazi", "Drone"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("roe", crate::token_ids::ELDRAZI_SPAWN), 2))
            .with_text("When this creature enters, create two 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\""),
    )
}
