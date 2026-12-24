//! Behaviour tests for the red Mystery Booster Commander (MBC) cards: each
//! test plays the card and checks the result against its Oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

#[test]
fn dragons_smile_steals_cards_and_casts_one_a_turn_for_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONS_SMILE, HILL_GIANT])
        .library(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST, ISLAND, SWAMP])
        .build();
    let smile = bf(&s, P0, &DRAGONS_SMILE);
    assert!(!s.is_creature(smile));
    let i = ability_index(&s, smile, "Crew");
    let crew = Payment {
        additional: vec![AdditionalCost::Tap(vec![bf(&s, P0, &HILL_GIANT)])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, smile, i, vec![], crew).unwrap());
    let s = resolve_top(&hit_unblocked(&s, smile));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P1).library.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    // Without the {0}, they cost their mana cost.
    let zero = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let angel = exiled(&s, &SERRA_ANGEL);
    assert!(cast_from(&s, P0, bears, vec![], Payment::default()).is_err());
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], zero()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(
        cast_from(&s, P0, bears, vec![], zero()).is_err(),
        "once a turn"
    );
    let s = act(&s, GameAction::play_land(P0, exiled(&s, &FOREST)).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "lands too");
}

#[test]
fn dragons_smile_works_only_on_your_turn() {
    // Misthollow Griffin may be cast from exile; Vedalken Orrery gives it
    // flash.
    let cast_for_zero = |active: PlayerId| {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[DRAGONS_SMILE, VEDALKEN_ORRERY])
            .exile(P0, &[MISTHOLLOW_GRIFFIN])
            .build();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let zero = Payment {
            alternative: Some(AlternativeCost::Allowed),
            ..Payment::default()
        };
        cast_from(&s, P0, exiled(&s, &MISTHOLLOW_GRIFFIN), vec![], zero)
    };
    assert!(cast_for_zero(P0).is_ok());
    assert!(cast_for_zero(P1).is_err());
}

#[test]
fn jabs_doubles_the_triggers_of_what_you_took() {
    // P1 gives P0 a Soul Warden; P0 has one of their own.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JABS_MISTRESS_OF_MOCKERY, SOUL_WARDEN])
        .battlefield(P1, &[SOUL_WARDEN])
        .hand(P1, &[HARMLESS_OFFERING, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 3)
        .mana(P1, ManaType::Green, 2)
        .build();
    let theirs = bf(&s, P1, &SOUL_WARDEN);
    let s = give_away(&s, P1, theirs);
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 3, "one for yours, two for theirs");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn joven_and_chandler_grow_with_broken_artifacts_and_borrow_them() {
    let s = Scenario::new()
        .battlefield(P0, &[JOVEN_AND_CHANDLER])
        .battlefield(P1, &[MANALITH, ORNITHOPTER])
        .battlefield_tapped(P1, &[BONESPLITTER])
        .hand(P0, &[SHATTER, SHATTER])
        .mana(P0, ManaType::Red, 7)
        .build();
    let thieves = bf(&s, P0, &JOVEN_AND_CHANDLER);
    let splitter = bf(&s, P1, &BONESPLITTER);
    let shatter = |s: &GameState, c: &OracleId| {
        let t = vec![Target::Object(bf(s, P1, c))];
        resolve_stack(&cast(s, P0, &SHATTER, t, Payment::from_pool()))
    };
    let s = shatter(&s, &MANALITH);
    assert_eq!(pt(&s, thieves), (6, 6));
    let s = shatter(&s, &ORNITHOPTER);
    assert_eq!(pt(&s, thieves), (6, 6), "mana value 0");
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &JOVEN_AND_CHANDLER,
            "Gain control",
            vec![Target::Object(splitter)],
        )
        .unwrap(),
    );
    let o = s.object(splitter).unwrap();
    assert!(o.controller == P0 && !o.tapped);
    assert!(s.has_keyword(splitter, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 1 && s.turn.step == Step::End);
    assert_eq!(s.object(splitter).unwrap().controller, P0);
}

