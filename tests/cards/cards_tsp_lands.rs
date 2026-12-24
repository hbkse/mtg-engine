//! Behaviour tests for the Time Spiral (TSP) lands: each test plays or
//! taps the card and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn luck() -> CounterKind {
    CounterKind::Named("luck".into())
}

/// Gemstone Caverns: "If this card is in your opening hand and you're not
/// the starting player, you may begin the game with Gemstone Caverns on
/// the battlefield with a luck counter on it. If you do, exile a card from
/// your hand. {T}: Add {C}. If Gemstone Caverns has a luck counter on it,
/// instead add one mana of any color." Rulings: the starting player takes
/// their opening-hand actions first; only the player who isn't starting
/// may use it.
#[test]
fn gemstone_caverns_begins_the_game_with_luck_and_exiles_a_card() {
    let mut deck1: Vec<OracleId> = vec![GEMSTONE_CAVERNS];
    deck1.extend(vec![FOREST; 20]);
    let mut deck0: Vec<OracleId> = vec![GEMSTONE_CAVERNS];
    deck0.extend(vec![FOREST; 20]);
    // P0 is the starting player: only P1 is asked.
    let g = Game::new(&deck0, &deck1);
    let Some(Decision::OpeningHand {
        player, candidates, ..
    }) = g.s.pending.clone()
    else {
        panic!("{:?}", g.s.pending);
    };
    assert_eq!(player, P1, "not the starting player");
    let s = choose(&g.s, P1, candidates);
    let caverns = s.find_on_battlefield(P1, &GEMSTONE_CAVERNS).unwrap();
    assert_eq!(s.object(caverns).unwrap().counter(&luck()), 1);
    let Some(Decision::OpeningHand {
        candidates,
        exiling_for,
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(exiling_for.len(), 1);
    let s = choose(&s, P1, vec![candidates[0]]);
    assert_eq!(
        s.player(P1).hand.len(),
        5,
        "seven, less the land and the exiled card"
    );
    assert_eq!(s.exile.len(), 1);
    assert!(s.find_in_hand(P0, &GEMSTONE_CAVERNS).is_some());

    // With its luck counter it taps for any color (once P1 has priority).
    let s = act(&s, GameAction::pass(P0));
    let s = apply(
        &s,
        GameAction::activate(P1, caverns, 1)
            .mana_choice(ManaType::Blue)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Blue), 1);
}

/// Gemstone Caverns: without a luck counter, it taps for {C}.
#[test]
fn gemstone_caverns_without_luck_adds_colorless() {
    let s = Scenario::new().battlefield(P0, &[GEMSTONE_CAVERNS]).build();
    let caverns = s.find_on_battlefield(P0, &GEMSTONE_CAVERNS).unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, caverns, 1).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

// ----- Time Spiral lands: Academy Ruins to Vesuva -----

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn storage_counter() -> CounterKind {
    CounterKind::Named("storage".into())
}

/// Academy Ruins: "{1}{U}, {T}: Put target artifact card from your graveyard
/// on top of your library."
#[test]
fn academy_ruins_puts_an_artifact_on_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[ACADEMY_RUINS])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let ruins = bf(&s, P0, &ACADEMY_RUINS);
    let creature = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, ruins, "artifact card from your graveyard");
    assert!(
        activate(
            &s,
            P0,
            ruins,
            i,
            vec![Target::Object(creature)],
            Payment::from_pool()
        )
        .is_err(),
        "only artifact cards"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ruins,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_none());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Sol Ring");
}

/// The storage lands: "{1}, {T}: Put a storage counter on this land"; "{1},
/// Remove X storage counters from this land: Add X mana in any combination
/// of [their two colors]".
#[test]
fn storage_lands_store_and_release_mana() {
    for (land, _colors) in [
        (CALCIFORM_POOLS, [ManaType::White, ManaType::Blue]),
        (DREADSHIP_REEF, [ManaType::Blue, ManaType::Black]),
        (FUNGAL_REACHES, [ManaType::Red, ManaType::Green]),
        (MOLTEN_SLAGHEAP, [ManaType::Black, ManaType::Red]),
        (SALTCRUSTED_STEPPE, [ManaType::Green, ManaType::White]),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let id = bf(&s, P0, &land);
        let i = ability_index(&s, id, "storage counter on this land");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.object(id).unwrap().counter(&storage_counter()), 1);
        assert!(s.object(id).unwrap().tapped);
    }
}

