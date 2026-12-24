use crate::ids::MORALE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Morale: Attacking creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MORALE, "Morale", "{1}{W}{W}").spell(
        vec![],
        // Rule 611.2c: the creatures attacking as it resolves.
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().attacking()),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    )
}
