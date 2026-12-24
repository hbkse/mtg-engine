//! Behaviour tests for the Marvel: Darkhold Destiny (MDD) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const MAGIK: OracleId = MAGIK_ILLYANA_RASPUTIN_DARKCHILD_DEMON_UNCAGED;

/// One {P}{P}{P} and one {P}{P}: the Bears die, come back tapped, and the
/// Zombie and the 4/4 survive.
#[test]
fn helas_arcanum_returns_a_creature_it_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL, WALKING_CORPSE])
        .hand(P0, &[HELAS_ARCANUM])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &HELAS_ARCANUM).unwrap();
    let with = |modes: Vec<usize>, targets: usize| {
        let action = GameAction::cast(P0, card)
            .modes(modes)
            .targets(vec![Target::Object(bears); targets])
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(with(vec![0, 1, 2], 2).is_err(), "six {{P}}");
    let s = resolve_stack(&with(vec![1, 2], 1).unwrap());
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_ne!(back, bears);
    assert!(s.object(back).unwrap().tapped);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
    assert!(s.find_on_battlefield(P1, &WALKING_CORPSE).is_some());
}

#[test]
fn helas_arcanum_pumps_five_times() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HELAS_ARCANUM])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &HELAS_ARCANUM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0; 5])
            .targets(vec![Target::Object(bears); 5])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (7, 2));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// Two sacrifices this turn, not one, let Magik transform (712.3).
#[test]
fn magik_transforms_after_two_sacrifices() {
    let after = |n: usize| {
        let mut s = Scenario::new()
            .battlefield(P0, &[MAGIK])
            .battlefield(P0, &vec![MIND_STONE; n])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Black, 2)
            .build();
        for _ in 0..n {
            s = resolve_stack(&use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).unwrap());
        }
        advance_until(&s, |s| s.turn.step == Step::End)
    };
    assert!(after(1).stack.is_empty());
    let s = resolve_top(&after(2));
    let kept = option(&s, P0, 0);
    assert_eq!(
        face_name(&kept, bf(&kept, P0, &MAGIK)),
        "Magik, Illyana Rasputin"
    );
    let s = option(&s, P0, 1);
    let magik = bf(&s, P0, &MAGIK);
    assert_eq!(face_name(&s, magik), "Darkchild, Demon Uncaged");
    assert_eq!(pt(&s, magik), (4, 4));
}

/// The back face can be cast for its own cost (712.3), and its ability taps
/// it after making it indestructible.
#[test]
fn darkchild_pays_life_and_is_tapped() {
    let s = Scenario::new()
        .hand(P0, &[MAGIK])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&try_cast_back_face(&s, P0, &MAGIK, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&use_ability(&s, P0, &MAGIK, "Pay 4 life", vec![]).unwrap());
    let demon = bf(&s, P0, &MAGIK);
    assert_eq!(s.player(P0).life, 16);
    assert!(s.object(demon).unwrap().tapped);
    assert!(s.has_keyword(demon, Keyword::Indestructible));
}

/// Every card exiled can be played, the land included.
#[test]
fn darkchild_plays_the_land_and_the_nonland() {
    let s = Scenario::new()
        .hand(P0, &[MAGIK])
        .library(P0, &[MOUNTAIN, ORNITHOPTER, HILL_GIANT, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&try_cast_back_face(&s, P0, &MAGIK, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let (land, thopter) = (exiled(&s, &MOUNTAIN), exiled(&s, &ORNITHOPTER));
    let s = act(&s, GameAction::play_land(P0, land).build());
    cast_from(&s, P0, thopter, vec![], Payment::from_pool()).unwrap();
}

#[test]
fn penance_stare_wants_a_small_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .hand(P0, &[PENANCE_STARE])
        .mana(P0, ManaType::White, 1)
        .build();
    let id = |c| bf(&s, P1, c);
    let (bears, giant, home) = (id(&GRIZZLY_BEARS), id(&HILL_GIANT), id(&ORNITHOPTER));
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let stare = |t| {
        try_cast(
            &s,
            P0,
            &PENANCE_STARE,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(stare(giant).is_err(), "mana value 4");
    assert!(stare(home).is_err(), "not attacking");
    let s = resolve_top(&stare(bears).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn rise_from_the_nether_counts_noncreature_nonland_cards() {
    let s = Scenario::new()
        .hand(P0, &[RISE_FROM_THE_NETHER])
        .graveyard(P0, &[SOL_RING, DIVINATION, GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[DIVINATION])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = play(&s, P0, &RISE_FROM_THE_NETHER, vec![]);
    let tokens = s.permanents_controlled_by(P0);
    assert_eq!(tokens.len(), 2);
    assert_eq!(pt(&s, tokens[0]), (3, 1));
    let c = s.characteristics(tokens[0]).unwrap();
    assert!(c.has_subtype("Mindless-One"));
}

#[test]
fn temple_of_khonshu_enters_tapped_without_a_dimension() {
    let s = Scenario::new().hand(P0, &[TEMPLE_OF_KHONSHU]).build();
    let s = play_land(&s, P0, &TEMPLE_OF_KHONSHU);
    assert!(s.object(bf(&s, P0, &TEMPLE_OF_KHONSHU)).unwrap().tapped);
}

/// The second activation draws two; life is lost for the whole hand.
#[test]
fn the_darkhold_draws_more_each_time() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_DARKHOLD])
        .hand(P0, &[FOREST])
        .counters(P0, &THE_DARKHOLD, CounterKind::Named("sin".to_string()), 1)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &THE_DARKHOLD, "sin counter", vec![]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn the_darkhold_evens_life_totals_at_the_lowest() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_DARKHOLD])
        .life(P0, 3)
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &THE_DARKHOLD, "life total", vec![]).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (3, 3));
}
