//! Behaviour tests for the white Modern Horizons 3 Commander (M3C) cards: each
//! test puts the card in a position and checks it does what its oracle text
//! says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Hourglass of the Lost -------------------------------------------------

/// "{T}: Add {W}. Put a time counter on this artifact.": a mana ability.
#[test]
fn hourglass_of_the_lost_adds_white_and_a_time_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[HOURGLASS_OF_THE_LOST])
        .build();
    let glass = bf(&s, P0, &HOURGLASS_OF_THE_LOST);
    let s = activate(&s, P0, glass, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    let time = CounterKind::Named("time".into());
    assert_eq!(s.object(glass).unwrap().counter(&time), 1);
}

/// P0's Hourglass with three time counters; permanents of mana value 2 (and
/// others) in P0's graveyard, and a Walking Ballista ({X}{X}: 0).
fn hourglass() -> (GameState, ObjectId, usize) {
    let s = Scenario::new()
        .battlefield(P0, &[HOURGLASS_OF_THE_LOST])
        .counters(
            P0,
            &HOURGLASS_OF_THE_LOST,
            CounterKind::Named("time".into()),
            3,
        )
        .graveyard(
            P0,
            &[
                GRIZZLY_BEARS,
                CHARCOAL_DIAMOND,
                HILL_GIANT,
                COUNTERSPELL,
                FOREST,
                ORNITHOPTER,
            ],
        )
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let glass = bf(&s, P0, &HOURGLASS_OF_THE_LOST);
    let i = ability_index(&s, glass, "Remove X time counters");
    (s, glass, i)
}

/// "Return each nonland permanent card with mana value X from your graveyard
/// to the battlefield."
#[test]
fn hourglass_of_the_lost_returns_each_nonland_permanent_card_of_mana_value_x() {
    let (s, glass, i) = hourglass();
    let s2 = activate_x(&s, P0, glass, i, vec![], Payment::default(), 2).unwrap();
    exiled(&s2, &HOURGLASS_OF_THE_LOST);
    let s2 = resolve_top(&s2);
    bf(&s2, P0, &GRIZZLY_BEARS);
    bf(&s2, P0, &CHARCOAL_DIAMOND);
    for card in [&HILL_GIANT, &COUNTERSPELL, &FOREST, &ORNITHOPTER] {
        assert!(s2.find_in_graveyard(P0, card).is_some());
    }
    assert!(s2.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    // X is 0: no counters removed, and no land card.
    let s0 = activate_x(&s, P0, glass, i, vec![], Payment::default(), 0).unwrap();
    let s0 = resolve_top(&s0);
    bf(&s0, P0, &ORNITHOPTER);
    assert!(s0.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s0.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// It can't remove more counters than it has, and only as a sorcery.
#[test]
fn hourglass_of_the_lost_needs_its_counters_and_sorcery_timing() {
    let (s, glass, i) = hourglass();
    assert!(activate_x(&s, P0, glass, i, vec![], Payment::default(), 4).is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(activate_x(&s, P0, glass, i, vec![], Payment::default(), 2).is_err());
}

// ----- Localized Destruction -------------------------------------------------

/// P0, with `energy` {E}, casts Localized Destruction and it resolves up to
/// the choice of how much to pay.
fn localized_destruction(energy: u32) -> GameState {
    let mut s = Scenario::new()
        .hand(P0, &[LOCALIZED_DESTRUCTION])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    s.player_mut(P0).set_energy(energy);
    play(&s, P0, &LOCALIZED_DESTRUCTION, vec![])
}

/// "Each creature you control with power equal to the amount of {E} paid
/// this way gains indestructible", then all creatures are destroyed.
#[test]
fn localized_destruction_saves_your_creatures_of_the_power_paid() {
    let s = localized_destruction(2);
    assert_eq!(s.player(P0).energy(), 3);
    let mut paid = vec![];
    for i in 0..4 {
        let after = option(&s, P0, i);
        let n = 3 - after.player(P0).energy();
        paid.push(n);
        let left = |card: &OracleId| after.find_on_battlefield(P0, card).is_some();
        assert_eq!(left(&GRIZZLY_BEARS) || left(&SAVANNAH_LIONS), n == 2);
        assert_eq!(left(&HILL_GIANT), n == 3);
        assert!(after.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    }
    paid.sort();
    assert_eq!(paid, vec![0, 1, 2, 3]);
}

// ----- Silverquill Lecturer --------------------------------------------------

/// P0 controls Silverquill Lecturer and casts `card`.
fn lecture(card: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERQUILL_LECTURER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, std::slice::from_ref(card))
        .hand(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let targets = if card == &LIGHTNING_BOLT {
        vec![Target::Player(P1)]
    } else {
        vec![]
    };
    cast(&s, P0, card, targets, Payment::from_pool())
}

fn count_of(s: &GameState, player: PlayerId, name: &str) -> (usize, usize) {
    let all = |token: bool| {
        s.permanents()
            .filter(|o| o.controller == player && o.card.name == name && o.card.is_token == token)
            .count()
    };
    (all(false), all(true))
}

/// The rulings: you may copy it; if you do, the opponent copies it too. The
/// opponent's copy resolves first, then yours, then the spell; the copies
/// become tokens.
#[test]
fn silverquill_lecturer_gives_creature_spells_demonstrate() {
    let s = lecture(&ELVISH_VISIONARY);
    assert_eq!(s.stack.len(), 2);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P1, "Elvish Visionary"), (0, 1));
    assert_eq!(count_of(&s, P0, "Elvish Visionary"), (0, 0));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(count_of(&s, P0, "Elvish Visionary"), (0, 1));
    let s = resolve_stack(&s);
    assert_eq!(count_of(&s, P0, "Elvish Visionary"), (1, 1));
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
}

/// Declined, nobody copies it.
#[test]
fn silverquill_lecturer_copies_nothing_when_you_decline() {
    let s = option(&resolve_top(&lecture(&ELVISH_VISIONARY)), P0, 0);
    let s = resolve_stack(&s);
    assert_eq!(count_of(&s, P0, "Elvish Visionary"), (1, 0));
    assert_eq!(count_of(&s, P1, "Elvish Visionary"), (0, 0));
}

/// Only creature spells have it.
#[test]
fn silverquill_lecturer_leaves_other_spells_alone() {
    assert_eq!(lecture(&LIGHTNING_BOLT).stack.len(), 1);
}

/// The ruling: the copies have the value of X chosen for the spell.
#[test]
fn silverquill_lecturers_copies_have_the_same_x() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERQUILL_LECTURER])
        .hand(P0, &[WALKING_BALLISTA])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_x(&s, P0, &WALKING_BALLISTA, vec![], 2, Payment::from_pool());
    let s = resolve_stack(&option(&resolve_top(&s), P0, 1));
    for (player, n) in [(P0, 2), (P1, 1)] {
        let ballistas: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == player && o.card.name == "Walking Ballista")
            .map(|o| o.id)
            .collect();
        assert_eq!(ballistas.len(), n);
        for b in ballistas {
            assert_eq!(pt(&s, b), (2, 2));
        }
    }
}

