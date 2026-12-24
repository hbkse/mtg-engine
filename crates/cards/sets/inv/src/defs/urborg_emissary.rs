use crate::ids::URBORG_EMISSARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urborg Emissary: Kicker {1}{U}
// When this creature enters, if it was kicked, return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(URBORG_EMISSARY, "Urborg Emissary", "{2}{B}", &["Human", "Wizard"], 3, 1)
    .with_ability(Ability::kicker("{1}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, return target permanent to its owner's hand."),
    )
}
