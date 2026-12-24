use crate::helpers::*;
use crate::ids::VONAS_HUNGER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vona's Hunger: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Each opponent sacrifices a creature of their choice. If you have the city's blessing, instead each opponent sacrifices half the creatures they control of their choice, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VONAS_HUNGER, "Vona's Hunger", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 702.131a: ascend is the spell's first instruction.
            Effect::ascend(),
            Effect::if_else(
                Condition::citys_blessing(),
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    // Rule 107.1a: rounded up.
                    count: Amount::Half {
                        of: Box::new(count(opponents_creatures())),
                        round_up: true,
                    },
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ),
        ]),
    )
}
