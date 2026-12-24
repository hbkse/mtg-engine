use crate::helpers::*;
use crate::ids::TURN_TO_FROG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Turn to Frog: Until end of turn, target creature loses all abilities and becomes a blue Frog with base power and toughness 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURN_TO_FROG, "Turn to Frog", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        // Rule 205.1a: "a Frog" replaces its creature types, keeping its
        // card types.
        Effect::until_end_of_turn(
            Objects::Target(0),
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
