//! Behaviour tests for the red Lorwyn Eclipsed (ECL) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const ASHLING: OracleId = ASHLING_REKINDLED_ASHLING_RIMEBOUND;

/// Ashling, Rekindled: "Whenever this creature enters or transforms into
/// Ashling, Rekindled, you may discard a card. If you do, draw a card."
#[test]
fn ashling_rekindled_may_rummage_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[ASHLING, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ASHLING,
        vec![],
        Payment::from_pool(),
    )));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(declined.player(P0).library.len(), 1);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Ashling just before P0's first main phase (the back face up if
/// `transformed`), with an Island and two Mountains.
fn ashling_before_main(transformed: bool) -> GameState {
    let sc = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[ISLAND, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, BONECLUB_BERSERKER, FOREST])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST]);
    let sc = if transformed {
        sc.battlefield_transformed(P0, &[ASHLING])
    } else {
        sc.battlefield(P0, &[ASHLING])
    };
    sc.build()
}

/// Ashling, Rekindled: "At the beginning of your first main phase, you may
/// pay {U}. If you do, transform Ashling." Ashling, Rimebound: "Whenever
/// this creature transforms into Ashling, Rimebound ..., add two mana of
/// any one color. Spend this mana only to cast spells with mana value 4 or
/// greater."
#[test]
fn ashling_transforms_for_u_and_adds_two_restricted_mana() {
    let s = ashling_before_main(false);
    let ashling = s.find_on_battlefield(P0, &ASHLING).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(face_name(&declined, ashling), "Ashling, Rekindled");
    assert!(declined.stack.is_empty());
    let s = pay(&s, P0, Some(Payment::tap(&[island])));
    assert_eq!(face_name(&s, ashling), "Ashling, Rimebound");
    let s = resolve_top(&s);
    let s = ashling_rimebound_mana_checks(&s);
    assert_eq!(s.turn.step, Step::PrecombatMain);
}

/// Picks red for Ashling, Rimebound's mana, then checks it can't pay for a
/// Lightning Bolt but can for Boneclub Berserker (mana value 4).
fn ashling_rimebound_mana_checks(s: &GameState) -> GameState {
    let s = if let Some(Decision::EffectChoice { .. }) = &s.pending {
        option(s, P0, 3)
    } else {
        s.clone()
    };
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 1"
    );
    let mut s = s;
    for mountain in s.find_all_on_battlefield(P0, &MOUNTAIN) {
        s = activate_for_mana(&s, P0, mountain, 0, Payment::default(), ManaType::Red).unwrap();
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &BONECLUB_BERSERKER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BONECLUB_BERSERKER).is_some());
    s
}

/// Ashling, Rimebound: "... and at the beginning of your first main phase,
/// add two mana ..."; "At the beginning of your first main phase, you may
/// pay {R}. If you do, transform Ashling." Transforming back triggers
/// Ashling, Rekindled's rummage.
#[test]
fn ashling_rimebound_adds_mana_each_first_main_phase_and_transforms_back_for_r() {
    let s = ashling_before_main(true);
    let ashling = s.find_on_battlefield(P0, &ASHLING).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 2);
    // Resolve both triggers, declining the transformation.
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) = &s.pending
        {
            s = pay(&s, P0, None);
        }
        if s.pending.is_some() {
            s = option(&s, P0, 3);
        }
    }
    assert_eq!(face_name(&s, ashling), "Ashling, Rimebound");
    assert_eq!(s.player(P0).mana_pool.total(), 2);

    let s = ashling_before_main(true);
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN)[0];
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let mut s = advance_until(&s, |s| !s.stack.is_empty());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) = &s.pending
        {
            s = pay(&s, P0, Some(Payment::tap(&[mountain])));
            assert_eq!(face_name(&s, ashling), "Ashling, Rekindled");
            // The rummage triggers on transforming.
            s = resolve_top(&s);
            s = choose(&s, P0, vec![forest]);
            assert!(s.find_in_graveyard(P0, &FOREST).is_some());
        }
        if s.pending.is_some() {
            s = option(&s, P0, 3);
        }
    }
    assert_eq!(face_name(&s, ashling), "Ashling, Rekindled");
}

/// Boldwyr Aggressor: "Double strike"; "Other Giants you control have
/// double strike."
#[test]
fn boldwyr_aggressor_gives_your_other_giants_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLDWYR_AGGRESSOR, BRAMBLEBACK_BRUTE, ELDER_AUNTIE])
        .battlefield(P1, &[BRAMBLEBACK_BRUTE])
        .build();
    let aggressor = s.find_on_battlefield(P0, &BOLDWYR_AGGRESSOR).unwrap();
    let brute = s.find_on_battlefield(P0, &BRAMBLEBACK_BRUTE).unwrap();
    let auntie = s.find_on_battlefield(P0, &ELDER_AUNTIE).unwrap();
    let theirs = s.find_on_battlefield(P1, &BRAMBLEBACK_BRUTE).unwrap();
    assert!(s.has_keyword(aggressor, Keyword::DoubleStrike));
    assert!(s.has_keyword(brute, Keyword::DoubleStrike));
    assert!(!s.has_keyword(auntie, Keyword::DoubleStrike), "not a Giant");
    assert!(!s.has_keyword(theirs, Keyword::DoubleStrike), "not yours");
}

