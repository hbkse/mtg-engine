use crate::helpers::*;
use crate::ids::NEST_INVADER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nest Invader: When this creature enters, create a 0/1 colorless Eldrazi Spawn creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEST_INVADER, "Nest Invader", "{1}{G}", &["Eldrazi", "Drone"], 2, 2).with_ability(
        Ability::when_enters(Effect::create_tokens(token("roe", token_ids::ELDRAZI_SPAWN), 1))
            .with_text("When this creature enters, create a 0/1 colorless Eldrazi Spawn creature token. It has \"Sacrifice this token: Add {C}.\""),
    )
}
