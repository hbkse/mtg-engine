use crate::helpers::*;
use crate::ids::INKLING_SUMMONING;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Inkling Summoning: Create a 2/1 white and black Inkling creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INKLING_SUMMONING, "Inkling Summoning", "{1}{W/B}{W/B}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::create_tokens(token("stx", token_ids::INKLING_2_1_WHITE_BLACK), 1),
        )
}
