use crate::helpers::*;
use crate::ids::CAPTIVATING_UNICORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Captivating Unicorn: Constellation — Whenever an enchantment you control enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTIVATING_UNICORN,
        "Captivating Unicorn",
        "{4}{W}",
        &["Unicorn"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Constellation — Whenever an enchantment you control enters, tap target creature an opponent controls."),
    )
}
