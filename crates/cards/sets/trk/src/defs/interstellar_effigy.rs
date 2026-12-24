use crate::ids::INTERSTELLAR_EFFIGY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Interstellar Effigy: When this creature enters, return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTERSTELLAR_EFFIGY,
        "Interstellar Effigy",
        "{4}{U}",
        &["Construct"],
        4,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature an opponent controls to its owner's hand."),
    )
}
