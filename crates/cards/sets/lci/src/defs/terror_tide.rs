use crate::helpers::*;
use crate::ids::TERROR_TIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Terror Tide: Fathomless descent — All creatures get -X/-X until end of turn, where X is the number of permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    let x = || {
        Amount::Scaled(
            Box::new(count(permanent_card(FilterZone::Graveyard).you_control())),
            -1,
        )
    };
    CardDefinition::sorcery(TERROR_TIDE, "Terror Tide", "{2}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: x(),
            toughness: x(),
        },
    )
}
