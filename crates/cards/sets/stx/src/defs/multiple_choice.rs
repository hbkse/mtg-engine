use crate::helpers::*;
use crate::ids::MULTIPLE_CHOICE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Multiple Choice: If X is 1, scry 1, then draw a card.
// If X is 2, you may choose a player. They return a creature they control to its owner's hand.
// If X is 3, create a 4/4 blue and red Elemental creature token.
// If X is 4 or more, do all of the above.
pub fn card() -> CardDefinition {
    let x_is = |n: i32| Condition::AmountEquals {
        amount: Amount::X,
        n,
    };
    let x_four = || Condition::AmountAtLeast {
        amount: Amount::X,
        n: 4,
    };
    let bounce = |players: PlayerRef| Effect::ForEachPlayer {
        players,
        effect: Box::new(Effect::seq(vec![
            Effect::ChooseObjects {
                add_to_chosen: false,
                chooser: PlayerRef::ThatPlayer,
                filter: creature_of_that_player(),
                count: Amount::Fixed(1),
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ])),
    };
    CardDefinition::sorcery(MULTIPLE_CHOICE, "Multiple Choice", "{X}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                Condition::Any(vec![x_is(1), x_four()]),
                Effect::seq(vec![Effect::scry(1), Effect::draw(1)]),
            ),
            Effect::when(
                Condition::Any(vec![x_is(2), x_four()]),
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        bounce(PlayerRef::Controller).worded("You"),
                        bounce(PlayerRef::EachOpponent).worded("Your opponent"),
                    ])),
                },
            ),
            Effect::when(
                Condition::Any(vec![x_is(3), x_four()]),
                Effect::create_tokens(token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED), 1),
            ),
        ]),
    )
}

fn creature_of_that_player() -> mtg_engine_core::target::ObjectFilter {
    mtg_engine_core::target::ObjectFilter::creature().controlled_by_that_player()
}
