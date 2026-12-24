use crate::helpers::*;
use crate::ids::VETERAN_SOLDIER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Veteran Soldier: Commander creatures you own have "Whenever this creature attacks a player, if no opponent has more life than that player, for each opponent, create a 1/1 white Soldier creature token that's tapped and attacking that opponent."
pub fn card() -> CardDefinition {
    background(VETERAN_SOLDIER, "Veteran Soldier", "{1}{W}").with_ability(commander_creatures_have(
        Ability::triggered_if(
            // Rule 508.3b: a player, not a planeswalker or battle.
            Trigger::On(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::ObjectAttackedPlayer(
                        PlayerRef::EachOpponent,
                    )),
            ),
            Condition::Not(Box::new(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                        Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
                    ),
                    n: 1,
                }),
            })),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("clb", token_ids::SOLDIER_1_1_WHITE), 1)
                        .tokens_tapped()
                        .named("created"),
                    // Rule 508.4: the effect says which player.
                    Effect::PutIntoCombatAttackingPlayer {
                        what: Objects::named("created"),
                        player: PlayerRef::ThatPlayer,
                    },
                ])),
            },
        )
        .with_text("Whenever this creature attacks a player, if no opponent has more life than that player, for each opponent, create a 1/1 white Soldier creature token that's tapped and attacking that opponent."),
    ))
}
