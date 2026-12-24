use crate::ids::GUISE_OF_FIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Guise of Fire: Enchant creature
// Enchanted creature gets +1/-1 and attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GUISE_OF_FIRE,
        "Guise of Fire",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, -1))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
