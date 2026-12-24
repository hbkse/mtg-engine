use crate::helpers::*;
use crate::ids::RENET_TEMPORAL_APPRENTICE;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Renet, Temporal Apprentice: Flash
// When Renet enters, return each other nonland permanent that entered this turn to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENET_TEMPORAL_APPRENTICE,
        "Renet, Temporal Apprentice",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                nonland_permanent().other().entered_zone_this_turn(),
            )),
        )
        .with_text("When Renet enters, return each other nonland permanent that entered this turn to its owner's hand."),
    )
}
