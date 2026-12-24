use crate::ids::KNIGHT_OF_THE_STAMPEDE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Knight of the Stampede: Dinosaur spells you cast cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_STAMPEDE,
        "Knight of the Stampede",
        "{3}{G}",
        &["Human", "Knight"],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Dinosaur"),
        amount: 2,
        per: None,
    }))
}