// ----- Angelic Aberration ----------------------------------------------------

/// "Sacrifice any number of creatures each with base power or toughness 1
/// or less. Create that many 4/4 colorless Eldrazi Angel creature tokens
/// with flying and vigilance." Counters don't change the base (208.4b).
#[test]
fn angelic_aberration_trades_small_creatures_for_angels() {
    let s = Scenario::new()
        .hand(P0, &[ANGELIC_ABERRATION])
        .battlefield(P0, &[SAVANNAH_LIONS, ORNITHOPTER, GRIZZLY_BEARS])
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 3)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&play(&s, P0, &ANGELIC_ABERRATION, vec![]));
    let [lions, thopter, bears] =
        [SAVANNAH_LIONS, ORNITHOPTER, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    for wrong in [
        bears,
        bf(&s, P1, &SAVANNAH_LIONS),
        bf(&s, P0, &ANGELIC_ABERRATION),
    ] {
        let a = GameAction::ChooseObjects {
            player: P0,
            objects: vec![wrong],
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let angels = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token)
            .map(|o| o.id)
            .collect()
    };
    assert!(angels(&choose(&s, P0, vec![])).is_empty());
    let s = choose(&s, P0, vec![lions, thopter]);
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let made = angels(&s);
    assert_eq!(made.len(), 2);
    for a in made {
        assert_eq!(pt(&s, a), (4, 4));
        assert!(s.has_keyword(a, Keyword::Flying) && s.has_keyword(a, Keyword::Vigilance));
        let c = s.characteristics(a).unwrap();
        assert!(c.colors.is_empty() && c.has_subtype("Eldrazi") && c.has_subtype("Angel"));
    }
    let me = bf(&s, P0, &ANGELIC_ABERRATION);
    assert!(s.characteristics(me).unwrap().colors.is_empty());
}

// ----- Razorfield Ripper -----------------------------------------------------

/// Reconfigures P0's Razorfield Ripper (`fragment` finds the ability),
/// paying the `option`th cost: 0 for {2}, 1 for {E}{E}{E}.
fn reconfigure(
    s: &GameState,
    fragment: &str,
    targets: Vec<Target>,
    option: usize,
) -> Result<GameState, InvalidAction> {
    let ripper = bf(s, P0, &RAZORFIELD_RIPPER);
    let i = ability_index(s, ripper, fragment);
    let payment = Payment {
        additional: vec![AdditionalCost::OneOf(option)],
        ..Payment::from_pool()
    };
    activate(s, P0, ripper, i, targets, payment)
}

