//! Weatherlight (WTH), colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Exiles the bottom card (the first put there) of the target player's
/// graveyard only; nothing from an empty one. Then any card, for a card.
#[test]
fn phyrexian_furnace_exiles_the_bottom_card() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_FURNACE])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS, SWAMP, SAVANNAH_LIONS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let furnace = s.find_on_battlefield(P0, &PHYREXIAN_FURNACE).unwrap();
    let at = |s: &GameState, player| {
        let targets = vec![Target::Player(player)];
        resolve_top(&activate(s, P0, furnace, 0, targets, Payment::default()).unwrap())
    };
    let exiled = at(&s, P1);
    let names = |s: &GameState, ids: &[ObjectId]| -> Vec<String> {
        ids.iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect()
    };
    assert_eq!(names(&exiled, &exiled.exile), ["Grizzly Bears"]);
    assert_eq!(
        names(&exiled, &exiled.player(P1).graveyard),
        ["Swamp", "Savannah Lions"]
    );
    assert_eq!(exiled.player(P0).graveyard.len(), 1);

    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let targets = vec![Target::Object(lions)];
    let s = resolve_top(&activate(&s, P0, furnace, 1, targets, Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &PHYREXIAN_FURNACE).is_some());
}

/// Mana Web: "Whenever a land an opponent controls is tapped for mana, tap
/// all lands that player controls that could produce any type of mana that
/// land could produce." Rulings: any of its mana abilities counts, not only
/// the one used; the lands tapped produce nothing; it can be responded to.
#[test]
fn mana_web_taps_lands_that_share_a_type() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MANA_WEB, ISLAND])
        .battlefield(P1, &[STEAM_VENTS, ISLAND, MOUNTAIN, FOREST])
        .build();
    let land = |s: &GameState, p, card: &OracleId| s.find_on_battlefield(p, card).unwrap();
    let vents = land(&s, P1, &STEAM_VENTS);
    let s = activate_for_mana(&s, P1, vents, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.stack.len(), 1);
    // In response, the Mountain is tapped for mana (another trigger).
    let mountain = land(&s, P1, &MOUNTAIN);
    let responded = activate(&s, P1, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(responded.player(P1).mana_pool.total(), 2);
    let s = resolve_top(&s);
    let tapped = |p, card: &OracleId| s.object(land(&s, p, card)).unwrap().tapped;
    assert!(tapped(P1, &ISLAND) && tapped(P1, &MOUNTAIN));
    assert!(!tapped(P1, &FOREST) && !tapped(P0, &ISLAND));
    assert_eq!(s.player(P1).mana_pool.total(), 1);
}

/// Mana Web doesn't trigger on its controller's own lands.
#[test]
fn mana_web_ignores_its_controllers_lands() {
    let s = Scenario::new().battlefield(P0, &[MANA_WEB, ISLAND]).build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = activate(&s, P0, island, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
}

/// Phyrexian Furnace looks at the order: lands sacrificed for a Lotus Vale
/// a spell returns go below that spell (608.2n), in their owner's order.
#[test]
fn phyrexian_furnace_and_lands_sacrificed_for_a_returned_lotus_vale() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_FURNACE, FOREST, SWAMP])
        .graveyard(P0, &[LOTUS_VALE])
        .hand(P0, &[SPLENDID_RECLAMATION])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPLENDID_RECLAMATION,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::OrderGraveyardCards { cards, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    let s = choose(&s, P0, cards);
    let names: Vec<_> = s
        .player(P0)
        .graveyard
        .iter()
        .map(|id| face_name(&s, *id))
        .collect();
    assert_eq!(names.last().unwrap(), "Splendid Reclamation");
    assert_eq!(names.len(), 3);
}

/// Bösium Strip: until end of turn the top card of your graveyard may be
/// cast if it's an instant or sorcery, then the next one; each is exiled.
#[test]
fn bosium_strip_casts_from_the_top_of_your_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[BOSIUM_STRIP])
        .graveyard(P0, &[SHOCK, SHOCK])
        .build();
    let strip = s.find_on_battlefield(P0, &BOSIUM_STRIP).unwrap();
    let yard = s.player(P0).graveyard.clone();
    let go =
        |s: &GameState, id| cast_from(s, P0, id, vec![Target::Player(P1)], Payment::from_pool());
    assert!(yard.iter().all(|id| go(&s, *id).is_err()));
    let s = resolve_top(&activate(&s, P0, strip, 0, vec![], Payment::from_pool()).unwrap());
    let castable: Vec<ObjectId> = yard
        .iter()
        .copied()
        .filter(|id| go(&s, *id).is_ok())
        .collect();
    assert_eq!(castable.len(), 1, "only the top card");
    let s = resolve_top(&go(&s, castable[0]).unwrap());
    let other = *yard.iter().find(|id| **id != castable[0]).unwrap();
    let s = resolve_top(&go(&s, other).unwrap());
    assert_eq!(s.player(P1).life, 16);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
}

/// Well of Knowledge: any player, but only in their own draw step.
#[test]
fn well_of_knowledge_serves_the_drawing_player() {
    let s = Scenario::new()
        .battlefield(P0, &[WELL_OF_KNOWLEDGE, FOREST, FOREST])
        .battlefield(P1, &[FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let well = s.find_on_battlefield(P0, &WELL_OF_KNOWLEDGE).unwrap();
    let go = |s: &GameState, p| {
        let lands = s.find_all_on_battlefield(p, &FOREST);
        activate(s, p, well, 0, vec![], Payment::tap(&lands))
    };
    assert!(go(&s, P0).is_err());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    let drawn = resolve_top(&go(&s, P1).unwrap());
    assert_eq!(drawn.player(P1).hand.len(), 2);
    assert!(go(&act(&s, GameAction::pass(P1)), P0).is_err());
}

/// Thran Tome: the opponent bins one of three revealed cards and you draw
/// the other two.
#[test]
fn thran_tome_draws_what_the_opponent_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[THRAN_TOME])
        .mana(P0, ManaType::Colorless, 5)
        .library(P0, &[SHOCK, FOREST, HILL_GIANT, ISLAND])
        .build();
    let tome = s.find_on_battlefield(P0, &THRAN_TOME).unwrap();
    let top = s.player(P0).library.clone();
    let s = activate(
        &s,
        P0,
        tome,
        0,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = choose(&resolve_top(&s), P1, vec![top[2]]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some() && s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library, top[3..]);
}