/// Boneclub Berserker: "This creature gets +2/+0 for each other Goblin you
/// control."
#[test]
fn boneclub_berserker_gets_two_power_for_each_other_goblin() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BONECLUB_BERSERKER,
                ELDER_AUNTIE,
                COURAGEOUS_GOBLIN,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[ELDER_AUNTIE])
        .build();
    let berserker = s.find_on_battlefield(P0, &BONECLUB_BERSERKER).unwrap();
    assert_eq!(
        (s.power(berserker), s.toughness(berserker)),
        (Some(6), Some(4))
    );
}

/// Boulder Dash: "Boulder Dash deals 2 damage to any target and 1 damage to
/// any other target."
#[test]
fn boulder_dash_deals_two_and_one_to_different_targets() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BOULDER_DASH])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOULDER_DASH,
        vec![Target::Player(P1), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18, "2 to the first target");
    assert_eq!(s.object(bear).unwrap().damage, 1, "1 to the other");
}

/// "Any other target": the same target can't take both.
#[test]
fn boulder_dash_cannot_target_the_same_thing_twice() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[BOULDER_DASH])
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &BOULDER_DASH,
            vec![Target::Player(P1), Target::Player(P1)],
            Payment::from_pool(),
        )
        .is_err()
    );
}

/// Brambleback Brute: "This creature enters with two -1/-1 counters on
/// it."
#[test]
fn brambleback_brute_enters_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[BRAMBLEBACK_BRUTE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRAMBLEBACK_BRUTE,
        vec![],
        Payment::from_pool(),
    ));
    let brute = s.find_on_battlefield(P0, &BRAMBLEBACK_BRUTE).unwrap();
    assert_eq!((s.power(brute), s.toughness(brute)), (Some(2), Some(3)));
}

/// Brambleback Brute: "{1}{R}, Remove a counter from this creature: Target
/// creature can't block this turn. Activate only as a sorcery."
#[test]
fn brambleback_brute_spends_a_counter_so_a_creature_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEBACK_BRUTE, MOUNTAIN, MOUNTAIN])
        .counters(P0, &BRAMBLEBACK_BRUTE, CounterKind::MinusOneMinusOne, 2)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let brute = s.find_on_battlefield(P0, &BRAMBLEBACK_BRUTE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, brute, "can't block this turn");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            brute,
            index,
            vec![Target::Object(cub)],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    brute,
                    CounterKind::MinusOneMinusOne,
                    1,
                )])],
                ..Payment::tap(&mountains)
            },
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(brute)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[brute], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: brute,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

/// Brambleback Brute's ability needs a counter to remove.
#[test]
fn brambleback_brute_cant_activate_without_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEBACK_BRUTE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let brute = s.find_on_battlefield(P0, &BRAMBLEBACK_BRUTE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, brute, "can't block this turn");
    assert!(
        activate(
            &s,
            P0,
            brute,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Burning Curiosity: "As an additional cost to cast this spell, you may
/// blight 1."; "Exile the top two cards of your library. If this spell's
/// additional cost was paid, exile the top three cards instead. Until the
/// end of your next turn, you may play those cards."
#[test]
fn burning_curiosity_exiles_two_or_three_to_play() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BURNING_CURIOSITY])
        .library(P0, &[FOREST, LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &BURNING_CURIOSITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(plain.exile.len(), 2);
    assert_eq!(plain.player(P0).library.len(), 2);
    let forest = exiled(&plain, &FOREST);
    let played = apply(
        &plain,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());

    let blighted = Payment {
        additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Blight(cub)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &BURNING_CURIOSITY, vec![], blighted));
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(
        s.object(cub)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
}

/// Champion of the Path: "As an additional cost to cast this spell, behold
/// an Elemental and exile it."; "Whenever another Elemental you control
/// enters, it deals damage equal to its power to each opponent."; "When
/// this creature leaves the battlefield, return the exiled card to its
/// owner's hand."
#[test]
fn champion_of_the_path_burns_with_entering_elementals_and_returns_the_beheld() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                CHAMPION_OF_THE_PATH,
                FIRE_ELEMENTAL,
                FIRE_ELEMENTAL,
                LLANOWAR_ELVES,
                LIGHTNING_BOLT,
            ],
        )
        .mana(P0, ManaType::Red, 10)
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(
        try_cast(&s, P0, &CHAMPION_OF_THE_PATH, vec![], Payment::from_pool()).is_err(),
        "must behold an Elemental"
    );
    let beheld = s.find_in_hand(P0, &FIRE_ELEMENTAL).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Behold(beheld)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &CHAMPION_OF_THE_PATH, vec![], payment));
    let champion = s.find_on_battlefield(P0, &CHAMPION_OF_THE_PATH).unwrap();
    exiled(&s, &FIRE_ELEMENTAL);
    // A non-Elemental entering doesn't trigger it.
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(&s, P0, &FIRE_ELEMENTAL, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    // It leaves: the beheld Fire Elemental returns to your hand.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(champion)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FIRE_ELEMENTAL).is_some());
    assert!(s.exile.is_empty());
}

