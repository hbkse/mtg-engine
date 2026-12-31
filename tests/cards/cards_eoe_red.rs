//! Behaviour tests for the red Edge of Eternities (EOE) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn warp(sources: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Warp),
        ..Payment::tap(sources)
    }
}

/// Full Bore: "+3/+2 until end of turn. If that creature was cast for its
/// warp cost, it also gains trample and haste until end of turn."
#[test]
fn full_bore_gives_trample_and_haste_to_a_warped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[POSSIBILITY_TECHNICIAN, FULL_BORE])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[MOUNTAIN; 3])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &POSSIBILITY_TECHNICIAN,
        vec![],
        warp(&mountains[..2]),
    ));
    let s = resolve_top(&s); // its enters trigger
    let technician = s.find_on_battlefield(P0, &POSSIBILITY_TECHNICIAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bore = |s: &GameState, target| {
        resolve_top(&cast(
            s,
            P0,
            &FULL_BORE,
            vec![Target::Object(target)],
            Payment::tap(&mountains[2..]),
        ))
    };
    let s2 = bore(&s, technician);
    assert_eq!(s2.power(technician), Some(6));
    assert_eq!(s2.toughness(technician), Some(5));
    assert!(s2.has_keyword(technician, Keyword::Trample));
    assert!(s2.has_keyword(technician, Keyword::Haste));
    let s3 = bore(&s, bear);
    assert_eq!(s3.power(bear), Some(5));
    assert!(
        !s3.has_keyword(bear, Keyword::Trample),
        "not cast for its warp cost"
    );
}

/// Plasma Bolt: "deals 2 damage to any target. Void — 3 damage instead if
/// a nonland permanent left the battlefield this turn or a spell was warped
/// this turn."
#[test]
fn plasma_bolt_deals_three_with_void() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[PLASMA_BOLT, PLASMA_BOLT, POSSIBILITY_TECHNICIAN])
        .library(P0, &[MOUNTAIN; 3])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bolt = |s: &GameState, land: usize| {
        resolve_top(&cast(
            s,
            P0,
            &PLASMA_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[land..land + 1]),
        ))
    };
    let s = bolt(&s, 0);
    assert_eq!(s.player(P1).life, 18);
    let s = cast(
        &s,
        P0,
        &POSSIBILITY_TECHNICIAN,
        vec![],
        warp(&mountains[1..]),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = Scenario::new().battlefield(P0, &[MOUNTAIN]).add_to(&s);
    let fresh = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLASMA_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&fresh[3..]),
    ));
    assert_eq!(s.player(P1).life, 15, "a spell was warped this turn");
}

/// Possibility Technician: "Whenever this creature or another Kavu you
/// control enters, exile the top card of your library. For as long as that
/// card remains exiled, you may play it if you control a Kavu."
#[test]
fn possibility_technician_exiles_cards_playable_while_you_control_a_kavu() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[POSSIBILITY_TECHNICIAN, LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN, BEAR_CUB])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &POSSIBILITY_TECHNICIAN,
        vec![],
        Payment::tap(&mountains[..3]),
    ));
    let s = resolve_top(&s);
    let exiled_land = exiled(&s, &MOUNTAIN);
    let play = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, exiled_land).build(),
            &ApplyFlags::NONE,
        )
    };
    let played = play(&s).unwrap();
    assert_eq!(played.find_all_on_battlefield(P0, &MOUNTAIN).len(), 5);
    // Without a Kavu, the card can't be played.
    let technician = s.find_on_battlefield(P0, &POSSIBILITY_TECHNICIAN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(technician)],
        Payment::tap(&mountains[3..]),
    ));
    assert!(s.find_on_battlefield(P0, &POSSIBILITY_TECHNICIAN).is_none());
    assert!(play(&s).is_err());
}

/// Tannuk, Steadfast Second: "Other creatures you control have haste.
/// Artifact cards and red creature cards in your hand have warp {2}{R}."
#[test]
fn tannuk_gives_haste_and_warp() {
    let s = Scenario::new()
        .battlefield(P0, &[TANNUK_STEADFAST_SECOND, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SLICKSHOT_SHOW_OFF, BEAR_CUB])
        .build();
    let tannuk = s.find_on_battlefield(P0, &TANNUK_STEADFAST_SECOND).unwrap();
    assert!(!s.has_keyword(tannuk, Keyword::Haste), "other creatures");
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    // A green creature card doesn't get warp.
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], warp(&mountains)).is_err());
    // A red creature card has warp {2}{R}.
    assert!(try_cast(&s, P0, &SLICKSHOT_SHOW_OFF, vec![], warp(&mountains[..2])).is_err());
    let s = cast(&s, P0, &SLICKSHOT_SHOW_OFF, vec![], warp(&mountains));
    let s = resolve_top(&s);
    let slickshot = s.find_on_battlefield(P0, &SLICKSHOT_SHOW_OFF).unwrap();
    assert!(s.has_keyword(slickshot, Keyword::Haste));
    assert_eq!(s.delayed_triggers.len(), 1, "exiled at the next end step");
}

// ----- Collector numbers 129–148 --------------------------------------------

