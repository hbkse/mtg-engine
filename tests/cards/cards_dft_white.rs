//! Behaviour tests for the white Aetherdrift (DFT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Basri, Tomorrow's Champion: "{W}, {T}, Exert Basri: Create a 1/1 white
/// Cat creature token with lifelink." Exerted, Basri stays tapped through
/// your next untap step (rule 701.43a).
#[test]
fn basri_makes_a_cat_and_stays_exerted() {
    let s = Scenario::new()
        .battlefield(P0, &[BASRI_TOMORROWS_CHAMPION, PLAINS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let basri = s
        .find_on_battlefield(P0, &BASRI_TOMORROWS_CHAMPION)
        .unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let i = ability_index(&s, basri, "Exert Basri");
    let s = resolve_top(&activate(&s, P0, basri, i, vec![], Payment::tap(&[plains])).unwrap());
    let cat = s.find_on_battlefield_named(P0, "Cat Token").unwrap();
    assert!(s.has_keyword(cat, Keyword::Lifelink));
    let main = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        })
    };
    let s = main(&s, 3);
    assert!(s.object(basri).unwrap().tapped, "exerted");
    assert!(!s.object(plains).unwrap().tapped);
    let s = main(&s, 5);
    assert!(!s.object(basri).unwrap().tapped);
}

/// Basri, Tomorrow's Champion: "Cycling {2}{W}. When you cycle this card,
/// Cats you control gain hexproof and indestructible until end of turn."
#[test]
fn basri_cycles_to_protect_cats() {
    let s = Scenario::new()
        .hand(P0, &[BASRI_TOMORROWS_CHAMPION])
        .battlefield(P0, &[REGAL_CARACAL, BEAR_CUB])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::White, 3)
        .build();
    let basri = s.find_in_hand(P0, &BASRI_TOMORROWS_CHAMPION).unwrap();
    let caracal = s.find_on_battlefield(P0, &REGAL_CARACAL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, basri, "Cycling");
    let s = resolve_top(&activate(&s, P0, basri, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(caracal, Keyword::Hexproof));
    assert!(s.has_keyword(caracal, Keyword::Indestructible));
    assert!(!s.has_keyword(bear, Keyword::Hexproof), "not a Cat");
}

/// Daring Mechanic: "{3}{W}: Put a +1/+1 counter on target Mount or
/// Vehicle." A Vehicle that isn't a creature is a legal target; a plain
/// creature is not.
#[test]
fn daring_mechanic_puts_a_counter_on_a_vehicle_only() {
    let s = Scenario::new()
        .battlefield(P0, &[DARING_MECHANIC, GREAT_GILDED_BOAT, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let mechanic = s.find_on_battlefield(P0, &DARING_MECHANIC).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, mechanic, "Put a +1/+1 counter");
    assert!(
        activate(
            &s,
            P0,
            mechanic,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature that is neither Mount nor Vehicle"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mechanic,
            i,
            vec![Target::Object(boat)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(boat)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Tune Up: "Return target artifact card from your graveyard to the
/// battlefield. If it's a Vehicle, it becomes an artifact creature."
#[test]
fn tune_up_makes_a_returned_vehicle_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[TUNE_UP])
        .graveyard(P0, &[GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
        .mana(P0, ManaType::White, 4)
        .build();
    let boat = s.find_in_graveyard(P0, &GREAT_GILDED_BOAT).unwrap();
    let sphere = s.find_in_graveyard(P0, &CHROMATIC_SPHERE).unwrap();
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &TUNE_UP,
        vec![Target::Object(boat)],
        Payment::from_pool(),
    ));
    let boat = s1.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    assert!(s1.characteristics(boat).unwrap().is_creature());

    // Not a Vehicle: it just returns, and stays a noncreature artifact.
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &TUNE_UP,
        vec![Target::Object(sphere)],
        Payment::from_pool(),
    ));
    let sphere = s2.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    assert!(!s2.characteristics(sphere).unwrap().is_creature());
}

/// Leonin Surveyor starts its controller's engines (rule 704.5aa) and has
/// first strike only during their turn.
#[test]
fn leonin_surveyor_starts_your_engines_and_strikes_first_on_your_turn() {
    let s = Scenario::new()
        .hand(P0, &[LEONIN_SURVEYOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEONIN_SURVEYOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    assert_eq!(s.player(P1).speed, None);
    let id = s.find_on_battlefield(P0, &LEONIN_SURVEYOR).unwrap();
    assert!(s.has_keyword(id, Keyword::FirstStrike));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LEONIN_SURVEYOR])
        .build();
    let id = s.find_on_battlefield(P0, &LEONIN_SURVEYOR).unwrap();
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
}

/// Leonin Surveyor's max speed ability works from the graveyard (rule
/// 702.178b), only at max speed.
#[test]
fn leonin_surveyor_draws_from_the_graveyard_at_max_speed() {
    let build = |speed: u32| {
        Scenario::new()
            .graveyard(P0, &[LEONIN_SURVEYOR])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 3)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let id = s.find_in_graveyard(P0, &LEONIN_SURVEYOR).unwrap();
    let index = ability_index(&s, id, "Exile this card");
    assert!(activate(&s, P0, id, index, vec![], Payment::from_pool()).is_err());

    let s = build(4);
    let id = s.find_in_graveyard(P0, &LEONIN_SURVEYOR).unwrap();
    let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &LEONIN_SURVEYOR).is_none());
    assert!(s.exile.iter().any(|e| {
        s.object(*e)
            .is_some_and(|o| o.card.oracle_id == Some(LEONIN_SURVEYOR))
    }));
}

