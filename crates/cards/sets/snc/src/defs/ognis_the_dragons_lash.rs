use crate::helpers::*;
use crate::ids::OGNIS_THE_DRAGONS_LASH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ognis, the Dragon's Lash: Haste
// Whenever a creature you control with haste attacks, create a tapped Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGNIS_THE_DRAGONS_LASH,
        "Ognis, the Dragon's Lash",
        "{1}{B/R}{R}{R/G}",
        &["Lizard", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().with_keyword(Keyword::Haste)),
            vec![],
            Effect::create_tokens(token("snc", token_ids::TREASURE), 1).tokens_tapped(),
        )
        .with_text(
            "Whenever a creature you control with haste attacks, create a tapped Treasure token.",
        ),
    )
}
