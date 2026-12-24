//! Behaviour tests for the red Aetherdrift (DFT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// +1/+1 counters on `id`.
fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a trigger's target choice, if the engine asks for one.
fn pick(s: &GameState, player: PlayerId, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, vec![target])
    } else {
        s.clone()
    }
}

/// Whether choosing `target` for the pending trigger is refused.
fn target_refused(s: &GameState, player: PlayerId, target: Target) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player,
            targets: vec![target],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Taps `creatures` to pay a "tap N untapped ..." cost.
fn tap_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

/// Boommobile: "When this Vehicle enters, add four mana of any one color.
/// Spend this mana only to activate abilities." The mana can't cast a
/// spell, but pays for Boommobile's own exhaust ability.
#[test]
fn boommobile_adds_four_mana_that_only_activates_abilities() {
    let s = Scenario::new()
        .hand(P0, &[BOOMMOBILE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &BOOMMOBILE, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 3)
    } else {
        s
    };
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "restricted to abilities"
    );
    let boommobile = s.find_on_battlefield(P0, &BOOMMOBILE).unwrap();
    let i = ability_index(&s, boommobile, "Exhaust");
    // X = 1: {1}{2}{R} is exactly the four restricted mana.
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            boommobile,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            1,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// Boommobile: "Exhaust — {X}{2}{R}: This Vehicle deals X damage to any
/// target. Put a +1/+1 counter on this Vehicle." Only once.
#[test]
fn boommobile_exhaust_deals_x_damage_and_grows_once() {
    let s = Scenario::new()
        .battlefield(P0, &[BOOMMOBILE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 12)
        .build();
    let boommobile = s.find_on_battlefield(P0, &BOOMMOBILE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, boommobile, "Exhaust");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            boommobile,
            i,
            vec![obj(angel)],
            Payment::from_pool(),
            4,
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "4 damage");
    assert_eq!(plus_counters(&s, boommobile), 1);
    assert!(
        activate_x(
            &s,
            P0,
            boommobile,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            1
        )
        .is_err(),
        "exhaust: once"
    );
}

/// Burner Rocket: "Flash. When this Vehicle enters, target creature you
/// control gets +2/+0 and gains trample until end of turn."
#[test]
fn burner_rocket_pumps_one_of_your_creatures_when_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BURNER_ROCKET])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let rocket = s.find_in_hand(P0, &BURNER_ROCKET).unwrap();
    assert!(s.has_keyword(rocket, Keyword::Flash));
    let s = resolve_top(&cast(&s, P0, &BURNER_ROCKET, vec![], Payment::from_pool()));
    assert!(
        target_refused(&s, P0, obj(theirs)),
        "only creatures you control"
    );
    let s = pick(&s, P0, obj(bears));
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Chandra, Spark Hunter: "At the beginning of combat on your turn, choose
/// up to one target Vehicle you control. Until end of turn, it becomes an
/// artifact creature and gains haste."
#[test]
fn chandra_spark_hunter_animates_a_vehicle_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_SPARK_HUNTER, GREAT_GILDED_BOAT])
        .battlefield(P1, &[GREAT_GILDED_BOAT])
        .build();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(target_refused(&s, P0, obj(theirs)), "a Vehicle you control");
    let s = pick(&s, P0, obj(boat));
    let s = resolve_top(&s);
    assert!(s.characteristics(boat).unwrap().is_creature());
    assert!(s.has_keyword(boat, Keyword::Haste));
    assert!(!s.characteristics(theirs).unwrap().is_creature());
}

/// Chandra, Spark Hunter: "+2: You may sacrifice an artifact or discard a
/// card. If you do, draw a card." Each way, and declining.
#[test]
fn chandra_spark_hunter_plus_two_sacrifices_or_discards_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_SPARK_HUNTER, CHROMATIC_SPHERE, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_SPARK_HUNTER).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, chandra, "+2:");
    let s = resolve_top(&activate(&s, P0, chandra, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::SacrificeOrDiscard { .. },
            ..
        })
    ));
    // A creature that isn't an artifact can't be sacrificed.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let sacrificed = choose(&s, P0, vec![sphere]);
    assert!(
        sacrificed
            .find_in_graveyard(P0, &CHROMATIC_SPHERE)
            .is_some()
    );
    assert!(sacrificed.find_in_hand(P0, &ISLAND).is_some(), "drew");
    assert!(sacrificed.find_in_hand(P0, &FOREST).is_some());

    let discarded = choose(&s, P0, vec![forest]);
    assert!(discarded.find_in_graveyard(P0, &FOREST).is_some());
    assert!(discarded.find_in_hand(P0, &ISLAND).is_some(), "drew");
    assert!(
        discarded
            .find_on_battlefield(P0, &CHROMATIC_SPHERE)
            .is_some()
    );

    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &ISLAND).is_none(), "no draw");
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
}

/// Chandra, Spark Hunter: "0: Create a 3/2 colorless Vehicle artifact token
/// with crew 1."
#[test]
fn chandra_spark_hunter_zero_makes_a_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_SPARK_HUNTER])
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_SPARK_HUNTER).unwrap();
    let i = ability_index(&s, chandra, "0:");
    let s = resolve_top(&activate(&s, P0, chandra, i, vec![], Payment::from_pool()).unwrap());
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Vehicle Token")
        .map(|o| o.id)
        .expect("the Vehicle token");
    let c = s.characteristics(token).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(2)));
    assert!(c.has_subtype("Vehicle"));
}