/// Lightwheel Enhancements: "Max speed — You may cast this card from your
/// graveyard" (rule 702.178b), by its owner's speed; the enchanted
/// permanent gets +1/+1 and vigilance.
#[test]
fn lightwheel_enhancements_returns_from_the_graveyard_at_max_speed() {
    let build = |speed: u32| {
        Scenario::new()
            .graveyard(P0, &[LIGHTWHEEL_ENHANCEMENTS])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::White, 1)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let aura = s.find_in_graveyard(P0, &LIGHTWHEEL_ENHANCEMENTS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            aura,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = build(4);
    let aura = s.find_in_graveyard(P0, &LIGHTWHEEL_ENHANCEMENTS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            aura,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &LIGHTWHEEL_ENHANCEMENTS)
            .is_some()
    );
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Taps `creatures` to pay a crew or "tap N untapped ..." cost.
fn tap_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

// ----- Vehicles and Mounts (crew, saddle) ---------------------------------

/// Activates `source`'s crew or saddle ability (`keyword`: "Crew" or
/// "Saddle") tapping `creatures`, and resolves the stack.
fn crew_or_saddle(
    s: &GameState,
    source: ObjectId,
    keyword: &str,
    creatures: &[ObjectId],
) -> GameState {
    let i = ability_index(s, source, keyword);
    let mut s = activate(s, P0, source, i, vec![], tap_payment(creatures)).unwrap();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Brightfield Mustang: "Whenever this creature attacks while saddled,
/// untap it and put a +1/+1 counter on it. Saddle 1."
#[test]
fn brightfield_mustang_untaps_and_grows_when_it_attacks_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHTFIELD_MUSTANG, LLANOWAR_ELVES])
        .build();
    let mustang = s.find_on_battlefield(P0, &BRIGHTFIELD_MUSTANG).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = crew_or_saddle(&s, mustang, "Saddle", &[elves]);
    assert!(s.object(mustang).unwrap().saddled);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mustang], P1);
    assert!(s.object(mustang).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!s.object(mustang).unwrap().tapped);
    assert_eq!(
        s.object(mustang)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Brightfield Mustang without saddling: attacking doesn't trigger it.
#[test]
fn brightfield_mustang_unsaddled_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHTFIELD_MUSTANG])
        .build();
    let mustang = s.find_on_battlefield(P0, &BRIGHTFIELD_MUSTANG).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mustang], P1);
    assert!(s.stack.is_empty());
    assert!(s.object(mustang).unwrap().tapped);
}

/// Interface Ace (0/4): "This creature saddles Mounts and crews Vehicles
/// using its toughness rather than its power. Whenever this creature
/// becomes tapped during your turn, untap it. This ability triggers only
/// once each turn."
#[test]
fn interface_ace_crews_with_its_toughness_and_untaps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[INTERFACE_ACE, EARTHRUMBLER, GREAT_GILDED_BOAT])
        .build();
    let ace = s.find_on_battlefield(P0, &INTERFACE_ACE).unwrap();
    let rumbler = s.find_on_battlefield(P0, &EARTHRUMBLER).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    // Crew 3 with toughness 4; it untaps.
    let s = crew_or_saddle(&s, rumbler, "Crew", &[ace]);
    assert!(s.is_creature(rumbler));
    assert!(!s.object(ace).unwrap().tapped, "untapped by its trigger");
    // Only once each turn: crewing again leaves it tapped.
    let s = crew_or_saddle(&s, boat, "Crew", &[ace]);
    assert!(s.is_creature(boat));
    assert!(s.object(ace).unwrap().tapped);
}

/// Cloudspire Captain (2/3): "Mounts and Vehicles you control get +1/+1.
/// This creature saddles Mounts and crews Vehicles as though its power were
/// 2 greater." It crews 3 alone, and the crewed Vehicle gets +1/+1.
#[test]
fn cloudspire_captain_crews_as_power_four_and_pumps_vehicles() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSPIRE_CAPTAIN, EARTHRUMBLER, BRIGHTFIELD_MUSTANG])
        .build();
    let captain = s.find_on_battlefield(P0, &CLOUDSPIRE_CAPTAIN).unwrap();
    let rumbler = s.find_on_battlefield(P0, &EARTHRUMBLER).unwrap();
    let mustang = s.find_on_battlefield(P0, &BRIGHTFIELD_MUSTANG).unwrap();
    assert_eq!((s.power(mustang), s.toughness(mustang)), (Some(4), Some(4)));
    assert_eq!((s.power(captain), s.toughness(captain)), (Some(2), Some(3)));
    let s = crew_or_saddle(&s, rumbler, "Crew", &[captain]);
    assert_eq!((s.power(rumbler), s.toughness(rumbler)), (Some(8), Some(7)));
}

/// Canyon Vaulter: "Whenever this creature saddles a Mount or crews a
/// Vehicle during your main phase, that Mount or Vehicle gains flying until
/// end of turn." Crewing in the beginning of combat step doesn't trigger
/// it.
#[test]
fn canyon_vaulter_gives_flying_when_it_crews_in_a_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[CANYON_VAULTER, GREAT_GILDED_BOAT])
        .build();
    let vaulter = s.find_on_battlefield(P0, &CANYON_VAULTER).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let main = crew_or_saddle(&s, boat, "Crew", &[vaulter]);
    assert!(main.is_creature(boat));
    assert!(main.has_keyword(boat, Keyword::Flying));

    let combat = Scenario::new()
        .battlefield(P0, &[CANYON_VAULTER, GREAT_GILDED_BOAT])
        .step(Step::BeginningOfCombat)
        .build();
    let vaulter = combat.find_on_battlefield(P0, &CANYON_VAULTER).unwrap();
    let boat = combat.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let i = ability_index(&combat, boat, "Crew");
    let crewing = activate(&combat, P0, boat, i, vec![], tap_payment(&[vaulter])).unwrap();
    assert_eq!(crewing.stack.len(), 1, "only the crew ability");
    let s = resolve_top(&crewing);
    assert!(s.is_creature(boat));
    assert!(!s.has_keyword(boat, Keyword::Flying));
}

