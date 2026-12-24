use crate::helpers::*;
use crate::ids::DRAG_TO_THE_BOTTOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Drag to the Bottom: Domain — Each creature gets -X/-X until end of turn, where X is 1 plus the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAG_TO_THE_BOTTOM, "Drag to the Bottom", "{2}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: Amount::Scaled(Box::new(Amount::Plus(Box::new(domain()), 1)), -1),
            toughness: Amount::Scaled(Box::new(Amount::Plus(Box::new(domain()), 1)), -1),
        },
    )
}
