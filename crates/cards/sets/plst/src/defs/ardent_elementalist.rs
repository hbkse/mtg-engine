use crate::helpers::*;
use crate::ids::ARDENT_ELEMENTALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ardent Elementalist: When this creature enters, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARDENT_ELEMENTALIST,
        "Ardent Elementalist",
        "{3}{R}",
        &["Human", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target instant or sorcery card from your graveyard to your hand."),
    )
}
