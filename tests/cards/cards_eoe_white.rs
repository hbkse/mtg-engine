//! Edge of Eternities (EOE) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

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

fn white(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::White, n)
}

fn warp() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Warp),
        ..Payment::from_pool()
    }
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn tokens(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Advances to `player`'s end step with `n` triggers on the stack.
fn to_end_step(s: &GameState, n: usize) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End && s.stack.len() == n)
}

/// All-Fates Stalker: "When this creature enters, exile up to one target
/// non-Assassin creature until this creature leaves the battlefield."
#[test]
fn all_fates_stalker_exiles_a_non_assassin_until_it_leaves() {
    let s = white(Scenario::new(), 7)
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[ALL_FATES_STALKER])
        .hand(P0, &[ALL_FATES_STALKER, EMERGENCY_EJECT])
        .build();
    let old = s.find_on_battlefield(P0, &ALL_FATES_STALKER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALL_FATES_STALKER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(old)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an Assassin can't be targeted"
    );
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(
        none.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "up to one"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
    let new = *s
        .find_all_on_battlefield(P0, &ALL_FATES_STALKER)
        .iter()
        .find(|&&id| id != old)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_EJECT,
        vec![obj(new)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "returns when the Stalker leaves"
    );
}

/// Astelli Reclaimer: "When this creature enters, return target
/// noncreature, nonland permanent card with mana value X or less from your
/// graveyard to the battlefield, where X is the amount of mana spent to cast
/// this creature."
#[test]
fn astelli_reclaimer_returns_a_permanent_up_to_the_mana_spent() {
    let base = Scenario::new()
        .hand(P0, &[ASTELLI_RECLAIMER])
        .graveyard(P0, &[SWIFTFOOT_BOOTS, AUXILIARY_BOOSTERS, BEAR_CUB]);
    let target = |s: &GameState, card: &OracleId| {
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(s.find_in_graveyard(P0, card).unwrap())],
            },
            &ApplyFlags::NONE,
        )
    };
    // Warped: three mana spent.
    let s = white(base.clone(), 3).build();
    let s = resolve_top(&cast(&s, P0, &ASTELLI_RECLAIMER, vec![], warp()));
    assert!(target(&s, &AUXILIARY_BOOSTERS).is_err(), "mana value 5 > 3");
    assert!(target(&s, &BEAR_CUB).is_err(), "noncreature");
    let s = resolve_top(&target(&s, &SWIFTFOOT_BOOTS).unwrap());
    assert!(s.find_on_battlefield(P0, &SWIFTFOOT_BOOTS).is_some());
    // Cast for its mana cost: five mana spent.
    let s = white(base, 5).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASTELLI_RECLAIMER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(
        s.find_on_battlefield(P0, &ASTELLI_RECLAIMER).unwrap(),
        Keyword::Flying
    ));
    let s = resolve_top(&target(&s, &AUXILIARY_BOOSTERS).unwrap());
    assert!(s.find_on_battlefield(P0, &AUXILIARY_BOOSTERS).is_some());
}

/// Auxiliary Boosters: "When this Equipment enters, create a 2/2 colorless
/// Robot artifact creature token and attach this Equipment to it. Equipped
/// creature gets +1/+2 and has flying. Equip {3}"
#[test]
fn auxiliary_boosters_come_with_a_robot() {
    let s = white(Scenario::new(), 8)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AUXILIARY_BOOSTERS])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &AUXILIARY_BOOSTERS,
        vec![],
        Payment::from_pool(),
    )));
    let boosters = s.find_on_battlefield(P0, &AUXILIARY_BOOSTERS).unwrap();
    let robot = s
        .permanents()
        .find(|o| o.card.oracle_id == Some(cards::token_ids::ROBOT_2_2_COLORLESS))
        .unwrap()
        .id;
    assert_eq!(s.object(boosters).unwrap().attached_to, Some(robot));
    assert_eq!((s.power(robot), s.toughness(robot)), (Some(3), Some(4)));
    assert!(s.has_keyword(robot, Keyword::Flying));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let equip = s
        .abilities_of(boosters)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            boosters,
            equip,
            vec![obj(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(4)));
    assert_eq!((s.power(robot), s.toughness(robot)), (Some(2), Some(2)));
    assert!(!s.has_keyword(robot, Keyword::Flying));
}

/// Beyond the Quiet: "Exile all creatures and Spacecraft."
#[test]
fn beyond_the_quiet_exiles_creatures_and_spacecraft() {
    let s = white(Scenario::new(), 5)
        .battlefield(P0, &[BEAR_CUB, SWIFTFOOT_BOOTS])
        .battlefield(P1, &[SERRA_ANGEL, LUMEN_CLASS_FRIGATE])
        .hand(P0, &[BEYOND_THE_QUIET])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEYOND_THE_QUIET,
        vec![],
        Payment::from_pool(),
    ));
    exiled(&s, &BEAR_CUB);
    exiled(&s, &SERRA_ANGEL);
    exiled(&s, &LUMEN_CLASS_FRIGATE);
    assert!(s.find_on_battlefield(P0, &SWIFTFOOT_BOOTS).is_some());
}

