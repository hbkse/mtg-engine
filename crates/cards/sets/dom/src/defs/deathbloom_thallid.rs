use crate::helpers::*;
use crate::ids::DEATHBLOOM_THALLID;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Deathbloom Thallid: When this creature dies, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHBLOOM_THALLID,
        "Deathbloom Thallid",
        "{2}{B}",
        &["Fungus"],
        3,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("m21", token_ids::SAPROLING), 1))
            .with_text("When this creature dies, create a 1/1 green Saproling creature token."),
    )
}
