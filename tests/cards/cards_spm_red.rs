//! Marvel's Spider-Man (SPM) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Spinneret and Spiderling: attacking with two Spiders puts a +1/+1
/// counter on it (one Spider alone doesn't); blocked by two creatures and
/// dealing 4 damage split between them, it exiles the top card of your
/// library once, playable until the end of your next turn.
#[test]
fn spinneret_and_spiderling_grows_and_digs() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SPINNERET_AND_SPIDERLING, TREETOP_SNARESPINNER])
        .counters(
            P0,
            &SPINNERET_AND_SPIDERLING,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let spinneret = s
        .find_on_battlefield(P0, &SPINNERET_AND_SPIDERLING)
        .unwrap();
    let other = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let to_attack = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let alone = attack(&to_attack, P0, &[spinneret], P1);
    assert!(alone.stack.is_empty(), "one Spider");
    let s = attack(&to_attack, P0, &[spinneret, other], P1);
    assert_eq!(s.stack.len(), 1, "two Spiders");
    let s = resolve_top(&s);
    assert_eq!(s.power(spinneret), Some(4));
    // Both Bears block it: 4 damage, 2 to each, is 4 or more at once.
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            bears
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: spinneret,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1, "once for all its damage");
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    assert!(s.play_permissions.iter().any(|p| p.card == forest));
}

/// Electro's Bolt: "deals 4 damage to target creature. Mayhem {1}{R}":
/// discarded this turn, it's cast from the graveyard for {1}{R}.
#[test]
fn electros_bolt_is_cast_with_mayhem_after_being_discarded() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ELECTROS_BOLT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &ELECTROS_BOLT).unwrap();
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &ELECTROS_BOLT).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(angel)],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::tap(&mountains)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P0, &ELECTROS_BOLT).is_some());
}

/// Spider-Verse: "The legend rule doesn't apply to Spiders you control":
/// a second legendary Spider with the same name stays.
#[test]
fn spider_verse_exempts_spiders_from_the_legend_rule() {
    let spider = || {
        CardDefinition::creature(
            OracleId::new("test-spider"),
            "Test Spider",
            "{0}",
            &["Spider", "Hero"],
            1,
            1,
        )
        .legendary()
    };
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_VERSE])
        .permanent(P0, spider())
        .card_in_hand(P0, spider())
        .build();
    let card = s.find_in_hand_named(P0, "Test Spider").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.pending, None, "no legend rule choice");
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Test Spider")
            .count(),
        2
    );
}

/// Spider-Verse: a spell cast from anywhere other than the hand may be
/// copied, once each turn.
#[test]
fn spider_verse_copies_a_spell_cast_from_the_graveyard_once_each_turn() {
    let insight = || {
        CardDefinition::instant(OracleId::new("test-insight"), "Test Insight", "{0}")
            .spell(vec![], Effect::gain_life(3))
            .with_ability(Ability::flashback("{0}"))
    };
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_VERSE])
        .card_in_graveyard(P0, insight())
        .card_in_graveyard(P0, insight())
        .build();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::default()
    };
    let cards: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let s = cast_from(&s, P0, cards[0], vec![], flashback.clone()).unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.stack.len(), 2, "the spell and its copy");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 26);
    // Only once each turn.
    let s = cast_from(&s, P0, cards[1], vec![], flashback).unwrap();
    assert_eq!(s.stack.len(), 1, "no trigger the second time");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 29);
}

/// Spider-Verse: "If the copy is a permanent spell, it gains haste": the
/// token the copy becomes has haste.
#[test]
fn spider_verse_gives_a_copied_permanent_spell_haste() {
    let drifter = CardDefinition::creature(
        OracleId::new("test-drifter"),
        "Test Drifter",
        "{2}",
        &["Drix"],
        2,
        2,
    )
    .with_ability(Ability::warp_from_graveyard())
    .with_ability(Ability::warp_with("{0}", vec![]));
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_VERSE])
        .card_in_graveyard(P0, drifter)
        .build();
    let card = s.player(P0).graveyard[0];
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Warp),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    let s = resolve_top(&s);
    let token = s
        .permanents()
        .find(|o| o.card.is_token)
        .expect("the copy became a token")
        .id;
    assert!(s.has_keyword(token, Keyword::Haste));
}

