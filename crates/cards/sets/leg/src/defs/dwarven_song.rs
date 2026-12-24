use crate::ids::DWARVEN_SONG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Dwarven Song: One or more target creatures become red until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DWARVEN_SONG, "Dwarven Song", "{R}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().any_number()],
        Effect::until_end_of_turn(
            Objects::EachTarget,
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Red]),
                ..Default::default()
            }),
        ),
    )
}
