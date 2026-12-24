//! Behaviour tests for the cards of Game Night: Free-for-All: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn on(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

#[test]
fn zamriel_protects_equipped_creatures_on_your_turn() {
    let scenario = || {
        Scenario::new()
            .battlefield(P0, &[ZAMRIEL_SERAPH_OF_STEEL, GRIZZLY_BEARS, HILL_GIANT])
            .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS)
    };
    let s = scenario().build();
    let indestructible =
        |s: &GameState, card: &OracleId| s.has_keyword(bf(s, P0, card), Keyword::Indestructible);
    assert!(indestructible(&s, &GRIZZLY_BEARS));
    assert!(!indestructible(&s, &HILL_GIANT));
    assert!(!indestructible(&s, &ZAMRIEL_SERAPH_OF_STEEL));
    let theirs = scenario().active_player(P1).build();
    assert!(!indestructible(&theirs, &GRIZZLY_BEARS));
}

/// Another creature's death counts only during your turn; Vogar's own draws
/// for the counters he died with.
#[test]
fn vogar_grows_on_your_turn_and_draws_as_he_dies() {
    let scenario = || {
        plenty(plenty(Scenario::new(), P0), P1)
            .battlefield(P0, &[VOGAR_NECROPOLIS_TYRANT])
            .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
            .hand(P0, &[SHOCK, SHOCK, MURDER])
            .hand(P1, &[SHOCK])
            .unknown_library(P0, 5)
    };
    let s = scenario().build();
    let vogar = bf(&s, P0, &VOGAR_NECROPOLIS_TYRANT);
    let (bears, elves) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &LLANOWAR_ELVES));
    let s = resolve_stack(&play(&s, P0, &SHOCK, obj(bears)));
    let s = resolve_stack(&play(&s, P0, &SHOCK, obj(elves)));
    assert_eq!(pt(&s, vogar), (6, 6));
    let s = resolve_stack(&play(&s, P0, &MURDER, obj(vogar)));
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = scenario().active_player(P1).build();
    let s = resolve_stack(&play(&s, P1, &SHOCK, obj(bears)));
    assert_eq!(pt(&s, vogar), (4, 4));
}

/// Three Dragons are needed as Nogi attacks and as the ability resolves; he
/// stops being a Kobold Shaman.
#[test]
fn nogi_becomes_a_dragon_with_three_dragons() {
    let at = |dragons: usize| {
        let s = plenty(Scenario::new(), P0)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[NOGI_DRACO_ZEALOT])
            .battlefield(P0, &vec![DRAGON_WHELP; dragons])
            .hand(P0, &[MURDER])
            .build();
        let nogi = bf(&s, P0, &NOGI_DRACO_ZEALOT);
        (attack(&s, P0, &[nogi], P1), nogi)
    };
    assert!(at(2).0.stack.is_empty());
    let (s, nogi) = at(3);
    let resolved = resolve_stack(&s);
    assert_eq!(pt(&resolved, nogi), (5, 5));
    assert!(resolved.has_keyword(nogi, Keyword::Flying));
    let c = resolved.characteristics(nogi).unwrap();
    assert_eq!(c.subtypes, vec!["Dragon".to_string()]);
    let later = advance_until(
        &Scenario::new().unknown_library(P1, 3).add_to(&resolved),
        |s| s.turn.active_player == P1,
    );
    assert_eq!(pt(&later, nogi), (3, 3));
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let whelp = bf(&s, P0, &DRAGON_WHELP);
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let s = cast_from(&s, P0, murder, obj(whelp), Payment::from_pool()).unwrap();
    assert_eq!(
        pt(&resolve_stack(&s), nogi),
        (3, 3),
        "one Dragon died in response"
    );
}

#[test]
fn nogi_makes_your_dragon_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[NOGI_DRACO_ZEALOT])
        .hand(P0, &[DRAGON_WHELP, HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert!(giant.is_err());
    try_cast(&s, P0, &DRAGON_WHELP, vec![], Payment::from_pool()).unwrap();
}

/// +1/+1 for each other Elf, and blocked she can still hit the player.
#[test]
fn imaryll_counts_other_elves_and_hits_past_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IMARYLL_ELFHAME_ELITE, LLANOWAR_ELVES, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .build();
    let (imaryll, giant) = (bf(&s, P0, &IMARYLL_ELFHAME_ELITE), bf(&s, P1, &HILL_GIANT));
    let s = resolve_stack(&attack(&s, P0, &[imaryll], P1));
    assert_eq!(pt(&s, imaryll), (5, 5));
    let s = block(&to_declare_blockers(&s), P1, giant, imaryll);
    let s = advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::PostcombatMain
    });
    let Some(Decision::AssignCombatDamage { .. }) = &s.pending else {
        panic!("expected the choice of how to assign, got {:?}", s.pending);
    };
    let all_to_player = vec![DamageAssignment {
        target: Target::Player(P1),
        amount: 5,
    }];
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: all_to_player,
        },
    );
    assert_eq!(s.player(P1).life, 15);
    assert!(on(&s, giant));
}

#[test]
fn angler_turtle_forces_their_creatures_to_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANGLER_TURTLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

/// Maeve: goads the creature, and it attacking an opponent this turn draws
/// you a card.
#[test]
fn maeve_goads_and_draws_as_it_attacks_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[MAEVE_INSIDIOUS_SINGER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .build();
    let maeve = bf(&s, P0, &MAEVE_INSIDIOUS_SINGER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&use_ability(&s, P0, &MAEVE_INSIDIOUS_SINGER, "Goad", obj(bears)).unwrap());
    assert_eq!(s.goaders(bears), vec![P0]);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[maeve], P1).is_err(), "goaded");
    let s = resolve_stack(&attack(&s, P0, &[maeve, bears], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
}
