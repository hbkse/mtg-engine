use crate::helpers::cards_in_your_hand;
use crate::ids::VISLOR_TURLOUGH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vislor Turlough: Deal with the Black Guardian — When Vislor Turlough enters, you may have an opponent gain control of it. If you do, it's goaded for as long as they control it.
// At the beginning of your end step, draw a card, then you lose life equal to the number of cards in your hand.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::permanent().opponent_controls();
    CardDefinition::creature(VISLOR_TURLOUGH, "Vislor Turlough", "{3}{B}", &["Rogue"], 2, 5)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::EachOpponent,
                        until_end_of_turn: false,
                    },
                    Effect::when(
                        Condition::Matches {
                            what: Objects::This,
                            filter: theirs(),
                        },
                        Effect::goaded_for(Objects::This, |goaded| Effect::ForAsLongAs {
                            condition: ForAsLongAs::Matches {
                                what: Objects::This,
                                filter: theirs(),
                            },
                            effect: Box::new(goaded),
                        }),
                    ),
                ])),
            })
            .with_text("Deal with the Black Guardian — When Vislor Turlough enters, you may have an opponent gain control of it. If you do, it's goaded for as long as they control it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: cards_in_your_hand(),
                    },
                ]),
            )
            .with_text("At the beginning of your end step, draw a card, then you lose life equal to the number of cards in your hand."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
