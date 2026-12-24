use crate::helpers::*;
use crate::ids::EMRAKULS_HATCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Emrakul's Hatcher: When this creature enters, create three 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMRAKULS_HATCHER,
        "Emrakul's Hatcher",
        "{4}{R}",
        &["Eldrazi", "Drone"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("roe", crate::token_ids::ELDRAZI_SPAWN), 3))
            .with_text("When this creature enters, create three 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\""),
    )
}
