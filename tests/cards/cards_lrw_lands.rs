//! Behaviour tests for the Lorwyn (LRW) lands: the reveal-or-tapped lands,
//! the Vivid lands and the hideaway lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Plays `land` (revealing `reveal` when given), returning the state.
fn play_with_reveal(land: &OracleId, hand: &[OracleId], reveal: Option<&OracleId>) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(land))
        .hand(P0, hand)
        .build();
    let s = play_land(&s, P0, land);
    if s.pending.is_some() {
        // 1 reveals (when a matching card is in hand), 0 enters tapped.
        option(&s, P0, usize::from(reveal.is_some()))
    } else {
        s
    }
}

/// The reveal-or-tapped lands: untapped with a matching card revealed from
/// hand, tapped otherwise; they tap for either of their two colors.
#[test]
fn reveal_lands_enter_tapped_unless_a_matching_card_is_revealed() {
    let table: [(OracleId, OracleId, [ManaType; 2]); 5] = [
        (
            ANCIENT_AMPHITHEATER,
            HILL_GIANT,
            [ManaType::Red, ManaType::White],
        ),
        (
            AUNTIES_HOVEL,
            BOGGART_RAM_GANG,
            [ManaType::Black, ManaType::Red],
        ),
        (
            GILT_LEAF_PALACE,
            GILT_LEAF_SEER,
            [ManaType::Black, ManaType::Green],
        ),
        (
            SECLUDED_GLEN,
            NIGHTSHADE_STINGER,
            [ManaType::Blue, ManaType::Black],
        ),
        (
            WANDERWINE_HUB,
            CURSECATCHER,
            [ManaType::White, ManaType::Blue],
        ),
    ];
    for (land, creature, colors) in table {
        let s = play_with_reveal(&land, &[creature.clone(), GRIZZLY_BEARS], Some(&creature));
        assert!(
            !s.object(bf(&s, P0, &land)).unwrap().tapped,
            "{land}: revealed"
        );
        let s = play_with_reveal(&land, &[GRIZZLY_BEARS], None);
        assert!(
            s.object(bf(&s, P0, &land)).unwrap().tapped,
            "{land}: nothing to reveal"
        );
        // Taps for either color.
        for c in colors {
            let s = Scenario::new()
                .battlefield(P0, std::slice::from_ref(&land))
                .build();
            let l = bf(&s, P0, &land);
            let s = activate_for_mana(&s, P0, l, 1, Payment::default(), c).unwrap();
            assert_eq!(s.player(P0).mana_pool.get(c), 1);
        }
    }
}

/// A Vivid land: enters tapped with two charge counters; {T}: its color;
/// {T}, remove a charge counter: any color.
#[test]
fn vivid_lands_make_any_color_twice() {
    let table = [
        (VIVID_CRAG, ManaType::Red),
        (VIVID_CREEK, ManaType::Blue),
        (VIVID_GROVE, ManaType::Green),
        (VIVID_MARSH, ManaType::Black),
        (VIVID_MEADOW, ManaType::White),
    ];
    let charge = CounterKind::Named("charge".to_string());
    for (land, color) in table {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let l = bf(&s, P0, &land);
        assert!(s.object(l).unwrap().tapped);
        assert_eq!(s.object(l).unwrap().counters.get(&charge), Some(&2));
        // In play untapped with counters: {T}: its own color.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .counters(P0, &land, charge.clone(), 2)
            .build();
        let l = bf(&s, P0, &land);
        let plain = act(&s, GameAction::activate(P0, l, 2).build());
        assert_eq!(
            plain.player(P0).mana_pool.get(color),
            1,
            "{{T}}: its own color"
        );
        // The counter ability makes a color of your choice.
        let other = if color == ManaType::Black {
            ManaType::White
        } else {
            ManaType::Black
        };
        let s2 = (0..6)
            .filter_map(|i| activate_for_mana(&s, P0, l, i, Payment::default(), other).ok())
            .find(|s2| s2.player(P0).mana_pool.get(other) == 1)
            .expect("the any-color ability");
        assert_eq!(
            s2.object(l).unwrap().counters.get(&charge),
            Some(&1),
            "a counter removed"
        );
    }
}

