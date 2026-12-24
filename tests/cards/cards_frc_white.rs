//! Behaviour tests for the white Reality Fracture Commander (FRC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Player `p` casts `card` from hand and the stack resolves.
fn play_out(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, p, card, targets, Payment::from_pool()))
}

/// Ob Nixilis, the Ascended: "When Ob Nixilis enters, destroy all tapped
/// creatures your opponents control. You gain 1 life for each creature
/// destroyed this way"; "At the beginning of each end step, if you gained
/// life this turn, create a 4/4 white Angel creature token with flying."
#[test]
fn ob_nixilis_destroys_the_tapped_and_brings_angels() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[OB_NIXILIS_THE_ASCENDED])
        .battlefield_tapped(P0, &[LLANOWAR_ELVES])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, DARKSTEEL_MYR])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 2)
        .build();
    let s = play_out(&s, P0, &OB_NIXILIS_THE_ASCENDED, vec![]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_MYR).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(
        s.player(P0).life,
        21,
        "the indestructible one isn't destroyed"
    );
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.turn.step, Step::End);
    let angel = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert_eq!(pt(&s, angel), (4, 4));
    assert!(s.has_keyword(angel, Keyword::Flying));
}

/// Ob Nixilis: any life gained this turn is enough, even if more was lost;
/// none, no Angel.
#[test]
fn ob_nixilis_needs_life_gained_this_turn() {
    let at_end = |spells: &[(&OracleId, PlayerId)]| {
        let mut s = plenty(Scenario::new(), P0)
            .hand(P0, &[HEALING_SALVE, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .battlefield(P0, &[OB_NIXILIS_THE_ASCENDED])
            .build();
        for (card, target) in spells {
            s = resolve_top(&cast_mode(
                &s,
                P0,
                card,
                vec![Target::Player(*target)],
                Payment::from_pool(),
                (*card == &HEALING_SALVE).then_some(0),
            ));
        }
        advance_until(&s, |s| s.turn.step == Step::End)
    };
    assert!(at_end(&[]).stack.is_empty());
    let s = at_end(&[
        (&HEALING_SALVE, P0),
        (&LIGHTNING_BOLT, P0),
        (&LIGHTNING_BOLT, P0),
    ]);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.stack.len(), 1);
}

/// Teferi's Reproach: "Choose target opponent. Until that player's next
/// turn, they gain protection from everything and their life total can't
/// change. All nonland permanents they control phase out. Exile Teferi's
/// Reproach."
#[test]
fn teferis_reproach_puts_the_opponent_out_of_reach() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TEFERIS_REPROACH, LIGHTNING_BOLT, FLAME_RIFT])
        .battlefield(P0, &[GRIZZLY_BEARS, NIV_MIZZET_GHOST_COUNSEL, MOUNTAIN])
        .battlefield(P1, &[SERRA_ANGEL, MEMNITE, ISLAND])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let on_yourself = try_cast(
        &s,
        P0,
        &TEFERIS_REPROACH,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert!(on_yourself.is_err());
    let s = play_out(&s, P0, &TEFERIS_REPROACH, vec![Target::Player(P1)]);
    exiled(&s, &TEFERIS_REPROACH);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &MEMNITE).is_none());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let bolt = |s: &GameState| {
        try_cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(&s).is_err());
    // Damage is prevented, and no life is lost or gained.
    let rift = play_out(&s, P0, &FLAME_RIFT, vec![]);
    assert_eq!((rift.player(P0).life, rift.player(P1).life), (16, 20));
    let niv = bf(&s, P0, &NIV_MIZZET_GHOST_COUNSEL);
    let i = ability_index(&s, niv, "Each opponent loses");
    let drained = resolve_top(&activate(&s, P0, niv, i, vec![], Payment::default()).unwrap());
    assert_eq!(drained.player(P1).life, 20);
    // It all ends as that player's next turn begins.
    let mut g = Game { s };
    g.advance_to(2, Step::PrecombatMain);
    let angel = bf(&g.s, P1, &SERRA_ANGEL);
    assert_eq!(pt(&g.s, angel), (5, 5));
    assert!(!g.s.cant_lose_life(P1));
    let s = act(&g.s, GameAction::pass(P1));
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Dack Fayden: the first creature card goes to the opponent, goaded by you
/// for good; the rest are shuffled back.
#[test]
fn dack_fayden_gives_away_a_goaded_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DACK_FAYDEN_HELPING_HAND])
        .library(P0, &[FOREST, SHOCK, HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 4)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &DACK_FAYDEN_HELPING_HAND, vec![]));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().owner, P0);
    assert_eq!(s.player(P0).library.len(), 7);
    assert!(s.player(P0).graveyard.is_empty());
    let mut s = s;
    for turn in [2, 4] {
        s = advance_until(&s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        assert_eq!(s.goaders(giant), vec![P0]);
        assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "turn {turn}");
        s = attack(&s, P1, &[giant], P0);
    }
}

/// Dack Fayden: with no creature card, only a shuffle.
#[test]
fn dack_fayden_finds_no_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DACK_FAYDEN_HELPING_HAND])
        .library(P0, &[FOREST, SHOCK])
        .build();
    let s = resolve_stack(&play(&s, P0, &DACK_FAYDEN_HELPING_HAND, vec![]));
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.permanents_controlled_by(P1).is_empty());
}