/// Cinder Strike: "As an additional cost to cast this spell, you may blight
/// 1."; "Cinder Strike deals 2 damage to target creature. It deals 4 damage
/// to that creature instead if this spell's additional cost was paid."
#[test]
fn cinder_strike_deals_two_or_four_if_blighted() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CINDER_STRIKE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &CINDER_STRIKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.object(angel).unwrap().damage, 2);
    let blighted = Payment {
        additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Blight(cub)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &CINDER_STRIKE,
        vec![Target::Object(angel)],
        blighted,
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Collective Inferno: "Convoke"; "As this enchantment enters, choose a
/// creature type."; "Double all damage that sources you control of the
/// chosen type would deal."
#[test]
fn collective_inferno_doubles_damage_from_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[COURAGEOUS_GOBLIN, LLANOWAR_ELVES, BEAR_CUB])
        .hand(P0, &[COLLECTIVE_INFERNO])
        .mana(P0, ManaType::Red, 4)
        .library(P1, &[FOREST])
        .build();
    let goblin = s.find_on_battlefield(P0, &COURAGEOUS_GOBLIN).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![cub])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &COLLECTIVE_INFERNO, vec![], convoked));
    assert!(s.object(cub).unwrap().tapped);
    enter_choice_for(&s, &COLLECTIVE_INFERNO);
    let s = name(&s, P0, "Goblin");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[goblin, elves], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    // The Goblin's 2 doubled, the Elves' 1 not.
    assert_eq!(s.player(P1).life, 15);
}

/// Elder Auntie: "When this creature enters, create a 1/1 black and red
/// Goblin creature token."
#[test]
fn elder_auntie_makes_a_goblin() {
    let s = Scenario::new()
        .hand(P0, &[ELDER_AUNTIE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ELDER_AUNTIE,
        vec![],
        Payment::from_pool(),
    )));
    let goblin = s
        .find_on_battlefield(P0, &mtg_engine::cards::token_ids::GOBLIN_1_1_BLACK_RED)
        .unwrap();
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(1), Some(1)));
}

/// End-Blaze Epiphany: "End-Blaze Epiphany deals X damage to target
/// creature. When that creature dies this turn, exile a number of cards
/// from the top of your library equal to its power, then choose a card
/// exiled this way. Until the end of your next turn, you may play that
/// card."
#[test]
fn end_blaze_epiphany_exiles_the_dead_creatures_power_in_cards() {
    let s = end_blaze_epiphany_position(0);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let survived = resolve_top(&cast_x(
        &s,
        P0,
        &END_BLAZE_EPIPHANY,
        vec![Target::Object(angel)],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(survived.object(angel).unwrap().damage, 1);
    assert!(survived.stack.is_empty(), "it didn't die");

    let s = end_blaze_epiphany_kills_the_cub(&s);
    assert_eq!(s.exile.len(), 2, "Bear Cub's power");
    let forest = exiled(&s, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    let played = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "only the chosen card"
    );
}

/// Two End-Blaze Epiphanies in hand, Bear Cub (with `counters` +1/+1
/// counters) and Serra Angel on P1's side.
fn end_blaze_epiphany_position(counters: u32) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[END_BLAZE_EPIPHANY, END_BLAZE_EPIPHANY])
        .library(P0, &[LIGHTNING_BOLT, FOREST, BEAR_CUB, FOREST, FOREST])
        .mana(P0, ManaType::Red, 6);
    if counters > 0 {
        sc = sc.counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, counters);
    }
    sc.build()
}

/// Casts End-Blaze Epiphany with X = 3 at Bear Cub and resolves the
/// delayed trigger its death sets off.
fn end_blaze_epiphany_kills_the_cub(s: &GameState) -> GameState {
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_x(
        s,
        P0,
        &END_BLAZE_EPIPHANY,
        vec![Target::Object(cub)],
        3,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.stack.len(), 1);
    resolve_top(&s)
}

/// End-Blaze Epiphany: "its power" is the creature's as it last existed on
/// the battlefield (rule 608.2h), so a +1/+1 counter counts.
#[test]
fn end_blaze_epiphany_uses_the_power_the_creature_last_had() {
    let s = end_blaze_epiphany_kills_the_cub(&end_blaze_epiphany_position(1));
    assert_eq!(s.exile.len(), 3, "its power was 3");
}

/// Squawkroaster: "Double strike"; "Vivid — Squawkroaster's power is equal
/// to the number of colors among permanents you control."
#[test]
fn squawkroaster_power_is_the_colors_among_your_permanents() {
    let alone = Scenario::new().battlefield(P0, &[SQUAWKROASTER]).build();
    let roaster = alone.find_on_battlefield(P0, &SQUAWKROASTER).unwrap();
    assert_eq!(
        (alone.power(roaster), alone.toughness(roaster)),
        (Some(1), Some(4))
    );
    assert!(alone.has_keyword(roaster, Keyword::DoubleStrike));

    let s = Scenario::new()
        .battlefield(P0, &[SQUAWKROASTER, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let roaster = s.find_on_battlefield(P0, &SQUAWKROASTER).unwrap();
    assert_eq!(
        s.power(roaster),
        Some(3),
        "red, white and green; yours only"
    );
}

/// Sting-Slinger: "{1}{R}, {T}, Blight 1: This creature deals 2 damage to
/// each opponent."
#[test]
fn sting_slinger_blights_to_deal_two_to_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[STING_SLINGER, MOUNTAIN, MOUNTAIN, BEAR_CUB])
        .build();
    let slinger = s.find_on_battlefield(P0, &STING_SLINGER).unwrap();
    let bears = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, slinger, "Blight 1");
    assert!(
        activate(&s, P0, slinger, index, vec![], Payment::tap(&mountains)).is_err(),
        "the blight is part of the cost"
    );
    let payment = Payment {
        additional: vec![AdditionalCost::Blight(bears)],
        ..Payment::tap(&mountains)
    };
    let s = resolve_top(&activate(&s, P0, slinger, index, vec![], payment).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert!(s.object(slinger).unwrap().tapped);
}