/// Chandra, Spark Hunter: "−7: You get an emblem with 'Whenever an artifact
/// you control enters, this emblem deals 3 damage to any target.'"
#[test]
fn chandra_spark_hunter_emblem_burns_when_an_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_SPARK_HUNTER])
        .counters(P0, &CHANDRA_SPARK_HUNTER, CounterKind::Loyalty, 3)
        .hand(P0, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_SPARK_HUNTER).unwrap();
    let i = ability_index(&s, chandra, "−7:");
    let s = resolve_top(&activate(&s, P0, chandra, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    let s = pick(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Clamorous Ironclad: "Menace. Crew 3. Cycling {R}." A power-2 creature
/// can't crew it alone; a power-4 one can.
#[test]
fn clamorous_ironclad_crews_with_three_power_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[CLAMOROUS_IRONCLAD, GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let ironclad = s.find_on_battlefield(P0, &CLAMOROUS_IRONCLAD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, ironclad, "Crew");
    assert!(activate(&s, P0, ironclad, i, vec![], tap_payment(&[bears])).is_err());
    let s = resolve_top(&activate(&s, P0, ironclad, i, vec![], tap_payment(&[angel])).unwrap());
    assert!(s.characteristics(ironclad).unwrap().is_creature());
    assert!(s.has_keyword(ironclad, Keyword::Menace));

    let s = Scenario::new()
        .hand(P0, &[CLAMOROUS_IRONCLAD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &CLAMOROUS_IRONCLAD).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &CLAMOROUS_IRONCLAD).is_some());
}

/// Count on Luck: "At the beginning of your upkeep, exile the top card of
/// your library. You may play that card this turn."
#[test]
fn count_on_luck_exiles_the_top_card_and_lets_you_play_it() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[COUNT_ON_LUCK])
        .library(P0, &[MOUNTAIN, FOREST])
        .unknown_library(P1, 2)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Crash and Burn: "Choose one — Destroy target Vehicle; or it deals 6
/// damage to target creature or planeswalker."
#[test]
fn crash_and_burn_destroys_a_vehicle_or_burns_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GREAT_GILDED_BOAT, SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[CRASH_AND_BURN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast_mode(&s, vec![obj(bears)], 0).is_err(),
        "not a Vehicle"
    );
    assert!(
        try_cast_mode(&s, vec![obj(boat)], 1).is_err(),
        "a noncreature Vehicle isn't a creature"
    );
    let destroyed = resolve_top(&cast_mode(
        &s,
        P0,
        &CRASH_AND_BURN,
        vec![obj(boat)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(
        destroyed
            .find_in_graveyard(P1, &GREAT_GILDED_BOAT)
            .is_some()
    );
    let burned = resolve_top(&cast_mode(
        &s,
        P0,
        &CRASH_AND_BURN,
        vec![obj(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(burned.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(burned.find_on_battlefield(P1, &GREAT_GILDED_BOAT).is_some());
}

/// Casts Crash and Burn from hand with a mode, returning the result.
fn try_cast_mode(
    s: &GameState,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &CRASH_AND_BURN).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Daretti, Rocketeer Engineer: "Daretti's power is equal to the greatest
/// mana value among artifacts you control." Toughness 5.
#[test]
fn daretti_power_is_the_greatest_artifact_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[DARETTI_ROCKETEER_ENGINEER])
        .battlefield(P1, &[GREAT_GILDED_BOAT])
        .build();
    let daretti = s
        .find_on_battlefield(P0, &DARETTI_ROCKETEER_ENGINEER)
        .unwrap();
    assert_eq!((s.power(daretti), s.toughness(daretti)), (Some(0), Some(5)));
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DARETTI_ROCKETEER_ENGINEER,
                CHROMATIC_SPHERE,
                GREAT_GILDED_BOAT,
            ],
        )
        .build();
    let daretti = s
        .find_on_battlefield(P0, &DARETTI_ROCKETEER_ENGINEER)
        .unwrap();
    assert_eq!((s.power(daretti), s.toughness(daretti)), (Some(3), Some(5)));
}

/// Daretti: "Whenever Daretti enters or attacks, choose target artifact
/// card in your graveyard. You may sacrifice an artifact. If you do, return
/// the chosen card to the battlefield." Sacrificing, and declining.
#[test]
fn daretti_enters_and_returns_an_artifact_for_a_sacrifice() {
    let position = || {
        Scenario::new()
            .hand(P0, &[DARETTI_ROCKETEER_ENGINEER])
            .battlefield(P0, &[CHROMATIC_SPHERE])
            .graveyard(P0, &[GREAT_GILDED_BOAT, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let s = position();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let boat = s.find_in_graveyard(P0, &GREAT_GILDED_BOAT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARETTI_ROCKETEER_ENGINEER,
        vec![],
        Payment::from_pool(),
    ));
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(target_refused(&s, P0, obj(bears)), "an artifact card");
    }
    let s = pick(&s, P0, obj(boat));
    let s = resolve_top(&s);
    let sacrificed = choose(&s, P0, vec![sphere]);
    assert!(
        sacrificed
            .find_in_graveyard(P0, &CHROMATIC_SPHERE)
            .is_some()
    );
    assert!(
        sacrificed
            .find_on_battlefield(P0, &GREAT_GILDED_BOAT)
            .is_some()
    );
    let declined = choose(&s, P0, vec![]);
    assert!(
        declined
            .find_on_battlefield(P0, &CHROMATIC_SPHERE)
            .is_some()
    );
    assert!(declined.find_in_graveyard(P0, &GREAT_GILDED_BOAT).is_some());
}

/// Daretti: the same trigger when it attacks.
#[test]
fn daretti_attacks_and_returns_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[DARETTI_ROCKETEER_ENGINEER, CHROMATIC_SPHERE])
        .graveyard(P0, &[GREAT_GILDED_BOAT])
        .step(Step::DeclareAttackers)
        .build();
    let daretti = s
        .find_on_battlefield(P0, &DARETTI_ROCKETEER_ENGINEER)
        .unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let boat = s.find_in_graveyard(P0, &GREAT_GILDED_BOAT).unwrap();
    let s = attack(&s, P0, &[daretti], P1);
    let s = pick(&s, P0, obj(boat));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![sphere]);
    assert!(s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).is_some());
}

/// Draconautics Engineer: "Exhaust — {R}: Other creatures you control gain
/// haste until end of turn. Put a +1/+1 counter on this creature." and
/// "Exhaust — {3}{R}: Create a 4/4 red Dinosaur Dragon creature token with
/// flying." Each only once.
#[test]
fn draconautics_engineer_has_two_separate_exhaust_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[DRACONAUTICS_ENGINEER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 10)
        .build();
    let engineer = s.find_on_battlefield(P0, &DRACONAUTICS_ENGINEER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let haste = ability_index(&s, engineer, "gain haste");
    let dragon = ability_index(&s, engineer, "Dinosaur Dragon");
    let s = resolve_top(&activate(&s, P0, engineer, haste, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(engineer, Keyword::Haste), "other creatures");
    assert_eq!(plus_counters(&s, engineer), 1);
    assert!(activate(&s, P0, engineer, haste, vec![], Payment::from_pool()).is_err());

    let s = resolve_top(&activate(&s, P0, engineer, dragon, vec![], Payment::from_pool()).unwrap());
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Dinosaur Dragon Token")
        .map(|o| o.id)
        .expect("the Dragon");
    assert_eq!((s.power(token), s.toughness(token)), (Some(4), Some(4)));
    assert!(s.has_keyword(token, Keyword::Flying));
    assert!(
        !s.has_keyword(token, Keyword::Haste),
        "it arrived after the effect"
    );
    assert!(activate(&s, P0, engineer, dragon, vec![], Payment::from_pool()).is_err());
}

/// Fuel the Flames: "Fuel the Flames deals 2 damage to each creature."
/// Cycling {2}.
#[test]
fn fuel_the_flames_hits_every_creature_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FUEL_THE_FLAMES])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FUEL_THE_FLAMES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 2);

    let s = Scenario::new()
        .hand(P0, &[FUEL_THE_FLAMES])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &FUEL_THE_FLAMES).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Full Throttle: "After this main phase, there are two additional combat
