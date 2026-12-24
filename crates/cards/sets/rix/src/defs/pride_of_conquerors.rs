use crate::helpers::*;
use crate::ids::PRIDE_OF_CONQUERORS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Pride of Conquerors: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Creatures you control get +1/+1 until end of turn. If you have the city's blessing, those creatures get +2/+2 until end of turn instead.
pub fn card() -> CardDefinition {
    let pump = |n: i32| Effect::Pump {
        what: Objects::Matching(creatures_you_control()),
        power: Amount::Fixed(n),
        toughness: Amount::Fixed(n),
    };
    CardDefinition::instant(PRIDE_OF_CONQUERORS, "Pride of Conquerors", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 702.131a: ascend is the spell's first instruction.
            Effect::ascend(),
            Effect::if_else(Condition::citys_blessing(), pump(2), pump(1)),
        ]),
    )
}