fn red(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Red, n)
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn count_of(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

fn charge() -> CounterKind {
    mtg_engine::mechanics::station::charge()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn cast_warped() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Warp),
        ..Payment::from_pool()
    }
}

/// Passes until the end step with `n` objects on the stack.
fn end_step(s: &GameState, n: usize) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End && s.stack.len() == n)
}

/// Passes until the active player is asked to declare attackers.
fn to_attack(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Bombard: "deals 4 damage to target creature."
#[test]
fn bombard_deals_four_to_a_creature() {
    let s = red(Scenario::new(), 3)
        .hand(P0, &[BOMBARD])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BOMBARD,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOMBARD,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Cut Propulsion: "Target creature deals damage to itself equal to its
/// power. If that creature has flying, it deals twice that much damage to
/// itself instead."
#[test]
fn cut_propulsion_doubles_against_fliers() {
    let s = red(Scenario::new(), 3)
        .hand(P0, &[CUT_PROPULSION])
        .battlefield(P1, &[NOVA_HELLKITE, FRONTLINE_WAR_RAGER])
        .build();
    let hellkite = s.find_on_battlefield(P1, &NOVA_HELLKITE).unwrap();
    let rager = s.find_on_battlefield(P1, &FRONTLINE_WAR_RAGER).unwrap();
    let cut = |target| {
        resolve_top(&cast(
            &s,
            P0,
            &CUT_PROPULSION,
            vec![obj(target)],
            Payment::from_pool(),
        ))
    };
    let s1 = cut(rager);
    assert_eq!(s1.object(rager).unwrap().damage, 2, "its power");
    let s2 = cut(hellkite);
    assert!(
        s2.find_on_battlefield(P1, &NOVA_HELLKITE).is_none(),
        "a 4/5 flier takes 8"
    );
}

/// Debris Field Crusher: "When this Spacecraft enters, it deals 3 damage to
/// any target. Station. 8+ | Flying; {1}{R}: This Spacecraft gets +2/+0
/// until end of turn."
#[test]
fn debris_field_crusher_shoots_on_entering_and_pumps_at_eight() {
    let s = red(Scenario::new(), 5)
        .hand(P0, &[DEBRIS_FIELD_CRUSHER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEBRIS_FIELD_CRUSHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    let position = |n: u32| {
        red(Scenario::new(), 2)
            .battlefield(P0, &[DEBRIS_FIELD_CRUSHER])
            .counters(P0, &DEBRIS_FIELD_CRUSHER, charge(), n)
            .build()
    };
    let s = position(7);
    let ship = s.find_on_battlefield(P0, &DEBRIS_FIELD_CRUSHER).unwrap();
    assert!(!s.is_creature(ship));
    let has_pump = |s: &GameState| {
        s.abilities_of(ship).iter().any(|a| {
            matches!(a, Ability::Activated(x)
                if x.text.as_deref().is_some_and(|t| t.starts_with("{1}{R}")))
        })
    };
    assert!(!has_pump(&s), "the pump is part of the 8+ striation");
    let s = position(8);
    assert!(s.is_creature(ship));
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert!(has_pump(&s));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(1), Some(5)));
    let i = ability_index(&s, ship, "{1}{R}");
    let s = resolve_top(&activate(&s, P0, ship, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(ship), Some(3));
}

/// Devastating Onslaught: "Create X tokens that are copies of target
/// artifact or creature you control. Those tokens gain haste until end of
/// turn. Sacrifice them at the beginning of the next end step."
#[test]
fn devastating_onslaught_makes_hasty_copies_that_leave_at_end_step() {
    let s = red(Scenario::new(), 5)
        .hand(P0, &[DEVASTATING_ONSLAUGHT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEVASTATING_ONSLAUGHT,
            vec![obj(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DEVASTATING_ONSLAUGHT,
        vec![obj(bear)],
        2,
        Payment::from_pool(),
    ));
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(bears.len(), 3);
    let copies: Vec<ObjectId> = bears.into_iter().filter(|&b| b != bear).collect();
    assert!(copies.iter().all(|&c| s.has_keyword(c, Keyword::Haste)));
    assert!(!s.has_keyword(bear, Keyword::Haste));
    let s = resolve_top(&end_step(&s, 1));
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB), vec![bear]);
}

/// Drill Too Deep: "Choose one — Put five charge counters on target
/// Spacecraft or Planet you control; or destroy target artifact."
#[test]
fn drill_too_deep_charges_a_spacecraft_or_destroys_an_artifact() {
    let s = red(Scenario::new(), 2)
        .hand(P0, &[DRILL_TOO_DEEP])
        .battlefield(P0, &[GALVANIZING_SAWSHIP])
        .battlefield(P1, &[MELDED_MOXITE])
        .build();
    let ship = s.find_on_battlefield(P0, &GALVANIZING_SAWSHIP).unwrap();
    let moxite = s.find_on_battlefield(P1, &MELDED_MOXITE).unwrap();
    let s1 = resolve_top(&cast_mode(
        &s,
        P0,
        &DRILL_TOO_DEEP,
        vec![obj(ship)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s1.object(ship).unwrap().counter(&charge()), 5);
    assert!(s1.is_creature(ship));
    let s2 = resolve_top(&cast_mode(
        &s,
        P0,
        &DRILL_TOO_DEEP,
        vec![obj(moxite)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s2.find_on_battlefield(P1, &MELDED_MOXITE).is_none());
}

/// Frontline War-Rager: "At the beginning of your end step, if you control
/// two or more tapped creatures, put a +1/+1 counter on this creature."
#[test]
fn frontline_war_rager_grows_with_two_tapped_creatures() {
    let two = Scenario::new()
        .battlefield(P0, &[FRONTLINE_WAR_RAGER])
        .battlefield_tapped(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let rager = two.find_on_battlefield(P0, &FRONTLINE_WAR_RAGER).unwrap();
    let s = resolve_top(&end_step(&two, 1));
    assert_eq!(plus_counters(&s, rager), 1);
    let one = Scenario::new()
        .battlefield(P0, &[FRONTLINE_WAR_RAGER, SAVANNAH_LIONS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .build();
    let s = advance_until(&one, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "only one tapped creature");
}

/// Galvanizing Sawship: "Station. 3+ | Flying, haste" (a 6/5 at 3+).
#[test]
fn galvanizing_sawship_is_a_hasty_flier_at_three() {
    let position = |n: u32| {
        Scenario::new()
            .battlefield(P0, &[GALVANIZING_SAWSHIP])
            .counters(P0, &GALVANIZING_SAWSHIP, charge(), n)
            .build()
    };
    let s = position(2);
    let ship = s.find_on_battlefield(P0, &GALVANIZING_SAWSHIP).unwrap();
    assert!(!s.is_creature(ship));
    let s = position(3);
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(6), Some(5)));
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::Haste));
}

/// Invasive Maneuvers: "deals 3 damage to target creature. It deals 5
/// damage instead if you control a Spacecraft."
#[test]
fn invasive_maneuvers_deals_five_with_a_spacecraft() {
    let position = |mine: &[OracleId]| {
        red(Scenario::new(), 2)
            .hand(P0, &[INVASIVE_MANEUVERS])
            .battlefield(P0, mine)
            .battlefield(P1, &[NOVA_HELLKITE, GALVANIZING_SAWSHIP])
            .build()
    };
    let maneuver = |s: &GameState| {
        let hellkite = s.find_on_battlefield(P1, &NOVA_HELLKITE).unwrap();
        resolve_top(&cast(
            s,
            P0,
            &INVASIVE_MANEUVERS,
            vec![obj(hellkite)],
            Payment::from_pool(),
        ))
    };
    let s = maneuver(&position(&[]));
    let hellkite = s.find_on_battlefield(P1, &NOVA_HELLKITE).unwrap();
    assert_eq!(
        s.object(hellkite).unwrap().damage,
        3,
        "an opponent's Spacecraft doesn't count"
    );
    let s = maneuver(&position(&[GALVANIZING_SAWSHIP]));
    assert!(s.find_on_battlefield(P1, &NOVA_HELLKITE).is_none());
}

/// Kav Landseeker: "Menace. When this creature enters, create a Lander
/// token. At the beginning of the end step on your next turn, sacrifice
/// that token."
#[test]
fn kav_landseeker_lander_lasts_until_your_next_end_step() {
    let s = red(Scenario::new(), 4)
        .hand(P0, &[KAV_LANDSEEKER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KAV_LANDSEEKER,
        vec![],
        Payment::from_pool(),
    )));
    let seeker = s.find_on_battlefield(P0, &KAV_LANDSEEKER).unwrap();
    assert!(s.has_keyword(seeker, Keyword::Menace));
    let lander = &cards::token_ids::LANDER;
    assert_eq!(count_of(&s, P0, lander), 1);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(count_of(&s, P0, lander), 1, "not this turn's end step");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::End && s.stack.len() == 1
    });
    assert_eq!(count_of(&s, P0, lander), 1);
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P0, lander), 0);
    assert!(s.find_on_battlefield(P0, &KAV_LANDSEEKER).is_some());
}

/// Kav Landseeker with a token doubler: both Landers are sacrificed at the
/// end step on your next turn (rule 603.7c: every token created).
#[test]
fn kav_landseeker_sacrifices_every_lander_a_doubler_made() {
    let s = red(Scenario::new(), 4)
        .hand(P0, &[KAV_LANDSEEKER])
        .battlefield(P0, &[DOUBLING_SEASON])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KAV_LANDSEEKER,
        vec![],
        Payment::from_pool(),
    )));
    let lander = &cards::token_ids::LANDER;
    assert_eq!(count_of(&s, P0, lander), 2);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::End && s.stack.len() == 1
    });
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P0, lander), 0);
}

