use crate::ids::WILD_SHAPE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Wild Shape: Choose one. Until end of turn, target creature you control has that base power and toughness, becomes that creature type, and gains that ability.
// • 1/3 Turtle with hexproof.
// • 1/5 Spider with reach.
// • 3/3 Elephant with trample.
pub fn card() -> CardDefinition {
    let mode = |power: i32, toughness: i32, kind: &str, keyword: Keyword| {
        (
            vec![TargetSpec::creature().you_control()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec![kind.to_string()]),
                    set_base_power: Some(power),
                    set_base_toughness: Some(toughness),
                    add_abilities: vec![Ability::Keyword(keyword)],
                    ..Default::default()
                }),
            ),
        )
    };
    CardDefinition::instant(WILD_SHAPE, "Wild Shape", "{G}").modal(vec![
        mode(1, 3, "Turtle", Keyword::Hexproof),
        mode(1, 5, "Spider", Keyword::Reach),
        mode(3, 3, "Elephant", Keyword::Trample),
    ])
}
