use crate::helpers::*;
use crate::ids::GATEBREAKER_RAM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gatebreaker Ram: This creature gets +1/+1 for each Gate you control.
// As long as you control two or more Gates, this creature has vigilance and trample.
pub fn card() -> CardDefinition {
    let gates = || ObjectFilter::permanent().subtype("Gate").you_control();
    let two_gates = || control_at_least(gates(), 2);
    CardDefinition::creature(
        GATEBREAKER_RAM,
        "Gatebreaker Ram",
        "{2}{G}",
        &["Sheep"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(gates()),
        toughness: count(gates()),
    }))
    .with_ability(self_static(
        two_gates(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
    .with_ability(self_static(
        two_gates(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
