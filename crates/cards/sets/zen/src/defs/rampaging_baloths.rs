use crate::helpers::*;
use crate::ids::RAMPAGING_BALOTHS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rampaging Baloths: Trample. Landfall — Whenever a land you control enters, create a 4/4 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_BALOTHS,
        "Rampaging Baloths",
        "{4}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::triggered(
        landfall(),
        vec![],
        Effect::create_tokens(token("fdn", token_ids::BEAST_4_4_GREEN), 1),
    ).with_text("Landfall — Whenever a land you control enters, create a 4/4 green Beast creature token."))
}