/// Kavaron Harrier: "Whenever this creature attacks, you may pay {2}. If
/// you do, create a 2/2 colorless Robot artifact creature token that's
/// tapped and attacking. Sacrifice that token at end of combat."
#[test]
fn kavaron_harrier_brings_a_robot_for_the_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[KAVARON_HARRIER, MOUNTAIN, MOUNTAIN])
        .build();
    let harrier = s.find_on_battlefield(P0, &KAVARON_HARRIER).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&attack(&to_attack(&s), P0, &[harrier], P1));
    let robot = &cards::token_ids::ROBOT_2_2_COLORLESS;
    let declined = pay(&s, P0, None);
    assert_eq!(count_of(&declined, P0, robot), 0);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let token = s
        .permanents()
        .find(|o| o.card.oracle_id.as_ref() == Some(robot))
        .unwrap();
    assert!(token.tapped && token.is_attacking());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.stack.len() == 1
    });
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P0, robot), 0);
    assert!(s.find_on_battlefield(P0, &KAVARON_HARRIER).is_some());
}

/// Kavaron Skywarden: "Reach. Void — At the beginning of your end step, if
/// a nonland permanent left the battlefield this turn or a spell was warped
/// this turn, put a +1/+1 counter on this creature."
#[test]
fn kavaron_skywarden_grows_with_void() {
    let s = Scenario::new()
        .battlefield(P0, &[KAVARON_SKYWARDEN])
        .creature_died_this_turn(true)
        .build();
    let warden = s.find_on_battlefield(P0, &KAVARON_SKYWARDEN).unwrap();
    assert!(s.has_keyword(warden, Keyword::Reach));
    let s = resolve_top(&end_step(&s, 1));
    assert_eq!(plus_counters(&s, warden), 1);
    let quiet = Scenario::new()
        .battlefield(P0, &[KAVARON_SKYWARDEN])
        .build();
    let s = advance_until(&quiet, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "no void");
}

