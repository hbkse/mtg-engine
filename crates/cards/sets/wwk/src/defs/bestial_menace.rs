use crate::helpers::*;
use crate::ids::BESTIAL_MENACE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bestial Menace: Create a 1/1 green Snake creature token, a 2/2 green Wolf creature token, and a 3/3 green Elephant creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BESTIAL_MENACE, "Bestial Menace", "{3}{G}{G}").spell(
        vec![],
        Effect::create_together(vec![
            Effect::create_tokens(token("wwk", token_ids::SNAKE_1_1_GREEN), 1),
            Effect::create_tokens(token("wwk", token_ids::WOLF_2_2_GREEN), 1),
            Effect::create_tokens(token("wwk", token_ids::ELEPHANT_3_3_GREEN), 1),
        ]),
    )
}
