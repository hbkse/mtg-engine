//! Behaviour tests for the white Avatar: The Last Airbender (TLA) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn airbent(sources: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Airbend),
        ..Payment::tap(sources)
    }
}

fn waterbent(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Waterbend(ids)],
        ..Payment::from_pool()
    }
}

fn quest() -> CounterKind {
    CounterKind::Named("quest".into())
}

/// Resolves the spell on top, answers its enter trigger's targets, and
/// resolves the trigger.
fn enters_targeting(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = resolve_top(s);
    let s = choose_targets(&s, P0, targets);
    resolve_top(&s)
}

// ----- The colourless Lessons printed with white ---------------------

/// Aang's Journey unkicked: search for a basic land card, put it into your
/// hand, and gain 2 life.
#[test]
fn aangs_journey_finds_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[AANGS_JOURNEY])
        .library(P0, &[BEAR_CUB, PLAINS, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &AANGS_JOURNEY, vec![], Payment::from_pool()));
    let island = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Island")
        .unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).life, 22);
}

/// Aang's Journey kicked: a basic land card and a Shrine card, both into
/// your hand, and 2 life. (Feldon's Cane shuffles a test Shrine from the
/// graveyard into the library first.)
#[test]
fn aangs_journey_kicked_finds_a_land_and_a_shrine() {
    let shrine = CardDefinition::enchantment(OracleId::new("test-shrine"), "Test Shrine", "{1}")
        .legendary()
        .with_subtypes(&["Shrine"]);
    let s = Scenario::new()
        .battlefield(P0, &[FELDONS_CANE])
        .battlefield(P0, &[PLAINS; 4])
        .card_in_graveyard(P0, shrine)
        .hand(P0, &[AANGS_JOURNEY])
        .library(P0, &[BEAR_CUB, PLAINS])
        .build();
    let cane = s.find_on_battlefield(P0, &FELDONS_CANE).unwrap();
    let s = resolve_top(&activate(&s, P0, cane, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).library.len(), 3);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &AANGS_JOURNEY, vec![], kicked(&plains)));
    let pick = |name: &str| {
        s.player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    let chosen = vec![pick("Test Shrine"), pick("Plains")];
    let s = choose(&s, P0, chosen);
    assert!(s.find_in_hand_named(P0, "Test Shrine").is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).life, 22);
}

/// Energybending: lands you control gain every basic land type until end of
/// turn (so a Plains taps for {U}); the opponent's lands don't. Draw a card.
#[test]
fn energybending_gives_lands_every_basic_type_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[ENERGYBENDING])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &ENERGYBENDING, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
    let types = s.characteristics(plains).unwrap().subtypes;
    for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        assert!(types.iter().any(|x| x == t), "missing {t}");
    }
    assert_eq!(s.characteristics(forest).unwrap().subtypes, vec!["Forest"]);
    // Rule 305.6: the Island type gives it "{T}: Add {U}".
    let blue = s
        .abilities_of(plains)
        .iter()
        .position(|a| format!("{a:?}").contains("Blue"))
        .expect("no {U} ability");
    let s = activate(&s, P0, plains, blue, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Zuko's Exile: exile target creature; its controller creates a Clue.
#[test]
fn zukos_exile_exiles_and_its_controller_gets_a_clue() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ZUKOS_EXILE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZUKOS_EXILE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
    assert!(s.find_on_battlefield_named(P1, "Clue Token").is_some());
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_none());
}

// ----- White -----------------------------------------------------------------

/// Aang, the Last Airbender: entering, it airbends up to one other target
/// nonland permanent.
#[test]
fn aang_the_last_airbender_airbends_as_he_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AANG_THE_LAST_AIRBENDER])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &AANG_THE_LAST_AIRBENDER,
        vec![],
        Payment::from_pool(),
    );
    let s = enters_targeting(&s, vec![Target::Object(angel)]);
    let angel = exiled(&s, &SERRA_ANGEL);
    assert!(s.object(angel).unwrap().airbent);
    let aang = s.find_on_battlefield(P0, &AANG_THE_LAST_AIRBENDER).unwrap();
    assert!(s.has_keyword(aang, Keyword::Flying));
}

/// "Up to one": Aang may enter airbending nothing.
#[test]
fn aang_the_last_airbender_may_airbend_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AANG_THE_LAST_AIRBENDER])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &AANG_THE_LAST_AIRBENDER,
        vec![],
        Payment::from_pool(),
    );
    let s = enters_targeting(&s, vec![]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.stack.is_empty());
}

