use crate::ids::BLAZE_OF_GLORY;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Blaze of Glory: Cast this spell only during combat before blockers are declared.
// Target creature defending player controls can block any number of creatures this turn. It blocks each attacking creature this turn if able.
pub fn card() -> CardDefinition {
    let this_turn = |restriction| Effect::restrict(Objects::Target(0), restriction);
    CardDefinition::instant(BLAZE_OF_GLORY, "Blaze of Glory", "{W}")
        // Rule 506.8b.
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: true,
        }))
        .spell(
            // Rule 506.2: in a two-player game the defending player is the
            // nonactive player.
            vec![TargetSpec::object(ObjectFilter::creature().with(
                Predicate::Not(Box::new(Predicate::Controller(
                    ControllerFilter::ActivePlayer,
                ))),
            ))],
            // Rules 509.1a (any number) and 509.1c (a requirement for each
            // attacker it could block).
            Effect::seq(vec![
                this_turn(Restriction::BlockAnyNumber),
                this_turn(Restriction::BlocksEachIfAble(ObjectFilter::creature())),
            ]),
        )
}