/// Kavaron Turbodrone: "{T}: Target creature you control gets +1/+1 and
/// gains haste until end of turn. Activate only as a sorcery."
#[test]
fn kavaron_turbodrone_hastens_a_creature_at_sorcery_speed() {
    let position = |step: Step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[KAVARON_TURBODRONE, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .build()
    };
    let s = position(Step::PrecombatMain);
    let drone = s.find_on_battlefield(P0, &KAVARON_TURBODRONE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, drone, "{T}: Target");
    assert!(activate(&s, P0, drone, i, vec![obj(lions)], Payment::default()).is_err());
    let pumped =
        resolve_top(&activate(&s, P0, drone, i, vec![obj(bear)], Payment::default()).unwrap());
    assert_eq!(
        (pumped.power(bear), pumped.toughness(bear)),
        (Some(3), Some(3))
    );
    assert!(pumped.has_keyword(bear, Keyword::Haste));
    let combat = position(Step::BeginningOfCombat);
    assert!(activate(&combat, P0, drone, i, vec![obj(bear)], Payment::default()).is_err());
}

/// Lithobraking: "Create a Lander token. Then you may sacrifice an
/// artifact. When you do, Lithobraking deals 2 damage to each creature."
#[test]
fn lithobraking_sweeps_when_you_sacrifice_an_artifact() {
    let s = red(Scenario::new(), 3)
        .hand(P0, &[LITHOBRAKING])
        .battlefield(P0, &[MELDED_MOXITE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let moxite = s.find_on_battlefield(P0, &MELDED_MOXITE).unwrap();
    let s = resolve_top(&cast(&s, P0, &LITHOBRAKING, vec![], Payment::from_pool()));
    assert_eq!(count_of(&s, P0, &cards::token_ids::LANDER), 1);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty());
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&choose(&s, P0, vec![moxite]));
    assert!(s.find_on_battlefield(P0, &MELDED_MOXITE).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(count_of(&s, P0, &cards::token_ids::LANDER), 1);
}

/// Melded Moxite: "When this artifact enters, you may discard a card. If
/// you do, draw two cards. {3}, Sacrifice this artifact: Create a tapped
/// 2/2 colorless Robot artifact creature token."
#[test]
fn melded_moxite_rummages_and_becomes_a_robot() {
    let s = red(Scenario::new(), 2)
        .hand(P0, &[MELDED_MOXITE, BEAR_CUB])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MELDED_MOXITE,
        vec![],
        Payment::from_pool(),
    )));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand, vec![bear]);
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[MELDED_MOXITE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let moxite = s.find_on_battlefield(P0, &MELDED_MOXITE).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let i = ability_index(&s, moxite, "Sacrifice this artifact");
    let s = resolve_top(&activate(&s, P0, moxite, i, vec![], Payment::tap(&mountains)).unwrap());
    assert!(s.find_on_battlefield(P0, &MELDED_MOXITE).is_none());
    let robot = s
        .permanents()
        .find(|o| o.card.oracle_id.as_ref() == Some(&cards::token_ids::ROBOT_2_2_COLORLESS))
        .unwrap();
    assert!(robot.tapped);
}

/// Memorial Team Leader: "During your turn, other creatures you control get
/// +1/+0. Warp {1}{R}"
#[test]
fn memorial_team_leader_pumps_the_team_on_your_turn() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[MEMORIAL_TEAM_LEADER, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .build()
    };
    let s = position(P0);
    let leader = s.find_on_battlefield(P0, &MEMORIAL_TEAM_LEADER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(leader), Some(4), "other creatures");
    assert_eq!(s.power(lions), Some(2), "you control");
    let s = position(P1);
    assert_eq!(s.power(bear), Some(2), "not during an opponent's turn");
    let s = red(Scenario::new(), 2)
        .hand(P0, &[MEMORIAL_TEAM_LEADER])
        .build();
    let s = resolve_top(&cast(&s, P0, &MEMORIAL_TEAM_LEADER, vec![], cast_warped()));
    assert!(s.find_on_battlefield(P0, &MEMORIAL_TEAM_LEADER).is_some());
    assert_eq!(s.delayed_triggers.len(), 1, "exiled at the next end step");
}

