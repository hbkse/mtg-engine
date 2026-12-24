//! Behaviour tests for the colorless Aetherdrift (DFT) cards and lands: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

/// The indices of `source`'s mana abilities, in order.
fn mana_abilities(s: &GameState, source: ObjectId) -> Vec<usize> {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// Taps `crew` to pay a crew cost.
fn crew_payment(crew: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(crew.to_vec())],
        ..Payment::from_pool()
    }
}

fn treasures(s: &GameState, p: PlayerId) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            let o = s.object(**id).unwrap();
            o.controller == p && s.characteristics(**id).unwrap().name == "Treasure Token"
        })
        .count()
}

// ----- Aetherjacket -----------------------------------------------------------

/// Aetherjacket: "{2}, {T}, Sacrifice this creature: Destroy another target
/// artifact. Activate only as a sorcery." It can't target itself or a
/// nonartifact.
#[test]
fn aetherjacket_sacrifices_to_destroy_another_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[AETHERJACKET, BEAR_CUB])
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let jacket = bf(&s, P0, &AETHERJACKET);
    let bear = bf(&s, P0, &BEAR_CUB);
    let sphere = bf(&s, P1, &CHROMATIC_SPHERE);
    assert!(s.has_keyword(jacket, Keyword::Flying));
    assert!(s.has_keyword(jacket, Keyword::Vigilance));
    let i = ability_index(&s, jacket, "Destroy another target artifact");
    for refused in [jacket, bear] {
        assert!(
            activate(
                &s,
                P0,
                jacket,
                i,
                vec![Target::Object(refused)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = activate(
        &s,
        P0,
        jacket,
        i,
        vec![Target::Object(sphere)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, &AETHERJACKET).is_some(),
        "sacrificed"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &CHROMATIC_SPHERE).is_some());
}

/// Aetherjacket's ability is sorcery speed.
#[test]
fn aetherjacket_ability_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[AETHERJACKET])
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let jacket = bf(&s, P0, &AETHERJACKET);
    let sphere = bf(&s, P1, &CHROMATIC_SPHERE);
    let i = ability_index(&s, jacket, "Destroy another target artifact");
    assert!(
        activate(
            &s,
            P0,
            jacket,
            i,
            vec![Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Camera Launcher --------------------------------------------------------

/// Camera Launcher: "Exhaust — {3}: Put a +1/+1 counter on this creature.
/// Create a 1/1 colorless Thopter artifact creature token with flying."
#[test]
fn camera_launcher_exhausts_for_a_counter_and_a_thopter() {
    let s = Scenario::new()
        .battlefield(P0, &[CAMERA_LAUNCHER])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let launcher = bf(&s, P0, &CAMERA_LAUNCHER);
    let i = ability_index(&s, launcher, "Exhaust");
    let s = resolve_top(&activate(&s, P0, launcher, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, launcher), 1);
    assert_eq!(s.power(launcher), Some(3));
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    assert_eq!(s.power(thopter), Some(1));
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert!(
        activate(&s, P0, launcher, i, vec![], Payment::from_pool()).is_err(),
        "once only"
    );
}

// ----- Lifecraft Engine -------------------------------------------------------

/// Lifecraft Engine: "As this Vehicle enters, choose a creature type. Vehicle
/// creatures you control are the chosen creature type in addition to their
/// other types. Each creature you control of the chosen type other than this
/// Vehicle gets +1/+1." Crew 3.
#[test]
fn lifecraft_engine_pumps_the_chosen_type_and_is_it_when_crewed() {
    let s = Scenario::new()
        .hand(P0, &[LIFECRAFT_ENGINE])
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIFECRAFT_ENGINE,
        vec![],
        Payment::from_pool(),
    ));
    let engine = enter_choice_for(&s, &LIFECRAFT_ENGINE);
    let s = name(&s, P0, "Bear");
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    for b in &bears {
        assert_eq!(s.power(*b), Some(3), "your Bears get +1/+1");
    }
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert_eq!(s.power(theirs), Some(2), "only creatures you control");
    assert!(
        !s.characteristics(engine).unwrap().has_subtype("Bear"),
        "not a creature yet"
    );

    // Crewed (power 3 from one pumped Bear), it is a Vehicle creature: a
    // Bear, but it doesn't pump itself.
    let i = ability_index(&s, engine, "Crew");
    let s = resolve_top(&activate(&s, P0, engine, i, vec![], crew_payment(&bears[..1])).unwrap());
    assert!(s.characteristics(engine).unwrap().is_creature());
    assert!(s.characteristics(engine).unwrap().has_subtype("Bear"));
    assert_eq!(s.power(engine), Some(4), "not pumped by itself");
    assert_eq!(s.power(bears[1]), Some(3));
}

// ----- Marketback Walker ------------------------------------------------------

/// Marketback Walker: "This creature enters with X +1/+1 counters on it.
/// {4}: Put a +1/+1 counter on this creature."
#[test]
fn marketback_walker_enters_with_x_counters_and_grows() {
    let s = Scenario::new()
        .hand(P0, &[MARKETBACK_WALKER])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MARKETBACK_WALKER,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let walker = bf(&s, P0, &MARKETBACK_WALKER);
    assert_eq!(counters(&s, walker), 2);
    assert_eq!(s.power(walker), Some(2));
    let i = ability_index(&s, walker, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, walker, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, walker), 3);
}

/// Marketback Walker: "When this creature dies, draw a card for each +1/+1
/// counter on it."
#[test]
fn marketback_walker_draws_for_each_counter_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MARKETBACK_WALKER])
        .counters(P0, &MARKETBACK_WALKER, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let walker = bf(&s, P0, &MARKETBACK_WALKER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(walker)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &MARKETBACK_WALKER).is_some());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.player(P0).hand.len(), 3, "three counters, three cards");
}

