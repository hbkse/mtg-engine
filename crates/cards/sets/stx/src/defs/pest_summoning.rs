use crate::helpers::*;
use crate::ids::PEST_SUMMONING;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pest Summoning: Create two 1/1 black and green Pest creature tokens with "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEST_SUMMONING, "Pest Summoning", "{1}{B/G}{B/G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::create_tokens(
                token(
                    "stx",
                    token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                ),
                2,
            ),
        )
}
