use crate::helpers::*;
use crate::ids::AURORA_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aurora Griffin: Flying
// {W}: Target permanent becomes white until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURORA_GRIFFIN,
        "Aurora Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::White]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{W}: Target permanent becomes white until end of turn."),
    )
}
