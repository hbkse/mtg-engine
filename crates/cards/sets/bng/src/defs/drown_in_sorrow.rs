use crate::ids::DROWN_IN_SORROW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drown in Sorrow: All creatures get -2/-2 until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DROWN_IN_SORROW, "Drown in Sorrow", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
            Effect::scry(1),
        ]),
    )
}