/// The storage lands: removing X counters adds X mana in any combination of
/// their two colors (here {1} plus two counters: one of each).
#[test]
fn storage_lands_add_x_mana_in_any_combination() {
    for (land, colors) in [
        (CALCIFORM_POOLS, [ManaType::White, ManaType::Blue]),
        (DREADSHIP_REEF, [ManaType::Blue, ManaType::Black]),
        (FUNGAL_REACHES, [ManaType::Red, ManaType::Green]),
        (MOLTEN_SLAGHEAP, [ManaType::Black, ManaType::Red]),
        (SALTCRUSTED_STEPPE, [ManaType::Green, ManaType::White]),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .counters(P0, &land, storage_counter(), 3)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let id = bf(&s, P0, &land);
        let mut payment = Payment::from_pool();
        payment.additional = vec![AdditionalCost::ManaCombination {
            source: id,
            ability: 2,
            mana: vec![colors[0], colors[1]],
        }];
        let s = activate_x(&s, P0, id, 2, vec![], payment, 2).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(colors[0]), 1);
        assert_eq!(s.player(P0).mana_pool.get(colors[1]), 1);
        assert_eq!(s.object(id).unwrap().counter(&storage_counter()), 1);
    }
}

/// Flagstones of Trokair: "{T}: Add {W}"; when it's put into a graveyard
/// from the battlefield, you may search for a Plains card and put it onto
/// the battlefield tapped.
#[test]
fn flagstones_of_trokair_fetches_a_plains_when_it_is_destroyed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FLAGSTONES_OF_TROKAIR])
        .hand(P1, &[PLUNDER])
        .library(P0, &[GRIZZLY_BEARS, PLAINS])
        .mana(P1, ManaType::Red, 5)
        .build();
    let flagstones = bf(&s, P0, &FLAGSTONES_OF_TROKAIR);
    let s = cast(
        &s,
        P1,
        &PLUNDER,
        vec![Target::Object(flagstones)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    let s = settle(&s);
    let p = bf(&s, P0, &PLAINS);
    assert!(s.object(p).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FLAGSTONES_OF_TROKAIR).is_some());
}

/// Kher Keep: "{1}{R}, {T}: Create a 0/1 red Kobold creature token named
/// Kobolds of Kher Keep."
#[test]
fn kher_keep_makes_a_kobold() {
    let s = Scenario::new()
        .battlefield(P0, &[KHER_KEEP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let keep = bf(&s, P0, &KHER_KEEP);
    let i = ability_index(&s, keep, "Kobolds of Kher Keep");
    let s = resolve_top(&activate(&s, P0, keep, i, vec![], Payment::from_pool()).unwrap());
    let kobold = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Kobolds of Kher Keep")
        })
        .expect("a token");
    assert!(s.object(kobold).unwrap().card.is_token);
    assert_eq!((s.power(kobold), s.toughness(kobold)), (Some(0), Some(1)));
}

/// Swarmyard: "{T}: Regenerate target Insect, Rat, Spider, or Squirrel."
#[test]
fn swarmyard_regenerates_an_insect() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SWARMYARD, BRASS_GNAT, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let yard = bf(&s, P0, &SWARMYARD);
    let gnat = bf(&s, P0, &BRASS_GNAT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, yard, "Regenerate target");
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(gnat)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            yard,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "a Bear isn't an Insect"
    );
    let s = activate(
        &s,
        P0,
        yard,
        i,
        vec![Target::Object(gnat)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    let gnat = bf(&s, P0, &BRASS_GNAT);
    assert!(s.object(gnat).unwrap().tapped, "regenerated");
}

/// Urza's Factory: "{7}, {T}: Create a 2/2 colorless Assembly-Worker
/// artifact creature token."
#[test]
fn urzas_factory_makes_an_assembly_worker() {
    let s = Scenario::new()
        .battlefield(P0, &[URZAS_FACTORY])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let factory = bf(&s, P0, &URZAS_FACTORY);
    let i = ability_index(&s, factory, "Assembly-Worker");
    let s = resolve_top(&activate(&s, P0, factory, i, vec![], Payment::from_pool()).unwrap());
    let worker = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Assembly-Worker Token")
        })
        .expect("a token");
    assert_eq!((s.power(worker), s.toughness(worker)), (Some(2), Some(2)));
    assert!(
        s.characteristics(worker)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
}

/// Vesuva: you may have it enter tapped as a copy of any land on the
/// battlefield (it copies what's printed, not whether it's tapped).
#[test]
fn vesuva_copies_a_land() {
    let s = Scenario::new()
        .hand(P0, &[VESUVA])
        .battlefield(P1, &[ISLAND])
        .build();
    let island = bf(&s, P1, &ISLAND);
    let s = play_land(&s, P0, &VESUVA);
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let s = choose(&s, P0, vec![island]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let copy = *s
        .battlefield
        .iter()
        .find(|b| s.object(**b).unwrap().owner == P0)
        .unwrap();
    assert_eq!(s.object(copy).unwrap().card.name, "Island");
    assert!(s.object(copy).unwrap().tapped);
}

/// Vesuva: it can also enter untapped as itself (no copy).
#[test]
fn vesuva_may_decline_to_copy() {
    let s = Scenario::new()
        .hand(P0, &[VESUVA])
        .battlefield(P1, &[ISLAND])
        .build();
    let s = play_land(&s, P0, &VESUVA);
    let s = choose(&s, P0, vec![]);
    let v = bf(&s, P0, &VESUVA);
    assert!(!s.object(v).unwrap().tapped);
}
