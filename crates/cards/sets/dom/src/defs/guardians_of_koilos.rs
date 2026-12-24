use crate::ids::GUARDIANS_OF_KOILOS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guardians of Koilos: When this creature enters, you may return another target historic permanent you control to its owner's hand. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIANS_OF_KOILOS,
        "Guardians of Koilos",
        "{5}",
        &["Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().historic().you_control().other(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return another target historic permanent you control to its owner's hand."),
    )
}