/// Brightspear Zealot: "Vigilance. This creature gets +2/+0 as long as
/// you've cast two or more spells this turn." Honor: "Put a +1/+1 counter
/// on target creature. Draw a card."
#[test]
fn brightspear_zealot_grows_on_the_second_spell_and_honor_draws() {
    let s = white(Scenario::new(), 2)
        .battlefield(P0, &[BRIGHTSPEAR_ZEALOT, BEAR_CUB])
        .hand(P0, &[HONOR, HONOR])
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let zealot = s.find_on_battlefield(P0, &BRIGHTSPEAR_ZEALOT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(zealot, Keyword::Vigilance));
    let honor =
        |s: &GameState| resolve_top(&cast(s, P0, &HONOR, vec![obj(bear)], Payment::from_pool()));
    let s = honor(&s);
    assert_eq!(s.power(zealot), Some(2));
    assert_eq!(plus(&s, bear), 1);
    assert_eq!(s.player(P0).hand.len(), 2, "Honor drew a card");
    let s = honor(&s);
    assert_eq!(s.power(zealot), Some(4), "two spells cast this turn");
    assert_eq!(plus(&s, bear), 2);
}

/// Cosmogrand Zenith: "Whenever you cast your second spell each turn,
/// choose one — Create two 1/1 white Human Soldier creature tokens. / Put a
/// +1/+1 counter on each creature you control."
#[test]
fn cosmogrand_zenith_rewards_the_second_spell() {
    let s = white(Scenario::new(), 2)
        .battlefield(P0, &[COSMOGRAND_ZENITH, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HONOR, HONOR])
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let zenith = s.find_on_battlefield(P0, &COSMOGRAND_ZENITH).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HONOR,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty(), "first spell");
    let s = cast(&s, P0, &HONOR, vec![obj(angel)], Payment::from_pool());
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let soldiers = resolve_top(&option(&s, P0, 0));
    assert_eq!(
        tokens(&soldiers, P0, &cards::token_ids::HUMAN_SOLDIER_1_1_WHITE),
        2
    );
    let counters = resolve_top(&option(&s, P0, 1));
    assert_eq!((plus(&counters, zenith), plus(&counters, bear)), (1, 1));
    assert_eq!(plus(&counters, angel), 1, "only Honor's counter so far");
}

/// Dawnstrike Vanguard: "Lifelink. At the beginning of your end step, if you
/// control two or more tapped creatures, put a +1/+1 counter on each
/// creature you control other than this creature." Flight-Deck Coordinator:
/// "..., if you control two or more tapped creatures, you gain 2 life."
#[test]
fn dawnstrike_vanguard_and_flight_deck_coordinator_reward_tapped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNSTRIKE_VANGUARD, FLIGHT_DECK_COORDINATOR])
        .battlefield_tapped(P0, &[BEAR_CUB, BEAR_CUB])
        .build();
    let vanguard = s.find_on_battlefield(P0, &DAWNSTRIKE_VANGUARD).unwrap();
    let coordinator = s.find_on_battlefield(P0, &FLIGHT_DECK_COORDINATOR).unwrap();
    assert!(s.has_keyword(vanguard, Keyword::Lifelink));
    let s = resolve_top(&resolve_top(&to_end_step(&s, 2)));
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!((plus(&s, bears[0]), plus(&s, bears[1])), (1, 1));
    assert_eq!(plus(&s, coordinator), 1);
    assert_eq!(plus(&s, vanguard), 0, "other than this creature");
    assert_eq!(s.player(P0).life, 22);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[DAWNSTRIKE_VANGUARD, FLIGHT_DECK_COORDINATOR, BEAR_CUB],
        )
        .battlefield_tapped(P0, &[BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup || s.turn.number == 2);
    assert_eq!(s.player(P0).life, 20, "only one tapped creature");
    assert!(
        s.find_all_on_battlefield(P0, &BEAR_CUB)
            .iter()
            .all(|&b| plus(&s, b) == 0)
    );
}

/// Dockworker Drone: "This creature enters with a +1/+1 counter on it. When
/// this creature dies, put its counters on target creature you control."
#[test]
fn dockworker_drone_passes_its_counters_on() {
    let s = white(Scenario::new(), 2)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DOCKWORKER_DRONE, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOCKWORKER_DRONE,
        vec![],
        Payment::from_pool(),
    ));
    let drone = s.find_on_battlefield(P0, &DOCKWORKER_DRONE).unwrap();
    assert!(s.is_creature(drone));
    assert_eq!(plus(&s, drone), 1);
    assert_eq!(s.power(drone), Some(2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(drone)],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(plus(&s, bear), 1);
}

