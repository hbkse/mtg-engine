use crate::ids::SEPARATIST_VOIDMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Separatist Voidmage: When this creature enters, you may return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEPARATIST_VOIDMAGE,
        "Separatist Voidmage",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text(
            "When this creature enters, you may return target creature to its owner's hand.",
        ),
    )
}
