use crate::helpers::*;
use crate::ids::CHRONATOG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Chronatog: {0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHRONATOG, "Chronatog", "{1}{U}", &["Atog"], 1, 2).with_ability(
        Ability::activated_once_per_turn(
            vec![mana("{0}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(3, 3),
                Effect::SkipTurns {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("{0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once each turn."),
    )
}
