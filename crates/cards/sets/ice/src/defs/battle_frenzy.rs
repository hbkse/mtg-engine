use crate::helpers::*;
use crate::ids::BATTLE_FRENZY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Battle Frenzy: Green creatures you control get +1/+1 until end of turn.
// Nongreen creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATTLE_FRENZY, "Battle Frenzy", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::pump(
                Objects::Matching(creatures_you_control().color(Color::Green)),
                1,
                1,
            ),
            Effect::pump(
                Objects::Matching(creatures_you_control().not_color(Color::Green)),
                1,
                0,
            ),
        ]),
    )
}
