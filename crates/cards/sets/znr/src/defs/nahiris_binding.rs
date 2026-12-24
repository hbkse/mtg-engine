use crate::helpers::*;
use crate::ids::NAHIRIS_BINDING;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nahiri's Binding: Enchant creature or planeswalker
// Enchanted permanent can't attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NAHIRIS_BINDING,
        "Nahiri's Binding",
        "{1}{W}{W}",
        creature_or_planeswalker(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
