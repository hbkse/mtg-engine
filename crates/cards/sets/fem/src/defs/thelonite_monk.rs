use crate::ids::THELONITE_MONK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thelonite Monk: {T}, Sacrifice a green creature: Target land becomes a Forest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THELONITE_MONK,
        "Thelonite Monk",
        "{2}{G}{G}",
        &["Insect", "Monk", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().color(Color::Green).you_control()),
            ],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Forest".into()]),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("{T}, Sacrifice a green creature: Target land becomes a Forest."),
    )
}
