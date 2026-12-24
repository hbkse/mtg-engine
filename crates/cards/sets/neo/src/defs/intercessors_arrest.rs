use crate::ids::INTERCESSORS_ARREST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, TapCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Intercessor's Arrest: Enchant permanent
// Enchanted permanent can't attack, block, or crew Vehicles. Its activated abilities can't be activated unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INTERCESSORS_ARREST,
        "Intercessor's Arrest",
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