// ----- Marshals' Pathcruiser --------------------------------------------------

/// Marshals' Pathcruiser: "When this Vehicle enters, search your library for
/// a basic land card, reveal it, put it into your hand, then shuffle."
#[test]
fn marshals_pathcruiser_fetches_a_basic_land_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[MARSHALS_PATHCRUISER])
        .library(P0, &[LIGHTNING_BOLT, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MARSHALS_PATHCRUISER,
        vec![],
        Payment::from_pool(),
    )));
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some(), "only one land");
    assert!(find_in_library(&s, P0, &LIGHTNING_BOLT).is_some());
}

/// Marshals' Pathcruiser: "Exhaust — {W}{U}{B}{R}{G}: This Vehicle becomes an
/// artifact creature. Put two +1/+1 counters on it." Crew 5.
#[test]
fn marshals_pathcruiser_exhausts_into_a_creature_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[MARSHALS_PATHCRUISER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cruiser = bf(&s, P0, &MARSHALS_PATHCRUISER);
    assert!(!s.characteristics(cruiser).unwrap().is_creature());
    let i = ability_index(&s, cruiser, "Exhaust");
    let s = resolve_top(&activate(&s, P0, cruiser, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.characteristics(cruiser).unwrap().is_creature());
    assert_eq!(counters(&s, cruiser), 2);
    assert_eq!((s.power(cruiser), s.toughness(cruiser)), (Some(8), Some(7)));
    assert!(
        activate(&s, P0, cruiser, i, vec![], Payment::from_pool()).is_err(),
        "once only"
    );
}

// ----- Monument to Endurance --------------------------------------------------

/// Monument to Endurance: "Whenever you discard a card, choose one that
/// hasn't been chosen this turn — Draw a card; Create a Treasure token; Each
/// opponent loses 3 life."
#[test]
fn monument_to_endurance_chooses_a_new_mode_each_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[MONUMENT_TO_ENDURANCE])
        .permanent(P0, discarder())
        .hand(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let hand = s.player(P0).hand.clone();
    let available = |s: &GameState| match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected a mode choice, got {other:?}"),
    };
    let discarder_id = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let start_discard = |s: &GameState, card: ObjectId| {
        activate(
            s,
            P0,
            discarder_id,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(card)],
                ..Payment::default()
            },
        )
        .unwrap()
    };
    let t = start_discard(&s, hand[0]);
    assert_eq!(available(&t), vec![0, 1, 2]);
    let s = resolve_top(&resolve_top(&option(&t, P0, 0)));
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");

    let t = start_discard(&s, hand[1]);
    assert_eq!(available(&t), vec![1, 2], "draw was chosen");
    let s = resolve_top(&resolve_top(&option(&t, P0, 1)));
    assert_eq!(treasures(&s, P0), 1);

    let t = start_discard(&s, hand[2]);
    assert_eq!(available(&t), vec![2]);
    let s = resolve_top(&resolve_top(&option(&t, P0, 2)));
    assert_eq!(s.player(P1).life, 17);
}

// ----- Pit Automaton ---------------------------------------------------------

/// Pit Automaton: "{2}, {T}: When you next activate an exhaust ability that
/// isn't a mana ability this turn, copy it." An exhaust mana ability
/// (Loot's) doesn't use it up; the Boostbuggy's exhaust ability is copied.
#[test]
fn pit_automaton_copies_the_next_exhaust_ability_that_isnt_a_mana_ability() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[PIT_AUTOMATON, LOOT_THE_PATHFINDER, ROCKETEER_BOOSTBUGGY],
        )
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let pit = s.find_on_battlefield(P0, &PIT_AUTOMATON).unwrap();
    let loot = s.find_on_battlefield(P0, &LOOT_THE_PATHFINDER).unwrap();
    let buggy = s.find_on_battlefield(P0, &ROCKETEER_BOOSTBUGGY).unwrap();
    let i = ability_index(&s, pit, "When you next activate");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pit,
            i,
            vec![],
            Payment::from_pool().with_pool(vec![0, 1]),
        )
        .unwrap(),
    );
    let mana = s
        .abilities_of(loot)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, loot, mana)
            .mana_choice(ManaType::Red)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.stack.is_empty(), "not for a mana ability");
    let i = ability_index(&s, buggy, "Exhaust");
    let s = activate(&s, P0, buggy, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the delayed trigger above the ability");
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(
        s.object(buggy)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2,
        "the copy resolved too"
    );
}

