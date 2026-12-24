use crate::ids::VOIDWIELDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Voidwielder: When this creature enters, you may return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOIDWIELDER,
        "Voidwielder",
        "{4}{U}",
        &["Human", "Wizard"],
        1,
        4,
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
