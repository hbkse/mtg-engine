use crate::ids::GLOWING_ANEMONE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glowing Anemone: When this creature enters, you may return target land to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOWING_ANEMONE,
        "Glowing Anemone",
        "{3}{U}",
        &["Jellyfish", "Beast"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target land to its owner's hand."),
    )
}