/// Plays `land` (a hideaway land) from hand with `library` on top, hides away
/// `hidden`, then untaps it with a Pestermite (the lands enter tapped).
fn hide_away(
    land: &OracleId,
    library: &[OracleId],
    hidden: &OracleId,
    battlefield: &[OracleId],
    opponent_hand: &[OracleId],
) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[land.clone(), PESTERMITE])
        .hand(P1, opponent_hand)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P0, battlefield)
        .library(P0, library)
        .unknown_library(P0, 3)
        .unknown_library(P1, 40)
        .build();
    let s = settle(&play_land(&s, P0, land));
    let card = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(hidden))
        .unwrap();
    let s = choose(&s, P0, vec![card]);
    let hideaway = bf(&s, P0, land);
    assert!(s.object(hideaway).unwrap().tapped, "enters tapped");
    // Pestermite untaps it.
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(&s, P0, &PESTERMITE, vec![], Payment::tap(&islands)));
    let s = choose_targets(&s, P0, vec![Target::Object(hideaway)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(!s.object(hideaway).unwrap().tapped);
    (s, hideaway)
}

/// Activates the hideaway land's play ability with `mana` of `color`, and
/// whether the hidden creature then ends up cast.
fn try_play_hidden(s: &GameState, land: ObjectId, color: ManaType, hidden: &OracleId) -> bool {
    let i = ability_index(s, land, "play the exiled card");
    let s = Scenario::new().mana(P0, color, 1).add_to(s);
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    if s.pending.is_none() {
        return false;
    }
    let exiled = s.object(land).unwrap().exiled_with[0];
    let s = cast_from(
        &s,
        P0,
        exiled,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = settle(&s);
    s.find_on_battlefield(P0, hidden).is_some()
}

/// Howltooth Hollow: hideaway; play the exiled card if each player has no
/// cards in hand.
#[test]
fn howltooth_hollow_plays_the_card_when_all_hands_are_empty() {
    let lib = [GRIZZLY_BEARS, FOREST, ISLAND, MOUNTAIN];
    let (s, land) = hide_away(&HOWLTOOTH_HOLLOW, &lib, &GRIZZLY_BEARS, &[], &[]);
    assert!(try_play_hidden(&s, land, ManaType::Black, &GRIZZLY_BEARS));
    let (s, land) = hide_away(&HOWLTOOTH_HOLLOW, &lib, &GRIZZLY_BEARS, &[], &[OPT]);
    assert!(
        !try_play_hidden(&s, land, ManaType::Black, &GRIZZLY_BEARS),
        "an opponent has a card"
    );
}

/// Mosswort Bridge: creatures you control have total power 10 or greater.
#[test]
fn mosswort_bridge_needs_total_power_ten() {
    let lib = [GRIZZLY_BEARS, FOREST, ISLAND, MOUNTAIN];
    let (s, land) = hide_away(
        &MOSSWORT_BRIDGE,
        &lib,
        &GRIZZLY_BEARS,
        &[AXEGRINDER_GIANT, SUNRISE_SOVEREIGN],
        &[],
    );
    assert!(try_play_hidden(&s, land, ManaType::Green, &GRIZZLY_BEARS));
    let (s, land) = hide_away(
        &MOSSWORT_BRIDGE,
        &lib,
        &GRIZZLY_BEARS,
        &[AXEGRINDER_GIANT],
        &[],
    );
    assert!(
        !try_play_hidden(&s, land, ManaType::Green, &GRIZZLY_BEARS),
        "power 6 + 2 (Pestermite)"
    );
}

/// Shelldock Isle: a library has twenty or fewer cards.
#[test]
fn shelldock_isle_needs_a_small_library() {
    let lib = [GRIZZLY_BEARS, FOREST, ISLAND, MOUNTAIN];
    // P0's library has only a handful of cards.
    let (s, land) = hide_away(&SHELLDOCK_ISLE, &lib, &GRIZZLY_BEARS, &[], &[]);
    // P1's library has 40, P0's 6: the condition holds.
    assert!(try_play_hidden(&s, land, ManaType::Blue, &GRIZZLY_BEARS));
}

/// Shelldock Isle: both libraries large means no.
#[test]
fn shelldock_isle_does_nothing_with_large_libraries() {
    let s = Scenario::new()
        .hand(P0, &[SHELLDOCK_ISLE, PESTERMITE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND, MOUNTAIN])
        .unknown_library(P0, 40)
        .unknown_library(P1, 40)
        .build();
    let s = settle(&play_land(&s, P0, &SHELLDOCK_ISLE));
    let card = s.player(P0).library[0];
    let s = choose(&s, P0, vec![card]);
    let land = bf(&s, P0, &SHELLDOCK_ISLE);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(&s, P0, &PESTERMITE, vec![], Payment::tap(&islands)));
    let s = choose_targets(&s, P0, vec![Target::Object(land)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    let i = ability_index(&s, land, "play the exiled card");
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "no play offered");
}

/// Spinerock Knoll: an opponent was dealt 7 or more damage this turn.
#[test]
fn spinerock_knoll_needs_seven_damage_to_an_opponent() {
    let lib = [GRIZZLY_BEARS, FOREST, ISLAND, MOUNTAIN];
    for (spells, played) in [
        (vec![FLAME_JAVELIN, LIGHTNING_BOLT], true),
        (vec![FLAME_JAVELIN], false),
    ] {
        let (s, land) = hide_away(&SPINEROCK_KNOLL, &lib, &GRIZZLY_BEARS, &[], &[]);
        let mut s = s;
        for spell in &spells {
            s = Scenario::new().mana(P0, ManaType::Red, 6).add_to(&s);
            let card = s.find_in_hand(P0, spell);
            if card.is_none() {
                s = Scenario::new()
                    .hand(P0, std::slice::from_ref(spell))
                    .add_to(&s);
            }
            s = settle(&cast(
                &s,
                P0,
                spell,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ));
        }
        assert_eq!(
            try_play_hidden(&s, land, ManaType::Red, &GRIZZLY_BEARS),
            played
        );
    }
}

/// Windbrisk Heights: you attacked with three or more creatures this turn.
#[test]
fn windbrisk_heights_needs_three_attackers() {
    for (n, played) in [(3usize, true), (2, false)] {
        let attackers = [GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT];
        let lib = [GRIZZLY_BEARS, FOREST, ISLAND, MOUNTAIN];
        let (s, land) = hide_away(&WINDBRISK_HEIGHTS, &lib, &GRIZZLY_BEARS, &attackers, &[]);
        let ids: Vec<ObjectId> = vec![
            s.find_all_on_battlefield(P0, &GRIZZLY_BEARS)[0],
            bf(&s, P0, &BEAR_CUB),
            bf(&s, P0, &HILL_GIANT),
        ];
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &ids[..n], P1);
        assert_eq!(
            try_play_hidden(&s, land, ManaType::White, &GRIZZLY_BEARS),
            played,
            "{n} attackers"
        );
    }
}

/// A creature that attacked in two combats counts once (ruling), and
/// creatures of different combats count together.
#[test]
fn windbrisk_heights_counts_each_attacker_once() {
    let again = CardDefinition::sorcery(OracleId::new("test-again"), "Again", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(ObjectFilter::creature().you_control())),
            Effect::additional_combat_and_main_phase(),
        ]),
    );
    for (second, played) in [(vec![0, 1], false), (vec![2], true)] {
        let attackers = [GIANT_SPIDER, BEAR_CUB, HILL_GIANT];
        let lib = [GRIZZLY_BEARS, FOREST, ISLAND, MOUNTAIN];
        let (s, land) = hide_away(&WINDBRISK_HEIGHTS, &lib, &GRIZZLY_BEARS, &attackers, &[]);
        let s = Scenario::new().card_in_hand(P0, again.clone()).add_to(&s);
        let ids = attackers.map(|c| bf(&s, P0, &c));
        let s = attack(&to_declare_attackers(&s), P0, &ids[..2], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        let card = s.find_in_hand_named(P0, "Again").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let second: Vec<ObjectId> = second.iter().map(|i| ids[*i]).collect();
        let s = attack(&to_declare_attackers(&s), P0, &second, P1);
        assert_eq!(
            try_play_hidden(&s, land, ManaType::White, &GRIZZLY_BEARS),
            played
        );
    }
}

