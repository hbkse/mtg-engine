//! Behaviour tests for the white Star Trek (TRK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn white(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::White, n)
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack until it is empty (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Casts a modal spell, returning the refusal if any.
fn try_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Primary Unimatrix Adjunct: "Artifact creatures you control have double
/// strike."
#[test]
fn primary_unimatrix_adjunct_gives_your_artifact_creatures_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMARY_UNIMATRIX_ADJUNCT, VEXING_DRONE, BEAR_CUB])
        .battlefield(P1, &[VEXING_DRONE])
        .build();
    let adjunct = s
        .find_on_battlefield(P0, &PRIMARY_UNIMATRIX_ADJUNCT)
        .unwrap();
    let drone = s.find_on_battlefield(P0, &VEXING_DRONE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &VEXING_DRONE).unwrap();
    assert!(s.has_keyword(adjunct, Keyword::DoubleStrike), "itself");
    assert!(s.has_keyword(drone, Keyword::DoubleStrike));
    assert!(
        !s.has_keyword(bear, Keyword::DoubleStrike),
        "not an artifact"
    );
    assert!(
        !s.has_keyword(theirs, Keyword::DoubleStrike),
        "only those you control"
    );
}

/// Rutherford, Upgraded Ensign: "When Rutherford enters, look at the top
/// six cards of your library. You may reveal an artifact card from among
/// them and put it into your hand. Put the rest on the bottom of your
/// library in a random order."
#[test]
fn rutherford_finds_an_artifact_among_the_top_six() {
    let s = white(Scenario::new(), 3)
        .hand(P0, &[RUTHERFORD_UPGRADED_ENSIGN])
        .library(
            P0,
            &[
                BEAR_CUB,
                BEAR_CUB,
                VEXING_DRONE,
                BEAR_CUB,
                BEAR_CUB,
                BEAR_CUB,
                FOREST,
            ],
        )
        .build();
    let drone = find_in_library(&s, P0, &VEXING_DRONE).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUTHERFORD_UPGRADED_ENSIGN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an artifact card"
    );
    let taken = choose(&s, P0, vec![drone]);
    let taken = if taken.pending.is_some() {
        // The order of the rest.
        choose(&taken, P0, vec![])
    } else {
        taken
    };
    assert!(taken.find_in_hand(P0, &VEXING_DRONE).is_some());
    assert_eq!(taken.player(P0).library.len(), 6);
    assert_eq!(
        taken
            .object(*taken.player(P0).library.first().unwrap())
            .unwrap()
            .card
            .name,
        "Forest",
        "the seventh card is now on top"
    );
    // Declining takes nothing; the six go to the bottom.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &VEXING_DRONE).is_none());
    assert_eq!(declined.player(P0).library.len(), 7);
    assert_eq!(
        declined
            .object(*declined.player(P0).library.first().unwrap())
            .unwrap()
            .card
            .name,
        "Forest"
    );
}

/// Rutherford: "Whenever you cast a Spacecraft spell, put a +1/+1 counter
/// on target creature."
#[test]
fn rutherford_counts_up_when_you_cast_a_spacecraft() {
    let s = white(Scenario::new(), 8)
        .battlefield(P0, &[RUTHERFORD_UPGRADED_ENSIGN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[U_S_S_EXCELSIOR_CUTTING_EDGE, SHIELDS_UP])
        .build();
    let rutherford = s
        .find_on_battlefield(P0, &RUTHERFORD_UPGRADED_ENSIGN)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s1 = cast(
        &s,
        P0,
        &U_S_S_EXCELSIOR_CUTTING_EDGE,
        vec![],
        Payment::from_pool(),
    );
    assert!(matches!(s1.pending, Some(Decision::TriggerTargets { .. })));
    let s1 = resolve_top(&choose_targets(&s1, P0, vec![obj(rutherford)]));
    assert_eq!(plus(&s1, rutherford), 1);
    assert_eq!(plus(&s1, bear), 0);
    // Any creature may be targeted, an opponent's too.
    let s2 = cast(
        &s,
        P0,
        &U_S_S_EXCELSIOR_CUTTING_EDGE,
        vec![],
        Payment::from_pool(),
    );
    let s2 = resolve_top(&choose_targets(&s2, P0, vec![obj(bear)]));
    assert_eq!(plus(&s2, bear), 1);
    // A spell that isn't a Spacecraft doesn't trigger it.
    let s3 = cast(
        &s,
        P0,
        &SHIELDS_UP,
        vec![obj(rutherford)],
        Payment::from_pool(),
    );
    assert!(s3.pending.is_none());
    assert_eq!(s3.stack.len(), 1);
}

/// Saavik, Stoic Student: "Flash. Federation — When Saavik enters, she
/// deals X damage to target attacking or blocking creature an opponent
/// controls, where X is the number of creature types among non-Borg
/// creatures you control."
#[test]
fn saavik_deals_damage_by_creature_types_ignoring_borg() {
    let position = |bear: bool| {
        let mut s = white(Scenario::new(), 5)
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .hand(P0, &[SAAVIK_STOIC_STUDENT])
            .battlefield(P0, &[VEXING_DRONE])
            .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS]);
        if bear {
            s = s.battlefield(P0, &[BEAR_CUB]);
        }
        s.build()
    };
    for (bear, expected) in [(true, 3), (false, 2)] {
        let s = position(bear);
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let s = attack(&s, P1, &[angel], P0);
        let s = act(&s, GameAction::pass(P1));
        let s = resolve_top(&cast(
            &s,
            P0,
            &SAAVIK_STOIC_STUDENT,
            vec![],
            Payment::from_pool(),
        ));
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(lions)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "not attacking or blocking"
        );
        let s = resolve_all(&choose_targets(&s, P0, vec![obj(angel)]));
        // Saavik's own types (Vulcan, Advisor), plus Bear; the Borg count
        // for nothing.
        assert_eq!(s.object(angel).unwrap().damage, expected);
    }
}

/// Set Phasers to . . .: "Stun — Tap target creature and put a stun
/// counter on it." / "Kill — This spell deals 3 damage to target attacking
/// creature."
#[test]
fn set_phasers_to_stuns_or_kills() {
    let s = white(Scenario::new(), 1)
        .hand(P0, &[SET_PHASERS_TO])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let stunned = resolve_top(&try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 0).unwrap());
    let o = stunned.object(angel).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 1);
    assert!(
        try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 1).is_err(),
        "Kill needs an attacking creature"
    );
    let s = white(Scenario::new(), 1)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[SET_PHASERS_TO])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P1, &[lions], P0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_mode(&s, &SET_PHASERS_TO, vec![obj(angel)], 1).is_err(),
        "the Angel isn't attacking"
    );
    let killed = resolve_top(&try_mode(&s, &SET_PHASERS_TO, vec![obj(lions)], 1).unwrap());
    assert!(killed.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// Shields Up!: "Target artifact or creature you control gains hexproof
/// and indestructible until end of turn. If it's a creature, put a +1/+1
/// counter on it."
#[test]
fn shields_up_protects_an_artifact_or_a_creature() {
    let s = white(Scenario::new(), 2)
        .hand(P0, &[SHIELDS_UP])
        .battlefield(P0, &[BEAR_CUB, U_S_S_EXCELSIOR_CUTTING_EDGE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ship = s
        .find_on_battlefield(P0, &U_S_S_EXCELSIOR_CUTTING_EDGE)
        .unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let on_bear = resolve_top(&cast(
        &s,
        P0,
        &SHIELDS_UP,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert!(on_bear.has_keyword(bear, Keyword::Hexproof));
    assert!(on_bear.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(plus(&on_bear, bear), 1);
    let on_ship = resolve_top(&cast(
        &s,
        P0,
        &SHIELDS_UP,
        vec![obj(ship)],
        Payment::from_pool(),
    ));
    assert!(on_ship.has_keyword(ship, Keyword::Hexproof));
    assert!(on_ship.has_keyword(ship, Keyword::Indestructible));
    assert_eq!(plus(&on_ship, ship), 0, "not a creature");
    assert!(
        try_cast(&s, P0, &SHIELDS_UP, vec![obj(lions)], Payment::from_pool()).is_err(),
        "you control"
    );
}

/// Shuttle Ace: "During your turn, this creature has flying. Whenever this
/// creature becomes tapped, you gain 2 life."
#[test]
fn shuttle_ace_flies_on_your_turn_and_gains_life_when_tapped() {
    let mine = Scenario::new().battlefield(P0, &[SHUTTLE_ACE]).build();
    let ace = mine.find_on_battlefield(P0, &SHUTTLE_ACE).unwrap();
    assert!(mine.has_keyword(ace, Keyword::Flying));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHUTTLE_ACE])
        .build();
    let ace2 = theirs.find_on_battlefield(P0, &SHUTTLE_ACE).unwrap();
    assert!(!theirs.has_keyword(ace2, Keyword::Flying), "not your turn");
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHUTTLE_ACE])
        .build();
    let ace = s.find_on_battlefield(P0, &SHUTTLE_ACE).unwrap();
    let s = resolve_all(&attack(&s, P0, &[ace], P1));
    assert_eq!(s.player(P0).life, 22);
}

/// Sulu, Space Swashbuckler: "First strike. Whenever Sulu becomes tapped,
/// if an Equipment or Spacecraft entered the battlefield under your control
/// this turn, draw a card."
#[test]
fn sulu_draws_when_tapped_after_a_spacecraft_entered() {
    let s = white(Scenario::new(), 5)
        .hand(P0, &[U_S_S_EXCELSIOR_CUTTING_EDGE, SET_PHASERS_TO])
        .battlefield(P0, &[SULU_SPACE_SWASHBUCKLER])
        .unknown_library(P0, 5)
        .build();
    let sulu = s.find_on_battlefield(P0, &SULU_SPACE_SWASHBUCKLER).unwrap();
    assert!(s.has_keyword(sulu, Keyword::FirstStrike));
    // Without one: nothing.
    let plain = resolve_all(&try_mode(&s, &SET_PHASERS_TO, vec![obj(sulu)], 0).unwrap());
    assert!(plain.object(sulu).unwrap().tapped);
    assert_eq!(plain.player(P0).hand.len(), 1);
    // After a Spacecraft entered under your control.
    let s = resolve_all(&cast(
        &s,
        P0,
        &U_S_S_EXCELSIOR_CUTTING_EDGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &U_S_S_EXCELSIOR_CUTTING_EDGE)
            .is_some()
    );
    let s = resolve_all(&try_mode(&s, &SET_PHASERS_TO, vec![obj(sulu)], 0).unwrap());
    assert!(s.object(sulu).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card (Phasers was cast)");
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Tactical Officer: "Battlefront — Whenever you attack while creatures you
/// control have total power 8 or greater, put a +1/+1 counter on this
/// creature. Untap it."
#[test]
fn tactical_officer_grows_and_untaps_when_total_power_is_eight() {
    let position = |others: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TACTICAL_OFFICER])
            .battlefield(P0, others)
            .build()
    };
    // 2 + 4 + 2 = 8: exactly enough, judged over every creature you control.
    let s = position(&[SERRA_ANGEL, BEAR_CUB]);
    let officer = s.find_on_battlefield(P0, &TACTICAL_OFFICER).unwrap();
    let s = resolve_all(&attack(&s, P0, &[officer], P1));
    assert_eq!(plus(&s, officer), 1);
    assert!(!s.object(officer).unwrap().tapped, "untapped");
    // 2 + 4 = 6.
    let s = position(&[SERRA_ANGEL]);
    let officer = s.find_on_battlefield(P0, &TACTICAL_OFFICER).unwrap();
    let s = attack(&s, P0, &[officer], P1);
    assert!(s.stack.is_empty(), "total power 6");
    assert!(s.object(officer).unwrap().tapped);
}

/// Bolts `target` from P0's Mountain.
fn bolt_with_mountain(s: &GameState, target: ObjectId) -> GameState {
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(target)],
        Payment::tap(&[mountain]),
    )
}

