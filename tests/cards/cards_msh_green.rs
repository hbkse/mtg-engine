//! Behaviour tests for the green Marvel Super Heroes (MSH) cards: each test
//! puts the card in a position and checks it does what its oracle text
//! says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Hercules, Prince of Power: "Power-up — {4}{G}: Put a +1/+1 counter on
/// Hercules. He gains vigilance, indestructible, and haste until end of
/// turn."
#[test]
fn hercules_powers_up_with_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[HERCULES_PRINCE_OF_POWER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let herc = s
        .find_on_battlefield(P0, &HERCULES_PRINCE_OF_POWER)
        .unwrap();
    assert!(!s.has_keyword(herc, Keyword::Haste));
    let i = ability_index(&s, herc, "Power-up");
    let s = resolve_top(&activate(&s, P0, herc, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(herc), Some(4));
    for k in [Keyword::Vigilance, Keyword::Indestructible, Keyword::Haste] {
        assert!(s.has_keyword(herc, k), "{k:?}");
    }
}

/// A Food token on `player`'s battlefield, for the life-gain cards.
fn green_group_food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// Sacrifices `player`'s Food for 3 life (two colourless in the pool).
fn green_group_eat_food(s: &GameState, player: PlayerId) -> GameState {
    let food = s.find_on_battlefield_named(player, "Food Token").unwrap();
    let i = ability_index(s, food, "gain 3 life");
    let s = Scenario::new()
        .mana(player, ManaType::Colorless, 2)
        .add_to(s);
    resolve_top(&activate(&s, player, food, i, vec![], Payment::from_pool()).unwrap())
}

/// Heroic Feast: "When this enchantment enters, create a Food token."
#[test]
fn heroic_feast_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[HEROIC_FEAST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HEROIC_FEAST, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enter trigger");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// Heroic Feast: "Whenever you gain life, choose up to that many target
/// creatures you control. Put a +1/+1 counter on each of them."
#[test]
fn heroic_feast_counters_up_to_the_life_gained() {
    let s = Scenario::new()
        .battlefield(P0, &[HEROIC_FEAST, BEAR_CUB, LLANOWAR_ELVES])
        .permanent(P0, green_group_food())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = green_group_eat_food(&s, P0);
    assert_eq!(s.player(P0).life, 23);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(elves)],
    ));
    for c in [bear, elves] {
        assert_eq!(
            s.object(c).unwrap().counter(&CounterKind::PlusOnePlusOne),
            1
        );
    }
}

/// Tigra, Feline Fury: "Whenever you gain life, put a +1/+1 counter on
/// Tigra."
#[test]
fn tigra_grows_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[TIGRA_FELINE_FURY])
        .permanent(P0, green_group_food())
        .build();
    let tigra = s.find_on_battlefield(P0, &TIGRA_FELINE_FURY).unwrap();
    assert!(s.has_keyword(tigra, Keyword::Trample));
    let s = resolve_top(&green_group_eat_food(&s, P0));
    assert_eq!(s.power(tigra), Some(3));
}

/// A vanilla creature card for the tests of this file.
fn vanilla_creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &[],
        power,
        toughness,
    )
}

/// Hulkling, Burgeoning Bruiser: "Whenever another creature you control
/// enters, if it has greater power or toughness than Hulkling, put a
/// +1/+1 counter on Hulkling." (a 2/3)
#[test]
fn hulkling_grows_for_bigger_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HULKLING_BURGEONING_BRUISER])
        .card_in_hand(P0, vanilla_creature("Even", 2, 3))
        .card_in_hand(P0, vanilla_creature("Tall", 0, 4))
        .card_in_hand(P0, vanilla_creature("Strong", 4, 1))
        .build();
    let hulkling = s
        .find_on_battlefield(P0, &HULKLING_BURGEONING_BRUISER)
        .unwrap();
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = cast_named(&s, "Even");
    assert!(s.stack.is_empty(), "neither greater");
    let s = resolve_top(&cast_named(&s, "Tall"));
    assert_eq!(s.power(hulkling), Some(3), "greater toughness");
    // Now a 3/4: a 4/1 has greater power.
    let s = resolve_top(&cast_named(&s, "Strong"));
    assert_eq!(s.power(hulkling), Some(4), "greater power");
    assert!(s.has_keyword(hulkling, Keyword::Vigilance));
}

