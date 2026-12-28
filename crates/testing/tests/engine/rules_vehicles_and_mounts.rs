//! Vehicles and Mounts: crew (rule 702.122), saddle (rule 702.171), what a
//! creature counts for when it's tapped to pay them (rules 609.4,
//! 702.184c), and "whenever [it] crews a Vehicle or saddles a Mount"
//! (702.122b, 702.171c).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

/// An ad-hoc Vehicle: "Crew 2", 3/3.
fn test_wagon() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-wagon"), "Test Wagon", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(2))
}

/// An ad-hoc Mount: "Whenever this creature attacks while saddled, put a
/// +1/+1 counter on it. Saddle 2", 2/2.
fn test_steed() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-steed"),
        "Test Steed",
        "{2}",
        &["Horse", "Mount"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever this creature attacks while saddled, put a +1/+1 counter on it."),
    )
    .with_ability(Ability::saddle(2))
}

/// An ad-hoc 1/1 creature with a static ability about itself.
fn test_pilot(name: &str, power: i32, toughness: i32, ability: StaticAbility) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &["Pilot"],
        power,
        toughness,
    )
    .with_ability(Ability::Static(ability))
}

fn tap(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::from_pool()
    }
}

fn find(s: &GameState, name: &str) -> ObjectId {
    s.find_on_battlefield_named(P0, name).unwrap()
}

fn crew_index(s: &GameState, vehicle: ObjectId) -> usize {
    ability_index(s, vehicle, "Crew")
}

fn saddle_index(s: &GameState, mount: ObjectId) -> usize {
    ability_index(s, mount, "Saddle")
}

fn is_saddled(s: &GameState, id: ObjectId) -> bool {
    s.objects_matching(&ObjectFilter::permanent().saddled(true), P0, None)
        .contains(&id)
}

// ----- Crew (702.122) ----------------------------------------------------

/// Rule 702.122a: crew taps *other* untapped creatures: a crewed Vehicle
/// (a creature now) can't pay its own crew cost.
#[test]
fn a_vehicle_cant_crew_itself() {
    let s = Scenario::new()
        .permanent(P0, test_wagon())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let wagon = find(&s, "Test Wagon");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = crew_index(&s, wagon);
    let s = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![bear])).unwrap());
    assert!(s.is_creature(wagon));
    assert!(
        activate(&s, P0, wagon, i, vec![], tap(vec![wagon])).is_err(),
        "702.122a: other creatures"
    );
}

/// Rule 702.122a: total power N or more, untapped creatures only.
#[test]
fn crew_needs_enough_power() {
    let s = Scenario::new()
        .permanent(P0, test_wagon())
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let wagon = find(&s, "Test Wagon");
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = crew_index(&s, wagon);
    assert!(activate(&s, P0, wagon, i, vec![], tap(vec![elves])).is_err());
    let s = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![elves, bear])).unwrap());
    assert!(s.is_creature(wagon));
}

/// Rules 702.122a / 107.1b: a creature with negative power would take from the
/// total, so having one doesn't keep the others from crewing.
#[test]
fn a_creature_with_negative_power_doesnt_keep_others_from_crewing() {
    let weak = CardDefinition::creature_token("Weakling", &[], &["Elf"], -2, 2);
    let s = Scenario::new()
        .permanent(P0, test_wagon())
        .permanent(P0, weak)
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let wagon = find(&s, "Test Wagon");
    let i = crew_index(&s, wagon);
    assert!(mtg_engine::queries::can_activate(&s, P0, wagon, i));
}

/// Rules 702.122a / 101.2: a creature that "can't crew Vehicles"
/// (Intercessor's Arrest) can't be tapped to pay a crew cost, even with
/// other creatures; the others still can.
#[test]
fn a_creature_that_cant_crew_cant_pay_a_crew_cost() {
    let s = Scenario::new()
        .permanent(P0, test_wagon())
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES])
        .attached(P1, &INTERCESSORS_ARREST, P0, &GRIZZLY_BEARS)
        .build();
    let wagon = find(&s, "Test Wagon");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let i = crew_index(&s, wagon);
    assert!(activate(&s, P0, wagon, i, vec![], tap(vec![bears])).is_err());
    assert!(activate(&s, P0, wagon, i, vec![], tap(vec![bears, elves])).is_err());
    let s = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![cub])).unwrap());
    assert!(s.is_creature(wagon));
}