/// Casting a Lesson spell gives Aang lifelink until end of turn; another
/// spell doesn't.
#[test]
fn aang_the_last_airbender_gains_lifelink_from_lessons() {
    let s = Scenario::new()
        .battlefield(P0, &[AANG_THE_LAST_AIRBENDER])
        .hand(P0, &[GIANT_GROWTH, ENERGYBENDING])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let aang = s.find_on_battlefield(P0, &AANG_THE_LAST_AIRBENDER).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(aang)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger for a non-Lesson spell");
    let s = resolve_top(&s);
    assert!(!s.has_keyword(aang, Keyword::Lifelink));
    let s = cast(&s, P0, &ENERGYBENDING, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(s.has_keyword(aang, Keyword::Lifelink));
}

/// Aang's Iceberg: flash; entering, it exiles up to one other target
/// nonland permanent until it leaves. Waterbend {3}: sacrifice it (the
/// permanent returns) and scry 2.
#[test]
fn aangs_iceberg_exiles_until_it_leaves_and_waterbends_away() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AANGS_ICEBERG])
        .library(P0, &[PLAINS, ISLAND])
        .mana(P0, ManaType::White, 3)
        .build();
    // Flash: cast on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &AANGS_ICEBERG, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
    // Waterbend {3}: tap the two creatures and pay {1}.
    let iceberg = s.find_on_battlefield(P0, &AANGS_ICEBERG).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let ability = ability_index(&s, iceberg, "Waterbend {3}");
    let s = activate(
        &s,
        P0,
        iceberg,
        ability,
        vec![],
        waterbent(vec![bear, elves]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &AANGS_ICEBERG).is_none());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "returned"
    );
    // If you do, scry 2.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Airbender Ascension: entering, it airbends up to one target creature;
/// each creature entering under your control adds a quest counter.
#[test]
fn airbender_ascension_airbends_and_counts_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AIRBENDER_ASCENSION, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &AIRBENDER_ASCENSION, vec![], Payment::from_pool());
    let s = enters_targeting(&s, vec![Target::Object(angel)]);
    assert!(s.object(exiled(&s, &SERRA_ANGEL)).unwrap().airbent);
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let ascension = s.find_on_battlefield(P0, &AIRBENDER_ASCENSION).unwrap();
    assert_eq!(s.object(ascension).unwrap().counter(&quest()), 1);
}

/// With four quest counters, at your end step it flickers up to one target
/// creature you control (a new object, its counters gone).
#[test]
fn airbender_ascension_flickers_at_four_quest_counters() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[AIRBENDER_ASCENSION, BEAR_CUB])
            .counters(P0, &AIRBENDER_ASCENSION, quest(), 4)
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1),
    );
    let bear = g.bf(P0, &BEAR_CUB);
    g.pass();
    g.pass();
    assert_eq!(g.s.turn.step, Step::End);
    g.s = choose_targets(&g.s, P0, vec![Target::Object(bear)]);
    g.resolve_top();
    let new_bear = g.bf(P0, &BEAR_CUB);
    assert_ne!(new_bear, bear);
    assert_eq!(
        g.s.object(new_bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    // The returning creature is a creature entering: another quest counter.
    g.resolve_top();
    let ascension = g.bf(P0, &AIRBENDER_ASCENSION);
    assert_eq!(g.s.object(ascension).unwrap().counter(&quest()), 5);
}

/// With three quest counters, nothing triggers at the end step.
#[test]
fn airbender_ascension_needs_four_quest_counters() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[AIRBENDER_ASCENSION, BEAR_CUB])
            .counters(P0, &AIRBENDER_ASCENSION, quest(), 3),
    );
    g.pass();
    g.pass();
    assert_eq!(g.s.turn.step, Step::End);
    assert!(g.s.pending.is_none());
    assert!(g.s.stack.is_empty());
}

/// Airbender's Reversal, first mode: destroy target attacking creature.
#[test]
fn airbenders_reversal_destroys_an_attacker() {
    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .step(Step::BeginningOfCombat)
            .battlefield(P0, &[PLAINS, PLAINS])
            .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
            .hand(P0, &[AIRBENDERS_REVERSAL]),
    );
    let plains = g.s.find_all_on_battlefield(P0, &PLAINS);
    g.pass();
    g.pass();
    let bear = g.bf(P1, &BEAR_CUB);
    let lions = g.bf(P1, &SAVANNAH_LIONS);
    g.attack(P1, &[bear], P0);
    g.pass();
    // A creature that isn't attacking isn't a legal target.
    let reversal = g.hand(P0, &AIRBENDERS_REVERSAL);
    g.rejected(
        GameAction::cast(P0, reversal)
            .targets(vec![Target::Object(lions)])
            .mode(Some(0))
            .payment(Payment::tap(&plains))
            .build(),
    );
    g.s = cast_mode(
        &g.s,
        P0,
        &AIRBENDERS_REVERSAL,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
        Some(0),
    );
    g.resolve_top();
    assert!(g.s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(g.s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Airbender's Reversal, second mode: airbend target creature you control.
#[test]
fn airbenders_reversal_airbends_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[AIRBENDERS_REVERSAL])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand(P0, &AIRBENDERS_REVERSAL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(lions)])
                .mode(Some(1))
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only a creature you control"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &AIRBENDERS_REVERSAL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.object(exiled(&s, &BEAR_CUB)).unwrap().airbent);
}

