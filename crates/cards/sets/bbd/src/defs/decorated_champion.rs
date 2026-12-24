use crate::ids::DECORATED_CHAMPION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Decorated Champion: Whenever another Warrior your team controls enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DECORATED_CHAMPION,
        "Decorated Champion",
        "{1}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Warrior")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another Warrior your team controls enters, put a +1/+1 counter on this creature."),
    )
}
