use crate::ids::STEAL_ENCHANTMENT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Steal Enchantment: Enchant enchantment
// You control enchanted enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STEAL_ENCHANTMENT,
        "Steal Enchantment",
        "{U}{U}",
        ObjectFilter::permanent().with_type(CardType::Enchantment),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