/// phases. At the beginning of each combat this turn, untap all creatures
/// that attacked this turn."
#[test]
fn full_throttle_untaps_attackers_at_the_next_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FULL_THROTTLE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &FULL_THROTTLE, vec![], Payment::from_pool()));
    // First combat: nothing has attacked yet.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.object(bears).unwrap().tapped);
    // The next combat's beginning: the bears untap.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    assert!(s.object(bears).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!s.object(bears).unwrap().tapped);
    // And the third combat: it can attack again.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.object(bears).unwrap().tapped);
}

/// Gastal Blockbuster: "When this creature enters, you may sacrifice a
/// creature or Vehicle. When you do, destroy target artifact an opponent
/// controls." Sacrificing a Vehicle, and declining.
#[test]
fn gastal_blockbuster_sacrifices_for_an_artifact_kill() {
    let position = || {
        Scenario::new()
            .hand(P0, &[GASTAL_BLOCKBUSTER])
            .battlefield(P0, &[GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
            .battlefield(P1, &[CHROMATIC_SPHERE])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = position();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let mine = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let theirs = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GASTAL_BLOCKBUSTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // The sphere isn't a creature or Vehicle: only the boat (or the
    // Blockbuster itself) can be sacrificed.
    let yes = choose(&s, P0, vec![boat]);
    assert!(yes.find_in_graveyard(P0, &GREAT_GILDED_BOAT).is_some());
    assert!(
        target_refused(&yes, P0, obj(mine)),
        "an artifact an opponent controls"
    );
    let yes = pick(&yes, P0, obj(theirs));
    let yes = resolve_top(&yes);
    assert!(yes.find_in_graveyard(P1, &CHROMATIC_SPHERE).is_some());
    assert!(yes.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_some());

    let no = choose(&s, P0, vec![]);
    assert!(no.stack.is_empty());
    assert!(no.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_some());
}

/// Gastal Thrillroller: "Trample, haste. When this Vehicle enters, it
/// becomes an artifact creature until end of turn."
#[test]
fn gastal_thrillroller_is_a_creature_the_turn_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[GASTAL_THRILLROLLER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GASTAL_THRILLROLLER,
        vec![],
        Payment::from_pool(),
    )));
    let roller = s.find_on_battlefield(P0, &GASTAL_THRILLROLLER).unwrap();
    assert!(s.characteristics(roller).unwrap().is_creature());
    assert!(s.has_keyword(roller, Keyword::Trample));
    assert!(s.has_keyword(roller, Keyword::Haste));
}

