use crate::ids::REVOKE_PRIVILEGES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, TapCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Revoke Privileges: Enchant creature
// Enchanted creature can't attack, block, or crew Vehicles.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        REVOKE_PRIVILEGES,
        "Revoke Privileges",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    // Rules 702.122a / 101.2: it can't be tapped to pay a crew cost.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantTapFor(TapCost::Crew),
    }))
}
