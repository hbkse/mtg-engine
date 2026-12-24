use crate::helpers::*;
use crate::ids::MADDENING_IMP;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Maddening Imp: Flying
// {T}: Non-Wall creatures the active player controls attack this turn if able. At the beginning of the next end step, destroy each of those creatures that didn't attack this turn. Activate only during an opponent's turn and only before combat.
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::creature().not_subtype("Wall");
    CardDefinition::creature(MADDENING_IMP, "Maddening Imp", "{2}{B}", &["Imp"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        // Rules 508.1d / 611.2c: a requirement for the turn, so it also covers creatures
        // the active player gets later. "Before combat" is before the turn's first combat
        // phase (506.1).
        .with_ability(
            activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::grant_player_abilities(vec![Ability::Static(
                        StaticAbility::Restriction {
                            filter: theirs().controlled_by(ControllerFilter::ActivePlayer),
                            restriction: Restriction::attacks_this_turn_if_able(),
                        },
                    )]),
                    Effect::ForEachPlayer {
                        players: PlayerRef::ActivePlayer,
                        effect: Box::new(at_next_end_step(Effect::Destroy(Objects::Matching(
                            theirs()
                                .controlled_by(ControllerFilter::ThatPlayer)
                                .with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))),
                        )))),
                    },
                ]),
                false,
                false,
                Some(Condition::All(vec![
                    Condition::Not(Box::new(Condition::YourTurn)),
                    Condition::Any(vec![
                        Condition::DuringStep(Step::Upkeep),
                        Condition::DuringStep(Step::Draw),
                        Condition::DuringStep(Step::PrecombatMain),
                    ]),
                ])),
            )
            .with_text("{T}: Non-Wall creatures the active player controls attack this turn if able. At the beginning of the next end step, destroy each of those creatures that didn't attack this turn. Activate only during an opponent's turn and only before combat."),
        )
}
