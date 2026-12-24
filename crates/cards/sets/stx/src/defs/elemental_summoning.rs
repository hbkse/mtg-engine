use crate::helpers::*;
use crate::ids::ELEMENTAL_SUMMONING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elemental Summoning: Create a 4/4 blue and red Elemental creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELEMENTAL_SUMMONING, "Elemental Summoning", "{3}{U/R}{U/R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::create_tokens(token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED), 1),
        )
}