/// Memorial Vault: "{T}, Sacrifice another artifact: Exile the top X cards
/// of your library, where X is one plus the mana value of the sacrificed
/// artifact. You may play those cards this turn."
#[test]
fn memorial_vault_exiles_one_plus_the_sacrificed_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMORIAL_VAULT, MELDED_MOXITE])
        .library(P0, &[MOUNTAIN, BEAR_CUB, LIGHTNING_BOLT, FOREST])
        .build();
    let vault = s.find_on_battlefield(P0, &MEMORIAL_VAULT).unwrap();
    let moxite = s.find_on_battlefield(P0, &MELDED_MOXITE).unwrap();
    let i = ability_index(&s, vault, "Sacrifice another artifact");
    let sac = |what| Payment {
        additional: vec![AdditionalCost::Sacrifice(what)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, vault, i, vec![], sac(vault)).is_err(),
        "another"
    );
    let s = resolve_top(&activate(&s, P0, vault, i, vec![], sac(moxite)).unwrap());
    assert_eq!(s.exile.len(), 3, "one plus mana value 2");
    assert_eq!(s.player(P0).library.len(), 1);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = apply(
        &s,
        GameAction::play_land(P0, mountain).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Molecular Modifier: "At the beginning of combat on your turn, target
/// creature you control gets +1/+0 and gains first strike until end of
/// turn."
#[test]
fn molecular_modifier_gives_first_strike_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLECULAR_MODIFIER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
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
        "a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

/// Nebula Dragon: "Flying. When this creature enters, it deals 3 damage to
/// any target."
#[test]
fn nebula_dragon_deals_three_on_entering() {
    let s = red(Scenario::new(), 7)
        .hand(P0, &[NEBULA_DRAGON])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &NEBULA_DRAGON, vec![], Payment::from_pool()));
    let dragon = s.find_on_battlefield(P0, &NEBULA_DRAGON).unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

/// Nova Hellkite: "Flying, haste. When this creature enters, it deals 1
/// damage to target creature an opponent controls. Warp {2}{R}"
#[test]
fn nova_hellkite_pings_an_opposing_creature() {
    let s = red(Scenario::new(), 3)
        .hand(P0, &[NOVA_HELLKITE])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let mine = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &NOVA_HELLKITE, vec![], cast_warped()));
    let hellkite = s.find_on_battlefield(P0, &NOVA_HELLKITE).unwrap();
    assert!(s.has_keyword(hellkite, Keyword::Flying) && s.has_keyword(hellkite, Keyword::Haste));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(
        s.delayed_triggers.len(),
        1,
        "warped: exiled at the next end step"
    );
}

// ----- Collector numbers 149–170 --------------------------------------------

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// Casts a card from hand paying from the mana pool, and resolves it.
fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Orbital Plunge: "deals 6 damage to target creature. If excess damage
/// was dealt this way, create a Lander token."
#[test]
fn orbital_plunge_makes_a_lander_on_excess_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, TERRITORIAL_BRUNTAR])
        .hand(P0, &[ORBITAL_PLUNGE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bruntar = s.find_on_battlefield(P1, &TERRITORIAL_BRUNTAR).unwrap();
    let excess = cast_and_settle(&s, &ORBITAL_PLUNGE, vec![Target::Object(bear)]);
    assert!(excess.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(
        excess
            .find_on_battlefield_named(P0, "Lander Token")
            .is_some()
    );
    let exact = cast_and_settle(&s, &ORBITAL_PLUNGE, vec![Target::Object(bruntar)]);
    assert!(exact.find_in_graveyard(P1, &TERRITORIAL_BRUNTAR).is_some());
    assert!(
        exact
            .find_on_battlefield_named(P0, "Lander Token")
            .is_none(),
        "exactly lethal: no excess"
    );
}

/// Oreplate Pangolin: "Whenever another artifact you control enters, you
/// may pay {1}. If you do, put a +1/+1 counter on this creature."
#[test]
fn oreplate_pangolin_pays_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[OREPLATE_PANGOLIN])
        .hand(P0, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let pangolin = s.find_on_battlefield(P0, &OREPLATE_PANGOLIN).unwrap();
    let s = cast_and_settle(&s, &CHROMATIC_SPHERE, vec![]);
    assert_eq!(s.stack.len(), 1, "the Pangolin's trigger");
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(plus_counters(&declined, pangolin), 0);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(plus_counters(&paid, pangolin), 1);
    assert_eq!(paid.power(pangolin), Some(3));
}

/// Pain for All: "When this Aura enters, enchanted creature deals damage
/// equal to its power to any other target. Whenever enchanted creature is
/// dealt damage, it deals that much damage to each opponent."
#[test]
fn pain_for_all_redirects_pain_to_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[PAIN_FOR_ALL, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(&s, &PAIN_FOR_ALL, vec![Target::Object(angel)]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "any other target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    // Three damage to the Angel: three to the opponent.
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(angel)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 13);
    // Lethal damage: the Angel, as it last existed, still deals it.
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(angel)]);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 10);
}