/// Airbending Lesson: "Airbend target nonland permanent. Draw a card.": the
/// opponent's creature is exiled, and its owner may cast it for {2}.
#[test]
fn airbending_lesson_airbends_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P1, &[SERRA_ANGEL, PLAINS, PLAINS])
        .hand(P0, &[AIRBENDING_LESSON])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIRBENDING_LESSON,
        vec![Target::Object(angel)],
        Payment::tap(&plains),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let angel = exiled(&s, &SERRA_ANGEL);
    assert!(s.object(angel).unwrap().airbent);
    // Its owner casts it for {2} on their turn.
    let mut g = Game { s };
    g.advance_to(2, Step::PrecombatMain);
    let s = g.s;
    let theirs = s.find_all_on_battlefield(P1, &PLAINS);
    let s = apply(
        &s,
        GameAction::cast(P1, angel)
            .payment(airbent(&theirs))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Appa, Steadfast Guardian: "When Appa enters, airbend any number of other
/// target nonland permanents you control. Whenever you cast a spell from
/// exile, create a 1/1 white Ally creature token."
#[test]
fn appa_airbends_your_permanents_and_rewards_casting_from_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 6])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[APPA_STEADFAST_GUARDIAN])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &APPA_STEADFAST_GUARDIAN,
        vec![],
        Payment::tap(&plains[..4]),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(
        s.find_on_battlefield(P0, &APPA_STEADFAST_GUARDIAN)
            .is_some()
    );
    let lions = exiled(&s, &SAVANNAH_LIONS);
    let s = cast_from(&s, P0, lions, vec![], airbent(&plains[4..])).unwrap();
    // The Ally trigger resolves first, then the Lions.
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield_named(P0, "Ally Token").is_some());
}

/// Resolves the stack until it's empty (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn allies(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Ally Token")
        .count()
}

/// Appa, Loyal Sky Bison entering, first mode: target creature you control
/// gains flying until end of turn.
#[test]
fn appa_loyal_sky_bison_enters_and_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[APPA_LOYAL_SKY_BISON])
        .mana(P0, ManaType::White, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &APPA_LOYAL_SKY_BISON,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Appa attacking, second mode: airbend another target nonland permanent
/// you control.
#[test]
fn appa_loyal_sky_bison_attacks_and_airbends_your_permanent() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield(P0, &[APPA_LOYAL_SKY_BISON, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS]),
    );
    g.pass();
    g.pass();
    let appa = g.bf(P0, &APPA_LOYAL_SKY_BISON);
    let bear = g.bf(P0, &BEAR_CUB);
    let lions = g.bf(P1, &SAVANNAH_LIONS);
    g.attack(P0, &[appa], P1);
    g.s = option(&g.s, P0, 1);
    // Only a permanent you control, and not Appa itself.
    for wrong in [lions, appa] {
        assert!(
            apply(
                &g.s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(wrong)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
    g.s = choose_targets(&g.s, P0, vec![Target::Object(bear)]);
    g.resolve_top();
    assert!(g.s.object(exiled(&g.s, &BEAR_CUB)).unwrap().airbent);
}

/// Avatar Enthusiasts: each other Ally entering under your control puts a
/// +1/+1 counter on it (Kyoshi Warriors and its Ally token: two); a
/// non-Ally doesn't.
#[test]
fn avatar_enthusiasts_grow_with_each_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[AVATAR_ENTHUSIASTS])
        .hand(P0, &[KYOSHI_WARRIORS, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let enthusiasts = s.find_on_battlefield(P0, &AVATAR_ENTHUSIASTS).unwrap();
    let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(
        s.object(enthusiasts)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let s = resolve_all(&cast(
        &s,
        P0,
        &KYOSHI_WARRIORS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(enthusiasts)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Avatar's Wrath: every creature but the chosen one is airbent; until
/// P0's next turn the opponent can't cast spells from outside their hand
/// (not even an airbent card); the Wrath exiles itself.
#[test]
fn avatars_wrath_airbends_the_rest_and_locks_casting_to_hands() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS, FOREST, FOREST, FOREST])
        .hand(P0, &[AVATARS_WRATH])
        .hand(P1, &[LLANOWAR_ELVES])
        .library(P0, &[PLAINS; 2])
        .library(P1, &[FOREST; 2])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVATARS_WRATH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.object(exiled(&s, &SERRA_ANGEL)).unwrap().airbent);
    assert!(s.object(exiled(&s, &SAVANNAH_LIONS)).unwrap().airbent);
    exiled(&s, &AVATARS_WRATH);
    assert!(s.player(P0).graveyard.is_empty());
    let mut g = Game { s };
    g.advance_to(2, Step::PrecombatMain);
    let lions = exiled(&g.s, &SAVANNAH_LIONS);
    let forests = g.s.find_all_on_battlefield(P1, &FOREST);
    let err = cast_from(&g.s, P1, lions, vec![], airbent(&forests[..2])).unwrap_err();
    assert!(err.to_string().contains("can't be cast"), "{err}");
    // From their hand is fine.
    let elves = g.hand(P1, &LLANOWAR_ELVES);
    g.act(
        GameAction::cast(P1, elves)
            .payment(Payment::tap(&forests[..1]))
            .build(),
    );
}

/// With no creature chosen, Avatar's Wrath airbends every creature.
#[test]
fn avatars_wrath_with_no_target_airbends_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AVATARS_WRATH])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &AVATARS_WRATH, vec![], Payment::from_pool()));
    assert!(s.object(exiled(&s, &BEAR_CUB)).unwrap().airbent);
    assert!(s.object(exiled(&s, &SERRA_ANGEL)).unwrap().airbent);
}

