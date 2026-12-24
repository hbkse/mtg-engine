use crate::helpers::*;
use crate::ids::TERMINAL_CRITICISM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Terminal Criticism: Destroy target creature or planeswalker that's blue or red. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TERMINAL_CRITICISM, "Terminal Criticism", "{1}{B}").spell(
        vec![TargetSpec::object(
            creature_or_planeswalker()
                .color(Color::Blue)
                .color(Color::Red),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(1),
        ]),
    )
}
