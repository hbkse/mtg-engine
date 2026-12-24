//! Behaviour tests for the blue cards whose first printing in scope is in
//! Jumpstart (JMP): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Casts the card from hand with the pool and resolves the stack (its enters
/// triggers with it) until a decision is asked for.
fn cast_all(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Archaeomender: "return target artifact card from your graveyard to your
/// hand."
#[test]
fn archaeomender_returns_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[ARCHAEOMENDER])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .graveyard(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast_all(&s, &ARCHAEOMENDER, vec![]);
    let target = |t: ObjectId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(t)],
    };
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &ORNITHOPTER).unwrap();
    let s = match s.pending {
        Some(_) => {
            assert!(apply(&s, target(bears), &ApplyFlags::NONE).is_err());
            assert!(apply(&s, target(theirs), &ApplyFlags::NONE).is_err());
            act(&s, target(s.find_in_graveyard(P0, &SOL_RING).unwrap()))
        }
        None => s,
    };
    assert!(resolve_stack(&s).find_in_hand(P0, &SOL_RING).is_some());
}

/// Inniaz, the Gale Force: attacking flyers get +1/+1.
#[test]
fn inniaz_lifts_attacking_flyers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INNIAZ_THE_GALE_FORCE, GRIZZLY_BEARS, AIR_ELEMENTAL])
        .mana(P0, ManaType::White, 3)
        .build();
    let inniaz = bf(&s, P0, &INNIAZ_THE_GALE_FORCE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[inniaz, bears], P1);
    assert!(s.stack.is_empty(), "two attackers, one of them flying");
    let s = use_ability(
        &s,
        P0,
        &INNIAZ_THE_GALE_FORCE,
        "Attacking creatures",
        vec![],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, inniaz), (5, 5));
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &AIR_ELEMENTAL)), (4, 4));
}

/// "Whenever three or more creatures you control with flying attack, each
/// player gains control of a nonland permanent of your choice controlled by
/// the player to their right": with two players, an exchange, for good.
#[test]
fn inniaz_exchanges_two_permanents() {
    let position = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(
                P0,
                &[INNIAZ_THE_GALE_FORCE, AIR_ELEMENTAL, STORM_CROW, SOL_RING],
            )
            .battlefield(P1, theirs)
            .unknown_library(P1, 3)
            .build();
        let flyers = [INNIAZ_THE_GALE_FORCE, AIR_ELEMENTAL, STORM_CROW].map(|c| bf(&s, P0, &c));
        resolve_top(&attack(&s, P0, &flyers, P1))
    };
    let s = position(&[GRIZZLY_BEARS, HILL_GIANT, FOREST]);
    let ring = bf(&s, P0, &SOL_RING);
    let s = choose(&s, P0, vec![ring]);
    let forest = bf(&s, P1, &FOREST);
    let pick = |what: ObjectId| GameAction::ChooseObjects {
        player: P0,
        objects: vec![what],
    };
    assert!(apply(&s, pick(forest), &ApplyFlags::NONE).is_err());
    let s = act(&s, pick(bf(&s, P1, &HILL_GIANT)));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // Nothing to take: yours changes hands all the same.
    let s = position(&[FOREST]);
    let crow = bf(&s, P0, &STORM_CROW);
    let s = choose(&s, P0, vec![crow]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &STORM_CROW).is_some());
    assert_eq!(s.object(crow).unwrap().attacking, None, "506.4");
}

/// Ormos, Archive Keeper: discards three cards with different names, draws
/// what's left of the library, then grows for each draw that remains.
#[test]
fn ormos_grows_instead_of_drawing_from_an_empty_library() {
    let s = Scenario::new()
        .battlefield(P0, &[ORMOS_ARCHIVE_KEEPER])
        .hand(P0, &[FOREST, FOREST, SHOCK, ISLAND])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let ormos = bf(&s, P0, &ORMOS_ARCHIVE_KEEPER);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let i = ability_index(&s, ormos, "Draw five cards");
    let discarding = |cards: &[ObjectId]| {
        activate(
            &s,
            P0,
            ormos,
            i,
            vec![],
            Payment {
                additional: cards.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
                ..Payment::from_pool()
            },
        )
    };
    assert!(discarding(&[forests[0], forests[1], shock]).is_err());
    assert!(discarding(&[forests[0], shock]).is_err());
    let s = resolve_top(&discarding(&[forests[0], shock, island]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(plus_ones(&s, ormos), 10, "two draws replaced");
    let s = act(&s, GameAction::pass(P0));
    assert!(!s.is_finished(), "it never drew from an empty library");
}

/// Scholar of the Lost Trove: casts an instant, sorcery, or artifact card
/// from your graveyard for free, and exiles only the instant or sorcery.
#[test]
fn scholar_of_the_lost_trove_recasts_a_card() {
    let s = Scenario::new()
        .hand(P0, &[SCHOLAR_OF_THE_LOST_TROVE])
        .graveyard(P0, &[SHOCK, SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = cast_all(&s, &SCHOLAR_OF_THE_LOST_TROVE, vec![]);
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let target = |t: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(t)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(bears).is_err());
    let cast_it = |t: ObjectId, targets: Vec<Target>| {
        let s = resolve_top(&target(t).unwrap());
        resolve_stack(&cast_from(&s, P0, t, targets, free()).unwrap())
    };
    let shocked = cast_it(shock, vec![Target::Player(P1)]);
    assert_eq!(shocked.player(P1).life, 18);
    exiled(&shocked, &SHOCK);
    let ringed = cast_it(ring, vec![]);
    let ring = bf(&ringed, P0, &SOL_RING);
    let smash = CardDefinition::instant(OracleId::new("test-smash"), "Smash", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    );
    let ringed = Scenario::new().card_in_hand(P0, smash).add_to(&ringed);
    let smash = ringed.find_in_hand_named(P0, "Smash").unwrap();
    let s2 = cast_from(&ringed, P0, smash, vec![obj(ring)], Payment::default()).unwrap();
    assert!(resolve_top(&s2).find_in_graveyard(P0, &SOL_RING).is_some());
}
