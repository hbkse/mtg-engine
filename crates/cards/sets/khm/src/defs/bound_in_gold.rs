use crate::ids::BOUND_IN_GOLD;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, TapCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bound in Gold: Enchant permanent
// Enchanted permanent can't attack, block, or crew Vehicles, and its activated abilities can't be activated unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BOUND_IN_GOLD,
        "Bound in Gold",
        "{2}{W}",
        ObjectFilter::permanent(),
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
    .with_ability(Ability::Static(
        StaticAbility::cant_be_activated(ObjectFilter::attached()).except_mana_abilities(),
    ))
}