/// The Pilot token: "This token saddles Mounts and crews Vehicles as though
/// its power were 2 greater": a 1/1 that crews 3.
#[test]
fn pilot_token_crews_as_though_its_power_were_three() {
    let pilot =
        cards::token(&cards::token_ids::PILOT_1_1_COLORLESS_THIS_TOKEN_SADDLES_MOUNTS).unwrap();
    assert_eq!((pilot.power, pilot.toughness), (Some(1), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[EARTHRUMBLER])
        .permanent(P0, pilot)
        .build();
    let rumbler = s.find_on_battlefield(P0, &EARTHRUMBLER).unwrap();
    let pilot = s.find_on_battlefield_named(P0, "Pilot Token").unwrap();
    let s = crew_or_saddle(&s, rumbler, "Crew", &[pilot]);
    assert!(s.is_creature(rumbler));
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile.iter().any(|e| {
        s.object(*e)
            .is_some_and(|o| o.card.oracle_id == Some(card.clone()))
    })
}

/// Whether choosing `target` for the pending trigger is refused.
fn trigger_target_refused(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Casts Collision Course in `mode` at `target`, if that is legal.
fn collision_course_at(
    s: &GameState,
    target: ObjectId,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &COLLISION_COURSE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Air Response Unit: "Flying, vigilance. Crew 1."
#[test]
fn air_response_unit_flies_has_vigilance_and_crews_one() {
    let s = Scenario::new()
        .battlefield(P0, &[AIR_RESPONSE_UNIT, BEAR_CUB])
        .build();
    let unit = s.find_on_battlefield(P0, &AIR_RESPONSE_UNIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(unit, Keyword::Flying));
    assert!(s.has_keyword(unit, Keyword::Vigilance));
    assert!(!s.is_creature(unit));
    let i = ability_index(&s, unit, "Crew");
    let s = resolve_top(&activate(&s, P0, unit, i, vec![], tap_payment(&[bear])).unwrap());
    assert!(s.is_creature(unit));
    assert_eq!((s.power(unit), s.toughness(unit)), (Some(3), Some(3)));
}

/// Broadcast Rambler: "When this Vehicle enters, create a 1/1 colorless
/// Thopter artifact creature token with flying. Crew 1."
#[test]
fn broadcast_rambler_makes_a_thopter_and_crews_one() {
    let s = Scenario::new()
        .hand(P0, &[BROADCAST_RAMBLER])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BROADCAST_RAMBLER,
        vec![],
        Payment::from_pool(),
    ));
    let rambler = s.find_on_battlefield(P0, &BROADCAST_RAMBLER).unwrap();
    let thopter = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Thopter Token")
        .map(|o| o.id)
        .expect("a Thopter");
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert!(!s.is_creature(rambler));
    let i = ability_index(&s, rambler, "Crew");
    let s = resolve_top(&activate(&s, P0, rambler, i, vec![], tap_payment(&[thopter])).unwrap());
    assert_eq!((s.power(rambler), s.toughness(rambler)), (Some(5), Some(4)));
}

/// Collision Course, first mode: "Collision Course deals X damage to target
/// creature, where X is the number of permanents you control that are
/// creatures and/or Vehicles." A Vehicle counts, a plain artifact does not.
#[test]
fn collision_course_counts_creatures_and_vehicles_you_control() {
    let build = |extra_creature: bool| {
        let mut mine = vec![GREAT_GILDED_BOAT, CHROMATIC_SPHERE];
        if extra_creature {
            mine.push(BEAR_CUB);
        }
        Scenario::new()
            .hand(P0, &[COLLISION_COURSE])
            .battlefield(P0, &mine)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    // The Vehicle and the creature count (2): the 2/2 dies.
    let s = build(true);
    let target = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&collision_course_at(&s, target, 0).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    // Only the Vehicle counts (1): the 2/2 survives.
    let s = build(false);
    let target = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&collision_course_at(&s, target, 0).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());

    // The first mode needs a creature as its target.
    let s = build(true);
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    assert!(collision_course_at(&s, sphere, 0).is_err());
}

/// Collision Course, second mode: "Destroy target artifact."
#[test]
fn collision_course_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[COLLISION_COURSE])
        .battlefield(P1, &[CHROMATIC_SPHERE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        collision_course_at(&s, bears, 1).is_err(),
        "not an artifact"
    );
    let s = resolve_top(&collision_course_at(&s, sphere, 1).unwrap());
    assert!(s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Detention Chariot: "When this Vehicle enters, exile target artifact or
/// creature an opponent controls until this Vehicle leaves the battlefield."
#[test]
fn detention_chariot_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[DETENTION_CHARIOT, RIDES_END])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SIEGE_WURM, FOREST])
        .mana(P0, ManaType::White, 11)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast(&s, P0, &DETENTION_CHARIOT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(trigger_target_refused(&s, mine), "an opponent's");
    assert!(trigger_target_refused(&s, forest), "artifact or creature");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(wurm)]));
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_none());
    assert!(in_exile(&s, &SIEGE_WURM));

    // The Chariot leaves the battlefield: the Wurm comes back.
    let chariot = s.find_on_battlefield(P0, &DETENTION_CHARIOT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &RIDES_END,
        vec![Target::Object(chariot)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DETENTION_CHARIOT).is_none());
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_some());
}