/// Tweeze: "Tweeze deals 3 damage to any target. You may discard a card.
/// If you do, draw a card."
#[test]
fn tweeze_deals_three_and_may_rummage() {
    let s = Scenario::new()
        .hand(P0, &[TWEEZE, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWEEZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();

    let rummaged = choose(&s, P0, vec![forest]);
    assert!(rummaged.find_in_graveyard(P0, &FOREST).is_some());
    assert!(rummaged.find_in_hand(P0, &ISLAND).is_some());

    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    assert!(declined.find_in_hand(P0, &ISLAND).is_none());
}

/// Warren Torchmaster: "At the beginning of combat on your turn, you may
/// blight 1. When you do, target creature gains haste until end of turn."
#[test]
fn warren_torchmaster_blights_to_give_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[WARREN_TORCHMASTER, SERRA_ANGEL])
        .build();
    let torchmaster = s.find_on_battlefield(P0, &WARREN_TORCHMASTER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);

    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty(), "no reflexive trigger");
    assert_eq!(
        declined
            .object(torchmaster)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );

    let s = choose(&s, P0, vec![torchmaster]);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(torchmaster)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert!(s.has_keyword(angel, Keyword::Haste));
    assert!(!s.has_keyword(torchmaster, Keyword::Haste));
}

// ----- Lorwyn Eclipsed red ----------------------------------------

/// Answers a pending trigger-target decision with `targets` (no-op when the
/// engine didn't ask).
fn targets(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// How many tokens named `name` `p` controls.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .count()
}

/// Enraged Flamecaster: reach; "Whenever you cast a spell with mana value 4
/// or greater, this creature deals 2 damage to each opponent."
#[test]
fn enraged_flamecaster_burns_opponents_for_big_spells_only() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 6)
        .battlefield(P0, &[ENRAGED_FLAMECASTER])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[FEED_THE_FLAMES, SEAR])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(
        s.find_on_battlefield(P0, &ENRAGED_FLAMECASTER).unwrap(),
        Keyword::Reach
    ));
    let s = cast(
        &s,
        P0,
        &SEAR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "mana value 2: no trigger");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &FEED_THE_FLAMES,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Explosive Prodigy: "Vivid — When this creature enters, it deals X damage
/// to target creature an opponent controls, where X is the number of colors
/// among permanents you control."
#[test]
fn explosive_prodigy_deals_damage_equal_to_its_colors() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[EXPLOSIVE_PRODIGY])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_PRODIGY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an opponent's creature"
    );
    let s = resolve_top(&targets(&s, vec![Target::Object(angel)]));
    assert_eq!(s.object(angel).unwrap().damage, 3, "red, green and white");
}

/// Feed the Flames: "deals 5 damage to target creature. If that creature
/// would die this turn, exile it instead."
#[test]
fn feed_the_flames_exiles_the_creature_it_kills() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FEED_THE_FLAMES])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEED_THE_FLAMES,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
    assert!(s.player(P1).graveyard.is_empty());
}

/// Flame-Chain Mauler: "{1}{R}: This creature gets +1/+0 and gains menace
/// until end of turn."
#[test]
fn flame_chain_mauler_pumps_and_gains_menace() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[FLAME_CHAIN_MAULER])
        .build();
    let me = s.find_on_battlefield(P0, &FLAME_CHAIN_MAULER).unwrap();
    assert!(!s.has_keyword(me, Keyword::Menace));
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(me), Some(3));
    assert!(s.has_keyword(me, Keyword::Menace));
}

fn braid(source: ObjectId, mana: Vec<ManaType>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source,
            ability: 0,
            mana,
        }],
        ..Payment::default()
    }
}

/// Flamebraider: "{T}: Add two mana in any combination of colors. Spend
/// this mana only to cast Elemental spells or activate abilities of
/// Elemental sources."
#[test]
fn flamebraider_mana_pays_only_for_elementals() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEBRAIDER, FLAME_CHAIN_MAULER, BEAR_CUB])
        .hand(P0, &[SEAR, EXPLOSIVE_PRODIGY])
        .build();
    let me = s.find_on_battlefield(P0, &FLAMEBRAIDER).unwrap();
    let mauler = s.find_on_battlefield(P0, &FLAME_CHAIN_MAULER).unwrap();
    let s = activate(
        &s,
        P0,
        me,
        0,
        vec![],
        braid(me, vec![ManaType::Red, ManaType::Blue]),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(
        try_cast(
            &s,
            P0,
            &SEAR,
            vec![Target::Object(mauler)],
            Payment::from_pool()
        )
        .is_err(),
        "not an Elemental spell"
    );
    let activated = activate(&s, P0, mauler, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(activated.stack.len(), 1, "an Elemental source's ability");
    let s = cast(&s, P0, &EXPLOSIVE_PRODIGY, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "an Elemental spell");
}

/// Flamekin Gildweaver: trample; "When this creature enters, create a
/// Treasure token."
#[test]
fn flamekin_gildweaver_makes_a_treasure() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .hand(P0, &[FLAMEKIN_GILDWEAVER])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FLAMEKIN_GILDWEAVER,
        vec![],
        Payment::from_pool(),
    )));
    let me = s.find_on_battlefield(P0, &FLAMEKIN_GILDWEAVER).unwrap();
    assert!(s.has_keyword(me, Keyword::Trample));
    assert_eq!(tokens(&s, P0, "Treasure Token"), 1);
}

