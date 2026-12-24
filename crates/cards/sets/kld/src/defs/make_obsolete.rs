use crate::helpers::*;
use crate::ids::MAKE_OBSOLETE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Make Obsolete: Creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAKE_OBSOLETE, "Make Obsolete", "{2}{B}").spell(
        vec![],
        // Rule 611.2c: only the creatures there as it resolves.
        Effect::Pump {
            what: Objects::Matching(opponents_creatures()),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        },
    )
}
