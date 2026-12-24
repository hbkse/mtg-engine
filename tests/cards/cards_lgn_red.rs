//! Behaviour tests for the red Legions (LGN) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Crested Craghorn: provoke untaps the target and makes it block, this
/// combat only; declining does neither.
#[test]
fn crested_craghorn_provokes() {
    let s = Scenario::new()
        .battlefield(P0, &[CRESTED_CRAGHORN])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let s = to_declare_attackers(&s);
    let craghorn = s.find_on_battlefield(P0, &CRESTED_CRAGHORN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[craghorn], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let declined = option(&s, P0, 0);
    assert!(declined.object(bears).unwrap().tapped);
    let s = option(&s, P0, 1);
    assert!(!s.object(bears).unwrap().tapped);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    let s = block(&s, P1, bears, craghorn);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(
        s.continuous_effects.is_empty(),
        "this combat only (702.39a)"
    );
}

/// Hunter Sliver: every Sliver has provoke, an opponent's too, and the
/// ability is its controller's.
#[test]
fn hunter_sliver_gives_all_slivers_provoke() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HUNTER_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[PULMONIC_SLIVER])
        .build();
    let s = to_declare_attackers(&s);
    let sliver = s.find_on_battlefield(P1, &PULMONIC_SLIVER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[sliver], P0);
    let mine = GameAction::ChooseTargets {
        player: P1,
        targets: vec![Target::Object(sliver)],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bears)]));
    let s = to_declare_blockers(&option(&s, P1, 1));
    // It has flying (Pulmonic Sliver): the Bears aren't able to block it.
    assert!(try_declare_blocks(&s, P0, &[]).is_ok());
}

/// Kilnmouth Dragon: three counters for each Dragon card revealed, and
/// damage equal to its +1/+1 counters.
#[test]
fn kilnmouth_dragon_shoots_for_its_counters() {
    let s = Scenario::new()
        .hand(P0, &[KILNMOUTH_DRAGON, SHIVAN_DRAGON, SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KILNMOUTH_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterRevealing { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    let s = choose(&s, P0, candidates);
    let id = s.find_on_battlefield(P0, &KILNMOUTH_DRAGON).unwrap();
    assert_eq!(s.power(id), Some(11));
    let mut s = s;
    s.objects.get_mut(&id).unwrap().summoning_sick = false;
    let i = ability_index(&s, id, "deals damage equal");
    let shot = activate(&s, P0, id, i, vec![Target::Player(P1)], Payment::default());
    assert_eq!(resolve_top(&shot.unwrap()).player(P1).life, 14);
}

/// Goblin Assassin: "Whenever this creature or another Goblin enters, each
/// player flips a coin. Each player whose coin comes up tails sacrifices a
/// creature of their choice." Any player's Goblin; every pair of results
/// happens, and only the players with tails sacrifice.
#[test]
fn goblin_assassin_each_player_with_tails_sacrifices() {
    let mut seen = vec![];
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .active_player(P1)
            .battlefield(P0, &[GOBLIN_ASSASSIN])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[RAGING_GOBLIN])
            .mana(P1, ManaType::Red, 1)
            .build();
        let s = cast(&s, P1, &RAGING_GOBLIN, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        assert_eq!(s.stack.len(), 1);
        let mut s = resolve_top(&s);
        let theirs = s.pending.is_some();
        if theirs {
            let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
            assert!(s.find_on_battlefield(P0, &GOBLIN_ASSASSIN).is_some());
            s = choose(&s, P1, vec![bears]);
        }
        assert_eq!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(), theirs);
        assert!(s.find_on_battlefield(P1, &RAGING_GOBLIN).is_some());
        seen.push((
            s.find_on_battlefield(P0, &GOBLIN_ASSASSIN).is_none(),
            theirs,
        ));
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 4, "{seen:?}");
}

/// Goblin Assassin triggers as it enters itself, and not for a creature
/// that isn't a Goblin.
#[test]
fn goblin_assassin_triggers_on_itself_only_among_nongoblins() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_ASSASSIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let green = Payment {
        pool: Some(vec![5, 6]),
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], green));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_ASSASSIN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_ASSASSIN])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Goblin Goon attacks and blocks only while you control more creatures.
#[test]
fn goblin_goon_needs_the_numbers() {
    for (mine, able) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[GOBLIN_GOON])
            .battlefield(P0, &vec![GRIZZLY_BEARS; mine])
            .battlefield(P1, &[HILL_GIANT, HILL_GIANT])
            .build();
        let goon = bf(&s, P0, &GOBLIN_GOON);
        let s = to_declare_attackers(&s);
        assert_eq!(try_declare_attack(&s, P0, &[goon], P1).is_ok(), able);
    }
}

/// Skirk Alarmist: face up now, sacrificed at the next end step.
#[test]
fn skirk_alarmist_wakes_a_creature_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SKIRK_ALARMIST])
        .hand(P0, &[TOWERING_BALOTH])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (s, baloth) = play_face_down(&s, P0, &TOWERING_BALOTH);
    let target = vec![Target::Object(baloth)];
    let s = resolve_top(&use_ability(&s, P0, &SKIRK_ALARMIST, "face up", target).unwrap());
    assert_eq!(pt(&s, baloth), (7, 6));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &TOWERING_BALOTH).is_some());
}

/// Skirk Drill Sergeant: a Goblin's death buys the top card's fate.
#[test]
fn skirk_drill_sergeant_recruits_from_the_library() {
    for (top, enlisted) in [(GOBLIN_PIKER, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SKIRK_DRILL_SERGEANT])
            .battlefield(P1, &[GOBLIN_PIKER])
            .library(P0, std::slice::from_ref(&top))
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 4)
            .build();
        let piker = Target::Object(bf(&s, P1, &GOBLIN_PIKER));
        let s = resolve_top(&play(&s, P0, &SHOCK, vec![piker]));
        let s = pay(&s, P0, Some(Payment::from_pool()));
        assert_eq!(s.find_on_battlefield(P0, &top).is_some(), enlisted);
        assert_eq!(s.find_in_graveyard(P0, &top).is_some(), !enlisted);
    }
}

/// Unstable Hulk: big for a turn, and the next one is skipped.
#[test]
fn unstable_hulk_skips_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[UNSTABLE_HULK])
        .mana(P0, ManaType::Red, 8)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (s, hulk) = play_face_down(&s, P0, &UNSTABLE_HULK);
    let s = resolve_top(&turn_face_up(&s, P0, hulk, 0));
    assert_eq!(pt(&s, hulk), (8, 8));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(s.turn.active_player, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P1);
}

/// Warbreak Trumpeter: X Goblins for its morph cost.
#[test]
fn warbreak_trumpeter_makes_x_goblins() {
    let s = Scenario::new()
        .hand(P0, &[WARBREAK_TRUMPETER])
        .mana(P0, ManaType::Red, 9)
        .build();
    let (s, trumpeter) = play_face_down(&s, P0, &WARBREAK_TRUMPETER);
    let s = resolve_top(&turn_face_up(&s, P0, trumpeter, 2));
    assert_eq!(s.creatures_controlled_by(P0).len(), 3);
}

/// Goblin Dynamo: X from the activation.
#[test]
fn goblin_dynamo_explodes_for_x() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_DYNAMO])
        .mana(P0, ManaType::Red, 4)
        .build();
    let dynamo = bf(&s, P0, &GOBLIN_DYNAMO);
    let i = ability_index(&s, dynamo, "deals X");
    let target = vec![Target::Player(P1)];
    let s = activate_x(&s, P0, dynamo, i, target, Payment::from_pool(), 3).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}
