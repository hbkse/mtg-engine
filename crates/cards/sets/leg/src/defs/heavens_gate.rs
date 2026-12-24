use crate::ids::HEAVENS_GATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Heaven's Gate: One or more target creatures become white until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEAVENS_GATE, "Heaven's Gate", "{W}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().any_number()],
        Effect::until_end_of_turn(
            Objects::EachTarget,
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::White]),
                ..Default::default()
            }),
        ),
    )
}