/// Balefang: no player gains life, and the opponent gets a tapped Baneslayer
/// Angel, goaded for good, that Balefang is protected from.
#[test]
fn balefang_gives_them_a_goaded_baneslayer() {
    let s = pool_for(Scenario::new().turn(2), P0, "{3}{R}{R}")
        .hand(P0, &[BALEFANG_THE_UNSLAYABLE])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let pay = Payment::from_pool();
    let s = resolve_top(&cast(&s, P0, &BALEFANG_THE_UNSLAYABLE, vec![], pay));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let angel = bf(&s, P1, &BANESLAYER_ANGEL);
    let token = s.object(angel).unwrap();
    assert!(token.card.is_token && token.tapped);
    assert_eq!((pt(&s, angel), token.card.mana_value()), ((5, 5), 5));
    // Goaded on P1's next turn, and still on the one after P0's.
    let attacking = |s: &GameState, turn| {
        let s = advance_until(s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        assert_eq!(s.goaders(angel), vec![P0]);
        assert!(try_declare_attack(&s, P1, &[], P0).is_err());
        to_declare_blockers(&attack(&s, P1, &[angel], P0))
    };
    // Rule 702.16f: the Angel has protection from Demons.
    let s = attacking(&s, 3);
    let balefang = bf(&s, P0, &BALEFANG_THE_UNSLAYABLE);
    assert!(try_declare_blocks(&s, P0, &[(balefang, angel)]).is_err());
    // Its lifelink gains nothing.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!((s.player(P0).life, s.player(P1).life), (15, 20));
    attacking(&s, 5);
}

#[test]
fn the_unluckiest_planeswalker_makes_gremlins_with_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_UNLUCKIEST_PLANESWALKER, HILL_GIANT])
        .hand(P0, &[HOLY_STRENGTH, SAVANNAH_LIONS])
        .build();
    let walker = bf(&s, P0, &THE_UNLUCKIEST_PLANESWALKER);
    let mana = resolve_top(&activate(&s, P0, walker, 0, vec![], Payment::default()).unwrap());
    let mana = option(&mana, P0, 0);
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::White), 1);
    let lions = cast(&mana, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(lions.stack.len(), 1);
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let s = cast(&mana, P0, &HOLY_STRENGTH, vec![giant], Payment::from_pool());
    let s = resolve_top(&s);
    let gremlin = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let c = s.characteristics(gremlin).unwrap();
    assert_eq!(
        (c.name.as_str(), &c.colors[..]),
        ("Gremlin Token", &[Color::Red][..])
    );
    assert_eq!(pt(&s, gremlin), (1, 1));
}

#[test]
fn the_unluckiest_planeswalker_passes_curses_on() {
    let mut s = Scenario::new()
        .battlefield(
            P0,
            &[THE_UNLUCKIEST_PLANESWALKER, CURSE_OF_THE_PIERCED_HEART],
        )
        .battlefield(P1, &[CURSE_OF_THIRST])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P0, 9)
        .build();
    let walker = bf(&s, P0, &THE_UNLUCKIEST_PLANESWALKER);
    let mine = bf(&s, P0, &CURSE_OF_THE_PIERCED_HEART);
    let theirs = bf(&s, P1, &CURSE_OF_THIRST);
    for curse in [mine, theirs] {
        s.object_mut(curse).unwrap().attached_to_player = Some(P0);
    }
    let s = resolve_top(&activate(&s, P0, walker, 1, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2, "twice the one Aura you control");
    assert_eq!(s.player(P0).graveyard.len(), 3);
    for curse in [mine, theirs] {
        assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
    }
}

#[test]
fn matoc_exiles_a_card_for_exactly_two_damage() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[MATOC_LAVAMANCER, MOUNTAIN])
            .battlefield(P1, &[SERRA_ANGEL])
            .library(P0, &[FOREST, ISLAND, SWAMP])
            .hand(P0, &[SHOCK, LIGHTNING_BOLT])
            .graveyard(P0, &[FOREST, FOREST])
    };
    let s = plenty(base(), P0).build();
    let bolted = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(bolted.stack.is_empty(), "3 isn't exactly 2");
    let shocked = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(shocked.stack.len(), 1);
    let shocked = resolve_top(&shocked);
    let forest = exiled(&shocked, &FOREST);
    let played = act(&shocked, GameAction::play_land(P0, forest).build());
    assert_eq!(played.find_all_on_battlefield(P0, &FOREST).len(), 1);
    // Matoc's ability: two cards from the graveyard, any target but Matoc.
    let matoc = bf(&s, P0, &MATOC_LAVAMANCER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, matoc, "deals 2 damage to any other target");
    let cards = s.player(P0).graveyard.to_vec();
    let pay = || Payment {
        additional: cards.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, matoc, i, vec![Target::Object(matoc)], pay()).is_err());
    let s = activate(&s, P0, matoc, i, vec![Target::Object(angel)], pay()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.stack.len(), 1, "Matoc's own damage counts");
}

#[test]
fn chira_cashes_in_on_chance() {
    let base = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CHIRA_ALL_IN, GOBLIN_TEST_PILOT])
        .hand(P0, &[GOBLIN_LORE, FOREST, FOREST, SONIC_BURST])
        .library(P0, &[ISLAND; 6])
        .build();
    let size = |s: &GameState| pt(s, bf(s, P0, &CHIRA_ALL_IN)).0;
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token" && o.tapped)
            .count()
    };
    // Three cards discarded at random by one instruction: once.
    let s = resolve_stack(&play(&base, P0, &GOBLIN_LORE, vec![]));
    assert_eq!((size(&s), treasures(&s)), (4, 1));
    // A card discarded at random as a cost.
    let s = resolve_stack(&cast(
        &base,
        P0,
        &SONIC_BURST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((size(&s), treasures(&s)), (4, 1));
    // A target chosen at random (Chira among them).
    let pilot = bf(&base, P0, &GOBLIN_TEST_PILOT);
    let i = ability_index(&base, pilot, "chosen at random");
    let s = activate(&base, P0, pilot, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!((size(&s), treasures(&s)), (4, 1));
}
