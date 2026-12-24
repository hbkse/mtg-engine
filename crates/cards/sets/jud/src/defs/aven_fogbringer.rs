use crate::helpers::*;
use crate::ids::AVEN_FOGBRINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Aven Fogbringer: Flying
// When this creature enters, return target land to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_FOGBRINGER,
        "Aven Fogbringer",
        "{3}{U}",
        &["Bird", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![target_land()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target land to its owner's hand."),
    )
}
