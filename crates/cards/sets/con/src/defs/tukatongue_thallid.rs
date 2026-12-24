use crate::helpers::*;
use crate::ids::TUKATONGUE_THALLID;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tukatongue Thallid: When this creature dies, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUKATONGUE_THALLID,
        "Tukatongue Thallid",
        "{G}",
        &["Fungus"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("con", token_ids::SAPROLING), 1))
            .with_text("When this creature dies, create a 1/1 green Saproling creature token."),
    )
}