/// Dual-Sun Adepts: "Double strike. {5}: Creatures you control get +1/+1
/// until end of turn."
#[test]
fn dual_sun_adepts_pumps_the_team() {
    let s = white(Scenario::new(), 5)
        .battlefield(P0, &[DUAL_SUN_ADEPTS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let adepts = s.find_on_battlefield(P0, &DUAL_SUN_ADEPTS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(adepts, Keyword::DoubleStrike));
    let i = ability_index(&s, adepts, "Creatures you control get");
    let s = resolve_top(&activate(&s, P0, adepts, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(adepts), s.toughness(adepts)), (Some(3), Some(3)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(angel), Some(4));
}

/// Dual-Sun Technique: "Target creature you control gains double strike
/// until end of turn. If it has a +1/+1 counter on it, draw a card."
#[test]
fn dual_sun_technique_draws_for_a_countered_creature() {
    let base = white(Scenario::new(), 2)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DUAL_SUN_TECHNIQUE])
        .library(P0, &[PLAINS]);
    let run = |s: GameState| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DUAL_SUN_TECHNIQUE,
            vec![obj(bear)],
            Payment::from_pool(),
        ));
        assert!(s.has_keyword(bear, Keyword::DoubleStrike));
        s.player(P0).hand.len()
    };
    assert_eq!(run(base.clone().build()), 0);
    assert_eq!(
        run(base
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .build()),
        1
    );
}

/// Emergency Eject: "Destroy target nonland permanent. Its controller
/// creates a Lander token."
#[test]
fn emergency_eject_leaves_a_lander_behind() {
    let s = white(Scenario::new(), 3)
        .battlefield(P1, &[SERRA_ANGEL, PLAINS])
        .hand(P0, &[EMERGENCY_EJECT])
        .build();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EMERGENCY_EJECT,
            vec![obj(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_EJECT,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(tokens(&s, P1, &cards::token_ids::LANDER), 1);
    assert_eq!(tokens(&s, P0, &cards::token_ids::LANDER), 0);
}

/// Exalted Sunborn: "Flying, lifelink. If one or more tokens would be
/// created under your control, twice that many of those tokens are created
/// instead." Knight Luminary: "When this creature enters, create a 1/1 white
/// Human Soldier creature token. Warp {1}{W}"
#[test]
fn exalted_sunborn_doubles_knight_luminarys_soldier() {
    let base = Scenario::new().hand(P0, &[KNIGHT_LUMINARY]);
    let s = white(base.clone(), 4).build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KNIGHT_LUMINARY,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(
        tokens(&s, P0, &cards::token_ids::HUMAN_SOLDIER_1_1_WHITE),
        1
    );

    let s = white(base, 2).battlefield(P0, &[EXALTED_SUNBORN]).build();
    let sunborn = s.find_on_battlefield(P0, &EXALTED_SUNBORN).unwrap();
    assert!(s.has_keyword(sunborn, Keyword::Flying) && s.has_keyword(sunborn, Keyword::Lifelink));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KNIGHT_LUMINARY,
        vec![],
        warp(),
    )));
    assert_eq!(
        tokens(&s, P0, &cards::token_ids::HUMAN_SOLDIER_1_1_WHITE),
        2
    );
}

/// Exosuit Savior: "Flying. When this creature enters, return up to one
/// other target permanent you control to its owner's hand."
#[test]
fn exosuit_savior_returns_another_permanent() {
    let s = white(Scenario::new(), 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[EXOSUIT_SAVIOR])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &EXOSUIT_SAVIOR, vec![], Payment::from_pool()));
    let savior = s.find_on_battlefield(P0, &EXOSUIT_SAVIOR).unwrap();
    assert!(s.has_keyword(savior, Keyword::Flying));
    for wrong in [savior, angel] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(wrong)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Focus Fire: "deals X damage to target attacking or blocking creature,
/// where X is 2 plus the number of creatures and/or Spacecraft you control."
#[test]
fn focus_fire_counts_creatures_and_spacecraft() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 3)
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, LUMEN_CLASS_FRIGATE, PLAINS])
        .hand(P1, &[FOCUS_FIRE])
        .build();
    let big = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[big], P1);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &FOCUS_FIRE,
            vec![obj(bear)],
            Payment::tap(&[plains])
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &FOCUS_FIRE,
        vec![obj(big)],
        Payment::tap(&[plains]),
    ));
    assert_eq!(
        s.object(big).unwrap().damage,
        5,
        "2 + two Bears + the Frigate"
    );
}

/// Haliya, Guided by Light: "Whenever Haliya or another creature or artifact
/// you control enters, you gain 1 life. At the beginning of your end step,
/// draw a card if you've gained 3 or more life this turn."
#[test]
fn haliya_gains_life_and_draws_at_three() {
    let s = white(Scenario::new(), 7)
        .hand(
            P0,
            &[HALIYA_GUIDED_BY_LIGHT, SWIFTFOOT_BOOTS, DOCKWORKER_DRONE],
        )
        .library(P0, &[PLAINS])
        .build();
    let enter = |s: &GameState, card: &OracleId| {
        resolve_top(&resolve_top(&cast(
            s,
            P0,
            card,
            vec![],
            Payment::from_pool(),
        )))
    };
    let s = enter(&s, &HALIYA_GUIDED_BY_LIGHT);
    assert_eq!(s.player(P0).life, 21);
    let s = enter(&s, &SWIFTFOOT_BOOTS);
    assert_eq!(s.player(P0).life, 22);
    let s = enter(&s, &DOCKWORKER_DRONE);
    assert_eq!(s.player(P0).life, 23);
    let s = resolve_top(&to_end_step(&s, 1));
    assert_eq!(s.player(P0).hand.len(), 1, "gained 3 life this turn");

    let s = Scenario::new()
        .battlefield(P0, &[HALIYA_GUIDED_BY_LIGHT])
        .library(P0, &[PLAINS])
        .build();
    let s = resolve_top(&to_end_step(&s, 1));
    assert_eq!(s.player(P0).hand.len(), 0, "no life gained");
}