/// J. Jonah Jameson suspects up to one target creature as he enters (rule
/// 701.60a): it has menace and can't block (701.60c). A creature of his
/// controller's with menace attacking makes a Treasure.
#[test]
fn j_jonah_jameson_suspects_and_rewards_menace_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[J_JONAH_JAMESON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &J_JONAH_JAMESON,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().suspected);
    assert!(s.has_keyword(bear, Keyword::Menace));

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1, "the Treasure trigger");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Rule 701.60c: a suspected creature can't block; suspecting nothing
/// ("up to one") is fine.
#[test]
fn a_suspected_creature_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[J_JONAH_JAMESON])
        .mana(P1, ManaType::Red, 3)
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &J_JONAH_JAMESON,
        vec![],
        Payment::from_pool(),
    ));
    let nothing = choose_targets(&s, P1, vec![]);
    assert!(!nothing.object(bear).unwrap().suspected);
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bear)]));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[lions], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocking = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: lions,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocking.is_err(), "suspected: can't block");
}

/// Spider-Punk's riot (rule 702.136a): as it enters, a +1/+1 counter or
/// haste, its controller's choice.
#[test]
fn spider_punk_riots() {
    let s = Scenario::new()
        .hand(P0, &[SPIDER_PUNK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPIDER_PUNK, vec![], Payment::from_pool()));
    let punk = enter_choice_for(&s, &SPIDER_PUNK);
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::Riot,
            ..
        })
    ));
    let counter = option(&s, P0, 1);
    assert_eq!(
        (counter.power(punk), counter.toughness(punk)),
        (Some(3), Some(2))
    );
    assert!(!counter.has_keyword(punk, Keyword::Haste));
    let haste = option(&s, P0, 0);
    assert_eq!(haste.power(punk), Some(2));
    assert!(haste.has_keyword(punk, Keyword::Haste));
}

/// Spider-Punk gives other Spiders riot: a granted riot works as the
/// Spider enters (rules 614.12, 702.136a); a non-Spider has none.
#[test]
fn spider_punk_grants_riot_to_other_spiders() {
    let spider = CardDefinition::creature(
        OracleId::new("test-spider"),
        "Test Spider",
        "{G}",
        &["Spider"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_PUNK])
        .card_in_hand(P0, spider)
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-spider"),
        vec![],
        Payment::from_pool(),
    ));
    let spider = enter_choice_for(&s, &OracleId::new("test-spider"));
    let s = option(&s, P0, 1);
    assert_eq!(s.power(spider), Some(2));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.pending.is_none(), "a Bear has no riot");
}

/// Spider-Punk: damage can't be prevented (rule 615.12).
#[test]
fn spider_punk_damage_cant_be_prevented() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_PUNK, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::Named("shield".into()), 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Electro, Assaulting Battery: its controller doesn't lose unspent red
/// mana as steps and phases end (rule 106.4); other mana still empties.
/// Casting an instant adds {R}.
#[test]
fn electro_keeps_unspent_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ELECTRO_ASSAULTING_BATTERY])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Red), 3, "two left, one from the trigger");
    assert_eq!(pool.get(ManaType::Green), 0);
}

/// Player 0 discards `card` with a Discarder and casts it from the
/// graveyard for its mayhem cost, paid from the pool.
fn cast_with_mayhem(s: &GameState, card: &OracleId) -> GameState {
    let in_hand = s.find_in_hand(P0, card).unwrap();
    let s = discard_for_life(s, in_hand);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let in_graveyard = s.find_in_graveyard(P0, card).unwrap();
    cast_from(
        &s,
        P0,
        in_graveyard,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::from_pool()
        },
    )
    .unwrap()
}