/// Detention Chariot: "Crew 3. Cycling {W}."
#[test]
fn detention_chariot_cycles_for_w_and_crews_three() {
    let s = Scenario::new()
        .hand(P0, &[DETENTION_CHARIOT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let chariot = s.find_in_hand(P0, &DETENTION_CHARIOT).unwrap();
    let i = ability_index(&s, chariot, "Cycling");
    let s = settle(&activate(&s, P0, chariot, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &DETENTION_CHARIOT).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[DETENTION_CHARIOT, GRIZZLY_BEARS, SIEGE_WURM])
        .build();
    let chariot = s.find_on_battlefield(P0, &DETENTION_CHARIOT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let i = ability_index(&s, chariot, "Crew");
    assert!(activate(&s, P0, chariot, i, vec![], tap_payment(&[bears])).is_err());
    let s = resolve_top(&activate(&s, P0, chariot, i, vec![], tap_payment(&[wurm])).unwrap());
    assert!(s.is_creature(chariot));
}

/// Gallant Strike: "Destroy target creature with toughness 4 or greater.
/// Cycling {2}."
#[test]
fn gallant_strike_destroys_only_big_toughness() {
    let s = Scenario::new()
        .hand(P0, &[GALLANT_STRIKE])
        .battlefield(P1, &[SIEGE_WURM, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GALLANT_STRIKE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GALLANT_STRIKE,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_none());

    let s = Scenario::new()
        .hand(P0, &[GALLANT_STRIKE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &GALLANT_STRIKE).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Guidelight Synergist: "Flying. This creature gets +1/+0 for each
/// artifact you control." It counts itself, and not the opponent's.
#[test]
fn guidelight_synergist_grows_with_your_artifacts() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GUIDELIGHT_SYNERGIST, GREAT_GILDED_BOAT, CHROMATIC_SPHERE],
        )
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .build();
    let id = s.find_on_battlefield(P0, &GUIDELIGHT_SYNERGIST).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(4)));
}

/// Lightshield Parry: "Target creature gets +2/+2 until end of turn.
/// Cycling {2}."
#[test]
fn lightshield_parry_pumps_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTSHIELD_PARRY])
        .battlefield(P0, &[GRIZZLY_BEARS, GREAT_GILDED_BOAT])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTSHIELD_PARRY,
            vec![Target::Object(boat)],
            Payment::from_pool()
        )
        .is_err(),
        "a noncreature Vehicle isn't a creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTSHIELD_PARRY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));

    let s = Scenario::new()
        .hand(P0, &[LIGHTSHIELD_PARRY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &LIGHTSHIELD_PARRY).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Lotusguard Disciple: "Flying. When this creature enters, target creature
/// or Vehicle gains lifelink and indestructible until end of turn."
#[test]
fn lotusguard_disciple_gives_a_vehicle_lifelink_and_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[LOTUSGUARD_DISCIPLE])
        .battlefield(P0, &[GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
        .mana(P0, ManaType::White, 3)
        .build();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOTUSGUARD_DISCIPLE,
        vec![],
        Payment::from_pool(),
    ));
    let disciple = s.find_on_battlefield(P0, &LOTUSGUARD_DISCIPLE).unwrap();
    assert!(s.has_keyword(disciple, Keyword::Flying));
    assert!(
        trigger_target_refused(&s, sphere),
        "an artifact that is neither creature nor Vehicle"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(boat)]));
    assert!(s.has_keyword(boat, Keyword::Lifelink));
    assert!(s.has_keyword(boat, Keyword::Indestructible));
    assert!(!s.has_keyword(disciple, Keyword::Lifelink));
}

/// Nesting Bot: "Start your engines! When this creature dies, create a 1/1
/// colorless Servo artifact creature token. Max speed — This creature gets
/// +1/+0."
#[test]
fn nesting_bot_starts_engines_and_gains_power_at_max_speed() {
    let s = Scenario::new()
        .hand(P0, &[NESTING_BOT])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &NESTING_BOT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).speed, Some(1));
    let bot = s.find_on_battlefield(P0, &NESTING_BOT).unwrap();
    assert_eq!(s.power(bot), Some(1));

    let build = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[NESTING_BOT])
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let bot = s.find_on_battlefield(P0, &NESTING_BOT).unwrap();
    assert_eq!(s.power(bot), Some(1));
    let s = build(4);
    let bot = s.find_on_battlefield(P0, &NESTING_BOT).unwrap();
    assert_eq!(s.power(bot), Some(2));
}

#[test]
fn nesting_bot_leaves_a_servo_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_STRIKE])
        .battlefield(P0, &[NESTING_BOT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bot = s.find_on_battlefield(P0, &NESTING_BOT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(bot)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &NESTING_BOT).is_none());
    let servo = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Servo Token")
        .expect("a Servo");
    assert!(
        s.characteristics(servo.id)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

/// Perilous Snare: "Start your engines! When this artifact enters, exile
/// target nonland permanent an opponent controls until this artifact leaves
/// the battlefield."
#[test]
fn perilous_snare_exiles_a_nonland_permanent_of_an_opponent() {
    let s = Scenario::new()
        .hand(P0, &[PERILOUS_SNARE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SIEGE_WURM, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = resolve_top(&cast(&s, P0, &PERILOUS_SNARE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).speed, Some(1));
    assert!(trigger_target_refused(&s, mine), "an opponent's");
    assert!(trigger_target_refused(&s, forest), "nonland");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(wurm)]));
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_none());
    assert!(in_exile(&s, &SIEGE_WURM));
}