/// Hardlight Containment: "Enchant artifact you control. When this Aura
/// enters, exile target creature an opponent controls until this Aura leaves
/// the battlefield. Enchanted permanent has ward {1}."
#[test]
fn hardlight_containment_exiles_and_wards() {
    let s = white(Scenario::new(), 4)
        .battlefield(P0, &[SWIFTFOOT_BOOTS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HARDLIGHT_CONTAINMENT, EMERGENCY_EJECT])
        .build();
    let boots = s.find_on_battlefield(P0, &SWIFTFOOT_BOOTS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HARDLIGHT_CONTAINMENT,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARDLIGHT_CONTAINMENT,
        vec![obj(boots)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    exiled(&s, &SERRA_ANGEL);
    assert!(
        s.abilities_of(boots)
            .iter()
            .any(|a| a.without_granter() == Ability::ward("{1}", 0))
    );
    let aura = s.find_on_battlefield(P0, &HARDLIGHT_CONTAINMENT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_EJECT,
        vec![obj(aura)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(!s.abilities_of(boots).contains(&Ability::ward("{1}", 0)));
}

/// Honored Knight-Captain: "When this creature enters, create a 1/1 white
/// Human Soldier creature token. {4}{W}{W}, Sacrifice this creature: Search
/// your library for an Equipment card, put it onto the battlefield, then
/// shuffle."
#[test]
fn honored_knight_captain_fetches_equipment() {
    let s = white(Scenario::new(), 8)
        .hand(P0, &[HONORED_KNIGHT_CAPTAIN])
        .library(P0, &[PLAINS, SWIFTFOOT_BOOTS])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HONORED_KNIGHT_CAPTAIN,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(
        tokens(&s, P0, &cards::token_ids::HUMAN_SOLDIER_1_1_WHITE),
        1
    );
    let captain = s.find_on_battlefield(P0, &HONORED_KNIGHT_CAPTAIN).unwrap();
    let i = ability_index(&s, captain, "Search your library");
    let s = resolve_top(&activate(&s, P0, captain, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &HONORED_KNIGHT_CAPTAIN).is_some());
    let boots = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|&c| s.object(c).unwrap().card.oracle_id == Some(SWIFTFOOT_BOOTS))
        .unwrap();
    let s = choose(&s, P0, vec![boots]);
    assert!(s.find_on_battlefield(P0, &SWIFTFOOT_BOOTS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Lumen-Class Frigate: no power or toughness in hand (rule 722.2c); at 2+
/// charge counters other creatures you control get +1/+1; at 12+ it's a
/// 3/5 artifact creature with flying and lifelink.
#[test]
fn lumen_class_frigate_stations_up() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMEN_CLASS_FRIGATE, SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[LUMEN_CLASS_FRIGATE])
        .build();
    let in_hand = s.find_in_hand(P0, &LUMEN_CLASS_FRIGATE).unwrap();
    assert_eq!(s.characteristics(in_hand).unwrap().power, None);
    let ship = s.find_on_battlefield(P0, &LUMEN_CLASS_FRIGATE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2));
    let s = station(&s, ship, angel);
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 4);
    assert_eq!(s.power(bear), Some(3), "2+: other creatures get +1/+1");
    assert!(!s.is_creature(ship));
    let s = Scenario::new()
        .battlefield(P0, &[LUMEN_CLASS_FRIGATE])
        .counters(P0, &LUMEN_CLASS_FRIGATE, charge(), 12)
        .build();
    let ship = s.find_on_battlefield(P0, &LUMEN_CLASS_FRIGATE).unwrap();
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(3), Some(5)));
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::Lifelink));
    assert_eq!(s.power(ship), Some(3), "it doesn't pump itself");
}

/// Pinnacle Starcage: "When this artifact enters, exile all artifacts and
/// creatures with mana value 2 or less until this artifact leaves the
/// battlefield"; "{6}{W}{W}: Put each card exiled with this artifact into
/// its owner's graveyard, then create a 2/2 colorless Robot artifact
/// creature token for each card put into a graveyard this way. Sacrifice
/// this artifact."
#[test]
fn pinnacle_starcage_bins_what_it_exiled_for_robots() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[PINNACLE_STARCAGE])
        .battlefield(P0, &[SAVANNAH_LIONS, FIRESHRIEKER])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PINNACLE_STARCAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2, "the Lions and the Bear");
    assert!(s.find_on_battlefield(P0, &FIRESHRIEKER).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());

    let cage = s.find_on_battlefield(P0, &PINNACLE_STARCAGE).unwrap();
    let s = Scenario::new().mana(P0, ManaType::White, 8).add_to(&s);
    let index = ability_index(&s, cage, "Put each card exiled");
    let s = resolve_top(&activate(&s, P0, cage, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.exile.is_empty());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &PINNACLE_STARCAGE).is_some());
    let robots = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Robot Token")
        .count();
    assert_eq!(robots, 2);
}

