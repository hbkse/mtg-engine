use crate::helpers::*;
use crate::ids::SPIRIT_SUMMONING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spirit Summoning: Create a 3/2 red and white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPIRIT_SUMMONING, "Spirit Summoning", "{1}{R/W}{R/W}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::create_tokens(token("stx", token_ids::SPIRIT_3_2_WHITE_RED), 1),
        )
}
