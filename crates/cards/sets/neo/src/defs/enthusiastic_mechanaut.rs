use crate::ids::ENTHUSIASTIC_MECHANAUT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Enthusiastic Mechanaut: Flying
// Artifact spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENTHUSIASTIC_MECHANAUT,
        "Enthusiastic Mechanaut",
        "{U}{R}",
        &["Goblin", "Artificer"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Artifact),
        amount: 1,
        per: None,
    }))
}
