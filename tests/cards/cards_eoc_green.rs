//! Edge of Eternities Commander (EOC) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

fn eocg_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Baloth Prime: enters tapped with six stun counters; each land you
/// sacrifice makes a tapped 4/4 Beast and untaps it (a stun counter less).
#[test]
fn baloth_prime_wakes_as_lands_are_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[BALOTH_PRIME])
        .battlefield(P0, &[FOREST, SOL_RING])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = play(&s, P0, &BALOTH_PRIME, vec![]);
    let id = bf(&s, P0, &BALOTH_PRIME);
    let stun = CounterKind::Named("stun".into());
    assert!(s.object(id).unwrap().tapped);
    assert_eq!(s.object(id).unwrap().counter(&stun), 6);
    let i = ability_index(&s, id, "You gain 2 life");
    let forest = bf(&s, P0, &FOREST);
    let s = activate(&s, P0, id, i, vec![], sacrificing(forest)).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(s.object(id).unwrap().tapped);
    assert_eq!(s.object(id).unwrap().counter(&stun), 5);
    let beast = eocg_named(&s, P0, "Beast Token")[0];
    assert!(s.object(beast).unwrap().tapped);
    assert_eq!(pt(&s, beast), (4, 4));
}

/// Baloth Prime: with no stun counters it untaps, and another permanent
/// sacrificed does nothing.
#[test]
fn baloth_prime_untaps_without_stun_counters() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BALOTH_PRIME])
        .battlefield(P0, &[FOREST, ZURAN_ORB, ALTAR_OF_DEMENTIA, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let id = bf(&s, P0, &BALOTH_PRIME);
    let altar = bf(&s, P0, &ALTAR_OF_DEMENTIA);
    let i = ability_index(&s, altar, "Sacrifice");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let to = vec![Target::Player(P1)];
    let s = activate(&s, P0, altar, i, to, sacrificing(bears)).unwrap();
    assert_eq!(s.stack.len(), 1);
    let orb = bf(&s, P0, &ZURAN_ORB);
    let i = ability_index(&s, orb, "Sacrifice");
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_stack(&activate(&s, P0, orb, i, vec![], sacrificing(forest)).unwrap());
    assert!(!s.object(id).unwrap().tapped);
}

fn broodship(charges: u32) -> GameState {
    Scenario::new()
        .battlefield(P0, &[EXPLORATION_BROODSHIP, FOREST, MOUNTAIN, SOL_RING])
        .counters(P0, &EXPLORATION_BROODSHIP, charge(), charges)
        .graveyard(P0, &[GRIZZLY_BEARS, ORNITHOPTER, SHOCK, SWAMP])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

/// Exploration Broodship at 3+: an additional land a turn.
#[test]
fn exploration_broodship_plays_another_land() {
    let lands = |s: GameState| {
        let mut s = s;
        let mut n = 0;
        while let Some(id) = s.find_in_hand(P0, &FOREST) {
            match apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE) {
                Ok(next) => s = next,
                Err(_) => break,
            }
            n += 1;
        }
        n
    };
    assert_eq!(lands(broodship(2)), 1);
    assert_eq!(lands(broodship(3)), 2);
}

/// Exploration Broodship at 8+: a flying 4/4, and one permanent spell from
/// your graveyard each of your turns, sacrificing a land as well.
#[test]
fn exploration_broodship_casts_from_the_graveyard_once() {
    let from_graveyard = |s: &GameState, card: &OracleId, targets, payment| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        cast_from(s, P0, id, targets, payment)
    };
    let seven = broodship(7);
    let forest = |s: &GameState| bf(s, P0, &FOREST);
    let pay = |s: &GameState| sacrificing(forest(s));
    assert!(from_graveyard(&seven, &GRIZZLY_BEARS, vec![], pay(&seven)).is_err());

    let s = broodship(8);
    let ship = bf(&s, P0, &EXPLORATION_BROODSHIP);
    assert_eq!(pt(&s, ship), (4, 4));
    assert!(s.has_keyword(ship, Keyword::Flying));
    let bears = |payment| from_graveyard(&s, &GRIZZLY_BEARS, vec![], payment);
    assert!(bears(Payment::from_pool()).is_err(), "a land too");
    assert!(bears(sacrificing(bf(&s, P0, &SOL_RING))).is_err());
    let shock = vec![Target::Player(P1)];
    assert!(from_graveyard(&s, &SHOCK, shock, pay(&s)).is_err());
    let t = bears(pay(&s)).unwrap();
    assert!(t.find_on_battlefield(P0, &FOREST).is_none());
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let mountain = sacrificing(bf(&t, P0, &MOUNTAIN));
    assert!(
        from_graveyard(&t, &ORNITHOPTER, vec![], mountain).is_err(),
        "once a turn"
    );
}

