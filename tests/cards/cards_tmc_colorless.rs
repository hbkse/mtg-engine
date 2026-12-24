//! Behaviour tests for the colorless Teenage Mutant Ninja Turtles Eternal
//! (TMC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn a_token() -> CardDefinition {
    CardDefinition::creature_token("Test Thing", &[], &["Construct"], 1, 1)
}

fn find_token(s: &GameState) -> ObjectId {
    s.permanents().find(|o| o.card.is_token).unwrap().id
}

fn refused(s: &GameState, player: PlayerId, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects { player, objects },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Arcade Cabinet: a counter on each of up to four creatures; a sacrificed
/// token doubles every kind of counter on one.
#[test]
fn arcade_cabinet_gives_and_doubles_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("oil".into()), 3)
        .permanent(P0, a_token())
        .hand(P0, &[ARCADE_CABINET])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &ARCADE_CABINET, vec![]);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(giant)],
    ));
    assert_eq!((counters(&s, bears), counters(&s, giant)), (1, 1));
    let cabinet = bf(&s, P0, &ARCADE_CABINET);
    let i = ability_index(&s, cabinet, "Double the number");
    let with = |paid| {
        activate(
            &s,
            P0,
            cabinet,
            i,
            vec![Target::Object(bears)],
            sacrificing(paid),
        )
    };
    assert!(with(bears).is_err(), "not a token");
    let s = resolve_top(&with(find_token(&s)).unwrap());
    assert_eq!(counters(&s, bears), 2);
    let oil = CounterKind::Named("oil".into());
    assert_eq!(s.object(bears).unwrap().counter(&oil), 6);
}

/// Big Mother Mouser: enters 2/2, doubles as it attacks, and leaves a Robot
/// for each counter.
#[test]
fn big_mother_mouser_doubles_and_leaves_robots() {
    let s = Scenario::new()
        .hand(P0, &[BIG_MOTHER_MOUSER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = play(&s, P0, &BIG_MOTHER_MOUSER, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &BIG_MOTHER_MOUSER)), (2, 2));

    let doom = CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BIG_MOTHER_MOUSER])
        .counters(P0, &BIG_MOTHER_MOUSER, CounterKind::PlusOnePlusOne, 3)
        .card_in_hand(P0, doom)
        .step(Step::DeclareAttackers)
        .build();
    let mouser = bf(&s, P0, &BIG_MOTHER_MOUSER);
    let s = resolve_top(&attack(&s, P0, &[mouser], P1));
    assert_eq!(pt(&s, mouser), (6, 6));
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(mouser)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    let robots: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Robot Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(robots.len(), 6);
    assert_eq!(pt(&s, robots[0]), (1, 1));
    assert!(
        s.characteristics(robots[0])
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

/// Big Mother Mouser (ruling): killed by -1/-1 counters, it still had all
/// its +1/+1 counters.
#[test]
fn big_mother_mouser_killed_by_minus_counters() {
    let blight = CardDefinition::instant(OracleId::new("test-rot"), "Test Rot", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(4),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BIG_MOTHER_MOUSER])
        .counters(P0, &BIG_MOTHER_MOUSER, CounterKind::PlusOnePlusOne, 3)
        .card_in_hand(P0, blight)
        .build();
    let mouser = bf(&s, P0, &BIG_MOTHER_MOUSER);
    let card = s.find_in_hand_named(P0, "Test Rot").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(mouser)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    let robots = s
        .permanents()
        .filter(|o| o.card.name == "Robot Token")
        .count();
    assert_eq!(robots, 3);
}

/// Coin of Mastery: a counter for each mana an artifact made toward the
/// creature spell (the Treasure sacrificed for it included), none for a
/// land's.
#[test]
fn coin_of_mastery_counts_artifact_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[COIN_OF_MASTERY, SOL_RING, FOREST, FOREST])
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let coin = bf(&s, P0, &COIN_OF_MASTERY);
    let i = ability_index(&s, coin, "Treasure");
    let s = resolve_top(&activate(&s, P0, coin, i, vec![], Payment::default()).unwrap());
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let ring = bf(&s, P0, &SOL_RING);
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let lands = resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&forests),
    ));
    assert_eq!(counters(&lands, bf(&lands, P0, &GRIZZLY_BEARS)), 0);
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(treasure, 0, Some(ManaType::Red)),
            ManaSource::new(ring, 0, None),
            ManaSource::new(forests[0], 0, None),
        ],
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], payment));
    assert_eq!(counters(&s, bf(&s, P0, &HILL_GIANT)), 3);
}

