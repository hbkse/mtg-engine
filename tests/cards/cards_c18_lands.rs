//! Behaviour tests for the Commander 2018 (C18) lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Rule 903.3: no permanent is a commander here, so there's nothing to
/// target, even a creature that entered this turn.
#[test]
fn forge_of_heroes_has_only_its_mana_without_commanders() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FORGE_OF_HEROES])
            .hand(P0, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    assert!(use_ability(&s, P0, &FORGE_OF_HEROES, "commander", vec![bears]).is_err());
    let forge = bf(&s, P0, &FORGE_OF_HEROES);
    let before = s.player(P0).mana_pool.total();
    let s = activate(&s, P0, forge, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), before + 1);
}

fn watchtower(theirs: usize, top: &OracleId) -> GameState {
    Scenario::new()
        .battlefield(P0, &[ISOLATED_WATCHTOWER])
        .battlefield(P1, &vec![FOREST; theirs])
        .library(P0, &[top.clone(), GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

#[test]
fn isolated_watchtower_needs_two_fewer_lands() {
    let ability = |s: &GameState| use_ability(s, P0, &ISOLATED_WATCHTOWER, "Scry 1", vec![]);
    assert!(ability(&watchtower(2, &FOREST)).is_err());
    let s = resolve_top(&ability(&watchtower(3, &FOREST)).unwrap());
    let kept = keep_all(&s);
    let s = option(&kept, P0, 1);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    let declined = option(&kept, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 3);
}

/// A card that isn't a basic land, once revealed, stays on top.
#[test]
fn isolated_watchtower_leaves_another_card_on_top() {
    let s = watchtower(3, &FOREST);
    let s = resolve_top(&use_ability(&s, P0, &ISOLATED_WATCHTOWER, "Scry 1", vec![]).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = option(&choose(&s, P0, vec![forest]), P0, 1);
    assert_eq!(s.player(P0).library.len(), 3);
    let top = s.player(P0).library[0];
    assert_eq!(Some(top), find_in_library(&s, P0, &GRIZZLY_BEARS));
}

/// Forge of Heroes with a commander: a +1/+1 counter on a creature that
/// entered this turn, a loyalty counter on a planeswalker, and no target
/// among those that were there before.
#[test]
fn forge_of_heroes_strengthens_a_commander_that_entered_this_turn() {
    let s = plenty(
        Scenario::new()
            .permanent(P0, with_commanders(&FORGE_OF_HEROES))
            .battlefield(P0, &[AIR_ELEMENTAL])
            .hand(P0, &[GRIZZLY_BEARS, SAHEELI_THE_GIFTED]),
        P0,
    )
    .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &SAHEELI_THE_GIFTED, vec![]);
    let forge = |id| {
        use_ability(
            &s,
            P0,
            &FORGE_OF_HEROES,
            "commander",
            vec![Target::Object(id)],
        )
    };
    let counters = |s: &GameState, id, kind| {
        let o = s.object(id).unwrap();
        o.counters.get(&kind).copied().unwrap_or(0)
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let after = resolve_top(&forge(bears).unwrap());
    assert_eq!(counters(&after, bears, CounterKind::PlusOnePlusOne), 1);
    assert_eq!(counters(&after, bears, CounterKind::Loyalty), 0);
    let saheeli = bf(&s, P0, &SAHEELI_THE_GIFTED);
    let after = resolve_top(&forge(saheeli).unwrap());
    assert_eq!(counters(&after, saheeli, CounterKind::Loyalty), 5);
    assert_eq!(counters(&after, saheeli, CounterKind::PlusOnePlusOne), 0);
    assert!(forge(bf(&s, P0, &AIR_ELEMENTAL)).is_err());
}
