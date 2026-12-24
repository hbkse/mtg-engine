use crate::helpers::*;
use crate::ids::GIXIAN_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Gixian Infiltrator: Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIXIAN_INFILTRATOR,
        "Gixian Infiltrator",
        "{1}{B}",
        &["Phyrexian", "Human"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().other()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text(
            "Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.",
        ),
    )
}
