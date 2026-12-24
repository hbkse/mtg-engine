use crate::ids::ABOUT_FACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// About Face: Switch target creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABOUT_FACE, "About Face", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::SwitchPowerToughness,
        ),
    )
}
