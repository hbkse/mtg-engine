use crate::helpers::*;
use crate::ids::ESSENCE_PULSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Essence Pulse: You gain 2 life. Each creature gets -X/-X until end of turn, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X counts the 2 life just gained too.
    let minus_x = || Amount::Scaled(Box::new(Amount::life_gained_this_turn()), -1);
    CardDefinition::sorcery(ESSENCE_PULSE, "Essence Pulse", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_life(2),
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: minus_x(),
                toughness: minus_x(),
            },
        ]),
    )
}
