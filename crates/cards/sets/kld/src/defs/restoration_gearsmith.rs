use crate::ids::RESTORATION_GEARSMITH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restoration Gearsmith: When this creature enters, return target artifact or creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESTORATION_GEARSMITH,
        "Restoration Gearsmith",
        "{2}{W}{B}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Artifact, CardType::Creature]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target artifact or creature card from your graveyard to your hand."),
    )
}