/// Compassionate Healer: becoming tapped (attacking), you gain 1 life and
/// scry 1.
#[test]
fn compassionate_healer_gains_and_scries_when_tapped() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield(P0, &[COMPASSIONATE_HEALER])
            .library(P0, &[PLAINS, ISLAND]),
    );
    g.pass();
    g.pass();
    let healer = g.bf(P0, &COMPASSIONATE_HEALER);
    g.attack(P0, &[healer], P1);
    g.resolve_top();
    assert_eq!(g.life(P0), 21);
    let top = g.s.player(P0).library[0];
    g.s = choose(&g.s, P0, vec![top]);
    assert_eq!(g.s.player(P0).library[1], top, "scried to the bottom");
}

/// Curious Farm Animals: {2}, sacrifice it: destroy up to one target
/// artifact or enchantment; dying, it gains you 3 life.
#[test]
fn curious_farm_animals_destroys_an_enchantment_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[CURIOUS_FARM_ANIMALS, BEAR_CUB])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let animals = s.find_on_battlefield(P0, &CURIOUS_FARM_ANIMALS).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let ability = ability_index(&s, animals, "Destroy up to one");
    let s = activate(
        &s,
        P0,
        animals,
        ability,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
}

/// With no target, the ability still sacrifices it (and it gains 3 life).
#[test]
fn curious_farm_animals_may_destroy_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[CURIOUS_FARM_ANIMALS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let animals = s.find_on_battlefield(P0, &CURIOUS_FARM_ANIMALS).unwrap();
    let ability = ability_index(&s, animals, "Destroy up to one");
    let s = activate(&s, P0, animals, ability, vec![], Payment::from_pool()).unwrap();
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &CURIOUS_FARM_ANIMALS).is_some());
}

/// Earth Kingdom Jailer: exiles an opponent's permanent of mana value 3 or
/// greater (not a smaller one) until the Jailer leaves.
#[test]
fn earth_kingdom_jailer_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[EARTH_KINGDOM_JAILER, AIRBENDERS_REVERSAL])
        .mana(P0, ManaType::White, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTH_KINGDOM_JAILER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "mana value 1"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    exiled(&s, &SERRA_ANGEL);
    // Airbend the Jailer away: the Angel comes back.
    let jailer = s.find_on_battlefield(P0, &EARTH_KINGDOM_JAILER).unwrap();
    let s = resolve_all(&cast_mode(
        &s,
        P0,
        &AIRBENDERS_REVERSAL,
        vec![Target::Object(jailer)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Earth Kingdom Protectors: sacrifice it: another target Ally you control
/// gains indestructible until end of turn (not a non-Ally).
#[test]
fn earth_kingdom_protectors_make_an_ally_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTH_KINGDOM_PROTECTORS, KYOSHI_WARRIORS, BEAR_CUB])
        .build();
    let protectors = s
        .find_on_battlefield(P0, &EARTH_KINGDOM_PROTECTORS)
        .unwrap();
    let warriors = s.find_on_battlefield(P0, &KYOSHI_WARRIORS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(protectors, Keyword::Vigilance));
    let ability = ability_index(&s, protectors, "Sacrifice this creature");
    assert!(
        activate(
            &s,
            P0,
            protectors,
            ability,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            protectors,
            ability,
            vec![Target::Object(warriors)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &EARTH_KINGDOM_PROTECTORS).is_some());
    assert!(s.has_keyword(warriors, Keyword::Indestructible));
}

/// Enter the Avatar State: until end of turn the creature is also an Avatar
/// with flying, first strike, lifelink and hexproof.
#[test]
fn enter_the_avatar_state_makes_an_avatar() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ENTER_THE_AVATAR_STATE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTER_THE_AVATAR_STATE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let types = s.characteristics(bear).unwrap().subtypes;
    assert!(types.iter().any(|t| t == "Avatar"));
    assert!(types.iter().any(|t| t == "Bear"));
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Lifelink,
        Keyword::Hexproof,
    ] {
        assert!(s.has_keyword(bear, k), "{k:?}");
    }
    let mut g = Game { s };
    g.advance_to(2, Step::Upkeep);
    assert!(!g.s.has_keyword(bear, Keyword::Flying));
    assert!(
        !g.s.characteristics(bear)
            .unwrap()
            .subtypes
            .iter()
            .any(|t| t == "Avatar")
    );
}

/// Fancy Footwork: untap two target creatures, each gets +2/+2.
#[test]
fn fancy_footwork_untaps_and_pumps_two() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FANCY_FOOTWORK])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FANCY_FOOTWORK,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bear).unwrap().tapped);
    assert!(!s.object(lions).unwrap().tapped);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
}

/// Fancy Footwork with one target.
#[test]
fn fancy_footwork_with_one_target() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[FANCY_FOOTWORK])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(try_cast(&s, P0, &FANCY_FOOTWORK, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &FANCY_FOOTWORK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!(s.power(bear), Some(4));
}

/// Gather the White Lotus: an Ally token for each Plains you control (not
/// the opponent's, not an Island), then scry 2.
#[test]
fn gather_the_white_lotus_makes_an_ally_per_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND])
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[GATHER_THE_WHITE_LOTUS])
        .library(P0, &[PLAINS, ISLAND])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GATHER_THE_WHITE_LOTUS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(allies(&s, P0), 3);
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Glider Kids: flying; entering, scry 1.
#[test]
fn glider_kids_scry_as_they_enter() {
    let s = Scenario::new()
        .hand(P0, &[GLIDER_KIDS])
        .library(P0, &[PLAINS, ISLAND])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GLIDER_KIDS,
        vec![],
        Payment::from_pool(),
    )));
    let kids = s.find_on_battlefield(P0, &GLIDER_KIDS).unwrap();
    assert!(s.has_keyword(kids, Keyword::Flying));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library[1], top);
}

