use crate::helpers::*;
use crate::ids::MERCURIAL_TRANSFORMATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Mercurial Transformation: Until end of turn, target nonland permanent loses all abilities and becomes your choice of a blue Frog creature with base power and toughness 1/1 or a blue Octopus creature with base power and toughness 4/4.
pub fn card() -> CardDefinition {
    let becomes = |subtype: &str, p: i32| {
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_types: Some(vec![CardType::Creature]),
                set_subtypes: Some(strings(&[subtype])),
                set_colors: Some(vec![Color::Blue]),
                set_base_pt: Some((p, p)),
                lose_all_abilities: true,
                ..Default::default()
            }),
        )
    };
    CardDefinition::sorcery(
        MERCURIAL_TRANSFORMATION,
        "Mercurial Transformation",
        "{1}{U}",
    )
    .with_subtypes(&["Lesson"])
    .spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::ChoiceOf(vec![becomes("Frog", 1), becomes("Octopus", 4)]),
    )
}