/// Perilous Snare: "Max speed — {T}: Put a +1/+1 counter on target creature
/// or Vehicle you control. Activate only as a sorcery."
#[test]
fn perilous_snare_max_speed_puts_a_counter_at_sorcery_speed() {
    let build = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[PERILOUS_SNARE, GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let snare = s.find_on_battlefield(P0, &PERILOUS_SNARE).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let i = ability_index(&s, snare, "Put a +1/+1 counter");
    assert!(
        activate(
            &s,
            P0,
            snare,
            i,
            vec![Target::Object(boat)],
            Payment::from_pool()
        )
        .is_err(),
        "needs max speed"
    );
    let s = build(4);
    let snare = s.find_on_battlefield(P0, &PERILOUS_SNARE).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    for bad in [sphere, theirs] {
        assert!(
            activate(
                &s,
                P0,
                snare,
                i,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            snare,
            i,
            vec![Target::Object(boat)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, boat), 1);

    // The opponent's turn: not at instant speed.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PERILOUS_SNARE, GREAT_GILDED_BOAT])
        .speed(P0, 4)
        .build();
    let snare = s.find_on_battlefield(P0, &PERILOUS_SNARE).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            snare,
            i,
            vec![Target::Object(boat)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Pride of the Road: "Vigilance. Max speed — At the beginning of combat on
/// your turn, target creature or Vehicle you control gains double strike
/// until end of turn."
#[test]
fn pride_of_the_road_grants_double_strike_at_max_speed() {
    let at_combat = |s: &GameState| {
        advance_until(s, |s| {
            s.pending.is_some() || !s.stack.is_empty() || s.turn.step == Step::DeclareAttackers
        })
    };
    let s = Scenario::new()
        .battlefield(P0, &[PRIDE_OF_THE_ROAD, GREAT_GILDED_BOAT])
        .speed(P0, 3)
        .build();
    let pride = s.find_on_battlefield(P0, &PRIDE_OF_THE_ROAD).unwrap();
    assert!(s.has_keyword(pride, Keyword::Vigilance));
    let s = at_combat(&s);
    assert!(s.stack.is_empty(), "no max speed, no trigger");
    assert!(matches!(
        s.pending,
        None | Some(Decision::DeclareAttackers { .. })
    ));

    let s = Scenario::new()
        .battlefield(P0, &[PRIDE_OF_THE_ROAD, GREAT_GILDED_BOAT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .speed(P0, 4)
        .build();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = at_combat(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        trigger_target_refused(&s, theirs),
        "a creature or Vehicle you control"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(boat)]));
    assert!(s.has_keyword(boat, Keyword::DoubleStrike));
}

/// Ride's End: "This spell costs {3} less to cast if it targets a tapped
/// permanent. Exile target creature or Vehicle."
#[test]
fn rides_end_is_cheaper_against_a_tapped_permanent() {
    let build = |tapped: bool, mana: u32| {
        let sc = Scenario::new()
            .hand(P0, &[RIDES_END])
            .battlefield(P1, &[CHROMATIC_SPHERE])
            .mana(P0, ManaType::White, mana);
        if tapped {
            sc.battlefield_tapped(P1, &[SIEGE_WURM]).build()
        } else {
            sc.battlefield(P1, &[SIEGE_WURM]).build()
        }
    };
    let wurm = |s: &GameState| s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = build(false, 2);
    assert!(
        try_cast(
            &s,
            P0,
            &RIDES_END,
            vec![Target::Object(wurm(&s))],
            Payment::from_pool()
        )
        .is_err(),
        "an untapped target costs {{4}}{{W}}"
    );
    let s = build(true, 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIDES_END,
        vec![Target::Object(wurm(&s))],
        Payment::from_pool(),
    ));
    assert!(in_exile(&s, &SIEGE_WURM));
    let s = build(false, 5);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIDES_END,
        vec![Target::Object(wurm(&s))],
        Payment::from_pool(),
    ));
    assert!(in_exile(&s, &SIEGE_WURM));
    let s = build(true, 5);
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RIDES_END,
            vec![Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact that is neither creature nor Vehicle"
    );
}

/// Salvation Engine: "Other artifact creatures you control get +2/+2."
#[test]
fn salvation_engine_pumps_other_artifact_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SALVATION_ENGINE, GRIZZLY_BEARS, SUNDIAL_DAWN_TYRANT])
        .battlefield(P1, &[SUNDIAL_DAWN_TYRANT])
        .build();
    let engine = s.find_on_battlefield(P0, &SALVATION_ENGINE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sundial = s.find_on_battlefield(P0, &SUNDIAL_DAWN_TYRANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &SUNDIAL_DAWN_TYRANT).unwrap();
    assert_eq!(s.power(sundial), Some(5));
    assert_eq!(s.power(bears), Some(2), "not an artifact");
    assert_eq!(s.power(theirs), Some(3), "not yours");
    assert_eq!(s.characteristics(engine).unwrap().power, Some(6));
}