/// The first card in `player`'s library with this oracle id.
fn in_library(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.player(player)
        .library
        .iter()
        .copied()
        .find(|&c| s.object(c).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} not in {player}'s library"))
}

/// Luxknight Breacher: "This creature enters with a +1/+1 counter on it for
/// each other creature and/or artifact you control."
#[test]
fn luxknight_breacher_counts_other_creatures_and_artifacts() {
    let s = white(Scenario::new(), 4)
        .battlefield(P0, &[BEAR_CUB, SWIFTFOOT_BOOTS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LUXKNIGHT_BREACHER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUXKNIGHT_BREACHER,
        vec![],
        Payment::from_pool(),
    ));
    let knight = s.find_on_battlefield(P0, &LUXKNIGHT_BREACHER).unwrap();
    assert_eq!(plus(&s, knight), 2, "the Bear and the Boots, not itself");
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(4), Some(4)));
}

/// Pulsar Squadron Ace: "When this creature enters, look at the top five
/// cards of your library. You may reveal a Spacecraft card from among them
/// and put it into your hand. Put the rest on the bottom of your library in
/// a random order. If you didn't put a card into your hand this way, put a
/// +1/+1 counter on this creature."
#[test]
fn pulsar_squadron_ace_finds_a_spacecraft_or_grows() {
    let s = white(Scenario::new(), 2)
        .hand(P0, &[PULSAR_SQUADRON_ACE])
        .library(
            P0,
            &[
                PLAINS,
                LUMEN_CLASS_FRIGATE,
                PLAINS,
                BEAR_CUB,
                PLAINS,
                SERRA_ANGEL,
            ],
        )
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PULSAR_SQUADRON_ACE,
        vec![],
        Payment::from_pool(),
    )));
    let ace = s.find_on_battlefield(P0, &PULSAR_SQUADRON_ACE).unwrap();
    let frigate = in_library(&s, P0, &LUMEN_CLASS_FRIGATE);
    let bear = in_library(&s, P0, &BEAR_CUB);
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
        "only a Spacecraft"
    );
    let found = choose(&s, P0, vec![frigate]);
    assert!(found.find_in_hand(P0, &LUMEN_CLASS_FRIGATE).is_some());
    assert_eq!(plus(&found, ace), 0);
    let lib = &found.player(P0).library;
    assert_eq!(
        found.object(lib[0]).unwrap().card.oracle_id,
        Some(SERRA_ANGEL),
        "the four others went to the bottom"
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &LUMEN_CLASS_FRIGATE).is_none());
    assert_eq!(plus(&declined, ace), 1);
}

/// Radiant Strike: "Destroy target artifact or tapped creature. You gain 3
/// life."
#[test]
fn radiant_strike_destroys_an_artifact_or_tapped_creature() {
    let s = white(Scenario::new(), 8)
        .battlefield(P1, &[SERRA_ANGEL, SWIFTFOOT_BOOTS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[RADIANT_STRIKE, RADIANT_STRIKE])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let boots = s.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RADIANT_STRIKE,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "an untapped creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RADIANT_STRIKE,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).life, 23);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RADIANT_STRIKE,
        vec![obj(boots)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).is_none());
    assert_eq!(s.player(P0).life, 26);
}

/// Rayblade Trooper: "When this creature enters, put a +1/+1 counter on
/// target creature you control. Whenever a nontoken creature you control
/// with a +1/+1 counter on it dies, create a 1/1 white Human Soldier
/// creature token. Warp {1}{W}"
#[test]
fn rayblade_trooper_makes_soldiers_from_countered_deaths() {
    let s = white(Scenario::new(), 2)
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[RAYBLADE_TROOPER, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &RAYBLADE_TROOPER, vec![], warp()));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(plus(&s, bear), 1);
    let bolt = |s: &GameState, at: ObjectId| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![obj(at)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s, lions);
    assert!(s.stack.is_empty(), "no counter on the Lions");
    assert_eq!(
        tokens(&s, P0, &cards::token_ids::HUMAN_SOLDIER_1_1_WHITE),
        0
    );
    let s = bolt(&s, bear);
    let s = resolve_top(&s);
    assert_eq!(
        tokens(&s, P0, &cards::token_ids::HUMAN_SOLDIER_1_1_WHITE),
        1
    );
}

