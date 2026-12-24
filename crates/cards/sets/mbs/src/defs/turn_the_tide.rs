use crate::helpers::*;
use crate::ids::TURN_THE_TIDE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Turn the Tide: Creatures your opponents control get -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURN_THE_TIDE, "Turn the Tide", "{1}{U}").spell(
        vec![],
        // Rule 611.2c: the creatures as the spell resolves.
        Effect::Pump {
            what: Objects::Matching(opponents_creatures()),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(0),
        },
    )
}
