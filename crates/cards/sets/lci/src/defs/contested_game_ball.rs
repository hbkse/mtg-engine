use crate::helpers::*;
use crate::ids::CONTESTED_GAME_BALL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};

// Contested Game Ball: Whenever you're dealt combat damage, the attacking player gains control of this artifact and untaps it.
// {2}, {T}: Draw a card and put a point counter on this artifact. Then if it has five or more point counters on it, sacrifice it and create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONTESTED_GAME_BALL, "Contested Game Ball", "{2}")
        .with_ability(
            // Two players: the attacking player is your opponent.
            Ability::triggered(
                Trigger::player_dealt_damage(Who::You, Some(true)),
                vec![],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::EachOpponent,
                        until_end_of_turn: false,
                    },
                    Effect::Untap(Objects::This),
                ]),
            )
            .with_text("Whenever you're dealt combat damage, the attacking player gains control of this artifact and untaps it."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    put_counters(Objects::This, named("point"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("point")),
                            },
                            n: 5,
                        },
                        Effect::seq(vec![
                            Effect::sacrifice(Objects::This),
                            Effect::create_tokens(token("lci", token_ids::TREASURE), 1),
                        ]),
                    ),
                ]),
            )
            .with_text("{2}, {T}: Draw a card and put a point counter on this artifact. Then if it has five or more point counters on it, sacrifice it and create a Treasure token."),
        )
}
