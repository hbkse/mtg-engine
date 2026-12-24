use crate::helpers::*;
use crate::ids::GLADEWALKER_RITUALIST;
use mtg_engine_core::ability::{Ability, Keyword::Changeling, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gladewalker Ritualist: Changeling (This card is every creature type.)
// Whenever another creature you control named Gladewalker Ritualist enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLADEWALKER_RITUALIST,
        "Gladewalker Ritualist",
        "{2}{G}",
        &["Shapeshifter"],
        3,
        3,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                creatures_you_control()
                    .named("Gladewalker Ritualist")
                    .other(),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever another creature you control named Gladewalker Ritualist enters, draw a card."),
    )
}