/// Gastal Thrillroller: "{2}{R}, Discard a card: Return this card from your
/// graveyard to the battlefield with a finality counter on it. Activate only
/// as a sorcery."
#[test]
fn gastal_thrillroller_returns_from_the_graveyard_for_a_discard() {
    let s = Scenario::new()
        .graveyard(P0, &[GASTAL_THRILLROLLER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let roller = s.find_in_graveyard(P0, &GASTAL_THRILLROLLER).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, roller, "Return this card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, roller, i, vec![], payment).unwrap());
    let roller = s.find_on_battlefield(P0, &GASTAL_THRILLROLLER).unwrap();
    assert_eq!(
        s.object(roller).unwrap().counter(&CounterKind::finality()),
        1
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "discarded");

    // Sorcery speed: not on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[GASTAL_THRILLROLLER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let roller = s.find_in_graveyard(P0, &GASTAL_THRILLROLLER).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, roller, i, vec![], payment).is_err());
}

/// Greasewrench Goblin: "Exhaust — {2}{R}: Discard up to two cards, then
/// draw that many cards. Put a +1/+1 counter on this creature."
#[test]
fn greasewrench_goblin_rummages_up_to_two() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[GREASEWRENCH_GOBLIN])
            .hand(P0, &[FOREST, ISLAND, MOUNTAIN])
            .library(P0, &[SWAMP, SWAMP, SWAMP])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = position();
    let goblin = s.find_on_battlefield(P0, &GREASEWRENCH_GOBLIN).unwrap();
    let i = ability_index(&s, goblin, "Exhaust");
    let s = resolve_top(&activate(&s, P0, goblin, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let two = choose(&s, P0, vec![forest, island]);
    assert_eq!(two.player(P0).hand.len(), 3, "discarded two, drew two");
    assert_eq!(two.player(P0).graveyard.len(), 2);
    assert_eq!(plus_counters(&two, goblin), 1);
    assert!(activate(&two, P0, goblin, i, vec![], Payment::from_pool()).is_err());
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).hand.len(), 3);
    assert_eq!(none.player(P0).library.len(), 3, "drew nothing");
    assert_eq!(plus_counters(&none, goblin), 1, "the counter regardless");
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest, island, s.find_in_hand(P0, &MOUNTAIN).unwrap()],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
}

/// Magmakin Artillerist: "Whenever you discard one or more cards, this
/// creature deals that much damage to each opponent." Only your discards.
#[test]
fn magmakin_artillerist_burns_for_cards_you_discard() {
    let position = |victim: PlayerId| {
        let s = Scenario::new()
            .battlefield(P0, &[MAGMAKIN_ARTILLERIST])
            .hand(P0, &[FORGET, FOREST, ISLAND])
            .hand(P1, &[FOREST, ISLAND])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FORGET,
            vec![Target::Player(victim)],
            Payment::from_pool(),
        ));
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    assert_eq!(position(P0).player(P1).life, 18, "two cards, two damage");
    assert_eq!(
        position(P1).player(P1).life,
        20,
        "their discards don't count"
    );
}

/// Magmakin Artillerist: "Cycling {1}{R}. When you cycle this card, it
/// deals 1 damage to each opponent."
#[test]
fn magmakin_artillerist_pings_when_cycled() {
    let s = Scenario::new()
        .hand(P0, &[MAGMAKIN_ARTILLERIST])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &MAGMAKIN_ARTILLERIST).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Marauding Mako: "Whenever you discard one or more cards, put that many
/// +1/+1 counters on this creature." Only your discards.
#[test]
fn marauding_mako_grows_for_cards_you_discard() {
    let position = |victim: PlayerId| {
        let s = Scenario::new()
            .battlefield(P0, &[MARAUDING_MAKO])
            .hand(P0, &[FORGET, FOREST, ISLAND])
            .hand(P1, &[FOREST, ISLAND])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let mako = s.find_on_battlefield(P0, &MARAUDING_MAKO).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FORGET,
            vec![Target::Player(victim)],
            Payment::from_pool(),
        ));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        plus_counters(&s, mako)
    };
    assert_eq!(position(P0), 2);
    assert_eq!(position(P1), 0);
}

/// Marauding Mako: "Cycling {2}" (the cycled card isn't on the battlefield
/// to see its own discard).
#[test]
fn marauding_mako_cycles() {
    let s = Scenario::new()
        .hand(P0, &[MARAUDING_MAKO])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &MARAUDING_MAKO).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &MARAUDING_MAKO).is_some());
}

/// Pacesetter Paragon: "Exhaust — {2}{R}: Put a +1/+1 counter on this
/// creature. It gains double strike until end of turn."
#[test]
fn pacesetter_paragon_grows_and_gains_double_strike_once() {
    let s = Scenario::new()
        .battlefield(P0, &[PACESETTER_PARAGON])
        .mana(P0, ManaType::Red, 6)
        .build();
    let paragon = s.find_on_battlefield(P0, &PACESETTER_PARAGON).unwrap();
    let i = ability_index(&s, paragon, "Exhaust");
    let s = resolve_top(&activate(&s, P0, paragon, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(paragon), s.toughness(paragon)), (Some(3), Some(4)));
    assert!(s.has_keyword(paragon, Keyword::DoubleStrike));
    assert!(activate(&s, P0, paragon, i, vec![], Payment::from_pool()).is_err());
}

/// Pedal to the Metal: "Target creature gets +X/+0 and gains first strike
/// until end of turn."
#[test]
fn pedal_to_the_metal_pumps_by_x_and_grants_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PEDAL_TO_THE_METAL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PEDAL_TO_THE_METAL,
        vec![obj(bears)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Prowcatcher Specialist: "Haste. Exhaust — {3}{R}: Put two +1/+1
/// counters on this creature."
#[test]
fn prowcatcher_specialist_grows_by_two_once() {
    let s = Scenario::new()
        .battlefield(P0, &[PROWCATCHER_SPECIALIST])
        .mana(P0, ManaType::Red, 8)
        .build();
    let goblin = s.find_on_battlefield(P0, &PROWCATCHER_SPECIALIST).unwrap();
    assert!(s.has_keyword(goblin, Keyword::Haste));
    let i = ability_index(&s, goblin, "Exhaust");
    let s = resolve_top(&activate(&s, P0, goblin, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(4), Some(3)));
    assert!(activate(&s, P0, goblin, i, vec![], Payment::from_pool()).is_err());
}

/// A Mount that isn't in the card store, for Push the Limit.
fn test_mount() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-mount"),
        "Test Mount",
        "{1}",
        &["Horse", "Mount"],
        2,
        2,
    )
}