/// Angry Rabble: a spell with mana value 4 or more deals 1 damage to each
/// opponent (a smaller one doesn't); {5}{R} puts two +1/+1 counters on it.
#[test]
fn angry_rabble_pings_on_big_spells_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRY_RABBLE])
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 6)
        .build();
    let rabble = s.find_on_battlefield(P0, &ANGRY_RABBLE).unwrap();
    let small = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(small.stack.len(), 1, "mana value 2: no trigger");
    let big = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert_eq!(big.stack.len(), 2);
    let big = resolve_top(&big);
    assert_eq!(big.player(P1).life, 19);

    let index = ability_index(&s, rabble, "{5}{R}");
    let s = activate(&s, P0, rabble, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.power(rabble), s.toughness(rabble)), (Some(4), Some(4)));
}

/// Gwen Stacy: entering, she exiles the top card of the library, which
/// may be played while she's controlled; she transforms for
/// {2}{U}{R}{W} into Ghost-Spider.
#[test]
fn gwen_stacy_exiles_the_top_card_to_play_and_transforms() {
    let s = Scenario::new()
        .hand(P0, &[GWEN_STACY_GHOST_SPIDER])
        .battlefield(P0, &[ISLAND, PLAINS])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GWEN_STACY_GHOST_SPIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let mountain = exiled(&s, &MOUNTAIN);
    let permission = s
        .play_permissions
        .iter()
        .find(|p| p.card == mountain)
        .expect("may play it");
    assert_eq!(permission.until, PlayUntil::WhileYouControlSource);
    let played = apply(
        &s,
        GameAction::play_land(P0, mountain).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());

    let gwen = s.find_on_battlefield(P0, &GWEN_STACY_GHOST_SPIDER).unwrap();
    let index = ability_index(&s, gwen, "Transform Gwen Stacy");
    // Summoning sickness doesn't matter: no {T} in the cost.
    let blue = Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND));
    let white = Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS));
    let payment = Payment {
        mana_sources: [blue.mana_sources, white.mana_sources].concat(),
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, gwen, index, vec![], payment).unwrap());
    assert_eq!(face_name(&s, gwen), "Ghost-Spider");
    assert!(s.has_keyword(gwen, Keyword::Flying));
}

/// Ghost-Spider: removing two counters exiles the top card, playable this
/// turn; playing a land from exile or casting a spell from exile puts a
/// +1/+1 counter on it.
#[test]
fn ghost_spider_digs_and_grows_from_exile() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[GWEN_STACY_GHOST_SPIDER])
        .counters(P0, &GWEN_STACY_GHOST_SPIDER, CounterKind::PlusOnePlusOne, 4)
        .library(P0, &[FOREST, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ghost = s.find_on_battlefield(P0, &GWEN_STACY_GHOST_SPIDER).unwrap();
    assert_eq!(s.power(ghost), Some(8));
    let index = ability_index(&s, ghost, "Remove two counters");
    let remove_two = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            ghost,
            CounterKind::PlusOnePlusOne,
            2,
        )])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, ghost, index, vec![], remove_two.clone()).unwrap());
    assert_eq!(s.power(ghost), Some(6));
    let forest = exiled(&s, &FOREST);
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "a land played from exile");
    let s = resolve_top(&s);
    assert_eq!(s.power(ghost), Some(7));

    let s = resolve_top(&activate(&s, P0, ghost, index, vec![], remove_two).unwrap());
    assert_eq!(s.power(ghost), Some(5));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "a spell cast from exile");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(ghost), Some(6));
    assert_eq!(s.player(P1).life, 17);
}

