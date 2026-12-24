use crate::ids::VIRIDESCENT_WISPS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Viridescent Wisps: Target creature becomes green and gets +1/+0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIRIDESCENT_WISPS, "Viridescent Wisps", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 613.1e: a color-changing effect replaces its old colors.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Green]),
                    ..Default::default()
                }),
            ),
            Effect::pump(0, 1, 0),
            Effect::draw(1),
        ]),
    )
}
