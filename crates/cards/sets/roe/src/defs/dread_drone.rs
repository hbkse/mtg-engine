use crate::helpers::*;
use crate::ids::DREAD_DRONE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dread Drone: When this creature enters, create two 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAD_DRONE, "Dread Drone", "{4}{B}", &["Eldrazi", "Drone"], 4, 1).with_ability(
        Ability::when_enters(Effect::create_tokens(token("roe", token_ids::ELDRAZI_SPAWN), 2))
            .with_text("When this creature enters, create two 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\""),
    )
}