/// Tactical Officer (ruling): total power is judged as attackers are
/// declared; with the trigger on the stack and the total down to 6, it still
/// resolves.
#[test]
fn tactical_officer_still_resolves_when_power_drops_after_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TACTICAL_OFFICER, SERRA_ANGEL, HILL_GIANT, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let officer = s.find_on_battlefield(P0, &TACTICAL_OFFICER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[officer], P1);
    assert_eq!(s.stack.len(), 1, "2 + 4 + 3 = 9: the trigger");
    let s = resolve_all(&bolt_with_mountain(&s, giant));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(plus(&s, officer), 1, "total power 6 now; it still resolves");
    assert!(!s.object(officer).unwrap().tapped, "untapped");
}

/// Hologram Janeway (ruling): the same, with a target.
#[test]
fn hologram_janeway_still_resolves_when_power_drops_after_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HOLOGRAM_JANEWAY, BEAR_CUB, HILL_GIANT, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let janeway = s.find_on_battlefield(P0, &HOLOGRAM_JANEWAY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = choose_targets(&s, P0, vec![obj(janeway)]);
    let s = resolve_all(&bolt_with_mountain(&s, giant));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(plus(&s, janeway), 1, "total power 5 now; it still resolves");
}

/// Una Chin-Riley (ruling): the same, with a target attacking creature.
#[test]
fn una_still_resolves_when_power_drops_after_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[UNA_CHIN_RILEY_NUMBER_ONE, BEAR_CUB, HILL_GIANT, MOUNTAIN],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let una = s
        .find_on_battlefield(P0, &UNA_CHIN_RILEY_NUMBER_ONE)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[una], P1);
    let s = choose_targets(&s, P0, vec![obj(una)]);
    let s = resolve_all(&bolt_with_mountain(&s, giant));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(s.power(una), Some(6), "total power 6 now; +2/+0 anyway");
    assert!(s.has_keyword(una, Keyword::FirstStrike));
}

/// Test of Conviction: "Choose one — Battle Stations: put a +1/+1 counter
/// on each creature you control. Begin Negotiations: target opponent draws
/// a card. You draw two cards."
#[test]
fn test_of_conviction_pumps_the_team_or_draws() {
    let s = white(Scenario::new(), 2)
        .hand(P0, &[TEST_OF_CONVICTION])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let a = resolve_top(&try_mode(&s, &TEST_OF_CONVICTION, vec![], 0).unwrap());
    assert_eq!(
        (plus(&a, bear), plus(&a, lions), plus(&a, angel)),
        (1, 1, 0)
    );
    let b = resolve_top(&try_mode(&s, &TEST_OF_CONVICTION, vec![Target::Player(P1)], 1).unwrap());
    assert_eq!(b.player(P0).hand.len(), 2);
    assert_eq!(b.player(P1).hand.len(), 1);
}

/// Troubling Tribbles: "This creature can't block. At the beginning of your
/// upkeep, create a token that's a copy of this creature."
#[test]
fn troubling_tribbles_cant_block_and_multiplies() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TROUBLING_TRIBBLES])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let tribble = s.find_on_battlefield(P0, &TROUBLING_TRIBBLES).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: tribble,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );

    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[TROUBLING_TRIBBLES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let tribbles = s.find_all_on_battlefield(P0, &TROUBLING_TRIBBLES);
    assert_eq!(tribbles.len(), 2);
    assert!(tribbles.iter().any(|&t| s.object(t).unwrap().card.is_token));
}

/// Una Chin-Riley, Number One: "Battlefront — Whenever you attack while
/// creatures you control have total power 8 or greater, target attacking
/// creature gets +2/+0 and gains first strike until end of turn."
#[test]
fn una_pumps_an_attacker_when_total_power_is_eight() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UNA_CHIN_RILEY_NUMBER_ONE, SERRA_ANGEL, BEAR_CUB])
        .build();
    let una = s
        .find_on_battlefield(P0, &UNA_CHIN_RILEY_NUMBER_ONE)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[una, angel], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Bear isn't attacking"
    );
    let s = resolve_all(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!(s.power(angel), Some(6));
    assert!(s.has_keyword(angel, Keyword::FirstStrike));
    assert_eq!(s.power(una), Some(4));
    // Total power 4 + 4 = 8 already; with only Una and a Bear it is 6.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UNA_CHIN_RILEY_NUMBER_ONE, BEAR_CUB])
        .build();
    let una = s
        .find_on_battlefield(P0, &UNA_CHIN_RILEY_NUMBER_ONE)
        .unwrap();
    let s = attack(&s, P0, &[una], P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// U.S.S. Enterprise-A, Free Spirit: "Ward {2}. When it enters, create
/// three 1/1 red Officer creature tokens. Station. 6+ | Flying, lifelink"
#[test]
fn enterprise_a_makes_three_officers_and_flies_at_six() {
    let s = white(Scenario::new(), 5)
        .hand(P0, &[U_S_S_ENTERPRISE_A_FREE_SPIRIT])
        .battlefield(P0, &[SERRA_ANGEL, SERRA_ANGEL])
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &U_S_S_ENTERPRISE_A_FREE_SPIRIT,
        vec![],
        Payment::from_pool(),
    ));
    let officers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Officer Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(officers.len(), 3);
    assert!(
        officers
            .iter()
            .all(|&o| s.power(o) == Some(1) && s.toughness(o) == Some(1))
    );
    let ship = s
        .find_on_battlefield(P0, &U_S_S_ENTERPRISE_A_FREE_SPIRIT)
        .unwrap();
    assert!(!s.is_creature(ship), "below 6 charge counters");
    // Stationing the Angels (power 4 each) reaches 8.
    let angels = s.find_all_on_battlefield(P0, &SERRA_ANGEL);
    let station = |s: &GameState, creature: ObjectId| {
        let i = s
            .abilities_of(ship)
            .iter()
            .position(|a| *a == Ability::station())
            .unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![creature])],
            ..Payment::from_pool()
        };
        resolve_top(&activate(s, P0, ship, i, vec![], payment).unwrap())
    };
    let s = station(&s, angels[0]);
    assert!(!s.is_creature(ship));
    let s = station(&s, angels[1]);
    assert!(s.is_creature(ship));
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert!(s.has_keyword(ship, Keyword::Lifelink));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(5), Some(5)));
}

