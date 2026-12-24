use crate::helpers::*;
use crate::ids::PETRIFY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Petrify: Enchant artifact or creature
// Enchanted permanent can't attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(PETRIFY, "Petrify", "{1}{W}", artifact_or_creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttackOrBlock,
        }))
        // Rules 602.5 / 101.2: mana abilities included.
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::attached(),
        )))
}
