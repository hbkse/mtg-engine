use crate::ids::COUNCIL_OF_ADVISORS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Council of Advisors: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COUNCIL_OF_ADVISORS,
        "Council of Advisors",
        "{2}{U}",
        &["Human", "Advisor"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this creature enters, draw a card."),
    )
}
