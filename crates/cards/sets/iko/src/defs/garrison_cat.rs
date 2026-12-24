use crate::helpers::*;
use crate::ids::GARRISON_CAT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Garrison Cat: When this creature dies, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GARRISON_CAT, "Garrison Cat", "{W}", &["Cat"], 1, 1).with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature dies, create a 1/1 white Human Soldier creature token."),
    )
}
