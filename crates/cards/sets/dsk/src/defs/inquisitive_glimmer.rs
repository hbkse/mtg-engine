use crate::ids::INQUISITIVE_GLIMMER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::target::ObjectFilter;

// Inquisitive Glimmer: Enchantment spells you cast cost {1} less to cast.
// Unlock costs you pay cost {1} less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INQUISITIVE_GLIMMER,
        "Inquisitive Glimmer",
        "{W}{U}",
        &["Fox", "Glimmer"],
        2,
        3,
    )
    .also_type(Enchantment)
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(Enchantment),
        amount: 1,
        per: None,
    }))
    // Rules 116.2m / 118.7a.
    .with_ability(Ability::Static(StaticAbility::UnlockCostReduction {
        amount: 1,
    }))
}
