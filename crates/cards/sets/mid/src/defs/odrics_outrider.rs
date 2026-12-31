use crate::helpers::*;
use crate::ids::ODRICS_OUTRIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Odric's Outrider: Whenever this creature or another creature you control dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ODRICS_OUTRIDER,
        "Odric's Outrider",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            // "This creature or another creature you control": any creature you control.
            Trigger::dies(this_or(creatures_you_control())),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("Whenever this creature or another creature you control dies, put a +1/+1 counter on target creature you control."),
    )
}
