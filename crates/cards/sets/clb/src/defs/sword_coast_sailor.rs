use crate::helpers::*;
use crate::ids::SWORD_COAST_SAILOR;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Sword Coast Sailor: Commander creatures you own have "Whenever this creature attacks a player, if no opponent has more life than that player, this creature can't be blocked this turn."
pub fn card() -> CardDefinition {
    // "That player" is the player it's attacking (508.5).
    let an_opponent_has_more = Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
            ),
            n: 1,
        }),
    };
    background(SWORD_COAST_SAILOR, "Sword Coast Sailor", "{1}{U}").with_ability(commander_creatures_have(
        Ability::triggered_if(
            Trigger::On(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::DefendingPlayer)),
            ),
            Condition::Not(Box::new(an_opponent_has_more)),
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("Whenever this creature attacks a player, if no opponent has more life than that player, this creature can't be blocked this turn."),
    ))
}