/// Heroes' Hangout, Date Night: of the top two cards exiled, the chosen
/// one may be played until the end of your next turn, the other not.
#[test]
fn heroes_hangout_date_night_plays_one_of_two() {
    let s = Scenario::new()
        .hand(P0, &[HEROES_HANGOUT])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEROES_HANGOUT,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let mountain = exiled(&s, &MOUNTAIN);
    let forest = exiled(&s, &FOREST);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    let permitted: Vec<ObjectId> = s.play_permissions.iter().map(|p| p.card).collect();
    assert_eq!(permitted, vec![forest]);
    assert!(!permitted.contains(&mountain));
    assert_eq!(s.play_permissions[0].until, PlayUntil::EndOfYourNextTurn);
}

/// Heroes' Hangout, Patrol Night: one or two target creatures each get
/// +1/+0 and first strike.
#[test]
fn heroes_hangout_patrol_night_pumps_one_or_two() {
    let s = Scenario::new()
        .hand(P0, &[HEROES_HANGOUT])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let two = resolve_top(&cast_mode(
        &s,
        P0,
        &HEROES_HANGOUT,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((two.power(bear), two.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(two.power(lions), Some(3));
    assert!(two.has_keyword(bear, Keyword::FirstStrike));
    assert!(two.has_keyword(lions, Keyword::FirstStrike));
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &HEROES_HANGOUT,
        vec![Target::Object(bear), Target::Unchosen],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(one.power(bear), Some(3));
    assert_eq!(one.power(lions), Some(2));
    assert!(!one.has_keyword(lions, Keyword::FirstStrike));
}

/// Hobgoblin: whenever you discard a card, it gets +2/+0.
#[test]
fn hobgoblin_grows_when_you_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[HOBGOBLIN_MANTLED_MARAUDER])
        .permanent(P0, discarder())
        .hand(P0, &[FOREST])
        .build();
    let hob = s
        .find_on_battlefield(P0, &HOBGOBLIN_MANTLED_MARAUDER)
        .unwrap();
    assert!(s.has_keyword(hob, Keyword::Flying));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    // The trigger goes on the stack above the Discarder's ability.
    let s = discard_for_life(&s, forest);
    assert_eq!((s.power(hob), s.toughness(hob)), (Some(3), Some(2)));
}

/// Masked Meower: discard a card and sacrifice it to draw a card.
#[test]
fn masked_meower_trades_itself_and_a_card_for_a_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[MASKED_MEOWER])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let meower = s.find_on_battlefield(P0, &MASKED_MEOWER).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let index = ability_index(&s, meower, "Draw a card");
    let s = activate(
        &s,
        P0,
        meower,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &MASKED_MEOWER).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Maximum Carnage I: until your next turn, each creature attacks each
/// combat if able (and a player other than you if able).
#[test]
fn maximum_carnage_makes_creatures_attack() {
    let s = Scenario::new()
        .hand(P0, &[MAXIMUM_CARNAGE])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAXIMUM_CARNAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "chapter I");
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let none = apply(
        &s,
        GameAction::declare_attackers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "the Bear attacks if able");
    let s = attack(&s, P1, &[bear], P0);
    assert!(s.object(bear).unwrap().tapped);
}

/// Maximum Carnage II adds {R}{R}{R}; III deals 5 damage to each opponent.
#[test]
fn maximum_carnage_adds_mana_then_deals_five() {
    let chapter = |lore: u32| {
        // A Saga placed by Scenario has its first lore counter already.
        let mut position = Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[MAXIMUM_CARNAGE]);
        if lore > 0 {
            position = position.counters(P0, &MAXIMUM_CARNAGE, CounterKind::lore(), lore);
        }
        let s = position.build();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        resolve_top(&s)
    };
    let two = chapter(0);
    assert_eq!(two.player(P0).mana_pool.get(ManaType::Red), 3);
    let three = chapter(1);
    assert_eq!(three.player(P1).life, 15);
}

