use crate::ids::JHOIRAS_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Jhoira's Familiar: Flying
// Historic spells you cast cost {1} less to cast. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOIRAS_FAMILIAR,
        "Jhoira's Familiar",
        "{4}",
        &["Bird"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().historic(),
        amount: 1,
        per: None,
    }))
}