/// U.S.S. Excelsior, Cutting Edge: "When it enters, destroy target tapped
/// creature an opponent controls. Station. 8+ | Flying"
#[test]
fn excelsior_destroys_a_tapped_opposing_creature() {
    let s = white(Scenario::new(), 4)
        .hand(P0, &[U_S_S_EXCELSIOR_CUTTING_EDGE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &U_S_S_EXCELSIOR_CUTTING_EDGE,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [grizzly, mine] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "untapped or yours"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Vexing Drone: "When this creature enters, tap target creature an
/// opponent controls."
#[test]
fn vexing_drone_taps_an_opposing_creature() {
    let s = white(Scenario::new(), 2)
        .hand(P0, &[VEXING_DRONE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &VEXING_DRONE, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.object(angel).unwrap().tapped);
}

fn token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

fn count_of(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

fn in_hand(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.player(p)
        .hand
        .iter()
        .filter(|h| s.object(**h).unwrap().card.oracle_id.as_ref() == Some(id))
        .count()
}

/// 70,000 Light-Years from Home: "Exile target creature or Spacecraft. Its
/// controller may search their library for a basic land card, reveal it, put
/// it into their hand, then shuffle."
#[test]
fn light_years_exiles_and_its_controller_may_fetch_a_basic_land() {
    let base = white(Scenario::new(), 2)
        .battlefield(P0, &[SWIFTFOOT_BOOTS])
        .battlefield(P1, &[BEAR_CUB, LUMEN_CLASS_FRIGATE])
        .library(P1, &[SHOCK, PLAINS, ISLAND])
        .hand(P0, &[_70_000_LIGHT_YEARS_FROM_HOME]);
    let s = base.clone().build();
    let boots = s.find_on_battlefield(P0, &SWIFTFOOT_BOOTS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ship = s.find_on_battlefield(P1, &LUMEN_CLASS_FRIGATE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &_70_000_LIGHT_YEARS_FROM_HOME,
            vec![obj(boots)],
            Payment::from_pool()
        )
        .is_err()
    );
    // The controller of the exiled creature fetches, not the caster.
    let c = resolve_top(&cast(
        &s,
        P0,
        &_70_000_LIGHT_YEARS_FROM_HOME,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    exiled(&c, &BEAR_CUB);
    let declined = option(&c, P1, 0);
    assert_eq!(in_hand(&declined, P1, &PLAINS), 0);
    let c = option(&c, P1, 1);
    let plains = find_in_library(&c, P1, &PLAINS).unwrap();
    let c = choose(&c, P1, vec![plains]);
    assert_eq!(in_hand(&c, P1, &PLAINS), 1);
    // A Spacecraft is a legal target too.
    let c = resolve_top(&cast(
        &s,
        P0,
        &_70_000_LIGHT_YEARS_FROM_HOME,
        vec![obj(ship)],
        Payment::from_pool(),
    ));
    exiled(&c, &LUMEN_CLASS_FRIGATE);
}

/// Andromedan Automatons: "When this creature enters, you may search your
/// library for any number of cards named Andromedan Automatons, reveal them,
/// put them into your hand, then shuffle."
#[test]
fn andromedan_automatons_fetches_every_copy() {
    let base = white(Scenario::new(), 3)
        .hand(P0, &[ANDROMEDAN_AUTOMATONS])
        .library(P0, &[ANDROMEDAN_AUTOMATONS, ANDROMEDAN_AUTOMATONS, PLAINS]);
    let s = base.build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ANDROMEDAN_AUTOMATONS,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let declined = option(&c, P0, 0);
    assert_eq!(in_hand(&declined, P0, &ANDROMEDAN_AUTOMATONS), 0);
    let c = option(&c, P0, 1);
    let found: Vec<ObjectId> = c
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| c.object(*id).unwrap().card.oracle_id.as_ref() == Some(&ANDROMEDAN_AUTOMATONS))
        .collect();
    let c = choose(&c, P0, found);
    assert_eq!(in_hand(&c, P0, &ANDROMEDAN_AUTOMATONS), 2);
    assert_eq!(in_hand(&c, P0, &PLAINS), 0);
}

/// Antagonist Incorporator: "Artifact creatures you control have 'Whenever
/// this creature deals combat damage to a player, you may pay {1}. If you
/// do, create a 1/1 colorless Borg artifact creature token.'"
#[test]
fn antagonist_incorporator_lets_artifact_creatures_make_borg() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ANTAGONIST_INCORPORATOR,
                ASSEMBLY_SPECIALIST,
                BEAR_CUB,
                PLAINS,
            ],
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let specialist = s.find_on_battlefield(P0, &ASSEMBLY_SPECIALIST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let hit = hit_unblocked(&s, specialist);
    let paid = resolve_top(&hit);
    let paid = pay(&paid, P0, Some(Payment::tap(&[plains])));
    assert_eq!(count_of(&paid, P0, &cards::token_ids::BORG), 1);
    let declined = resolve_top(&hit);
    let declined = pay(&declined, P0, None);
    assert_eq!(count_of(&declined, P0, &cards::token_ids::BORG), 0);
    // A creature that isn't an artifact gets nothing.
    let hit = hit_unblocked(&s, bear);
    assert!(hit.stack.is_empty());
}

/// Assembly Specialist: "When this creature enters, create a 1/1 colorless
/// Borg artifact creature token."
#[test]
fn assembly_specialist_makes_a_borg_artifact_creature() {
    let s = white(Scenario::new(), 2)
        .hand(P0, &[ASSEMBLY_SPECIALIST])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ASSEMBLY_SPECIALIST,
        vec![],
        Payment::from_pool(),
    )));
    let borg = s
        .permanents()
        .find(|o| o.card.oracle_id == Some(cards::token_ids::BORG))
        .unwrap()
        .id;
    let ch = s.characteristics(borg).unwrap();
    assert!(ch.has_type(CardType::Artifact) && ch.has_type(CardType::Creature));
    assert!(ch.has_subtype("Borg"));
    assert_eq!((s.power(borg), s.toughness(borg)), (Some(1), Some(1)));
}

/// Command Decision: "Choose one — Destroy target creature with power 4 or
/// greater. / Draw a card."
#[test]
fn command_decision_destroys_a_big_creature_or_draws() {
    let s = white(Scenario::new(), 4)
        .battlefield(P1, &[SHIVAN_DRAGON, BEAR_CUB])
        .hand(P0, &[COMMAND_DECISION, COMMAND_DECISION])
        .library(P0, &[PLAINS])
        .build();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &COMMAND_DECISION).unwrap();
    let small = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![obj(bear)])
            .payment(Payment::from_pool())
            .mode(Some(0))
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(small.is_err(), "power 2 is not 4 or greater");
    let d = resolve_top(&cast_mode(
        &s,
        P0,
        &COMMAND_DECISION,
        vec![obj(dragon)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(d.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none());
    let d = resolve_top(&cast_mode(
        &s,
        P0,
        &COMMAND_DECISION,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(in_hand(&d, P0, &PLAINS), 1);
}

/// Command Subadjunct: "Artifact creatures you control have vigilance."
#[test]
fn command_subadjunct_gives_artifact_creatures_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMAND_SUBADJUNCT, ASSEMBLY_SPECIALIST, BEAR_CUB])
        .battlefield(P1, &[ANDROMEDAN_AUTOMATONS])
        .build();
    let id = |p: PlayerId, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    assert!(s.has_keyword(id(P0, &COMMAND_SUBADJUNCT), Keyword::Vigilance));
    assert!(s.has_keyword(id(P0, &ASSEMBLY_SPECIALIST), Keyword::Vigilance));
    assert!(!s.has_keyword(id(P0, &BEAR_CUB), Keyword::Vigilance));
    assert!(!s.has_keyword(id(P1, &ANDROMEDAN_AUTOMATONS), Keyword::Vigilance));
}

/// Brad Boimler, Eager Ensign: "Whenever Brad Boimler becomes tapped, until
/// end of turn, if one or more counters would be put on a permanent you
/// control, that many plus one of each of those kinds of counters are put on
/// that permanent instead."
#[test]
fn brad_boimler_adds_a_counter_for_the_turn_once_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAD_BOIMLER_EAGER_ENSIGN, BEAR_CUB, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(
            P0,
            &[EMERGENCY_MEDICAL_HOLOGRAM, EMERGENCY_MEDICAL_HOLOGRAM],
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let brad = s
        .find_on_battlefield(P0, &BRAD_BOIMLER_EAGER_ENSIGN)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    // Before Brad taps: one counter.
    let early = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_MEDICAL_HOLOGRAM,
        vec![],
        Payment::tap(&[plains]),
    ));
    let early = resolve_top(&choose_targets(&early, P0, vec![obj(bear)]));
    assert_eq!(plus(&early, bear), 1);
    // Brad attacks and becomes tapped (no vigilance).
    let a = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = resolve_top(&attack(&a, P0, &[brad], P1));
    let a = advance_until(&a, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let a = resolve_top(&cast(
        &a,
        P0,
        &EMERGENCY_MEDICAL_HOLOGRAM,
        vec![],
        Payment::tap(&[plains]),
    ));
    let mine = resolve_top(&choose_targets(&a, P0, vec![obj(bear)]));
    assert_eq!(plus(&mine, bear), 2, "one plus one more");
    // An opponent's permanent isn't one you control.
    let other = resolve_top(&choose_targets(&a, P0, vec![obj(theirs)]));
    assert_eq!(plus(&other, theirs), 1);
}

/// Brad crews a Getaway Car (crew 1), which taps him: his trigger resolves
/// first, then the crew ability.
fn brad_crews(s: &GameState, brad: ObjectId) -> GameState {
    let car = s.find_on_battlefield(P0, &GETAWAY_CAR).unwrap();
    let crew = ability_index(s, car, "Crew");
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![brad])],
        ..Payment::from_pool()
    };
    resolve_all(&activate(s, P0, car, crew, vec![], payment).unwrap())
}

/// Brad Boimler: the replacement lasts until end of turn only: next turn a
/// permanent gets just the one counter again.
#[test]
fn brad_boimler_effect_ends_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAD_BOIMLER_EAGER_ENSIGN, BEAR_CUB, PLAINS])
        .hand(P0, &[EMERGENCY_MEDICAL_HOLOGRAM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let brad = s
        .find_on_battlefield(P0, &BRAD_BOIMLER_EAGER_ENSIGN)
        .unwrap();
    let a = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = resolve_top(&attack(&a, P0, &[brad], P1));
    let a = advance_until(&a, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let bear = a.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = a.find_on_battlefield(P0, &PLAINS).unwrap();
    let c = resolve_top(&cast(
        &a,
        P0,
        &EMERGENCY_MEDICAL_HOLOGRAM,
        vec![],
        Payment::tap(&[plains]),
    ));
    let c = resolve_top(&choose_targets(&c, P0, vec![obj(bear)]));
    assert_eq!(plus(&c, bear), 1, "the effect ended with the turn");
}

/// Brad Boimler: "that many plus one of each of those kinds of counters":
/// a +1/+1 counter and a lifelink counter at once each get one more.
#[test]
fn brad_boimler_adds_one_of_each_kind_put_at_once() {
    let lifelink = CounterKind::Named("lifelink".into());
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BRAD_BOIMLER_EAGER_ENSIGN,
                GETAWAY_CAR,
                BEAR_CUB,
                SWAMP,
                SWAMP,
            ],
        )
        .hand(P0, &[UNEXPECTED_FANGS])
        .build();
    let brad = s
        .find_on_battlefield(P0, &BRAD_BOIMLER_EAGER_ENSIGN)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&SWAMP))
        .map(|o| o.id)
        .collect();
    let c = brad_crews(&s, brad);
    let c = resolve_all(&cast(
        &c,
        P0,
        &UNEXPECTED_FANGS,
        vec![obj(bear)],
        Payment::tap(&swamps),
    ));
    assert_eq!(plus(&c, bear), 2, "+1/+1: one plus one more");
    assert_eq!(
        c.object(bear).unwrap().counter(&lifelink),
        2,
        "lifelink: one plus one more"
    );
}

