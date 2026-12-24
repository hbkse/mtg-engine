use crate::ids::SEA_KINGS_BLESSING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Sea Kings' Blessing: One or more target creatures become blue until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEA_KINGS_BLESSING, "Sea Kings' Blessing", "{U}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().any_number()],
        Effect::until_end_of_turn(
            Objects::EachTarget,
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Blue]),
                ..Default::default()
            }),
        ),
    )
}