/// Exploration Broodship: an Adventure isn't a permanent spell.
#[test]
fn exploration_broodship_casts_no_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPLORATION_BROODSHIP, FOREST])
        .counters(P0, &EXPLORATION_BROODSHIP, charge(), 8)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[MURDEROUS_RIDER_SWIFT_END])
        .mana(P0, ManaType::Black, 3)
        .build();
    let rider = s.find_in_graveyard(P0, &MURDEROUS_RIDER_SWIFT_END).unwrap();
    let land = || sacrificing(bf(&s, P0, &FOREST));
    let bears = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    assert!(cast_adventure(&s, P0, rider, bears, land()).is_err());
    assert!(cast_from(&s, P0, rider, vec![], land()).is_ok());
}

/// Horizon Explorer: a land that would enter tapped enters untapped, and
/// attacking a player makes a Lander, once.
#[test]
fn horizon_explorer_untaps_lands_and_lands_landers() {
    let s = Scenario::new()
        .battlefield(P0, &[HORIZON_EXPLORER, GRIZZLY_BEARS])
        .hand(P0, &[GLITTERING_MASSIF])
        .build();
    // The ruling: you choose the order, so it may enter either way.
    let card = s.find_in_hand(P0, &GLITTERING_MASSIF).unwrap();
    let play = GameAction::play_land(P0, card).build();
    let tapped = |s: &GameState| s.object(bf(s, P0, &GLITTERING_MASSIF)).unwrap().tapped;
    let first = act(&s, play.clone());
    assert_eq!(first.replacement_choices.len(), 1);
    let other = ReplacementOrder {
        choice: 0,
        order: vec![1, 0],
    };
    let s = act(&s, play.replacement_order(vec![other]));
    assert_ne!(tapped(&first), tapped(&s));
    let both = [bf(&s, P0, &HORIZON_EXPLORER), bf(&s, P0, &GRIZZLY_BEARS)];
    let s = attack(&to_declare_attackers(&s), P0, &both, P1);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(eocg_named(&resolve_top(&s), P0, "Lander Token").len(), 1);
}

/// Horizon Explorer: attacking only a planeswalker isn't attacking a player.
#[test]
fn horizon_explorer_wants_a_player_attacked() {
    let s = Scenario::new()
        .battlefield(P0, &[HORIZON_EXPLORER])
        .permanent(P1, test_jace())
        .step(Step::DeclareAttackers)
        .build();
    let jace = s.permanents().find(|o| o.controller == P1).unwrap().id;
    let attackers = vec![AttackDeclaration {
        attacker: bf(&s, P0, &HORIZON_EXPLORER),
        target: AttackTarget::Planeswalker(jace),
    }];
    let s = act(&s, GameAction::declare_attackers(P0, attackers).build());
    assert!(s.stack.is_empty());
}

/// Baloth Prime's ruling: sacrificed at the same time as lands, it triggers
/// for each of them.
#[test]
fn baloth_prime_sees_lands_sacrificed_with_it() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BALOTH_PRIME, FOREST, FOREST, SOL_RING, SOL_RING, SOL_RING],
        )
        .hand(P0, &[RAZIAS_PURIFICATION])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let rings: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Sol Ring")
        .map(|o| o.id)
        .collect();
    let s = choose(&play(&s, P0, &RAZIAS_PURIFICATION, vec![]), P0, rings);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(eocg_named(&s, P0, "Beast Token").len(), 2);
}
