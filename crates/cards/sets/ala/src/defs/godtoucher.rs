use crate::helpers::*;
use crate::ids::GODTOUCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Godtoucher: {1}{W}, {T}: Prevent all damage that would be dealt to target creature with power 5 or greater this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GODTOUCHER,
        "Godtoucher",
        "{3}{G}",
        &["Elf", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(5))],
            DamageShield::to(DamageTo::Target(0)).effect(),
        )
        .with_text("{1}{W}, {T}: Prevent all damage that would be dealt to target creature with power 5 or greater this turn."),
    )
}