/// Salvation Engine: "Whenever this Vehicle attacks, return up to one target
/// artifact card from your graveyard to the battlefield. Crew 6." Crewed by
/// total power 7 (rule 702.122a), then attacking.
#[test]
fn salvation_engine_attacks_and_returns_an_artifact_card() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SALVATION_ENGINE, SIEGE_WURM, BEAR_CUB])
        .graveyard(P0, &[CHROMATIC_SPHERE, GRIZZLY_BEARS])
        .build();
    let engine = s.find_on_battlefield(P0, &SALVATION_ENGINE).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sphere = s.find_in_graveyard(P0, &CHROMATIC_SPHERE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, engine, "Crew");
    assert!(
        activate(&s, P0, engine, i, vec![], tap_payment(&[wurm])).is_err(),
        "power 5 is short of 6"
    );
    let s = resolve_top(&activate(&s, P0, engine, i, vec![], tap_payment(&[wurm, cub])).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[engine], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an artifact card"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(sphere)]));
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Skyseer's Chariot: "Flying. As this Vehicle enters, choose a nonland
/// card name. Activated abilities of sources with the chosen name cost {2}
/// more to activate. Crew 2."
#[test]
fn skyseers_chariot_taxes_activated_abilities_of_the_chosen_name() {
    let position = |mana: u32| {
        let s = Scenario::new()
            .hand(P0, &[SKYSEERS_CHARIOT])
            .battlefield(P0, &[DARING_MECHANIC, GREAT_GILDED_BOAT])
            .mana(P0, ManaType::White, mana)
            .build();
        let s = cast(&s, P0, &SKYSEERS_CHARIOT, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        name(&s, P0, "Daring Mechanic")
    };
    let mechanic_cost = |s: &GameState| {
        let mechanic = s.find_on_battlefield(P0, &DARING_MECHANIC).unwrap();
        let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
        let i = ability_index(s, mechanic, "Put a +1/+1 counter");
        activate(
            s,
            P0,
            mechanic,
            i,
            vec![Target::Object(boat)],
            Payment::from_pool(),
        )
    };
    let s = position(5);
    let chariot = s.find_on_battlefield(P0, &SKYSEERS_CHARIOT).unwrap();
    assert!(s.has_keyword(chariot, Keyword::Flying));
    assert!(mechanic_cost(&s).is_err(), "{{3}}{{W}} plus {{2}}");
    let s = position(8);
    assert!(mechanic_cost(&s).is_ok(), "{{5}}{{W}} is paid");
}

/// Spectacular Pileup: "All creatures and Vehicles lose indestructible until
/// end of turn, then destroy all creatures and Vehicles. Cycling {2}."
#[test]
fn spectacular_pileup_destroys_even_indestructible_creatures_and_vehicles() {
    let s = Scenario::new()
        .hand(P0, &[SPECTACULAR_PILEUP])
        .battlefield(P0, &[GRIZZLY_BEARS, GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
        .battlefield(P1, &[ZETALPA_PRIMAL_DAWN, FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let zetalpa = s.find_on_battlefield(P1, &ZETALPA_PRIMAL_DAWN).unwrap();
    assert!(s.has_keyword(zetalpa, Keyword::Indestructible));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTACULAR_PILEUP,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ZETALPA_PRIMAL_DAWN).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).is_none());
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

#[test]
fn spectacular_pileup_cycles_for_two() {
    let s = Scenario::new()
        .hand(P0, &[SPECTACULAR_PILEUP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SPECTACULAR_PILEUP).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Spotcycle Scouter: "When this Vehicle enters, scry 2. Crew 1."
#[test]
fn spotcycle_scouter_scries_two_and_crews_one() {
    let s = Scenario::new()
        .hand(P0, &[SPOTCYCLE_SCOUTER])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPOTCYCLE_SCOUTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected a scry decision, got {other:?}"),
    }
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.player(P0).library.len(),
        3,
        "scrying keeps every card in the library"
    );
    let new_top = s.player(P0).library[0];
    assert_eq!(s.object(new_top).unwrap().card.oracle_id, Some(ISLAND));
    let scouter = s.find_on_battlefield(P0, &SPOTCYCLE_SCOUTER).unwrap();
    let i = ability_index(&s, scouter, "Crew");
    let s = resolve_top(&activate(&s, P0, scouter, i, vec![], tap_payment(&[cub])).unwrap());
    assert_eq!((s.power(scouter), s.toughness(scouter)), (Some(3), Some(2)));
}

/// Sundial, Dawn Tyrant: a vanilla legendary 3/3 artifact creature.
#[test]
fn sundial_dawn_tyrant_is_a_vanilla_legendary_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNDIAL_DAWN_TYRANT])
        .build();
    let id = s.find_on_battlefield(P0, &SUNDIAL_DAWN_TYRANT).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.is_creature() && c.has_type(CardType::Artifact));
    assert!(c.has_subtype("Construct"));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Swiftwing Assailant: "Flying. Start your engines! Max speed — This
/// creature gets +0/+1 and has vigilance."
#[test]
fn swiftwing_assailant_gets_toughness_and_vigilance_at_max_speed() {
    let build = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[SWIFTWING_ASSAILANT])
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let id = s.find_on_battlefield(P0, &SWIFTWING_ASSAILANT).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(!s.has_keyword(id, Keyword::Vigilance));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    let s = build(4);
    let id = s.find_on_battlefield(P0, &SWIFTWING_ASSAILANT).unwrap();
    assert!(s.has_keyword(id, Keyword::Vigilance));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(4)));

    let s = Scenario::new()
        .hand(P0, &[SWIFTWING_ASSAILANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWIFTWING_ASSAILANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
}

/// Voyager Glidecar: "When this Vehicle enters, scry 1."
#[test]
fn voyager_glidecar_scries_one_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[VOYAGER_GLIDECAR])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOYAGER_GLIDECAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 1),
        other => panic!("expected a scry decision, got {other:?}"),
    }
}

/// Voyager Glidecar: "Tap three other untapped creatures you control: Until
/// end of turn, this Vehicle becomes an artifact creature and gains flying.
/// Put a +1/+1 counter on it." Crew 1.
#[test]
fn voyager_glidecar_taps_three_others_to_become_a_flying_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VOYAGER_GLIDECAR,
                BEAR_CUB,
                BEAR_CUB,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let glidecar = s.find_on_battlefield(P0, &VOYAGER_GLIDECAR).unwrap();
    let cubs = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, glidecar, "Tap three other");
    assert!(
        activate(
            &s,
            P0,
            glidecar,
            i,
            vec![],
            tap_payment(&[cubs[0], cubs[1]])
        )
        .is_err(),
        "three are needed"
    );
    assert!(
        activate(
            &s,
            P0,
            glidecar,
            i,
            vec![],
            tap_payment(&[cubs[0], cubs[1], glidecar])
        )
        .is_err(),
        "other creatures"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            glidecar,
            i,
            vec![],
            tap_payment(&[cubs[0], cubs[1], bears[0]]),
        )
        .unwrap(),
    );
    assert!(s.is_creature(glidecar));
    assert!(s.has_keyword(glidecar, Keyword::Flying));
    assert_eq!(plus_counters(&s, glidecar), 1);
    assert_eq!(
        (s.power(glidecar), s.toughness(glidecar)),
        (Some(3), Some(4))
    );
    // Until end of turn: it is a plain Vehicle again afterwards.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.number > 1);
    assert!(!s.is_creature(glidecar));
    assert!(!s.has_keyword(glidecar, Keyword::Flying));
    assert_eq!(plus_counters(&s, glidecar), 1);
}

