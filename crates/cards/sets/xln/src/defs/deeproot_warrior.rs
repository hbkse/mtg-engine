use crate::ids::DEEPROOT_WARRIOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deeproot Warrior: Whenever this creature becomes blocked, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPROOT_WARRIOR,
        "Deeproot Warrior",
        "{1}{G}",
        &["Merfolk", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever this creature becomes blocked, it gets +1/+1 until end of turn."),
    )
}
