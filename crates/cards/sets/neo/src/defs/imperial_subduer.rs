use crate::helpers::*;
use crate::ids::IMPERIAL_SUBDUER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Imperial Subduer: Whenever a Samurai or Warrior you control attacks alone, tap target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIAL_SUBDUER,
        "Imperial Subduer",
        "{2}{W}",
        &["Human", "Samurai"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(samurai_or_warrior_you_control()),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever a Samurai or Warrior you control attacks alone, tap target creature you don't control."),
    )
}
