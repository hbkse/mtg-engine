use crate::ids::TRANSMUTATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Transmutation: Switch target creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRANSMUTATION, "Transmutation", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::SwitchPowerToughness,
        ),
    )
}
