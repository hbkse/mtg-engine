//! Behaviour tests for the black cards whose first printing in scope is in
//! Jumpstart (JMP): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Casts the card from hand with the pool and resolves the stack (its enters
/// triggers with it) until a decision is asked for.
fn cast_all(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Goes on to this turn's end step, its triggers on the stack.
fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End)
}

/// Kels, Fight Fixer: pay {U/B} for a card whenever you sacrifice a
/// creature, Kels included.
#[test]
fn kels_draws_for_sacrificed_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KELS_FIGHT_FIXER, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let kels = bf(&s, P0, &KELS_FIGHT_FIXER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, kels, "gains indestructible");
    let sacrifice = |s: &GameState, what: ObjectId| {
        activate(
            s,
            P0,
            kels,
            i,
            vec![],
            Payment {
                pool: Some(vec![0]),
                ..sacrificing(what)
            },
        )
        .unwrap()
    };
    let s = sacrifice(&s, bears);
    assert_eq!(s.stack.len(), 2);
    let asked = resolve_top(&s);
    let declined = pay(&asked, P0, None);
    assert!(declined.player(P0).hand.is_empty());
    let paid = pay(&asked, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).hand.len(), 1);
    assert_eq!(paid.player(P0).mana_pool.total(), 2);
    let s = resolve_stack(&paid);
    assert!(s.has_keyword(kels, Keyword::Indestructible));
    let s = resolve_top(&sacrifice(&s, kels));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Nocturnal Feeder: "When this creature dies, each opponent loses 2 life
/// and you gain 2 life."
#[test]
fn nocturnal_feeder_drains_as_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[NOCTURNAL_FEEDER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let feeder = bf(&s, P0, &NOCTURNAL_FEEDER);
    let s = cast_all(&s, &SHOCK, vec![obj(feeder)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Tinybones, Trinket Thief: one card and one life at the end step however
/// many cards an opponent discarded; none for your own discard.
#[test]
fn tinybones_draws_when_an_opponent_discarded() {
    let discard = |player: PlayerRef| {
        CardDefinition::instant(OracleId::new("test-stripper"), "Stripper", "{0}").spell(
            vec![],
            Effect::Discard {
                player,
                count: None,
            },
        )
    };
    for (who, drawn) in [(PlayerRef::EachOpponent, 1), (PlayerRef::Controller, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[TINYBONES_TRINKET_THIEF])
            .card_in_hand(P0, discard(who))
            .hand(P0, &[FOREST])
            .hand(P1, &[FOREST, FOREST])
            .library(P0, &[SHOCK, SHOCK])
            .build();
        let spell = s.find_in_hand_named(P0, "Stripper").unwrap();
        let s = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
        let s = resolve_stack(&to_end_step(&s));
        assert_eq!(s.player(P0).library.len(), 2 - drawn);
        assert_eq!(s.player(P0).life, 20 - drawn as i32);
    }
}

/// "Each opponent with no cards in hand loses 10 life."
#[test]
fn tinybones_punishes_an_empty_hand() {
    for (hand, life) in [(vec![], 10), (vec![FOREST], 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[TINYBONES_TRINKET_THIEF])
            .hand(P1, &hand)
            .mana(P0, ManaType::Black, 6)
            .build();
        let s = use_ability(&s, P0, &TINYBONES_TRINKET_THIEF, "loses 10 life", vec![]).unwrap();
        let s = resolve_top(&s);
        assert_eq!((s.player(P0).life, s.player(P1).life), (20, life));
    }
}

/// Witch of the Moors: after gaining life, the opponent sacrifices a
/// creature and you may get one back; an illegal target stops it all.
#[test]
fn witch_of_the_moors_trades_creatures() {
    let healer = CardDefinition::instant(OracleId::new("test-healer"), "Healer", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let robber = CardDefinition::instant(OracleId::new("test-robber"), "Robber", "{0}").spell(
        vec![],
        Effect::exile(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
        )),
    );
    let s = Scenario::new()
        .battlefield(P0, &[WITCH_OF_THE_MOORS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, healer)
        .card_in_hand(P0, robber)
        .build();
    assert!(to_end_step(&s).pending.is_none(), "no life gained");
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = advance_until(&cast_named(&s, "Healer"), |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::End);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // Up to one: none chosen, the sacrifice still happens.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    let none = choose(&none, P1, vec![bears]);
    assert!(none.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(none.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let fizzled = resolve_stack(&cast_named(&s, "Robber"));
    assert!(fizzled.pending.is_none());
    let s = choose(&resolve_top(&s), P1, vec![bears]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}
