use crate::ids::BLOODSHED_FEVER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bloodshed Fever: Enchant creature
// Enchanted creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BLOODSHED_FEVER,
        "Bloodshed Fever",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
