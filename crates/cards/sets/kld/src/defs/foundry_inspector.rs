use crate::ids::FOUNDRY_INSPECTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Foundry Inspector: Artifact spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOUNDRY_INSPECTOR,
        "Foundry Inspector",
        "{3}",
        &["Construct"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Artifact),
        amount: 1,
        per: None,
    }))
}
