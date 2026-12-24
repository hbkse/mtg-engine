use crate::helpers::*;
use crate::ids::ASHIOK_WICKED_MANIPULATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashiok, Wicked Manipulator: If you would pay life while your library has at least that many cards in it, exile that many cards from the top of your library instead.
// +1: Look at the top two cards of your library. Exile one of them and put the other into your hand.
// −2: Create two 1/1 black Nightmare creature tokens with "At the beginning of combat on your turn, if a card was put into exile this turn, put a +1/+1 counter on this token."
// −7: Target player exiles the top X cards of their library, where X is the total mana value of cards you own in exile.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ASHIOK_WICKED_MANIPULATOR,
        "Ashiok, Wicked Manipulator",
        "{3}{B}{B}",
        "Ashiok",
        5,
    )
    .legendary()
    // Rules 119.4 / 614.1a: the whole payment is replaced, and only while
    // the library has at least that many cards (the life to be paid,
    // `Amount::EventAmount`).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::LifePaid {
            who: Who::You,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::card_in_library().you_own()),
                        what: Aggregate::Count,
                    }),
                    Box::new(Amount::EventAmount),
                ),
                n: 0,
            }),
        },
        instead: Instead::Effect(Box::new(Effect::exile(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::EventAmount),
        }))),
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // The card not exiled is then the top card (with a one-card
            // library, that card is exiled and nothing goes to the hand).
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(2),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::ReturnToHand(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            ]),
        )
        .with_text("+1: Look at the top two cards of your library. Exile one of them and put the other into your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("woe", token_ids::NIGHTMARE_1_1_BLACK), 2),
        )
        .with_text("−2: Create two 1/1 black Nightmare creature tokens with \"At the beginning of combat on your turn, if a card was put into exile this turn, put a +1/+1 counter on this token.\""),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![TargetSpec::player()],
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_exile().you_own()),
                    what: Aggregate::TotalManaValue,
                }),
            }),
        )
        .with_text("−7: Target player exiles the top X cards of their library, where X is the total mana value of cards you own in exile."),
    )
}