/// Ka-Zar of the Savage Land: makes Zabu as he enters, and lands can be
/// played from the top of the library (Zabu's landfall then grows it).
#[test]
fn ka_zar_makes_zabu_and_plays_lands_from_the_top() {
    let s = Scenario::new()
        .hand(P0, &[KA_ZAR_OF_THE_SAVAGE_LAND])
        .library(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KA_ZAR_OF_THE_SAVAGE_LAND,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let zabu = s.find_on_battlefield_named(P0, "Zabu").unwrap();
    let ka_zar = s
        .find_on_battlefield(P0, &KA_ZAR_OF_THE_SAVAGE_LAND)
        .unwrap();
    assert!(
        s.abilities_of(ka_zar)
            .iter()
            .any(|a| matches!(a, Ability::Static(StaticAbility::MayLookAtTopOfLibrary)))
    );
    let top = s.player(P0).library[0];
    let s = apply(
        &s,
        GameAction::play_land(P0, top).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.power(zabu), Some(3), "Zabu's landfall");
    // The next card is no land.
    let s = Scenario::new().turn(3).add_to(&s);
    let top = s.player(P0).library[0];
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, top).build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// A {0} instant: "Put a +1/+1 counter on target creature."
fn green_group_counter_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-grow"), "Test Grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}

/// Knight of Wundagore: "Whenever you put a +1/+1 counter on another
/// creature, put a +1/+1 counter on this creature. This ability triggers
/// only once each turn."
#[test]
fn knight_of_wundagore_grows_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_WUNDAGORE, BEAR_CUB])
        .card_in_hand(P0, green_group_counter_spell())
        .card_in_hand(P0, green_group_counter_spell())
        .card_in_hand(P0, green_group_counter_spell())
        .build();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_WUNDAGORE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grow = |s: &GameState, on: ObjectId| {
        let card = s.find_in_hand_named(P0, "Test Grow").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![Target::Object(on)], Payment::default()).unwrap())
    };
    let s = grow(&s, knight);
    assert!(s.stack.is_empty(), "not for a counter on itself");
    assert_eq!(s.power(knight), Some(3));
    let s = grow(&s, bear);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.power(knight), Some(4));
    let s = grow(&s, bear);
    assert!(s.stack.is_empty(), "only once each turn");
    assert!(s.has_keyword(knight, Keyword::Trample));
}

/// Mister Hyde's upkeep trigger, with his mode chosen.
fn green_group_hyde_upkeep(s: GameState, mode: usize) -> GameState {
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    resolve_top(&option(&s, P0, mode))
}

/// Mister Hyde, Monster Within: "At the beginning of your upkeep, choose
/// one — • Put a +1/+1 counter on Mister Hyde. • Remove a counter from a
/// creature you control. If you do, draw a card."
#[test]
fn mister_hyde_grows_or_trades_a_counter_for_a_card() {
    let start = || {
        Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[MISTER_HYDE_MONSTER_WITHIN, BEAR_CUB])
            .library(P0, &[FOREST; 3])
            .unknown_library(P1, 3)
    };
    let s = green_group_hyde_upkeep(start().build(), 0);
    let hyde = s
        .find_on_battlefield(P0, &MISTER_HYDE_MONSTER_WITHIN)
        .unwrap();
    assert_eq!(s.power(hyde), Some(3));

    // No counter to remove: no card.
    let s = green_group_hyde_upkeep(start().build(), 1);
    assert_eq!(s.player(P0).hand.len(), 0);

    let s = green_group_hyde_upkeep(
        start()
            .counters(P0, &BEAR_CUB, CounterKind::MinusOneMinusOne, 1)
            .build(),
        1,
    );
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Mole Man, Moloid Master: lands can be played from the graveyard, and
/// landfall makes a Moloid.
#[test]
fn mole_man_plays_lands_from_the_graveyard_and_makes_moloids() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLE_MAN_MOLOID_MASTER])
        .graveyard(P0, &[FOREST])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    let moloid = s.find_on_battlefield_named(P0, "Moloid").unwrap();
    assert_eq!(s.power(moloid), Some(1));
}

/// Pet Avengers: "Power-up — {6}{G}: Put a +1/+1 counter on this creature
/// and create a 3/2 white Hero creature token with vigilance."
#[test]
fn pet_avengers_power_up_makes_a_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[PET_AVENGERS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let pets = s.find_on_battlefield(P0, &PET_AVENGERS).unwrap();
    assert!(s.has_keyword(pets, Keyword::Reach));
    let i = ability_index(&s, pets, "Power-up");
    let s = resolve_top(&activate(&s, P0, pets, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(pets), Some(5));
    let hero = s.find_on_battlefield_named(P0, "Hero Token").unwrap();
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(2)));
}

