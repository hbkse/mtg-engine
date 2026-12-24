use crate::ids::FUNGAL_COLOSSUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fungal Colossus: This spell costs {X} less to cast, where X is the number of differently named lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUNGAL_COLOSSUS,
        "Fungal Colossus",
        "{6}{G}",
        &["Fungus", "Beast"],
        5,
        5,
    )
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().with_type(Land).you_control()),
        what: Aggregate::DistinctNames,
    }))
}
