use crate::helpers::*;
use crate::ids::ACIDIC_DAGGER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Acidic Dagger: {4}, {T}: Whenever target creature deals combat damage to a non-Wall creature this turn, destroy that non-Wall creature. When the targeted creature leaves the battlefield this turn, sacrifice this artifact. Activate only before blockers are declared.
pub fn card() -> CardDefinition {
    // Rules 506.8b, 506.8d-e, 506.8g: before the declare blockers step of the turn's first combat phase, or where that would have been.
    let began = |step| {
        Condition::happened_this_turn(
            EventFilter::new(EventKind::StepBegan).with(EventPredicate::Step(step)),
        )
    };
    CardDefinition::artifact(ACIDIC_DAGGER, "Acidic Dagger", "{4}").with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Not(Box::new(Condition::Any(vec![
                began(Step::DeclareBlockers),
                began(Step::EndOfCombat),
                began(Step::PostcombatMain),
            ])))),
            ..ActivatedAbility::new(
                vec![mana("{4}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                            EventFilter::new(EventKind::DamageDealt)
                                .object(ObjectFilter::creature().not_subtype("Wall"))
                                .source(
                                    ObjectFilter::in_zone(FilterZone::Any)
                                        .with(Predicate::IsTarget(0)),
                                )
                                .with(EventPredicate::Combat(true)),
                        ))),
                        Effect::Destroy(Objects::Triggering),
                    ),
                    Effect::delayed(
                        DelayedAt::LeavesBattlefield {
                            target: Objects::Target(0),
                            to_graveyard: true,
                            to_exile: true,
                            elsewhere: true,
                        },
                        Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                    )
                    .this_turn(),
                ]),
            )
        })
        .with_text("{4}, {T}: Whenever target creature deals combat damage to a non-Wall creature this turn, destroy that non-Wall creature. When the targeted creature leaves the battlefield this turn, sacrifice this artifact. Activate only before blockers are declared."),
    )
}
