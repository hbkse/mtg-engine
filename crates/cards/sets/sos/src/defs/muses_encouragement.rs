use crate::helpers::*;
use crate::ids::MUSES_ENCOURAGEMENT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Muse's Encouragement: Create a 3/3 blue and red Elemental creature token with flying.
// Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MUSES_ENCOURAGEMENT, "Muse's Encouragement", "{4}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("sos", token_ids::ELEMENTAL_3_3_BLUE_RED), 1),
            Effect::surveil(2),
        ]),
    )
}
