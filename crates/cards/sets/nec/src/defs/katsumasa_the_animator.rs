use crate::helpers::*;
use crate::ids::KATSUMASA_THE_ANIMATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Katsumasa, the Animator: Flying
// {2}{U}: Until end of turn, target noncreature artifact you control becomes an artifact creature and gains flying. If it's not a Vehicle, it has base power and toughness 1/1 until end of turn.
// At the beginning of your upkeep, put a +1/+1 counter on each of up to three target noncreature artifacts.
pub fn card() -> CardDefinition {
    let noncreature_artifact = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .not_type(CardType::Creature)
    };
    let becomes = |changes| {
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(changes),
        )
    };
    CardDefinition::creature(
        KATSUMASA_THE_ANIMATOR,
        "Katsumasa, the Animator",
        "{2}{U}{U}",
        &["Moonfolk", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(noncreature_artifact().you_control())],
            Effect::seq(vec![
                // Rule 205.1b: it keeps its other types and subtypes.
                becomes(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    ..Default::default()
                }),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().not_subtype("Vehicle"),
                    },
                    becomes(CharacteristicChanges {
                        set_base_pt: Some((1, 1)),
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{2}{U}: Until end of turn, target noncreature artifact you control becomes an artifact creature and gains flying. If it's not a Vehicle, it has base power and toughness 1/1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(noncreature_artifact()).up_to(Amount::Fixed(3))],
            put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("At the beginning of your upkeep, put a +1/+1 counter on each of up to three target noncreature artifacts."),
    )
}
