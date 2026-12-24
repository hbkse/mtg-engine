//! Behaviour tests for the Commander Legends: Battle for Baldur's Gate
//! (CLB) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The mana ability of `card` at `index` among its mana abilities.
fn mana_index(s: &GameState, id: ObjectId, index: usize) -> usize {
    s.ability_list(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .nth(index)
        .unwrap()
        .0
}

/// Black Dragon Gate, Citadel Gate, Cliffgate, Manor Gate and Sea Gate:
/// each enters tapped, choosing one of the four colors other than its own;
/// then its one mana ability adds its own color or the chosen one.
#[test]
fn the_choosing_gates_make_their_color_or_the_chosen_one() {
    for (card, own) in [
        (CITADEL_GATE, Color::White),
        (SEA_GATE, Color::Blue),
        (BLACK_DRAGON_GATE, Color::Black),
        (CLIFFGATE, Color::Red),
        (MANOR_GATE, Color::Green),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let asked = play_land(&s, P0, &card);
        for (option, color) in Color::ALL.into_iter().enumerate() {
            let answer = GameAction::ChooseOption { player: P0, option };
            let picked = apply(&asked, answer, &ApplyFlags::NONE);
            if color == own {
                assert!(picked.is_err(), "a color other than its own");
                continue;
            }
            let mut s = picked.unwrap();
            let gate = bf(&s, P0, &card);
            assert!(s.object(gate).unwrap().tapped);
            assert_eq!(s.object(gate).unwrap().chosen_color, Some(color));
            s.object_mut(gate).unwrap().tapped = false;
            let i = mana_index(&s, gate, 0);
            let makes = [ManaType::from_color(own), ManaType::from_color(color)];
            for kind in ManaType::ALL {
                let made = activate_for_mana(&s, P0, gate, i, Payment::default(), kind);
                assert_eq!(made.is_ok(), makes.contains(&kind), "{card} {kind:?}");
                if let Ok(made) = made {
                    assert_eq!(made.player(P0).mana_pool.get(kind), 1);
                    assert_eq!(made.player(P0).mana_pool.total(), 1);
                }
            }
        }
    }
}

/// Baldur's Gate: {2}, {T}: X mana of any one color, X the number of other
/// Gates you control (not itself, not the opponent's).
#[test]
fn baldurs_gate_counts_your_other_gates() {
    let gate = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[BALDURS_GATE])
            .battlefield(P0, mine)
            .battlefield(P1, &[HEAP_GATE])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let id = bf(&s, P0, &BALDURS_GATE);
        let i = mana_index(&s, id, 1);
        let s = activate_for_mana(&s, P0, id, i, Payment::from_pool(), ManaType::Green).unwrap();
        s.player(P0).mana_pool.clone()
    };
    assert_eq!(gate(&[]).total(), 0);
    let pool = gate(&[HEAP_GATE, SEA_GATE, FOREST]);
    assert_eq!((pool.get(ManaType::Green), pool.total()), (2, 2));
}

/// Basilisk Gate: +X/+X for the Gates you control as it resolves (itself
/// included), only as a sorcery.
#[test]
fn basilisk_gate_pumps_by_your_gates_as_a_sorcery() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[BASILISK_GATE, HEAP_GATE, BEAR_CUB])
            .battlefield(P1, &[HEAP_GATE])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = position(P0);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &use_ability(&s, P0, &BASILISK_GATE, "+X/+X", vec![Target::Object(bear)]).unwrap(),
    );
    assert_eq!(pt(&s, bear), (4, 4));
    let s = act(&position(P1), GameAction::pass(P1));
    let bear = bf(&s, P0, &BEAR_CUB);
    let late = use_ability(&s, P0, &BASILISK_GATE, "+X/+X", vec![Target::Object(bear)]);
    assert!(late.is_err());
}

/// Gond Gate: your Gates may enter untapped (616.1: their own effect and its
/// in the order you choose; an opponent's has no such choice); it makes any
/// color a Gate you control could produce.
#[test]
fn gond_gate_untaps_your_gates_and_copies_their_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[GOND_GATE, FOREST])
        .battlefield(P1, &[SEA_GATE])
        .hand(P0, &[CLIFFGATE])
        .build();
    let gond = bf(&s, P0, &GOND_GATE);
    let i = mana_index(&s, gond, 1);
    assert!(s.mana_choices(gond, i).is_empty(), "no other Gate of yours");
    let s = play_land(&s, P0, &CLIFFGATE);
    let green = Color::ALL.iter().position(|c| *c == Color::Green).unwrap();
    let pick = GameAction::ChooseOption {
        player: P0,
        option: green,
    };
    let untapped = ReplacementOrder {
        choice: 0,
        order: vec![1, 0],
    };
    let s = act(&s, pick.replacement_order(vec![untapped]));
    assert!(!s.object(bf(&s, P0, &CLIFFGATE)).unwrap().tapped);
    assert_eq!(
        s.mana_choices(gond, i),
        vec![ManaType::Red, ManaType::Green]
    );
    let s = activate_for_mana(&s, P0, gond, i, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);

    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GOND_GATE])
        .hand(P1, &[CLIFFGATE])
        .build();
    let theirs = option(&play_land(&theirs, P1, &CLIFFGATE), P1, green);
    assert!(theirs.object(bf(&theirs, P1, &CLIFFGATE)).unwrap().tapped);
    assert!(theirs.replacement_choices.is_empty());
}

/// Heap Gate: {1}, {T}: any color; {1}, {T}, tapping another untapped Gate
/// (it's tapped itself for the cost): a Treasure.
#[test]
fn heap_gate_filters_mana_and_makes_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[HEAP_GATE, SEA_GATE, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let heap = bf(&s, P0, &HEAP_GATE);
    let made = activate_for_mana(
        &s,
        P0,
        heap,
        mana_index(&s, heap, 1),
        Payment::from_pool(),
        ManaType::Red,
    )
    .unwrap();
    assert_eq!(made.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(made.player(P0).mana_pool.total(), 1);

    let i = ability_index(&s, heap, "Treasure");
    let tap = |id: ObjectId| activate(&s, P0, heap, i, vec![], tapping(&[id]));
    assert!(tap(bf(&s, P0, &FOREST)).is_err(), "not a Gate");
    assert!(tap(heap).is_err(), "it's tapped for {{T}}");
    let s = resolve_top(&tap(bf(&s, P0, &SEA_GATE)).unwrap());
    assert!(s.object(bf(&s, P0, &SEA_GATE)).unwrap().tapped);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}