/// Brad Boimler (ruling): a permanent that enters with counters gets one
/// more of each kind.
#[test]
fn brad_boimler_adds_a_counter_to_a_permanent_entering_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAD_BOIMLER_EAGER_ENSIGN, GETAWAY_CAR, PLAINS])
        .hand(P0, &[IRON_APPRENTICE])
        .build();
    let brad = s
        .find_on_battlefield(P0, &BRAD_BOIMLER_EAGER_ENSIGN)
        .unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let c = brad_crews(&s, brad);
    let c = resolve_all(&cast(
        &c,
        P0,
        &IRON_APPRENTICE,
        vec![],
        Payment::tap(&[plains]),
    ));
    let apprentice = c.find_on_battlefield(P0, &IRON_APPRENTICE).unwrap();
    assert_eq!(plus(&c, apprentice), 2, "enters with one, plus one more");
}

/// Brad Boimler: each resolution of his trigger adds another effect, so
/// becoming tapped twice in a turn adds two.
#[test]
fn brad_boimler_tapped_twice_adds_two() {
    let s = white(Scenario::new(), 2)
        .battlefield(
            P0,
            &[
                BRAD_BOIMLER_EAGER_ENSIGN,
                GETAWAY_CAR,
                DOT_7_REPAIR_SQUAD,
                BEAR_CUB,
                PLAINS,
            ],
        )
        .hand(P0, &[EMERGENCY_MEDICAL_HOLOGRAM])
        .build();
    let brad = s
        .find_on_battlefield(P0, &BRAD_BOIMLER_EAGER_ENSIGN)
        .unwrap();
    let squad = s.find_on_battlefield(P0, &DOT_7_REPAIR_SQUAD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let c = brad_crews(&s, brad);
    let i = ability_index(&c, squad, "Untap target creature");
    let c =
        resolve_all(&activate(&c, P0, squad, i, vec![obj(brad)], Payment::from_pool()).unwrap());
    assert!(!c.object(brad).unwrap().tapped);
    let c = brad_crews(&c, brad);
    let c = resolve_top(&cast(
        &c,
        P0,
        &EMERGENCY_MEDICAL_HOLOGRAM,
        vec![],
        Payment::tap(&[plains]),
    ));
    let c = resolve_top(&choose_targets(&c, P0, vec![obj(bear)]));
    assert_eq!(plus(&c, bear), 3, "one plus one more for each resolution");
}

fn black(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Black, n)
}

fn drain(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Conquest Mission: "Whenever a nontoken artifact you control enters, put a
/// quest counter on this enchantment. Create a 1/1 colorless Borg artifact
/// creature token. If this enchantment has six or more quest counters on it,
/// create two of those tokens instead."
#[test]
fn conquest_mission_counts_quests_and_makes_more_borg_at_six() {
    let quest = CounterKind::Named("quest".into());
    let base = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[CONQUEST_MISSION])
        .hand(P0, &[SWIFTFOOT_BOOTS]);
    let s = base.clone().build();
    let mission = s.find_on_battlefield(P0, &CONQUEST_MISSION).unwrap();
    let s = drain(&cast(
        &s,
        P0,
        &SWIFTFOOT_BOOTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(mission).unwrap().counter(&quest), 1);
    assert_eq!(count_of(&s, P0, &cards::token_ids::BORG), 1);
    // Five counters already: the sixth makes two tokens.
    let s = base
        .counters(P0, &CONQUEST_MISSION, quest.clone(), 5)
        .build();
    let mission = s.find_on_battlefield(P0, &CONQUEST_MISSION).unwrap();
    let s = drain(&cast(
        &s,
        P0,
        &SWIFTFOOT_BOOTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(mission).unwrap().counter(&quest), 6);
    assert_eq!(count_of(&s, P0, &cards::token_ids::BORG), 2);
}

/// Conquest Mission: tokens (even artifact ones) and the opponent's
/// artifacts don't count.
#[test]
fn conquest_mission_ignores_tokens_and_opponents_artifacts() {
    let quest = CounterKind::Named("quest".into());
    let s = white(Scenario::new(), 2)
        .battlefield(P0, &[CONQUEST_MISSION])
        .hand(P0, &[ASSEMBLY_SPECIALIST])
        .build();
    let mission = s.find_on_battlefield(P0, &CONQUEST_MISSION).unwrap();
    // The Specialist is a nontoken artifact (one counter, one Borg); its own
    // Borg token is an artifact token and adds nothing.
    let s = drain(&cast(
        &s,
        P0,
        &ASSEMBLY_SPECIALIST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(mission).unwrap().counter(&quest), 1);
    assert_eq!(count_of(&s, P0, &cards::token_ids::BORG), 2);
    // An opponent's artifact entering adds nothing.
    let s = Scenario::new()
        .mana(P1, ManaType::Colorless, 2)
        .active_player(P1)
        .battlefield(P0, &[CONQUEST_MISSION])
        .hand(P1, &[SWIFTFOOT_BOOTS])
        .build();
    let s = drain(&cast(
        &s,
        P1,
        &SWIFTFOOT_BOOTS,
        vec![],
        Payment::from_pool(),
    ));
    let mission = s.find_on_battlefield(P0, &CONQUEST_MISSION).unwrap();
    assert_eq!(s.object(mission).unwrap().counter(&quest), 0);
}

/// Deanna Troi, Psychic Counsel: "Other creatures you control enter with an
/// additional +1/+1 counter on them."
#[test]
fn deanna_troi_gives_other_creatures_a_counter() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[DEANNA_TROI_PSYCHIC_COUNSEL])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus(&s, bears), 1);
    let deanna = s
        .find_on_battlefield(P0, &DEANNA_TROI_PSYCHIC_COUNSEL)
        .unwrap();
    assert_eq!(plus(&s, deanna), 0);
    // She doesn't give herself one.
    let s = white(Scenario::new(), 2)
        .hand(P0, &[DEANNA_TROI_PSYCHIC_COUNSEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEANNA_TROI_PSYCHIC_COUNSEL,
        vec![],
        Payment::from_pool(),
    ));
    let deanna = s
        .find_on_battlefield(P0, &DEANNA_TROI_PSYCHIC_COUNSEL)
        .unwrap();
    assert_eq!(plus(&s, deanna), 0);
}

/// DOT-7 Repair Squad: "{1}{W}: Untap target creature. Activate only as a
/// sorcery and only once each turn."
#[test]
fn dot_7_untaps_a_creature_once_each_turn_at_sorcery_speed() {
    let s = white(Scenario::new(), 4)
        .battlefield(P0, &[DOT_7_REPAIR_SQUAD])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .build();
    let squad = s.find_on_battlefield(P0, &DOT_7_REPAIR_SQUAD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, squad, "Untap target creature");
    let u =
        resolve_top(&activate(&s, P0, squad, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(!u.object(bear).unwrap().tapped);
    assert!(
        activate(&u, P0, squad, i, vec![obj(bear)], Payment::from_pool()).is_err(),
        "only once each turn"
    );
    let late = white(Scenario::new(), 2)
        .battlefield(P0, &[DOT_7_REPAIR_SQUAD])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .step(Step::BeginningOfCombat)
        .build();
    let squad = late.find_on_battlefield(P0, &DOT_7_REPAIR_SQUAD).unwrap();
    let bear = late.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(&late, P0, squad, i, vec![obj(bear)], Payment::from_pool()).is_err(),
        "only as a sorcery"
    );
}

/// Dr. Beverly Crusher: "If you gaining life causes a triggered ability of a
/// permanent you control to trigger, that ability triggers an additional
/// time. Whenever you gain life, put a +1/+1 counter on Dr. Crusher."
#[test]
fn dr_crusher_grows_twice_when_you_gain_life() {
    let s = white(Scenario::new(), 1)
        .battlefield(P0, &[DR_BEVERLY_CRUSHER, BEAR_CUB])
        .hand(P0, &[EMERGENCY_MEDICAL_HOLOGRAM])
        .build();
    let crusher = s.find_on_battlefield(P0, &DR_BEVERLY_CRUSHER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_MEDICAL_HOLOGRAM,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![obj(bear)]);
    let c = drain(&c);
    assert_eq!(c.player(P0).life, 21);
    assert_eq!(plus(&c, crusher), 2, "her own trigger happens twice");
    // The opponent gaining life does nothing for her.
    let s = Scenario::new()
        .mana(P1, ManaType::White, 1)
        .active_player(P1)
        .battlefield(P0, &[DR_BEVERLY_CRUSHER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[EMERGENCY_MEDICAL_HOLOGRAM])
        .build();
    let crusher = s.find_on_battlefield(P0, &DR_BEVERLY_CRUSHER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P1,
        &EMERGENCY_MEDICAL_HOLOGRAM,
        vec![],
        Payment::from_pool(),
    ));
    let c = drain(&choose_targets(&c, P1, vec![obj(bear)]));
    assert_eq!(plus(&c, crusher), 0);
}

/// Dr. McCoy, Surly Surgeon: "When Dr. McCoy enters, put a +1/+1 counter on
/// another target creature you control. If another creature you control with
/// a +1/+1 counter on it would be destroyed, instead remove all +1/+1
/// counters from it and all damage already dealt to it is healed."
#[test]
fn dr_mccoy_counters_an_ally_on_entering() {
    let s = white(Scenario::new(), 4)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DR_MCCOY_SURLY_SURGEON])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DR_MCCOY_SURLY_SURGEON,
        vec![],
        Payment::from_pool(),
    ));
    let mccoy = c.find_on_battlefield(P0, &DR_MCCOY_SURLY_SURGEON).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(mccoy)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let c = resolve_top(&choose_targets(&c, P0, vec![obj(bear)]));
    assert_eq!(plus(&c, bear), 1);
}

