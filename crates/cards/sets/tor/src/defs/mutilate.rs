use crate::helpers::*;
use crate::ids::MUTILATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mutilate: All creatures get -1/-1 until end of turn for each Swamp you control.
pub fn card() -> CardDefinition {
    let minus = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            )),
            -1,
        )
    };
    CardDefinition::sorcery(MUTILATE, "Mutilate", "{2}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: minus(),
            toughness: minus(),
        },
    )
}