/// Push the Limit: "Return all Mount and Vehicle cards from your graveyard to
/// the battlefield. Sacrifice them at the beginning of the next end step.
/// Vehicles you control become artifact creatures until end of turn.
/// Creatures you control gain haste until end of turn."
#[test]
fn push_the_limit_returns_mounts_and_vehicles_and_sacrifices_them() {
    let mount = OracleId::new("test-mount");
    let s = Scenario::new()
        .hand(P0, &[PUSH_THE_LIMIT])
        .battlefield(P0, &[GREAT_GILDED_BOAT, GRIZZLY_BEARS])
        .battlefield(P1, &[GREAT_GILDED_BOAT])
        .graveyard(P0, &[GREAT_GILDED_BOAT, CHROMATIC_SPHERE, SERRA_ANGEL])
        .card_in_graveyard(P0, test_mount())
        .mana(P0, ManaType::Red, 7)
        .build();
    let old_boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &PUSH_THE_LIMIT, vec![], Payment::from_pool()));
    let boats = s.find_all_on_battlefield(P0, &GREAT_GILDED_BOAT);
    assert_eq!(boats.len(), 2);
    let new_boat = *boats.iter().find(|b| **b != old_boat).unwrap();
    let new_mount = s.find_on_battlefield(P0, &mount).unwrap();
    assert!(
        s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some(),
        "not a Vehicle"
    );
    assert!(
        s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(),
        "not a Mount"
    );
    assert!(s.characteristics(old_boat).unwrap().is_creature());
    assert!(s.characteristics(new_boat).unwrap().is_creature());
    assert!(
        !s.characteristics(theirs).unwrap().is_creature(),
        "yours only"
    );
    for creature in [bears, new_boat, new_mount] {
        assert!(s.has_keyword(creature, Keyword::Haste));
    }
    assert!(!s.has_keyword(theirs, Keyword::Haste));
    // Sacrificed at the next end step: only what came back.
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &mount).is_none());
    assert_eq!(
        s.find_all_on_battlefield(P0, &GREAT_GILDED_BOAT),
        vec![old_boat]
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Road Rage: "Road Rage deals X damage to target creature or planeswalker,
/// where X is 2 plus the number of Mounts and Vehicles you control."
#[test]
fn road_rage_counts_your_vehicles() {
    let run = |mine: &[OracleId], target: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[target.clone(), GREAT_GILDED_BOAT])
            .hand(P0, &[ROAD_RAGE])
            .mana(P0, ManaType::Red, 1)
            .build();
        let victim = s.find_on_battlefield(P1, &target).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ROAD_RAGE,
            vec![obj(victim)],
            Payment::from_pool(),
        ));
        s.find_in_graveyard(P1, &target).is_some()
    };
    assert!(run(&[], GRIZZLY_BEARS), "two damage kills a Bear");
    assert!(!run(&[], SERRA_ANGEL), "two damage doesn't kill an Angel");
    assert!(
        !run(&[GREAT_GILDED_BOAT], SERRA_ANGEL),
        "three damage doesn't, and their Vehicle doesn't count"
    );
    assert!(
        run(&[GREAT_GILDED_BOAT, GREAT_GILDED_BOAT], SERRA_ANGEL),
        "four"
    );
}

/// Road Rage: players aren't legal targets.
#[test]
fn road_rage_cannot_target_a_player() {
    let s = Scenario::new()
        .hand(P0, &[ROAD_RAGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &ROAD_RAGE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Skycrash: "Destroy target artifact." Cycling {R}.
#[test]
fn skycrash_destroys_an_artifact_and_cycles() {
    let s = Scenario::new()
        .battlefield(P1, &[CHROMATIC_SPHERE, GRIZZLY_BEARS])
        .hand(P0, &[SKYCRASH])
        .mana(P0, ManaType::Red, 2)
        .build();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(&s, P0, &SKYCRASH, vec![obj(bears)], Payment::from_pool()).is_err(),
        "not an artifact"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKYCRASH,
        vec![obj(sphere)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &CHROMATIC_SPHERE).is_some());

    let s = Scenario::new()
        .hand(P0, &[SKYCRASH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &SKYCRASH).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Spire Mechcycle: "Haste. Exhaust — Tap another untapped Mount or Vehicle
/// you control: This Vehicle becomes an artifact creature. Put a +1/+1
/// counter on it for each Mount and/or Vehicle you control other than this
/// Vehicle."
#[test]
fn spire_mechcycle_taps_another_vehicle_and_grows_by_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIRE_MECHCYCLE, GREAT_GILDED_BOAT, GREAT_GILDED_BOAT])
        .build();
    let mechcycle = s.find_on_battlefield(P0, &SPIRE_MECHCYCLE).unwrap();
    assert!(s.has_keyword(mechcycle, Keyword::Haste));
    let boats = s.find_all_on_battlefield(P0, &GREAT_GILDED_BOAT);
    let i = ability_index(&s, mechcycle, "Exhaust");
    assert!(
        activate(&s, P0, mechcycle, i, vec![], tap_payment(&[mechcycle])).is_err(),
        "another Vehicle"
    );
    let s = resolve_top(&activate(&s, P0, mechcycle, i, vec![], tap_payment(&[boats[0]])).unwrap());
    assert!(s.characteristics(mechcycle).unwrap().is_creature());
    assert_eq!(
        plus_counters(&s, mechcycle),
        2,
        "both others, tapped or not"
    );
    assert_eq!(
        (s.power(mechcycle), s.toughness(mechcycle)),
        (Some(7), Some(6))
    );
    assert!(activate(&s, P0, mechcycle, i, vec![], tap_payment(&[boats[1]])).is_err());
}

/// Spire Mechcycle: with no other Mount or Vehicle, the cost can't be paid.
#[test]
fn spire_mechcycle_needs_another_mount_or_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIRE_MECHCYCLE, GRIZZLY_BEARS])
        .build();
    let mechcycle = s.find_on_battlefield(P0, &SPIRE_MECHCYCLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, mechcycle, "Exhaust");
    assert!(activate(&s, P0, mechcycle, i, vec![], tap_payment(&[bears])).is_err());
}

