use crate::helpers::*;
use crate::ids::REFUTE_DESTINY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Refute Destiny: Exile target creature or planeswalker that's green or blue. Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REFUTE_DESTINY, "Refute Destiny", "{1}{W}").spell(
        vec![TargetSpec::object(
            creature_or_planeswalker()
                .color(Color::Green)
                .color(Color::Blue),
        )],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::surveil(1)]),
    )
}
