use crate::helpers::*;
use crate::ids::BREENA_THE_DEMAGOGUE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Breena, the Demagogue: Flying
// Whenever a player attacks one of your opponents, if that opponent has more life than another of your opponents, that attacking player draws a card and you put two +1/+1 counters on a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREENA_THE_DEMAGOGUE,
        "Breena, the Demagogue",
        "{1}{W}{B}",
        &["Bird", "Warlock"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::On(
                EventFilter::attacked(Who::Any).with(EventPredicate::ObjectAttackedPlayer(
                    PlayerRef::EachOpponent,
                )),
            ),
            // Rules 603.4 / 102.2: "that opponent" is, in a two-player game,
            // your only one, so there's never "another of your opponents"
            // with less life.
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::EachOpponent)),
                        Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                    ),
                    n: 1,
                }),
            },
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    // Rule 508.1: the attacking player is the active player.
                    player: PlayerRef::ActivePlayer,
                    count: Amount::Fixed(1),
                },
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                    .named("chosen"),
                plus_one(Objects::named("chosen"), 2),
            ]),
        )
        .with_text("Whenever a player attacks one of your opponents, if that opponent has more life than another of your opponents, that attacking player draws a card and you put two +1/+1 counters on a creature you control."),
    )
}
