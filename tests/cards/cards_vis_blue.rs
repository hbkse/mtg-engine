//! Visions (VIS): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().phased_out.is_some()
}

/// Turn `turn`'s upkeep, with its triggers on the stack.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

/// Alone, it phases itself back out.
#[test]
fn shimmering_efreet_phases_out_a_creature_as_it_phases_in() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIMMERING_EFREET])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let id = s.find_on_battlefield(P0, &SHIMMERING_EFREET).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(!phased_out(&s, id));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(phased_out(&s, bear));
}

#[test]
fn time_and_tide_swaps_the_phased_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SANDBAR_CROCODILE])
        .battlefield(P1, &[SANDBAR_CROCODILE, BEAR_CUB])
        .hand(P0, &[TIME_AND_TIDE])
        .turn(2)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let mine = s.find_on_battlefield(P0, &SANDBAR_CROCODILE).unwrap();
    let theirs = s.find_on_battlefield(P1, &SANDBAR_CROCODILE).unwrap();
    // P1's untap step phased theirs out.
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, theirs) && !phased_out(&s, mine));
    let s = act(&s, GameAction::pass(P1));
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = resolve_top(&cast(&s, P0, &TIME_AND_TIDE, vec![], Payment::from_pool()));
    assert!(!phased_out(&s, theirs) && phased_out(&s, mine));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn vision_charm_turns_one_land_type_into_a_basic_one() {
    let s = Scenario::new()
        .battlefield(P0, &[DESERT, ISLAND])
        .battlefield(P1, &[DESERT, BASALT_MONOLITH])
        .hand(P0, &[VISION_CHARM, VISION_CHARM])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let types = |s: &GameState, p, id: &OracleId| {
        s.characteristics(s.find_on_battlefield(p, id).unwrap())
            .unwrap()
            .subtypes
    };
    let monolith = s.find_on_battlefield(P1, &BASALT_MONOLITH).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &VISION_CHARM,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let s = name(&s, P0, "Desert");
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Desert".into()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = name(&s, P0, "Swamp");
    assert_eq!(types(&s, P0, &DESERT), vec!["Swamp".to_string()]);
    assert_eq!(types(&s, P1, &DESERT), vec!["Swamp".to_string()]);
    assert_eq!(types(&s, P0, &ISLAND), vec!["Island".to_string()]);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &VISION_CHARM,
        vec![Target::Object(monolith)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(phased_out(&s, monolith));
}

/// Three Wishes: three cards exiled face down that you alone see and may
/// play until your next turn; those left go to the graveyard at your upkeep.
#[test]
fn three_wishes_lets_its_cards_be_played_until_your_next_turn() {
    let s = pool_for(Scenario::new(), P0, "{1}{U}{U}")
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[THREE_WISHES])
        .library(P0, &[ISLAND, SHOCK, HILL_GIANT, ISLAND, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &THREE_WISHES, vec![], Payment::from_pool()));
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);
    let card = |s: &GameState, c: &OracleId| {
        exiled_owned_by(s, P0)
            .into_iter()
            .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(c))
    };
    let shock = card(&s, &SHOCK).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    let land = card(&s, &ISLAND).unwrap();
    let s = apply(
        &s,
        GameAction::play_land(P0, land).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = resolve_stack(&s);
    assert!(exiled_owned_by(&s, P0).is_empty());
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Hill Giant")
    );
}

/// Dream Tides: no creature untaps in the untap step; at each upkeep that
/// player may pay {2} for each tapped nongreen creature they choose.
#[test]
fn dream_tides_sells_untapping() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_TIDES])
        .battlefield(P1, &[ISLAND, ISLAND])
        .battlefield_tapped(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let islands = s.permanents_controlled_by(P1)[..2].to_vec();
    let find = |c: &OracleId| s.find_on_battlefield(P1, c).unwrap();
    let (giant, bears) = (find(&HILL_GIANT), find(&GRIZZLY_BEARS));
    let tapped = |s: &GameState, id| s.object(id).unwrap().tapped;
    let s = resolve_top(&upkeep_of(&s, 2));
    assert!(tapped(&s, giant) && tapped(&s, bears));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "green"
    );
    let s = choose(&s, P1, vec![giant]);
    let paid = pay(&s, P1, Some(Payment::tap(&islands)));
    assert!(!tapped(&paid, giant) && tapped(&paid, bears));
    assert!(tapped(&pay(&s, P1, None), giant));
}

/// Knight of the Mists: unless {U} is paid the target Knight is destroyed,
/// itself if it's the only one.
#[test]
fn knight_of_the_mists_kills_a_knight() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}{U}")
        .hand(P0, &[KNIGHT_OF_THE_MISTS])
        .battlefield(P1, &[WHITE_KNIGHT])
        .build();
    let theirs = s.find_on_battlefield(P1, &WHITE_KNIGHT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KNIGHT_OF_THE_MISTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(pay(&s, P0, None).object(theirs).is_none());
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert!(paid.object(theirs).is_some());
}

/// Teferi's Realm: the player whose upkeep it is chooses which kind of
/// nontoken permanent phases out, whoever controls them.
#[test]
fn teferis_realm_phases_out_a_kind() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERIS_REALM, HILL_GIANT, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let all: Vec<ObjectId> = [P0, P1]
        .iter()
        .flat_map(|p| s.permanents_controlled_by(*p))
        .collect();
    let s = resolve_top(&upkeep_of(&s, 2));
    let gone = |i| {
        let s = option(&s, P1, i);
        all.iter().map(|id| phased_out(&s, *id)).collect::<Vec<_>>()
    };
    assert_eq!(gone(0), [false; 5]);
    assert_eq!(gone(1), [false, true, false, true, false]);
    assert_eq!(gone(2), [false, false, true, false, true]);
    assert_eq!(gone(3), [true, false, false, false, false]);
}
