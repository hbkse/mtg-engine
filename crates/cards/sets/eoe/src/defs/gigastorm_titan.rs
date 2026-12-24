use crate::ids::GIGASTORM_TITAN;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Gigastorm Titan: This spell costs {3} less to cast if you've cast another spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIGASTORM_TITAN,
        "Gigastorm Titan",
        "{4}{U}",
        &["Elemental"],
        4,
        4,
    )
    // This spell's own cast event is recorded only after its costs are
    // paid (601.2i), so any cast event this turn is another spell's.
    .with_ability(Ability::CostsLess {
        amount: 3,
        per: None,
        condition: Some(Condition::happened_this_turn(EventFilter::cast(
            Who::You,
            ObjectFilter::spell(),
        ))),
    })
}
