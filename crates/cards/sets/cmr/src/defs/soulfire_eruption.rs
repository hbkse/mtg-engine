use crate::helpers::*;
use crate::ids::SOULFIRE_ERUPTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity,
};
use mtg_engine_core::target::{
    ControllerFilter, ObjectFilter, Predicate, TargetFilter, TargetSpec,
};

// Soulfire Eruption: Choose any number of target creatures, planeswalkers, and/or players. For each of them, exile the top card of your library, then Soulfire Eruption deals damage equal to that card's mana value to that permanent or player. You may play the exiled cards until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOULFIRE_ERUPTION, "Soulfire Eruption", "{6}{R}{R}{R}").spell(
        vec![
            TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Any),
                TargetFilter::Object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                ),
            ]))
            .any_number(),
        ],
        Effect::seq(vec![
            // Ruling: one target at a time, first the active player and the
            // targets that player controls, then the other player's (101.4).
            targets_of(true),
            targets_of(false),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ]),
    )
}

/// The targets that are the active player or theirs, or (`active` false) the
/// other player or theirs, one at a time, in the order the spell's
/// controller chooses, each chosen once the one before has been dealt its
/// damage (ruling).
fn targets_of(active: bool) -> Effect {
    let either = |c: Condition| match active {
        true => c,
        false => Condition::Not(Box::new(c)),
    };
    // "That player" is the one whose targets these are.
    let theirs = || {
        either(Condition::SamePlayer(
            PlayerRef::ThatPlayer,
            PlayerRef::ActivePlayer,
        ))
    };
    let player_done = match active {
        true => "active player done",
        false => "other player done",
    };
    let player_targeted = || Condition::ForAnyPlayer {
        players: PlayerRef::EachTargetPlayer,
        condition: Box::new(theirs()),
    };
    let player_left = || {
        Condition::All(vec![
            player_targeted(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::named(player_done),
                n: 1,
            })),
        ])
    };
    let permanents = || {
        let controller = Predicate::Controller(ControllerFilter::ActivePlayer);
        ObjectFilter::permanent()
            .among_targets()
            .with(match active {
                true => controller,
                false => Predicate::Not(Box::new(controller)),
            })
    };
    let permanents_left = || permanents().other_than(Objects::named("permanents done"));
    let deal = |to: DamageTo| {
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("card")
            .joining("exiled"),
            Effect::DealDamage {
                from: Objects::This,
                to,
                amount: Amount::Quantity {
                    of: Objects::named("card"),
                    what: Quantity::ManaValue,
                },
            },
        ])
    };
    let the_player = || {
        Effect::seq(vec![
            deal(DamageTo::Players(PlayerRef::ThatPlayer)),
            Effect::call_amount(player_done, Amount::Fixed(1)),
        ])
    };
    // What follows, with the targeted player as "that player".
    let for_the_player = |effect: Effect| Effect::ForEachPlayer {
        players: PlayerRef::EachTargetPlayer,
        effect: Box::new(Effect::when(theirs(), effect)),
    };
    let choose_permanent = || {
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: permanents_left(),
            count: Amount::Fixed(1),
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        }
        .named("next")
    };
    let the_permanent = || {
        Effect::seq(vec![
            deal(DamageTo::Each(
                ObjectFilter::permanent().among(Objects::named("next")),
            )),
            Effect::call(
                "permanents done",
                Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().among(Objects::named("permanents done")),
                    ObjectFilter::permanent().among(Objects::named("next")),
                ])),
            ),
        ])
    };
    Effect::Repeat {
        times: Amount::Minus(
            Box::new(count(permanents())),
            Box::new(Amount::IfElse {
                condition: Box::new(player_targeted()),
                then: Box::new(Amount::Fixed(-1)),
                otherwise: Box::new(Amount::Fixed(0)),
            }),
        ),
        effect: Box::new(Effect::if_else(
            one_exists(permanents_left()),
            Effect::seq(vec![
                // Which permanent would be next, then whether it or the
                // player is.
                choose_permanent(),
                Effect::if_else(
                    player_left(),
                    for_the_player(Effect::ChosenBy {
                        chooser: PlayerRef::Controller,
                        effect: Box::new(Effect::ChoiceOf(vec![the_player(), the_permanent()])),
                    }),
                    the_permanent(),
                ),
            ]),
            for_the_player(the_player()),
        )),
    }
}