/// Glider Staff: entering, it airbends up to one target creature; equipped
/// creature gets +1/+1 and has flying; equip {2}.
#[test]
fn glider_staff_airbends_then_equips() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GLIDER_STAFF])
        .mana(P0, ManaType::White, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &GLIDER_STAFF, vec![], Payment::from_pool());
    let s = enters_targeting(&s, vec![Target::Object(angel)]);
    assert!(s.object(exiled(&s, &SERRA_ANGEL)).unwrap().airbent);
    let staff = s.find_on_battlefield(P0, &GLIDER_STAFF).unwrap();
    let equip = s
        .abilities_of(staff)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            staff,
            equip,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Hakoda: you may cast Ally spells from the top of your library (not
/// others).
#[test]
fn hakoda_casts_allies_from_the_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[HAKODA_SELFLESS_COMMANDER])
        .library(P0, &[KYOSHI_WARRIORS, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let hakoda = s
        .find_on_battlefield(P0, &HAKODA_SELFLESS_COMMANDER)
        .unwrap();
    assert!(s.has_keyword(hakoda, Keyword::Vigilance));
    let warriors = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, warriors, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &KYOSHI_WARRIORS).is_some());
    let s = resolve_all(&s);
    let bear = s.player(P0).library[0];
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
}

/// Sacrifice Hakoda: creatures you control get +0/+5 and gain
/// indestructible until end of turn.
#[test]
fn hakoda_sacrifices_to_protect_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[HAKODA_SELFLESS_COMMANDER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let hakoda = s
        .find_on_battlefield(P0, &HAKODA_SELFLESS_COMMANDER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let ability = ability_index(&s, hakoda, "Sacrifice Hakoda");
    let s = resolve_top(&activate(&s, P0, hakoda, ability, vec![], Payment::default()).unwrap());
    assert!(
        s.find_in_graveyard(P0, &HAKODA_SELFLESS_COMMANDER)
            .is_some()
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(7)));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(s.toughness(lions), Some(1));
    assert!(!s.has_keyword(lions, Keyword::Indestructible));
}

/// Invasion Reinforcements: flash; entering, it makes a 1/1 Ally.
#[test]
fn invasion_reinforcements_flash_in_an_ally() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[INVASION_REINFORCEMENTS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &INVASION_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &INVASION_REINFORCEMENTS)
            .is_some()
    );
    assert_eq!(allies(&s, P0), 1);
}

/// Jeong Jeong's Deserters: entering, a +1/+1 counter on target creature.
#[test]
fn jeong_jeongs_deserters_put_a_counter() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[JEONG_JEONGS_DESERTERS])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &JEONG_JEONGS_DESERTERS,
        vec![],
        Payment::from_pool(),
    );
    let s = enters_targeting(&s, vec![Target::Object(lions)]);
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Kyoshi Warriors: entering, it makes a 1/1 Ally.
#[test]
fn kyoshi_warriors_make_an_ally() {
    let s = Scenario::new()
        .hand(P0, &[KYOSHI_WARRIORS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &KYOSHI_WARRIORS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(allies(&s, P0), 1);
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Passes priority until player 0 is asked for attackers, then attacks
/// player 1 with `attackers`.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

fn bolt(s: &GameState, target: ObjectId) -> GameState {
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    )
}

// ----- Master Piandao ---------------------------------------------------------

/// "Whenever Master Piandao attacks, look at the top four cards of your
/// library. You may reveal an Ally, Equipment, or Lesson card from among
/// them and put it into your hand. Put the rest on the bottom ..."
#[test]
fn master_piandao_finds_an_ally_or_lesson_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_PIANDAO])
        .library(
            P0,
            &[BEAR_CUB, AIRBENDING_LESSON, FOREST, GEYSER_LEAPER, ISLAND],
        )
        .build();
    let piandao = s.find_on_battlefield(P0, &MASTER_PIANDAO).unwrap();
    let s = resolve_top(&attack_with(&s, &[piandao]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let library = s.player(P0).library.clone();
    assert_eq!(candidates, vec![library[1], library[3]], "Lesson and Ally");
    let s = choose(&s, P0, vec![library[1]]);
    assert!(s.find_in_hand(P0, &AIRBENDING_LESSON).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Island"
    );
}

// ----- Momo, Friendly Flier ---------------------------------------------------

/// "The first non-Lemur creature spell with flying you cast during each of
/// your turns costs {1} less to cast. Whenever another creature you control
/// with flying enters, Momo gets +1/+1 until end of turn."
#[test]
fn momo_friendly_flier_discounts_the_first_flier_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[MOMO_FRIENDLY_FLIER])
        .hand(P0, &[SERRA_ANGEL, SERRA_ANGEL])
        .mana(P0, ManaType::White, 9)
        .build();
    let momo = s.find_on_battlefield(P0, &MOMO_FRIENDLY_FLIER).unwrap();
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert_eq!(
        s.player(P0).mana_pool.total(),
        5,
        "the first costs {{1}} less"
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "Momo's trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(momo), Some(2));
    // The second one pays full price.
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Not on an opponent's turn, and a creature without flying isn't cheaper.
#[test]
fn momo_friendly_flier_discounts_only_fliers_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MOMO_FRIENDLY_FLIER])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    assert!(
        try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_ok(),
        "{{W}} is its full cost"
    );
    let s = Scenario::new()
        .battlefield(P0, &[MOMO_FRIENDLY_FLIER])
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOMO_FRIENDLY_FLIER])
        .card_in_hand(P0, flash_flier())
        .mana(P0, ManaType::White, 2)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let flier = s.player(P0).hand[0];
    let s = cast_from(&s, P0, flier, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "full price on an opponent's turn"
    );
}

