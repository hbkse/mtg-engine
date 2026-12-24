use crate::helpers::*;
use crate::ids::TIDECALLER_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tidecaller Mentor: Menace
// Threshold — When this creature enters, if there are seven or more cards in your graveyard, return up to one target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDECALLER_MENTOR,
        "Tidecaller Mentor",
        "{1}{U}{B}",
        &["Rat", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            threshold(),
            vec![TargetSpec::object(nonland_permanent()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Threshold — When this creature enters, if there are seven or more cards in your graveyard, return up to one target nonland permanent to its owner's hand."),
    )
}
