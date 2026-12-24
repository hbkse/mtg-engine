use crate::ids::TOUCH_OF_DARKNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Touch of Darkness: One or more target creatures become black until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TOUCH_OF_DARKNESS, "Touch of Darkness", "{B}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().any_number()],
        Effect::until_end_of_turn(
            Objects::EachTarget,
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Black]),
                ..Default::default()
            }),
        ),
    )
}