/// Rule 702.122c: "each creature that crewed it this turn" counts the
/// creatures tapped for its crew costs this turn, over several activations,
/// those that have left the battlefield since included.
#[test]
fn the_creatures_that_crewed_it_this_turn() {
    let wagon = test_wagon().with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::CreaturesThatCrewedIt,
                },
            },
        )
        .with_text("test"),
    );
    let s = Scenario::new()
        .permanent(P0, wagon)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let wagon = find(&s, "Test Wagon");
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = crew_index(&s, wagon);
    let s = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![cub])).unwrap());
    let s = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![bears])).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&activate(&s, P0, wagon, i + 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 702.122c (Adrestia's rulings): "if an Assassin crewed it this turn"
/// is about what the creature was as it was tapped, even if it has left
/// the battlefield or isn't one now; not a creature that became one
/// since, nor one that crewed another Vehicle, nor on another turn.
#[test]
fn rule_702_122c_an_assassin_crewed_it_this_turn() {
    let assassin = || ObjectFilter::creature().subtype("Assassin");
    let ship = |name: &str| {
        CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{2}")
            .with_subtypes(&["Vehicle"])
            .with_pt(3, 3)
            .with_ability(Ability::crew(1))
            .with_ability(
                Ability::activated(
                    vec![],
                    vec![],
                    Effect::when(
                        Condition::crewed_this_turn_by(assassin()),
                        Effect::gain_life(1),
                    ),
                )
                .with_text("test"),
            )
    };
    let member = |name: &str, kind: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{1}",
            &[kind],
            1,
            1,
        )
        .with_ability(
            Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(0))
                .with_text("Sacrifice this."),
        )
        .with_ability(
            Ability::activated(
                vec![],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(vec!["Bear".into()]),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("become a Bear"),
        )
        .with_ability(
            Ability::activated(
                vec![],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: vec!["Assassin".into()],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("become an Assassin"),
        )
    };
    let s = Scenario::new()
        .permanent(P0, ship("Test Ship"))
        .permanent(P0, ship("Other Ship"))
        .permanent(P0, member("Test Killer", "Assassin"))
        .permanent(P0, member("Test Sailor", "Pirate"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let [boat, other, killer, sailor] =
        ["Test Ship", "Other Ship", "Test Killer", "Test Sailor"].map(|n| find(&s, n));
    let crew = |s: &GameState, ship: ObjectId, by: ObjectId| {
        let i = crew_index(s, ship);
        resolve_top(&activate(s, P0, ship, i, vec![], tap(vec![by])).unwrap())
    };
    let use_ability = |s: &GameState, id: ObjectId, i: usize| {
        resolve_top(&activate(s, P0, id, i, vec![], Payment::default()).unwrap())
    };
    let counted = |s: &GameState, ship: ObjectId| {
        let i = crew_index(s, ship) + 1;
        use_ability(s, ship, i).player(P0).life == 21
    };
    assert!(!counted(&s, boat), "nobody crewed it");
    let crewed = crew(&s, boat, killer);
    assert!(counted(&crewed, boat));
    assert!(!counted(&crewed, other), "it crewed the other one");
    let a_bear = use_ability(&crewed, killer, 1);
    assert!(counted(&a_bear, boat), "it was one as it was tapped");
    let gone = use_ability(&crewed, killer, 0);
    assert!(s.object(killer).is_some() && gone.object(killer).is_none());
    assert!(counted(&gone, boat), "it was one as it was tapped");
    let since = use_ability(&crew(&s, boat, sailor), sailor, 2);
    assert!(!counted(&since, boat), "it wasn't one as it was tapped");
    let later = advance_until(&crewed, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!counted(&act(&later, GameAction::pass(P1)), boat));
}

// ----- Saddle (702.171) --------------------------------------------------

/// Rules 702.171 / 702.171a-c: tapping (saddling with) other creatures with total power N makes the
/// Mount saddled; it stays saddled until the end of the turn.
#[test]
fn saddle_makes_the_mount_saddled_until_end_of_turn() {
    let s = Scenario::new()
        .permanent(P0, test_steed())
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let steed = find(&s, "Test Steed");
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = saddle_index(&s, steed);
    assert!(
        activate(&s, P0, steed, i, vec![], tap(vec![elves])).is_err(),
        "total power 2 or more"
    );
    assert!(
        activate(&s, P0, steed, i, vec![], tap(vec![steed])).is_err(),
        "702.171a: other creatures"
    );
    let s = activate(&s, P0, steed, i, vec![], tap(vec![bear])).unwrap();
    assert!(s.object(bear).unwrap().tapped);
    assert!(!is_saddled(&s, steed), "saddled as the ability resolves");
    let s = resolve_top(&s);
    assert!(is_saddled(&s, steed));
    assert!(
        !s.object(steed).unwrap().tapped,
        "saddling doesn't tap the Mount"
    );
    // Rule 702.171b: until the end of the turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(is_saddled(&s, steed));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!is_saddled(&s, steed));
}

/// Rule 702.171a: "Activate only as a sorcery."
#[test]
fn saddle_only_as_a_sorcery() {
    let s = Scenario::new()
        .permanent(P0, test_steed())
        .battlefield(P0, &[BEAR_CUB])
        .step(Step::BeginningOfCombat)
        .build();
    let steed = find(&s, "Test Steed");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = saddle_index(&s, steed);
    assert!(activate(&s, P0, steed, i, vec![], tap(vec![bear])).is_err());
}

/// Rule 702.171b: being saddled ends when the permanent leaves the
/// battlefield (it returns as a new object, 400.7).
#[test]
fn a_mount_that_leaves_is_no_longer_saddled() {
    let s = Scenario::new()
        .permanent(P0, test_steed())
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let steed = find(&s, "Test Steed");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = saddle_index(&s, steed);
    let s = resolve_top(&activate(&s, P0, steed, i, vec![], tap(vec![bear])).unwrap());
    assert!(is_saddled(&s, steed));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(steed)],
        Payment::from_pool(),
    ));
    assert!(s.object(steed).is_none());
    let card = s.find_in_hand_named(P0, "Test Steed").unwrap();
    assert!(!s.object(card).unwrap().saddled, "a new object (400.7)");
}