/// Reroute Systems: "Choose one — Target artifact or creature gains
/// indestructible until end of turn. / Reroute Systems deals 2 damage to
/// target tapped creature."
#[test]
fn reroute_systems_protects_or_shoots_a_tapped_creature() {
    let s = white(Scenario::new(), 1)
        .battlefield(P0, &[SWIFTFOOT_BOOTS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[REROUTE_SYSTEMS])
        .build();
    let boots = s.find_on_battlefield(P0, &SWIFTFOOT_BOOTS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let t = resolve_top(&cast_mode(
        &s,
        P0,
        &REROUTE_SYSTEMS,
        vec![obj(boots)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(t.has_keyword(boots, Keyword::Indestructible));
    let card = s.find_in_hand(P0, &REROUTE_SYSTEMS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![obj(lions)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "an untapped creature"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &REROUTE_SYSTEMS,
        vec![obj(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Rescue Skiff: "When this Spacecraft enters, return target creature or
/// enchantment card from your graveyard to the battlefield. Station. 10+ |
/// Flying"
#[test]
fn rescue_skiff_returns_a_creature_and_flies_at_ten() {
    let s = white(Scenario::new(), 6)
        .hand(P0, &[RESCUE_SKIFF])
        .graveyard(P0, &[SERRA_ANGEL, SWIFTFOOT_BOOTS])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast(&s, P0, &RESCUE_SKIFF, vec![], Payment::from_pool()));
    for (p, card) in [(P0, SWIFTFOOT_BOOTS), (P1, BEAR_CUB)] {
        let id = s.find_in_graveyard(p, &card).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(id)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{card} isn't a creature or enchantment card in your graveyard"
        );
    }
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let skiff = s.find_on_battlefield(P0, &RESCUE_SKIFF).unwrap();
    assert!(!s.is_creature(skiff));

    let s = Scenario::new()
        .battlefield(P0, &[RESCUE_SKIFF])
        .counters(P0, &RESCUE_SKIFF, charge(), 10)
        .build();
    let skiff = s.find_on_battlefield(P0, &RESCUE_SKIFF).unwrap();
    assert!(s.is_creature(skiff));
    assert_eq!((s.power(skiff), s.toughness(skiff)), (Some(5), Some(6)));
    assert!(s.has_keyword(skiff, Keyword::Flying));
}

/// Scout for Survivors: "Return up to three target creature cards with total
/// mana value 3 or less from your graveyard to the battlefield. Put a +1/+1
/// counter on each of them."
#[test]
fn scout_for_survivors_returns_small_creatures_with_counters() {
    let s = white(Scenario::new(), 3)
        .hand(P0, &[SCOUT_FOR_SURVIVORS])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, SAVANNAH_LIONS])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let lions: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|&c| s.object(c).unwrap().card.oracle_id == Some(SAVANNAH_LIONS))
        .collect();
    assert!(
        try_cast(
            &s,
            P0,
            &SCOUT_FOR_SURVIVORS,
            vec![obj(bear), obj(lions[0]), obj(lions[1])],
            Payment::from_pool()
        )
        .is_err(),
        "total mana value 4"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCOUT_FOR_SURVIVORS,
        vec![obj(bear), obj(lions[0])],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lion = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((plus(&s, bear), plus(&s, lion)), (1, 1));
    assert_eq!(s.player(P0).graveyard.len(), 2, "the other Lions and Scout");
}

/// Scout for Survivors: the counters are put on the creatures after they
/// enter, so "whenever you put counters on a creature" abilities see it.
#[test]
fn scout_for_survivors_puts_the_counters_on_after_they_enter() {
    let s = white(Scenario::new(), 3)
        .hand(P0, &[SCOUT_FOR_SURVIVORS])
        .battlefield(P0, &[EARTH_KINGDOM_GENERAL])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCOUT_FOR_SURVIVORS,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(plus(&s, bear), 1);
    assert_eq!(s.stack.len(), 1, "the General's trigger");
}

/// Seam Rip: "When this enchantment enters, exile target nonland permanent
/// an opponent controls with mana value 2 or less until this enchantment
/// leaves the battlefield."
#[test]
fn seam_rip_exiles_a_cheap_permanent_until_it_leaves() {
    let s = white(Scenario::new(), 4)
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[SEAM_RIP, EMERGENCY_EJECT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SEAM_RIP, vec![], Payment::from_pool()));
    for id in [angel, lions] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(id)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    exiled(&s, &BEAR_CUB);
    let rip = s.find_on_battlefield(P0, &SEAM_RIP).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_EJECT,
        vec![obj(rip)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// The Seriema: "When The Seriema enters, search your library for a
/// legendary creature card, reveal it, put it into your hand, then shuffle.
/// Station. 7+ | Flying. Other tapped legendary creatures you control have
/// indestructible."
#[test]
fn the_seriema_tutors_a_legend_and_protects_tapped_legends() {
    let s = white(Scenario::new(), 3)
        .hand(P0, &[THE_SERIEMA])
        .library(P0, &[PLAINS, SAVANNAH_LIONS, THALIA_GUARDIAN_OF_THRABEN])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_SERIEMA,
        vec![],
        Payment::from_pool(),
    )));
    let lions = in_library(&s, P0, &SAVANNAH_LIONS);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lions]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not legendary"
    );
    let thalia = in_library(&s, P0, &THALIA_GUARDIAN_OF_THRABEN);
    let s = choose(&s, P0, vec![thalia]);
    assert!(s.find_in_hand(P0, &THALIA_GUARDIAN_OF_THRABEN).is_some());
    let ship = s.find_on_battlefield(P0, &THE_SERIEMA).unwrap();
    assert!(!s.is_creature(ship));

    let position = |n: u32| {
        Scenario::new()
            .battlefield(P0, &[THE_SERIEMA, TANNUK_STEADFAST_SECOND])
            .battlefield_tapped(P0, &[THALIA_GUARDIAN_OF_THRABEN, BEAR_CUB])
            .counters(P0, &THE_SERIEMA, charge(), n)
            .build()
    };
    let s = position(7);
    let ship = s.find_on_battlefield(P0, &THE_SERIEMA).unwrap();
    let thalia = s
        .find_on_battlefield(P0, &THALIA_GUARDIAN_OF_THRABEN)
        .unwrap();
    let tannuk = s.find_on_battlefield(P0, &TANNUK_STEADFAST_SECOND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.is_creature(ship) && s.has_keyword(ship, Keyword::Flying));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(5), Some(5)));
    assert!(s.has_keyword(thalia, Keyword::Indestructible));
    assert!(!s.has_keyword(tannuk, Keyword::Indestructible), "untapped");
    assert!(
        !s.has_keyword(bear, Keyword::Indestructible),
        "not legendary"
    );
    let s = position(6);
    let thalia = s
        .find_on_battlefield(P0, &THALIA_GUARDIAN_OF_THRABEN)
        .unwrap();
    assert!(!s.has_keyword(thalia, Keyword::Indestructible), "below 7");
}