/// White Tiger, Ava Ayala: "Power-up — {5}{G}: Put a +1/+1 counter on
/// White Tiger and create The Tiger God", a legendary 4/4 that can't be
/// blocked by more than one creature.
#[test]
fn white_tiger_power_up_creates_the_tiger_god() {
    let s = Scenario::new()
        .battlefield(P0, &[WHITE_TIGER_AVA_AYALA])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let tiger = s.find_on_battlefield(P0, &WHITE_TIGER_AVA_AYALA).unwrap();
    let i = ability_index(&s, tiger, "Power-up");
    let s = resolve_top(&activate(&s, P0, tiger, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(tiger), Some(3));
    let god = s.find_on_battlefield_named(P0, "The Tiger God").unwrap();
    assert_eq!((s.power(god), s.toughness(god)), (Some(4), Some(4)));
}

/// Punishing Punch: {2} less with two creature cards in your graveyard;
/// your creature deals twice its power to theirs.
#[test]
fn punishing_punch_deals_twice_the_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[PUNISHING_PUNCH])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let targets = vec![Target::Object(bear), Target::Object(angel)];
    assert!(
        try_cast(
            &s,
            P0,
            &PUNISHING_PUNCH,
            targets.clone(),
            Payment::from_pool()
        )
        .is_err(),
        "one creature card: full cost"
    );
    let s = Scenario::new().graveyard(P0, &[LLANOWAR_ELVES]).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUNISHING_PUNCH,
        targets,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "4 damage");
}

/// Rapid Rescue: "Mill two cards. You may put a permanent card from among
/// the milled cards into your hand. You gain 2 life."
#[test]
fn rapid_rescue_returns_a_milled_permanent() {
    let s = Scenario::new()
        .hand(P0, &[RAPID_RESCUE])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &RAPID_RESCUE, vec![], Payment::from_pool()));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "not a permanent card"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).life, 22);
}

/// Reptil, Dinomorpher: Brontosaurus (3/5 Dinosaur Hero, reach, vigilance)
/// and Tyrannosaurus Rex (6/6, trample).
#[test]
fn reptil_becomes_a_dinosaur() {
    let s = Scenario::new()
        .battlefield(P0, &[REPTIL_DINOMORPHER])
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let reptil = s.find_on_battlefield(P0, &REPTIL_DINOMORPHER).unwrap();
    let i = ability_index(&s, reptil, "Brontosaurus");
    let s = resolve_top(&activate(&s, P0, reptil, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(reptil), s.toughness(reptil)), (Some(3), Some(5)));
    assert!(s.has_keyword(reptil, Keyword::Reach));
    assert!(s.has_keyword(reptil, Keyword::Vigilance));
    let c = s.characteristics(reptil).unwrap();
    assert!(c.has_subtype("Dinosaur") && c.has_subtype("Hero"));
    assert!(!c.has_subtype("Human"), "his creature types are replaced");
    let i = ability_index(&s, reptil, "Tyrannosaurus");
    let s = resolve_top(&activate(&s, P0, reptil, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(reptil), s.toughness(reptil)), (Some(6), Some(6)));
    assert!(s.has_keyword(reptil, Keyword::Trample));
}

/// Restorative Technique: target player gains 2 life and fetches a basic
/// land tapped; up to one target creature gets a +1/+1 counter.
#[test]
fn restorative_technique_ramps_a_player_and_grows_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[RESTORATIVE_TECHNIQUE, RESTORATIVE_TECHNIQUE])
        .library(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESTORATIVE_TECHNIQUE,
        vec![Target::Player(P1), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 22);
    let forest = s.player(P1).library[1];
    let s = choose(&s, P1, vec![forest]);
    let land = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.power(bear), Some(3));
    // Without a creature target.
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESTORATIVE_TECHNIQUE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
}

/// Rick Jones, Destined Sidekick: "{3}, {T}: Mill four cards. You may put
/// a Hero or enchantment card from among those cards into your hand."
#[test]
fn rick_jones_finds_a_hero_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[RICK_JONES_DESTINED_SIDEKICK])
        .library(
            P0,
            &[BEAR_CUB, PACIFISM, HERCULES_PRINCE_OF_POWER, FOREST, FOREST],
        )
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let rick = s
        .find_on_battlefield(P0, &RICK_JONES_DESTINED_SIDEKICK)
        .unwrap();
    let i = ability_index(&s, rick, "Mill four");
    let s = resolve_top(&activate(&s, P0, rick, i, vec![], Payment::from_pool()).unwrap());
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let pacifism = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let herc = s.find_in_graveyard(P0, &HERCULES_PRINCE_OF_POWER).unwrap();
    let pick = |o: ObjectId| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![o],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(bear).is_err(), "neither Hero nor enchantment");
    assert!(
        pick(pacifism)
            .unwrap()
            .find_in_hand(P0, &PACIFISM)
            .is_some()
    );
    assert!(
        pick(herc)
            .unwrap()
            .find_in_hand(P0, &HERCULES_PRINCE_OF_POWER)
            .is_some()
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Savage Land Dinosaur: "Basic landcycling {2}".
#[test]
fn savage_land_dinosaur_basic_landcycling() {
    let s = Scenario::new()
        .hand(P0, &[SAVAGE_LAND_DINOSAUR])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let dino = s.find_in_hand(P0, &SAVAGE_LAND_DINOSAUR).unwrap();
    let i = s
        .abilities_of(dino)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, dino, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SAVAGE_LAND_DINOSAUR).is_some());
}

