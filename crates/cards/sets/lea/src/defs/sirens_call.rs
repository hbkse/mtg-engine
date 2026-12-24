use crate::helpers::*;
use crate::ids::SIRENS_CALL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Siren's Call: Cast this spell only during an opponent's turn, before attackers are declared.
// Creatures the active player controls attack this turn if able.
// At the beginning of the next end step, destroy all non-Wall creatures that player controls that didn't attack this turn. Ignore this effect for each creature the player didn't control continuously since the beginning of the turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIRENS_CALL, "Siren's Call", "{U}")
        // Rule 601.3.
        .with_ability(Ability::CastOnly(Condition::All(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            Condition::BeforeAttackersDeclared,
        ])))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rules 508.1d / 611.2c: a requirement for the turn, so it
                // also covers creatures the active player gets later.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature().controlled_by(ControllerFilter::ActivePlayer),
                    restriction: Restriction::attacks_this_turn_if_able(),
                })]),
                // Rules 102.1 / 603.7c: "that player" is the active player as
                // this resolves, remembered by the delayed trigger.
                Effect::ForEachPlayer {
                    players: PlayerRef::ActivePlayer,
                    effect: Box::new(at_next_end_step(Effect::Destroy(Objects::Matching(
                        ObjectFilter::creature()
                            .not_subtype("Wall")
                            .controlled_by(ControllerFilter::ThatPlayer)
                            .with(Predicate::Not(Box::new(Predicate::AttackedThisTurn)))
                            // Rule 302.6.
                            .controlled_since_turn_began(true),
                    )))),
                },
            ]),
        )
}
