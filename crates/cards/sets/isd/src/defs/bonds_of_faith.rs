use crate::ids::BONDS_OF_FAITH;

use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bonds of Faith: Enchant creature
// Enchanted creature gets +2/+2 as long as it's a Human. Otherwise, it can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BONDS_OF_FAITH,
        "Bonds of Faith",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    // Rule 303.4: +2/+2 as long as it's a Human; otherwise it can't
    // attack or block.
    .with_ability(Ability::anthem(
        ObjectFilter::attached().subtype("Human"),
        2,
        2,
    ))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached().not_subtype("Human"),
        restriction: Restriction::CantAttack,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached().not_subtype("Human"),
        restriction: Restriction::CantBlock,
    }))
}