// ----- Radiant Lotus ---------------------------------------------------------

/// Radiant Lotus: "{T}, Sacrifice one or more artifacts: Choose a color.
/// Target player adds three mana of the chosen color for each artifact
/// sacrificed this way." It may sacrifice itself; it uses the stack.
#[test]
fn radiant_lotus_adds_three_mana_per_artifact_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[RADIANT_LOTUS, ROCKETEER_BOOSTBUGGY, BEAR_CUB])
        .build();
    let lotus = s.find_on_battlefield(P0, &RADIANT_LOTUS).unwrap();
    let buggy = s.find_on_battlefield(P0, &ROCKETEER_BOOSTBUGGY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sacrificing = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    let me = vec![Target::Player(P0)];
    assert!(activate(&s, P0, lotus, 0, me.clone(), sacrificing(&[])).is_err());
    assert!(activate(&s, P0, lotus, 0, me.clone(), sacrificing(&[bear])).is_err());
    let s = activate(&s, P0, lotus, 0, me, sacrificing(&[lotus, buggy])).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 4);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 6);
    assert!(s.find_in_graveyard(P0, &RADIANT_LOTUS).is_some());
    assert!(s.find_in_graveyard(P0, &ROCKETEER_BOOSTBUGGY).is_some());
}

// ----- Racers' Scoreboard -----------------------------------------------------

