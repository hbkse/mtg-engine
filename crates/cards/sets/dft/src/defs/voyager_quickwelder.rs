use crate::ids::VOYAGER_QUICKWELDER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Voyager Quickwelder: Artifact spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOYAGER_QUICKWELDER,
        "Voyager Quickwelder",
        "{2}{W}",
        &["Robot", "Artificer"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Artifact),
        amount: 1,
        per: None,
    }))
}
