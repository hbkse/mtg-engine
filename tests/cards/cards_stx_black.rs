//! Strixhaven: School of Mages (STX): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Mage Hunter -----------------------------------------------------------------------

/// Mage Hunter: the opponent loses 1 life for casting Lava Spike, for
/// casting Fork and for Fork's copy (rule 707.10).
#[test]
fn mage_hunter_punishes_casting_and_copying() {
    let s = Scenario::new()
        .battlefield(P1, &[MAGE_HUNTER])
        .mana(P0, ManaType::Red, 3)
        .hand(P0, &[LAVA_SPIKE, FORK])
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    let spike = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &FORK,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
}

/// Its controller's own spells don't trigger it.
#[test]
fn mage_hunter_ignores_its_controllers_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGE_HUNTER])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LAVA_SPIKE])
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
}

// ----- Eyetwitch -------------------------------------------------------------------------

/// Eyetwitch: when it dies, its controller learns; with an empty hand, a
/// Lesson from outside the game (rule 701.48a).
#[test]
fn eyetwitch_learns_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[EYETWITCH])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .sideboard(P0, &[REDIRECT_LIGHTNING])
        .build();
    let twitch = s.find_on_battlefield(P0, &EYETWITCH).unwrap();
    assert!(s.has_keyword(twitch, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(twitch)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &REDIRECT_LIGHTNING).is_some());
}

fn hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

/// Arrogant Poet: "Whenever this creature attacks, you may pay 2 life. If you
/// do, it gains flying until end of turn."
#[test]
fn arrogant_poet_may_pay_two_life_for_flying() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[ARROGANT_POET])
            .step(Step::DeclareAttackers)
            .build();
        let poet = s.find_on_battlefield(P0, &ARROGANT_POET).unwrap();
        let s = attack(&s, P0, &[poet], P1);
        let s = resolve_top(&s);
        let s = crate::common::pay(
            &s,
            P0,
            if pay_it {
                Some(Payment::default())
            } else {
                None
            },
        );
        assert_eq!(s.has_keyword(poet, Keyword::Flying), pay_it);
        assert_eq!(s.player(P0).life, if pay_it { 18 } else { 20 });
    }
}

/// Baleful Mastery.
#[test]
fn baleful_mastery_exiles_a_creature_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[BALEFUL_MASTERY])
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BALEFUL_MASTERY,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALEFUL_MASTERY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.player(P1).hand.len(), 0, "full price: no card for them");
}

#[test]
fn baleful_mastery_for_two_gives_an_opponent_a_card() {
    let s = Scenario::new()
        .hand(P0, &[BALEFUL_MASTERY])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &BALEFUL_MASTERY).unwrap();
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(angel)], alt).unwrap());
    exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Brackish Trudge.
#[test]
fn brackish_trudge_enters_tapped_and_returns_after_you_gain_life() {
    let s = Scenario::new()
        .hand(P0, &[BRACKISH_TRUDGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRACKISH_TRUDGE,
        vec![],
        Payment::from_pool(),
    ));
    let trudge = s.find_on_battlefield(P0, &BRACKISH_TRUDGE).unwrap();
    assert!(s.object(trudge).unwrap().tapped);
}

#[test]
fn brackish_trudge_returns_from_the_graveyard_only_if_you_gained_life_this_turn() {
    let s = Scenario::new()
        .graveyard(P0, &[BRACKISH_TRUDGE])
        .battlefield(P0, &[GOLDEN_EGG])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let trudge = s.find_in_graveyard(P0, &BRACKISH_TRUDGE).unwrap();
    let egg = s.find_on_battlefield(P0, &GOLDEN_EGG).unwrap();
    let index = ability_index(&s, trudge, "Return this card");
    assert!(
        activate(&s, P0, trudge, index, vec![], Payment::from_pool()).is_err(),
        "no life gained yet"
    );
    let life = ability_index(&s, egg, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, egg, life, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, trudge, index, vec![], Payment::from_pool()).unwrap());
    assert!(hand_has(&s, P0, &BRACKISH_TRUDGE));
}