/// Racers' Scoreboard: "Start your engines! When this artifact enters, draw
/// two cards, then discard a card."
#[test]
fn racers_scoreboard_starts_engines_and_loots_twice_over() {
    let s = Scenario::new()
        .hand(P0, &[RACERS_SCOREBOARD])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RACERS_SCOREBOARD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Racers' Scoreboard: "Max speed — Spells you cast cost {1} less to cast."
/// Only at max speed, and only for its controller's spells.
#[test]
fn racers_scoreboard_reduces_your_spell_costs_at_max_speed() {
    let position = |speed: u32, active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[RACERS_SCOREBOARD])
            .hand(active, &[BEAR_CUB])
            .mana(active, ManaType::Green, 1)
            .speed(P0, speed)
            .build()
    };
    // Bear Cub costs {1}{G}.
    assert!(
        try_cast(
            &position(3, P0),
            P0,
            &BEAR_CUB,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "no max speed"
    );
    assert!(
        try_cast(
            &position(4, P0),
            P0,
            &BEAR_CUB,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
    assert!(
        try_cast(
            &position(4, P1),
            P1,
            &BEAR_CUB,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's spell"
    );
}

// ----- Rover Blades -----------------------------------------------------------

/// Rover Blades: "Double strike. Equipped creature has double strike. Equip
/// {4}."
#[test]
fn rover_blades_equips_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[ROVER_BLADES, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let blades = bf(&s, P0, &ROVER_BLADES);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(blades, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
    let i = ability_index(&s, blades, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            blades,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(blades).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

/// Rover Blades: crew 2 makes it a creature; as a creature it can't stay
/// attached (rule 301.5c).
#[test]
fn rover_blades_crewed_unattaches() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &ROVER_BLADES, P0, &BEAR_CUB)
        .build();
    let blades = bf(&s, P0, &ROVER_BLADES);
    let bear = bf(&s, P0, &BEAR_CUB);
    let grizzly = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.object(blades).unwrap().attached_to, Some(bear));
    let i = ability_index(&s, blades, "Crew");
    let s = resolve_top(&activate(&s, P0, blades, i, vec![], crew_payment(&[grizzly])).unwrap());
    // Let state-based actions run.
    let s = act(&s, GameAction::pass(s.priority.unwrap()));
    assert!(s.characteristics(blades).unwrap().is_creature());
    assert_eq!(s.object(blades).unwrap().attached_to, None);
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
}

// ----- Scrap Compactor --------------------------------------------------------

/// Scrap Compactor: "{3}, {T}, Sacrifice this artifact: It deals 3 damage to
/// target creature."
#[test]
fn scrap_compactor_deals_three_damage_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAP_COMPACTOR, CHROMATIC_SPHERE])
        .battlefield(P1, &[GRIZZLY_BEARS, GREAT_GILDED_BOAT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let compactor = bf(&s, P0, &SCRAP_COMPACTOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let boat = bf(&s, P1, &GREAT_GILDED_BOAT);
    let i = ability_index(&s, compactor, "deals 3 damage");
    assert!(
        activate(
            &s,
            P0,
            compactor,
            i,
            vec![Target::Object(boat)],
            Payment::from_pool()
        )
        .is_err(),
        "a noncreature Vehicle"
    );
    let s = activate(
        &s,
        P0,
        compactor,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &SCRAP_COMPACTOR).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Scrap Compactor: "{6}, {T}, Sacrifice this artifact: Destroy target
/// creature or Vehicle."
#[test]
fn scrap_compactor_destroys_a_creature_or_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAP_COMPACTOR])
        .battlefield(P1, &[GRIZZLY_BEARS, GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let compactor = bf(&s, P0, &SCRAP_COMPACTOR);
    let sphere = bf(&s, P1, &CHROMATIC_SPHERE);
    let boat = bf(&s, P1, &GREAT_GILDED_BOAT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, compactor, "Destroy target creature or Vehicle");
    assert!(
        activate(
            &s,
            P0,
            compactor,
            i,
            vec![Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err(),
        "a plain artifact"
    );
    for target in [boat, bears] {
        let t = resolve_top(
            &activate(
                &s,
                P0,
                compactor,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(t.object(target).is_none() || !t.battlefield.contains(&target));
        assert!(t.find_in_graveyard(P0, &SCRAP_COMPACTOR).is_some());
    }
}

// ----- Skybox Ferry -----------------------------------------------------------

/// Skybox Ferry: "Flying. Crew 2. Cycling {2}."
#[test]
fn skybox_ferry_crews_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYBOX_FERRY, GRIZZLY_BEARS])
        .build();
    let ferry = bf(&s, P0, &SKYBOX_FERRY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, ferry, "Crew");
    let s = resolve_top(&activate(&s, P0, ferry, i, vec![], crew_payment(&[bears])).unwrap());
    assert!(s.characteristics(ferry).unwrap().is_creature());
    assert!(s.has_keyword(ferry, Keyword::Flying));
    assert_eq!((s.power(ferry), s.toughness(ferry)), (Some(4), Some(4)));

    let s = Scenario::new()
        .hand(P0, &[SKYBOX_FERRY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ferry = s.find_in_hand(P0, &SKYBOX_FERRY).unwrap();
    let i = ability_index(&s, ferry, "cycling");
    let s = resolve_top(&activate(&s, P0, ferry, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &SKYBOX_FERRY).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Starting Column --------------------------------------------------------

/// Starting Column: "Start your engines! {T}: Add one mana of any color."
#[test]
fn starting_column_starts_engines_and_taps_for_any_color() {
    let s = Scenario::new()
        .hand(P0, &[STARTING_COLUMN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STARTING_COLUMN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    let column = bf(&s, P0, &STARTING_COLUMN);
    let mana_ability = mana_abilities(&s, column)[0];
    // An artifact that isn't a creature can tap the turn it enters.
    let s = activate_for_mana(
        &s,
        P0,
        column,
        mana_ability,
        Payment::default(),
        ManaType::Red,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Starting Column: "Max speed — {T}, Sacrifice this artifact: Draw two
/// cards, then discard a card." Only at max speed.
#[test]
fn starting_column_loots_when_sacrificed_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[STARTING_COLUMN])
            .library(P0, &[FOREST, MOUNTAIN])
            .speed(P0, speed)
            .build()
    };
    let s = position(3);
    let column = bf(&s, P0, &STARTING_COLUMN);
    let i = ability_index(&s, column, "Max speed");
    assert!(activate(&s, P0, column, i, vec![], Payment::default()).is_err());

    let s = position(4);
    let column = bf(&s, P0, &STARTING_COLUMN);
    let s = activate(&s, P0, column, i, vec![], Payment::default()).unwrap();
    assert!(s.find_in_graveyard(P0, &STARTING_COLUMN).is_some());
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Ticket Tortoise --------------------------------------------------------

/// Ticket Tortoise: "Defender. When this creature enters, if an opponent
/// controls more lands than you, you create a Treasure token."
#[test]
fn ticket_tortoise_makes_a_treasure_only_behind_on_lands() {
    let cast_with = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[TICKET_TORTOISE])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TICKET_TORTOISE,
            vec![],
            Payment::from_pool(),
        ));
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    let s = cast_with(&[FOREST], &[FOREST, FOREST]);
    assert_eq!(treasures(&s, P0), 1);
    assert!(s.has_keyword(bf(&s, P0, &TICKET_TORTOISE), Keyword::Defender));
    assert_eq!(treasures(&cast_with(&[FOREST], &[FOREST]), P0), 0, "equal");
    assert_eq!(
        treasures(&cast_with(&[FOREST, FOREST], &[FOREST]), P0),
        0,
        "you have more"
    );
}

// ----- Walking Sarcophagus ----------------------------------------------------

/// Walking Sarcophagus: "Start your engines! Max speed — This creature gets
/// +1/+2."
#[test]
fn walking_sarcophagus_grows_at_max_speed() {
    let s = Scenario::new()
        .hand(P0, &[WALKING_SARCOPHAGUS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WALKING_SARCOPHAGUS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    let sarcophagus = bf(&s, P0, &WALKING_SARCOPHAGUS);
    assert_eq!(
        (s.power(sarcophagus), s.toughness(sarcophagus)),
        (Some(2), Some(1))
    );
    for (speed, stats) in [(3, (2, 1)), (4, (3, 3))] {
        let s = Scenario::new()
            .battlefield(P0, &[WALKING_SARCOPHAGUS])
            .speed(P0, speed)
            .build();
        let id = bf(&s, P0, &WALKING_SARCOPHAGUS);
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(stats.0), Some(stats.1)),
            "speed {speed}"
        );
    }
}

// ----- Wreck Remover ----------------------------------------------------------

/// Wreck Remover: "Whenever this creature enters or attacks, exile up to one
/// target card from a graveyard. You gain 1 life."
#[test]
fn wreck_remover_exiles_a_graveyard_card_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[WRECK_REMOVER])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &WRECK_REMOVER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).life, 21);
}

/// Wreck Remover with no graveyard card: "up to one", so you still gain life.
#[test]
fn wreck_remover_gains_life_even_with_nothing_to_exile() {
    let s = Scenario::new()
        .hand(P0, &[WRECK_REMOVER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRECK_REMOVER, vec![], Payment::from_pool()));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.player(P0).life, 21);
}

/// Wreck Remover: the same trigger when it attacks; "Cycling {2}".
#[test]
fn wreck_remover_triggers_on_attack_and_cycles() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WRECK_REMOVER])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let remover = bf(&s, P0, &WRECK_REMOVER);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = attack(&s, P0, &[remover], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.player(P0).life, 21);

    let s = Scenario::new()
        .hand(P0, &[WRECK_REMOVER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let remover = s.find_in_hand(P0, &WRECK_REMOVER).unwrap();
    let i = ability_index(&s, remover, "cycling");
    let s = resolve_top(&activate(&s, P0, remover, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- The Aetherspark --------------------------------------------------------

/// The Aetherspark: "+1: Attach The Aetherspark to up to one target creature
/// you control. Put a +1/+1 counter on that creature."
#[test]
fn the_aetherspark_attaches_and_grows_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_AETHERSPARK, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let spark = bf(&s, P0, &THE_AETHERSPARK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, spark, "+1: Attach");
    assert!(
        activate(
            &s,
            P0,
            spark,
            i,
            vec![Target::Object(theirs)],
            Payment::default()
        )
        .is_err(),
        "only your creatures"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spark,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(spark).unwrap().attached_to, Some(bear));
    assert_eq!(counters(&s, bear), 1);
    assert_eq!(s.object(spark).unwrap().counter(&CounterKind::Loyalty), 5);
}

/// The Aetherspark: "−5: Draw two cards." "−10: Add ten mana of any one
/// color."
#[test]
fn the_aetherspark_draws_and_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_AETHERSPARK])
        .counters(P0, &THE_AETHERSPARK, CounterKind::Loyalty, 6)
        .library(P0, &[FOREST, FOREST])
        .build();
    let spark = bf(&s, P0, &THE_AETHERSPARK);
    let i = ability_index(&s, spark, "−5");
    let t = resolve_top(&activate(&s, P0, spark, i, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).hand.len(), 2);
    assert_eq!(t.object(spark).unwrap().counter(&CounterKind::Loyalty), 5);

    let j = ability_index(&s, spark, "−10");
    let t = resolve_top(&activate(&s, P0, spark, j, vec![], Payment::default()).unwrap());
    // One color for all ten: the choice is among the five colors.
    let t = option(&t, P0, 3);
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 10);
    assert_eq!(t.player(P0).mana_pool.total(), 10);
    assert!(
        t.find_in_graveyard(P0, &THE_AETHERSPARK).is_some(),
        "0 loyalty"
    );
}

