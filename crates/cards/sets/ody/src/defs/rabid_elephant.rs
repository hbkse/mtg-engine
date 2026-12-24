use crate::helpers::*;
use crate::ids::RABID_ELEPHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rabid Elephant: Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each creature blocking it.
pub fn card() -> CardDefinition {
    let x = || {
        Amount::Scaled(
            Box::new(count(ObjectFilter::creature().in_combat_with_source())),
            2,
        )
    };
    CardDefinition::creature(RABID_ELEPHANT, "Rabid Elephant", "{4}{G}", &["Elephant"], 3, 4)
    .with_ability(Ability::triggered(Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: false, by: None }, vec![], Effect::Pump { what: Objects::This, power: x(), toughness: x() }).with_text("Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each creature blocking it."))
}
