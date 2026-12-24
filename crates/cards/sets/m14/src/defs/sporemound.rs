use crate::helpers::*;
use crate::ids::SPOREMOUND;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sporemound: Landfall — Whenever a land you control enters, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPOREMOUND, "Sporemound", "{3}{G}{G}", &["Fungus"], 3, 3).with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("m14", token_ids::SAPROLING), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 1/1 green Saproling creature token."),
    )
}