/// The Aetherspark can't be attacked while attached to a creature.
#[test]
fn the_aetherspark_cant_be_attacked_while_attached() {
    let position = |attached: bool| {
        let sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .active_player(P1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &[BEAR_CUB]);
        let sc = if attached {
            sc.attached(P0, &THE_AETHERSPARK, P0, &BEAR_CUB)
        } else {
            sc.battlefield(P0, &[THE_AETHERSPARK])
        };
        sc.build()
    };
    for attached in [false, true] {
        let s = position(attached);
        let spark = bf(&s, P0, &THE_AETHERSPARK);
        let grizzly = bf(&s, P1, &GRIZZLY_BEARS);
        let r = apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: grizzly,
                    target: AttackTarget::Planeswalker(spark),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), !attached, "attached: {attached}");
    }
}

/// The Aetherspark: while attached, "Whenever equipped creature deals combat
/// damage during your turn, put that many loyalty counters on The
/// Aetherspark."
#[test]
fn the_aetherspark_gains_loyalty_from_combat_damage_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THE_AETHERSPARK, P0, &BEAR_CUB)
        .build();
    let spark = bf(&s, P0, &THE_AETHERSPARK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = hit_unblocked(&s, bear);
    let s = resolve_top(&s);
    assert_eq!(s.object(spark).unwrap().counter(&CounterKind::Loyalty), 6);
}

