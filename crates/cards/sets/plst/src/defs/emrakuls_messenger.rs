use crate::helpers::*;
use crate::ids::EMRAKULS_MESSENGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Emrakul's Messenger: Devoid (This card has no color.)
// Flying
// Whenever you draw your second card each turn, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMRAKULS_MESSENGER, "Emrakul's Messenger", "{1}{U}", &["Eldrazi", "Faerie", "Rogue"], 2, 1)
        .devoid()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
            )
            .with_text("Whenever you draw your second card each turn, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
        )
}
