//! Behaviour tests for the green Weatherlight (WTH) cards: each test puts the card in
//! a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Liege of the Hollows: when it dies each player pays any amount of mana,
/// and gets that many Squirrels.
#[test]
fn liege_of_the_hollows_sells_squirrels_to_everyone() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}")
        .hand(P0, &[TERROR])
        .battlefield(P0, &[LIEGE_OF_THE_HOLLOWS, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .build();
    let liege = s.find_on_battlefield(P0, &LIEGE_OF_THE_HOLLOWS).unwrap();
    let mine: Vec<ObjectId> = s.permanents_controlled_by(P0)[1..].to_vec();
    let theirs = s.permanents_controlled_by(P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![Target::Object(liege)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let squirrels = |s: &GameState, p| {
        s.permanents_controlled_by(p)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Squirrel Token")
            .count()
    };
    let s = pay(&s, P0, Some(Payment::tap(&mine[..2]).times(2)));
    assert_eq!(squirrels(&s, P0), 0, "created after both have paid");
    let both = pay(&s, P1, Some(Payment::tap(&theirs).times(3)));
    assert_eq!((squirrels(&both, P0), squirrels(&both, P1)), (2, 3));
    let one = pay(&s, P1, None);
    assert_eq!((squirrels(&one, P0), squirrels(&one, P1)), (2, 0));
}

/// Choking Vines: only in the declare blockers step; X attackers become
/// blocked and are dealt 1.
#[test]
fn choking_vines_block_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[CHOKING_VINES])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let lands = s.permanents_controlled_by(P0);
    let vines = s.find_in_hand(P0, &CHOKING_VINES).unwrap();
    let go = |s: &GameState| {
        let action = GameAction::cast(P0, vines)
            .x(1)
            .targets(vec![Target::Object(air)])
            .payment(Payment::tap(&lands))
            .build();
        apply(s, action, &ApplyFlags::NONE)
    };
    let s = act(&attack(&s, P1, &[air], P0), GameAction::pass(P1));
    assert!(go(&s).is_err());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let s = resolve_top(&go(&s).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(air).unwrap().damage, 1);
    assert_eq!(s.player(P0).life, 20);
}

/// Veteran Explorer: each player searches their own library, and gets the
/// lands under their own control.
#[test]
fn veteran_explorer_ramps_both_players() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_EXPLORER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST, SHOCK, FOREST])
        .library(P1, &[ISLAND, SHOCK])
        .build();
    let it = s.find_on_battlefield(P0, &VETERAN_EXPLORER).unwrap();
    let forests: Vec<ObjectId> = [0, 2].map(|i| s.player(P0).library[i]).to_vec();
    let island = s.player(P1).library[0];
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(it)],
        Payment::from_pool(),
    ));
    let s = choose(&option(&s, P0, 1), P0, forests);
    // Rules 101.4, 608.2e: they enter once each player has searched or not.
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert!(!log_names(&s, P1, "Forest"));
    let no = option(&s, P1, 0);
    assert_eq!(no.find_all_on_battlefield(P0, &FOREST).len(), 2);
    assert!(no.permanents_controlled_by(P1).is_empty() && no.pending.is_none());
    let s = choose(&option(&s, P1, 1), P1, vec![island]);
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 2);
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Sylvan Hierophant: it's exiled and another creature card comes back; the
/// Hierophant itself is no legal target.
#[test]
fn sylvan_hierophant_trades_itself_for_another() {
    let play = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SYLVAN_HIEROPHANT])
            .graveyard(P0, graveyard)
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build();
        let it = s.find_on_battlefield(P0, &SYLVAN_HIEROPHANT).unwrap();
        let to = vec![Target::Object(it)];
        resolve_top(&cast(&s, P0, &SHOCK, to, Payment::from_pool()))
    };
    let s = play(&[GRIZZLY_BEARS]);
    let s = if s.pending.is_some() {
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SYLVAN_HIEROPHANT).is_none());
    let alone = resolve_stack(&play(&[]));
    assert!(alone.pending.is_none() && alone.player(P0).hand.is_empty());
    assert!(alone.find_in_graveyard(P0, &SYLVAN_HIEROPHANT).is_some());
}
