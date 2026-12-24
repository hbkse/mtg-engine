use crate::ids::SINGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Singe: Singe deals 1 damage to target creature. That creature becomes black until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SINGE, "Singe", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            // Rule 613.1e: a color-changing effect replaces its old colors.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Black]),
                    ..Default::default()
                }),
            ),
        ]),
    )
}