/// The Aetherspark: combat damage split among two blockers is one event
/// for the equipped creature (rules 510.2, 603.2c): it triggers once, with
/// the total.
#[test]
fn the_aetherspark_triggers_once_on_combat_damage_split_among_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .attached(P0, &THE_AETHERSPARK, P0, &BEAR_CUB)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let spark = bf(&s, P0, &THE_AETHERSPARK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let grizzlies: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == P1)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            grizzlies
                .iter()
                .map(|g| BlockDeclaration {
                    blocker: *g,
                    attacker: bear,
                })
                .collect(),
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert!(grizzlies.iter().all(|g| s.object(*g).is_none()), "2 each");
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = resolve_top(&s);
    assert_eq!(s.object(spark).unwrap().counter(&CounterKind::Loyalty), 8);
}

/// Unattached, or on the opponent's turn, the equipped creature's damage
/// adds nothing.
#[test]
fn the_aetherspark_gains_nothing_on_the_opponents_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THE_AETHERSPARK, P0, &BEAR_CUB)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let spark = bf(&s, P0, &THE_AETHERSPARK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let grizzly = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[grizzly], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, bear, grizzly);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
    assert_eq!(s.object(spark).unwrap().counter(&CounterKind::Loyalty), 4);
}

// ----- Verges -----------------------------------------------------------------

/// Taps `verge`'s `n`th mana ability (0 or 1) and returns the pool total of
/// `color`, or `None` if it can't be activated.
fn verge_mana(s: &GameState, verge: ObjectId, n: usize, color: ManaType) -> Option<u32> {
    let i = mana_abilities(s, verge)[n];
    activate(s, P0, verge, i, vec![], Payment::default())
        .ok()
        .map(|s| s.player(P0).mana_pool.get(color))
}

/// A Verge: "{T}: Add {A}. {T}: Add {B}. Activate only if you control a [X]
/// or a [Y]."
fn check_verge(
    verge: OracleId,
    always: ManaType,
    conditional: ManaType,
    enablers: [OracleId; 2],
    other: OracleId,
) {
    let build = |extra: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(&verge))
            .battlefield(P0, extra)
            .build()
    };
    let s = build(&[]);
    let land = bf(&s, P0, &verge);
    assert_eq!(verge_mana(&s, land, 0, always), Some(1));
    assert_eq!(verge_mana(&s, land, 1, conditional), None, "no enabler");
    for enabler in enablers.iter().cloned() {
        let s = build(&[enabler]);
        let land = bf(&s, P0, &verge);
        assert_eq!(verge_mana(&s, land, 1, conditional), Some(1));
        assert_eq!(verge_mana(&s, land, 0, always), Some(1));
    }
    let s = build(&[other]);
    let land = bf(&s, P0, &verge);
    assert_eq!(verge_mana(&s, land, 1, conditional), None, "wrong land");
    // An opponent's land doesn't count.
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&verge))
        .battlefield(P1, &enablers)
        .build();
    let land = bf(&s, P0, &verge);
    assert_eq!(verge_mana(&s, land, 1, conditional), None, "you control");
}

#[test]
fn bleachbone_verge_needs_a_plains_or_swamp_for_white() {
    check_verge(
        BLEACHBONE_VERGE,
        ManaType::Black,
        ManaType::White,
        [PLAINS, SWAMP],
        FOREST,
    );
}

#[test]
fn riverpyre_verge_needs_an_island_or_mountain_for_blue() {
    check_verge(
        RIVERPYRE_VERGE,
        ManaType::Red,
        ManaType::Blue,
        [ISLAND, MOUNTAIN],
        FOREST,
    );
}

#[test]
fn sunbillow_verge_needs_a_mountain_or_plains_for_red() {
    check_verge(
        SUNBILLOW_VERGE,
        ManaType::White,
        ManaType::Red,
        [MOUNTAIN, PLAINS],
        FOREST,
    );
}

