use crate::ids::MEMORY_CRYSTAL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Memory Crystal: Buyback costs cost {2} less.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MEMORY_CRYSTAL, "Memory Crystal", "{3}").with_ability(Ability::Static(
        StaticAbility::BuybackCostReduction { amount: 2 },
    ))
}