/// Serpent Specialist: "Power-up — {3}{G}: Put two +1/+1 counters on this
/// creature."
#[test]
fn serpent_specialist_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[SERPENT_SPECIALIST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let snake = s.find_on_battlefield(P0, &SERPENT_SPECIALIST).unwrap();
    assert!(s.has_keyword(snake, Keyword::Deathtouch));
    let i = ability_index(&s, snake, "Power-up");
    let s = resolve_top(&activate(&s, P0, snake, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(snake), Some(3));
}

/// She-Hulk, Jade Defender: "Power-up — {4}{G}{G}: Destroy up to one
/// target artifact or enchantment. Put a +1/+1 counter on She-Hulk."
#[test]
fn she_hulk_power_up_destroys_an_enchantment() {
    let charm = CardDefinition::enchantment(OracleId::new("test-charm"), "Test Charm", "{0}");
    let s = Scenario::new()
        .battlefield(P0, &[SHE_HULK_JADE_DEFENDER])
        .permanent(P1, charm)
        .mana(P0, ManaType::Green, 12)
        .build();
    let hulk = s.find_on_battlefield(P0, &SHE_HULK_JADE_DEFENDER).unwrap();
    let charm = s.find_on_battlefield_named(P1, "Test Charm").unwrap();
    let i = ability_index(&s, hulk, "Power-up");
    let after = resolve_top(
        &activate(
            &s,
            P0,
            hulk,
            i,
            vec![Target::Object(charm)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(after.find_on_battlefield_named(P1, "Test Charm").is_none());
    assert_eq!(after.power(hulk), Some(5));
    // Up to one: no target.
    let after = resolve_top(&activate(&s, P0, hulk, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(after.power(hulk), Some(5));
    assert!(after.find_on_battlefield_named(P1, "Test Charm").is_some());
}

/// Super Strength: "Enchanted creature gets +4/+4 and has trample and
/// ward {1}."
#[test]
fn super_strength_pumps_and_wards() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SUPER_STRENGTH, P0, &BEAR_CUB)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(6), Some(6)));
    assert!(s.has_keyword(bear, Keyword::Trample));
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggered");
    let s = pay(&resolve_top(&s), P1, None);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.stack.is_empty(), "the Bolt was countered");
}

/// The Thing, Ben Grimm: "Whenever one or more Heroes you control deal
/// damage to a player, put two +1/+1 counters on The Thing."
#[test]
fn the_thing_grows_once_when_heroes_hit_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                THE_THING_BEN_GRIMM,
                HERCULES_PRINCE_OF_POWER,
                SERPENT_SPECIALIST,
            ],
        )
        .build();
    let thing = s.find_on_battlefield(P0, &THE_THING_BEN_GRIMM).unwrap();
    let herc = s
        .find_on_battlefield(P0, &HERCULES_PRINCE_OF_POWER)
        .unwrap();
    let snake = s.find_on_battlefield(P0, &SERPENT_SPECIALIST).unwrap();
    let to_damage = |s: &GameState| {
        advance_until(s, |s| {
            !s.stack.is_empty() || s.turn.step == Step::EndOfCombat
        })
    };
    let s1 = to_damage(&attack(&s, P0, &[thing, herc], P1));
    assert_eq!(s1.stack.len(), 1, "one trigger for both Heroes");
    let s1 = resolve_top(&s1);
    assert_eq!(s1.power(thing), Some(9));
    let s2 = to_damage(&attack(&s, P0, &[snake], P1));
    assert!(s2.stack.is_empty(), "not a Hero");
    assert_eq!(s2.player(P1).life, 19);
}

/// Training Regimen: creatures you control with +1/+1 counters have
/// trample; at the beginning of combat on your turn, a +1/+1 counter on
/// target creature you control.
#[test]
fn training_regimen_counters_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAINING_REGIMEN, BEAR_CUB, LLANOWAR_ELVES])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(!s.has_keyword(elves, Keyword::Trample));
}

