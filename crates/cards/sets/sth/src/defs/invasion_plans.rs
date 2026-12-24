use crate::ids::INVASION_PLANS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Invasion Plans: All creatures block each combat if able.
// The attacking player chooses how each creature blocks each combat.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INVASION_PLANS, "Invasion Plans", "{2}{R}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::BlocksIfAble,
        }))
        .with_ability(Ability::Static(StaticAbility::AttackingPlayerChoosesBlocks))
}
