//! Behaviour tests for the white Commander 2011 (CMD) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Whether the pending question asks `player` for a word as a permanent
/// enters.
fn asked_for_a_word(s: &GameState, player: PlayerId) -> bool {
    matches!(
        s.pending,
        Some(Decision::EnterChoice {
            player: asked,
            kind: EnterChoiceKind::WordOfEachPlayer,
            ..
        }) if asked == player
    )
}

/// Celestial Force: 3 life at the beginning of each upkeep, not only yours.
#[test]
fn celestial_force_gains_life_each_upkeep() {
    for player in [P0, P1] {
        let s = at_upkeep_of(Scenario::new().battlefield(P0, &[CELESTIAL_FORCE]), player);
        let s = resolve_top(&s);
        assert_eq!((s.player(P0).life, s.player(P1).life), (23, 20));
    }
}

/// Archangel of Strife: each player chooses as it enters, the active player
/// first; each player's creatures get the bonus of the word they chose,
/// those that come later too, and only while it's there.
#[test]
fn archangel_of_strife_asks_each_player_for_war_or_peace() {
    let s = plenty(Scenario::new(), P0)
        .hand(
            P0,
            &[ARCHANGEL_OF_STRIFE, GRIZZLY_BEARS, SWORDS_TO_PLOWSHARES],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &ARCHANGEL_OF_STRIFE, vec![]);
    assert!(asked_for_a_word(&s, P0));
    assert_eq!(queries::choice_labels(&s), ["war", "peace"]);
    let s = option(&s, P0, 0);
    assert!(asked_for_a_word(&s, P1));
    let s = option(&s, P1, 1);
    assert!(s.pending.is_none());
    let angel = bf(&s, P0, &ARCHANGEL_OF_STRIFE);
    assert_eq!(pt(&s, angel), (9, 6));
    assert_eq!(pt(&s, theirs), (2, 5));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, mine), (5, 2));
    let gone = play(&s, P0, &SWORDS_TO_PLOWSHARES, vec![Target::Object(angel)]);
    assert_eq!((pt(&gone, mine), pt(&gone, theirs)), ((2, 2), (2, 2)));
}

/// Archangel of Strife's rulings: two of them, war for one and peace for the
/// other, give +3/+3; the active player chooses first whoever casts it.
#[test]
fn two_archangels_of_strife_each_keep_their_choices() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARCHANGEL_OF_STRIFE, ARCHANGEL_OF_STRIFE])
        .build();
    let s = play(&s, P0, &ARCHANGEL_OF_STRIFE, vec![]);
    let s = option(&option(&s, P0, 0), P1, 0);
    let s = play(&s, P0, &ARCHANGEL_OF_STRIFE, vec![]);
    let s = option(&option(&s, P0, 1), P1, 0);
    for angel in s.find_all_on_battlefield(P0, &ARCHANGEL_OF_STRIFE) {
        assert_eq!(pt(&s, angel), (9, 9));
    }
}

/// Soul Snare: only a creature attacking you or your planeswalker.
#[test]
fn soul_snare_exiles_an_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOUL_SNARE, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let (snare, plains) = (bf(&s, P0, &SOUL_SNARE), bf(&s, P0, &PLAINS));
    let s = act(&attack(&s, P1, &[bears], P0), GameAction::pass(P1));
    let i = ability_index(&s, snare, "Exile target creature");
    let at = |target| {
        activate(
            &s,
            P0,
            snare,
            i,
            vec![Target::Object(target)],
            Payment::tap(&[plains]),
        )
    };
    assert!(at(giant).is_err());
    let s = at(bears).unwrap();
    assert!(s.find_in_graveyard(P0, &SOUL_SNARE).is_some());
    let s = resolve_top(&s);
    assert!(exiled(&s, &GRIZZLY_BEARS) != bears);
}

