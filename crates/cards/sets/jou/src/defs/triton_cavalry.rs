use crate::ids::TRITON_CAVALRY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Triton Cavalry: Heroic — Whenever you cast a spell that targets this creature, you may return target enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRITON_CAVALRY,
        "Triton Cavalry",
        "{3}{U}",
        &["Merfolk", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, you may return target enchantment to its owner's hand."),
    )
}
