use crate::ids::MOLTEN_MONSTROSITY;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Molten Monstrosity: This spell costs {X} less to cast, where X is the greatest power among creatures you control.
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLTEN_MONSTROSITY,
        "Molten Monstrosity",
        "{7}{R}",
        &["Hellion"],
        5,
        5,
    )
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::GreatestPower,
    }))
    .with_keywords(&[Trample])
}