/// Callous Bloodmage.
#[test]
fn callous_bloodmage_makes_a_pest_draws_or_exiles_a_graveyard() {
    let build = || {
        Scenario::new()
            .hand(P0, &[CALLOUS_BLOODMAGE])
            .graveyard(P1, &[OPT, BEAR_CUB])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    // Mode 1: a Pest.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &CALLOUS_BLOODMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    let pest = s.find_on_battlefield_named(P0, "Pest Token").unwrap();
    assert_eq!((s.power(pest), s.toughness(pest)), (Some(1), Some(1)));
    // Mode 2: draw a card and lose 1 life.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &CALLOUS_BLOODMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
    // Mode 3: exile target player's graveyard.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &CALLOUS_BLOODMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 2);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.player(P1).graveyard.is_empty());
}

/// Confront the Past.
#[test]
fn confront_the_past_returns_a_planeswalker_card_with_mana_value_x_or_less() {
    let s = Scenario::new()
        .hand(P0, &[CONFRONT_THE_PAST])
        .graveyard(P0, &[ROWAN_FEARLESS_SPARKMAGE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let rowan = s.find_in_graveyard(P0, &ROWAN_FEARLESS_SPARKMAGE).unwrap();
    let card = s.find_in_hand(P0, &CONFRONT_THE_PAST).unwrap();
    let go = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .mode(Some(0))
                .x(x)
                .targets(vec![Target::Object(rowan)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(4).is_err(), "mana value 5 needs X of 5");
    let s = resolve_top(&go(5).unwrap());
    assert!(
        s.find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
            .is_some()
    );
}

#[test]
fn confront_the_past_removes_twice_x_loyalty_from_an_opposing_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[CONFRONT_THE_PAST])
        .battlefield(P1, &[ROWAN_FEARLESS_SPARKMAGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let rowan = s
        .find_on_battlefield(P1, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    let card = s.find_in_hand(P0, &CONFRONT_THE_PAST).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .mode(Some(1))
            .x(2)
            .targets(vec![Target::Object(rowan)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.object(rowan).unwrap().counter(&CounterKind::Loyalty), 1);
}

/// Crushing Disappointment: "Each player loses 2 life. You draw two cards."
#[test]
fn crushing_disappointment_drains_everyone_and_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[CRUSHING_DISAPPOINTMENT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRUSHING_DISAPPOINTMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Essence Infusion.
#[test]
fn essence_infusion_adds_two_counters_and_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[ESSENCE_INFUSION])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ESSENCE_INFUSION,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(4));
    assert!(s.has_keyword(cub, Keyword::Lifelink));
}

/// Flunk: "-X/-X, where X is 7 minus the number of cards in that creature's
/// controller's hand."
#[test]
fn flunk_shrinks_by_seven_minus_its_controllers_hand() {
    for (hand, dies) in [(3usize, true), (5, false)] {
        let s = Scenario::new()
            .hand(P0, &[FLUNK])
            .battlefield(P1, &[SERRA_ANGEL])
            .unknown_hand(P1, hand)
            .mana(P0, ManaType::Black, 2)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FLUNK,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert_eq!(
            s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
            dies,
            "{hand} cards"
        );
        if !dies {
            assert_eq!(s.power(angel), Some(2));
        }
    }
}

/// Flunk on a creature whose controller has nine cards in hand: X would be
/// -2, so it's 0 (rule 107.1b).
#[test]
fn flunk_never_grows_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[FLUNK])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_hand(P1, 9)
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLUNK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
}

/// Go Blank: "Target player discards two cards. Then exile that player's graveyard."
#[test]
fn go_blank_discards_two_then_exiles_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GO_BLANK])
        .hand(P1, &[ISLAND, FOREST, MOUNTAIN])
        .graveyard(P1, &[OPT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_BLANK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![island, forest]);
    assert!(
        s.player(P1).graveyard.is_empty(),
        "the discards are exiled too"
    );
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Hunt for Specimens: a Pest and learn.
#[test]
fn hunt_for_specimens_makes_a_pest_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[HUNT_FOR_SPECIMENS])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNT_FOR_SPECIMENS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Pest Token").is_some());
    let s = option(&s, P0, 0);
    assert!(hand_has(&s, P0, &EXPANDED_ANATOMY));
}

/// Lash of Malice: +2/-2.
#[test]
fn lash_of_malice_gives_plus_two_minus_two() {
    let s = Scenario::new()
        .hand(P0, &[LASH_OF_MALICE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LASH_OF_MALICE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(6), Some(2)));
}

