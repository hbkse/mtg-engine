use crate::helpers::*;
use crate::ids::OLIVIAS_WRATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Olivia's Wrath: Each non-Vampire creature gets -X/-X until end of turn, where X is the number of Vampires you control.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is determined once as this resolves.
    let x = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Vampire").you_control(),
            )),
            -1,
        )
    };
    CardDefinition::sorcery(OLIVIAS_WRATH, "Olivia's Wrath", "{4}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().not_subtype("Vampire")),
            power: x(),
            toughness: x(),
        },
    )
}
