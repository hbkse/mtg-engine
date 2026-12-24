//! Behaviour tests for the white Commander 2019 (C19) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The tokens `p` controls with that name.
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Cliffside Rescuer: a permanent you control gains protection from each of
/// your opponents (702.16k): your own spells still target it.
#[test]
fn cliffside_rescuer_protects_from_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[CLIFFSIDE_RESCUER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P1, 5)
        .unknown_library(P0, 5)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let on = |id| vec![Target::Object(id)];
    let text = "Target permanent you control";
    assert!(use_ability(&s, P0, &CLIFFSIDE_RESCUER, text, on(bears)).is_err());
    let s = use_ability(&s, P0, &CLIFFSIDE_RESCUER, text, on(giant)).unwrap();
    assert!(s.find_in_graveyard(P0, &CLIFFSIDE_RESCUER).is_some());
    let s = resolve_top(&s);
    let ours = play(&s, P0, &SHOCK, on(giant));
    assert_eq!(ours.object(giant).unwrap().damage, 2);
    let passed = act(&s, GameAction::pass(P0));
    assert!(try_cast(&passed, P1, &SHOCK, on(giant), Payment::from_pool()).is_err());
    assert!(try_cast(&passed, P1, &SHOCK, on(bears), Payment::from_pool()).is_ok());
    let combat = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[giant], P1));
    assert!(try_declare_blocks(&combat, P1, &[(bears, giant)]).is_err());
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = Scenario::new()
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    assert!(try_cast(&s, P1, &SHOCK, on(giant), Payment::from_pool()).is_ok());
}

/// Doomed Artisan: a Sculpture each of your end steps, each as large as the
/// number of Sculptures you control; they can't attack or block while the
/// Artisan is there.
#[test]
fn doomed_artisan_makes_sculptures_that_wait() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMED_ARTISAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = settle(&advance_until(&s, |s| !s.stack.is_empty()));
    let first = tokens_named(&s, P0, "Sculpture Token");
    assert_eq!((first.len(), pt(&s, first[0])), (1, (1, 1)));
    let chars = s.characteristics(first[0]).unwrap();
    assert!(chars.has_type(CardType::Artifact) && chars.colors.is_empty());
    // P1 attacks: a Sculpture can't block.
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let combat = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let artisan = bf(&s, P0, &DOOMED_ARTISAN);
    let combat = to_declare_blockers(&combat);
    assert!(try_declare_blocks(&combat, P0, &[(first[0], bears)]).is_err());
    assert!(try_declare_blocks(&combat, P0, &[(artisan, bears)]).is_ok());
    // P0's next turn: it can't attack, until the Artisan has left.
    let s = advance_until(&s, |s| s.turn.number == 3);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[first[0]], P1).is_err());
    let armed = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let gone = play(&armed, P0, &SHOCK, vec![Target::Object(artisan)]);
    assert!(try_declare_attack(&to_declare_attackers(&gone), P0, &[first[0]], P1).is_ok());
    let s = settle(&advance_until(&s, |s| !s.stack.is_empty()));
    let both = tokens_named(&s, P0, "Sculpture Token");
    assert_eq!(both.len(), 2);
    assert!(both.iter().all(|t| pt(&s, *t) == (2, 2)));
}

/// Mandate of Peace: only during combat; the attackers leave combat, the
/// stack is exiled, and the opponents can't cast spells for the rest of the
/// turn, though they can activate abilities.
#[test]
fn mandate_of_peace_ends_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PRODIGAL_SORCERER])
        .hand(P0, &[SHOCK, SHOCK])
        .hand(P1, &[MANDATE_OF_PEACE])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::White, 2)
        .build();
    let main = act(&s, GameAction::pass(P0));
    assert!(try_cast(&main, P1, &MANDATE_OF_PEACE, vec![], Payment::from_pool()).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::White, 2)
        .add_to(&s);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MANDATE_OF_PEACE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.turn.number, s.turn.step), (1, Step::PostcombatMain));
    assert_eq!(s.exile.len(), 2, "Shock and the Mandate");
    assert!(!s.object(bears).unwrap().in_combat());
    assert_eq!(s.player(P1).life, 20);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let face = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &SHOCK, face.clone(), Payment::from_pool()).is_err());
    assert!(use_ability(&s, P0, &PRODIGAL_SORCERER, "damage", face).is_ok());
}

/// Song of the Worldsoul: each spell you cast populates, before that spell
/// resolves; with no creature token it does nothing.
#[test]
fn song_of_the_worldsoul_populates() {
    let s = Scenario::new()
        .battlefield(P0, &[SONG_OF_THE_WORLDSOUL, GRIZZLY_BEARS])
        .hand(P0, &[RAISE_THE_ALARM, SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &RAISE_THE_ALARM, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(tokens_named(&s, P0, "Soldier Token").is_empty());
    let s = resolve_top(&s);
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 2);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![soldiers[0]]);
    }
    assert_eq!(tokens_named(&s, P0, "Soldier Token").len(), 3);
    assert_eq!(s.player(P1).life, 20, "the Shock is still on the stack");
    // An opponent's spell doesn't.
    let s = act(&resolve_top(&s), GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Thalia's Geistcaller: a Spirit for a spell cast from your graveyard, not
/// for one from your hand; sacrificing a Spirit makes it indestructible.
#[test]
fn thalias_geistcaller_calls_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[THALIAS_GEISTCALLER])
        .hand(P0, &[THINK_TWICE])
        .graveyard(P0, &[THINK_TWICE])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 5)
        .build();
    let hand = cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool());
    assert_eq!(hand.stack.len(), 1);
    let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![], flashback).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!((spirits.len(), pt(&s, spirits[0])), (1, (1, 1)));
    assert!(s.has_keyword(spirits[0], Keyword::Flying));
    let caller = bf(&s, P0, &THALIAS_GEISTCALLER);
    let i = ability_index(&s, caller, "Sacrifice a Spirit");
    let s = settle(&activate(&s, P0, caller, i, vec![], sacrificing(spirits[0])).unwrap());
    assert!(s.has_keyword(caller, Keyword::Indestructible));
    assert!(activate(&s, P0, caller, i, vec![], sacrificing(caller)).is_err());
}

/// Commander's Insignia: nothing for spells that aren't your commander
/// (rule 903.3: outside a Commander game there is none).
#[test]
fn commanders_insignia_counts_commander_casts_only() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMANDERS_INSIGNIA])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}
