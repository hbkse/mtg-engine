//! Marvel's Spider-Man Eternal (SPE) multicolor cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Grasping Tentacles: the opponent mills eight, and you may take any
/// artifact card in their graveyard, milled this way or already there.
#[test]
fn grasping_tentacles_take_an_artifact() {
    let mut library = vec![GRIZZLY_BEARS; 7];
    library.extend([MIND_STONE, SOL_RING]);
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRASPING_TENTACLES])
        .library(P1, &library)
        .graveyard(P1, &[ORNITHOPTER])
        .graveyard(P0, &[SOL_RING])
        .build();
    let card = s.find_in_hand(P0, &GRASPING_TENTACLES).unwrap();
    assert!(cast_from(&s, P0, card, vec![Target::Player(P0)], Payment::from_pool()).is_err());
    let s = play(&s, P0, &GRASPING_TENTACLES, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).library.len(), 1);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let action = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    for id in [&MIND_STONE, &ORNITHOPTER] {
        let card = s.find_in_graveyard(P1, id).unwrap();
        let took = choose(&s, P0, vec![card]);
        let permanent = took.object(bf(&took, P0, id)).unwrap();
        assert_eq!((permanent.controller, permanent.owner), (P0, P1));
    }
    let none = choose(&s, P0, vec![]);
    assert!(none.permanents().next().is_none());
}

/// Venom, Deadly Devourer: exiling a creature card feeds a Symbiote its
/// toughness; the Symbiote is chosen only after the exile.
#[test]
fn venom_devours_a_creature_card() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[VENOM_DEADLY_DEVOURER, GRIZZLY_BEARS])
        .graveyard(P1, &[GIANT_SPIDER, LIGHTNING_BOLT])
        .build();
    let venom = bf(&s, P0, &VENOM_DEADLY_DEVOURER);
    let spider = s.find_in_graveyard(P1, &GIANT_SPIDER).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let eat = |s: &GameState, card| {
        use_ability(
            s,
            P0,
            &VENOM_DEADLY_DEVOURER,
            "Exile",
            vec![Target::Object(card)],
        )
    };
    assert!(eat(&s, bolt).is_err());
    let first = eat(&s, spider).unwrap();
    let s = resolve_top(&first);
    assert!(s.find_in_graveyard(P1, &GIANT_SPIDER).is_none());
    assert_eq!(plus_counters(&s, venom), 0, "a second ability does it");
    let s = if s.pending.is_some() {
        let bears = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))],
        };
        assert!(apply(&s, bears, &ApplyFlags::NONE).is_err());
        choose_targets(&s, P0, vec![Target::Object(venom)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, venom), 4, "the Spider's toughness");

    // The card is gone first (a second activation exiled it): no "when you
    // do".
    let s = eat(&first, spider).unwrap();
    let mut s = resolve_top(&s);
    while s.pending.is_some() || !s.stack.is_empty() {
        s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(venom)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(plus_counters(&s, venom), 4);
}

/// Green Goblin, Nemesis: a nonland card discarded grows a Goblin, a land
/// card makes a tapped Treasure.
#[test]
fn green_goblin_likes_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[GREEN_GOBLIN_NEMESIS, GRIZZLY_BEARS])
        .permanent(P0, discarder())
        .hand(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let goblin = bf(&s, P0, &GREEN_GOBLIN_NEMESIS);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let discard = |s: &GameState, card| {
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::default()
        };
        activate(s, P0, discarder, 0, vec![], payment).unwrap()
    };
    let treasures = |s: &GameState| -> Vec<bool> {
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token")
            .map(|o| o.tapped)
            .collect()
    };
    let s = discard(&s, bolt);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(goblin)])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(plus_counters(&s, goblin), 1);
    assert!(treasures(&s).is_empty());
    let s = resolve_stack(&discard(&s, forest));
    assert_eq!(plus_counters(&s, goblin), 1);
    assert_eq!(treasures(&s), vec![true]);
}

/// Doc Ock, Evil Inventor: a noncreature artifact becomes an 8/8 Robot
/// Villain artifact creature for good, still what it was.
#[test]
fn doc_ock_builds_a_robot() {
    let start = |cards: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[DOC_OCK_EVIL_INVENTOR])
            .battlefield(P0, cards)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let at_combat = |s: &GameState| {
        advance_until(s, |s| {
            s.pending.is_some() || !s.stack.is_empty() || s.turn.step == Step::PostcombatMain
        })
    };
    let s = at_combat(&start(&[ORNITHOPTER]));
    assert!(
        !matches!(s.pending, Some(Decision::TriggerTargets { .. })) && s.stack.is_empty(),
        "only a creature: no target"
    );
    let s = start(&[MIND_STONE, ORNITHOPTER]);
    let stone = bf(&s, P0, &MIND_STONE);
    let s = at_combat(&s);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(stone)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let check = |s: &GameState| {
        let c = s.characteristics(stone).unwrap();
        assert_eq!(pt(s, stone), (8, 8));
        assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
        assert!(c.has_subtype("Robot") && c.has_subtype("Villain"));
        assert_eq!(c.name, "Mind Stone");
        assert!(!s.abilities_of(stone).is_empty());
    };
    check(&s);
    check(&advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    }));
}

/// Sensational Spider-Man: stuns a creature of the defending player, then up
/// to three stun counters come off any permanents, a card for each.
#[test]
fn sensational_spider_man_trades_stun_counters_for_cards() {
    let stun = || CounterKind::Named("stun".into());
    let s = Scenario::new()
        .battlefield(P0, &[SENSATIONAL_SPIDER_MAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, stun(), 4)
        .unknown_library(P0, 9)
        .step(Step::DeclareAttackers)
        .build();
    let [spider, bears] = [SENSATIONAL_SPIDER_MAN, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[spider], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let asked = resolve_top(&s);
    let o = asked.object(giant).unwrap();
    assert_eq!((o.tapped, o.counter(&stun())), (true, 1));
    // All from the first permanent asked about, none from the rest, or none
    // at all: a card for each removed.
    for n in [0, 1] {
        let mut s = option(&asked, P0, n);
        while s.pending.is_some() {
            s = option(&s, P0, 0);
        }
        let left: u32 = [bears, giant]
            .map(|id| s.object(id).unwrap().counter(&stun()))
            .iter()
            .sum();
        assert_eq!((left, s.player(P0).hand.len()), (5 - n as u32, n));
    }
}