/// Squirrel tokens `player` controls.
fn green_group_squirrels(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Squirrel Token")
        .count()
}

/// The Unbeatable Squirrel Girl: a Squirrel as she enters, then X more
/// where X is the number of Squirrels you control (herself included).
#[test]
fn squirrel_girl_enters_with_a_squirrel_and_multiplies_them() {
    let s = Scenario::new()
        .hand(P0, &[THE_UNBEATABLE_SQUIRREL_GIRL])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_UNBEATABLE_SQUIRREL_GIRL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(green_group_squirrels(&s, P0), 1);
    let girl = s
        .find_on_battlefield(P0, &THE_UNBEATABLE_SQUIRREL_GIRL)
        .unwrap();
    let i = ability_index(&s, girl, "I LOVE Squirrels");
    let s = resolve_top(&activate(&s, P0, girl, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        green_group_squirrels(&s, P0),
        3,
        "she and one token: two more"
    );
}

/// The Unbeatable Squirrel Girl: a Squirrel whenever she attacks.
#[test]
fn squirrel_girl_attacks_with_a_squirrel() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_UNBEATABLE_SQUIRREL_GIRL])
        .build();
    let girl = s
        .find_on_battlefield(P0, &THE_UNBEATABLE_SQUIRREL_GIRL)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[girl], P1));
    assert_eq!(green_group_squirrels(&s, P0), 1);
}

/// Undercover Skrull: +2/+2 and all creature types with two or more
/// creature cards in your graveyard; "{T}: Add one mana of any color."
#[test]
fn undercover_skrull_blends_in_with_two_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERCOVER_SKRULL])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .build();
    let skrull = s.find_on_battlefield(P0, &UNDERCOVER_SKRULL).unwrap();
    assert_eq!(s.power(skrull), Some(1));
    assert!(!s.characteristics(skrull).unwrap().has_subtype("Elf"));
    let s2 = Scenario::new().graveyard(P0, &[LLANOWAR_ELVES]).add_to(&s);
    assert_eq!((s2.power(skrull), s2.toughness(skrull)), (Some(3), Some(3)));
    assert!(s2.characteristics(skrull).unwrap().has_subtype("Elf"));
    let i = s
        .abilities_of(skrull)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, skrull, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Wakandan Royal Guard: one +1/+1 counter on the target, two if it's
/// another Hero.
#[test]
fn wakandan_royal_guard_gives_heroes_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HERCULES_PRINCE_OF_POWER])
        .hand(P0, &[WAKANDAN_ROYAL_GUARD])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let herc = s
        .find_on_battlefield(P0, &HERCULES_PRINCE_OF_POWER)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAKANDAN_ROYAL_GUARD,
        vec![],
        Payment::from_pool(),
    ));
    let guard = s.find_on_battlefield(P0, &WAKANDAN_ROYAL_GUARD).unwrap();
    assert!(s.has_keyword(guard, Keyword::Vigilance));
    let target = |t: ObjectId| resolve_top(&choose_targets(&s, P0, vec![Target::Object(t)]));
    assert_eq!(target(herc).power(herc), Some(5), "another Hero: two");
    assert_eq!(target(bear).power(bear), Some(3), "not a Hero: one");
    assert_eq!(target(guard).power(guard), Some(5), "itself: one");
}

/// Doc Samson: counters you put on a permanent you control come with one
/// more of each kind (the entering counters of a permanent you cast too).
#[test]
fn doc_samson_adds_one_to_the_counters_you_put() {
    let pump = CardDefinition::instant(OracleId::new("test-pump"), "Test Pump", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::Named("shield".into()),
                count: Amount::Fixed(1),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[DOC_SAMSON_SUPER_PSYCHIATRIST, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, pump.clone())
        .card_in_hand(P0, pump)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand_named(P0, "Test Pump").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap(),
    );
    let o = s.object(bear).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 3);
    assert_eq!(o.counter(&CounterKind::Named("shield".into())), 2);
    // Not on a permanent an opponent controls.
    let card = s.find_in_hand_named(P0, "Test Pump").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Doc Samson: "{T}: Add X mana of any one color, where X is Doc Samson's
/// power."
#[test]
fn doc_samson_taps_for_mana_equal_to_his_power() {
    let s = Scenario::new()
        .battlefield(P0, &[DOC_SAMSON_SUPER_PSYCHIATRIST])
        .build();
    let doc = s
        .find_on_battlefield(P0, &DOC_SAMSON_SUPER_PSYCHIATRIST)
        .unwrap();
    let index = s
        .abilities_of(doc)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, doc, index, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
}

