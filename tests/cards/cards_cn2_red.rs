//! Behaviour tests for the red cards of Conspiracy: Take the Crown (CN2): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The permanents `player` controls with this name, a token's without its
/// "Token" (rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|&id| {
            let its = s.characteristics(id).unwrap().name.clone();
            its.strip_suffix(" Token").unwrap_or(&its) == name
        })
        .collect()
}

/// Garbage Fire: ruling: the highest number noted is 0, so it deals no
/// damage.
#[test]
fn garbage_fire_deals_no_damage() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GARBAGE_FIRE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = play(&s, P0, &GARBAGE_FIRE, vec![obj(lions)]);
    assert!(s.find_in_graveyard(P0, &GARBAGE_FIRE).is_some());
    assert_eq!(s.object(lions).unwrap().damage, 0);
}

/// Pyretic Hunter: ruling: it enters with no counters and dies.
#[test]
fn pyretic_hunter_enters_as_a_0_0() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PYRETIC_HUNTER])
        .build();
    let s = play(&s, P0, &PYRETIC_HUNTER, vec![]);
    assert!(s.find_in_graveyard(P0, &PYRETIC_HUNTER).is_some());
}

fn tremors(x: u32) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SUBTERRANEAN_TREMORS])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[SERRA_ANGEL, CRAW_WURM, IRON_MYR, FOUNTAIN_OF_YOUTH])
        .build();
    let card = s.find_in_hand(P0, &SUBTERRANEAN_TREMORS).unwrap();
    resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
    ))
}

/// Subterranean Tremors: X damage to each creature without flying; from 4,
/// all artifacts are destroyed; from 8, an 8/8 Lizard.
#[test]
fn subterranean_tremors_does_more_at_four_and_eight() {
    let s = tremors(3);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let wurm = bf(&s, P1, &CRAW_WURM);
    assert_eq!(s.object(wurm).unwrap().damage, 3);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().damage, 0, "flying");
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());

    let s = tremors(4);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &FOUNTAIN_OF_YOUTH).is_some());
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
    assert!(all_named(&tremors(7), P0, "Lizard").is_empty());

    let s = tremors(8);
    let lizard = all_named(&s, P0, "Lizard")[0];
    assert_eq!(pt(&s, lizard), (8, 8));
    assert_eq!(s.object(lizard).unwrap().damage, 0, "made after the damage");
}

/// Volatile Chimera: no card was exiled before the game: its ability can
/// be activated and changes nothing.
#[test]
fn volatile_chimera_becomes_nothing() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VOLATILE_CHIMERA])
        .build();
    let s = use_ability(&s, P0, &VOLATILE_CHIMERA, "Choose a card", vec![]).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let chimera = bf(&s, P0, &VOLATILE_CHIMERA);
    let c = s.characteristics(chimera).unwrap();
    assert_eq!(c.name, "Volatile Chimera");
    assert_eq!(pt(&s, chimera), (3, 2));
}

fn goaded(s: &GameState, id: ObjectId) -> bool {
    let filter = ObjectFilter::creature().goaded(true);
    s.objects_matching(&filter, P0, None).contains(&id)
}

/// Besmirch: you gain control of the creature, untapped, with haste and
/// goaded: it attacks this turn, and must attack on its owner's.
#[test]
fn besmirch_borrows_a_creature_and_goads_it() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BESMIRCH])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[CRAW_WURM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = play(&s, P0, &BESMIRCH, vec![obj(wurm)]);
    assert_eq!(s.object(wurm).unwrap().controller, P0);
    assert!(!s.object(wurm).unwrap().tapped && goaded(&s, wurm));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[wurm], P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.object(wurm).unwrap().controller, P1);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[wurm], P0).is_ok());
}

/// Crown-Hunter Hireling: you become the monarch; it attacks only a player
/// who is.
#[test]
fn crown_hunter_hireling_attacks_only_the_monarch() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CROWN_HUNTER_HIRELING])
        .build();
    let s = resolve_top(&play(&s, P0, &CROWN_HUNTER_HIRELING, vec![]));
    assert_eq!(s.monarch, Some(P0));

    for (monarch, able) in [(None, false), (Some(P0), false), (Some(P1), true)] {
        let mut position = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CROWN_HUNTER_HIRELING]);
        if let Some(p) = monarch {
            position = position.monarch(p);
        }
        let s = position.build();
        let hireling = bf(&s, P0, &CROWN_HUNTER_HIRELING);
        assert_eq!(try_declare_attack(&s, P0, &[hireling], P1).is_ok(), able);
    }
}

/// Deputized Protester: menace and melee.
#[test]
fn deputized_protester_has_menace_and_melee() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEPUTIZED_PROTESTER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let protester = bf(&s, P0, &DEPUTIZED_PROTESTER);
    let s = resolve_top(&attack(&s, P0, &[protester], P1));
    assert_eq!(pt(&s, protester), (3, 2));
    let s = to_declare_blockers(&s);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[(giant, protester)]).is_err());
}

/// Goblin Racketeer: attacking, it may goad a creature the defending player
/// controls.
#[test]
fn goblin_racketeer_goads_a_defending_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_RACKETEER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[bf(&s, P0, &GOBLIN_RACKETEER)], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(goaded(&option(&s, P0, 1), giant));
}

/// Grenzo, Havoc Raiser: each creature of yours that connects goads one of
/// that player's, or exiles their top card, castable this turn with any
/// mana.
#[test]
fn grenzo_havoc_raiser_goads_or_steals_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRENZO_HAVOC_RAISER, GRIZZLY_BEARS, FOREST, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[SAVANNAH_LIONS])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let goads = option(&s, P0, 0);
    let goads = resolve_top(&choose_targets(&goads, P0, vec![obj(giant)]));
    assert!(goaded(&goads, giant));

    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let card = exiled_owned_by(&s, P1)[0];
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let forest = Payment::tap(&[bf(&s, P0, &FOREST)]);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], forest).unwrap());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Grenzo's Ruffians: melee; with no other opponent, its damage goes no
/// further.
#[test]
fn grenzos_ruffians_connect_with_one_opponent() {
    let s = Scenario::new().battlefield(P0, &[GRENZOS_RUFFIANS]).build();
    let ruffians = bf(&s, P0, &GRENZOS_RUFFIANS);
    let s = resolve_top(&hit_unblocked(&s, ruffians));
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
}

/// Skyline Despot: you become the monarch; a 5/5 flying Dragon at each of
/// your upkeeps while you are.
#[test]
fn skyline_despot_makes_dragons_for_the_monarch() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SKYLINE_DESPOT])
        .build();
    let s = resolve_top(&play(&s, P0, &SKYLINE_DESPOT, vec![]));
    assert_eq!(s.monarch, Some(P0));

    let position = Scenario::new()
        .monarch(P0)
        .battlefield(P0, &[SKYLINE_DESPOT]);
    let s = resolve_top(&at_upkeep_of(position, P0));
    let dragon = all_named(&s, P0, "Dragon")[0];
    assert_eq!(pt(&s, dragon), (5, 5));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    let position = Scenario::new()
        .monarch(P1)
        .battlefield(P0, &[SKYLINE_DESPOT]);
    assert!(at_upkeep_of(position, P0).stack.is_empty());
}
