use crate::helpers::*;
use crate::ids::SUNSTAR_CHAPLAIN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunstar Chaplain: At the beginning of your end step, if you control two or more tapped creatures, put a +1/+1 counter on target creature you control.
// {2}, Remove a +1/+1 counter from a creature you control: Tap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSTAR_CHAPLAIN,
        "Sunstar Chaplain",
        "{1}{W}",
        &["Human", "Cleric"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::creature().tapped(true), 2),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text("At the beginning of your end step, if you control two or more tapped creatures, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::remove_counters_from(ObjectFilter::creature().you_control(), CounterKind::PlusOnePlusOne, 1),
            ],
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}, Remove a +1/+1 counter from a creature you control: Tap target artifact or creature."),
    )
}
