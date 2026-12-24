use crate::helpers::*;
use crate::ids::GHALTA_PRIMAL_HUNGER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};

// Ghalta, Primal Hunger: This spell costs {X} less to cast, where X is the total power of creatures you control. Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHALTA_PRIMAL_HUNGER,
        "Ghalta, Primal Hunger",
        "{10}{G}{G}",
        &["Elder", "Dinosaur"],
        12,
        12,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::TotalPower,
    }))
    .with_keywords(&[Trample])
}