/// "Whenever this creature attacks while saddled": only a saddled Mount's
/// attack triggers it.
#[test]
fn attacks_while_saddled() {
    let s = Scenario::new()
        .permanent(P0, test_steed())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let steed = find(&s, "Test Steed");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let unsaddled = resolve_top(&hit_unblocked(&s, steed));
    assert_eq!(
        unsaddled
            .object(steed)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let i = saddle_index(&s, steed);
    let s = resolve_top(&activate(&s, P0, steed, i, vec![], tap(vec![bear])).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[steed], P1));
    assert_eq!(
        s.object(steed)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// `Effect::BecomeSaddled` (702.171b: only permanents become saddled)
/// fires "becomes saddled"; the creatures that saddled a Mount this turn
/// are `ObjectFilter::saddled_source` from it.
#[test]
fn becomes_saddled_and_the_creatures_that_saddled_it() {
    let watcher =
        CardDefinition::enchantment(OracleId::new("test-stablehand"), "Stablehand", "{1}")
            .with_ability(
                Ability::triggered(
                    Trigger::becomes_saddled(ObjectFilter::creature().you_control()),
                    vec![],
                    Effect::gain_life(3),
                )
                .with_text("Whenever a creature you control becomes saddled, you gain 3 life."),
            );
    let s = Scenario::new()
        .permanent(P0, test_steed())
        .permanent(P0, watcher)
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .build();
    let steed = find(&s, "Test Steed");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let i = saddle_index(&s, steed);
    let s = resolve_top(&activate(&s, P0, steed, i, vec![], tap(vec![bear])).unwrap());
    assert_eq!(s.stack.len(), 1, "the becomes-saddled trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let saddlers = s.objects_matching(&ObjectFilter::creature().saddled_source(), P0, Some(steed));
    assert_eq!(saddlers, vec![bear]);
    assert!(!saddlers.contains(&elves));
}

// ----- What a creature counts for (609.4, 702.184c) -----------------------

/// "This creature saddles Mounts and crews Vehicles as though its power
/// were 2 greater" (609.4): a 1/1 crews 3 and saddles 3, not 4; it stations
/// with its real power.
#[test]
fn as_though_its_power_were_greater_for_crew_and_saddle_only() {
    let pilot = || {
        test_pilot(
            "Plus Pilot",
            1,
            1,
            StaticAbility::crews_and_saddles_as_though_power_greater(
                ObjectFilter::attached_self(),
                2,
            ),
        )
    };
    let wagon = CardDefinition::artifact(OracleId::new("test-wagon-3"), "Wagon Three", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(3));
    let barge = CardDefinition::artifact(OracleId::new("test-wagon-4"), "Wagon Four", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(Ability::crew(4));
    let s = Scenario::new()
        .permanent(P0, pilot())
        .permanent(P0, wagon)
        .permanent(P0, barge)
        .build();
    let p = find(&s, "Plus Pilot");
    let three = find(&s, "Wagon Three");
    let four = find(&s, "Wagon Four");
    let i = crew_index(&s, four);
    assert!(activate(&s, P0, four, i, vec![], tap(vec![p])).is_err());
    let i = crew_index(&s, three);
    let crewed = resolve_top(&activate(&s, P0, three, i, vec![], tap(vec![p])).unwrap());
    assert!(crewed.is_creature(three));

    // Saddle 3 with the same 1/1.
    let steed3 = CardDefinition::creature(
        OracleId::new("test-steed-3"),
        "Steed Three",
        "{2}",
        &["Horse", "Mount"],
        3,
        3,
    )
    .with_ability(Ability::saddle(3));
    let s = Scenario::new()
        .permanent(P0, pilot())
        .permanent(P0, steed3)
        .build();
    let p = find(&s, "Plus Pilot");
    let steed = find(&s, "Steed Three");
    let i = saddle_index(&s, steed);
    let s = resolve_top(&activate(&s, P0, steed, i, vec![], tap(vec![p])).unwrap());
    assert!(is_saddled(&s, steed));

    // Station: its power, 1.
    let skiff = CardDefinition::artifact(OracleId::new("test-skiff"), "Test Skiff", "{2}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(2, 3)
        .with_ability(Ability::station())
        .station_symbol(8, vec![], true);
    let s = Scenario::new()
        .permanent(P0, pilot())
        .permanent(P0, skiff)
        .build();
    let p = find(&s, "Plus Pilot");
    let skiff = find(&s, "Test Skiff");
    let i = s
        .abilities_of(skiff)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    let s = resolve_top(&activate(&s, P0, skiff, i, vec![], tap(vec![p])).unwrap());
    assert_eq!(s.object(skiff).unwrap().counter(&charge()), 1);
}

/// "This creature saddles Mounts and crews Vehicles using its toughness
/// rather than its power": a 0/4 crews 2 and saddles 2, but stations with
/// its power (0).
#[test]
fn using_toughness_for_crew_and_saddle() {
    let ace = || {
        test_pilot(
            "Tough Pilot",
            0,
            4,
            StaticAbility::crews_and_saddles_using_toughness(ObjectFilter::attached_self()),
        )
    };
    let s = Scenario::new()
        .permanent(P0, ace())
        .permanent(P0, test_wagon())
        .permanent(P0, test_steed())
        .build();
    let ace_id = find(&s, "Tough Pilot");
    let wagon = find(&s, "Test Wagon");
    let steed = find(&s, "Test Steed");
    let i = crew_index(&s, wagon);
    let crewed = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![ace_id])).unwrap());
    assert!(crewed.is_creature(wagon));
    let i = saddle_index(&s, steed);
    let saddled = resolve_top(&activate(&s, P0, steed, i, vec![], tap(vec![ace_id])).unwrap());
    assert!(is_saddled(&saddled, steed));

    let skiff = CardDefinition::artifact(OracleId::new("test-skiff"), "Test Skiff", "{2}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(2, 3)
        .with_ability(Ability::station())
        .station_symbol(8, vec![], true);
    let s = Scenario::new()
        .permanent(P0, ace())
        .permanent(P0, skiff)
        .build();
    let ace_id = find(&s, "Tough Pilot");
    let skiff = find(&s, "Test Skiff");
    let i = s
        .abilities_of(skiff)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    let s = resolve_top(&activate(&s, P0, skiff, i, vec![], tap(vec![ace_id])).unwrap());
    assert_eq!(s.object(skiff).unwrap().counter(&charge()), 0);
}

/// Rule 609.4a: both apply: toughness, then 2 greater.
#[test]
fn toughness_and_greater_power_both_apply() {
    let pilot = test_pilot(
        "Double Pilot",
        0,
        1,
        StaticAbility::crews_and_saddles_using_toughness(ObjectFilter::attached_self()),
    )
    .with_ability(Ability::Static(
        StaticAbility::crews_and_saddles_as_though_power_greater(ObjectFilter::attached_self(), 2),
    ));
    let wagon = CardDefinition::artifact(OracleId::new("test-wagon-3"), "Wagon Three", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(3));
    let s = Scenario::new()
        .permanent(P0, pilot)
        .permanent(P0, wagon)
        .build();
    let p = find(&s, "Double Pilot");
    let wagon = find(&s, "Wagon Three");
    let i = crew_index(&s, wagon);
    let s = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![p])).unwrap());
    assert!(s.is_creature(wagon));
}