#[test]
fn dr_mccoy_saves_a_creature_with_a_counter_from_destruction() {
    let s = black(Scenario::new(), 2)
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[DR_MCCOY_SURLY_SURGEON, BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[TERROR, LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plain = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Terror on the creature with counters: not destroyed, counters gone.
    let c = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    let bear_now = c.find_on_battlefield(P0, &BEAR_CUB).expect("survives");
    assert_eq!(plus(&c, bear_now), 0);
    // Lethal damage: counters removed and the damage is healed.
    let c = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    let bear_now = c.find_on_battlefield(P0, &BEAR_CUB).expect("survives");
    assert_eq!(plus(&c, bear_now), 0);
    assert_eq!(c.object(bear_now).unwrap().damage, 0);
    assert_eq!(c.power(bear_now), Some(2));
    // Without a counter, it dies.
    let c = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![obj(plain)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // McCoy himself isn't protected ("another").
    let s2 = black(Scenario::new(), 2)
        .battlefield(P0, &[DR_MCCOY_SURLY_SURGEON])
        .counters(P0, &DR_MCCOY_SURLY_SURGEON, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[TERROR])
        .build();
    let mccoy = s2.find_on_battlefield(P0, &DR_MCCOY_SURLY_SURGEON).unwrap();
    let c = resolve_top(&cast(
        &s2,
        P0,
        &TERROR,
        vec![obj(mccoy)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &DR_MCCOY_SURLY_SURGEON).is_none());
}

/// Emergency Medical Hologram: "When this creature enters, put a +1/+1
/// counter on target creature. You gain 1 life."
#[test]
fn emergency_medical_hologram_heals_a_creature() {
    let s = white(Scenario::new(), 1)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EMERGENCY_MEDICAL_HOLOGRAM])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_MEDICAL_HOLOGRAM,
        vec![],
        Payment::from_pool(),
    ));
    let c = drain(&choose_targets(&c, P0, vec![obj(bear)]));
    assert_eq!(plus(&c, bear), 1);
    assert_eq!(c.player(P0).life, 21);
    let h = c
        .find_on_battlefield(P0, &EMERGENCY_MEDICAL_HOLOGRAM)
        .unwrap();
    let ch = c.characteristics(h).unwrap();
    assert!(ch.has_type(CardType::Artifact) && ch.has_subtype("Illusion"));
}

/// Excalbian Gamemaster: "Strange new worlds — When this creature enters,
/// create X 1/1 red Officer creature tokens, where X is the number of
/// differently named lands you control."
#[test]
fn excalbian_gamemaster_makes_an_officer_per_differently_named_land() {
    let s = white(Scenario::new(), 6)
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[EXCALBIAN_GAMEMASTER])
        .build();
    let c = drain(&cast(
        &s,
        P0,
        &EXCALBIAN_GAMEMASTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        count_of(&c, P0, &cards::token_ids::OFFICER),
        3,
        "two Plains are one name; the opponent's land doesn't count"
    );
}

/// Excalbian Gamemaster: "Whenever this creature or another creature you
/// control dies, put a +1/+1 counter on target creature you control."
#[test]
fn excalbian_gamemaster_grows_a_creature_when_one_dies() {
    let s = black(Scenario::new(), 3)
        .battlefield(P0, &[EXCALBIAN_GAMEMASTER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TERROR, TERROR, TERROR])
        .build();
    let game = s.find_on_battlefield(P0, &EXCALBIAN_GAMEMASTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Another creature dies: the trigger targets the Gamemaster.
    let c = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    let c = drain(&choose_targets(&c, P0, vec![obj(game)]));
    assert_eq!(plus(&c, game), 1);
    // An opponent's creature dying doesn't trigger it.
    let c = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![obj(theirs)],
        Payment::from_pool(),
    ));
    assert!(c.pending.is_none() && c.stack.is_empty());
    // The Gamemaster itself dying: it counts, a creature that remains gets it.
    let c = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![obj(game)],
        Payment::from_pool(),
    ));
    let c = drain(&choose_targets(&c, P0, vec![obj(bear)]));
    assert_eq!(plus(&c, bear), 1);
}

/// Federation Field Medic: "Vigilance. When this creature enters, choose
/// one — Put a +1/+1 counter on target creature. It gains vigilance until end
/// of turn. / Draw a card if you control a permanent with a counter on it."
#[test]
fn federation_field_medic_counter_mode() {
    let s = white(Scenario::new(), 4)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FEDERATION_FIELD_MEDIC])
        .unknown_library(P0, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &FEDERATION_FIELD_MEDIC,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 0);
    let c = drain(&choose_targets(&c, P0, vec![obj(bear)]));
    assert_eq!(plus(&c, bear), 1);
    assert!(c.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn federation_field_medic_draws_only_with_a_counter() {
    let run = |with_counter: bool| {
        let mut sc = white(Scenario::new(), 4)
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[FEDERATION_FIELD_MEDIC])
            .library(P0, &[PLAINS]);
        if with_counter {
            sc = sc.counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let c = resolve_top(&cast(
            &s,
            P0,
            &FEDERATION_FIELD_MEDIC,
            vec![],
            Payment::from_pool(),
        ));
        drain(&option(&c, P0, 1))
    };
    assert_eq!(in_hand(&run(true), P0, &PLAINS), 1);
    assert_eq!(in_hand(&run(false), P0, &PLAINS), 0);
}

/// Free Borg Revolutionaries: "When this creature enters, creatures you
/// control get +1/+1 until end of turn. Basic landcycling {2}"
#[test]
fn free_borg_revolutionaries_pumps_the_team() {
    let s = white(Scenario::new(), 5)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FREE_BORG_REVOLUTIONARIES])
        .build();
    let c = drain(&cast(
        &s,
        P0,
        &FREE_BORG_REVOLUTIONARIES,
        vec![],
        Payment::from_pool(),
    ));
    let bear = c.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = c.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let borg = c
        .find_on_battlefield(P0, &FREE_BORG_REVOLUTIONARIES)
        .unwrap();
    assert_eq!(c.power(bear), Some(3));
    assert_eq!(c.power(borg), Some(5));
    assert_eq!(c.power(theirs), Some(2));
}

#[test]
fn free_borg_revolutionaries_basic_landcycles() {
    let s = white(Scenario::new(), 2)
        .hand(P0, &[FREE_BORG_REVOLUTIONARIES])
        .library(P0, &[SHOCK, PLAINS])
        .build();
    let card = s.find_in_hand(P0, &FREE_BORG_REVOLUTIONARIES).unwrap();
    let i = ability_index(&s, card, "cycling");
    let c = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let plains = find_in_library(&c, P0, &PLAINS).unwrap();
    let c = choose(&c, P0, vec![plains]);
    assert_eq!(in_hand(&c, P0, &PLAINS), 1);
    assert!(
        c.find_in_graveyard(P0, &FREE_BORG_REVOLUTIONARIES)
            .is_some()
    );
}

/// Ghost of Illyria: "When this creature enters, exile up to one other target
/// nonland permanent you control. Return that card to the battlefield under
/// its owner's control at the beginning of the next end step."
#[test]
fn ghost_of_illyria_blinks_a_permanent_at_end_step() {
    let s = white(Scenario::new(), 4)
        .battlefield(P0, &[BEAR_CUB, PLAINS])
        .hand(P0, &[GHOST_OF_ILLYRIA])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GHOST_OF_ILLYRIA,
        vec![],
        Payment::from_pool(),
    ));
    let ghost = c.find_on_battlefield(P0, &GHOST_OF_ILLYRIA).unwrap();
    for bad in [plains, ghost] {
        assert!(
            apply(
                &c,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a land or the Ghost itself is no legal target"
        );
    }
    // Up to one: nothing is exiled.
    let none = drain(&choose_targets(&c, P0, vec![]));
    assert!(none.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let c = resolve_top(&choose_targets(&c, P0, vec![obj(bear)]));
    assert!(c.find_on_battlefield(P0, &BEAR_CUB).is_none());
    exiled(&c, &BEAR_CUB);
    let c = advance_until(&c, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

fn station(s: &GameState, ship: ObjectId, creature: ObjectId) -> GameState {
    let i = s
        .abilities_of(ship)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![creature])],
        ..Payment::from_pool()
    };
    resolve_top(&activate(s, P0, ship, i, vec![], payment).unwrap())
}

