use crate::helpers::*;
use crate::ids::HIGH_SENTINELS_OF_ARASHIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// High Sentinels of Arashin: Flying
// This creature gets +1/+1 for each other creature you control with a +1/+1 counter on it.
// {3}{W}: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    let others = || {
        count(
            creatures_you_control()
                .other()
                .with_counter(CounterKind::PlusOnePlusOne),
        )
    };
    CardDefinition::creature(
        HIGH_SENTINELS_OF_ARASHIN,
        "High Sentinels of Arashin",
        "{3}{W}",
        &["Bird", "Soldier"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: others(),
        toughness: others(),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![TargetSpec::creature()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("{3}{W}: Put a +1/+1 counter on target creature."),
    )
}
