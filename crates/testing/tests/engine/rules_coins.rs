//! Flipping coins (rule 705) when an effect has a player "instead flip two
//! coins and ignore one" (614.1a).

use crate::common::*;
use mtg_engine::rng::Rng;
use mtg_engine::*;

const HEADS: usize = 0;
const TAILS: usize = 1;

/// The state with the game's next coins coming up as `coins` (heads: `true`).
fn with_coins(s: &GameState, coins: &[bool]) -> GameState {
    let seed = (0..100_000u64)
        .find(|seed| {
            let mut r = Rng::new(*seed);
            coins.iter().all(|heads| (r.below(2) == 0) == *heads)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

fn thumb() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-thumb"), "Thumb", "{2}").with_ability(
        Ability::Static(StaticAbility::CoinsFlippedTwice { who: Who::You }),
    )
}

/// P0 casts a spell doing `effect` with `thumbs` such permanents, the coins
/// coming up as said, and it starts to resolve.
fn flipping(thumbs: usize, effect: Effect, coins: &[bool]) -> GameState {
    let spell =
        CardDefinition::sorcery(OracleId::new("test-flip"), "Flip", "{0}").spell(vec![], effect);
    let mut scenario = Scenario::new().card_in_hand(P0, spell);
    for _ in 0..thumbs {
        scenario = scenario.permanent(P0, thumb());
    }
    let s = scenario.build();
    let card = s.find_in_hand_named(P0, "Flip").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    resolve_top(&with_coins(&s, coins))
}

fn flip() -> Effect {
    Effect::flip_coin(Some(Effect::gain_life(1)), Some(Effect::gain_life(10)))
}

/// Of two coins that differ the flipper chooses which one counts; with two
/// alike there's nothing to choose.
#[test]
fn two_coins_are_flipped_and_one_ignored() {
    for (coins, life) in [([true, true], 21), ([false, false], 30)] {
        let s = flipping(1, flip(), &coins);
        assert_eq!(s.pending, None);
        assert_eq!(s.player(P0).life, life);
    }
    let s = flipping(1, flip(), &[false, true]);
    assert_eq!(
        queries::choice_labels(&s),
        ["Keep the flip you won", "Keep the flip you lost"]
    );
    assert_eq!(option(&s, P0, HEADS).player(P0).life, 21);
    assert_eq!(option(&s, P0, TAILS).player(P0).life, 30);
}

/// Each such effect doubles the coins again (rule 614.5): two of them flip
/// four and keep one.
#[test]
fn two_such_effects_flip_four_coins() {
    let s = flipping(2, flip(), &[false, false, false, true]);
    assert_eq!(option(&s, P0, HEADS).player(P0).life, 21);
    let s = flipping(2, flip(), &[false, false, false, false]);
    assert_eq!((s.pending.clone(), s.player(P0).life), (None, 30));
}

/// Several coins at once: each is flipped twice, all of them before any is
/// ignored, and one is ignored of each pair.
#[test]
fn each_of_several_coins_is_flipped_twice() {
    let effect = Effect::seq(vec![
        Effect::flip_coins(3).named("heads"),
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::named("heads"),
        },
    ]);
    // Heads for certain, either, tails for certain.
    let s = flipping(1, effect, &[true, true, true, false, false, false]);
    assert_eq!(option(&s, P0, HEADS).player(P0).life, 22);
    assert_eq!(option(&s, P0, TAILS).player(P0).life, 21);
}

/// "Flip a coin until you lose a flip": each flip in turn.
#[test]
fn flips_until_one_is_lost_are_each_flipped_twice() {
    let effect = Effect::seq(vec![
        Effect::flip_coins_until_lost(PlayerRef::Controller).named("wins"),
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::named("wins"),
        },
    ]);
    let s = flipping(1, effect, &[true, true, false, true, false, false]);
    assert_eq!(option(&s, P0, HEADS).player(P0).life, 22);
    assert_eq!(option(&s, P0, TAILS).player(P0).life, 21);
}

