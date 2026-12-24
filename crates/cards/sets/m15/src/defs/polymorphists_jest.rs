use crate::helpers::*;
use crate::ids::POLYMORPHISTS_JEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Polymorphist's Jest: Until end of turn, each creature target player controls loses all abilities and becomes a blue Frog with base power and toughness 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(POLYMORPHISTS_JEST, "Polymorphist's Jest", "{1}{U}{U}").spell(
        vec![TargetSpec::player()],
        // Rule 611.2c: the creatures are fixed as it resolves; 205.1a: "a
        // Frog" replaces its creature types.
        Effect::until_end_of_turn(
            Objects::Matching(
                ObjectFilter::creature().controlled_by(ControllerFilter::TargetPlayer(0)),
            ),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                set_colors: Some(vec![Color::Blue]),
                set_subtypes: Some(strings(&["Frog"])),
                set_base_pt: Some((1, 1)),
                ..Default::default()
            }),
        ),
    )
}