/// Hologram Janeway: "Whenever you attack while creatures you control have
/// total power 8 or greater, put a +1/+1 counter on target creature."
#[test]
fn hologram_janeway_needs_total_power_eight_as_attackers_are_declared() {
    let big = Scenario::new()
        .battlefield(P0, &[HOLOGRAM_JANEWAY, SHIVAN_DRAGON, BEAR_CUB])
        .unknown_library(P1, 3)
        .build();
    let janeway = big.find_on_battlefield(P0, &HOLOGRAM_JANEWAY).unwrap();
    let bear = big.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // 3 + 5 + 2 = 10.
    let a = advance_until(&big, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = attack(&a, P0, &[bear], P1);
    let a = drain(&choose_targets(&a, P0, vec![obj(janeway)]));
    assert_eq!(plus(&a, janeway), 1, "the attacker needn't be Janeway");
    // 3 + 2 = 5: no trigger.
    let small = Scenario::new()
        .battlefield(P0, &[HOLOGRAM_JANEWAY, BEAR_CUB])
        .unknown_library(P1, 3)
        .build();
    let bear = small.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let a = advance_until(&small, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = attack(&a, P0, &[bear], P1);
    assert!(a.stack.is_empty() && a.pending.is_none());
    // Exactly 8 counts ("8 or greater"): Janeway 3 + a 5-power creature.
    let edge = Scenario::new()
        .battlefield(P0, &[HOLOGRAM_JANEWAY, SHIVAN_DRAGON])
        .unknown_library(P1, 3)
        .build();
    let dragon = edge.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let a = advance_until(&edge, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = attack(&a, P0, &[dragon], P1);
    assert!(matches!(a.pending, Some(Decision::TriggerTargets { .. })));
}

/// Malfunctioning Holodeck: "Ward {2}. When this artifact enters, exile
/// target nonland permanent an opponent controls until this artifact leaves
/// the battlefield."
#[test]
fn malfunctioning_holodeck_exiles_until_it_leaves() {
    let s = white(Scenario::new(), 3)
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, PLAINS])
        .hand(P0, &[MALFUNCTIONING_HOLODECK, SHATTER])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let land = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &MALFUNCTIONING_HOLODECK,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [mine, land] {
        assert!(
            apply(
                &c,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "an opponent's nonland permanent only"
        );
    }
    let c = resolve_top(&choose_targets(&c, P0, vec![obj(theirs)]));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    exiled(&c, &GRIZZLY_BEARS);
    let deck = c.find_on_battlefield(P0, &MALFUNCTIONING_HOLODECK).unwrap();
    let c = resolve_top(&cast(
        &c,
        P0,
        &SHATTER,
        vec![obj(deck)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn malfunctioning_holodeck_has_ward_two() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Red, 4)
        .battlefield(P0, &[MALFUNCTIONING_HOLODECK])
        .hand(P1, &[SHATTER, SHATTER])
        .build();
    let deck = s.find_on_battlefield(P0, &MALFUNCTIONING_HOLODECK).unwrap();
    let c = cast(&s, P1, &SHATTER, vec![obj(deck)], Payment::from_pool());
    let c = resolve_top(&c);
    let declined = pay(&c, P1, None);
    assert!(
        declined
            .find_on_battlefield(P0, &MALFUNCTIONING_HOLODECK)
            .is_some()
    );
    let paid = pay(&c, P1, Some(Payment::from_pool()));
    let paid = drain(&paid);
    assert!(
        paid.find_on_battlefield(P0, &MALFUNCTIONING_HOLODECK)
            .is_none()
    );
}

/// The Measure of a Man: "I — Exile up to one target nontoken artifact or
/// creature. II — Investigate. III — Return the exiled card to the
/// battlefield under its owner's control. You gain 2 life."
#[test]
fn the_measure_of_a_man_exiles_then_returns_the_card() {
    let s = white(Scenario::new(), 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, token(&cards::token_ids::BORG))
        .hand(P0, &[THE_MEASURE_OF_A_MAN])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let borg = s
        .permanents()
        .find(|o| o.card.oracle_id == Some(cards::token_ids::BORG))
        .unwrap()
        .id;
    let c = resolve_top(&cast(
        &s,
        P0,
        &THE_MEASURE_OF_A_MAN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(borg)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "nontoken only"
    );
    let c = resolve_top(&choose_targets(&c, P0, vec![obj(bears)]));
    exiled(&c, &GRIZZLY_BEARS);
    // Chapter II on P0's next turn.
    let c = advance_until(&c, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    assert_eq!(count_of(&c, P0, &cards::token_ids::CLUE), 1);
    // Chapter III the turn after: the card returns under its owner's
    // control, and the Saga is sacrificed.
    let c = advance_until(&c, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let life = c.player(P0).life;
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(c.player(P0).life, life + 2);
    assert!(c.find_on_battlefield(P0, &THE_MEASURE_OF_A_MAN).is_none());
}

#[test]
fn the_measure_of_a_man_exiles_an_artifact_too_or_nothing() {
    let s = white(Scenario::new(), 3)
        .battlefield(P1, &[SWIFTFOOT_BOOTS])
        .hand(P0, &[THE_MEASURE_OF_A_MAN])
        .build();
    let boots = s.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &THE_MEASURE_OF_A_MAN,
        vec![],
        Payment::from_pool(),
    ));
    let none = drain(&choose_targets(&c, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).is_some());
    let c = resolve_top(&choose_targets(&c, P0, vec![obj(boots)]));
    exiled(&c, &SWIFTFOOT_BOOTS);
}

/// Miles O'Brien, Transporter Ops: "When Miles O'Brien enters, return up to
/// one other target creature or artifact you control to its owner's hand. At
/// the beginning of each end step, if a permanent was returned to your hand
/// from the battlefield this turn, draw a card."
#[test]
fn miles_obrien_returns_a_permanent_and_draws_at_end_step() {
    let s = white(Scenario::new(), 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MILES_OBRIEN_TRANSPORTER_OPS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &MILES_OBRIEN_TRANSPORTER_OPS,
        vec![],
        Payment::from_pool(),
    ));
    let miles = c
        .find_on_battlefield(P0, &MILES_OBRIEN_TRANSPORTER_OPS)
        .unwrap();
    for bad in [miles, theirs] {
        assert!(
            apply(
                &c,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "another creature or artifact you control"
        );
    }
    let hand = c.player(P0).hand.len();
    let back = resolve_top(&choose_targets(&c, P0, vec![obj(bear)]));
    assert_eq!(in_hand(&back, P0, &BEAR_CUB), 1);
    let end = advance_until(&back, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let end = resolve_top(&end);
    assert_eq!(end.player(P0).hand.len(), hand + 2, "the Bear and a card");
    // Nothing returned: no card at the end step.
    let none = drain(&choose_targets(&c, P0, vec![]));
    let end = advance_until(&none, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(end.stack.is_empty());
    assert_eq!(end.player(P0).hand.len(), hand);
}

/// Miles O'Brien: "each end step": a permanent of yours returned to your
/// hand earlier on the opponent's turn draws at the opponent's end step.
#[test]
fn miles_obrien_draws_at_the_opponents_end_step_too() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PostcombatMain)
        .battlefield(P0, &[MILES_OBRIEN_TRANSPORTER_OPS, BEAR_CUB, ISLAND])
        .hand(P0, &[UNSUMMON])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![obj(bear)],
        Payment::tap(&[island]),
    ));
    assert_eq!(in_hand(&s, P0, &BEAR_CUB), 1);
    let hand = s.player(P0).hand.len();
    let end = advance_until(&s, |s| s.turn.step == Step::End && s.stack.len() == 1);
    assert_eq!(end.turn.active_player, P1);
    let end = resolve_top(&end);
    assert_eq!(end.player(P0).hand.len(), hand + 1, "drew a card");
}

/// Miles O'Brien: an opponent's permanent returned to its owner's hand isn't
/// "returned to your hand": no card at the end step.
#[test]
fn miles_obrien_ignores_an_opponents_permanent_returned_to_its_owner() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[MILES_OBRIEN_TRANSPORTER_OPS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[UNSUMMON])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![obj(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(in_hand(&s, P1, &GRIZZLY_BEARS), 1);
    let hand = s.player(P0).hand.len();
    let end = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(end.stack.is_empty(), "no trigger");
    assert_eq!(end.player(P0).hand.len(), hand);
}

/// The Needs of the Many: everything lasts until end of turn; a creature
/// that enters after it resolved doesn't get hexproof or indestructible
/// (rule 611.2c).
#[test]
fn the_needs_of_the_many_ends_at_end_of_turn_and_skips_later_creatures() {
    let s = white(Scenario::new(), 2)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, PLAINS])
        .hand(P0, &[THE_NEEDS_OF_THE_MANY, IRON_APPRENTICE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(grizzly)],
        ..Payment::from_pool()
    };
    let c = resolve_top(&cast(&s, P0, &THE_NEEDS_OF_THE_MANY, vec![], payment));
    let c = resolve_all(&cast(
        &c,
        P0,
        &IRON_APPRENTICE,
        vec![],
        Payment::tap(&[plains]),
    ));
    let late = c.find_on_battlefield(P0, &IRON_APPRENTICE).unwrap();
    assert!(!c.has_keyword(late, Keyword::Hexproof));
    assert!(!c.has_keyword(late, Keyword::Indestructible));
    assert!(c.has_keyword(bear, Keyword::Hexproof));
    let next = advance_until(&c, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(!next.has_keyword(bear, Keyword::Hexproof));
    assert!(!next.has_keyword(bear, Keyword::Indestructible));
    assert!(!next.player_has_hexproof(P0));
}

/// The Needs of the Many: "As an additional cost to cast this spell,
/// sacrifice a creature. Creatures you control gain hexproof and
/// indestructible until end of turn. You gain hexproof until end of turn.
/// Prevent all damage that would be dealt to you this turn. Exile The Needs
/// of the Many."
#[test]
fn the_needs_of_the_many_protects_you_and_your_creatures() {
    let s = white(Scenario::new(), 2)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[THE_NEEDS_OF_THE_MANY, LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(&s, P0, &THE_NEEDS_OF_THE_MANY, vec![], Payment::from_pool()).is_err(),
        "a creature must be sacrificed"
    );
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(grizzly)],
        ..Payment::from_pool()
    };
    let c = resolve_top(&cast(&s, P0, &THE_NEEDS_OF_THE_MANY, vec![], payment));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(c.has_keyword(bear, Keyword::Hexproof));
    assert!(c.has_keyword(bear, Keyword::Indestructible));
    assert!(c.player_has_hexproof(P0));
    exiled(&c, &THE_NEEDS_OF_THE_MANY);
    // Damage to you is prevented.
    let c = resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).life, 20);
}

/// Oberth-Class Starship: "When this Spacecraft enters, search your library
/// for a basic Plains card, reveal it, put it into your hand, then shuffle.
/// Station. 6+ | Flying"
#[test]
fn oberth_class_starship_fetches_a_plains_and_flies_at_six() {
    let s = white(Scenario::new(), 2)
        .library(P0, &[SHOCK, FOREST, PLAINS])
        .hand(P0, &[OBERTH_CLASS_STARSHIP])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &OBERTH_CLASS_STARSHIP,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let plains = find_in_library(&c, P0, &PLAINS).unwrap();
    let c = choose(&c, P0, vec![plains]);
    assert_eq!(in_hand(&c, P0, &PLAINS), 1);
    assert_eq!(in_hand(&c, P0, &FOREST), 0);
    let ship = c.find_on_battlefield(P0, &OBERTH_CLASS_STARSHIP).unwrap();
    assert!(!c.is_creature(ship));
    // Stationing with power-3 and power-3 creatures reaches 6.
    let s = Scenario::new()
        .battlefield(P0, &[OBERTH_CLASS_STARSHIP, HILL_GIANT, HILL_GIANT])
        .build();
    let ship = s.find_on_battlefield(P0, &OBERTH_CLASS_STARSHIP).unwrap();
    let giants = s.find_all_on_battlefield(P0, &HILL_GIANT);
    let s = station(&s, ship, giants[0]);
    assert!(!s.is_creature(ship), "3 charge counters");
    let s = station(&s, ship, giants[1]);
    assert!(s.is_creature(ship));
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(2), Some(2)));
}

