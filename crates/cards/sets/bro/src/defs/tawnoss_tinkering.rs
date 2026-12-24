use crate::helpers::*;
use crate::ids::TAWNOSS_TINKERING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tawnos's Tinkering: Put two +1/+1 counters on target artifact, creature, or land you control. Untap that permanent. If it isn't a creature, it becomes a 0/0 creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAWNOSS_TINKERING, "Tawnos's Tinkering", "{3}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])
                .you_control(),
        )],
        Effect::seq(vec![
            plus_one(Objects::Target(0), 2),
            Effect::Untap(Objects::Target(0)),
            // Rule 205.1b: in addition to its other types, with no duration.
            Effect::when(
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                })),
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((0, 0)),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ),
        ]),
    )
}
