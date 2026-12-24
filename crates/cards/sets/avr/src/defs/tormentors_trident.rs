use crate::ids::TORMENTORS_TRIDENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Tormentor's Trident: Equipped creature gets +3/+0 and attacks each combat if able.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TORMENTORS_TRIDENT, "Tormentor's Trident", "{2}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
}
