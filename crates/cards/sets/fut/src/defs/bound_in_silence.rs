use crate::ids::BOUND_IN_SILENCE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Bound in Silence: Enchant creature
// Enchanted creature can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BOUND_IN_SILENCE,
        "Bound in Silence",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .also_type(CardType::Kindred)
    .with_subtypes(&["Rebel", "Aura"])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
}