/// Red Tiger Mechan: "Haste. Warp {1}{R}."
#[test]
fn red_tiger_mechan_warps_in_with_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .hand(P0, &[RED_TIGER_MECHAN])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(&s, P0, &RED_TIGER_MECHAN, vec![], warp(&mountains)));
    let mechan = s.find_on_battlefield(P0, &RED_TIGER_MECHAN).unwrap();
    assert!(s.has_keyword(mechan, Keyword::Haste));
    let c = s.characteristics(mechan).unwrap();
    assert!(c.is_creature() && c.has_type(CardType::Artifact));
    assert_eq!(s.delayed_triggers.len(), 1, "exiled at the next end step");
}

/// Remnant Elemental: "Reach. Landfall — Whenever a land you control
/// enters, this creature gets +2/+0 until end of turn."
#[test]
fn remnant_elemental_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[REMNANT_ELEMENTAL])
        .hand(P0, &[MOUNTAIN])
        .build();
    let elemental = s.find_on_battlefield(P0, &REMNANT_ELEMENTAL).unwrap();
    assert!(s.has_keyword(elemental, Keyword::Reach));
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!(s.power(elemental), Some(2));
    assert_eq!(s.toughness(elemental), Some(4));
}

/// Rig for War: "Target creature gets +3/+0 and gains reach and first
/// strike until end of turn."
#[test]
fn rig_for_war_arms_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[RIG_FOR_WAR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_and_settle(&s, &RIG_FOR_WAR, vec![Target::Object(bear)]);
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(2));
    assert!(s.has_keyword(bear, Keyword::Reach));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

/// Roving Actuator: "Void — When this creature enters, if a nonland
/// permanent left the battlefield this turn or a spell was warped this
/// turn, exile up to one target instant or sorcery card with mana value 2
/// or less from your graveyard. Copy it. You may cast the copy without
/// paying its mana cost."
#[test]
fn roving_actuator_casts_a_copy_with_void() {
    let base = Scenario::new()
        .hand(P0, &[ROVING_ACTUATOR])
        .graveyard(P0, &[LIGHTNING_BOLT, ORBITAL_PLUNGE])
        .mana(P0, ManaType::Red, 4);
    let quiet = cast_and_settle(&base.clone().build(), &ROVING_ACTUATOR, vec![]);
    assert!(quiet.stack.is_empty() && quiet.pending.is_none(), "no void");

    let s = base.creature_died_this_turn(true).build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let plunge = s.find_in_graveyard(P0, &ORBITAL_PLUNGE).unwrap();
    let s = cast_and_settle(&s, &ROVING_ACTUATOR, vec![]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(plunge)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 2 or less"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected to cast the copy, got {other:?}"),
    };
    let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.exile.len(), 1, "the card stays exiled");
}