fn flash_flier() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-flash-flier"),
        "Test Flash Flier",
        "{1}{W}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
}

// ----- Momo, Playful Pet ------------------------------------------------------

fn momo_leaves(mode: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MOMO_PLAYFUL_PET, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let momo = s.find_on_battlefield(P0, &MOMO_PLAYFUL_PET).unwrap();
    let s = resolve_top(&bolt(&s, momo));
    assert!(
        matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "{:?}",
        s.pending
    );
    option(&s, P0, mode)
}

/// "When Momo leaves the battlefield, choose one — • Create a Food token."
#[test]
fn momo_playful_pet_leaves_a_food() {
    let s = resolve_top(&momo_leaves(0));
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// "• Put a +1/+1 counter on target creature you control."
#[test]
fn momo_playful_pet_leaves_a_counter() {
    let s = momo_leaves(1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
}

/// "• Scry 2."
#[test]
fn momo_playful_pet_leaves_a_scry() {
    let s = resolve_top(&momo_leaves(2));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.object(s.player(P0).library[2]).unwrap().card.name,
        "Forest"
    );
}

// ----- Rabaroo Troop ----------------------------------------------------------

/// "Landfall — Whenever a land you control enters, this creature gains
/// flying until end of turn and you gain 1 life."
#[test]
fn rabaroo_troop_flies_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[RABAROO_TROOP])
        .hand(P0, &[PLAINS])
        .build();
    let troop = s.find_on_battlefield(P0, &RABAROO_TROOP).unwrap();
    assert!(!s.has_keyword(troop, Keyword::Flying));
    let s = resolve_top(&play_land(&s, P0, &PLAINS));
    assert!(s.has_keyword(troop, Keyword::Flying));
    assert_eq!(s.player(P0).life, 21);
}

/// "Plainscycling {2}".
#[test]
fn rabaroo_troop_plainscycles() {
    let s = Scenario::new()
        .hand(P0, &[RABAROO_TROOP])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let troop = s.find_in_hand(P0, &RABAROO_TROOP).unwrap();
    let index = s
        .abilities_of(troop)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, troop, index, vec![], Payment::from_pool()).unwrap());
    let plains = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Plains");
    let s = match plains {
        Some(p) if s.pending.is_some() => choose(&s, P0, vec![p]),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &RABAROO_TROOP).is_some());
}

// ----- Razor Rings ------------------------------------------------------------

/// "Razor Rings deals 4 damage to target attacking or blocking creature.
/// You gain life equal to the excess damage dealt this way."
#[test]
fn razor_rings_gains_the_excess_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS])
        .hand(P0, &[RAZOR_RINGS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(
        try_cast(
            &s,
            P0,
            &RAZOR_RINGS,
            vec![Target::Object(bear)],
            Payment::tap(&plains)
        )
        .is_err(),
        "not in combat"
    );
    let s = attack_with(&s, &[bear]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAZOR_RINGS,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 22, "2 excess damage");
}

// ----- Sandbenders' Storm -----------------------------------------------------

/// "• Destroy target creature with power 4 or greater."
#[test]
fn sandbenders_storm_destroys_a_big_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[SANDBENDERS_STORM])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &SANDBENDERS_STORM).unwrap();
    let small = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool())
            .mode(Some(0))
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(small.is_err(), "power 2 is too small");
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SANDBENDERS_STORM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// "• Earthbend 3."
#[test]
fn sandbenders_storm_earthbends_three() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[SANDBENDERS_STORM])
        .mana(P0, ManaType::White, 4)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SANDBENDERS_STORM,
        vec![Target::Object(plains)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.is_creature(plains));
    assert_eq!(s.power(plains), Some(3));
    assert!(s.has_keyword(plains, Keyword::Haste));
}

// ----- South Pole Voyager -----------------------------------------------------

/// "Whenever this creature or another Ally you control enters, you gain 1
/// life. If this is the second time this ability has resolved this turn,
/// draw a card."
#[test]
fn south_pole_voyager_gains_life_and_draws_the_second_time() {
    let s = Scenario::new()
        .hand(
            P0,
            &[SOUTH_POLE_VOYAGER, MOMO_FRIENDLY_FLIER, SAVANNAH_LIONS],
        )
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUTH_POLE_VOYAGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 2, "no draw the first time");
    // A non-Ally doesn't trigger it.
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMO_FRIENDLY_FLIER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1, "drew the second time");
}