/// Martyr's Bond: a permanent sharing a card type, of the opponent's choice.
#[test]
fn martyrs_bond_takes_one_of_a_shared_type() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHATTER])
        .battlefield(P0, &[MARTYRS_BOND, ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, PACIFISM, FOREST])
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = play(&s, P0, &SHATTER, vec![Target::Object(thopter)]);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player: P1, .. }) = s.pending else {
        panic!("expected the opponent to choose, got {:?}", s.pending)
    };
    // An artifact creature: an artifact or a creature, not one of each.
    let (bears, ring) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SOL_RING));
    let forest = bf(&s, P1, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![forest],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose(&s, P1, vec![ring]);
    assert!(s.object(bears).is_some());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Martyr's Bond triggers for itself, and not for a land or for another
/// player's permanent.
#[test]
fn martyrs_bond_triggers_for_itself_but_not_for_a_land() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DISENCHANT, STONE_RAIN, TERROR])
        .battlefield(P0, &[MARTYRS_BOND, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, GLORIOUS_ANTHEM, FOREST])
        .build();
    let cast_at = |card: &OracleId, target| play(&s, P0, card, vec![Target::Object(target)]);
    let bond = cast_at(&DISENCHANT, bf(&s, P0, &MARTYRS_BOND));
    assert_eq!(bond.stack.len(), 1);
    let bond = resolve_top(&bond);
    assert!(bond.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(bond.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let land = cast_at(&STONE_RAIN, bf(&s, P0, &FOREST));
    assert!(land.stack.is_empty());
    let other = cast_at(&TERROR, bf(&s, P1, &GRIZZLY_BEARS));
    assert!(other.stack.is_empty());
}

/// Martyr's Bond: "it" has the card types it had on the battlefield (608.2h):
/// an artifact that was a creature there takes a creature.
#[test]
fn martyrs_bond_looks_back_at_the_types_it_had() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHATTER])
        .battlefield(P0, &[MARTYRS_BOND, MARCH_OF_THE_MACHINES, JAYEMDAE_TOME])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let tome = bf(&s, P0, &JAYEMDAE_TOME);
    let s = play(&s, P0, &SHATTER, vec![Target::Object(tome)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Crescendo of War: a counter each upkeep; every attacker gets the bonus,
/// but only your blockers.
#[test]
fn crescendo_of_war_rises_each_upkeep() {
    let strife = CounterKind::Named("strife".into());
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[CRESCENDO_OF_WAR]), P1);
    let s = resolve_top(&s);
    let war = bf(&s, P0, &CRESCENDO_OF_WAR);
    assert_eq!(s.object(war).unwrap().counter(&strife), 1);

    for attacker in [P0, P1] {
        let blocker = if attacker == P0 { P1 } else { P0 };
        let s = Scenario::new()
            .active_player(attacker)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CRESCENDO_OF_WAR, HILL_GIANT])
            .counters(P0, &CRESCENDO_OF_WAR, strife.clone(), 2)
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let (a, b) = (bf(&s, attacker, &HILL_GIANT), bf(&s, blocker, &HILL_GIANT));
        assert_eq!(pt(&s, a), (3, 3));
        let s = attack(&s, attacker, &[a], blocker);
        assert_eq!(pt(&s, a), (5, 3));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, blocker, b, a);
        assert_eq!(pt(&s, b), (if blocker == P0 { 5 } else { 3 }, 3));
    }
}

/// Vow of Duty: the bonus, vigilance, and it can't attack the Aura's
/// controller, but can attack the other player.
#[test]
fn vow_of_duty_keeps_the_creature_off_you() {
    let s = plenty(Scenario::new(), P0)
        .unknown_library(P1, 5)
        .hand(P0, &[VOW_OF_DUTY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &VOW_OF_DUTY, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && (matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
                || s.turn.step == Step::PostcombatMain)
    });
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());

    let mine = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &VOW_OF_DUTY, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&mine, P0, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&mine, P0, &[bears], P1).is_ok());
}

/// Alliance of Arms: each player pays, you first, and each gets the total.
#[test]
fn alliance_of_arms_makes_as_many_soldiers_for_everyone() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[ALLIANCE_OF_ARMS])
        .build();
    let s = play(&s, P0, &ALLIANCE_OF_ARMS, vec![]);
    let soldiers = |s: &GameState| {
        [P0, P1].map(|p| {
            s.permanents_controlled_by(p)
                .into_iter()
                .filter(|id| pt(s, *id) == (1, 1))
                .count()
        })
    };
    let s = pay(&s, P0, Some(Payment::from_pool().times(2)));
    assert_eq!(soldiers(&s), [0, 0]);
    let both = pay(&s, P1, Some(Payment::from_pool().times(1)));
    assert_eq!(soldiers(&both), [3, 3]);
    let one = pay(&s, P1, None);
    assert_eq!(soldiers(&one), [2, 2]);
}
