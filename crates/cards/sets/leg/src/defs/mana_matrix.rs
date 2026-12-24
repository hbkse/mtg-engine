use crate::ids::MANA_MATRIX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Mana Matrix: Instant and enchantment spells you cast cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANA_MATRIX, "Mana Matrix", "{6}").with_ability(Ability::Static(
        StaticAbility::cost_reduction_mana(
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Enchantment]),
            "{2}",
        ),
    ))
}
