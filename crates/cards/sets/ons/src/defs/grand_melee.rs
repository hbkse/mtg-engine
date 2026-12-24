use crate::helpers::*;
use crate::ids::GRAND_MELEE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Grand Melee: All creatures attack each combat if able.
// All creatures block each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAND_MELEE, "Grand Melee", "{3}{R}")
        .with_ability(restricted(
            ObjectFilter::creature(),
            Restriction::AttacksEachCombatIfAble,
        ))
        .with_ability(restricted(
            ObjectFilter::creature(),
            Restriction::BlocksIfAble,
        ))
}
