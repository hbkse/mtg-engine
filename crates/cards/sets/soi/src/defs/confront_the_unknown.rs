use crate::helpers::*;
use crate::ids::CONFRONT_THE_UNKNOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Confront the Unknown: Investigate, then target creature gets +1/+1 until end of turn for each Clue you control. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    let clues = || count(ObjectFilter::permanent().subtype("Clue").you_control());
    CardDefinition::instant(CONFRONT_THE_UNKNOWN, "Confront the Unknown", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::investigate(),
            Effect::Pump {
                what: Objects::Target(0),
                power: clues(),
                toughness: clues(),
            },
        ]),
    )
}
