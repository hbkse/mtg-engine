use crate::helpers::*;
use crate::ids::TEZZERET_CRUEL_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CharacteristicChanges, Condition, Effect, Objects,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Tezzeret, Cruel Captain: Whenever an artifact you control enters, put a loyalty counter on Tezzeret.
// 0: Untap target artifact or creature. If it's an artifact creature, put a +1/+1 counter on it.
// −3: Search your library for an artifact card with mana value 1 or less, reveal it, put it into your hand, then shuffle.
// −7: You get an emblem with "At the beginning of combat on your turn, put three +1/+1 counters on target artifact you control. If it's not a creature, it becomes a 0/0 Robot artifact creature."
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::planeswalker(
        TEZZERET_CRUEL_CAPTAIN,
        "Tezzeret, Cruel Captain",
        "{3}",
        "Tezzeret",
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(artifact().you_control()),
            vec![],
            put_counters(Objects::This, CounterKind::Loyalty, 1),
        )
        .with_text("Whenever an artifact you control enters, put a loyalty counter on Tezzeret."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature()
                            .with(Predicate::Type(vec![CardType::Artifact])),
                    },
                    plus_counter(0),
                ),
            ]),
        )
        .with_text("0: Untap target artifact or creature. If it's an artifact creature, put a +1/+1 counter on it."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Artifact)
                    .max_mana_value(1),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("−3: Search your library for an artifact card with mana value 1 or less, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                    vec![TargetSpec::object(artifact().you_control())],
                    Effect::seq(vec![
                        plus_one(Objects::Target(0), 3),
                        Effect::when(
                            Condition::Not(Box::new(Condition::Matches {
                                what: Objects::Target(0),
                                filter: ObjectFilter::creature(),
                            })),
                            // Rule 205.1b: a "Robot artifact creature" keeps
                            // its other card types and subtypes but its
                            // creature types become Robot.
                            Effect::Continuous {
                                what: Objects::Target(0),
                                kind: ContinuousEffectKind::Characteristics(
                                    CharacteristicChanges {
                                        add_types: vec![CardType::Artifact, CardType::Creature],
                                        set_subtypes: Some(vec!["Robot".into()]),
                                        set_base_pt: Some((0, 0)),
                                        ..Default::default()
                                    },
                                ),
                                until_end_of_turn: false,
                            },
                        ),
                    ]),
                )
                .with_text("At the beginning of combat on your turn, put three +1/+1 counters on target artifact you control. If it's not a creature, it becomes a 0/0 Robot artifact creature.")],
            },
        )
        .with_text("−7: You get an emblem with \"At the beginning of combat on your turn, put three +1/+1 counters on target artifact you control. If it's not a creature, it becomes a 0/0 Robot artifact creature.\""),
    )
}
