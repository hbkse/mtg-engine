use crate::ids::STARNHEIM_COURSER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Starnheim Courser: Flying
// Artifact and enchantment spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARNHEIM_COURSER,
        "Starnheim Courser",
        "{2}{W}",
        &["Pegasus"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Enchantment]),
        amount: 1,
        per: None,
    }))
}