/// Squire's Lightblade: "Flash. When this Equipment enters, attach it to
/// target creature you control. That creature gains first strike until end
/// of turn. Equipped creature gets +1/+0. Equip {3}"
#[test]
fn squires_lightblade_attaches_with_first_strike() {
    let s = white(Scenario::new(), 1)
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SQUIRES_LIGHTBLADE])
        .build();
    let s = if s.priority == Some(P1) {
        pass_priority(&s)
    } else {
        s
    };
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SQUIRES_LIGHTBLADE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    let blade = s.find_on_battlefield(P0, &SQUIRES_LIGHTBLADE).unwrap();
    assert_eq!(s.object(blade).unwrap().attached_to, Some(bear));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

/// Passes priority once (the active player's, with an empty stack).
fn pass_priority(s: &GameState) -> GameState {
    apply(s, GameAction::pass(s.priority.unwrap()), &ApplyFlags::NONE).unwrap()
}

/// Starfield Shepherd: "Flying. When this creature enters, search your
/// library for a basic Plains card or a creature card with mana value 1 or
/// less, reveal it, put it into your hand, then shuffle. Warp {1}{W}"
#[test]
fn starfield_shepherd_finds_a_plains_or_a_one_drop() {
    let s = white(Scenario::new(), 2)
        .hand(P0, &[STARFIELD_SHEPHERD])
        .library(P0, &[BEAR_CUB, PLAINS, SAVANNAH_LIONS, FOREST])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STARFIELD_SHEPHERD,
        vec![],
        warp(),
    )));
    let shepherd = s.find_on_battlefield(P0, &STARFIELD_SHEPHERD).unwrap();
    assert!(s.has_keyword(shepherd, Keyword::Flying));
    for card in [BEAR_CUB, FOREST] {
        let id = in_library(&s, P0, &card);
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![id]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{card}"
        );
    }
    let plains = choose(&s, P0, vec![in_library(&s, P0, &PLAINS)]);
    assert!(plains.find_in_hand(P0, &PLAINS).is_some());
    let lions = choose(&s, P0, vec![in_library(&s, P0, &SAVANNAH_LIONS)]);
    assert!(lions.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Starport Security: "{3}{W}, {T}: Tap another target creature. This
/// ability costs {2} less to activate if you control a creature with a
/// +1/+1 counter on it." Starfighter Pilot: "Whenever this creature becomes
/// tapped, surveil 1."
#[test]
fn starport_security_taps_a_starfighter_pilot_which_surveils() {
    let base = white(Scenario::new(), 2)
        .battlefield(P0, &[STARPORT_SECURITY, STARFIGHTER_PILOT, BEAR_CUB])
        .library(P0, &[PLAINS, PLAINS]);
    let s = base.clone().build();
    let security = s.find_on_battlefield(P0, &STARPORT_SECURITY).unwrap();
    assert!(s.is_creature(security));
    assert!(
        s.characteristics(security)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    let pilot = s.find_on_battlefield(P0, &STARFIGHTER_PILOT).unwrap();
    let i = ability_index(&s, security, "Tap another target creature");
    assert!(
        activate(&s, P0, security, i, vec![obj(pilot)], Payment::from_pool()).is_err(),
        "{{3}}{{W}} with no +1/+1 counter around"
    );
    assert!(
        activate(
            &s,
            P0,
            security,
            i,
            vec![obj(security)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = white(base, 2)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = activate(&s, P0, security, i, vec![obj(pilot)], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2, "it cost {{1}}{{W}}");
    let s = resolve_top(&s);
    assert!(s.object(pilot).unwrap().tapped);
    // The Pilot's trigger: surveil 1.
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(
        s.find_in_graveyard(P0, &PLAINS).is_some(),
        "surveilled away"
    );
}

/// Sunstar Chaplain: "At the beginning of your end step, if you control two
/// or more tapped creatures, put a +1/+1 counter on target creature you
/// control. {2}, Remove a +1/+1 counter from a creature you control: Tap
/// target artifact or creature."
#[test]
fn sunstar_chaplain_rewards_tapped_creatures_and_spends_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSTAR_CHAPLAIN])
        .battlefield_tapped(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let chaplain = s.find_on_battlefield(P0, &SUNSTAR_CHAPLAIN).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(chaplain)]));
    assert_eq!(plus(&s, chaplain), 1);

    let s = Scenario::new()
        .battlefield(P0, &[SUNSTAR_CHAPLAIN, SAVANNAH_LIONS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup || s.turn.number == 2);
    let chaplain = s.find_on_battlefield(P0, &SUNSTAR_CHAPLAIN).unwrap();
    assert_eq!(plus(&s, chaplain), 0, "only one tapped creature");

    let base = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[SUNSTAR_CHAPLAIN, BEAR_CUB])
        .battlefield(P1, &[SWIFTFOOT_BOOTS]);
    let s = base.clone().build();
    let chaplain = s.find_on_battlefield(P0, &SUNSTAR_CHAPLAIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let boots = s.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).unwrap();
    let i = ability_index(&s, chaplain, "Tap target artifact");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            bear,
            CounterKind::PlusOnePlusOne,
            1,
        )])],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, chaplain, i, vec![obj(boots)], payment.clone()).is_err(),
        "no counter to remove"
    );
    let s = base
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = resolve_top(&activate(&s, P0, chaplain, i, vec![obj(boots)], payment).unwrap());
    assert!(s.object(boots).unwrap().tapped);
    assert_eq!(plus(&s, bear), 0);
}

