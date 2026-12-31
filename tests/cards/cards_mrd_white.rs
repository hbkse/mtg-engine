//! Behaviour tests for the white Mirrodin (MRD) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

#[test]
fn solar_tide_destroys_by_power() {
    for (mode, dies, lives) in [
        (0, GRIZZLY_BEARS, HILL_GIANT),
        (1, HILL_GIANT, GRIZZLY_BEARS),
    ] {
        let s = Scenario::new()
            .hand(P0, &[SOLAR_TIDE])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .mana(P0, ManaType::White, 6)
            .build();
        let card = s.find_in_hand(P0, &SOLAR_TIDE).unwrap();
        let cast = GameAction::cast(P0, card)
            .mode(Some(mode))
            .payment(Payment::from_pool());
        let s = resolve_top(&act(&s, cast.build()));
        assert!(s.find_on_battlefield(P1, &dies).is_none());
        assert!(s.find_on_battlefield(P1, &lives).is_some());
    }
}

/// Loxodon Punisher: +2/+2 for each Equipment on it.
#[test]
fn loxodon_punisher_grows_with_its_gear() {
    let s = Scenario::new()
        .battlefield(P0, &[LOXODON_PUNISHER])
        .attached(P0, &SKULLCLAMP, P0, &LOXODON_PUNISHER)
        .attached(P0, &VULSHOK_MORNINGSTAR, P0, &LOXODON_PUNISHER)
        .build();
    let it = on(&s, P0, &LOXODON_PUNISHER);
    assert_eq!((s.power(it), s.toughness(it)), (Some(9), Some(7)));
}

/// Taj-Nar Swordsmith: X paid as it resolves bounds the Equipment found.
#[test]
fn taj_nar_swordsmith_finds_up_to_what_you_pay() {
    let s = Scenario::new()
        .hand(P0, &[TAJ_NAR_SWORDSMITH])
        .library(P0, &[SKULLCLAMP, VULSHOK_MORNINGSTAR, FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&resolve_top(&go(&s, P0, &TAJ_NAR_SWORDSMITH, vec![])));
    // What is paid is X (rule 107.3).
    let s = pay(&s, P0, Some(Payment::from_pool().with_pool(vec![0, 1])));
    let star = find_in_library(&s, P0, &VULSHOK_MORNINGSTAR).unwrap();
    let s = choose(&s, P0, vec![star]);
    assert!(has(&s, P0, &VULSHOK_MORNINGSTAR));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Second Sunrise: what died this turn comes back to each player.
#[test]
fn second_sunrise_undoes_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER, SECOND_SUNRISE])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    let s = resolve_top(&go(&s, P0, &MURDER, vec![giant]));
    let s = resolve_top(&go(&s, P0, &SECOND_SUNRISE, vec![]));
    assert!(has(&s, P1, &HILL_GIANT) && !has(&s, P1, &GRIZZLY_BEARS));
}

/// Blinding Beam: creatures stay tapped in the target player's next untap
/// step, whoever controls them, and untap in the other player's before it.
#[test]
fn blinding_beam_holds_creatures_in_that_players_untap_step() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P0, &[BLINDING_BEAM])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let giant = on(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &BLINDING_BEAM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .mode(1)
            .targets(vec![Target::Player(P0)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let turn = |s: &GameState, n| {
        let main = |s: &GameState| s.turn.number == n && s.turn.step == Step::PrecombatMain;
        advance_until(s, main)
    };
    let s = turn(&s, 2);
    assert!(!s.object(giant).unwrap().tapped, "not that player's step");
    let s = turn(&s, 3);
    assert!(s.object(bears).unwrap().tapped);
    let s = turn(&s, 5);
    assert!(!s.object(bears).unwrap().tapped, "only the next one");
}
