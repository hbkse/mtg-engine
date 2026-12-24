use crate::helpers::*;
use crate::ids::LIFECRAFT_AWAKENING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lifecraft Awakening: Put X +1/+1 counters on target artifact you control. If it isn't a creature or Vehicle, it becomes a 0/0 Construct artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIFECRAFT_AWAKENING, "Lifecraft Awakening", "{X}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
            // Rule 205.1b: it stays an artifact and becomes a creature, for
            // as long as it stays on the battlefield.
            Effect::when(
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::Target(0),
                    filter: creature_or_vehicle(),
                })),
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Construct".to_string()]),
                        set_base_pt: Some((0, 0)),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ),
        ]),
    )
}
