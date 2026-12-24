use crate::ids::DETAINED_BY_LEGIONNAIRES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Detained by Legionnaires: Enchant creature
// Enchanted creature can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DETAINED_BY_LEGIONNAIRES,
        "Detained by Legionnaires",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
}