/// Pet Sehlat: "This creature can't attack alone."
#[test]
fn pet_sehlat_cant_attack_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[PET_SEHLAT, BEAR_CUB])
        .unknown_library(P1, 3)
        .build();
    let sehlat = s.find_on_battlefield(P0, &PET_SEHLAT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let a = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let declare = |ids: &[ObjectId]| {
        apply(
            &a,
            GameAction::declare_attackers(
                P0,
                ids.iter()
                    .map(|id| AttackDeclaration {
                        attacker: *id,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&[sehlat]).is_err());
    assert!(declare(&[sehlat, bear]).is_ok());
    assert!(declare(&[bear]).is_ok());
}

/// Picard, Leading by Example: "{1}, {T}: Another target creature gets +X/+X
/// until end of turn, where X is Picard's power. Activate only as a sorcery."
#[test]
fn picard_leading_by_example_pumps_another_creature() {
    let s = white(Scenario::new(), 1)
        .battlefield(P0, &[PICARD_LEADING_BY_EXAMPLE, BEAR_CUB])
        .build();
    let picard = s
        .find_on_battlefield(P0, &PICARD_LEADING_BY_EXAMPLE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, picard, "Another target creature");
    assert!(
        activate(&s, P0, picard, i, vec![obj(picard)], Payment::from_pool()).is_err(),
        "another creature"
    );
    let c =
        resolve_top(&activate(&s, P0, picard, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!((c.power(bear), c.toughness(bear)), (Some(4), Some(4)));
    assert!(c.object(picard).unwrap().tapped);
    let late = white(Scenario::new(), 1)
        .battlefield(P0, &[PICARD_LEADING_BY_EXAMPLE, BEAR_CUB])
        .step(Step::BeginningOfCombat)
        .build();
    let picard = late
        .find_on_battlefield(P0, &PICARD_LEADING_BY_EXAMPLE)
        .unwrap();
    let bear = late.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(&late, P0, picard, i, vec![obj(bear)], Payment::from_pool()).is_err(),
        "only as a sorcery"
    );
}

/// Captain Jean-Luc Picard: "Other creatures you control get +1/+1. Whenever
/// you cast a creature or Spacecraft spell, create a 1/1 red Officer
/// creature token."
#[test]
fn captain_picard_anthem_and_officers_for_creature_and_spacecraft_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[CAPTAIN_JEAN_LUC_PICARD, BEAR_CUB])
        .hand(P0, &[GRIZZLY_BEARS, OBERTH_CLASS_STARSHIP, SWIFTFOOT_BOOTS])
        .library(P0, &[PLAINS])
        .build();
    let picard = s.find_on_battlefield(P0, &CAPTAIN_JEAN_LUC_PICARD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(picard), Some(2), "other creatures only");
    let c = drain(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(count_of(&c, P0, &cards::token_ids::OFFICER), 1);
    // A Spacecraft spell counts.
    let c = drain(&cast(
        &c,
        P0,
        &OBERTH_CLASS_STARSHIP,
        vec![],
        Payment::from_pool(),
    ));
    let c = if c.pending.is_some() {
        let plains = find_in_library(&c, P0, &PLAINS).unwrap();
        drain(&choose(&c, P0, vec![plains]))
    } else {
        c
    };
    assert_eq!(count_of(&c, P0, &cards::token_ids::OFFICER), 2);
    // A noncreature, non-Spacecraft spell doesn't.
    let c = drain(&cast(
        &c,
        P0,
        &SWIFTFOOT_BOOTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_of(&c, P0, &cards::token_ids::OFFICER), 2);
}

/// Captain Jean-Luc Picard: "Tap seven untapped Officers you control: Search
/// your library for a Spacecraft card, put it onto the battlefield with seven
/// charge counters on it, then shuffle."
#[test]
fn captain_picard_taps_seven_officers_for_a_spacecraft() {
    let mut sc = Scenario::new()
        .battlefield(P0, &[CAPTAIN_JEAN_LUC_PICARD])
        .library(P0, &[SHOCK, LUMEN_CLASS_FRIGATE, PLAINS]);
    for _ in 0..6 {
        sc = sc.permanent(P0, token(&cards::token_ids::OFFICER));
    }
    let s = sc.build();
    let picard = s.find_on_battlefield(P0, &CAPTAIN_JEAN_LUC_PICARD).unwrap();
    let officers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(cards::token_ids::OFFICER))
        .map(|o| o.id)
        .collect();
    assert_eq!(officers.len(), 6);
    let i = ability_index(&s, picard, "Tap seven untapped Officers");
    let six = Payment {
        additional: vec![AdditionalCost::Tap(officers.clone())],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, picard, i, vec![], six).is_err(),
        "six isn't seven"
    );
    let mut seven = officers.clone();
    seven.push(picard);
    let pay7 = Payment {
        additional: vec![AdditionalCost::Tap(seven)],
        ..Payment::from_pool()
    };
    let c = resolve_top(&activate(&s, P0, picard, i, vec![], pay7).unwrap());
    let frigate = find_in_library(&c, P0, &LUMEN_CLASS_FRIGATE).unwrap();
    let c = choose(&c, P0, vec![frigate]);
    let ship = c
        .find_on_battlefield(P0, &LUMEN_CLASS_FRIGATE)
        .expect("fetched");
    assert_eq!(
        c.object(ship)
            .unwrap()
            .counter(&mtg_engine::mechanics::station::charge()),
        7
    );
    assert!(c.object(picard).unwrap().tapped);
}

/// Peace in Our Time: "At the beginning of combat on each player's turn,
/// that player may draw a card. If they do, they can't attack this turn and
/// you put a peace counter on this enchantment."
#[test]
fn peace_in_our_time_trades_attacking_for_a_card() {
    let peace = CounterKind::Named("peace".into());
    let base = Scenario::new()
        .battlefield(P0, &[PEACE_IN_OUR_TIME, BEAR_CUB])
        .library(P0, &[PLAINS, PLAINS])
        .unknown_library(P1, 5);
    let s = base.build();
    let enchantment = s.find_on_battlefield(P0, &PEACE_IN_OUR_TIME).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    // Declined: no counter, and attacking is allowed.
    let declined = option(&c, P0, 0);
    assert_eq!(declined.object(enchantment).unwrap().counter(&peace), 0);
    let a = advance_until(&declined, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &a,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
    // Accepted: a card, a counter, and no attacking this turn.
    let drew = option(&c, P0, 1);
    assert_eq!(in_hand(&drew, P0, &PLAINS), 1);
    assert_eq!(drew.object(enchantment).unwrap().counter(&peace), 1);
    let after = advance_until(&drew, |s| {
        s.turn.step == Step::End || matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    if let Some(Decision::DeclareAttackers { .. }) = after.pending {
        assert!(
            apply(
                &after,
                GameAction::declare_attackers(
                    P0,
                    vec![AttackDeclaration {
                        attacker: bear,
                        target: AttackTarget::Player(P1)
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
}

#[test]
fn peace_in_our_time_also_works_on_the_opponents_turn() {
    let peace = CounterKind::Named("peace".into());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PEACE_IN_OUR_TIME])
        .library(P1, &[PLAINS])
        .unknown_library(P0, 5)
        .build();
    let enchantment = s.find_on_battlefield(P0, &PEACE_IN_OUR_TIME).unwrap();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    let c = option(&c, P1, 1);
    assert_eq!(in_hand(&c, P1, &PLAINS), 1);
    assert_eq!(
        c.object(enchantment).unwrap().counter(&peace),
        1,
        "its controller gets the counter"
    );
}

#[test]
fn peace_in_our_time_wins_at_twelve_counters() {
    let peace = CounterKind::Named("peace".into());
    let upkeep = |n: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[PEACE_IN_OUR_TIME])
            .counters(P0, &PEACE_IN_OUR_TIME, peace.clone(), n)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority.is_some()
        });
        drain(&s)
    };
    assert_eq!(upkeep(12).status, GameStatus::Finished { winner: Some(P0) });
    assert_eq!(upkeep(11).status, GameStatus::InProgress);
}

/// Captain Benjamin Sisko makes an Officer for each dilemma you faced this
/// turn (rule 700.17).
#[test]
fn captain_sisko_makes_an_officer_per_dilemma() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_BENJAMIN_SISKO])
        .hand(P0, &[BOROS_CHARM, BOROS_CHARM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .library(P0, &[ISLAND; 3])
        .build();
    let s = (0..2).fold(s, |s, _| {
        let charm = s.find_in_hand(P0, &BOROS_CHARM).unwrap();
        resolve_top(&act(
            &s,
            GameAction::cast(P0, charm)
                .mode(1)
                .payment(Payment::from_pool())
                .build(),
        ))
    });
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let officers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Officer Token")
        .count();
    assert_eq!(officers, 2);
}

/// Sisko: only dilemmas you faced count; an opponent's modal spell gives you
/// no Officer.
#[test]
fn captain_sisko_ignores_an_opponents_dilemma() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_BENJAMIN_SISKO])
        .hand(P1, &[BOROS_CHARM])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let s = act(&s, GameAction::pass(P0));
    let charm = s.find_in_hand(P1, &BOROS_CHARM).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P1, charm)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let officers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Officer Token")
        .count();
    assert_eq!(officers, 0);
}

/// Sisko's activated ability casts spells from the top five free, up to
/// the number of Officers you control (Sisko himself: one).
#[test]
fn captain_sisko_casts_spells_up_to_the_officers_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_BENJAMIN_SISKO])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let sisko = s.find_on_battlefield(P0, &CAPTAIN_BENJAMIN_SISKO).unwrap();
    let index = ability_index(&s, sisko, "Exile the top five");
    let s = activate(&s, P0, sisko, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 5);
    let find = |s: &GameState, card: OracleId| {
        s.exile
            .iter()
            .copied()
            .find(|id| {
                s.object(*id)
                    .is_some_and(|o| o.card.oracle_id.as_ref() == Some(&card))
            })
            .unwrap()
    };
    let free = || Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    let bears = find(&s, GRIZZLY_BEARS);
    assert!(
        cast_from(&s, P0, bears, vec![], free()).is_err(),
        "mana value 2 is more than one Officer"
    );
    let bolt = find(&s, LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Beam me up (rule 702.196a): the payment of a beam me up cast, returning
/// `returned` to its owner's hand.
fn pay_with(returned: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::BeamMeUp),
        additional: vec![AdditionalCost::Return(returned)],
        ..Payment::from_pool()
    }
}

