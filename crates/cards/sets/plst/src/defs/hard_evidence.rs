use crate::helpers::token;
use crate::ids::HARD_EVIDENCE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hard Evidence: Create a 0/3 blue Crab creature token.
// Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARD_EVIDENCE, "Hard Evidence", "{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("mh2", token_ids::CRAB), 1),
            Effect::investigate(),
        ]),
    )
}