/// Ruinous Rampage: "Choose one — • 3 damage to each opponent. • Exile all
/// artifacts with mana value 3 or less."
#[test]
fn ruinous_rampage_burns_or_exiles_small_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE])
        .battlefield(P1, &[WARMAKER_GUNSHIP, HEDRON_ARCHIVE, BEAR_CUB])
        .hand(P0, &[RUINOUS_RAMPAGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let burn = resolve_top(&cast_mode(
        &s,
        P0,
        &RUINOUS_RAMPAGE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(burn.player(P1).life, 17);
    assert_eq!(burn.player(P0).life, 20);
    let exile = resolve_top(&cast_mode(
        &s,
        P0,
        &RUINOUS_RAMPAGE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(exile.player(P1).life, 20);
    assert!(exile.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_none());
    assert!(exile.find_on_battlefield(P1, &WARMAKER_GUNSHIP).is_none());
    assert!(exile.find_on_battlefield(P1, &HEDRON_ARCHIVE).is_some());
    assert!(exile.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(exile.exile.len(), 2);
}

/// Rust Harvester: "Menace. {2}, {T}, Exile an artifact card from your
/// graveyard: Put a +1/+1 counter on this creature, then it deals damage
/// equal to its power to any target."
#[test]
fn rust_harvester_grows_and_shoots() {
    let s = Scenario::new()
        .battlefield(P0, &[RUST_HARVESTER])
        .graveyard(P0, &[CHROMATIC_SPHERE, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let harvester = s.find_on_battlefield(P0, &RUST_HARVESTER).unwrap();
    assert!(s.has_keyword(harvester, Keyword::Menace));
    let sphere = s.find_in_graveyard(P0, &CHROMATIC_SPHERE).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, harvester, "Exile an artifact card");
    let exiling = |card| Payment {
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            harvester,
            index,
            vec![Target::Player(P1)],
            exiling(bear)
        )
        .is_err(),
        "an artifact card"
    );
    let s = activate(
        &s,
        P0,
        harvester,
        index,
        vec![Target::Player(P1)],
        exiling(sphere),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_none());
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, harvester), 1);
    assert_eq!(
        s.player(P1).life,
        18,
        "damage equal to its power after the counter"
    );
}

/// Slagdrill Scrapper: "{2}, {T}, Sacrifice another artifact or land: Draw
/// a card."
#[test]
fn slagdrill_scrapper_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SLAGDRILL_SCRAPPER, MOUNTAIN, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let scrapper = s.find_on_battlefield(P0, &SLAGDRILL_SCRAPPER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, scrapper, "Draw a card");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, scrapper, index, vec![], sac(scrapper)).is_err(),
        "another"
    );
    assert!(
        activate(&s, P0, scrapper, index, vec![], sac(bear)).is_err(),
        "artifact or land"
    );
    let s = resolve_top(&activate(&s, P0, scrapper, index, vec![], sac(mountain)).unwrap());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Systems Override: "Gain control of target artifact or creature until
/// end of turn. Untap that permanent. It gains haste until end of turn."
#[test]
fn systems_override_steals_a_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[SYSTEMS_OVERRIDE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_and_settle(&s, &SYSTEMS_OVERRIDE, vec![Target::Object(bear)]);
    let o = s.object(bear).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.delayed_triggers.is_empty(), "not a Spacecraft");
}

/// Systems Override: "If it's a Spacecraft, put ten charge counters on it.
/// If you do, remove ten charge counters from it at the beginning of the
/// next end step."
#[test]
fn systems_override_charges_a_spacecraft_for_the_turn() {
    let charge = mtg_engine::mechanics::station::charge();
    let s = Scenario::new()
        .battlefield(P1, &[WARMAKER_GUNSHIP])
        .counters(P1, &WARMAKER_GUNSHIP, charge.clone(), 1)
        .hand(P0, &[SYSTEMS_OVERRIDE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let ship = s.find_on_battlefield(P1, &WARMAKER_GUNSHIP).unwrap();
    let s = cast_and_settle(&s, &SYSTEMS_OVERRIDE, vec![Target::Object(ship)]);
    assert_eq!(s.object(ship).unwrap().counter(&charge), 11);
    assert!(s.characteristics(ship).unwrap().is_creature());
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert!(s.has_keyword(ship, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.object(ship).unwrap().counter(&charge), 1);
    assert!(!s.characteristics(ship).unwrap().is_creature());
}

/// Terminal Velocity: "You may put an artifact or creature card from your
/// hand onto the battlefield. That permanent gains haste, 'When this
/// permanent leaves the battlefield, it deals damage equal to its mana
/// value to each creature,' and 'At the beginning of your end step,
/// sacrifice this permanent.'"
#[test]
fn terminal_velocity_drops_a_creature_that_explodes() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, TERRITORIAL_BRUNTAR])
        .hand(P0, &[TERMINAL_VELOCITY, SERRA_ANGEL, MOUNTAIN])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast_and_settle(&s, &TERMINAL_VELOCITY, vec![]);
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let angel_card = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![mountain]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an artifact or creature card"
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let s = choose(&s, P0, vec![angel_card]);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Haste));
    // At the end step it's sacrificed and deals 5 to each creature.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.stack.len(), 1, "its leaves-the-battlefield trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let bruntar = s.find_on_battlefield(P1, &TERRITORIAL_BRUNTAR).unwrap();
    assert_eq!(s.object(bruntar).unwrap().damage, 5);
}

/// Terrapact Intimidator: "When this creature enters, target opponent may
/// have you create two Lander tokens. If they don't, put two +1/+1 counters
/// on this creature."
#[test]
fn terrapact_intimidator_lets_the_opponent_choose() {
    let s = Scenario::new()
        .hand(P0, &[TERRAPACT_INTIMIDATOR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_and_settle(&s, &TERRAPACT_INTIMIDATOR, vec![]);
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert!(
        matches!(&s.pending, Some(Decision::EffectChoice { player, .. }) if *player == P1),
        "the opponent chooses: {:?}",
        s.pending
    );
    let kavu = s.find_on_battlefield(P0, &TERRAPACT_INTIMIDATOR).unwrap();
    let landers = option(&s, P1, 0);
    let count = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Lander Token")
            .count()
    };
    assert_eq!(count(&landers), 2);
    assert_eq!(plus_counters(&landers, kavu), 0);
    let counters = option(&s, P1, 1);
    assert_eq!(count(&counters), 0);
    assert_eq!(plus_counters(&counters, kavu), 2);
}

/// Territorial Bruntar: "Reach. Landfall — Whenever a land you control
/// enters, exile cards from the top of your library until you exile a
/// nonland card. You may cast that card this turn."
#[test]
fn territorial_bruntar_exiles_a_nonland_card_to_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRITORIAL_BRUNTAR])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[FOREST, LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bruntar = s.find_on_battlefield(P0, &TERRITORIAL_BRUNTAR).unwrap();
    assert!(s.has_keyword(bruntar, Keyword::Reach));
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!(s.exile.len(), 2, "the Forest and the Bolt");
    assert_eq!(s.player(P0).library.len(), 1);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    // Not after this turn.
    let s = Scenario::new()
        .battlefield(P0, &[TERRITORIAL_BRUNTAR])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[LIGHTNING_BOLT, FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

/// Vaultguard Trooper: "At the beginning of your end step, if you control
/// two or more tapped creatures, you may discard your hand. If you do, draw
/// two cards."
#[test]
fn vaultguard_trooper_rummages_with_two_tapped_creatures() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[VAULTGUARD_TROOPER])
            .hand(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .library(P0, &[FOREST, FOREST, FOREST])
    };
    let one = base().battlefield_tapped(P0, &[BEAR_CUB]).build();
    let one = advance_until(&one, |s| s.turn.step == Step::End);
    assert!(one.stack.is_empty(), "only one tapped creature");

    let s = base().battlefield_tapped(P0, &[BEAR_CUB, BEAR_CUB]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 3);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Warmaker Gunship: "When this Spacecraft enters, it deals damage equal to
/// the number of artifacts you control to target creature an opponent
/// controls."
#[test]
fn warmaker_gunship_shoots_for_each_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WARMAKER_GUNSHIP])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_and_settle(&s, &WARMAKER_GUNSHIP, vec![]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature an opponent controls"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(
        s.object(angel).unwrap().damage,
        2,
        "the Sphere and the Gunship"
    );
    let ship = s.find_on_battlefield(P0, &WARMAKER_GUNSHIP).unwrap();
    assert!(!s.characteristics(ship).unwrap().is_creature());
}

