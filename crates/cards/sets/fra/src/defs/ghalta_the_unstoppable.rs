use crate::ids::GHALTA_THE_UNSTOPPABLE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ghalta the Unstoppable: This spell costs {X} less to cast, where X is the greatest power among creatures you control.
// Trample
// Other creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHALTA_THE_UNSTOPPABLE,
        "Ghalta the Unstoppable",
        "{8}{G}",
        &["Elder", "Dinosaur"],
        8,
        8,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::GreatestPower,
    }))
    .with_keywords(&[Trample])
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control().other(),
        Trample,
    ))
}
