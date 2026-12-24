use crate::ids::PACIFISM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pacifism: Enchant creature. Enchanted creature can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(PACIFISM, "Pacifism", "{1}{W}", ObjectFilter::creature()).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttackOrBlock,
        }),
    )
}
