use crate::helpers::*;
use crate::ids::GLUNTCH_THE_BESTOWER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gluntch, the Bestower: Flying
// At the beginning of your end step, choose a player. They put two +1/+1 counters on a creature they control. Choose a second player to draw a card. Then choose a third player to create two Treasure tokens.
pub fn card() -> CardDefinition {
    // The first player chosen, then the second: in a two-player game the
    // other one, and there's no third to create Treasure tokens (the card's
    // ruling), so what's chosen is only who comes first.
    let first_then = |first: PlayerRef, second: PlayerRef| {
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: first,
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::ThatPlayer,
                        ObjectFilter::creature().controlled_by_that_player(),
                        1,
                    )
                    .named("chosen"),
                    Effect::performed_by(
                        PlayerRef::ThatPlayer,
                        put_counters(Objects::named("chosen"), CounterKind::PlusOnePlusOne, 2),
                    ),
                ])),
            },
            Effect::DrawCards {
                player: second,
                count: Amount::Fixed(1),
            },
        ])
    };
    CardDefinition::creature(GLUNTCH_THE_BESTOWER, "Gluntch, the Bestower", "{1}{G}{W}", &["Jellyfish"], 0, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::ChoiceOf(vec![
                    first_then(PlayerRef::Controller, PlayerRef::EachOpponent).worded("You put the +1/+1 counters, and your opponent draws a card"),
                    first_then(PlayerRef::EachOpponent, PlayerRef::Controller).worded("Your opponent puts the +1/+1 counters, and you draw a card"),
                ]),
            )
            .with_text("At the beginning of your end step, choose a player. They put two +1/+1 counters on a creature they control. Choose a second player to draw a card. Then choose a third player to create two Treasure tokens."),
        )
}
