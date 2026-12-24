use crate::ids::WORKSHOP_ELDERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Workshop Elders: Artifact creatures you control have flying.
// At the beginning of combat on your turn, you may have target noncreature artifact you control become a 0/0 artifact creature. If you do, put four +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORKSHOP_ELDERS,
        "Workshop Elders",
        "{6}{U}",
        &["Human", "Artificer"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .you_control(),
        ability: Box::new(Ability::Keyword(Keyword::Flying)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_type(CardType::Creature)
                    .you_control(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            set_base_pt: Some((0, 0)),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(4),
                    },
                ])),
            },
        )
        .with_text("At the beginning of combat on your turn, you may have target noncreature artifact you control become a 0/0 artifact creature. If you do, put four +1/+1 counters on it."),
    )
}
