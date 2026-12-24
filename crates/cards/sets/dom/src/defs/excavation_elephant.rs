use crate::ids::EXCAVATION_ELEPHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Excavation Elephant: Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
// When this creature enters, if it was kicked, return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXCAVATION_ELEPHANT,
        "Excavation Elephant",
        "{4}{W}",
        &["Elephant"],
        3,
        5,
    )
    .with_ability(Ability::kicker("{1}{W}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, return target artifact card from your graveyard to your hand."),
    )
}
