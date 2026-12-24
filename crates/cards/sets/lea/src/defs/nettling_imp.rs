use crate::ids::NETTLING_IMP;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Nettling Imp: {T}: Choose target non-Wall creature the active player has controlled continuously since the beginning of the turn. That creature attacks this turn if able. Destroy it at the beginning of the next end step if it didn't attack this turn. Activate only during an opponent's turn, before attackers are declared.
pub fn card() -> CardDefinition {
    let Ability::Activated(ability) = Ability::activated(
        vec![Cost::Tap],
        // Rule 302.6: controlled continuously since the turn began.
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .not_subtype("Wall")
                .controlled_by(ControllerFilter::ActivePlayer)
                .controlled_since_turn_began(true),
        )],
        Effect::seq(vec![
            // Rule 508.1d: a requirement for this turn.
            Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
            // Rule 603.7a: a delayed trigger; "if it didn't attack this
            // turn" is checked as it resolves.
            Effect::Delayed {
                at: DelayedAt::NextEndStep,
                effect: Box::new(Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent()
                            .with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))),
                    },
                    Effect::Destroy(Objects::Target(0)),
                )),
                targets: vec![],
                this_turn: false,
            },
        ]),
    )
    .with_text("{T}: Choose target non-Wall creature the active player has controlled continuously since the beginning of the turn. That creature attacks this turn if able. Destroy it at the beginning of the next end step if it didn't attack this turn. Activate only during an opponent's turn, before attackers are declared.") else {
        unreachable!()
    };
    CardDefinition::creature(NETTLING_IMP, "Nettling Imp", "{2}{B}", &["Imp"], 1, 1).with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 506.8a: before attackers are declared.
            condition: Some(Condition::All(vec![
                Condition::Not(Box::new(Condition::YourTurn)),
                Condition::BeforeAttackersDeclared,
            ])),
            ..ability
        }),
    )
}
