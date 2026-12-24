use crate::helpers::*;
use crate::ids::CHIMNEY_RABBLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chimney Rabble: Haste
// When this creature enters, create a 1/1 red Phyrexian Goblin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIMNEY_RABBLE,
        "Chimney Rabble",
        "{3}{R}",
        &["Phyrexian", "Goblin", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("one", token_ids::PHYREXIAN_GOBLIN),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 red Phyrexian Goblin creature token."),
    )
}