/// Giantfall, first mode: "Target creature you control deals damage equal
/// to its power to target creature an opponent controls."
#[test]
fn giantfall_makes_your_creature_hit_theirs() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GIANTFALL])
        .build();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GIANTFALL,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.object(theirs).is_none(), "4 damage to a 4/4");
    assert_eq!(s.object(mine).unwrap().damage, 0, "one-sided");
}

/// Giantfall, second mode: "Destroy target artifact."
#[test]
fn giantfall_destroys_an_artifact() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .hand(P0, &[GIANTFALL])
        .build();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GIANTFALL,
        vec![Target::Object(sphere)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &CHROMATIC_SPHERE).is_some());
}

/// Goatnap: "Gain control of target creature until end of turn. Untap that
/// creature. It gains haste until end of turn. If that creature is a Goat,
/// it also gets +3/+0 until end of turn." A non-Goat gets no bonus.
#[test]
fn goatnap_steals_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .hand(P0, &[GOATNAP])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOATNAP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let o = s.object(angel).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(angel, Keyword::Haste));
    assert_eq!(s.power(angel), Some(4), "not a Goat");
}

/// Goatnap on a Goat (a changeling is every creature type): +3/+0.
#[test]
fn goatnap_pumps_a_goat() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[SIZZLING_CHANGELING])
        .hand(P0, &[GOATNAP])
        .build();
    let goat = s.find_on_battlefield(P1, &SIZZLING_CHANGELING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOATNAP,
        vec![Target::Object(goat)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(goat).unwrap().controller, P0);
    assert_eq!(s.power(goat), Some(6));
}

/// Goliath Daydreamer: "Whenever you cast an instant or sorcery spell from
/// your hand, exile that card with a dream counter on it instead of putting
/// it into your graveyard as it resolves." "Whenever this creature attacks,
/// you may cast a spell from among cards you own in exile with dream
/// counters on them without paying its mana cost." The spell cast from exile
/// wasn't cast from a hand, so it goes to the graveyard.
#[test]
fn goliath_daydreamer_dreams_spells_and_recasts_them_when_attacking() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[GOLIATH_DAYDREAMER])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let goliath = s.find_on_battlefield(P0, &GOLIATH_DAYDREAMER).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.player(P0).graveyard.is_empty());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(
        s.object(bolt)
            .unwrap()
            .counter(&CounterKind::Named("dream".into())),
        1
    );

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[goliath], P1));
    // Declining casts nothing.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty());
    let s = choose(&s, P0, vec![bolt]);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "cast from exile: no dream trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Gristle Glutton: "{T}, Blight 1: Discard a card. If you do, draw a card."
#[test]
fn gristle_glutton_rummages_only_if_it_discarded() {
    let base = Scenario::new()
        .battlefield(P0, &[GRISTLE_GLUTTON])
        .library(P0, &[MOUNTAIN]);
    let with_card = base.clone().hand(P0, &[FOREST]).build();
    let me = with_card.find_on_battlefield(P0, &GRISTLE_GLUTTON).unwrap();
    let blighting = Payment {
        additional: vec![AdditionalCost::Blight(me)],
        ..Payment::default()
    };
    assert!(activate(&with_card, P0, me, 0, vec![], Payment::default()).is_err());
    let s = resolve_top(&activate(&with_card, P0, me, 0, vec![], blighting.clone()).unwrap());
    assert_eq!(
        s.object(me)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());

    let empty = base.build();
    let me = empty.find_on_battlefield(P0, &GRISTLE_GLUTTON).unwrap();
    let blighting = Payment {
        additional: vec![AdditionalCost::Blight(me)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&empty, P0, me, 0, vec![], blighting).unwrap());
    assert!(s.player(P0).hand.is_empty(), "nothing discarded: no draw");
}

/// Hexing Squelcher: "Ward—Pay 2 life." "Other creatures you control have
/// 'Ward—Pay 2 life.'"
#[test]
fn hexing_squelcher_wards_itself_and_its_friends() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HEXING_SQUELCHER, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let squelcher = s.find_on_battlefield(P0, &HEXING_SQUELCHER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the granted ward triggers");
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty(), "countered");
    assert!(s.object(bear).is_some());
    assert_eq!(s.player(P1).life, 20);

    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(squelcher)],
        Payment::from_pool(),
    );
    let s = pay(&resolve_top(&s), P1, Some(Payment::default()));
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &HEXING_SQUELCHER).is_some());
}

