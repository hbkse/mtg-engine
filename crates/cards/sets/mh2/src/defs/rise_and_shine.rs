use crate::ids::RISE_AND_SHINE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rise and Shine: Target noncreature artifact you control becomes a 0/0 artifact creature. Put four +1/+1 counters on each artifact that became a creature this way.
// Overload {4}{U}{U} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    let noncreature_artifact = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .not_type(CardType::Creature)
            .you_control()
    };
    // The artifacts are fixed before they become creatures (608.2c): once
    // they have, they no longer match "noncreature artifact".
    let animate = |what: Objects| {
        Effect::seq(vec![
            Effect::call("animated", what),
            // No duration (611.2a): they stay creatures; 205.1b: they keep
            // their other types and their abilities.
            Effect::Continuous {
                what: Objects::named("animated"),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((0, 0)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
            Effect::PutCounters {
                on: Objects::named("animated"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(4),
            },
        ])
    };
    CardDefinition::sorcery(RISE_AND_SHINE, "Rise and Shine", "{1}{U}")
        .spell(
            vec![TargetSpec::object(noncreature_artifact())],
            animate(Objects::Target(0)),
        )
        .with_overload(
            "{4}{U}{U}",
            animate(Objects::Matching(noncreature_artifact())),
        )
}
