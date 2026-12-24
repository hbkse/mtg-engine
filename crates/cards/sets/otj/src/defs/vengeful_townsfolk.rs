use crate::helpers::*;
use crate::ids::VENGEFUL_TOWNSFOLK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;

// Vengeful Townsfolk: Whenever one or more other creatures you control die, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_TOWNSFOLK,
        "Vengeful Townsfolk",
        "{2}{W}",
        &["Human", "Citizen"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(creatures_you_control().other())),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever one or more other creatures you control die, put a +1/+1 counter on this creature."),
    )
}
