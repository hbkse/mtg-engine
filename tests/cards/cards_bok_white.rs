//! Behaviour tests for the white Betrayers of Kamigawa (BOK) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn kentaro_casts_samurai_for_generic_mana() {
    let scenario = |colorless: u32| {
        Scenario::new()
            .battlefield(P0, &[KENTARO_THE_SMILING_CAT])
            .hand(P0, &[KENTARO_THE_SMILING_CAT, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, colorless)
            .build()
    };
    let allowed = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::from_pool()
    };
    let s = scenario(2);
    // {X}, X its mana value.
    let paid = cast(&s, P0, &KENTARO_THE_SMILING_CAT, vec![], allowed());
    assert!(paid.player(P0).mana_pool.is_empty());
    let card = s.find_in_hand(P0, &KENTARO_THE_SMILING_CAT).unwrap();
    assert!(queries::can_cast(&s, card, false, None));
    assert!(
        try_cast(
            &s,
            P0,
            &KENTARO_THE_SMILING_CAT,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], allowed()).is_err());
    assert!(
        try_cast(
            &scenario(1),
            P0,
            &KENTARO_THE_SMILING_CAT,
            vec![],
            allowed()
        )
        .is_err()
    );
}

#[test]
fn kentaro_has_bushido() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KENTARO_THE_SMILING_CAT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let kentaro = s.find_on_battlefield(P0, &KENTARO_THE_SMILING_CAT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[kentaro], P1));
    let s = resolve_stack(&block(&s, P1, bears, kentaro));
    assert_eq!((s.power(kentaro), s.toughness(kentaro)), (Some(3), Some(2)));
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

/// Shining Shoal: the next X damage from the chosen source to its caster and
/// their creatures together goes to the target instead.
#[test]
fn shining_shoal_redirects_x_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P1, &[SHINING_SHOAL])
        .battlefield(P1, &[PLAINS; 4])
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = act(&s, GameAction::pass(P0));
    let shoal = s.find_in_hand(P1, &SHINING_SHOAL).unwrap();
    let action = GameAction::cast(P1, shoal)
        .targets(vec![Target::Player(P0)])
        .payment(Payment::tap(&s.battlefield[1..]))
        .x(2)
        .build();
    let s = resolve_top(&act(&s, action));
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![giant])
    } else {
        s
    };
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 19));
}