#[test]
fn wastewood_verge_needs_a_swamp_or_forest_for_black() {
    check_verge(
        WASTEWOOD_VERGE,
        ManaType::Green,
        ManaType::Black,
        [SWAMP, FOREST],
        PLAINS,
    );
}

#[test]
fn willowrush_verge_needs_a_forest_or_island_for_green() {
    check_verge(
        WILLOWRUSH_VERGE,
        ManaType::Blue,
        ManaType::Green,
        [FOREST, ISLAND],
        PLAINS,
    );
}

// ----- Night Market -----------------------------------------------------------

/// Night Market: "This land enters tapped. As it enters, choose a color.
/// {T}: Add one mana of the chosen color. Cycling {3}."
#[test]
fn night_market_taps_for_the_chosen_color_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[NIGHT_MARKET])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let s = play_land(&s, P0, &NIGHT_MARKET);
    let market = enter_choice_for(&s, &NIGHT_MARKET);
    let green = Color::ALL.iter().position(|c| *c == Color::Green).unwrap();
    let s = option(&s, P0, green);
    assert!(s.object(market).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let i = mana_abilities(&s, market)[0];
    let s = activate(&s, P0, market, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);

    let s = Scenario::new()
        .hand(P0, &[NIGHT_MARKET])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let market = s.find_in_hand(P0, &NIGHT_MARKET).unwrap();
    let i = ability_index(&s, market, "cycling");
    let s = resolve_top(&activate(&s, P0, market, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Raceways ---------------------------------------------------------------

/// Amonkhet Raceway: "Start your engines! {T}: Add {C}. Max speed — {T}:
/// Target creature gains haste until end of turn."
#[test]
fn amonkhet_raceway_starts_engines_and_grants_haste_at_max_speed() {
    let s = Scenario::new().hand(P0, &[AMONKHET_RACEWAY]).build();
    let s = play_land(&s, P0, &AMONKHET_RACEWAY);
    assert_eq!(s.player(P0).speed, Some(1));
    let raceway = bf(&s, P0, &AMONKHET_RACEWAY);
    let i = mana_abilities(&s, raceway)[0];
    let t = activate(&s, P0, raceway, i, vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 1);

    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[AMONKHET_RACEWAY, BEAR_CUB])
            .speed(P0, speed)
            .build()
    };
    let s = position(3);
    let raceway = bf(&s, P0, &AMONKHET_RACEWAY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let j = ability_index(&s, raceway, "Max speed");
    assert!(
        activate(
            &s,
            P0,
            raceway,
            j,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = position(4);
    let raceway = bf(&s, P0, &AMONKHET_RACEWAY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            raceway,
            j,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Haste));
}

/// Avishkar Raceway: "Max speed — {3}, {T}, Discard a card: Draw a card."
#[test]
fn avishkar_raceway_loots_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[AVISHKAR_RACEWAY])
            .hand(P0, &[BEAR_CUB])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 3)
            .speed(P0, speed)
            .build()
    };
    let payment = |s: &GameState| Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &BEAR_CUB).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = position(3);
    let raceway = bf(&s, P0, &AVISHKAR_RACEWAY);
    let i = ability_index(&s, raceway, "Max speed");
    assert!(activate(&s, P0, raceway, i, vec![], payment(&s)).is_err());
    let s = position(4);
    let raceway = bf(&s, P0, &AVISHKAR_RACEWAY);
    let s = resolve_top(&activate(&s, P0, raceway, i, vec![], payment(&s)).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Muraganda Raceway: "Max speed — {T}: Add {C}{C}."
#[test]
fn muraganda_raceway_adds_two_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[MURAGANDA_RACEWAY])
            .speed(P0, speed)
            .build()
    };
    let s = position(3);
    let raceway = bf(&s, P0, &MURAGANDA_RACEWAY);
    let abilities = mana_abilities(&s, raceway);
    assert_eq!(abilities.len(), 2);
    assert!(activate(&s, P0, raceway, abilities[1], vec![], Payment::default()).is_err());
    let t = activate(&s, P0, raceway, abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 1);

    let s = position(4);
    let raceway = bf(&s, P0, &MURAGANDA_RACEWAY);
    let t = activate(&s, P0, raceway, abilities[1], vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

// ----- Guidelight Matrix and the Roads ------------------------------------------

/// Guidelight Matrix: "When this artifact enters, draw a card."
#[test]
fn guidelight_matrix_draws_a_card_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[GUIDELIGHT_MATRIX])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GUIDELIGHT_MATRIX,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Guidelight Matrix: "{2}, {T}: Target Mount you control becomes saddled
/// until end of turn. Activate only as a sorcery."
#[test]
fn guidelight_matrix_saddles_a_mount_you_control_at_sorcery_speed() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[GUIDELIGHT_MATRIX, ALACRIAN_JAGUAR, GRIZZLY_BEARS])
            .battlefield(P1, &[ALACRIAN_JAGUAR])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = position();
    let matrix = bf(&s, P0, &GUIDELIGHT_MATRIX);
    let jaguar = bf(&s, P0, &ALACRIAN_JAGUAR);
    let theirs = bf(&s, P1, &ALACRIAN_JAGUAR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, matrix, "becomes saddled");
    for refused in [theirs, bears] {
        assert!(
            activate(
                &s,
                P0,
                matrix,
                i,
                vec![Target::Object(refused)],
                Payment::from_pool()
            )
            .is_err(),
            "only a Mount you control"
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            matrix,
            i,
            vec![Target::Object(jaguar)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(jaguar).unwrap().saddled);

    // Sorcery speed: not on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GUIDELIGHT_MATRIX, ALACRIAN_JAGUAR])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let matrix = bf(&s, P0, &GUIDELIGHT_MATRIX);
    let jaguar = bf(&s, P0, &ALACRIAN_JAGUAR);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            matrix,
            i,
            vec![Target::Object(jaguar)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Guidelight Matrix: "{2}, {T}: Target Vehicle you control becomes an
/// artifact creature until end of turn."
#[test]
fn guidelight_matrix_animates_a_vehicle_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[GUIDELIGHT_MATRIX, SKYBOX_FERRY, ALACRIAN_JAGUAR])
        .battlefield(P1, &[SKYBOX_FERRY])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let matrix = bf(&s, P0, &GUIDELIGHT_MATRIX);
    let ferry = bf(&s, P0, &SKYBOX_FERRY);
    let theirs = bf(&s, P1, &SKYBOX_FERRY);
    let jaguar = bf(&s, P0, &ALACRIAN_JAGUAR);
    let i = ability_index(&s, matrix, "becomes an artifact creature");
    for refused in [theirs, jaguar] {
        assert!(
            activate(
                &s,
                P0,
                matrix,
                i,
                vec![Target::Object(refused)],
                Payment::from_pool()
            )
            .is_err(),
            "only a Vehicle you control"
        );
    }
    assert!(!s.is_creature(ferry));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            matrix,
            i,
            vec![Target::Object(ferry)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.is_creature(ferry));
}

/// A Roads land: "This land enters tapped unless you control a Mount or
/// Vehicle. {T}: Add [colour]. {1}{colour}, {T}, Sacrifice this land: Create
/// a 1/1 colorless Pilot creature token ... Activate only as a sorcery."
fn check_roads(land: OracleId, color: ManaType) {
    // Enters untapped with a Mount (or a Vehicle), tapped without.
    for (others, tapped) in [
        (vec![ALACRIAN_JAGUAR], false),
        (vec![SKYBOX_FERRY], false),
        (vec![GRIZZLY_BEARS], true),
        (vec![], true),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .battlefield(P0, &others)
            .build();
        let s = play_land(&s, P0, &land);
        let id = bf(&s, P0, &land);
        assert_eq!(s.object(id).unwrap().tapped, tapped, "{others:?}");
    }
    // An opponent's Mount doesn't count.
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&land))
        .battlefield(P1, &[ALACRIAN_JAGUAR])
        .build();
    let s = play_land(&s, P0, &land);
    assert!(s.object(bf(&s, P0, &land)).unwrap().tapped);

    // {T}: Add the colour.
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    let id = bf(&s, P0, &land);
    let i = mana_abilities(&s, id)[0];
    let t = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(color), 1);

    // The Pilot: needs {1}{colour}, makes a Pilot, sacrifices the land.
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, std::slice::from_ref(&land))
            .mana(P0, color, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = position(P0);
    let id = bf(&s, P0, &land);
    let i = ability_index(&s, id, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &land).is_some());
    let pilot = s.find_on_battlefield_named(P0, "Pilot Token").unwrap();
    assert_eq!((s.power(pilot), s.toughness(pilot)), (Some(1), Some(1)));

    // Sorcery speed only.
    let s = position(P1);
    let id = bf(&s, P0, &land);
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn country_roads_taps_for_white_and_makes_a_pilot() {
    check_roads(COUNTRY_ROADS, ManaType::White);
}

#[test]
fn foul_roads_taps_for_black_and_makes_a_pilot() {
    check_roads(FOUL_ROADS, ManaType::Black);
}

#[test]
fn reef_roads_taps_for_blue_and_makes_a_pilot() {
    check_roads(REEF_ROADS, ManaType::Blue);
}

#[test]
fn rocky_roads_taps_for_red_and_makes_a_pilot() {
    check_roads(ROCKY_ROADS, ManaType::Red);
}

#[test]
fn wild_roads_taps_for_green_and_makes_a_pilot() {
    check_roads(WILD_ROADS, ManaType::Green);
}