// ----- Southern Air Temple ----------------------------------------------------

fn test_shrine() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-shrine"), "Test Shrine", "{W}")
        .legendary()
        .with_subtypes(&["Shrine"])
}

/// "When Southern Air Temple enters, put X +1/+1 counters on each creature
/// you control, where X is the number of Shrines you control."
#[test]
fn southern_air_temple_counts_shrines_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .permanent(P0, test_shrine())
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SOUTHERN_AIR_TEMPLE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUTHERN_AIR_TEMPLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(plus_counters(&s, bear), 2);
    assert_eq!(plus_counters(&s, lions), 2);
    assert_eq!(plus_counters(&s, angel), 0);
}

/// "Whenever another Shrine you control enters, put a +1/+1 counter on each
/// creature you control."
#[test]
fn southern_air_temple_rewards_another_shrine() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUTHERN_AIR_TEMPLE, BEAR_CUB])
        .card_in_hand(P0, test_shrine())
        .mana(P0, ManaType::White, 1)
        .build();
    let shrine = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, shrine, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, bear), 1);
}

// ----- Suki, Courageous Rescuer -----------------------------------------------

/// "Other creatures you control get +1/+0. Whenever another permanent you
/// control leaves the battlefield during your turn, create a 1/1 white Ally
/// creature token. This ability triggers only once each turn."
#[test]
fn suki_makes_an_ally_once_each_of_your_turns() {
    let s = Scenario::new()
        .battlefield(P0, &[SUKI_COURAGEOUS_RESCUER, BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let suki = s.find_on_battlefield(P0, &SUKI_COURAGEOUS_RESCUER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(suki), Some(2), "only the others");
    let s = resolve_top(&bolt(&s, bear));
    assert_eq!(s.stack.len(), 1, "Suki's trigger");
    let s = resolve_top(&s);
    let ally = s.find_on_battlefield_named(P0, "Ally Token").unwrap();
    assert_eq!(s.power(ally), Some(2));
    let s = resolve_top(&bolt(&s, lions));
    assert!(s.stack.is_empty(), "only once each turn");
}

/// Not during an opponent's turn.
#[test]
fn suki_doesnt_trigger_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SUKI_COURAGEOUS_RESCUER, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&bolt(&s, bear));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield_named(P0, "Ally Token").is_none());
}

// ----- Team Avatar ------------------------------------------------------------

/// "Whenever a creature you control attacks alone, it gets +X/+X until end
/// of turn, where X is the number of creatures you control."
#[test]
fn team_avatar_pumps_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[TEAM_AVATAR, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack_with(&s, &[bear]));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
}

/// Two attackers: no trigger.
#[test]
fn team_avatar_ignores_a_group_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[TEAM_AVATAR, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_with(&s, &[bear, lions]);
    assert!(s.stack.is_empty());
}

/// "{2}{W}, Discard this card: It deals damage equal to the number of
/// creatures you control to target creature."
#[test]
fn team_avatar_is_discarded_to_deal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, MOMO_PLAYFUL_PET])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TEAM_AVATAR])
        .mana(P0, ManaType::White, 3)
        .build();
    let team = s.find_in_hand(P0, &TEAM_AVATAR).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, team, "Discard this card");
    let s = activate(
        &s,
        P0,
        team,
        index,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &TEAM_AVATAR).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

// ----- United Front -----------------------------------------------------------

/// "Create X 1/1 white Ally creature tokens, then put a +1/+1 counter on
/// each creature you control."
#[test]
fn united_front_makes_allies_and_counters_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[UNITED_FRONT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &UNITED_FRONT,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let allies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Ally Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(allies.len(), 2);
    assert!(allies.iter().all(|a| plus_counters(&s, *a) == 1));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 0);
}

// ----- Vengeful Villagers -----------------------------------------------------

fn villagers_attack() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[VENGEFUL_VILLAGERS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let villagers = s.find_on_battlefield(P0, &VENGEFUL_VILLAGERS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack_with(&s, &[villagers]);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    (s, bear, angel)
}

/// "Whenever this creature attacks, choose target creature an opponent
/// controls. Tap it, then you may sacrifice an artifact or creature. If you
/// do, put a stun counter on the chosen creature."
#[test]
fn vengeful_villagers_tap_and_stun_for_a_sacrifice() {
    let (s, bear, angel) = villagers_attack();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        1
    );
}

/// Declining the sacrifice: tapped, no stun counter.
#[test]
fn vengeful_villagers_only_tap_without_a_sacrifice() {
    let (s, _, angel) = villagers_attack();
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        0
    );
}

// ----- Water Tribe Captain ----------------------------------------------------

