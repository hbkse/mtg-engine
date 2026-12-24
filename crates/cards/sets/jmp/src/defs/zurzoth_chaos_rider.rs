use crate::helpers::*;
use crate::ids::ZURZOTH_CHAOS_RIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Zurzoth, Chaos Rider: Whenever an opponent draws their first card each turn, if it's not their turn, you create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any target."
// Whenever one or more Devils you control attack one or more players, you and those players each draw a card, then discard a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZURZOTH_CHAOS_RIDER, "Zurzoth, Chaos Rider", "{2}{R}", &["Devil"], 2, 3)
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::On(EventFilter::drew(Who::Opponent).nth(1)),
                Condition::Not(Box::new(Condition::SamePlayer(
                    PlayerRef::Triggering,
                    PlayerRef::ActivePlayer,
                ))),
                vec![],
                Effect::create_tokens(token("jmp", token_ids::DEVIL), 1),
            )
            .with_text("Whenever an opponent draws their first card each turn, if it's not their turn, you create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::attacked(Who::You).object(
                        ObjectFilter::permanent()
                            .subtype("Devil")
                            .you_control()
                            .attacking_player(ControllerFilter::Any),
                    ),
                ),
                vec![],
                // "You and those players": with two players, each player.
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(1),
                    },
                    Effect::DiscardAtRandom {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("Whenever one or more Devils you control attack one or more players, you and those players each draw a card, then discard a card at random."),
        )
}
