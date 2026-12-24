//! Morningtide (MOR) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Plays `land` (revealing `reveal` when given), returning the state.
fn play_with_reveal(land: &OracleId, hand: &[OracleId], reveal: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(land))
        .hand(P0, hand)
        .build();
    let s = play_land(&s, P0, land);
    if s.pending.is_some() {
        // 1 reveals (when a matching card is in hand), 0 enters tapped.
        option(&s, P0, usize::from(reveal))
    } else {
        s
    }
}

/// The indices of a permanent's mana abilities, in order.
fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// Murmuring Bosk: a Forest that enters tapped unless you reveal a Treefolk
/// card; {T}: Add {G}; {T}: Add {W} or {B} and deal 1 damage to you.
#[test]
fn murmuring_bosk_enters_tapped_unless_a_treefolk_is_revealed() {
    let s = play_with_reveal(&MURMURING_BOSK, &[INDOMITABLE_ANCIENTS], true);
    assert!(!s.object(bf(&s, P0, &MURMURING_BOSK)).unwrap().tapped);
    let s = play_with_reveal(&MURMURING_BOSK, &[GRIZZLY_BEARS], false);
    assert!(s.object(bf(&s, P0, &MURMURING_BOSK)).unwrap().tapped);
    let s = play_with_reveal(&MURMURING_BOSK, &[INDOMITABLE_ANCIENTS], false);
    assert!(
        s.object(bf(&s, P0, &MURMURING_BOSK)).unwrap().tapped,
        "declined to reveal"
    );
}

#[test]
fn murmuring_bosk_is_a_forest_that_taps_for_green_or_white_black_with_pain() {
    let s = Scenario::new().battlefield(P0, &[MURMURING_BOSK]).build();
    let l = bf(&s, P0, &MURMURING_BOSK);
    assert!(s.characteristics(l).unwrap().has_subtype("Forest"));
    let abilities = mana_abilities(&s, l);
    let g = activate(&s, P0, l, abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(g.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(g.player(P0).life, 20);
    for c in [ManaType::White, ManaType::Black] {
        let r = activate_for_mana(&s, P0, l, abilities[1], Payment::default(), c).unwrap();
        assert_eq!(r.player(P0).mana_pool.get(c), 1);
        assert_eq!(r.player(P0).life, 19, "1 damage to you");
    }
}

/// Everbark Shaman can find it: it's a Forest card.
#[test]
fn murmuring_bosk_is_found_by_a_forest_search() {
    let s = Scenario::new()
        .battlefield(P0, &[EVERBARK_SHAMAN])
        .graveyard(P0, &[INDOMITABLE_ANCIENTS])
        .library(P0, &[MURMURING_BOSK, FOREST])
        .build();
    let e = bf(&s, P0, &EVERBARK_SHAMAN);
    let a = s.find_in_graveyard(P0, &INDOMITABLE_ANCIENTS).unwrap();
    let bosk = find_in_library(&s, P0, &MURMURING_BOSK).unwrap();
    let i = ability_index(&s, e, "Search your library for up to two Forest");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(a)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![bosk]);
    assert!(s.find_on_battlefield(P0, &MURMURING_BOSK).is_some());
}

/// Primal Beyond: enters tapped unless you reveal an Elemental card; {T}: Add
/// {C}; {T}: Add one mana of any color, spent only on Elemental spells or
/// abilities of Elementals.
#[test]
fn primal_beyond_enters_tapped_unless_an_elemental_is_revealed() {
    let s = play_with_reveal(&PRIMAL_BEYOND, &[HATEFLAYER], true);
    assert!(!s.object(bf(&s, P0, &PRIMAL_BEYOND)).unwrap().tapped);
    let s = play_with_reveal(&PRIMAL_BEYOND, &[GRIZZLY_BEARS], false);
    assert!(s.object(bf(&s, P0, &PRIMAL_BEYOND)).unwrap().tapped);
}

#[test]
fn primal_beyond_taps_for_colorless() {
    let s = Scenario::new().battlefield(P0, &[PRIMAL_BEYOND]).build();
    let l = bf(&s, P0, &PRIMAL_BEYOND);
    let a = mana_abilities(&s, l);
    let r = activate(&s, P0, l, a[0], vec![], Payment::default()).unwrap();
    assert_eq!(r.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

#[test]
fn primal_beyonds_colored_mana_pays_only_for_elementals() {
    // An Elemental spell: Stigma Lasher {R}{R}, one red from the pool and one
    // from the land.
    let s = Scenario::new()
        .battlefield(P0, &[PRIMAL_BEYOND])
        .hand(P0, &[STIGMA_LASHER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let l = bf(&s, P0, &PRIMAL_BEYOND);
    let a = mana_abilities(&s, l);
    let s = activate_for_mana(&s, P0, l, a[1], Payment::default(), ManaType::Red).unwrap();
    let ok = try_cast(&s, P0, &STIGMA_LASHER, vec![], Payment::from_pool());
    assert!(ok.is_ok(), "an Elemental spell");
    // A Bear can't use it: {1}{G} with only the pool's green and this red.
    let s2 = Scenario::new()
        .battlefield(P0, &[PRIMAL_BEYOND])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let l2 = bf(&s2, P0, &PRIMAL_BEYOND);
    let a2 = mana_abilities(&s2, l2);
    let s2 = activate_for_mana(&s2, P0, l2, a2[1], Payment::default(), ManaType::Green).unwrap();
    assert!(
        try_cast(&s2, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not an Elemental spell"
    );
}

/// Rustic Clachan: enters tapped unless a Kithkin card is revealed; taps
/// for {W}; reinforce 1 from hand.
#[test]
fn rustic_clachan_reinforces_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[RUSTIC_CLACHAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &RUSTIC_CLACHAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert!(s.find_in_graveyard(P0, &RUSTIC_CLACHAN).is_some());
    // Played: tapped unless a Kithkin card is revealed.
    let revealed = play_with_reveal(&RUSTIC_CLACHAN, &[GOLDMEADOW_HARRIER], true);
    let land = bf(&revealed, P0, &RUSTIC_CLACHAN);
    assert!(!revealed.object(land).unwrap().tapped);
    let hidden = play_with_reveal(&RUSTIC_CLACHAN, &[GOLDMEADOW_HARRIER], false);
    let land = bf(&hidden, P0, &RUSTIC_CLACHAN);
    assert!(hidden.object(land).unwrap().tapped);
}