/// Windbrisk Heights with its hideaway ability triggered twice: "the exiled
/// card" is each card exiled (607.3), so both may be played.
#[test]
fn windbrisk_heights_plays_each_card_it_hid() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[ELESH_NORN_MOTHER_OF_MACHINES, GRIZZLY_BEARS, GRIZZLY_BEARS],
        )
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[WINDBRISK_HEIGHTS])
        .library(P0, &[LLANOWAR_ELVES; 4])
        .library(P0, &[MEMNITE; 4])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let mut s = play_land(&s, P0, &WINDBRISK_HEIGHTS);
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(_) => choose(&s, P0, vec![s.player(P0).library[0]]),
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.exile.len(), 2);
    let s = to_next_turn(&to_next_turn(&s));
    let attackers: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.power(*id).is_some())
        .collect();
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    let heights = bf(&s, P0, &WINDBRISK_HEIGHTS);
    let i = ability_index(&s, heights, "play the exiled card");
    let plains = Payment::tap(&[bf(&s, P0, &PLAINS)]);
    let mut s = resolve_top(&activate(&s, P0, heights, i, vec![], plains).unwrap());
    s = choose(&s, P0, vec![exiled(&s, &LLANOWAR_ELVES)]);
    for card in [&LLANOWAR_ELVES, &MEMNITE] {
        let free = Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        };
        s = cast_from(&s, P0, exiled(&s, card), vec![], free).unwrap();
    }
    let s = resolve_stack(&s);
    assert!(s.exile.is_empty());
}
