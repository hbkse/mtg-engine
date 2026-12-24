use crate::ids::SPOCK_LOGICAL_CHOICE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spock, Logical Choice: Vigilance (Attacking doesn't cause this creature to tap.)
// {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPOCK_LOGICAL_CHOICE,
        "Spock, Logical Choice",
        "{3}{U}{U}",
        &["Vulcan", "Human", "Scientist"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1)).with_text("{T}: Draw a card."),
    )
}
