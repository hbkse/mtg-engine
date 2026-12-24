use crate::ids::JUKAI_NATURALIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Jukai Naturalist: Lifelink
// Enchantment spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUKAI_NATURALIST,
        "Jukai Naturalist",
        "{G}{W}",
        &["Human", "Monk"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Lifelink])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Enchantment),
        amount: 1,
        per: None,
    }))
}