// ----- Crews / saddles triggers (702.122b, 702.171c) -----------------------

/// "Whenever this creature saddles a Mount or crews a Vehicle, that Mount or
/// Vehicle gets +2/+0 until end of turn": it triggers as it's tapped to pay
/// the cost, and is about the Mount or Vehicle too; being tapped for anything
/// else doesn't trigger it.
#[test]
fn whenever_it_crews_or_saddles() {
    let rider = CardDefinition::creature(
        OracleId::new("test-rider"),
        "Test Rider",
        "{1}",
        &["Pilot"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::crews_or_saddles(ObjectFilter::attached_self()),
            vec![],
            Effect::pump(Objects::TriggeringOther, 2, 0),
        )
        .with_text(
            "Whenever this creature saddles a Mount or crews a Vehicle, that Mount or Vehicle gets +2/+0 until end of turn.",
        ),
    );
    let s = Scenario::new()
        .permanent(P0, rider)
        .permanent(P0, test_wagon())
        .permanent(P0, test_steed())
        .build();
    let rider = find(&s, "Test Rider");
    let wagon = find(&s, "Test Wagon");
    let steed = find(&s, "Test Steed");

    let i = crew_index(&s, wagon);
    let crewing = activate(&s, P0, wagon, i, vec![], tap(vec![rider])).unwrap();
    assert_eq!(crewing.stack.len(), 2, "the trigger above the crew ability");
    let s2 = resolve_top(&resolve_top(&crewing));
    assert_eq!(s2.power(wagon), Some(5));

    let i = saddle_index(&s, steed);
    let saddling = activate(&s, P0, steed, i, vec![], tap(vec![rider])).unwrap();
    assert_eq!(saddling.stack.len(), 2);
    let s3 = resolve_top(&resolve_top(&saddling));
    assert_eq!(s3.power(steed), Some(4));
    assert!(is_saddled(&s3, steed));

    // Tapped to attack: no trigger.
    let attacked = hit_unblocked(&s, rider);
    assert!(attacked.stack.is_empty());
}

