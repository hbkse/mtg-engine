use crate::ids::CHAMPION_OF_THE_PERISHED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Champion of the Perished: Whenever another Zombie you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_THE_PERISHED,
        "Champion of the Perished",
        "{B}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Zombie")
                    .other(),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever another Zombie you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
