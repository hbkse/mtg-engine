use crate::ids::GEIST_OF_SAINT_THALIA;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Geist of Saint Thalia: Flying Noncreature spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEIST_OF_SAINT_THALIA,
        "Geist of Saint Thalia",
        "{1}{U}",
        &["Spirit", "Cleric"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().not_type(CardType::Creature),
        amount: 1,
        per: None,
    }))
}
