use crate::helpers::*;
use crate::ids::CHAMPION_OF_THE_PARISH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Champion of the Parish: Whenever another Human you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_THE_PARISH,
        "Champion of the Parish",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Human")
                    .other(),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text(
            "Whenever another Human you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
