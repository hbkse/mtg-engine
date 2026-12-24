use crate::ids::NIGHTMARES_THIRST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nightmare's Thirst: You gain 1 life. Target creature gets -X/-X until end of turn, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X counts the life just gained too.
    let minus_x = || Amount::Scaled(Box::new(Amount::life_gained_this_turn()), -1);
    CardDefinition::instant(NIGHTMARES_THIRST, "Nightmare's Thirst", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_life(1),
            Effect::Pump {
                what: Objects::Target(0),
                power: minus_x(),
                toughness: minus_x(),
            },
        ]),
    )
}
