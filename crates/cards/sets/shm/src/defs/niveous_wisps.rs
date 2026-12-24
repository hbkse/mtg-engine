use crate::ids::NIVEOUS_WISPS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Niveous Wisps: Target creature becomes white until end of turn. Tap that creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NIVEOUS_WISPS, "Niveous Wisps", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 613.1e: a color-changing effect replaces its old colors.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::White]),
                    ..Default::default()
                }),
            ),
            Effect::Tap(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
