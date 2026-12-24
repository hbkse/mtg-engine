use crate::helpers::*;
use crate::ids::SIEGE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Siege Dragon: Flying
// When this creature enters, destroy all Walls your opponents control.
// Whenever this creature attacks, if defending player controls no Walls, it deals 2 damage to each creature without flying that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGE_DRAGON,
        "Siege Dragon",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().subtype("Wall").opponent_controls(),
        )))
        .with_text("When this creature enters, destroy all Walls your opponents control."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if", checked as it triggers and resolves.
        Ability::triggered_if(
            Trigger::attacks(ObjectFilter::attached_self()),
            Condition::ForAnyPlayer {
                players: PlayerRef::DefendingPlayer,
                condition: Box::new(Condition::Not(Box::new(one_exists(
                    ObjectFilter::permanent()
                        .subtype("Wall")
                        .controlled_by_that_player(),
                )))),
            },
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature()
                        .without_keyword(Flying)
                        .controlled_by(ControllerFilter::DefendingPlayer),
                ),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever this creature attacks, if defending player controls no Walls, it deals 2 damage to each creature without flying that player controls."),
    )
}
