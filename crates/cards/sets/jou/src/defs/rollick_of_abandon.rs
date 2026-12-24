use crate::ids::ROLLICK_OF_ABANDON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rollick of Abandon: All creatures get +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROLLICK_OF_ABANDON, "Rollick of Abandon", "{3}{R}{R}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(-2),
        },
    )
}
