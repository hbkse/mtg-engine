use crate::ids::ETHERIUM_SCULPTOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Etherium Sculptor: Artifact spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHERIUM_SCULPTOR,
        "Etherium Sculptor",
        "{1}{U}",
        &["Vedalken", "Artificer"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Artifact),
        amount: 1,
        per: None,
    }))
}
