use crate::helpers::*;
use crate::ids::ORACLE_EN_VEC;
use mtg_engine_core::ability::{Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Oracle en-Vec: {T}: Target opponent chooses any number of creatures they control. During that player's next turn, the chosen creatures attack if able, and other creatures can't attack. At the beginning of that turn's end step, destroy each of the chosen creatures that didn't attack this turn. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORACLE_EN_VEC,
        "Oracle en-Vec",
        "{1}{W}",
        &["Human", "Wizard"],
        1,
        1,
    )
    // Rules 508.1c-d / 611.2c: for the whole of that turn, creatures that arrive
    // later included.
    .with_ability(
        activated(
            vec![Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: ObjectFilter::creature().controlled_by_target(0),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::DuringNextTurn(PlayerRef::Target(0)),
                    effect: Box::new(Effect::restrict(
                        Objects::named("chosen"),
                        Restriction::AttacksEachCombatIfAble,
                    )),
                },
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::DuringNextTurn(PlayerRef::Target(0)),
                    effect: Box::new(Effect::rule_about(
                        Objects::Matching(
                            ObjectFilter::creature().other_than(Objects::named("chosen")),
                        ),
                        |others| StaticAbility::Restriction {
                            filter: others,
                            restriction: Restriction::CantAttack,
                        },
                    )),
                },
                Effect::delayed(
                    DelayedAt::StepOfNextTurnOf(Step::End, PlayerRef::Target(0)),
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::creature()
                            .among(Objects::named("chosen"))
                            .with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))),
                    )),
                ),
            ]),
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{T}: Target opponent chooses any number of creatures they control. During that player's next turn, the chosen creatures attack if able, and other creatures can't attack. At the beginning of that turn's end step, destroy each of the chosen creatures that didn't attack this turn. Activate only during your turn."),
    )
}
