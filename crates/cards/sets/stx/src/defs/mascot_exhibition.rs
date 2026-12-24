use crate::helpers::*;
use crate::ids::MASCOT_EXHIBITION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mascot Exhibition: Create a 2/1 white and black Inkling creature token with flying, a 3/2 red and white Spirit creature token, and a 4/4 blue and red Elemental creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASCOT_EXHIBITION, "Mascot Exhibition", "{7}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::create_together(vec![
                Effect::create_tokens(token("stx", token_ids::INKLING_2_1_WHITE_BLACK), 1),
                Effect::create_tokens(token("stx", token_ids::SPIRIT_3_2_WHITE_RED), 1),
                Effect::create_tokens(token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED), 1),
            ]),
        )
}