/// Exploding Barrel: each mana adds a pressure counter, each counter takes
/// {1} off; 20 damage, at sorcery speed.
#[test]
fn exploding_barrel_builds_pressure() {
    let s = Scenario::new().battlefield(P0, &[EXPLODING_BARREL]).build();
    let barrel = bf(&s, P0, &EXPLODING_BARREL);
    let s = activate_for_mana(&s, P0, barrel, 0, Payment::default(), ManaType::Green).unwrap();
    let pressure = CounterKind::Named("pressure".into());
    assert_eq!(s.object(barrel).unwrap().counter(&pressure), 1);

    let at = |mana, step| {
        let s = Scenario::new()
            .battlefield(P0, &[EXPLODING_BARREL])
            .battlefield(P1, &[SERRA_ANGEL])
            .counters(P0, &EXPLODING_BARREL, pressure.clone(), 3)
            .mana(P0, ManaType::Colorless, mana)
            .step(step)
            .build();
        let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
        use_ability(&s, P0, &EXPLODING_BARREL, "20 damage", vec![angel])
    };
    assert!(at(4, Step::PrecombatMain).is_err());
    assert!(at(5, Step::End).is_err(), "only as a sorcery");
    let s = resolve_top(&at(5, Step::PrecombatMain).unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &EXPLODING_BARREL).is_some());
}

/// Mole Module: crewed and unblocked, it mills four and may put a permanent
/// card among them, a land included, onto the battlefield.
#[test]
fn mole_module_digs_up_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLE_MODULE, GRIZZLY_BEARS])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                FOREST,
                HILL_GIANT,
                LIGHTNING_BOLT,
                SERRA_ANGEL,
            ],
        )
        .build();
    let (module, bears) = (bf(&s, P0, &MOLE_MODULE), bf(&s, P0, &GRIZZLY_BEARS));
    let crew = ability_index(&s, module, "Crew 2");
    let s = resolve_top(&activate(&s, P0, module, crew, vec![], tapping(&[bears])).unwrap());
    let s = resolve_top(&hit_unblocked(&s, module));
    assert_eq!(s.player(P1).life, 14);
    let milled = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    assert!(refused(&s, P0, vec![milled(&LIGHTNING_BOLT)]));
    assert!(refused(&s, P0, vec![milled(&FOREST), milled(&HILL_GIANT)]));
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).graveyard.len(), 4);
    let s = choose(&s, P0, vec![milled(&FOREST)]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Definitely Not a Turtle: dying finds a land or a legendary Turtle, not
/// another Turtle or legend, and puts the rest on the bottom.
#[test]
fn definitely_not_a_turtle_finds_a_land_or_legendary_turtle() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFINITELY_NOT_A_TURTLE])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(
            P0,
            &[
                DEFINITELY_NOT_A_TURTLE,
                SHREDDER_SHADOW_MASTER,
                FOREST,
                LEONARDO_WORLDLY_WARRIOR,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let turtle = bf(&s, P0, &DEFINITELY_NOT_A_TURTLE);
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(turtle)]));
    let in_library = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    for wrong in [&DEFINITELY_NOT_A_TURTLE, &SHREDDER_SHADOW_MASTER, &ISLAND] {
        assert!(refused(&s, P0, vec![in_library(wrong)]));
    }
    let land = choose(&s, P0, vec![in_library(&FOREST)]);
    assert!(land.find_in_hand(P0, &FOREST).is_some());
    let s = choose(&s, P0, vec![in_library(&LEONARDO_WORLDLY_WARRIOR)]);
    assert!(s.find_in_hand(P0, &LEONARDO_WORLDLY_WARRIOR).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Island");
}

/// Manhole Cover: at instant speed, a creature survives the Bolt; then a
/// card for any player.
#[test]
fn manhole_cover_shields_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MANHOLE_COVER, LIGHTNING_BOLT])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = play(&s, P0, &MANHOLE_COVER, vec![]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let draw = use_ability(
        &s,
        P0,
        &MANHOLE_COVER,
        "Target player draws",
        vec![Target::Player(P1)],
    );
    let s = resolve_top(&draw.unwrap());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &MANHOLE_COVER).is_some());
}

/// Roadkill Rodney: squad {3} for a copy each, and a Mutagen for a hit.
#[test]
fn roadkill_rodney_comes_in_numbers() {
    let s = plenty(Scenario::new().hand(P0, &[ROADKILL_RODNEY]), P0)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Repeatable {
            instance: 0,
            times: 2,
        }],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, &ROADKILL_RODNEY, vec![], payment));
    let rodneys = s.permanents().filter(|o| o.card.name == "Roadkill Rodney");
    assert_eq!(rodneys.count(), 3);

    let s = Scenario::new().battlefield(P0, &[ROADKILL_RODNEY]).build();
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &ROADKILL_RODNEY)));
    let mutagens = ObjectFilter::permanent().subtype("Mutagen");
    assert_eq!(s.objects_matching(&mutagens, P0, None).len(), 1);
}