#[test]
fn voyager_glidecar_crews_one() {
    let s = Scenario::new()
        .battlefield(P0, &[VOYAGER_GLIDECAR, BEAR_CUB])
        .build();
    let glidecar = s.find_on_battlefield(P0, &VOYAGER_GLIDECAR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, glidecar, "Crew");
    let s = resolve_top(&activate(&s, P0, glidecar, i, vec![], tap_payment(&[cub])).unwrap());
    assert!(s.is_creature(glidecar));
    assert_eq!(
        (s.power(glidecar), s.toughness(glidecar)),
        (Some(2), Some(3))
    );
}

/// Voyager Quickwelder: "Artifact spells you cast cost {1} less to cast."
#[test]
fn voyager_quickwelder_discounts_your_artifact_spells_only() {
    let build = |mana: u32, with: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[SPOTCYCLE_SCOUTER, GALLANT_STRIKE])
            .mana(P0, ManaType::White, mana);
        if with {
            sc = sc.battlefield(P0, &[VOYAGER_QUICKWELDER]);
        }
        sc.build()
    };
    let scouter = |s: &GameState| try_cast(s, P0, &SPOTCYCLE_SCOUTER, vec![], Payment::from_pool());
    assert!(scouter(&build(1, false)).is_err(), "{{1}}{{W}} without it");
    assert!(scouter(&build(1, true)).is_ok(), "{{W}} with it");
    let s = build(1, true);
    let quickwelder = s.find_on_battlefield(P0, &VOYAGER_QUICKWELDER).unwrap();
    assert_eq!(
        (s.power(quickwelder), s.toughness(quickwelder)),
        (Some(2), Some(4))
    );
    // A spell that isn't an artifact costs full price.
    let wurm_s = Scenario::new()
        .hand(P0, &[GALLANT_STRIKE])
        .battlefield(P0, &[VOYAGER_QUICKWELDER])
        .battlefield(P1, &[SIEGE_WURM])
        .mana(P0, ManaType::White, 1)
        .build();
    let wurm = wurm_s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    assert!(
        try_cast(
            &wurm_s,
            P0,
            &GALLANT_STRIKE,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Saddles `mount` with `saddlers`, advances to the declare attackers step
/// and attacks with the Mount alone.
fn attack_saddled(s: &GameState, mount: ObjectId, saddlers: &[ObjectId]) -> GameState {
    let s = crew_or_saddle(s, mount, "Saddle", saddlers);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[mount], P1)
}

/// Alacrian Armory: "Creatures you control get +0/+1 and have vigilance."
#[test]
fn alacrian_armory_buffs_only_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ALACRIAN_ARMORY, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(1), Some(1)));
    assert!(!s.has_keyword(elves, Keyword::Vigilance));
}

/// Alacrian Armory: "At the beginning of combat on your turn, choose up to
/// one target Mount or Vehicle you control. Until end of turn, that
/// permanent becomes saddled if it's a Mount and becomes an artifact
/// creature if it's a Vehicle." Both branches, an opponent's Mount and a
/// plain creature are refused, and it's up to one.
#[test]
fn alacrian_armory_saddles_a_mount_and_animates_a_vehicle() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ALACRIAN_ARMORY,
                BRIGHTFIELD_MUSTANG,
                GREAT_GILDED_BOAT,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[BRIGHTFIELD_MUSTANG])
        .build();
    let mustang = s.find_on_battlefield(P0, &BRIGHTFIELD_MUSTANG).unwrap();
    let theirs = s.find_on_battlefield(P1, &BRIGHTFIELD_MUSTANG).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let t = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(trigger_target_refused(&t, theirs), "an opponent's Mount");
    assert!(
        trigger_target_refused(&t, bear),
        "neither Mount nor Vehicle"
    );

    let m = settle(&choose_targets(&t, P0, vec![Target::Object(mustang)]));
    assert!(m.object(mustang).unwrap().saddled);
    assert!(!m.object(theirs).unwrap().saddled);
    assert!(!m.is_creature(boat));

    let v = settle(&choose_targets(&t, P0, vec![Target::Object(boat)]));
    assert!(v.is_creature(boat));
    assert!(!v.object(mustang).unwrap().saddled);

    let none = settle(&choose_targets(&t, P0, vec![Target::Unchosen]));
    assert!(!none.object(mustang).unwrap().saddled);
    assert!(!none.is_creature(boat));
}

/// Brightfield Glider: "Whenever this creature attacks while saddled, it
/// gets +1/+2 and gains flying until end of turn. Saddle 3."
#[test]
fn brightfield_glider_grows_and_flies_when_it_attacks_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHTFIELD_GLIDER, SERRA_ANGEL, BEAR_CUB])
        .build();
    let glider = s.find_on_battlefield(P0, &BRIGHTFIELD_GLIDER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(glider, Keyword::Vigilance));
    // Saddle 3: a power-2 creature isn't enough.
    let i = ability_index(&s, glider, "Saddle");
    assert!(activate(&s, P0, glider, i, vec![], tap_payment(&[bear])).is_err());
    let s = resolve_top(&attack_saddled(&s, glider, &[angel]));
    assert_eq!((s.power(glider), s.toughness(glider)), (Some(2), Some(3)));
    assert!(s.has_keyword(glider, Keyword::Flying));

    // Unsaddled: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHTFIELD_GLIDER])
        .build();
    let glider = s.find_on_battlefield(P0, &BRIGHTFIELD_GLIDER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[glider], P1);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(glider), Some(1));
}