/// Thunderhead Gunner: "Reach. Discard a card: Draw a card. Activate only as
/// a sorcery and only once each turn."
#[test]
fn thunderhead_gunner_loots_once_per_turn_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERHEAD_GUNNER])
        .hand(P0, &[FOREST, ISLAND])
        .library(P0, &[MOUNTAIN, SWAMP])
        .build();
    let gunner = s.find_on_battlefield(P0, &THUNDERHEAD_GUNNER).unwrap();
    assert!(s.has_keyword(gunner, Keyword::Reach));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let i = ability_index(&s, gunner, "Discard a card");
    let discard = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, gunner, i, vec![], discard(forest)).unwrap());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(
        activate(&s, P0, gunner, i, vec![], discard(island)).is_err(),
        "once each turn"
    );

    // Not at instant speed: the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THUNDERHEAD_GUNNER])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN])
        .build();
    let gunner = s.find_on_battlefield(P0, &THUNDERHEAD_GUNNER).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, gunner, i, vec![], discard(forest)).is_err());
}

/// Tyrox, Saurid Tyrant: a vanilla legendary 4/1 Dinosaur Warrior.
#[test]
fn tyrox_is_a_vanilla_four_one() {
    let s = Scenario::new()
        .battlefield(P0, &[TYROX_SAURID_TYRANT])
        .build();
    let tyrox = s.find_on_battlefield(P0, &TYROX_SAURID_TYRANT).unwrap();
    assert_eq!((s.power(tyrox), s.toughness(tyrox)), (Some(4), Some(1)));
    let c = s.characteristics(tyrox).unwrap();
    assert!(c.has_subtype("Dinosaur") && c.has_subtype("Warrior"));
    assert!(s.abilities_of(tyrox).is_empty());
}

/// Reckless Velocitaur saddles Gilded Ghoda in the main phase: "that Mount
/// gets +2/+0 and gains trample until end of turn"; Gilded Ghoda: "Whenever
/// this creature attacks while saddled, create a Treasure token. Saddle 1."
#[test]
fn reckless_velocitaur_saddles_gilded_ghoda_which_makes_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_VELOCITAUR, GILDED_GHODA])
        .build();
    let taur = s.find_on_battlefield(P0, &RECKLESS_VELOCITAUR).unwrap();
    let ghoda = s.find_on_battlefield(P0, &GILDED_GHODA).unwrap();
    let i = ability_index(&s, ghoda, "Saddle");
    let s = activate(&s, P0, ghoda, i, vec![], tap_payment(&[taur])).unwrap();
    assert_eq!(
        s.stack.len(),
        2,
        "Velocitaur's trigger above the saddle ability"
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(ghoda).unwrap().saddled);
    assert_eq!(s.power(ghoda), Some(4));
    assert!(s.has_keyword(ghoda, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[ghoda], P1));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Gilded Ghoda can't saddle itself (702.171a: other creatures), and an
/// unsaddled attack makes no Treasure.
#[test]
fn gilded_ghoda_needs_another_creature_to_saddle_it() {
    let s = Scenario::new().battlefield(P0, &[GILDED_GHODA]).build();
    let ghoda = s.find_on_battlefield(P0, &GILDED_GHODA).unwrap();
    let i = ability_index(&s, ghoda, "Saddle");
    assert!(activate(&s, P0, ghoda, i, vec![], tap_payment(&[ghoda])).is_err());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[ghoda], P1);
    assert!(s.stack.is_empty());
}

/// Dynamite Diver (1/1): "This creature saddles Mounts and crews Vehicles
/// as though its power were 2 greater. When this creature dies, it deals 1
/// damage to any target."
#[test]
fn dynamite_diver_crews_three_and_pings_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DYNAMITE_DIVER, EARTHRUMBLER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let diver = s.find_on_battlefield(P0, &DYNAMITE_DIVER).unwrap();
    let rumbler = s.find_on_battlefield(P0, &EARTHRUMBLER).unwrap();
    let i = ability_index(&s, rumbler, "Crew");
    let crewed = resolve_top(&activate(&s, P0, rumbler, i, vec![], tap_payment(&[diver])).unwrap());
    assert!(crewed.is_creature(rumbler));

    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(diver)],
        Payment::from_pool(),
    ));
    let s = pick(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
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

/// Burnout Bashtronaut: "Menace. {2}: This creature gets +1/+0 until end of
/// turn. Max speed — This creature has double strike."
#[test]
fn burnout_bashtronaut_pumps_and_gets_double_strike_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[BURNOUT_BASHTRONAUT])
            .mana(P0, ManaType::Colorless, 2)
            .speed(P0, speed)
            .build()
    };
    let s = position(3);
    let id = s.find_on_battlefield(P0, &BURNOUT_BASHTRONAUT).unwrap();
    assert!(s.has_keyword(id, Keyword::Menace));
    assert!(!s.has_keyword(id, Keyword::DoubleStrike));
    let i = ability_index(&s, id, "+1/+0");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(id), Some(2));

    let s = position(4);
    let id = s.find_on_battlefield(P0, &BURNOUT_BASHTRONAUT).unwrap();
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
}

