use crate::helpers::*;
use crate::ids::PLANAR_DESPAIR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Planar Despair: Domain — All creatures get -1/-1 until end of turn for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    let minus = || Amount::Scaled(Box::new(domain()), -1);
    CardDefinition::sorcery(PLANAR_DESPAIR, "Planar Despair", "{3}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: minus(),
            toughness: minus(),
        },
    )
}
