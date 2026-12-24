use crate::ids::SYLVAN_PARADISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Sylvan Paradise: One or more target creatures become green until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYLVAN_PARADISE, "Sylvan Paradise", "{G}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().any_number()],
        Effect::until_end_of_turn(
            Objects::EachTarget,
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Green]),
                ..Default::default()
            }),
        ),
    )
}
