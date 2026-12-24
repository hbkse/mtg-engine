use crate::helpers::*;
use crate::ids::SPOILS_OF_BLOOD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Spoils of Blood: Create an X/X black Horror creature token, where X is the number of creatures that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPOILS_OF_BLOOD, "Spoils of Blood", "{B}").spell(
        vec![],
        Effect::sized_tokens(
            token("c14", token_ids::HORROR_X_X_BLACK),
            Amount::Fixed(1),
            Amount::creatures_died_this_turn(),
        ),
    )
}