/// Dracosaur Auxiliary: "Whenever this creature attacks while saddled, it
/// deals 2 damage to any target. Saddle 3."
#[test]
fn dracosaur_auxiliary_shoots_when_it_attacks_saddled() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[DRACOSAUR_AUXILIARY, GRIZZLY_BEARS, GRIZZLY_BEARS])
            .build()
    };
    let s = position();
    let dino = s.find_on_battlefield(P0, &DRACOSAUR_AUXILIARY).unwrap();
    let bears: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id == Some(GRIZZLY_BEARS))
        })
        .collect();
    let i = ability_index(&s, dino, "Saddle");
    // Saddle 3 needs total power 3: one 2-power creature is not enough.
    assert!(activate(&s, P0, dino, i, vec![], tap_payment(&bears[..1])).is_err());
    let s = resolve_top(&activate(&s, P0, dino, i, vec![], tap_payment(&bears)).unwrap());
    assert!(s.object(dino).unwrap().saddled);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[dino], P1);
    let s = pick(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);

    // Not saddled: no trigger.
    let s = position();
    let dino = s.find_on_battlefield(P0, &DRACOSAUR_AUXILIARY).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[dino], P1);
    assert!(s.stack.is_empty());
}

/// Endrider Catalyzer: "Max speed — {T}: Add {R}{R}."
#[test]
fn endrider_catalyzer_adds_two_red_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[ENDRIDER_CATALYZER])
            .speed(P0, speed)
            .build()
    };
    let s = position(3);
    let id = s.find_on_battlefield(P0, &ENDRIDER_CATALYZER).unwrap();
    assert!(
        mana_abilities(&s, id)
            .iter()
            .all(|i| { activate(&s, P0, id, *i, vec![], Payment::default()).is_err() })
    );
    let s = position(4);
    let id = s.find_on_battlefield(P0, &ENDRIDER_CATALYZER).unwrap();
    let i = mana_abilities(&s, id)[0];
    let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Endrider Spikespitter: "Reach. Max speed — At the beginning of your
/// upkeep, exile the top card of your library. You may play that card this
/// turn."
#[test]
fn endrider_spikespitter_exiles_the_top_card_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[ENDRIDER_SPIKESPITTER])
            .library(P0, &[MOUNTAIN, FOREST])
            .unknown_library(P1, 2)
            .speed(P0, speed)
            .build()
    };
    let s = position(4);
    let spitter = s.find_on_battlefield(P0, &ENDRIDER_SPIKESPITTER).unwrap();
    assert!(s.has_keyword(spitter, Keyword::Reach));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());

    let s = position(3);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(s.stack.is_empty() && s.exile.is_empty());
}

/// Goblin Surveyor: "Trample. Max speed — {3}, Exile this card from your
/// graveyard: Draw a card."
#[test]
fn goblin_surveyor_draws_from_the_graveyard_at_max_speed() {
    let build = |speed: u32| {
        Scenario::new()
            .graveyard(P0, &[GOBLIN_SURVEYOR])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 3)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let id = s.find_in_graveyard(P0, &GOBLIN_SURVEYOR).unwrap();
    let i = ability_index(&s, id, "Exile this card");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
    let s = build(4);
    let id = s.find_in_graveyard(P0, &GOBLIN_SURVEYOR).unwrap();
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &GOBLIN_SURVEYOR).is_none());

    let s = Scenario::new().battlefield(P0, &[GOBLIN_SURVEYOR]).build();
    let id = s.find_on_battlefield(P0, &GOBLIN_SURVEYOR).unwrap();
    assert!(s.has_keyword(id, Keyword::Trample));
}

/// Hazoret, Godseeker: "{1}, {T}: Target creature with power 2 or less
/// can't be blocked this turn. Hazoret can't attack or block unless you have
/// max speed."
#[test]
fn hazoret_attacks_only_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HAZORET_GODSEEKER])
            .speed(P0, speed)
            .build()
    };
    let declare = |s: &GameState| {
        let hazoret = s.find_on_battlefield(P0, &HAZORET_GODSEEKER).unwrap();
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: hazoret,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&position(3)).is_err());
    assert!(declare(&position(4)).is_ok());

    // Blocking too.
    let blocked = |speed: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HAZORET_GODSEEKER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .speed(P0, speed)
            .build();
        let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let hazoret = s.find_on_battlefield(P0, &HAZORET_GODSEEKER).unwrap();
        let s = attack(&s, P1, &[bear], P0);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: hazoret,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked(3).is_err());
    assert!(blocked(4).is_ok());
}