/// Rules 702.122c / 603.4: "whenever this Vehicle becomes crewed for the
/// first time each turn, if it was crewed by exactly two creatures" counts
/// the creatures tapped for the crew ability that made it so, not for
/// another one activated the same turn.
#[test]
fn how_many_creatures_crewed_it_as_it_became_crewed() {
    let wagon = test_wagon().with_ability(Ability::triggered_if(
        Trigger::On(
            EventFilter::new(EventKind::Crewed)
                .object(ObjectFilter::attached_self())
                .with(EventPredicate::NthAboutObject(1)),
        ),
        Condition::AmountEquals {
            amount: Amount::EventAmount,
            n: 2,
        },
        vec![],
        Effect::gain_life(1),
    ));
    let s = Scenario::new()
        .permanent(P0, wagon)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .build();
    let wagon = find(&s, "Test Wagon");
    let on = |id: &OracleId| s.find_on_battlefield(P0, id).unwrap();
    let (cub, bears, elves) = (on(&BEAR_CUB), on(&GRIZZLY_BEARS), on(&LLANOWAR_ELVES));
    let i = crew_index(&s, wagon);
    let crew =
        |s: &GameState, by: Vec<ObjectId>| activate(s, P0, wagon, i, vec![], tap(by)).unwrap();
    let life = |s: GameState| {
        let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
        s.player(P0).life
    };
    assert_eq!(life(crew(&s, vec![cub, elves])), 21);
    assert_eq!(life(crew(&s, vec![cub])), 20);
    assert_eq!(life(crew(&s, vec![cub, bears, elves])), 20);
    // The second time that turn doesn't count, nor do its creatures: one
    // resolved, then two; and two activations of one creature each.
    let first = resolve_top(&crew(&s, vec![cub]));
    assert_eq!(life(crew(&first, vec![bears, elves])), 20);
    assert_eq!(life(crew(&crew(&s, vec![cub]), vec![bears])), 20);
}