/// Leech Fanatic: lifelink during your turn only.
#[test]
fn leech_fanatic_has_lifelink_only_on_your_turn() {
    let mine = Scenario::new().battlefield(P0, &[LEECH_FANATIC]).build();
    let fanatic = mine.find_on_battlefield(P0, &LEECH_FANATIC).unwrap();
    assert!(mine.has_keyword(fanatic, Keyword::Lifelink));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LEECH_FANATIC])
        .build();
    let fanatic = theirs.find_on_battlefield(P0, &LEECH_FANATIC).unwrap();
    assert!(!theirs.has_keyword(fanatic, Keyword::Lifelink));
}

/// Mage Hunters' Onslaught.
#[test]
fn mage_hunters_onslaught_destroys_and_punishes_blocking_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[MAGE_HUNTERS_ONSLAUGHT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGE_HUNTERS_ONSLAUGHT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, lions, cub);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.player(P1).life, 19, "its controller loses 1 life");
}

/// Necrotic Fumes.
#[test]
fn necrotic_fumes_exiles_one_of_your_creatures_as_a_cost() {
    let s = Scenario::new()
        .hand(P0, &[NECROTIC_FUMES])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(cub)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &NECROTIC_FUMES,
        vec![Target::Object(angel)],
        pay,
    ));
    exiled(&s, &BEAR_CUB);
    exiled(&s, &SERRA_ANGEL);
}

/// Novice Dissector.
#[test]
fn novice_dissector_sacrifices_another_creature_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[NOVICE_DISSECTOR, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let dissector = s.find_on_battlefield(P0, &NOVICE_DISSECTOR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, dissector, "Put a +1/+1 counter");
    let sac = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            dissector,
            index,
            vec![Target::Object(dissector)],
            sac(dissector)
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dissector,
            index,
            vec![Target::Object(dissector)],
            sac(cub),
        )
        .unwrap(),
    );
    assert_eq!(s.power(dissector), Some(4));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Oriq Loremage.
#[test]
fn oriq_loremage_mills_a_card_and_grows_on_an_instant_or_sorcery() {
    for (card, grows) in [(LIGHTNING_BOLT, true), (BEAR_CUB, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ORIQ_LOREMAGE])
            .library(P0, &[ISLAND, card.clone()])
            .build();
        let loremage = s.find_on_battlefield(P0, &ORIQ_LOREMAGE).unwrap();
        let index = ability_index(&s, loremage, "Search your library");
        let s =
            resolve_top(&activate(&s, P0, loremage, index, vec![], Payment::default()).unwrap());
        let found = find_in_library(&s, P0, &card).unwrap();
        let s = choose(&s, P0, vec![found]);
        assert!(s.find_in_graveyard(P0, &card).is_some());
        assert_eq!(s.power(loremage), Some(if grows { 4 } else { 3 }));
    }
}

/// Poet's Quill.
#[test]
fn poets_quill_learns_and_equips_for_plus_one_plus_one_and_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[POETS_QUILL])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &POETS_QUILL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(hand_has(&s, P0, &EXPANDED_ANATOMY));
    let quill = s.find_on_battlefield(P0, &POETS_QUILL).unwrap();
    let _ = quill;
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &POETS_QUILL, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Lifelink));
}

