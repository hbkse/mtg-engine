use crate::helpers::*;
use crate::ids::HUNT_THE_HUNTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hunt the Hunter: Target green creature you control gets +2/+2 until end of turn. It fights target green creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNT_THE_HUNTER, "Hunt the Hunter", "{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control().color(Color::Green)),
            TargetSpec::object(
                ObjectFilter::creature()
                    .opponent_controls()
                    .color(Color::Green),
            ),
        ],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
