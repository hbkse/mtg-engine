use crate::helpers::*;
use crate::ids::NOXIOUS_GRASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Noxious Grasp: Destroy target creature or planeswalker that's green or white. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOXIOUS_GRASP, "Noxious Grasp", "{1}{B}").spell(
        vec![TargetSpec::object(
            creature_or_planeswalker()
                .color(Color::Green)
                .color(Color::White),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(1),
        ]),
    )
}