/// Sunstar Expansionist: "When this creature enters, if an opponent controls
/// more lands than you, create a Lander token. Landfall — Whenever a land
/// you control enters, this creature gets +1/+0 until end of turn."
#[test]
fn sunstar_expansionist_catches_up_on_lands() {
    let s = white(Scenario::new(), 2)
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[SUNSTAR_EXPANSIONIST, PLAINS])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SUNSTAR_EXPANSIONIST,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, P0, &cards::token_ids::LANDER), 1);
    let knight = s.find_on_battlefield(P0, &SUNSTAR_EXPANSIONIST).unwrap();
    let s = resolve_top(&play_land(&s, P0, &PLAINS));
    assert_eq!(s.power(knight), Some(3), "landfall");

    let s = white(Scenario::new(), 2)
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[SUNSTAR_EXPANSIONIST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUNSTAR_EXPANSIONIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "the lands are even");
    assert_eq!(tokens(&s, P0, &cards::token_ids::LANDER), 0);
}

/// Sunstar Lightsmith: "Whenever you cast your second spell each turn, put a
/// +1/+1 counter on this creature and draw a card."
#[test]
fn sunstar_lightsmith_grows_and_draws_on_the_second_spell() {
    let s = white(Scenario::new(), 2)
        .battlefield(P0, &[SUNSTAR_LIGHTSMITH])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HONOR, HONOR])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let smith = s.find_on_battlefield(P0, &SUNSTAR_LIGHTSMITH).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HONOR,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, smith), 0, "first spell");
    let s = cast(&s, P0, &HONOR, vec![obj(angel)], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(plus(&s, smith), 1);
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "Honor drew one, the trigger one"
    );
}

/// Wedgelight Rammer: "When this Spacecraft enters, create a 2/2 colorless
/// Robot artifact creature token. Station. 9+ | Flying, first strike"
#[test]
fn wedgelight_rammer_brings_a_robot_and_flies_at_nine() {
    let s = white(Scenario::new(), 4)
        .hand(P0, &[WEDGELIGHT_RAMMER])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WEDGELIGHT_RAMMER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, P0, &cards::token_ids::ROBOT_2_2_COLORLESS), 1);
    let position = |n: u32| {
        Scenario::new()
            .battlefield(P0, &[WEDGELIGHT_RAMMER])
            .counters(P0, &WEDGELIGHT_RAMMER, charge(), n)
            .build()
    };
    let s = position(8);
    let ship = s.find_on_battlefield(P0, &WEDGELIGHT_RAMMER).unwrap();
    assert!(!s.is_creature(ship));
    let s = position(9);
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(3), Some(4)));
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::FirstStrike));
}

/// Weftblade Enhancer: "When this creature enters, put a +1/+1 counter on
/// each of up to two target creatures. Warp {2}{W}"
#[test]
fn weftblade_enhancer_counters_up_to_two_creatures() {
    let s = white(Scenario::new(), 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[WEFTBLADE_ENHANCER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &WEFTBLADE_ENHANCER, vec![], warp()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear), obj(angel), obj(lions)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(plus(&none, bear), 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear), obj(angel)]));
    assert_eq!(
        (plus(&s, bear), plus(&s, angel), plus(&s, lions)),
        (1, 1, 0)
    );
}

/// Zealous Display: "Creatures you control get +2/+0 until end of turn. If
/// it's not your turn, untap those creatures."
#[test]
fn zealous_display_untaps_only_on_the_opponents_turn() {
    let position = |active: PlayerId| {
        white(Scenario::new(), 3)
            .active_player(active)
            .battlefield_tapped(P0, &[BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[ZEALOUS_DISPLAY])
            .build()
    };
    let s = position(P0);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZEALOUS_DISPLAY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.power(lions), Some(2), "only yours");
    assert!(s.object(bear).unwrap().tapped, "your turn: no untap");

    let s = position(P1);
    let s = if s.priority == Some(P1) {
        pass_priority(&s)
    } else {
        s
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZEALOUS_DISPLAY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert!(!s.object(bear).unwrap().tapped, "not your turn: untapped");
}
