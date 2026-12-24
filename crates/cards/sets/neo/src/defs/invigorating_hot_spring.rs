use crate::helpers::*;
use crate::ids::INVIGORATING_HOT_SPRING;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invigorating Hot Spring: This enchantment enters with four +1/+1 counters on it.
// Modified creatures you control have haste. (Equipment, Auras you control, and counters are modifications.)
// Remove a +1/+1 counter from this enchantment: Put a +1/+1 counter on target creature you control. Activate only as a sorcery and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INVIGORATING_HOT_SPRING, "Invigorating Hot Spring", "{1}{R}{G}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(4),
            condition: None,
        }))
        .with_ability(Ability::grant(
            creatures_you_control().modified(true),
            Keyword::Haste,
        ))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                once_per_turn: true,
                ..ActivatedAbility::new(
                    vec![Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    }],
                    vec![TargetSpec::object(creatures_you_control())],
                    plus_one_counter(Objects::Target(0)),
                )
            })
            .with_text("Remove a +1/+1 counter from this enchantment: Put a +1/+1 counter on target creature you control. Activate only as a sorcery and only once each turn."),
        )
}