/// Hexing Squelcher: "This spell can't be countered." "Spells you control
/// can't be countered."
#[test]
fn hexing_squelcher_and_your_spells_cant_be_countered() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HEXING_SQUELCHER, SEAR])
        .hand(P1, &[CANCEL, CANCEL])
        .mana(P1, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &HEXING_SQUELCHER, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the Squelcher is still on the stack");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HEXING_SQUELCHER).is_some());

    let s = cast(
        &s,
        P0,
        &SEAR,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

fn act(s: &GameState, action: GameAction) -> GameState {
    apply(s, action, &ApplyFlags::NONE).unwrap()
}

/// Impolite Entrance: "Target creature gains trample and haste until end of
/// turn. Draw a card."
#[test]
fn impolite_entrance_grants_trample_and_haste_and_draws() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .hand(P0, &[IMPOLITE_ENTRANCE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPOLITE_ENTRANCE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Passes until the beginning of the end step has put something on the
/// stack.
fn to_end_step_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End && !s.stack.is_empty())
}

/// Kindle the Inner Flame: "Create a token that's a copy of target creature
/// you control, except it has haste and 'At the beginning of the end step,
/// sacrifice this token.'"
#[test]
fn kindle_the_inner_flame_makes_a_hasty_copy_until_the_end_step() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[KINDLE_THE_INNER_FLAME])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KINDLE_THE_INNER_FLAME,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let angels = s.find_all_on_battlefield(P0, &SERRA_ANGEL);
    assert_eq!(angels.len(), 2);
    let copy = *angels.iter().find(|a| **a != angel).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert!(s.has_keyword(copy, Keyword::Haste));
    assert!(s.has_keyword(copy, Keyword::Flying));
    let s = resolve_top(&to_end_step_trigger(&s));
    assert!(s.object(copy).is_none(), "sacrificed");
    assert!(s.object(angel).is_some());
}

/// Kindle the Inner Flame: "Flashback—{1}{R}, Behold three Elementals."
#[test]
fn kindle_the_inner_flame_flashback_beholds_three_elementals() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[FLAME_CHAIN_MAULER, FLAMEBRAIDER])
        .hand(P0, &[ENRAGED_FLAMECASTER])
        .graveyard(P0, &[KINDLE_THE_INNER_FLAME])
        .build();
    let mauler = s.find_on_battlefield(P0, &FLAME_CHAIN_MAULER).unwrap();
    let braider = s.find_on_battlefield(P0, &FLAMEBRAIDER).unwrap();
    let caster = s.find_in_hand(P0, &ENRAGED_FLAMECASTER).unwrap();
    let kindle = s.find_in_graveyard(P0, &KINDLE_THE_INNER_FLAME).unwrap();
    let payment = |beheld: Vec<ObjectId>| Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional: beheld.into_iter().map(AdditionalCost::Behold).collect(),
        ..Payment::default()
    };
    assert!(
        cast_from(
            &s,
            P0,
            kindle,
            vec![Target::Object(mauler)],
            payment(vec![mauler, braider])
        )
        .is_err(),
        "only two Elementals"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            kindle,
            vec![Target::Object(mauler)],
            payment(vec![mauler, braider, caster]),
        )
        .unwrap(),
    );
    assert_eq!(s.find_all_on_battlefield(P0, &FLAME_CHAIN_MAULER).len(), 2);
    exiled(&s, &KINDLE_THE_INNER_FLAME);
}

/// Kulrath Zealot: "When this creature enters, exile the top card of your
/// library. Until the end of your next turn, you may play that card."
#[test]
fn kulrath_zealot_exiles_a_card_to_play() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 6)
        .library(P0, &[MOUNTAIN, FOREST])
        .hand(P0, &[KULRATH_ZEALOT])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KULRATH_ZEALOT,
        vec![],
        Payment::from_pool(),
    )));
    let mountain = exiled(&s, &MOUNTAIN);
    let s = apply(
        &s,
        GameAction::play_land(P0, mountain).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Kulrath Zealot: "Basic landcycling {1}{R}".
#[test]
fn kulrath_zealot_basic_landcycling() {
    let s = Scenario::new()
        .hand(P0, &[KULRATH_ZEALOT])
        .library(P0, &[SERRA_ANGEL, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let me = s.find_in_hand(P0, &KULRATH_ZEALOT).unwrap();
    let i = s
        .abilities_of(me)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &KULRATH_ZEALOT).is_some());
    let mountain = s.player(P0).library[1];
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Lasting Tarfire: "At the beginning of each end step, if you put a counter
/// on a creature this turn, this enchantment deals 2 damage to each
/// opponent."
#[test]
fn lasting_tarfire_burns_after_you_put_a_counter_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LASTING_TARFIRE, GRISTLE_GLUTTON])
        .build();
    let quiet = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(quiet.stack.is_empty(), "no counter put this turn");
    let glutton = s.find_on_battlefield(P0, &GRISTLE_GLUTTON).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            glutton,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Blight(glutton)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = resolve_top(&to_end_step_trigger(&s));
    assert_eq!(s.player(P1).life, 18);
}