/// Shang-Chi, Master of Kung Fu: "You may activate abilities of creatures
/// you control as though those creatures had haste." (rule 302.6) and
/// "{T}: Add two mana of any one color. Spend this mana only to activate
/// abilities of creature sources." (rule 106.6)
#[test]
fn shang_chi_lets_new_creatures_tap_and_restricts_his_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SHANG_CHI_MASTER_OF_KUNG_FU, FOREST])
        .hand(P0, &[LLANOWAR_ELVES, GIANT_GROWTH])
        .build();
    let forest = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LLANOWAR_ELVES,
        vec![],
        Payment::tap(&forest),
    ));
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = activate(&s, P0, elves, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        1,
        "the new Elves tapped for mana"
    );

    // His mana can't pay for a spell.
    let s = Scenario::new()
        .battlefield(P0, &[SHANG_CHI_MASTER_OF_KUNG_FU, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let shang = s
        .find_on_battlefield(P0, &SHANG_CHI_MASTER_OF_KUNG_FU)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index_of_mana(&s, shang);
    let s = activate_for_mana(&s, P0, shang, index, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(
        try_cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "only for abilities of creature sources"
    );
}

/// The index of the object's first mana ability.
fn ability_index_of_mana(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

/// World War Hulk, chapter I: "The next red or green creature spell you
/// cast this turn can be cast without paying its mana cost."
#[test]
fn world_war_hulk_lets_the_next_red_or_green_creature_spell_be_cast_free() {
    let s = Scenario::new()
        .hand(
            P0,
            &[WORLD_WAR_HULK, LIGHTNING_BOLT, BEAR_CUB, LLANOWAR_ELVES],
        )
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &WORLD_WAR_HULK, vec![], Payment::from_pool()));
    let s = resolve_top(&s); // chapter I
    assert!(
        try_cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], free()).is_err(),
        "not a creature spell"
    );

    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], free()));

    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        try_cast(&s, P0, &LLANOWAR_ELVES, vec![], free()).is_err(),
        "only the next one"
    );
}

/// Chapter II: "Put three +1/+1 counters on target creature you control."
/// Chapter III: "Choose target creature you control. Until end of turn,
/// double its power and toughness and it gains trample."
#[test]
fn world_war_hulk_grows_a_creature_then_doubles_it() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[WORLD_WAR_HULK, BEAR_CUB])
            .library(P0, &[FOREST; 5])
            .library(P1, &[FOREST; 5])
            .step(Step::Draw),
    );
    let bear = g.s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    g.pass();
    g.pass();
    g.s = choose_targets(&g.s, P0, vec![Target::Object(bear)]);
    g.resolve_top();
    assert_eq!(
        g.s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3,
        "chapter II"
    );
    g.advance_to(3, Step::PrecombatMain);
    g.s = choose_targets(&g.s, P0, vec![Target::Object(bear)]);
    g.resolve_top();

    assert_eq!(g.s.power(bear), Some(10), "5/5 doubled");
    assert_eq!(g.s.toughness(bear), Some(10));
    assert!(g.s.has_keyword(bear, Keyword::Trample));
    assert!(
        g.s.find_on_battlefield(P0, &WORLD_WAR_HULK).is_none(),
        "sacrificed after chapter III"
    );
}

/// Powerful Broker: "{T}: For each kind of counter on target permanent or
/// player, give that permanent or player another counter of that kind.
/// Activate only as a sorcery."
#[test]
fn powerful_broker_gives_another_counter_of_each_kind() {
    let s = Scenario::new()
        .battlefield(P0, &[POWERFUL_BROKER])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::MinusOneMinusOne, 1)
        .build();
    let broker = s.find_on_battlefield(P0, &POWERFUL_BROKER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, broker, "For each kind of counter");
    let mut opponents_turn = s.clone();
    opponents_turn.turn.active_player = P1;
    let target = vec![Target::Object(bear)];
    assert!(
        activate(
            &opponents_turn,
            P0,
            broker,
            index,
            target.clone(),
            Payment::default()
        )
        .is_err(),
        "only as a sorcery"
    );
    let s = resolve_top(&activate(&s, P0, broker, index, target, Payment::default()).unwrap());
    assert!(s.object(broker).unwrap().tapped);
    // A second -1/-1 counter: the 2/2 Bear dies.
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

fn green_on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn green_resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn green_act(s: &GameState, action: GameAction) -> GameState {
    apply(s, action, &ApplyFlags::NONE).unwrap_or_else(|e| panic!("{e}"))
}

