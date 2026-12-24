use crate::ids::MR_SPOCK_SCIENCE_OFFICER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Mr. Spock, Science Officer: If you would draw a card, draw two cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MR_SPOCK_SCIENCE_OFFICER,
        "Mr. Spock, Science Officer",
        "{2}{U}{U}",
        &["Vulcan", "Human", "Scientist"],
        2,
        4,
    )
    .legendary()
    // Rule 614.11: a replacement of a draw.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::Double,
    }))
}
