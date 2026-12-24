//! Behaviour tests for the blue Weatherlight (WTH) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn disrupt_counters_unless_one_is_paid_and_always_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DISRUPT])
        .hand(P1, &[SHOCK, BEAR_CUB])
        .library(P0, &[FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let asked = resolve_top(&cast(
        &s,
        P0,
        &DISRUPT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    // P1 has a land untapped to pay the {1} with.
    let mountain = asked.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let paid = pay(&asked, P1, Some(Payment::tap(&[mountain])));
    assert_eq!(paid.stack.len(), 1);
    assert!(paid.find_in_hand(P0, &FOREST).is_some());
    let declined = pay(&asked, P1, None);
    assert!(declined.stack.is_empty());
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn ertais_familiar_mills_as_it_phases_out_or_leaves() {
    let start = Scenario::new()
        .battlefield(P0, &[ERTAIS_FAMILIAR])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let id = start.find_on_battlefield(P0, &ERTAIS_FAMILIAR).unwrap();
    let upkeep =
        |s: &GameState| advance_until(s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = resolve_stack(&upkeep(&start));
    assert!(s.object(id).unwrap().phased_out.is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    // {U}: it can't phase out until your next upkeep.
    let i = ability_index(&start, id, "can't phase out");
    let s = resolve_top(&activate(&start, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = upkeep(&s);
    assert!(s.object(id).unwrap().phased_out.is_none());
    assert!(s.stack.is_empty());
}

/// Flux: both players choose what to discard before anything is discarded,
/// draw as many, and you draw one more.
#[test]
fn flux_replaces_what_each_player_discards() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}")
        .hand(P0, &[FLUX, SHOCK, SHOCK])
        .hand(P1, &[SHOCK, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let theirs = s.player(P1).hand.clone();
    let s = resolve_top(&cast(&s, P0, &FLUX, vec![], Payment::from_pool()));
    let mine = s.player(P0).hand.clone();
    let s = choose(&s, P0, mine);
    assert_eq!(s.player(P0).hand.len(), 2, "not yet discarded");
    let s = choose(&s, P1, vec![theirs[0]]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (3, 2));
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Ancestral Knowledge: any of the top ten are exiled, the rest ordered.
#[test]
fn ancestral_knowledge_shapes_the_library() {
    let s = pool_for(Scenario::new(), P0, "{1}{U}")
        .hand(P0, &[ANCESTRAL_KNOWLEDGE])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .build();
    let top = s.player(P0).library.clone();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ANCESTRAL_KNOWLEDGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![top[1]]);
    let s = choose(&s, P0, vec![top[2], top[0]]);
    assert_eq!(s.player(P0).library, [top[2], top[0]]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Tolarian Entrancer: at end of combat you gain control of each creature
/// that blocked it, for good.
#[test]
fn tolarian_entrancer_keeps_its_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TOLARIAN_ENTRANCER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let it = s.find_on_battlefield(P0, &TOLARIAN_ENTRANCER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[it], P1));
    let s = block(&s, P1, giant, it);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(s.object(giant).unwrap().controller, P0);
}

/// Teferi's Veil: each attacker of yours phases out at end of combat.
#[test]
fn teferis_veil_hides_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEFERIS_VEIL, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(giant).unwrap().phased_out.is_some());
    assert!(s.object(bears).unwrap().phased_out.is_none());
}

/// Avizoa: +2/+2 once a turn, for your next untap step.
#[test]
fn avizoa_skips_an_untap_step() {
    let s = Scenario::new()
        .battlefield(P0, &[AVIZOA])
        .battlefield_tapped(P0, &[ISLAND])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let it = s.find_on_battlefield(P0, &AVIZOA).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let i = ability_index(&s, it, "+2/+2");
    let go = |s: &GameState| activate(s, P0, it, i, vec![], Payment::default());
    let s = resolve_top(&go(&s).unwrap());
    assert_eq!(s.power(it), Some(4));
    assert!(go(&s).is_err());
    let at =
        |s: &GameState, n| advance_until(s, |s| s.turn.number == n && s.turn.step == Step::Upkeep);
    let s = at(&s, 3);
    assert!(s.object(island).unwrap().tapped);
    assert!(!at(&s, 5).object(island).unwrap().tapped);
}

/// Noble Benefactor: both players find a card before either is put into a
/// hand, and neither is revealed (rules 101.4, 608.2e).
#[test]
fn noble_benefactor_tutors_for_both_players_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[NOBLE_BENEFACTOR])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST, MOUNTAIN])
        .library(P1, &[ISLAND, SWAMP])
        .build();
    let on = vec![Target::Object(bf(&s, P0, &NOBLE_BENEFACTOR))];
    let s = resolve_stack(&play(&s, P0, &SHOCK, on));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let s = choose(&option(&s, P0, 1), P0, vec![forest]);
    assert!(s.player(P0).hand.is_empty());
    let s = choose(&option(&s, P1, 1), P1, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some() && s.find_in_hand(P1, &ISLAND).is_some());
    assert!(!log_names(&s, P1, "Forest") && !log_names(&s, P0, "Island"));
}