/// "Whenever this creature or equipped creature attacks, you get {E}, then
/// it gets +X/+X until end of turn, where X is the amount of {E} you have."
#[test]
fn razorfield_ripper_pumps_itself_or_the_equipped_creature() {
    let mut s = Scenario::new()
        .battlefield(P0, &[RAZORFIELD_RIPPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    s.player_mut(P0).set_energy(1);
    let [ripper, bears] = [RAZORFIELD_RIPPER, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));

    let alone = attack(&to_declare_attackers(&s), P0, &[ripper], P1);
    let alone = resolve_top(&alone);
    assert_eq!(alone.player(P0).energy(), 2);
    assert_eq!(pt(&alone, ripper), (5, 5));

    let on_bears = vec![Target::Object(bears)];
    let s = resolve_top(&reconfigure(&s, "Reconfigure", on_bears, 0).unwrap());
    assert!(!s.is_creature(ripper));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (4, 4));
}

/// "Reconfigure—Pay {2} or {E}{E}{E}": either cost, for attaching and for
/// unattaching, only as a sorcery.
#[test]
fn razorfield_ripper_reconfigures_for_mana_or_energy() {
    let mut s = Scenario::new()
        .battlefield(P0, &[RAZORFIELD_RIPPER, GRIZZLY_BEARS])
        .build();
    s.player_mut(P0).set_energy(5);
    let ripper = bf(&s, P0, &RAZORFIELD_RIPPER);
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    assert!(reconfigure(&s, "Unattach", vec![], 1).is_err());
    assert!(reconfigure(&s, "Reconfigure", vec![bears], 0).is_err());
    let s = resolve_top(&reconfigure(&s, "Reconfigure", vec![bears], 1).unwrap());
    assert_eq!(s.player(P0).energy(), 2);
    assert!(s.object(ripper).unwrap().attached_to.is_some());
    assert!(
        reconfigure(&s, "Unattach", vec![], 1).is_err(),
        "two energy"
    );
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(reconfigure(&combat, "Unattach", vec![], 0).is_err());
    let s = resolve_top(&reconfigure(&s, "Unattach", vec![], 0).unwrap());
    assert!(s.object(ripper).unwrap().attached_to.is_none());
    assert!(s.is_creature(ripper));
}

// ----- Salvation Colossus ----------------------------------------------------

/// "Whenever you attack, other creatures you control get +2/+2 and gain
/// indestructible until end of turn.", whoever attacks.
#[test]
fn salvation_colossus_pumps_your_other_creatures_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[SALVATION_COLOSSUS, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let [colossus, bears, giant] =
        [SALVATION_COLOSSUS, GRIZZLY_BEARS, HILL_GIANT].map(|c| bf(&s, P0, &c));
    for k in [Keyword::Flying, Keyword::Vigilance, Keyword::Trample] {
        assert!(s.has_keyword(colossus, k));
    }
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, colossus), (9, 9));
    assert!(!s.has_keyword(colossus, Keyword::Indestructible));
    assert_eq!((pt(&s, bears), pt(&s, giant)), ((4, 4), (5, 5)));
    assert!(s.has_keyword(giant, Keyword::Indestructible));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

/// "Unearth—Pay eight {E}": from the graveyard, with haste, exiled at the
/// next end step.
#[test]
fn salvation_colossus_unearths_for_eight_energy() {
    let mut s = Scenario::new().graveyard(P0, &[SALVATION_COLOSSUS]).build();
    let card = s.find_in_graveyard(P0, &SALVATION_COLOSSUS).unwrap();
    let i = ability_index(&s, card, "Unearth");
    s.player_mut(P0).set_energy(7);
    assert!(activate(&s, P0, card, i, vec![], Payment::default()).is_err());
    s.player_mut(P0).set_energy(9);
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).energy(), 1);
    let colossus = bf(&s, P0, &SALVATION_COLOSSUS);
    assert!(s.has_keyword(colossus, Keyword::Haste));
    let s = attack(&to_declare_attackers(&s), P0, &[colossus], P1);
    let s = through_end_step(&s);
    assert_eq!(s.player(P1).life, 11);
    exiled(&s, &SALVATION_COLOSSUS);
}

/// "That many": tokens sacrificed count too.
#[test]
fn angelic_aberration_counts_sacrificed_tokens() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RAISE_THE_ALARM, ANGELIC_ABERRATION])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    let soldiers = s.permanents_controlled_by(P0);
    let s = resolve_top(&play(&s, P0, &ANGELIC_ABERRATION, vec![]));
    let s = choose(&s, P0, soldiers);
    let angels = s
        .permanents()
        .filter(|o| o.card.name == "Eldrazi Angel Token")
        .count();
    assert_eq!(angels, 2);
}
