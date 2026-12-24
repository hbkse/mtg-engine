//! Behaviour tests for the red Betrayers of Kamigawa (BOK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Fumiko the Lowblood: X is the number of attacking creatures as bushido
/// resolves; opponents' creatures attack if able, yours needn't.
#[test]
fn fumiko_the_lowblood_counts_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[FUMIKO_THE_LOWBLOOD, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
    let fumiko = s.find_on_battlefield(P0, &FUMIKO_THE_LOWBLOOD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[fumiko, bears], P1));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&block(&s, P1, lions, fumiko));
    assert_eq!((s.power(fumiko), s.toughness(fumiko)), (Some(5), Some(4)));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FUMIKO_THE_LOWBLOOD])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    assert!(try_declare_attack(&to_declare_attackers(&s), P1, &[], P0).is_err());
}

#[test]
fn torrent_of_stone_deals_four_to_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[TORRENT_OF_STONE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = Target::Object(s.find_on_battlefield(P1, &HILL_GIANT).unwrap());
    assert!(
        try_cast(
            &s,
            P0,
            &TORRENT_OF_STONE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORRENT_OF_STONE,
        vec![giant],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn patron_of_the_akki_pumps_your_creatures_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PATRON_OF_THE_AKKI, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let on = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let patron = on(P0, &PATRON_OF_THE_AKKI);
    let s2 = resolve_top(&attack(&s, P0, &[patron], P1));
    assert_eq!(s2.power(patron), Some(7));
    assert_eq!(s2.power(on(P0, &GRIZZLY_BEARS)), Some(4));
    assert_eq!(s2.power(on(P1, &HILL_GIANT)), Some(3));
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Blazing Shoal: X is the exiled card's mana value, or the X paid for.
#[test]
fn blazing_shoal_exiles_a_red_card_for_x() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BLAZING_SHOAL, HILL_GIANT, STORM_CROW])
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let shoal = s.find_in_hand(P0, &BLAZING_SHOAL).unwrap();
    let with = |card: &OracleId, x| {
        let paid = Payment {
            alternative: Some(AlternativeCost::Printed),
            additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
            ..Payment::default()
        };
        let action = GameAction::cast(P0, shoal)
            .targets(vec![Target::Object(bears)])
            .payment(paid)
            .x(x)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(with(&HILL_GIANT, 3).is_err(), "X must be its mana value");
    assert!(with(&STORM_CROW, 2).is_err(), "not red");
    let done = resolve_top(&with(&HILL_GIANT, 4).unwrap());
    assert_eq!(
        (done.power(bears), done.toughness(bears)),
        (Some(6), Some(2))
    );
    assert_eq!(exiled_owned_by(&done, P0).len(), 1);
}

/// Clash of Realities: a permanent entering has the granted ability as it
/// enters, whichever kind it is.
#[test]
fn clash_of_realities_gives_arrivals_the_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[CLASH_OF_REALITIES, LANTERN_KAMI])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LANTERN_KAMI, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = Target::Object(on(&s, P1, &GRIZZLY_BEARS));
    let kami = Target::Object(on(&s, P0, &LANTERN_KAMI));
    let spirit = resolve_top(&go(&s, P0, &LANTERN_KAMI, vec![]));
    let spirit = settle_targets(&spirit, bears);
    assert!(
        option(&spirit, P0, 1)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_none()
    );
    assert!(
        option(&spirit, P0, 0)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_some()
    );
    let other = resolve_top(&go(&s, P0, &SAVANNAH_LIONS, vec![]));
    let other = option(&settle_targets(&other, kami), P0, 1);
    assert!(other.find_on_battlefield(P0, &LANTERN_KAMI).is_none());
}

/// Chooses the target if asked (the only legal one is chosen for them), and
/// resolves the trigger.
fn settle_targets(s: &GameState, target: Target) -> GameState {
    if s.pending.is_some() {
        resolve_top(&choose_targets(s, P0, vec![target]))
    } else {
        resolve_top(s)
    }
}
