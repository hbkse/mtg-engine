use crate::ids::RIMEKIN_RECLUSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rimekin Recluse: When this creature enters, return up to one other target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIMEKIN_RECLUSE,
        "Rimekin Recluse",
        "{2}{U}",
        &["Elemental", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, return up to one other target creature to its owner's hand.",
        ),
    )
}
