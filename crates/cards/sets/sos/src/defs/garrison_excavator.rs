use crate::helpers::*;
use crate::ids::GARRISON_EXCAVATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Garrison Excavator: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever one or more cards leave your graveyard, create a 2/2 red and white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GARRISON_EXCAVATOR, "Garrison Excavator", "{3}{R}", &["Orc", "Sorcerer"], 3, 4)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::triggered(
                cards_leave_your_graveyard(),
                vec![],
                Effect::create_tokens(token("sos", token_ids::SPIRIT_2_2_WHITE_RED), 1),
            )
            .with_text("Whenever one or more cards leave your graveyard, create a 2/2 red and white Spirit creature token."),
        )
}