/// Molten Man: entering, it fetches a basic Mountain tapped; it gets
/// +1/+1 for each Mountain; leaving, its controller sacrifices a land.
#[test]
fn molten_man_fetches_a_mountain_grows_and_costs_a_land() {
    let s = Scenario::new()
        .hand(P0, &[MOLTEN_MAN_INFERNO_INCARNATE])
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .library(P0, &[MOUNTAIN, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOLTEN_MAN_INFERNO_INCARNATE,
        vec![],
        Payment::from_pool(),
    ));
    let man = s
        .find_on_battlefield(P0, &MOLTEN_MAN_INFERNO_INCARNATE)
        .unwrap();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let mountain = *s
            .player(P0)
            .library
            .iter()
            .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&MOUNTAIN))
            .unwrap();
        choose(&s, P0, vec![mountain])
    } else {
        s
    };
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert_eq!(mountains.len(), 2);
    assert!(mountains.iter().any(|m| s.object(*m).unwrap().tapped));
    assert_eq!((s.power(man), s.toughness(man)), (Some(2), Some(2)));

    // Bolted, it leaves: sacrifice one of the three lands.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(man)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &MOLTEN_MAN_INFERNO_INCARNATE)
            .is_some()
    );
    let s = resolve_top(&s);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.find_all_on_battlefield(P0, &MOUNTAIN).len(), 2);
}

/// Raging Goblinoids: mayhem {2}{R} from the graveyard; it has haste.
#[test]
fn raging_goblinoids_is_cast_with_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[RAGING_GOBLINOIDS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast_with_mayhem(&s, &RAGING_GOBLINOIDS));
    let goblinoids = s.find_on_battlefield(P0, &RAGING_GOBLINOIDS).unwrap();
    assert!(s.has_keyword(goblinoids, Keyword::Haste));
}

/// Spider-Islanders: mayhem {1}{R} from the graveyard.
#[test]
fn spider_islanders_is_cast_with_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[SPIDER_ISLANDERS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast_with_mayhem(&s, &SPIDER_ISLANDERS));
    assert!(s.find_on_battlefield(P0, &SPIDER_ISLANDERS).is_some());
}

/// Romantic Rendezvous: discard a card, then draw two.
#[test]
fn romantic_rendezvous_discards_then_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[ROMANTIC_RENDEZVOUS, FOREST])
        .library(P0, &[ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROMANTIC_RENDEZVOUS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Shadow of the Goblin, Unreliable Visions: at your first main phase,
/// discard a card and, if you did, draw one; with an empty hand, no draw.
#[test]
fn shadow_of_the_goblin_rummages_at_first_main() {
    let rummage = |hand: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[SHADOW_OF_THE_GOBLIN])
            .hand(P0, hand)
            .library(P0, &[ISLAND])
            .build();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        assert_eq!(s.turn.step, Step::PrecombatMain);
        resolve_top(&s)
    };
    let s = rummage(&[FOREST]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = rummage(&[]);
    assert!(s.player(P0).hand.is_empty(), "nothing discarded: no draw");
}

/// Shadow of the Goblin, Undying Vengeance: a spell cast from the
/// graveyard or a land played from exile deals 1 damage to each opponent;
/// a spell from the hand doesn't.
#[test]
fn shadow_of_the_goblin_punishes_plays_from_elsewhere() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_OF_THE_GOBLIN])
        .permanent(P0, discarder())
        .hand(P0, &[SPIDER_ISLANDERS, HEROES_HANGOUT])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_with_mayhem(&s, &SPIDER_ISLANDERS);
    assert_eq!(s.stack.len(), 2, "cast from the graveyard");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 19);

    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEROES_HANGOUT,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.stack.is_empty(), "cast from the hand");
    let mountain = exiled(&s, &MOUNTAIN);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![mountain])
    } else {
        s
    };
    let s = apply(
        &s,
        GameAction::play_land(P0, mountain).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "a land played from exile");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Shock deals 2 damage to any target.
#[test]
fn shock_deals_two() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
}

