use crate::ids::FORTIFYING_DRAUGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fortifying Draught: You gain 2 life. Target creature gets +X/+X until end of turn, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORTIFYING_DRAUGHT, "Fortifying Draught", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_life(2),
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::life_gained_this_turn(),
                toughness: Amount::life_gained_this_turn(),
            },
        ]),
    )
}