fn is_exiled(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

/// Federation Resupply: "Search your library for an Aura, Equipment, or
/// Spacecraft card, reveal it, put it into your hand, then shuffle. Beam me
/// up {3}{W}"
#[test]
fn federation_resupply_fetches_an_aura_equipment_or_spacecraft() {
    let position = |zone_graveyard: bool| {
        let mut s = white(Scenario::new(), 4)
            .battlefield(P0, &[BEAR_CUB])
            .library(
                P0,
                &[
                    BEAR_CUB,
                    ENTERPRISE_NX_01,
                    CAPTAINS_TUTELAGE,
                    ANCESTRAL_BLADE,
                ],
            );
        s = if zone_graveyard {
            s.graveyard(P0, &[FEDERATION_RESUPPLY])
        } else {
            s.hand(P0, &[FEDERATION_RESUPPLY])
        };
        s.build()
    };
    // From hand for {1}{W}.
    let s = position(false);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEDERATION_RESUPPLY,
        vec![],
        Payment::from_pool(),
    ));
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an Aura, Equipment or Spacecraft"
    );
    for wanted in [ENTERPRISE_NX_01, CAPTAINS_TUTELAGE, ANCESTRAL_BLADE] {
        let card = find_in_library(&s, P0, &wanted).unwrap();
        let got = choose(&s, P0, vec![card]);
        assert!(got.find_in_hand(P0, &wanted).is_some());
    }
    // Beam me up from the graveyard.
    let s = position(true);
    let card = s.find_in_graveyard(P0, &FEDERATION_RESUPPLY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let cast = cast_from(&s, P0, card, vec![], pay_with(bear)).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{3}}{{W}} paid");
    assert!(cast.find_in_hand(P0, &BEAR_CUB).is_some(), "returned");
    let s = resolve_top(&cast);
    let ship = find_in_library(&s, P0, &ENTERPRISE_NX_01).unwrap();
    let s = choose(&s, P0, vec![ship]);
    assert!(s.find_in_hand(P0, &ENTERPRISE_NX_01).is_some());
    assert!(s.find_in_graveyard(P0, &FEDERATION_RESUPPLY).is_none());
    assert!(is_exiled(&s, &FEDERATION_RESUPPLY));
}

/// Pure Energy: "Distribute two +1/+1 counters among one or two target
/// creatures. Beam me up {2}{W}"
#[test]
fn pure_energy_distributes_two_counters() {
    let position = |graveyard: bool| {
        let s = white(Scenario::new(), 3).battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS]);
        let s = if graveyard {
            s.graveyard(P0, &[PURE_ENERGY])
        } else {
            s.hand(P0, &[PURE_ENERGY])
        };
        s.build()
    };
    let s = position(false);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    // Both on one creature.
    let one = resolve_top(&cast(
        &s,
        P0,
        &PURE_ENERGY,
        vec![obj(bear), obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&one, bear), 2);
    // One each.
    let two = resolve_top(&cast(
        &s,
        P0,
        &PURE_ENERGY,
        vec![obj(bear), obj(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((plus(&two, bear), plus(&two, lions)), (1, 1));
    // Beam me up: returning the Lions, the counters go on the Bear.
    let s = position(true);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_graveyard(P0, &PURE_ENERGY).unwrap();
    let cast = cast_from(&s, P0, card, vec![obj(bear), obj(bear)], pay_with(lions)).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{2}}{{W}} paid");
    assert!(cast.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let s = resolve_top(&cast);
    assert_eq!(plus(&s, bear), 2);
    assert!(s.find_in_graveyard(P0, &PURE_ENERGY).is_none());
    assert!(is_exiled(&s, &PURE_ENERGY));
}

/// There's Coffee in that Nebula: "Look at the top five cards of your
/// library. You may reveal a Plains card or nonland permanent card with mana
/// value 3 or less from among them and put it into your hand. Put the rest
/// on the bottom in a random order. Beam me up {2}{W}"
#[test]
fn theres_coffee_in_that_nebula_finds_a_plains_or_a_cheap_permanent() {
    let position = |graveyard: bool| {
        let s = white(Scenario::new(), 3)
            .battlefield(P0, &[BEAR_CUB])
            .library(
                P0,
                &[
                    SERRA_ANGEL,
                    FOREST,
                    PLAINS,
                    BEAR_CUB,
                    SET_PHASERS_TO,
                    ISLAND,
                ],
            );
        let s = if graveyard {
            s.graveyard(P0, &[THERES_COFFEE_IN_THAT_NEBULA])
        } else {
            s.hand(P0, &[THERES_COFFEE_IN_THAT_NEBULA])
        };
        s.build()
    };
    let s = position(false);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THERES_COFFEE_IN_THAT_NEBULA,
        vec![],
        Payment::from_pool(),
    ));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let phasers = find_in_library(&s, P0, &SET_PHASERS_TO).unwrap();
    for bad in [angel, forest, phasers] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only a Plains or a nonland permanent with mana value 3 or less"
        );
    }
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let got = choose(&s, P0, vec![plains]);
    assert!(got.find_in_hand(P0, &PLAINS).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
    // Beam me up.
    let s = position(true);
    let card = s
        .find_in_graveyard(P0, &THERES_COFFEE_IN_THAT_NEBULA)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cast = cast_from(&s, P0, card, vec![], pay_with(bear)).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{2}}{{W}} paid");
    let s = resolve_top(&cast);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(
        s.find_in_graveyard(P0, &THERES_COFFEE_IN_THAT_NEBULA)
            .is_none()
    );
    assert!(is_exiled(&s, &THERES_COFFEE_IN_THAT_NEBULA));
}

/// Pure Energy: one or two targets, so no target and three listed targets
/// are refused.
#[test]
fn pure_energy_refuses_zero_targets_and_three_listings() {
    let s = white(Scenario::new(), 3)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[PURE_ENERGY])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    for targets in [vec![], vec![obj(bear), obj(lions), obj(bear)]] {
        assert!(
            try_cast(&s, P0, &PURE_ENERGY, targets, Payment::from_pool()).is_err(),
            "two counters among one or two targets"
        );
    }
}

/// Pure Energy (ruling): the division is fixed on casting; if one of two
/// targets is gone on resolution, the other still gets exactly one counter.
#[test]
fn pure_energy_gives_the_remaining_target_only_its_share() {
    let s = white(Scenario::new(), 2)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, ISLAND])
        .hand(P0, &[PURE_ENERGY, UNSUMMON])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let c = cast(
        &s,
        P0,
        &PURE_ENERGY,
        vec![obj(bear), obj(lions)],
        Payment::from_pool(),
    );
    let c = cast(&c, P0, &UNSUMMON, vec![obj(lions)], Payment::tap(&[island]));
    let c = resolve_all(&c);
    assert_eq!(in_hand(&c, P0, &SAVANNAH_LIONS), 1);
    assert_eq!(plus(&c, bear), 1, "just its own counter");
}

/// There's Coffee in that Nebula: a nonland permanent with mana value 3 or
/// less is taken, and the other four of the five looked-at cards go to the
/// bottom, the card below them staying on top.
#[test]
fn theres_coffee_in_that_nebula_puts_the_rest_on_the_bottom() {
    let s = white(Scenario::new(), 3)
        .library(
            P0,
            &[
                SERRA_ANGEL,
                FOREST,
                PLAINS,
                BEAR_CUB,
                SET_PHASERS_TO,
                ISLAND,
            ],
        )
        .hand(P0, &[THERES_COFFEE_IN_THAT_NEBULA])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THERES_COFFEE_IN_THAT_NEBULA,
        vec![],
        Payment::from_pool(),
    ));
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(in_hand(&s, P0, &BEAR_CUB), 1);
    let name = |id: &ObjectId| s.object(*id).unwrap().card.oracle_id.clone().unwrap();
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 5);
    assert_eq!(name(&library[0]), ISLAND, "the sixth card stays on top");
    let mut rest: Vec<OracleId> = library[1..].iter().map(name).collect();
    rest.sort();
    let mut expected = vec![SERRA_ANGEL, FOREST, PLAINS, SET_PHASERS_TO];
    expected.sort();
    assert_eq!(rest, expected, "the other four are on the bottom");
}

/// Conquest Mission (ruling): if it left the battlefield before its trigger
/// resolves, the counters it last had decide between one and two tokens, and
/// no counter is put on it.
#[test]
fn conquest_mission_uses_its_last_known_counters_when_it_has_left() {
    let quest = CounterKind::Named("quest".into());
    for (counters, tokens) in [(5, 1), (6, 2)] {
        let s = Scenario::new()
            .mana(P0, ManaType::Colorless, 2)
            .battlefield(P0, &[CONQUEST_MISSION, PLAINS, PLAINS])
            .counters(P0, &CONQUEST_MISSION, quest.clone(), counters)
            .hand(P0, &[SWIFTFOOT_BOOTS, DISENCHANT])
            .build();
        let mission = s.find_on_battlefield(P0, &CONQUEST_MISSION).unwrap();
        let plains: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.oracle_id.as_ref() == Some(&PLAINS))
            .map(|o| o.id)
            .collect();
        let c = resolve_top(&cast(
            &s,
            P0,
            &SWIFTFOOT_BOOTS,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(c.stack.len(), 1, "the Mission's trigger");
        let c = cast(
            &c,
            P0,
            &DISENCHANT,
            vec![obj(mission)],
            Payment::tap(&plains),
        );
        let c = resolve_all(&c);
        assert!(c.find_on_battlefield(P0, &CONQUEST_MISSION).is_none());
        assert_eq!(
            count_of(&c, P0, &cards::token_ids::BORG),
            tokens,
            "{counters} counters when it left"
        );
    }
}

/// Malfunctioning Holodeck (610.3): if it leaves the battlefield before its
/// trigger resolves, nothing is exiled.
#[test]
fn malfunctioning_holodeck_exiles_nothing_if_it_left_first() {
    let s = white(Scenario::new(), 3)
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MALFUNCTIONING_HOLODECK, DISENCHANT])
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&PLAINS))
        .map(|o| o.id)
        .collect();
    let c = resolve_top(&cast(
        &s,
        P0,
        &MALFUNCTIONING_HOLODECK,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![obj(theirs)]);
    let deck = c.find_on_battlefield(P0, &MALFUNCTIONING_HOLODECK).unwrap();
    let c = cast(&c, P0, &DISENCHANT, vec![obj(deck)], Payment::tap(&plains));
    let c = resolve_all(&c);
    assert!(
        c.find_on_battlefield(P0, &MALFUNCTIONING_HOLODECK)
            .is_none()
    );
    assert!(
        c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "never exiled"
    );
}