/// Lavaleaper: "All creatures have haste." "Whenever a player taps a basic
/// land for mana, that player adds one mana of any type that land
/// produced." A nonbasic land adds nothing extra.
#[test]
fn lavaleaper_hastes_everything_and_doubles_basic_mana() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LAVALEAPER])
        .battlefield(P1, &[BEAR_CUB, FOREST, STEAM_VENTS])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Haste));
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s1 = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    let s1 = if s1.stack.is_empty() {
        s1
    } else {
        resolve_top(&s1)
    };
    assert_eq!(s1.player(P1).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s1.player(P0).mana_pool.total(), 0);
    let vents = s.find_on_battlefield(P1, &STEAM_VENTS).unwrap();
    let s2 = activate_for_mana(&s, P1, vents, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s2.player(P1).mana_pool.total(), 1, "not a basic land");
}

/// Meek Attack: "{1}{R}: You may put a creature card with total power and
/// toughness 5 or less from your hand onto the battlefield. That creature
/// gains haste. At the beginning of the next end step, sacrifice that
/// creature."
#[test]
fn meek_attack_puts_a_small_creature_in_until_the_end_step() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[MEEK_ATTACK])
        .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .build();
    let meek = s.find_on_battlefield(P0, &MEEK_ATTACK).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&activate(&s, P0, meek, 0, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "power plus toughness 8"
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = choose(&s, P0, vec![bear]);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = resolve_top(&to_end_step_trigger(&s));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Reckless Ransacking: "Target creature gets +3/+2 until end of turn.
/// Create a Treasure token."
#[test]
fn reckless_ransacking_pumps_and_makes_a_treasure() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[RECKLESS_RANSACKING])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECKLESS_RANSACKING,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(4));
    assert_eq!(tokens(&s, P0, "Treasure Token"), 1);
}

/// Scuzzback Scrounger: "At the beginning of your first main phase, you may
/// blight 1. If you do, create a Treasure token."
#[test]
fn scuzzback_scrounger_blights_for_a_treasure() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SCUZZBACK_SCROUNGER])
        .build();
    let me = s.find_on_battlefield(P0, &SCUZZBACK_SCROUNGER).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(tokens(&declined, P0, "Treasure Token"), 0);
    let s = choose(&s, P0, vec![me]);
    assert_eq!(
        s.object(me)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!(tokens(&s, P0, "Treasure Token"), 1);
}

/// Sear: "Sear deals 4 damage to target creature or planeswalker." (not a
/// player)
#[test]
fn sear_deals_four_to_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SEAR])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SEAR,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEAR,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Sizzling Changeling: changeling; "When this creature dies, exile the top
/// card of your library. Until the end of your next turn, you may play that
/// card."
#[test]
fn sizzling_changeling_exiles_a_card_to_play_when_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[SIZZLING_CHANGELING])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .hand(P0, &[SEAR])
        .build();
    let me = s.find_on_battlefield(P0, &SIZZLING_CHANGELING).unwrap();
    assert!(s.has_keyword(me, Keyword::Changeling));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEAR,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Soul Immolation: "As an additional cost to cast this spell, blight X. X
/// can't be greater than the greatest toughness among creatures you
/// control." "Soul Immolation deals X damage to each opponent and each
/// creature they control."
#[test]
fn soul_immolation_blights_x_to_burn_the_opponents_side() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[SOUL_IMMOLATION])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let my_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &SOUL_IMMOLATION).unwrap();
    let casting = |x: u32| {
        GameAction::cast(P0, card)
            .x(x)
            .payment(Payment {
                additional: vec![AdditionalCost::Blight(angel)],
                ..Payment::from_pool()
            })
            .build()
    };
    assert!(
        apply(&s, casting(5), &ApplyFlags::NONE).is_err(),
        "greatest toughness is 4"
    );
    let s = resolve_top(&apply(&s, casting(3), &ApplyFlags::NONE).unwrap());
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        3
    );
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(theirs).unwrap().damage, 3);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(my_bear).unwrap().damage, 0);
}

/// Soulbright Seeker: "As an additional cost to cast this spell, behold an
/// Elemental or pay {2}."
#[test]
fn soulbright_seeker_beholds_an_elemental_or_costs_two_more() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[FLAME_CHAIN_MAULER, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SOULBRIGHT_SEEKER])
        .build();
    let mauler = s.find_on_battlefield(P0, &FLAME_CHAIN_MAULER).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(try_cast(&s, P0, &SOULBRIGHT_SEEKER, vec![], Payment::from_pool()).is_err());
    let beheld = resolve_top(&cast(
        &s,
        P0,
        &SOULBRIGHT_SEEKER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Behold(mauler)],
            ..Payment::from_pool()
        },
    ));
    assert!(beheld.find_on_battlefield(P0, &SOULBRIGHT_SEEKER).is_some());
    let paid = resolve_top(&cast(
        &s,
        P0,
        &SOULBRIGHT_SEEKER,
        vec![],
        Payment::tap(&mountains),
    ));
    assert!(paid.find_on_battlefield(P0, &SOULBRIGHT_SEEKER).is_some());
}

