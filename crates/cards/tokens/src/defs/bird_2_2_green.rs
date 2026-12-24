use crate::helpers::landfall;
use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// A 2/2 green Bird creature token with "Whenever a land you control
/// enters, this token gets +1/+0 until end of turn."
pub fn token() -> CardDefinition {
    creature("Bird", &[Color::Green], &["Bird"], 2, 2).with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(1, 0)).with_text(
            "Whenever a land you control enters, this token gets +1/+0 until end of turn.",
        ),
    )
}
