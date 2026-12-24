use crate::ids::INFEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Infest: All creatures get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INFEST, "Infest", "{1}{B}{B}").spell(
        vec![],
        // Rule 611.2c: the creatures as it resolves.
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-2),
        },
    )
}