/// Professor Onyx.
#[test]
fn professor_onyx_drains_two_on_magecraft() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSOR_ONYX])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a creature spell: no trigger");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        s.player(P1).life,
        15,
        "3 from the Bolt and 2 from magecraft"
    );
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn professor_onyx_plus_one_loots_the_top_three() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSOR_ONYX])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL, FOREST])
        .build();
    let onyx = s.find_on_battlefield(P0, &PROFESSOR_ONYX).unwrap();
    let index = ability_index(&s, onyx, "Look at the top three");
    let s = resolve_top(&activate(&s, P0, onyx, index, vec![], Payment::default()).unwrap());
    let angel = s.player(P0).library[2];
    let s = choose(&s, P0, vec![angel]);
    assert!(hand_has(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn professor_onyx_minus_three_sacrifices_the_greatest_power_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSOR_ONYX, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let onyx = s.find_on_battlefield(P0, &PROFESSOR_ONYX).unwrap();
    let index = ability_index(&s, onyx, "sacrifices a creature");
    let s = resolve_top(&activate(&s, P0, onyx, index, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
        "only opponents"
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn professor_onyx_minus_eight_makes_them_discard_or_lose_three_seven_times() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSOR_ONYX])
        .counters(P0, &PROFESSOR_ONYX, CounterKind::Loyalty, 3)
        .hand(P1, &[ISLAND, FOREST])
        .build();
    let onyx = s.find_on_battlefield(P0, &PROFESSOR_ONYX).unwrap();
    let index = ability_index(&s, onyx, "Repeat this process");
    let mut s = resolve_top(&activate(&s, P0, onyx, index, vec![], Payment::default()).unwrap());
    // Discard twice, then decline five times: 15 life lost.
    let mut round = 0;
    while s.pending.is_some() {
        let hand = s.player(P1).hand.clone();
        s = match (round < 2, hand.first()) {
            (true, Some(card)) => choose(&s, P1, vec![*card]),
            _ => choose(&s, P1, vec![]),
        };
        round += 1;
    }
    assert_eq!(s.player(P1).life, 20 - 15);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Professor's Warning.
#[test]
fn professors_warning_adds_a_counter_or_gives_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[PROFESSORS_WARNING])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let counter = resolve_top(&cast_mode(
        &s,
        P0,
        &PROFESSORS_WARNING,
        vec![Target::Object(cub)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(counter.power(cub), Some(3));
    let indestructible = resolve_top(&cast_mode(
        &s,
        P0,
        &PROFESSORS_WARNING,
        vec![Target::Object(cub)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(indestructible.has_keyword(cub, Keyword::Indestructible));
    assert_eq!(indestructible.power(cub), Some(2));
}

/// Promising Duskmage.
#[test]
fn promising_duskmage_draws_only_if_it_had_a_counter() {
    for (counters, draws) in [(1u32, true), (0, false)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[PROMISING_DUSKMAGE])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Red, 2);
        if counters > 0 {
            sc = sc.counters(
                P0,
                &PROMISING_DUSKMAGE,
                CounterKind::PlusOnePlusOne,
                counters,
            );
        }
        let mut s = sc.build();
        let mage = s.find_on_battlefield(P0, &PROMISING_DUSKMAGE).unwrap();
        for _ in 0..2 {
            if s.find_on_battlefield(P0, &PROMISING_DUSKMAGE).is_none() {
                break;
            }
            s = resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Object(mage)],
                Payment::from_pool(),
            ));
        }
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert!(s.find_in_graveyard(P0, &PROMISING_DUSKMAGE).is_some());
        let drawn = s
            .player(P0)
            .hand
            .iter()
            .filter(|id| s.object(**id).unwrap().card.oracle_id.as_ref() != Some(&LIGHTNING_BOLT))
            .count();
        assert_eq!(drawn, usize::from(draws));
    }
}

/// Sedgemoor Witch.
#[test]
fn sedgemoor_witch_makes_a_pest_on_magecraft_and_has_ward_pay_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SEDGEMOOR_WITCH])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let witch = s.find_on_battlefield(P0, &SEDGEMOOR_WITCH).unwrap();
    assert!(s.has_keyword(witch, Keyword::Menace));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let pest = s.find_on_battlefield_named(P0, "Pest Token").unwrap();
    assert_eq!((s.power(pest), s.toughness(pest)), (Some(1), Some(1)));
}

#[test]
fn sedgemoor_witch_counters_a_spell_unless_its_caster_pays_three_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SEDGEMOOR_WITCH])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let witch = s.find_on_battlefield(P0, &SEDGEMOOR_WITCH).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(witch)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = crate::common::pay(&s, P1, Some(Payment::default()));
    assert_eq!(s.player(P1).life, 17);
}

/// Specter of the Fens.
#[test]
fn specter_of_the_fens_drains_two_for_six_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECTER_OF_THE_FENS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let specter = s.find_on_battlefield(P0, &SPECTER_OF_THE_FENS).unwrap();
    assert!(s.has_keyword(specter, Keyword::Flying));
    let index = ability_index(&s, specter, "loses 2 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            specter,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Tenured Inkcaster.
#[test]
fn tenured_inkcaster_puts_a_counter_and_drains_when_a_countered_creature_attacks() {
    let s = Scenario::new()
        .hand(P0, &[TENURED_INKCASTER])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TENURED_INKCASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub, lions], P1);
    assert_eq!(s.stack.len(), 1, "only the creature with a counter");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Umbral Juke.