/// Bulwark Ox: "Whenever this creature attacks while saddled, put a +1/+1
/// counter on target creature. Saddle 1."
#[test]
fn bulwark_ox_puts_a_counter_when_it_attacks_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[BULWARK_OX, LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let ox = s.find_on_battlefield(P0, &BULWARK_OX).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_saddled(&s, ox, &[elves]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Bulwark Ox: "Sacrifice this creature: Creatures you control with
/// counters on them gain hexproof and indestructible until end of turn."
#[test]
fn bulwark_ox_sacrifice_protects_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BULWARK_OX, LLANOWAR_ELVES, BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .counters(P0, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ox = s.find_on_battlefield(P0, &BULWARK_OX).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let i = ability_index(&s, ox, "Sacrifice this creature");
    let s = settle(&activate(&s, P0, ox, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BULWARK_OX).is_none());
    assert!(s.has_keyword(elves, Keyword::Hexproof));
    assert!(s.has_keyword(elves, Keyword::Indestructible));
    assert!(!s.has_keyword(bear, Keyword::Hexproof));
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
    assert!(!s.has_keyword(wurm, Keyword::Hexproof));
}

/// The cards the pending library search or card choice offers.
fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Gloryheath Lynx: "Lifelink. Whenever this creature attacks while
/// saddled, search your library for a basic Plains card, reveal it, put it
/// into your hand, then shuffle. Saddle 2."
#[test]
fn gloryheath_lynx_fetches_a_plains_when_it_attacks_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORYHEATH_LYNX, BEAR_CUB])
        .library(P0, &[FOREST, PLAINS, BEAR_CUB])
        .build();
    let lynx = s.find_on_battlefield(P0, &GLORYHEATH_LYNX).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(lynx, Keyword::Lifelink));
    let s = resolve_top(&attack_saddled(&s, lynx, &[bear]));
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    assert_eq!(card_candidates(&s), vec![plains], "only the basic Plains");
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Guardian Sunmare: "Ward {2}. Whenever this creature attacks while
/// saddled, search your library for a nonland permanent card with mana
/// value 3 or less, put it onto the battlefield, then shuffle. Saddle 4."
#[test]
fn guardian_sunmare_puts_a_cheap_permanent_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_SUNMARE, SERRA_ANGEL])
        .library(P0, &[SERRA_ANGEL, PLAINS, BEAR_CUB, LIGHTNING_BOLT])
        .build();
    let sunmare = s.find_on_battlefield(P0, &GUARDIAN_SUNMARE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&attack_saddled(&s, sunmare, &[angel]));
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert_eq!(
        card_candidates(&s),
        vec![bear],
        "not the land, the instant or the mana value 5 creature"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Roadside Assistance: "Enchant creature or Vehicle. When this Aura
/// enters, create a 1/1 colorless Pilot creature token with 'This token
/// saddles Mounts and crews Vehicles as though its power were 2 greater.'
/// Enchanted permanent gets +1/+1 and has lifelink."
#[test]
fn roadside_assistance_enchants_a_creature_or_vehicle_and_makes_a_pilot() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ROADSIDE_ASSISTANCE])
            .battlefield(P0, &[BEAR_CUB, GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = build();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ROADSIDE_ASSISTANCE,
            vec![Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact that is neither creature nor Vehicle"
    );
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ROADSIDE_ASSISTANCE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    let pilot = s.find_on_battlefield_named(P0, "Pilot Token").unwrap();
    assert_eq!((s.power(pilot), s.toughness(pilot)), (Some(1), Some(1)));

    // A Vehicle: it enchants it, and the Pilot comes too.
    let s = build();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ROADSIDE_ASSISTANCE,
        vec![Target::Object(boat)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Pilot Token").is_some());
    assert!(s.has_keyword(boat, Keyword::Lifelink));
}

/// Unswerving Sloth: "Whenever this creature attacks while saddled, it
/// gains indestructible until end of turn. Untap all creatures you
/// control. Saddle 4."
#[test]
fn unswerving_sloth_gains_indestructible_and_untaps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[UNSWERVING_SLOTH, SERRA_ANGEL])
        .battlefield(P1, &[SIEGE_WURM])
        .build();
    let sloth = s.find_on_battlefield(P0, &UNSWERVING_SLOTH).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = attack_saddled(&s, sloth, &[angel]);
    assert!(s.object(angel).unwrap().tapped);
    assert!(s.object(sloth).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.has_keyword(sloth, Keyword::Indestructible));
    assert!(!s.object(angel).unwrap().tapped);
    assert!(!s.object(sloth).unwrap().tapped, "it's untapped too");
    assert!(!s.has_keyword(wurm, Keyword::Indestructible));
}

/// Valor's Flagship: "Flying, first strike, lifelink. Crew 3. Cycling
/// {X}{2}{W}. When you cycle this card, create X Pilot tokens."
#[test]
fn valors_flagship_cycles_for_x_pilots() {
    let s = Scenario::new()
        .hand(P0, &[VALORS_FLAGSHIP])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 5)
        .build();
    let flagship = s.find_in_hand(P0, &VALORS_FLAGSHIP).unwrap();
    let i = ability_index(&s, flagship, "Cycling");
    let s = activate_x(&s, P0, flagship, i, vec![], Payment::from_pool(), 2).unwrap();
    let s = settle(&s);
    let pilots = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Pilot Token")
        .count();
    assert_eq!(pilots, 2, "X = 2");
    assert!(s.find_in_graveyard(P0, &VALORS_FLAGSHIP).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");

    // X = 0 makes none.
    let s = Scenario::new()
        .hand(P0, &[VALORS_FLAGSHIP])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let flagship = s.find_in_hand(P0, &VALORS_FLAGSHIP).unwrap();
    let i = ability_index(&s, flagship, "Cycling");
    let s = settle(&activate_x(&s, P0, flagship, i, vec![], Payment::from_pool(), 0).unwrap());
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 0);
}

#[test]
fn valors_flagship_is_a_7_7_flying_first_strike_lifelink_vehicle() {
    let s = Scenario::new().battlefield(P0, &[VALORS_FLAGSHIP]).build();
    let flagship = s.find_on_battlefield(P0, &VALORS_FLAGSHIP).unwrap();
    let c = s.characteristics(flagship).unwrap();
    assert_eq!((c.power, c.toughness), (Some(7), Some(7)));
    for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink] {
        assert!(s.has_keyword(flagship, k));
    }
}
