use crate::ids::NORWOOD_WARRIOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Norwood Warrior: Whenever this creature becomes blocked, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORWOOD_WARRIOR,
        "Norwood Warrior",
        "{2}{G}",
        &["Elf", "Warrior"],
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