#[test]
fn umbral_juke_makes_a_player_sacrifice_or_makes_an_inkling() {
    let s = Scenario::new()
        .hand(P0, &[UMBRAL_JUKE])
        .battlefield(P1, &[BEAR_CUB, ROWAN_FEARLESS_SPARKMAGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let sac = resolve_top(&cast_mode(
        &s,
        P0,
        &UMBRAL_JUKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    let cub = sac.find_on_battlefield(P1, &BEAR_CUB);
    let rowan = sac.find_on_battlefield(P1, &ROWAN_FEARLESS_SPARKMAGE);
    let sac = if sac.pending.is_some() {
        choose(&sac, P1, vec![cub.unwrap()])
    } else {
        sac
    };
    assert!(
        sac.find_in_graveyard(P1, &BEAR_CUB).is_some()
            || sac
                .find_in_graveyard(P1, &ROWAN_FEARLESS_SPARKMAGE)
                .is_some()
    );
    let _ = rowan;
    let token = resolve_top(&cast_mode(
        &s,
        P0,
        &UMBRAL_JUKE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let inkling = token
        .find_on_battlefield_named(P0, "Inkling Token")
        .unwrap();
    assert_eq!(
        (token.power(inkling), token.toughness(inkling)),
        (Some(2), Some(1))
    );
}

/// Unwilling Ingredient.
#[test]
fn unwilling_ingredient_exiles_itself_from_the_graveyard_to_draw() {
    let s = Scenario::new()
        .graveyard(P0, &[UNWILLING_INGREDIENT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_graveyard(P0, &UNWILLING_INGREDIENT).unwrap();
    let index = ability_index(&s, card, "You draw a card");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    exiled(&s, &UNWILLING_INGREDIENT);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Pestilent Cauldron // Restorative Burst -------------------------------------------

fn drain_b(mut s: GameState, p: PlayerId) -> GameState {
    loop {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, p, vec![]);
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            return s;
        }
    }
}

#[test]
fn pestilent_cauldron_discards_for_a_pest() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENT_CAULDRON_RESTORATIVE_BURST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let cauldron = s
        .find_on_battlefield(P0, &PESTILENT_CAULDRON_RESTORATIVE_BURST)
        .unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, cauldron, "Create a 1/1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cauldron,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bears)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield_named(P0, "Pest Token").is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.object(cauldron).unwrap().tapped);
}

#[test]
fn pestilent_cauldron_mills_for_the_life_you_gained() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENT_CAULDRON_RESTORATIVE_BURST])
        .hand(P0, &[SPRINGMANE_CERVIN])
        .library(P1, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cauldron = s
        .find_on_battlefield(P0, &PESTILENT_CAULDRON_RESTORATIVE_BURST)
        .unwrap();
    let i = ability_index(&s, cauldron, "mills");
    // Nothing gained yet: no cards.
    let none = resolve_top(&activate(&s, P0, cauldron, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(none.player(P1).library.len(), 4);
    // After gaining 2 life: two cards.
    let s = drain_b(
        resolve_top(&cast(
            &s,
            P0,
            &SPRINGMANE_CERVIN,
            vec![],
            Payment::from_pool(),
        )),
        P0,
    );
    let s = resolve_top(&activate(&s, P0, cauldron, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

#[test]
fn pestilent_cauldron_exiles_four_cards_from_one_graveyard_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENT_CAULDRON_RESTORATIVE_BURST])
        .graveyard(P1, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let cauldron = s
        .find_on_battlefield(P0, &PESTILENT_CAULDRON_RESTORATIVE_BURST)
        .unwrap();
    let theirs: Vec<Target> = s.player(P1).graveyard[..4]
        .iter()
        .map(|id| Target::Object(*id))
        .collect();
    let mine = Target::Object(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let i = ability_index(&s, cauldron, "Exile four target cards");
    // Two graveyards at once are refused.
    let mut mixed = theirs.clone();
    mixed[3] = mine;
    assert!(activate(&s, P0, cauldron, i, mixed, Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, cauldron, i, theirs, Payment::from_pool()).unwrap());
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn restorative_burst_returns_up_to_two_cards_gains_life_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[PESTILENT_CAULDRON_RESTORATIVE_BURST])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    // An instant card is no legal target.
    assert!(
        try_cast_back_face(
            &s,
            P0,
            &PESTILENT_CAULDRON_RESTORATIVE_BURST,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &PESTILENT_CAULDRON_RESTORATIVE_BURST,
            vec![Target::Object(bears), Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P1).life, 24);
    assert!(
        s.find_in_graveyard(P0, &PESTILENT_CAULDRON_RESTORATIVE_BURST)
            .is_none()
    );
    // Exiled, so it is the front face (712.6a).
    let burst = exiled(&s, &PESTILENT_CAULDRON_RESTORATIVE_BURST);
    assert_eq!(face_name(&s, burst), "Pestilent Cauldron");
}

// ----- Valentin, Dean of the Vein // Lisette, Dean of the Root ------------------------------

fn valentin_bolt(token_target: bool) -> GameState {
    let sc = Scenario::new()
        .battlefield(P0, &[VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2);
    if token_target {
        sc.permanent(
            P1,
            cards::token(&cards::token_ids::INKLING_2_1_WHITE_BLACK).unwrap(),
        )
        .build()
    } else {
        sc.battlefield(P1, &[BEAR_CUB]).build()
    }
}

fn bolt(s: &GameState, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Valentin: a nontoken creature an opponent controls is exiled instead of dying, and you may
/// pay {2} for a Pest.
#[test]
fn valentin_exiles_dying_creatures_and_may_pay_for_a_pest() {
    for pay_for_pest in [true, false] {
        let s = valentin_bolt(false);
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = bolt(&s, cub);
        assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
        assert_eq!(s.exile.len(), 1);
        // "When you do": it's Valentin's, whatever dealt the damage.
        let waiting = mtg_engine::queries::stack_view(&s, None)[0].text.clone();
        assert!(
            waiting
                .as_deref()
                .is_some_and(|t| t.starts_with("When you do, you may pay {2}. If you do, create")),
            "{waiting:?}"
        );
        // The reflexive trigger resolves.
        let s = resolve_top(&s);
        let s = if pay_for_pest {
            pay(&s, P0, Some(Payment::from_pool()))
        } else {
            pay(&s, P0, None)
        };
        let pests = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Pest Token")
            .count();
        assert_eq!(pests, usize::from(pay_for_pest));
    }
}

/// Valentin: tokens and your own creatures die normally.
#[test]
fn valentin_leaves_tokens_and_your_own_creatures_alone() {
    let s = valentin_bolt(true);
    let inkling = s.find_on_battlefield_named(P1, "Inkling Token").unwrap();
    let s = bolt(&s, inkling);
    assert!(s.pending.is_none());
    assert!(s.exile.is_empty());
    assert!(s.find_on_battlefield_named(P1, "Inkling Token").is_none());
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT, BEAR_CUB],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = bolt(&s, cub);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.exile.is_empty());
}

/// Valentin: menace and lifelink.
#[test]
fn valentin_has_menace_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT])
        .build();
    let valentin = s
        .find_on_battlefield(P0, &VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT)
        .unwrap();
    assert!(s.has_keyword(valentin, Keyword::Menace));
    assert!(s.has_keyword(valentin, Keyword::Lifelink));
}

fn lisette_gains_life(pay_one: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(
            P0,
            &[
                ANGELS_MERCY,
                VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    // Cast Lisette (the back face) first.
    let mut s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(ManaType::White, 4);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 1);
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    if pay_one {
        pay(&s, P0, Some(Payment::from_pool()))
    } else {
        pay(&s, P0, None)
    }
}

/// Lisette: whenever you gain life, you may pay {1} for a counter on each creature you control
/// and trample for them.
#[test]
fn lisette_puts_counters_and_gives_trample_when_you_pay() {
    let s = lisette_gains_life(true);
    for name in ["Bear Cub", "Grizzly Bears", "Lisette, Dean of the Root"] {
        let id = s.find_on_battlefield_named(P0, name).unwrap();
        assert_eq!(
            s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
            1,
            "{name}"
        );
        assert!(s.has_keyword(id, Keyword::Trample), "{name}");
    }
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(!s.has_keyword(angel, Keyword::Trample));
}

/// Lisette: declining to pay does nothing.
#[test]
fn lisette_does_nothing_unless_you_pay() {
    let s = lisette_gains_life(false);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(!s.has_keyword(cub, Keyword::Trample));
}

// ----- Infuse with Vitality, Moldering Karok, Mortality Spear, Pest Summoning -----

/// Infuse with Vitality: deathtouch and a return-when-dies ability until end of turn; gain 2 life.
#[test]
fn infuse_with_vitality_returns_the_creature_tapped_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[INFUSE_WITH_VITALITY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFUSE_WITH_VITALITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(s.player(P0).life, 22);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).expect("returned");
    assert!(s.object(back).unwrap().tapped);
    assert!(!s.has_keyword(back, Keyword::Deathtouch), "a new object");
}

/// Infuse with Vitality: the granted ability lasts only until end of turn.
#[test]
fn infuse_with_vitality_wears_off_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[INFUSE_WITH_VITALITY])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFUSE_WITH_VITALITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let turn = s.turn.number;
    let s = advance_until(&s, |s| s.turn.number > turn);
    assert!(!s.has_keyword(bears, Keyword::Deathtouch));
}

/// Moldering Karok: a 3/3 with trample and lifelink.
#[test]
fn moldering_karok_has_trample_and_lifelink() {
    let s = Scenario::new().battlefield(P0, &[MOLDERING_KAROK]).build();
    let k = s.find_on_battlefield(P0, &MOLDERING_KAROK).unwrap();
    assert!(s.has_keyword(k, Keyword::Trample));
    assert!(s.has_keyword(k, Keyword::Lifelink));
    assert_eq!((s.power(k), s.toughness(k)), (Some(3), Some(3)));
}

/// Mortality Spear: destroys a nonland permanent; costs {2} less if you gained life this turn.
#[test]
fn mortality_spear_is_cheaper_after_gaining_life() {
    let gain = CardDefinition::instant(OracleId::new("test-gain"), "Test Gain", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let build = |gained: bool| {
        let mut b = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .hand(P0, &[MORTALITY_SPEAR])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1);
        if gained {
            b = b.card_in_hand(P0, gain.clone());
        }
        let s = b.build();
        if gained {
            resolve_top(&cast(
                &s,
                P0,
                &OracleId::new("test-gain"),
                vec![],
                Payment::default(),
            ))
        } else {
            s
        }
    };
    let s = build(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MORTALITY_SPEAR,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MORTALITY_SPEAR,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORTALITY_SPEAR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Pest Summoning: a Lesson; two Pests that each gain you 1 life when they die.
#[test]
fn pest_summoning_makes_two_pests_that_gain_life() {
    let s = Scenario::new()
        .hand(P0, &[PEST_SUMMONING, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_in_hand(P0, &PEST_SUMMONING).unwrap();
    assert!(s.characteristics(id).unwrap().has_subtype("Lesson"));
    let s = resolve_top(&cast(&s, P0, &PEST_SUMMONING, vec![], Payment::from_pool()));
    let pests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Pest Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(pests.len(), 2);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(pests[0])],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21);
}

// ----- Plumb the Forbidden ---------------------------------------------------------------

/// Plumb the Forbidden: sacrificing two creatures copies it twice: three
/// draws and three life lost; with none sacrificed, just once.
#[test]
fn plumb_the_forbidden_copies_itself_for_each_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[PLUMB_THE_FORBIDDEN])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &PLUMB_THE_FORBIDDEN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let payment = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(cub),
            AdditionalCost::Sacrifice(lions),
        ],
        ..Payment::from_pool()
    };
    let two = cast_from(&s, P0, card, vec![], payment).unwrap();
    assert!(two.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let two = advance_until(&two, |s| s.stack.is_empty());
    assert_eq!(two.player(P0).hand.len(), 3);
    assert_eq!(two.player(P0).life, 17);
    let none = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(none.stack.len(), 1, "no trigger");
    let none = resolve_top(&none);
    assert_eq!(none.player(P0).hand.len(), 1);
    assert_eq!(none.player(P0).life, 19);
}
