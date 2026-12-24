use crate::helpers::*;
use crate::ids::PESTILENT_HAZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pestilent Haze: Choose one —
// • All creatures get -2/-2 until end of turn.
// • Remove two loyalty counters from each planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PESTILENT_HAZE, "Pestilent Haze", "{1}{B}{B}").modal(vec![
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ),
        (
            vec![],
            Effect::RemoveCounters {
                from: Objects::Matching(planeswalker()),
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(2),
            },
        ),
    ])
}
