//! Scourge (SCG): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Forgotten Ancient: its counters move to other creatures as its controller
/// likes.
#[test]
fn forgotten_ancient_hands_out_its_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FORGOTTEN_ANCIENT, GRIZZLY_BEARS])
        .battlefield(P1, &[STORM_CROW])
        .counters(P0, &FORGOTTEN_ANCIENT, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 2)
        .build();
    let ancient = bf(&s, P0, &FORGOTTEN_ANCIENT);
    let (bears, crow) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &STORM_CROW));
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    let moved = option(&resolve_top(&s), P0, 2);
    let moved = choose(&moved, P0, vec![bears, crow]);
    assert_eq!(pt(&moved, ancient), (1, 4));
    assert_eq!(pt(&moved, bears), (3, 3));
    assert_eq!(pt(&moved, crow), (2, 3));
    // Gone in response, it has no counters to move (rule 122.5).
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let mut s = s;
    for _ in 0..2 {
        let at_ancient = vec![Target::Object(ancient)];
        s = cast(&s, P0, &LIGHTNING_BOLT, at_ancient, Payment::from_pool());
        while s.stack.len() > 1 {
            s = resolve_top(&s);
            if s.pending.is_some() {
                s = option(&s, P0, 0);
            }
        }
    }
    let s = resolve_top(&s);
    assert_eq!(s.pending, None);
    assert!(s.stack.is_empty());
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Alpha Status: +2/+2 for each other creature sharing a type, whoever
/// controls it.
#[test]
fn alpha_status_counts_its_kin() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_PIKER])
        .battlefield(P1, &[GOBLIN_PIKER, ELVISH_WARRIOR, HILL_GIANT])
        .attached(P0, &ALPHA_STATUS, P0, &GOBLIN_PIKER)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GOBLIN_PIKER)), (6, 5));
}

/// Ambush Commander: Forests are Elves to be sacrificed, or just lands.
#[test]
fn ambush_commander_rouses_the_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[AMBUSH_COMMANDER, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let (commander, forest) = (bf(&s, P0, &AMBUSH_COMMANDER), bf(&s, P0, &FOREST));
    assert_eq!(pt(&s, forest), (1, 1));
    assert!(!s.is_creature(bf(&s, P1, &FOREST)));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, commander, "+3/+3");
    let target = vec![Target::Object(bears)];
    let s = activate(&s, P0, commander, i, target, sacrificing(forest)).unwrap();
    assert_eq!(pt(&resolve_top(&s), bears), (5, 5));
}

/// Divergent Growth: only the lands you control now, for any color.
#[test]
fn divergent_growth_colors_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[DIVERGENT_GROWTH, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = play(&s, P0, &DIVERGENT_GROWTH, vec![]);
    // The last one it has.
    let i = s.characteristics(forest).unwrap().abilities.len() - 1;
    let action = GameAction::activate(P0, forest, i).mana_choice(ManaType::Red);
    let s = act(&s, action.build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Xantid Swarm: the defending player casts nothing for the turn.
#[test]
fn xantid_swarm_silences_the_defender() {
    let s = Scenario::new()
        .battlefield(P0, &[XANTID_SWARM])
        .hand(P1, &[SHOCK])
        .build();
    let swarm = bf(&s, P0, &XANTID_SWARM);
    let s = attack(&to_declare_attackers(&s), P0, &[swarm], P1);
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    let shock = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let player = vec![Target::Player(P0)];
        try_cast(&s, P1, &SHOCK, player, Payment::from_pool()).is_ok()
    };
    assert!(shock(&s));
    assert!(!shock(&resolve_top(&s)));
}

/// Wirewood Symbiote: an Elf back to hand, once each turn.
#[test]
fn wirewood_symbiote_works_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WIREWOOD_SYMBIOTE, ELVISH_WARRIOR, ELVISH_WARRIOR])
        .build();
    let symbiote = bf(&s, P0, &WIREWOOD_SYMBIOTE);
    let elves = s.find_all_on_battlefield(P0, &ELVISH_WARRIOR);
    let i = ability_index(&s, symbiote, "Untap");
    let swing = |s: &GameState, elf| {
        let payment = Payment {
            additional: vec![AdditionalCost::Return(elf)],
            ..Payment::default()
        };
        activate(s, P0, symbiote, i, vec![Target::Object(symbiote)], payment)
    };
    let s = resolve_top(&swing(&s, elves[0]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(swing(&s, elves[1]).is_err());
}

/// Ancient Ooze: the mana value of your other creatures.
#[test]
fn ancient_ooze_adds_up_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_OOZE, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &ANCIENT_OOZE)), (6, 6));
}
