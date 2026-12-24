use crate::ids::HUMBLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Humble: Until end of turn, target creature loses all abilities and has base power and toughness 0/1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUMBLE, "Humble", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                set_base_pt: Some((0, 1)),
                ..Default::default()
            }),
        ),
    )
}
