use crate::helpers::*;
use crate::ids::EVOLUTIONARY_ESCALATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Evolutionary Escalation: At the beginning of your upkeep, put three +1/+1 counters on target creature you control and three +1/+1 counters on target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EVOLUTIONARY_ESCALATION, "Evolutionary Escalation", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::object(opponents_creature()).separate_word(),
                ],
                put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 3),
            )
            .with_text(
                "At the beginning of your upkeep, put three +1/+1 counters on target creature you control and three +1/+1 counters on target creature an opponent controls.",
            ),
        )
}
