use crate::ids::SCAVENGING_HARPY;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Scavenging Harpy: Flying
// When this creature enters, exile target card from an opponent's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAVENGING_HARPY,
        "Scavenging Harpy",
        "{2}{B}",
        &["Harpy"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile target card from an opponent's graveyard."),
    )
}