/// Rule 208.3: a noncreature permanent has no power, but a noncreature card
/// or spell has the one printed on it.
#[test]
fn a_vehicle_spell_has_its_printed_power() {
    let spells = CardDefinition::enchantment(OracleId::new("test-big"), "Big", "{0}").with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_power(3).max_toughness(3)),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        ),
    );
    let s = Scenario::new()
        .permanent(P0, spells)
        .card_in_hand(P0, test_wagon())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.player(P0).hand[0];
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 23);
    let it = *s.battlefield.last().unwrap();
    assert_eq!((s.power(it), s.toughness(it)), (None, None));
}

/// Rules 208.3 / 608.2h: a Vehicle sacrificed while it was no creature had
/// no power or toughness, whatever is printed on it and however many
/// counters it had; one that was a creature had its own.
#[test]
fn a_vehicle_that_left_had_power_only_as_a_creature() {
    let gain = |what| Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Quantity {
            of: Objects::This,
            what,
        },
    };
    let wagon = test_wagon().with_ability(Ability::activated(
        vec![Cost::SacrificeThis],
        vec![],
        Effect::seq(vec![gain(Quantity::Power), gain(Quantity::Toughness)]),
    ));
    let s = Scenario::new()
        .permanent(P0, wagon)
        .counters(
            P0,
            &OracleId::new("test-wagon"),
            CounterKind::PlusOnePlusOne,
            1,
        )
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let wagon = find(&s, "Test Wagon");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = crew_index(&s, wagon);
    let life = |s: &GameState| {
        let s = activate(s, P0, wagon, i + 1, vec![], Payment::default()).unwrap();
        resolve_top(&s).player(P0).life
    };
    assert_eq!(life(&s), 20, "not a creature: no power");
    let crewed = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![bear])).unwrap());
    assert_eq!(life(&crewed), 20 + 4 + 4);
}
