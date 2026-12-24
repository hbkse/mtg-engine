use crate::ids::CUNNING_GEYSERMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cunning Geysermage: Kicker {2}{U}
// When this creature enters, if it was kicked, return up to one other target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUNNING_GEYSERMAGE,
        "Cunning Geysermage",
        "{2}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(Ability::kicker("{2}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, return up to one other target creature to its owner's hand."),
    )
}
