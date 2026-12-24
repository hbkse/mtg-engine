use crate::ids::WHEEL_OF_POTENTIAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Wheel of Potential: You get {E}{E}{E} (three energy counters), then you may pay any amount of {E}.
// Each player may exile their hand and draw a number of cards equal to the amount of {E} paid this way. If seven or more {E} was paid this way, you may play cards you own exiled this way until the end of your next turn.
pub fn card() -> CardDefinition {
    let chose = |name: &'static str| Condition::AmountAtLeast {
        amount: Amount::named(name),
        n: 1,
    };
    let is_you = || Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::Controller);
    let exile_hands = |whose: ObjectFilter| Effect::exile(Objects::Matching(whose)).named("exiled");
    let may = |name: &'static str| Effect::Optional {
        effect: Box::new(Effect::call_amount(name, Amount::Fixed(1))),
    };
    let draw = || Effect::DrawCards {
        player: PlayerRef::ThatPlayer,
        count: Amount::named("paid"),
    };
    CardDefinition::sorcery(WHEEL_OF_POTENTIAL, "Wheel of Potential", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::energy(PlayerRef::Controller, 3),
            Effect::call_amount("paid", Amount::Fixed(0)),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(Effect::call_amount("paid", Amount::X))),
                otherwise: None,
            },
            // Rule 101.4: each player decides, in turn order, before
            // anyone exiles anything.
            Effect::call_amount("you do", Amount::Fixed(0)),
            Effect::call_amount("they do", Amount::Fixed(0)),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::if_else(is_you(), may("you do"), may("they do"))),
            },
            // All the hands at the same time.
            Effect::if_else(
                chose("you do"),
                Effect::if_else(
                    chose("they do"),
                    exile_hands(ObjectFilter::card_in_hand()),
                    exile_hands(ObjectFilter::card_in_hand().you_own()),
                ),
                Effect::when(
                    chose("they do"),
                    exile_hands(ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent)),
                ),
            ),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::if_else(
                    is_you(),
                    Effect::when(chose("you do"), draw()),
                    Effect::when(chose("they do"), draw()),
                )),
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("paid"),
                    n: 7,
                },
                Effect::MayPlay {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .among(Objects::named("exiled"))
                            .you_own(),
                    ),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ),
        ]),
    )
}