/// Only the player the effect names flips twice.
#[test]
fn an_opponents_coins_are_flipped_once() {
    let effect = Effect::seq(vec![
        Effect::EachFlipsCoin {
            players: vec![PlayerRef::EachPlayer],
        },
        Effect::LoseLife {
            player: PlayerRef::CoinCameUpTails,
            amount: Amount::Fixed(1),
        },
    ]);
    let s = flipping(1, effect, &[true, false, false]);
    let s = option(&s, P0, HEADS);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

/// "As this enters, flip a coin. Heads it enters as A, tails as B": of two
/// coins that differ its controller picks one, so which it enters as.
#[test]
fn a_permanent_a_coin_decides_as_it_enters_is_its_controllers_choice_of_two() {
    let coin = CardDefinition::creature(OracleId::new("test-coin"), "Coin", "{0}", &[], 0, 0)
        .with_ability(Ability::as_enters_flip_coin_becomes(
            CharacteristicChanges {
                set_base_pt: Some((3, 3)),
                ..CharacteristicChanges::default()
            },
            CharacteristicChanges {
                set_base_pt: Some((1, 1)),
                ..CharacteristicChanges::default()
            },
        ));
    let s = Scenario::new()
        .permanent(P0, thumb())
        .card_in_hand(P0, coin)
        .build();
    let card = s.find_in_hand_named(P0, "Coin").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let power = |s: &GameState| s.power(s.find_on_battlefield_named(P0, "Coin").unwrap());
    assert_eq!(power(&resolve_top(&with_coins(&s, &[true, true]))), Some(3));
    assert_eq!(
        power(&resolve_top(&with_coins(&s, &[false, false]))),
        Some(1)
    );
    let s = resolve_top(&with_coins(&s, &[true, false]));
    assert_eq!(power(&option(&s, P0, TAILS)), Some(1));
    assert_eq!(power(&option(&s, P0, HEADS)), Some(3));
}

/// Rule 705.2: "flip N coins. For each flip you win ...": each is called, so
/// each is won or lost, and "whenever you win a coin flip" sees every one;
/// of coins nobody calls, none.
#[test]
fn several_coins_called_at_once_are_each_won_or_lost() {
    let gambler = || {
        CardDefinition::creature(OracleId::new("test-gambler"), "Gambler", "{0}", &[], 1, 1)
            .with_ability(Ability::triggered(
                Trigger::On(EventFilter::won_flip(Who::You, true)),
                vec![],
                Effect::gain_life(1),
            ))
    };
    let draw = |flip: Effect| {
        CardDefinition::sorcery(OracleId::new("test-flip"), "Flip", "{0}").spell(
            vec![],
            Effect::seq(vec![
                flip.named("won"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("won"),
                },
            ]),
        )
    };
    let run = |flip: Effect| {
        let s = Scenario::new()
            .permanent(P0, gambler())
            .card_in_hand(P0, draw(flip))
            .unknown_library(P0, 5)
            .build();
        let card = s.find_in_hand_named(P0, "Flip").unwrap();
        let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
        let s = resolve_top(&with_coins(&s, &[true, false, true]));
        (s.player(P0).hand.len(), s.stack.len())
    };
    assert_eq!(run(Effect::flip_and_call_coins(3)), (2, 2));
    assert_eq!(run(Effect::flip_coins(3)), (2, 0));
    let x = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::Count,
    };
    assert_eq!(run(Effect::flip_and_call_coins(x)), (1, 1), "one creature");
    assert_eq!(run(Effect::flip_and_call_coins(0)), (0, 0));
}

/// Rule 705.3: "the first time you flip one or more coins each turn, those
/// coins come up heads and you win those flips": all of several flipped at
/// once.
#[test]
fn coins_flipped_at_once_are_all_the_first_flips_of_the_turn() {
    let first = CardDefinition::artifact(OracleId::new("test-first"), "First", "{0}").with_ability(
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::flipped_coins(Who::You),
                window: Window::ThisTurn,
            })),
            StaticAbility::CoinsComeUpHeads { who: Who::You },
        ),
    );
    let flip = || {
        Effect::seq(vec![
            Effect::flip_and_call_coins(3).named("won"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("won"),
            },
        ])
    };
    let spell = CardDefinition::sorcery(OracleId::new("test-flip"), "Flip", "{0}")
        .spell(vec![], Effect::seq(vec![flip(), flip()]));
    let s = Scenario::new()
        .permanent(P0, first)
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Flip").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&with_coins(&s, &[false, false, false]));
    assert_eq!(s.player(P0).life, 23, "three won, then three lost");
}