fn ant_mans_army_makes(choice: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ANT_MANS_ARMY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ANT_MANS_ARMY,
        vec![],
        Payment::from_pool(),
    )));
    option(&s, P0, choice)
}

/// Ant-Man's Army makes a Food or a Treasure, as you choose.
#[test]
fn ant_mans_army_makes_food_or_treasure() {
    let s = ant_mans_army_makes(0);
    assert!(s.find_on_battlefield(P0, &cards::token_ids::FOOD).is_some());
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::TREASURE)
            .is_none()
    );
    let s = ant_mans_army_makes(1);
    assert!(s.find_on_battlefield(P0, &cards::token_ids::FOOD).is_none());
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::TREASURE)
            .is_some()
    );
}

/// Call Damage Control returns up to two cards of the chosen types.
#[test]
fn call_damage_control_returns_two_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[BASILISK_COLLAR, BEAR_CUB, FOREST])
        .hand(P0, &[CALL_DAMAGE_CONTROL, CALL_DAMAGE_CONTROL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let collar = s.find_in_graveyard(P0, &BASILISK_COLLAR).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let card = s.find_in_hand(P0, &CALL_DAMAGE_CONTROL).unwrap();
    let wrong = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool())
            .modes(vec![0])
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(wrong.is_err(), "the artifact mode needs an artifact card");
    let s = resolve_top(&green_act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(collar), Target::Object(bear)])
            .payment(Payment::from_pool())
            .modes(vec![0, 1])
            .build(),
    ));
    assert!(s.find_in_hand(P0, &BASILISK_COLLAR).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let card = s.find_in_hand(P0, &CALL_DAMAGE_CONTROL).unwrap();
    let s = resolve_top(&green_act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(forest)])
            .payment(Payment::from_pool())
            .modes(vec![3])
            .build(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Claim the Kingdom: landfall grows a creature and adds a plan counter;
/// the fourth sacrifices it for an indestructible counter.
#[test]
fn claim_the_kingdom_plans_to_an_indestructible_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CLAIM_THE_KINGDOM, BEAR_CUB])
        .counters(P0, &CLAIM_THE_KINGDOM, CounterKind::Named("plan".into()), 2)
        .hand(P0, &[FOREST])
        .build();
    let bear = green_on_bf(&s, P0, &BEAR_CUB);
    let claim = green_on_bf(&s, P0, &CLAIM_THE_KINGDOM);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(
        s.object(claim)
            .unwrap()
            .counter(&CounterKind::Named("plan".into())),
        3
    );
    assert!(s.stack.is_empty(), "only the fourth counter sacrifices it");
    let s = Scenario::new()
        .battlefield(P0, &[CLAIM_THE_KINGDOM, BEAR_CUB])
        .counters(P0, &CLAIM_THE_KINGDOM, CounterKind::Named("plan".into()), 3)
        .hand(P0, &[FOREST])
        .build();
    let bear = green_on_bf(&s, P0, &BEAR_CUB);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1, "fourth plan counter");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &CLAIM_THE_KINGDOM).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

fn earths_mightiest_heroes_reveal(teamwork: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, SERRA_ANGEL])
        .library(
            P0,
            &[
                BEAR_CUB,
                SAVANNAH_LIONS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                ISLAND,
            ],
        )
        .hand(P0, &[EARTHS_MIGHTIEST_HEROES])
        .mana(P0, ManaType::Green, 6)
        .build();
    let angels = s.find_all_on_battlefield(P0, &SERRA_ANGEL);
    let payment = if teamwork {
        Payment {
            additional: vec![AdditionalCost::Teamwork(angels)],
            ..Payment::from_pool()
        }
    } else {
        Payment::from_pool()
    };
    resolve_top(&cast(&s, P0, &EARTHS_MIGHTIEST_HEROES, vec![], payment))
}

/// Earth's Mightiest Heroes puts one creature card from the top eight onto
/// the battlefield, the rest into the graveyard ...
#[test]
fn earths_mightiest_heroes_puts_one_creature() {
    let s = earths_mightiest_heroes_reveal(false);
    let bear = s.player(P0).library[0];
    let lions = s.player(P0).library[1];
    let two = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bear, lions],
        },
        &ApplyFlags::NONE,
    );
    assert!(two.is_err(), "one without teamwork");
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 8, "seven and the spell");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// ... any number with teamwork.
#[test]
fn earths_mightiest_heroes_with_teamwork_puts_them_all() {
    let s = earths_mightiest_heroes_reveal(true);
    let bear = s.player(P0).library[0];
    let lions = s.player(P0).library[1];
    let s = choose(&s, P0, vec![bear, lions]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 7);
}

