//! Tales of Middle-earth Commander: the lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn gate(life: (i32, i32)) -> GameState {
    Scenario::new()
        .battlefield(P0, &[THE_BLACK_GATE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .life(P0, life.0)
        .life(P1, life.1)
        .mana(P0, ManaType::Black, 2)
        .build()
}

/// The ability activated on `target`, resolved (or asking for the player).
fn opened(s: &GameState, target: ObjectId) -> GameState {
    let targets = vec![Target::Object(target)];
    resolve_top(&use_ability(s, P0, &THE_BLACK_GATE, "can't be blocked", targets).unwrap())
}

fn can_block_bears(s: &GameState) -> bool {
    let s = to_declare_attackers(s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    try_declare_blocks(&s, P1, &[(bf(&s, P1, &HILL_GIANT), bears)]).is_ok()
}

/// The Black Gate: pay 3 life or it enters tapped; it taps for black.
#[test]
fn the_black_gate_enters_untapped_for_three_life() {
    let s = Scenario::new().hand(P0, &[THE_BLACK_GATE]).build();
    let s = play_land(&s, P0, &THE_BLACK_GATE);
    enter_choice_for(&s, &THE_BLACK_GATE);
    let mut seen = vec![];
    for o in [0, 1] {
        let t = option(&s, P0, o);
        let id = bf(&t, P0, &THE_BLACK_GATE);
        seen.push((t.object(id).unwrap().tapped, t.player(P0).life));
    }
    seen.sort_unstable();
    assert_eq!(seen, [(false, 17), (true, 20)]);
    let s = gate((20, 20));
    let land = bf(&s, P0, &THE_BLACK_GATE);
    let i = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, land, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);
}

/// The Black Gate: only the player with the most life can be chosen; their
/// creatures can't block the target.
#[test]
fn the_black_gate_stops_the_blockers_of_the_player_with_the_most_life() {
    let s = gate((10, 11));
    assert!(can_block_bears(&s));
    let s = opened(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.pending.is_none(), "one player to choose");
    assert!(!can_block_bears(&s));
    // You have the most: your creatures can't, theirs can.
    let s = gate((11, 10));
    let s = opened(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.pending.is_none());
    assert!(can_block_bears(&s));
}

/// The Black Gate: tied, you choose which player; a later life change
/// doesn't matter (ruling).
#[test]
fn the_black_gate_asks_which_of_two_tied_players() {
    let s = gate((20, 20));
    let s = opened(&s, bf(&s, P0, &GRIZZLY_BEARS));
    let labels = mtg_engine::queries::choice_labels(&s);
    assert_ne!(labels[0], labels[1]);
    assert!(!can_block_bears(&option(&s, P0, 0)));
    assert!(can_block_bears(&option(&s, P0, 1)));
    let mut later = option(&s, P0, 0);
    later.player_mut(P0).life = 40;
    assert!(!can_block_bears(&later));
}

/// Minas Morgul, Dark Fortress: enters tapped; a shadow counter, which gives
/// shadow (122.1b), and a Wraith for as long as the counter stays.
#[test]
fn minas_morgul_makes_a_wraith_while_the_counter_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[MINAS_MORGUL_DARK_FORTRESS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &MINAS_MORGUL_DARK_FORTRESS,
            "shadow counter",
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    let shadow = CounterKind::Named("shadow".into());
    let is_wraith = |s: &GameState| {
        let c = s.characteristics(bears).unwrap();
        c.has_subtype("Wraith") && c.has_subtype("Bear")
    };
    assert_eq!(s.object(bears).unwrap().counter(&shadow), 1);
    assert!(s.has_keyword(bears, Keyword::Shadow) && is_wraith(&s));
    let mut later = s.clone();
    later.object_mut(bears).unwrap().counters.remove(&shadow);
    assert!(!later.has_keyword(bears, Keyword::Shadow));
    assert!(!is_wraith(&to_declare_attackers(&later)));
}

#[test]
fn minas_morgul_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[MINAS_MORGUL_DARK_FORTRESS])
        .build();
    let s = play_land(&s, P0, &MINAS_MORGUL_DARK_FORTRESS);
    let land = bf(&s, P0, &MINAS_MORGUL_DARK_FORTRESS);
    assert!(s.object(land).unwrap().tapped);
}