/// "{5}: Creatures you control get +1/+1 until end of turn."
#[test]
fn water_tribe_captain_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[WATER_TRIBE_CAPTAIN, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let captain = s.find_on_battlefield(P0, &WATER_TRIBE_CAPTAIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, captain, "Creatures you control");
    let s = resolve_top(&activate(&s, P0, captain, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(captain), Some(4));
    assert_eq!(s.toughness(bear), Some(3));
    assert_eq!(s.power(lions), Some(2));
}

// ----- Water Tribe Rallier ----------------------------------------------------

/// "Waterbend {5}: Look at the top four cards of your library. You may
/// reveal a creature card with power 3 or less from among them and put it
/// into your hand."
#[test]
fn water_tribe_rallier_finds_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WATER_TRIBE_RALLIER, BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, FOREST, SAVANNAH_LIONS, ISLAND, PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let rallier = s.find_on_battlefield(P0, &WATER_TRIBE_RALLIER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, rallier, "Waterbend {5}");
    let payment = Payment {
        additional: vec![AdditionalCost::Waterbend(vec![rallier, bear])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, rallier, index, vec![], payment).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let lions = s.player(P0).library[2];
    assert_eq!(candidates, vec![lions], "the Angel's power is too high");
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Plains"
    );
}

// ----- Yip Yip! ---------------------------------------------------------------

/// "Target creature you control gets +2/+2 until end of turn. If that
/// creature is an Ally, it also gains flying until end of turn."
#[test]
fn yip_yip_gives_an_ally_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUTH_POLE_VOYAGER])
        .hand(P0, &[YIP_YIP])
        .mana(P0, ManaType::White, 1)
        .build();
    let voyager = s.find_on_battlefield(P0, &SOUTH_POLE_VOYAGER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YIP_YIP,
        vec![Target::Object(voyager)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(voyager), Some(4));
    assert!(s.has_keyword(voyager, Keyword::Flying));
}

/// A non-Ally only gets +2/+2.
#[test]
fn yip_yip_pumps_a_non_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[YIP_YIP])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YIP_YIP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.toughness(bear), Some(4));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// Destined Confrontation: "Each player chooses any number of creatures
/// they control with total power 4 or less, then sacrifices all other
/// creatures they control."
#[test]
fn destined_confrontation_each_player_keeps_total_power_four() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[DESTINED_CONFRONTATION])
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESTINED_CONFRONTATION,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears[0], bears[1], lions]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "total power 5"
    );
    let s = choose(&s, P0, bears.clone());
    let s = choose(
        &s,
        P1,
        vec![s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap()],
    );
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 2);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Path to Redemption: "Enchanted creature can't attack or block"; "{5},
/// Sacrifice this Aura: Exile enchanted creature. Create a 1/1 white Ally
/// creature token. Activate only during your turn."
#[test]
fn path_to_redemption_exiles_the_creature_and_makes_an_ally() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 5)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &PATH_TO_REDEMPTION, P1, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.cant_attack(bear) && s.cant_block(bear));
    let aura = s.find_on_battlefield(P0, &PATH_TO_REDEMPTION).unwrap();
    let index = ability_index(&s, aura, "Sacrifice this Aura");
    let mut opponents_turn = s.clone();
    opponents_turn.turn.active_player = P1;
    assert!(
        activate(
            &opponents_turn,
            P0,
            aura,
            index,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "only during your turn"
    );
    let s = resolve_top(&activate(&s, P0, aura, index, vec![], Payment::from_pool()).unwrap());
    exiled(&s, &BEAR_CUB);
    assert!(s.find_on_battlefield_named(P0, "Ally Token").is_some());
}

/// The Legend of Yangchen, chapter I: "Starting with you, each player
/// chooses up to one permanent with mana value 3 or greater from among
/// permanents your opponents control. Exile those permanents."
#[test]
fn the_legend_of_yangchen_exiles_what_each_player_chose() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[THE_LEGEND_OF_YANGCHEN_AVATAR_YANGCHEN])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[FIRESHRIEKER, SERRA_ANGEL, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_LEGEND_OF_YANGCHEN_AVATAR_YANGCHEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let shrieker = s.find_on_battlefield(P1, &FIRESHRIEKER).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => {
            let mut candidates = candidates.clone();
            candidates.sort();
            let mut expected = vec![angel, shrieker];
            expected.sort();
            assert_eq!(candidates, expected, "not the Bear, nor your own Angel");
        }
        other => panic!("you choose first: {other:?}"),
    }
    let s = choose(&s, P0, vec![angel]);
    let s = choose(&s, P1, vec![shrieker]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &FIRESHRIEKER).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// The Legend of Yangchen, chapter III: "Exile this Saga, then return it to
/// the battlefield transformed under your control": Avatar Yangchen, a 4/5
/// flier.
#[test]
fn the_legend_of_yangchen_becomes_avatar_yangchen() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[THE_LEGEND_OF_YANGCHEN_AVATAR_YANGCHEN])
            .counters(
                P0,
                &THE_LEGEND_OF_YANGCHEN_AVATAR_YANGCHEN,
                CounterKind::lore(),
                1,
            )
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    g.resolve_top();
    let avatar =
        g.s.find_on_battlefield(P0, &THE_LEGEND_OF_YANGCHEN_AVATAR_YANGCHEN)
            .unwrap();
    assert_eq!(face_name(&g.s, avatar), "Avatar Yangchen");
    assert_eq!(g.s.power(avatar), Some(4));
    assert!(g.s.has_keyword(avatar, Keyword::Flying));
}
