use crate::helpers::*;
use crate::ids::GOLDEN_DEMISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Golden Demise: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// All creatures get -2/-2 until end of turn. If you have the city's blessing, instead only creatures your opponents control get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    let shrink = |filter: ObjectFilter| Effect::Pump {
        what: Objects::Matching(filter),
        power: Amount::Fixed(-2),
        toughness: Amount::Fixed(-2),
    };
    CardDefinition::sorcery(GOLDEN_DEMISE, "Golden Demise", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 702.131a: ascend is the spell's first instruction.
            Effect::ascend(),
            Effect::if_else(
                Condition::citys_blessing(),
                shrink(opponents_creatures()),
                shrink(ObjectFilter::creature()),
            ),
        ]),
    )
}
