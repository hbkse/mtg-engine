use crate::helpers::*;
use crate::ids::REALMBREAKERS_GRASP;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Realmbreaker's Grasp: Enchant artifact or creature
// Enchanted permanent can't attack or block, and its activated abilities can't be activated unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        REALMBREAKERS_GRASP,
        "Realmbreaker's Grasp",
        "{1}{W}",
        artifact_or_creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(
        StaticAbility::cant_be_activated(ObjectFilter::attached()).except_mana_abilities(),
    ))
}