/// Warmaker Gunship: "6+ | Flying": a 4/3 flying artifact creature.
#[test]
fn warmaker_gunship_flies_at_six() {
    let charge = mtg_engine::mechanics::station::charge();
    let s = Scenario::new()
        .battlefield(P0, &[WARMAKER_GUNSHIP])
        .counters(P0, &WARMAKER_GUNSHIP, charge, 6)
        .build();
    let ship = s.find_on_battlefield(P0, &WARMAKER_GUNSHIP).unwrap();
    assert!(s.characteristics(ship).unwrap().is_creature());
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert_eq!(s.power(ship), Some(4));
    assert_eq!(s.toughness(ship), Some(3));
}

/// Weapons Manufacturing: "Whenever a nontoken artifact you control
/// enters, create a colorless artifact token named Munitions with 'When
/// this token leaves the battlefield, it deals 2 damage to any target.'"
#[test]
fn weapons_manufacturing_makes_munitions() {
    let s = Scenario::new()
        .battlefield(P0, &[WEAPONS_MANUFACTURING])
        .hand(P0, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_and_settle(&s, &CHROMATIC_SPHERE, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Munitions").is_some());
    assert!(s.stack.is_empty(), "the token doesn't trigger it");
}

/// Weftstalker Ardent: "Whenever another creature or artifact you control
/// enters, this creature deals 1 damage to each opponent. Warp {R}."
#[test]
fn weftstalker_ardent_pings_as_things_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[WEFTSTALKER_ARDENT])
        .hand(P0, &[BEAR_CUB, CHROMATIC_SPHERE, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_and_settle(&s, &BEAR_CUB, vec![]));
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&cast_and_settle(&s, &CHROMATIC_SPHERE, vec![]));
    assert_eq!(s.player(P1).life, 18);
    let s = play_land(&s, P0, &MOUNTAIN);
    assert!(s.stack.is_empty(), "not a land");
}

/// Weftstalker Ardent: warp {R}.
#[test]
fn weftstalker_ardent_warps() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[WEFTSTALKER_ARDENT])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(&s, P0, &WEFTSTALKER_ARDENT, vec![], warp(&mountains)));
    assert!(s.find_on_battlefield(P0, &WEFTSTALKER_ARDENT).is_some());
    assert_eq!(s.delayed_triggers.len(), 1);
    assert!(s.stack.is_empty(), "it doesn't see itself enter");
}

/// Zookeeper Mechan: "{T}: Add {R}. {6}{R}: Target creature you control
/// gets +4/+0 until end of turn. Activate only as a sorcery."
#[test]
fn zookeeper_mechan_adds_red_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOOKEEPER_MECHAN, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 6)
        .build();
    let mechan = s.find_on_battlefield(P0, &ZOOKEEPER_MECHAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = activate(&s, P0, mechan, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 7);
    let index = ability_index(&s, mechan, "+4/+0");
    assert!(
        activate(
            &s,
            P0,
            mechan,
            index,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mechan,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(6));
}

/// Kav Landseeker: "At the beginning of the end step on your next turn,
/// sacrifice that token.": never, if that turn ends without an end step
/// (Time Stop, rule 723.1).
#[test]
fn kav_landseeker_keeps_the_lander_when_the_next_turn_has_no_end_step() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[KAV_LANDSEEKER, TIME_STOP])
        .battlefield(P0, &[ISLAND; 6])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_stack(&play(&s, P0, &KAV_LANDSEEKER, vec![]));
    let landers = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name.starts_with("Lander"))
            .count()
    };
    let next = |s: &GameState| to_next_turn(&to_next_turn(s));
    // Its end step sacrifices it.
    assert_eq!(landers(&s), 1);
    assert_eq!(landers(&through_end_step(&next(&s))), 0);
    let s = next(&s);
    assert_eq!((s.turn.active_player, landers(&s)), (P0, 1));
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(&s, P0, &TIME_STOP, vec![], Payment::tap(&islands)));
    // The turn ended: the next is the opponent's.
    let s = through_end_step(&to_next_turn(&s));
    assert_eq!((s.turn.active_player, landers(&s)), (P0, 1));
}