/// Soulbright Seeker: "{R}: Target creature you control gains trample until
/// end of turn. If this is the third time this ability has resolved this
/// turn, add {R}{R}{R}{R}."
#[test]
fn soulbright_seeker_adds_four_red_on_the_third_resolution() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[SOULBRIGHT_SEEKER])
        .build();
    let me = s.find_on_battlefield(P0, &SOULBRIGHT_SEEKER).unwrap();
    let pump = |s: &GameState| {
        resolve_top(
            &activate(s, P0, me, 1, vec![Target::Object(me)], Payment::from_pool()).unwrap(),
        )
    };
    let s = pump(&s);
    assert!(s.has_keyword(me, Keyword::Trample));
    let s = pump(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    let s = pump(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 5, "1 left + 4");
    let s = pump(&s);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        4,
        "the fourth adds none"
    );
}

/// Sourbread Auntie: "When this creature enters, you may blight 2. If you
/// do, create two 1/1 black and red Goblin creature tokens."
#[test]
fn sourbread_auntie_blights_for_two_goblins() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .hand(P0, &[SOURBREAD_AUNTIE])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SOURBREAD_AUNTIE,
        vec![],
        Payment::from_pool(),
    )));
    let me = s.find_on_battlefield(P0, &SOURBREAD_AUNTIE).unwrap();
    let declined = choose(&s, P0, vec![]);
    assert_eq!(tokens(&declined, P0, "Goblin Token"), 0);
    let s = choose(&s, P0, vec![me]);
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(1)));
    assert_eq!(tokens(&s, P0, "Goblin Token"), 2);
}

/// Resolves everything, answering a copy's new-target choice with `copy_to`.
fn resolve_all(s: &GameState, copy_to: Target) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![copy_to]),
            _ => resolve_top(&s),
        };
    }
    s
}

/// Spinerock Tyrant: flying, wither; "Whenever you cast an instant or
/// sorcery spell with a single target, you may copy it. If you do, those
/// spells gain wither. You may choose new targets for the copy."
#[test]
fn spinerock_tyrant_copies_single_target_spells_with_wither() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[SPINEROCK_TYRANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let tyrant = s.find_on_battlefield(P0, &SPINEROCK_TYRANT).unwrap();
    assert!(s.has_keyword(tyrant, Keyword::Flying));
    assert!(s.has_keyword(tyrant, Keyword::Wither));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    // Declined: just the Bolt, dealing ordinary damage.
    let declined = resolve_all(&option(&s, P0, 0), Target::Player(P1));
    assert_eq!(declined.object(angel).unwrap().damage, 3);
    assert_eq!(declined.player(P1).life, 20);
    // Copied: the copy goes at the player, and the Bolt deals its damage to
    // the Angel as -1/-1 counters.
    let s = resolve_all(&option(&s, P0, 1), Target::Player(P1));
    assert_eq!(s.player(P1).life, 17);
    let angel = s.object(angel).unwrap();
    assert_eq!(angel.damage, 0);
    assert_eq!(angel.counter(&CounterKind::MinusOneMinusOne), 3);
}

/// Spinerock Tyrant: a spell with two targets isn't copied.
#[test]
fn spinerock_tyrant_ignores_spells_with_two_targets() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[SPINEROCK_TYRANT])
        .hand(P0, &[BOULDER_DASH])
        .build();
    let tyrant = s.find_on_battlefield(P0, &SPINEROCK_TYRANT).unwrap();
    let s = cast(
        &s,
        P0,
        &BOULDER_DASH,
        vec![Target::Player(P1), Target::Object(tyrant)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Champion of the Path: "another Elemental you control" is any Elemental
/// permanent, so a noncreature changeling artifact entering triggers it.
#[test]
fn champion_of_the_path_triggers_for_a_noncreature_elemental() {
    let s = Scenario::new()
        .hand(P0, &[CHAMPION_OF_THE_PATH, FIRE_ELEMENTAL, FIRDOCH_CORE])
        .mana(P0, ManaType::Red, 10)
        .build();
    let beheld = s.find_in_hand(P0, &FIRE_ELEMENTAL).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Behold(beheld)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &CHAMPION_OF_THE_PATH, vec![], payment));
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the Elemental artifact triggers it");
}

/// Soul Immolation: damage to each opponent and each creature they control
/// is one instruction, dealt at the same time (rule 120.4d): the source
/// deals damage once, in total.
#[test]
fn soul_immolation_deals_its_damage_all_at_once() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SOUL_IMMOLATION])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &SOUL_IMMOLATION).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment {
                    additional: vec![AdditionalCost::Blight(angel)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let totals: Vec<i32> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::SourceDealtDamage {
                amount,
                combat: false,
                ..
            } => Some(*amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        totals,
        vec![4],
        "one batch: 2 to the player, 2 to the Angel"
    );
}

/// Boneclub Berserker: "+2/+0 for each other Goblin you control" counts
/// Goblin permanents, a noncreature changeling artifact too.
#[test]
fn boneclub_berserker_counts_a_noncreature_goblin() {
    let alone = Scenario::new()
        .battlefield(P0, &[BONECLUB_BERSERKER])
        .build();
    let base = alone
        .power(alone.find_on_battlefield(P0, &BONECLUB_BERSERKER).unwrap())
        .unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[BONECLUB_BERSERKER, FIRDOCH_CORE])
        .build();
    let berserker = s.find_on_battlefield(P0, &BONECLUB_BERSERKER).unwrap();
    assert_eq!(s.power(berserker), Some(base + 2));
}