/// Epic Fight, both modes: the doubled creature fights.
#[test]
fn epic_fight_doubles_then_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[EPIC_FIGHT, EPIC_FIGHT])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bear = green_on_bf(&s, P0, &BEAR_CUB);
    let angel = green_on_bf(&s, P1, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &EPIC_FIGHT).unwrap();
    let s = resolve_top(&green_act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool())
            .modes(vec![0])
            .build(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    let card = s.find_in_hand(P0, &EPIC_FIGHT).unwrap();
    let s = resolve_top(&green_act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Object(bear),
                Target::Object(bear),
                Target::Object(angel),
            ])
            .payment(Payment::from_pool())
            .modes(vec![0, 1])
            .build(),
    ));
    assert_eq!(s.power(bear), Some(8));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.object(bear).unwrap().damage, 4);
}

fn go_nuts_cast(teamwork: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GO_NUTS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = green_on_bf(&s, P0, &BEAR_CUB);
    let angel = green_on_bf(&s, P0, &SERRA_ANGEL);
    let lions = green_on_bf(&s, P1, &SAVANNAH_LIONS);
    let card = s.find_in_hand(P0, &GO_NUTS).unwrap();
    let action = if teamwork {
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Object(bear),
                Target::Object(bear),
                Target::Object(lions),
            ])
            .payment(Payment {
                additional: vec![AdditionalCost::Teamwork(vec![angel])],
                ..Payment::from_pool()
            })
            .modes(vec![0, 1])
            .build()
    } else {
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool())
            .mode(Some(0))
            .build()
    };
    (resolve_top(&green_act(&s, action)), bear)
}

/// Go Nuts!: one mode, or both with teamwork.
#[test]
fn go_nuts_grows_and_fights_with_teamwork() {
    let (s, bear) = go_nuts_cast(false);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    let (s, bear) = go_nuts_cast(true);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Guerrilla Gorilla: reach; sacrifice it to destroy a noncreature artifact
/// (not an artifact creature), only as a sorcery.
#[test]
fn guerrilla_gorilla_destroys_a_noncreature_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GUERRILLA_GORILLA])
        .battlefield(P1, &[BASILISK_COLLAR, MACHINESMITH_AUTOMATON])
        .build();
    let gorilla = green_on_bf(&s, P0, &GUERRILLA_GORILLA);
    let collar = green_on_bf(&s, P1, &BASILISK_COLLAR);
    let bot = green_on_bf(&s, P1, &MACHINESMITH_AUTOMATON);
    assert!(s.has_keyword(gorilla, Keyword::Reach));
    let i = ability_index(&s, gorilla, "Sacrifice this creature");
    assert!(
        activate(
            &s,
            P0,
            gorilla,
            i,
            vec![Target::Object(bot)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gorilla,
            i,
            vec![Target::Object(collar)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BASILISK_COLLAR).is_some());
    assert!(s.find_in_graveyard(P0, &GUERRILLA_GORILLA).is_some());
}

#[test]
fn guerrilla_gorilla_only_as_a_sorcery() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GUERRILLA_GORILLA])
        .battlefield(P1, &[BASILISK_COLLAR])
        .build();
    let gorilla = green_on_bf(&s, P0, &GUERRILLA_GORILLA);
    let collar = green_on_bf(&s, P1, &BASILISK_COLLAR);
    let i = ability_index(&s, gorilla, "Sacrifice this creature");
    assert!(
        activate(
            &s,
            P0,
            gorilla,
            i,
            vec![Target::Object(collar)],
            Payment::default()
        )
        .is_err()
    );
}

/// Hellcat returns once, bigger, with haste and no abilities: she doesn't
/// come back a second time.
#[test]
fn hellcat_returns_once_without_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLCAT_UNDYING_VIGILANTE])
        .hand(P0, &[LIGHTNING_STRIKE, LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let hellcat = green_on_bf(&s, P0, &HELLCAT_UNDYING_VIGILANTE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(hellcat)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "dies trigger");
    let s = resolve_top(&s);
    let hellcat = green_on_bf(&s, P0, &HELLCAT_UNDYING_VIGILANTE);
    assert_eq!(s.power(hellcat), Some(3));
    assert!(s.has_keyword(hellcat, Keyword::Haste));
    assert!(
        s.abilities_of(hellcat)
            .iter()
            .all(|a| !matches!(a, Ability::Triggered(_)))
    );
    let s = green_resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(hellcat)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &HELLCAT_UNDYING_VIGILANTE)
            .is_some()
    );
}
