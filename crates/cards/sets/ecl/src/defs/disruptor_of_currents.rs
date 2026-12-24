use crate::helpers::*;
use crate::ids::DISRUPTOR_OF_CURRENTS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Disruptor of Currents: Flash
// Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, return up to one other target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISRUPTOR_OF_CURRENTS,
        "Disruptor of Currents",
        "{3}{U}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Flash, Convoke])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().other()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return up to one other target nonland permanent to its owner's hand."),
    )
}
