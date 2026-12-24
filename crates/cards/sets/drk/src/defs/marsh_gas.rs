use crate::ids::MARSH_GAS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Marsh Gas: All creatures get -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MARSH_GAS, "Marsh Gas", "{B}").spell(
        vec![],
        // Rule 611.2c: the creatures there as it resolves.
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(0),
        },
    )
}