/// Shocker: entering, 2 damage to target creature and 2 to its
/// controller; first strike only during your turn.
#[test]
fn shocker_shocks_a_creature_and_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[SHOCKER_UNSHAKABLE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCKER_UNSHAKABLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 18);
    let shocker = s.find_on_battlefield(P0, &SHOCKER_UNSHAKABLE).unwrap();
    assert!(s.has_keyword(shocker, Keyword::FirstStrike));

    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHOCKER_UNSHAKABLE])
        .build();
    let shocker = theirs.find_on_battlefield(P0, &SHOCKER_UNSHAKABLE).unwrap();
    assert!(!theirs.has_keyword(shocker, Keyword::FirstStrike));
}

/// Spider-Gwen: whenever she becomes tapped, you may discard a card to
/// draw one.
#[test]
fn spider_gwen_rummages_when_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_GWEN_FREE_SPIRIT])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let gwen = s.find_on_battlefield(P0, &SPIDER_GWEN_FREE_SPIRIT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[gwen], P1);
    assert_eq!(s.stack.len(), 1, "she became tapped");
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&s, P0, vec![forest]);
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
    assert!(yes.find_in_hand(P0, &ISLAND).is_some());
    let no = choose(&s, P0, vec![]);
    assert!(no.find_in_hand(P0, &FOREST).is_some());
    assert!(no.find_in_hand(P0, &ISLAND).is_none());
}

/// Stegron: discarded from the hand for {1}{R}, target creature you
/// control gets +3/+1 and becomes a Dinosaur in addition to its types.
#[test]
fn stegron_dinosaur_formula_from_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[STEGRON_THE_DINOSAUR_MAN])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stegron = s.find_in_hand(P0, &STEGRON_THE_DINOSAUR_MAN).unwrap();
    let index = ability_index(&s, stegron, "Dinosaur Formula");
    let s = activate(
        &s,
        P0,
        stegron,
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &STEGRON_THE_DINOSAUR_MAN).is_some());
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(3)));
    let subtypes = s.characteristics(bear).unwrap().subtypes;
    assert!(subtypes.iter().any(|t| t == "Dinosaur"));
    assert!(subtypes.iter().any(|t| t == "Bear"));
}

/// Superior Foes: a big spell lets you exile the top card to play until
/// the next card is exiled with it; declining exiles nothing.
#[test]
fn superior_foes_exiles_the_top_card_until_the_next() {
    let s = Scenario::new()
        .battlefield(P0, &[SUPERIOR_FOES_OF_SPIDER_MAN])
        .hand(P0, &[SERRA_ANGEL, SERRA_ANGEL])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::White, 10)
        .build();
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.exile.is_empty());
    let s = option(&s, P0, 1);
    let mountain = exiled(&s, &MOUNTAIN);
    assert!(s.play_permissions.iter().any(|p| p.card == mountain));
    let s = resolve_top(&s);
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let forest = exiled(&s, &FOREST);
    let permitted: Vec<ObjectId> = s.play_permissions.iter().map(|p| p.card).collect();
    assert_eq!(permitted, vec![forest], "the Mountain's permission ended");
}

/// Taxi Driver: {1}, {T}: target creature gains haste.
#[test]
fn taxi_driver_gives_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[TAXI_DRIVER, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let taxi = s.find_on_battlefield(P0, &TAXI_DRIVER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, taxi, "gains haste");
    let s = activate(
        &s,
        P0,
        taxi,
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.object(taxi).unwrap().tapped);
}

/// Wisecrack: the creature deals damage equal to its power to itself;
/// if it's attacking, 2 damage to its controller too.
#[test]
fn wisecrack_turns_a_creature_on_itself() {
    let s = Scenario::new()
        .hand(P0, &[WISECRACK])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WISECRACK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 20, "not attacking");

    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[WISECRACK])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WISECRACK,
        vec![Target::Object(bear)],
        Payment::tap(&mountains),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 18, "attacking");
}