/// Hazoret's ability: only a creature with power 2 or less can be chosen,
/// and it can't be blocked this turn.
#[test]
fn hazoret_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[HAZORET_GODSEEKER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .speed(P0, 4)
        .build();
    let hazoret = s.find_on_battlefield(P0, &HAZORET_GODSEEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, hazoret, "can't be blocked");
    assert!(
        activate(&s, P0, hazoret, i, vec![obj(angel)], Payment::from_pool()).is_err(),
        "power 4"
    );
    let s =
        resolve_top(&activate(&s, P0, hazoret, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    let their_bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: their_bear,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// Howlsquad Heavy: "Other Goblins you control have haste. At the beginning
/// of combat on your turn, create a 1/1 red Goblin creature token. That token
/// attacks this combat if able. Max speed — {T}: Add {R} for each Goblin you
/// control."
#[test]
fn howlsquad_heavy_makes_a_goblin_that_must_attack() {
    let s = Scenario::new().battlefield(P0, &[HOWLSQUAD_HEAVY]).build();
    let heavy = s.find_on_battlefield(P0, &HOWLSQUAD_HEAVY).unwrap();
    assert!(!s.has_keyword(heavy, Keyword::Haste));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let token = s.find_on_battlefield_named(P0, "Goblin Token").unwrap();
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // The token must attack: an empty declaration is refused.
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[token], P1);
    assert!(s.object(token).unwrap().tapped);
    // "This combat" only: after combat (before an additional combat phase,
    // rule 505.1a) the requirement is gone.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(
        s.continuous_effects
            .iter()
            .all(|e| !e.affected.contains(&token)),
        "{:?}",
        s.continuous_effects
    );
}

/// Howlsquad Heavy's max speed mana ability: {R} for each Goblin you
/// control, only at max speed.
#[test]
fn howlsquad_heavy_adds_red_for_each_goblin_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[HOWLSQUAD_HEAVY, GOBLIN_SURVEYOR, GRIZZLY_BEARS])
            .speed(P0, speed)
            .build()
    };
    let s = position(3);
    let heavy = s.find_on_battlefield(P0, &HOWLSQUAD_HEAVY).unwrap();
    assert!(
        mana_abilities(&s, heavy).iter().all(|i| activate(
            &s,
            P0,
            heavy,
            *i,
            vec![],
            Payment::default()
        )
        .is_err())
    );
    let s = position(4);
    let heavy = s.find_on_battlefield(P0, &HOWLSQUAD_HEAVY).unwrap();
    let i = mana_abilities(&s, heavy)[0];
    let s = activate(&s, P0, heavy, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Kickoff Celebrations: "When this enchantment enters, you may discard a
/// card. If you do, draw two cards. Max speed — Sacrifice this enchantment:
/// Creatures and Vehicles you control gain haste until end of turn."
#[test]
fn kickoff_celebrations_may_discard_to_draw_two() {
    let position = || {
        Scenario::new()
            .hand(P0, &[KICKOFF_CELEBRATIONS, FOREST])
            .library(P0, &[MOUNTAIN, SWAMP])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KICKOFF_CELEBRATIONS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some() && s.find_in_hand(P0, &SWAMP).is_some());

    // Declined: nothing is discarded or drawn.
    let s = position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KICKOFF_CELEBRATIONS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn kickoff_celebrations_grants_haste_to_creatures_and_vehicles_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(
                P0,
                &[KICKOFF_CELEBRATIONS, GRIZZLY_BEARS, GREAT_GILDED_BOAT],
            )
            .battlefield(P1, &[SERRA_ANGEL])
            .speed(P0, speed)
            .build()
    };
    let s = position(3);
    let id = s.find_on_battlefield(P0, &KICKOFF_CELEBRATIONS).unwrap();
    let i = ability_index(&s, id, "Max speed");
    assert!(activate(&s, P0, id, i, vec![], Payment::default()).is_err());
    let s = position(4);
    let id = s.find_on_battlefield(P0, &KICKOFF_CELEBRATIONS).unwrap();
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
    let bear = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.has_keyword(boat, Keyword::Haste));
    assert!(!s.has_keyword(angel, Keyword::Haste));
}

/// Outpace Oblivion: "When this enchantment enters, it deals 5 damage to up
/// to one target creature or planeswalker."
#[test]
fn outpace_oblivion_deals_five_to_a_creature_when_it_enters() {
    let position = || {
        Scenario::new()
            .hand(P0, &[OUTPACE_OBLIVION])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = position();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUTPACE_OBLIVION,
        vec![],
        Payment::from_pool(),
    ));
    let s = pick(&s, P0, obj(angel));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    // Up to one: none is fine.
    let s = position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUTPACE_OBLIVION,
        vec![],
        Payment::from_pool(),
    ));
    let s = pick(&s, P0, Target::Unchosen);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Outpace Oblivion: "{2}, Sacrifice this enchantment: It deals 2 damage to
/// each player who doesn't have max speed."
#[test]
fn outpace_oblivion_hurts_each_player_without_max_speed() {
    // (your speed, opponent's speed) -> (your life, opponent's life)
    for ((mine, theirs), lives) in [
        ((1, 1), (18, 18)),
        ((4, 1), (20, 18)),
        ((1, 4), (18, 20)),
        ((4, 4), (20, 20)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[OUTPACE_OBLIVION])
            .mana(P0, ManaType::Colorless, 2)
            .speed(P0, mine)
            .speed(P1, theirs)
            .build();
        let id = s.find_on_battlefield(P0, &OUTPACE_OBLIVION).unwrap();
        let i = ability_index(&s, id, "Sacrifice this enchantment");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(
            (s.player(P0).life, s.player(P1).life),
            lives,
            "speeds {mine} and {theirs}"
        );
    }
}

fn pass_to(s: &GameState, p: PlayerId) -> GameState {
    apply(s, GameAction::pass(p), &ApplyFlags::NONE).unwrap()
}

fn life_of(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Adrenaline Jockey: "Whenever a player casts a spell, if it's not their
/// turn, this creature deals 4 damage to them." On your own turn you take
/// nothing; an opponent casting on your turn takes 4.
#[test]
fn adrenaline_jockey_hits_an_opponent_who_casts_on_your_turn_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ADRENALINE_JOCKEY, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Your own turn: no damage to you.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
    assert_eq!(life_of(&s, P0), 20);
    // The opponent responds on your turn.
    let s = pass_to(&s, P0);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(life_of(&s, P1), 16, "4 damage to the caster");
    assert_eq!(life_of(&s, P0), 20);
}

#[test]
fn adrenaline_jockey_hits_you_when_you_cast_on_an_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ADRENALINE_JOCKEY])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    // The active player casting on their own turn: no damage.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
    assert_eq!(life_of(&s, P1), 20);
    let s = pass_to(&s, P1);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(life_of(&s, P0), 16, "4 damage to you");
    assert_eq!(life_of(&s, P1), 20);
}

#[test]
fn adrenaline_jockey_grows_when_you_activate_exhaust() {
    let s = Scenario::new()
        .battlefield(P0, &[ADRENALINE_JOCKEY, BOOMMOBILE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 12)
        .build();
    let jockey = s.find_on_battlefield(P0, &ADRENALINE_JOCKEY).unwrap();
    let boommobile = s.find_on_battlefield(P0, &BOOMMOBILE).unwrap();
    let i = ability_index(&s, boommobile, "Exhaust");
    let s = activate_x(
        &s,
        P0,
        boommobile,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        1,
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(plus_counters(&s, jockey), 1);
    assert_eq!(plus_counters(&s, boommobile), 1);
}
