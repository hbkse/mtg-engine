use crate::ids::GIFT_OF_TUSKS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Gift of Tusks: Until end of turn, target creature loses all abilities and becomes a green Elephant with base power and toughness 3/3.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIFT_OF_TUSKS, "Gift of Tusks", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                set_colors: Some(vec![Color::Green]),
                set_subtypes: Some(vec!["Elephant".into()]),
                set_base_pt: Some((3, 3)),
                ..Default::default()
            }),
        ),
    )
}
