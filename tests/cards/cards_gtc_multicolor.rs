//! Behaviour tests for the multicolored Gatecrash (GTC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Plenty of blue and black mana.
fn rich(sc: Scenario) -> Scenario {
    sc.mana(P0, ManaType::Blue, 8).mana(P0, ManaType::Black, 8)
}

/// Casts `card` and resolves it up to its encode choice (or a decision of its
/// own before that).
fn cast_spell(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Answers the encode choice (rule 702.99a): the card goes encoded on `on`.
fn encode(s: &GameState, on: ObjectId) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            })
        ),
        "the encode choice: {:?}",
        s.pending
    );
    choose(s, P0, vec![on])
}

/// `attacker` hits P1; the encoded trigger resolves and its copy is cast
/// free at `targets` and resolves (rule 702.99a).
fn copy_on_hit(s: &GameState, attacker: ObjectId, targets: Vec<Target>) -> GameState {
    let s = resolve_top(&hit_unblocked(s, attacker));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let copy = *copy;
    resolve_top(&cast_from(&s, P0, copy, targets, free()).unwrap())
}

#[test]
fn call_of_the_nightwing_makes_a_flying_horror_and_again() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[CALL_OF_THE_NIGHTWING])
            .battlefield(P0, &[GRIZZLY_BEARS]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = encode(&cast_spell(&s, &CALL_OF_THE_NIGHTWING, vec![]), bears);
    let horror = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Horror Token")
        .unwrap()
        .id;
    let c = s.characteristics(horror).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
    assert_eq!(c.colors, vec![Color::Blue, Color::Black]);
    assert!(s.has_keyword(horror, Keyword::Flying));
    let s = copy_on_hit(&s, bears, vec![]);
    assert_eq!(s.creatures_controlled_by(P0).len(), 3);
}

#[test]
fn paranoid_delusions_mills_three_and_again() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[PARANOID_DELUSIONS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P1, &[FOREST; 10]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = encode(
        &cast_spell(&s, &PARANOID_DELUSIONS, vec![Target::Player(P1)]),
        bears,
    );
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let s = copy_on_hit(&s, bears, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 6);
}

#[test]
fn whispering_madness_draws_the_greatest_number_discarded() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[WHISPERING_MADNESS, FOREST])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[FOREST, FOREST, FOREST])
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = encode(&cast_spell(&s, &WHISPERING_MADNESS, vec![]), bears);
    // P0 discarded one card, P1 three: each draws three.
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Evolve (rule 702.100) -----

/// Casts `card` from hand and resolves everything it causes.
fn enter(s: &GameState, card: &OracleId) -> GameState {
    let mut s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn elusive_krasis_cant_be_blocked_and_evolves() {
    let s = Scenario::new()
        .battlefield(P0, &[ELUSIVE_KRASIS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let me = s.find_on_battlefield(P0, &ELUSIVE_KRASIS).unwrap();
    let s = enter(&s, &GRIZZLY_BEARS);
    assert_eq!(plus_counters(&s, me), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let block = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: me,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(block.is_err(), "can't be blocked");
}

#[test]
fn fathom_mage_may_draw_whenever_a_counter_is_put_on_it() {
    let s = Scenario::new()
        .battlefield(P0, &[FATHOM_MAGE])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Green, 2)
        .build();
    let me = s.find_on_battlefield(P0, &FATHOM_MAGE).unwrap();
    // Evolve puts a counter on it: its trigger asks whether to draw.
    let mut s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    // The creature enters, evolve triggers and resolves, then the draw trigger.
    for _ in 0..4 {
        if s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    assert_eq!(plus_counters(&s, me), 1);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 0);
    let drawn = option(&s, P0, 1);
    assert_eq!(drawn.player(P0).hand.len(), 1);
}

#[test]
fn shambleshark_has_flash_and_evolves() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAMBLESHARK])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let me = s.find_on_battlefield(P0, &SHAMBLESHARK).unwrap();
    assert!(s.has_keyword(me, Keyword::Flash));
    // 2/2 isn't bigger than 2/1 in power, but is in toughness.
    let s = enter(&s, &GRIZZLY_BEARS);
    assert_eq!(plus_counters(&s, me), 1);
}

#[test]
fn master_biomancer_makes_other_creatures_enter_bigger_mutants() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_BIOMANCER])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let me = s.find_on_battlefield(P0, &MASTER_BIOMANCER).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Its power, 2, as the Bears enters: two counters; a Mutant from the start.
    assert_eq!(plus_counters(&s, bears), 2);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let c = s.characteristics(bears).unwrap();
    assert!(c.subtypes.iter().any(|t| t == "Mutant"));
    assert!(c.subtypes.iter().any(|t| t == "Bear"));
    // Not itself.
    assert_eq!(plus_counters(&s, me), 0);
    let me_c = s.characteristics(me).unwrap();
    assert!(!me_c.subtypes.iter().any(|t| t == "Mutant"));
}

#[test]
fn master_biomancer_does_not_affect_an_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MASTER_BIOMANCER])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus_counters(&s, bears), 0);
}

// ----- Battalion and bloodrush (ability words, rule 207.2c) -----

/// P0 attacks P1 with `card` and `others` (0 to 3) of its other creatures
/// (Grizzly Bears, Llanowar Elves, Serra Angel). P1 has a Grizzly Bears and
/// a Bear token. Returns the state right after attackers are declared
/// (a trigger's targets may be pending) and the attacker.
fn battalion_attack(card: &OracleId, others: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[card.clone(), GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2),
        )
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, card).unwrap();
    let mut attackers = vec![me];
    for c in [GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL]
        .iter()
        .take(others)
    {
        attackers.push(s.find_on_battlefield(P0, c).unwrap());
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    (attack(&s, P0, &attackers, P1), me)
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn settle_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let mut s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 attacks with a Grizzly Bears and, from the declare attackers step,
/// bloodrushes `card` (in hand, its cost paid by tapping `lands`) onto it.
fn bloodrush_onto_attacker(card: &OracleId, lands: &[OracleId]) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, lands)
        .battlefield(P1, &[GRIZZLY_BEARS]);
    sc = sc.library(P0, &[FOREST; 8]).library(P1, &[FOREST; 8]);
    let s = sc.build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(&s, hand_card, "Bloodrush");
    // Not before it attacks: "target attacking creature".
    assert!(
        activate(
            &s,
            P0,
            hand_card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &[bears], P1);
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    for land in lands {
        s = act(&s, GameAction::activate(P0, land, 0).build());
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hand_card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P0, card).is_some(),
        "discarded as a cost"
    );
    (s, bears)
}

#[test]
fn firemane_avenger_deals_three_and_gains_three_with_battalion() {
    let (s, me) = battalion_attack(&FIREMANE_AVENGER, 2);
    assert!(s.has_keyword(me, Keyword::Flying));
    let s = settle_trigger(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn ordruun_veteran_gains_double_strike_with_battalion() {
    let (s, me) = battalion_attack(&ORDRUUN_VETERAN, 2);
    let s = settle_trigger(&s, vec![]);
    assert!(s.has_keyword(me, Keyword::DoubleStrike));
}

#[test]
fn wojek_halberdiers_gains_first_strike_with_battalion() {
    let (s, me) = battalion_attack(&WOJEK_HALBERDIERS, 2);
    assert!(!s.has_keyword(me, Keyword::FirstStrike));
    let s = settle_trigger(&s, vec![]);
    assert!(s.has_keyword(me, Keyword::FirstStrike));
}

#[test]
fn ghor_clan_rampager_has_trample_and_bloodrushes_it() {
    let (s, bears) = bloodrush_onto_attacker(&GHOR_CLAN_RAMPAGER, &[MOUNTAIN, FOREST]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(6)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn zhur_taa_swine_bloodrushes_plus_five_plus_four() {
    let (s, bears) = bloodrush_onto_attacker(&ZHUR_TAA_SWINE, &[MOUNTAIN, FOREST, FOREST]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(6)));
}

#[test]
fn rubblehulk_is_as_big_as_your_lands_and_bloodrushes_for_them() {
    let s = Scenario::new()
        .battlefield(P0, &[RUBBLEHULK, FOREST, MOUNTAIN, FOREST])
        .build();
    let me = s.find_on_battlefield(P0, &RUBBLEHULK).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(3)));
    // Bloodrushed from hand with three lands (tapped for its {1}{R}{G}).
    let (s, bears) = bloodrush_onto_attacker(&RUBBLEHULK, &[FOREST, MOUNTAIN, FOREST]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

// ===== Gold cards, hybrids and Guildmages =====

fn pool(sc: Scenario, mana: &[(ManaType, u32)]) -> Scenario {
    mana.iter().fold(sc, |sc, (m, n)| sc.mana(P0, *m, *n))
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Casts `card` (X = `x`) from P0's hand with the pool and resolves it.
fn cast_x_resolve(s: &GameState, card: &OracleId, x: u32, targets: Vec<Target>) -> GameState {
    resolve_top(&cast_x(s, P0, card, targets, x, Payment::from_pool()))
}

/// Casts an extort permanent's `card` for P0 with the extort payment paid or
/// declined; returns both players' life.
fn extort_life(card: OracleId, pay_it: bool) -> (i32, i32) {
    let s = Scenario::new()
        .battlefield(P0, &[card])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    );
    assert_eq!(s.stack.len(), 2, "the extort trigger above the spell");
    let s = resolve_top(&s);
    let s = pay(&s, P0, pay_it.then(Payment::from_pool));
    (s.player(P0).life, s.player(P1).life)
}

fn paid_by_sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

#[test]
fn alms_beast_gives_its_blockers_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[ALMS_BEAST])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let beast = s.find_on_battlefield(P0, &ALMS_BEAST).unwrap();
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[beast], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(!s.has_keyword(bears[0], Keyword::Lifelink));
    let s = block(&s, P1, bears[0], beast);
    assert!(s.has_keyword(bears[0], Keyword::Lifelink), "blocking it");
    assert!(
        !s.has_keyword(bears[1], Keyword::Lifelink),
        "not in combat with it"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 22, "the blocker's damage gained life");
}

#[test]
fn alms_beast_gives_a_creature_it_blocks_lifelink() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ALMS_BEAST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let beast = s.find_on_battlefield(P0, &ALMS_BEAST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, beast, bears);
    assert!(s.has_keyword(bears, Keyword::Lifelink), "blocked by it");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 22);
}

#[test]
fn cartel_aristocrat_sacrifices_another_creature_for_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[CARTEL_ARISTOCRAT, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &CARTEL_ARISTOCRAT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, me, "protection from the color");
    assert!(
        activate(&s, P0, me, i, vec![], paid_by_sacrificing(me)).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, me, i, vec![], paid_by_sacrificing(bears)).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(me)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from red"
    );
}

#[test]
fn drakewing_krasis_flies_and_tramples() {
    let s = Scenario::new().battlefield(P0, &[DRAKEWING_KRASIS]).build();
    let me = s.find_on_battlefield(P0, &DRAKEWING_KRASIS).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying) && s.has_keyword(me, Keyword::Trample));
    assert_eq!(pt(&s, me), (Some(3), Some(1)));
}

#[test]
fn executioners_swing_needs_a_creature_that_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, PLAINS, SWAMP])
        .hand(P0, &[EXECUTIONERS_SWING])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let lands: Vec<ObjectId> = [PLAINS, SWAMP]
        .iter()
        .map(|l| s.find_on_battlefield(P0, l).unwrap())
        .collect();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EXECUTIONERS_SWING,
            vec![Target::Object(angel)],
            Payment::tap(&lands)
        )
        .is_err(),
        "no creature has dealt damage yet"
    );
    // Combat damage to the opponent counts: the Bears attacks and connects.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        try_cast(
            &s,
            P0,
            &EXECUTIONERS_SWING,
            vec![Target::Object(angel)],
            Payment::tap(&lands)
        )
        .is_err(),
        "the Angel didn't deal damage"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXECUTIONERS_SWING,
        vec![Target::Object(bears)],
        Payment::tap(&lands),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn fortress_cyclops_grows_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[FORTRESS_CYCLOPS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, &FORTRESS_CYCLOPS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me], P1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, me), (Some(6), Some(3)));
}

#[test]
fn fortress_cyclops_toughens_when_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FORTRESS_CYCLOPS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, &FORTRESS_CYCLOPS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, me, bears);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, me), (Some(3), Some(6)));
}

#[test]
fn foundry_champion_deals_damage_equal_to_your_creatures() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[FOUNDRY_CHAMPION])
            .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS]),
        &[(ManaType::Red, 3), (ManaType::White, 3)],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUNDRY_CHAMPION,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_trigger(&s, vec![Target::Player(P1)]);
    // The two Bears and the Champion itself.
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn foundry_champion_pumps_with_red_and_white() {
    let s = pool(
        Scenario::new().battlefield(P0, &[FOUNDRY_CHAMPION]),
        &[(ManaType::Red, 1), (ManaType::White, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &FOUNDRY_CHAMPION).unwrap();
    let i = ability_index(&s, me, "{R}:");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let j = ability_index(&s, me, "{W}:");
    let s = resolve_top(&activate(&s, P0, me, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, me), (Some(5), Some(5)));
}

#[test]
fn frenzied_tilling_destroys_a_land_and_fetches_a_tapped_basic() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[FRENZIED_TILLING])
            .battlefield(P1, &[FOREST])
            .library(P0, &[MOUNTAIN, FOREST]),
        &[(ManaType::Red, 3), (ManaType::Green, 2)],
    )
    .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRENZIED_TILLING,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![find_in_library(&s, P0, &MOUNTAIN).unwrap()])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).expect("fetched");
    assert!(s.object(mountain).unwrap().tapped, "tapped");
}

#[test]
fn ground_assault_deals_damage_equal_to_your_lands() {
    let two_lands = pool(
        Scenario::new()
            .hand(P0, &[GROUND_ASSAULT])
            .battlefield(P0, &[FOREST, FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        &[(ManaType::Red, 1), (ManaType::Green, 1)],
    )
    .build();
    let bears = two_lands.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &two_lands,
        P0,
        &GROUND_ASSAULT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "2 damage"
    );
    let one_land = pool(
        Scenario::new()
            .hand(P0, &[GROUND_ASSAULT])
            .battlefield(P0, &[FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        &[(ManaType::Red, 1), (ManaType::Green, 1)],
    )
    .build();
    let bears = one_land.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &one_land,
        P0,
        &GROUND_ASSAULT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "1 damage"
    );
}

#[test]
fn hydroform_makes_a_land_a_flying_elemental_until_end_of_turn() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[HYDROFORM])
            .battlefield(P1, &[FOREST]),
        &[(ManaType::Green, 1), (ManaType::Blue, 1)],
    )
    .library(P0, &[FOREST; 8])
    .library(P1, &[FOREST; 8])
    .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HYDROFORM,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Elemental"));
    assert_eq!(pt(&s, forest), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.number >= 2);
    let c = s.characteristics(forest).unwrap();
    assert!(!c.types.contains(&CardType::Creature), "until end of turn");
}

#[test]
fn kingpins_pet_flies_and_extorts() {
    let s = Scenario::new().battlefield(P0, &[KINGPINS_PET]).build();
    let me = s.find_on_battlefield(P0, &KINGPINS_PET).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying));
    assert_eq!(extort_life(KINGPINS_PET, true), (21, 19));
    assert_eq!(extort_life(KINGPINS_PET, false), (20, 20));
}

#[test]
fn martial_glory_pumps_two_creatures() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[MARTIAL_GLORY])
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL]),
        &[(ManaType::Red, 1), (ManaType::White, 1)],
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARTIAL_GLORY,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(5), Some(2)));
    assert_eq!(pt(&s, angel), (Some(4), Some(7)));
}

#[test]
fn martial_glory_may_target_the_same_creature_twice() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[MARTIAL_GLORY])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        &[(ManaType::Red, 1), (ManaType::White, 1)],
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARTIAL_GLORY,
        vec![Target::Object(bears), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
}

#[test]
fn mortus_strider_returns_to_hand_when_it_dies() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[MORTUS_STRIDER])
            .hand(P0, &[LIGHTNING_BOLT]),
        &[(ManaType::Red, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &MORTUS_STRIDER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &MORTUS_STRIDER).is_some());
    assert!(s.find_in_graveyard(P0, &MORTUS_STRIDER).is_none());
}

#[test]
fn nimbus_swimmer_enters_with_x_counters() {
    let s = pool(
        Scenario::new().hand(P0, &[NIMBUS_SWIMMER]),
        &[
            (ManaType::Green, 1),
            (ManaType::Blue, 1),
            (ManaType::Colorless, 3),
        ],
    )
    .build();
    let s = cast_x_resolve(&s, &NIMBUS_SWIMMER, 3, vec![]);
    let me = s.find_on_battlefield(P0, &NIMBUS_SWIMMER).unwrap();
    assert_eq!(pt(&s, me), (Some(3), Some(3)));
    assert!(s.has_keyword(me, Keyword::Flying));
}

#[test]
fn nimbus_swimmer_with_x_zero_dies() {
    let s = pool(
        Scenario::new().hand(P0, &[NIMBUS_SWIMMER]),
        &[(ManaType::Green, 1), (ManaType::Blue, 1)],
    )
    .build();
    let s = cast_x_resolve(&s, &NIMBUS_SWIMMER, 0, vec![]);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P0, &NIMBUS_SWIMMER).is_some());
}

#[test]
fn psychic_strike_counters_and_mills_its_controller() {
    let s = pool(
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[PSYCHIC_STRIKE])
            .library(P1, &[FOREST; 5]),
        &[
            (ManaType::Blue, 1),
            (ManaType::Black, 1),
            (ManaType::Colorless, 1),
        ],
    )
    .mana(P1, ManaType::Green, 2)
    .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSYCHIC_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
    assert_eq!(s.player(P1).library.len(), 3, "milled two");
    assert_eq!(s.player(P0).library.len(), 0);
}

#[test]
fn purge_the_profane_discards_two_and_gains_two() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[PURGE_THE_PROFANE])
            .hand(P1, &[FOREST, FOREST, FOREST]),
        &[(ManaType::White, 2), (ManaType::Black, 2)],
    )
    .build();
    let s = cast(
        &s,
        P0,
        &PURGE_THE_PROFANE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let hand = s.player(P1).hand.clone();
        choose(&s, P1, hand[..2].to_vec())
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn purge_the_profane_with_a_small_hand_still_gains_life() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[PURGE_THE_PROFANE])
            .hand(P1, &[FOREST]),
        &[(ManaType::White, 2), (ManaType::Black, 2)],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PURGE_THE_PROFANE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 0);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn ruination_wurm_is_a_7_6() {
    let s = Scenario::new().battlefield(P0, &[RUINATION_WURM]).build();
    let me = s.find_on_battlefield(P0, &RUINATION_WURM).unwrap();
    assert_eq!(pt(&s, me), (Some(7), Some(6)));
}

#[test]
fn spark_trooper_attacks_with_lifelink_and_sacrifices_itself_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SPARK_TROOPER])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, &SPARK_TROOPER).unwrap();
    assert!(s.has_keyword(me, Keyword::Trample));
    assert!(s.has_keyword(me, Keyword::Lifelink));
    assert!(s.has_keyword(me, Keyword::Haste));
    let s = hit_unblocked(&s, me);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).life, 26);
    assert!(s.find_in_graveyard(P0, &SPARK_TROOPER).is_some());
}

#[test]
fn treasury_thrull_extorts_and_returns_a_card_when_attacking() {
    assert_eq!(extort_life(TREASURY_THRULL, true), (21, 19));
    let s = Scenario::new()
        .battlefield(P0, &[TREASURY_THRULL])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, &TREASURY_THRULL).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me], P1);
    let _ = forest; // not a legal target: only the Bears is offered
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn truefire_paladin_pumps_and_gains_first_strike() {
    let s = pool(
        Scenario::new().battlefield(P0, &[TRUEFIRE_PALADIN]),
        &[(ManaType::Red, 2), (ManaType::White, 2)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &TRUEFIRE_PALADIN).unwrap();
    assert!(s.has_keyword(me, Keyword::Vigilance));
    let i = ability_index(&s, me, "gets +2/+0");
    let j = ability_index(&s, me, "first strike");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, me), (Some(4), Some(2)));
    assert!(!s.has_keyword(me, Keyword::FirstStrike));
    let s = resolve_top(&activate(&s, P0, me, j, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(me, Keyword::FirstStrike));
}

#[test]
fn urban_evolution_draws_three_and_allows_an_extra_land() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[URBAN_EVOLUTION, FOREST, FOREST])
            .library(P0, &[FOREST; 5]),
        &[(ManaType::Green, 4), (ManaType::Blue, 1)],
    )
    .build();
    let s = cast_x_resolve(&s, &URBAN_EVOLUTION, 0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 5);
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.player(P0).hand.len(), 3);
}

// ----- Hybrid cards -----

#[test]
fn arrows_of_justice_hits_attackers_and_blockers_only() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[ARROWS_OF_JUSTICE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8]),
        &[(ManaType::Red, 3)],
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ARROWS_OF_JUSTICE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking or blocking"
    );
    // The Bears blocks P0's attacker: now it is a legal target.
    let s = Scenario::new()
        .hand(P0, &[ARROWS_OF_JUSTICE])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let angel = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[angel], P1);
    let s = resolve_stack(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: angel,
            }],
        )
        .build(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARROWS_OF_JUSTICE,
        vec![Target::Object(bears)],
        Payment::tap(&lands),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn beckon_apparition_exiles_a_card_and_makes_a_flying_spirit() {
    let s = Scenario::new()
        .hand(P0, &[BECKON_APPARITION])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BECKON_APPARITION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    let spirit = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Spirit Token")
        .expect("a Spirit token");
    assert_eq!(spirit.controller, P0);
    assert!(s.has_keyword(spirit.id, Keyword::Flying));
    assert_eq!(pt(&s, spirit.id), (Some(1), Some(1)));
}

#[test]
fn biomass_mutation_sets_base_power_and_toughness_of_your_creatures() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[BIOMASS_MUTATION])
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        &[(ManaType::Green, 2), (ManaType::Colorless, 1)],
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_x_resolve(&s, &BIOMASS_MUTATION, 1, vec![]);
    assert_eq!(pt(&s, bears), (Some(1), Some(1)));
    assert_eq!(pt(&s, angel), (Some(1), Some(1)));
    assert_eq!(pt(&s, theirs), (Some(2), Some(2)));
}

#[test]
fn biomass_mutation_x_larger_than_the_creature_grows_it() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[BIOMASS_MUTATION])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        &[(ManaType::Green, 2), (ManaType::Colorless, 4)],
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_x_resolve(&s, &BIOMASS_MUTATION, 4, vec![]);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
}

fn bioshift_scenario() -> GameState {
    pool(
        Scenario::new()
            .hand(P0, &[BIOSHIFT])
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 3),
        &[(ManaType::Green, 1)],
    )
    .build()
}

#[test]
fn bioshift_moves_a_chosen_number_of_counters() {
    let s = bioshift_scenario();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIOSHIFT,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = option(&s, P0, 2);
    assert_eq!(plus_counters(&s, angel), 1);
    assert_eq!(plus_counters(&s, bears), 2);
}

#[test]
fn bioshift_may_move_none() {
    let s = bioshift_scenario();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIOSHIFT,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert_eq!(plus_counters(&s, angel), 3);
    assert_eq!(plus_counters(&s, bears), 0);
}

#[test]
fn bioshift_needs_two_different_creatures_with_the_same_controller() {
    let s = bioshift_scenario();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    for targets in [
        vec![Target::Object(angel), Target::Object(angel)],
        vec![Target::Object(angel), Target::Object(elves)],
    ] {
        assert!(
            try_cast(&s, P0, &BIOSHIFT, targets, Payment::from_pool()).is_err(),
            "illegal second target"
        );
    }
    assert!(
        try_cast(
            &s,
            P0,
            &BIOSHIFT,
            vec![Target::Object(angel), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn boros_reckoner_deals_the_damage_it_was_dealt_to_any_target() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[BOROS_RECKONER])
            .hand(P0, &[LIGHTNING_BOLT]),
        &[(ManaType::Red, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &BOROS_RECKONER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    // The trigger asks for a target even though Reckoner is dealt lethal damage.
    let s = settle_trigger(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &BOROS_RECKONER).is_some());
}

#[test]
fn boros_reckoner_gains_first_strike() {
    let s = pool(
        Scenario::new().battlefield(P0, &[BOROS_RECKONER]),
        &[(ManaType::Red, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &BOROS_RECKONER).unwrap();
    assert!(!s.has_keyword(me, Keyword::FirstStrike));
    let i = ability_index(&s, me, "first strike");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(me, Keyword::FirstStrike));
}

#[test]
fn burning_tree_emissary_adds_red_and_green_when_it_enters() {
    let s = pool(
        Scenario::new().hand(P0, &[BURNING_TREE_EMISSARY]),
        &[(ManaType::Green, 2)],
    )
    .build();
    let s = cast(&s, P0, &BURNING_TREE_EMISSARY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the trigger uses the stack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn coerced_confession_draws_for_each_creature_card_milled() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[COERCED_CONFESSION])
            .library(P0, &[FOREST; 4])
            .library(P1, &[GRIZZLY_BEARS, FOREST, SERRA_ANGEL, FOREST, FOREST]),
        &[(ManaType::Black, 1), (ManaType::Colorless, 4)],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COERCED_CONFESSION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 2, "two creature cards milled");
}

#[test]
fn coerced_confession_draws_nothing_without_creature_cards() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[COERCED_CONFESSION])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 5]),
        &[(ManaType::Blue, 1), (ManaType::Colorless, 4)],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COERCED_CONFESSION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn deathcult_rogue_can_only_be_blocked_by_rogues() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHCULT_ROGUE])
        .battlefield(P1, &[GRIZZLY_BEARS, DEATHCULT_ROGUE])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let mine = s.find_on_battlefield(P0, &DEATHCULT_ROGUE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let rogue = s.find_on_battlefield(P1, &DEATHCULT_ROGUE).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mine], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        try_declare_blocks(&s, P1, &[(bears, mine)]).is_err(),
        "a Bear can't block it"
    );
    assert!(
        try_declare_blocks(&s, P1, &[(rogue, mine)]).is_ok(),
        "a Rogue can"
    );
}

#[test]
fn gift_of_orzhova_gives_plus_one_flying_and_lifelink() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[GIFT_OF_ORZHOVA])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        &[(ManaType::White, 3)],
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIFT_OF_ORZHOVA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

#[test]
fn immortal_servitude_returns_creatures_with_mana_value_x() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[IMMORTAL_SERVITUDE])
            .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, LLANOWAR_ELVES, FOREST])
            .graveyard(P1, &[GRIZZLY_BEARS]),
        &[(ManaType::White, 3), (ManaType::Colorless, 2)],
    )
    .build();
    let s = cast_x_resolve(&s, &IMMORTAL_SERVITUDE, 2, vec![]);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
            .count(),
        1
    );
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "yours only"
    );
}

#[test]
fn merfolk_of_the_depths_can_be_cast_at_instant_speed() {
    let s = pool(
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[MERFOLK_OF_THE_DEPTHS]),
        &[(ManaType::Green, 6)],
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERFOLK_OF_THE_DEPTHS,
        vec![],
        Payment::from_pool(),
    ));
    let me = s.find_on_battlefield(P0, &MERFOLK_OF_THE_DEPTHS).unwrap();
    assert_eq!(pt(&s, me), (Some(4), Some(2)));
}

/// P0 hits P1 with Nightveil Specter (P1's library: `top` over a Forest) and
/// moves on to the second main phase; returns that state and the exiled card.
fn specter_exiles(top: OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTVEIL_SPECTER, FOREST, FOREST])
        .library(P0, &[FOREST; 8])
        .library(P1, &[top, FOREST])
        .build();
    let me = s.find_on_battlefield(P0, &NIGHTVEIL_SPECTER).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying));
    let s = resolve_top(&hit_unblocked(&s, me));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let exiled = exiled_owned_by(&s, P1);
    assert_eq!(exiled.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    (s, exiled[0])
}

#[test]
fn nightveil_specter_lets_you_cast_the_exiled_spell() {
    let (s, exiled) = specter_exiles(GRIZZLY_BEARS);
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::tap(&forests)).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).expect("cast");
    assert_eq!(s.object(bears).unwrap().owner, P1);
}

#[test]
fn nightveil_specter_lets_you_play_the_exiled_land() {
    let (s, exiled) = specter_exiles(MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, exiled).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn pit_fight_makes_two_creatures_fight() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[PIT_FIGHT])
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        &[(ManaType::Red, 2)],
    )
    .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    for targets in [
        vec![Target::Object(mine), Target::Object(mine)],
        vec![Target::Object(theirs), Target::Object(mine)],
    ] {
        assert!(
            try_cast(&s, P0, &PIT_FIGHT, targets, Payment::from_pool()).is_err(),
            "same creature / not yours"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIT_FIGHT,
        vec![Target::Object(angel), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // It may fight another creature you control, too.
    let _ = mine;
}

#[test]
fn rubblebelt_raiders_grows_for_each_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[RUBBLEBELT_RAIDERS, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, &RUBBLEBELT_RAIDERS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me, bears, elves], P1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, me), 3);
    assert_eq!(pt(&s, me), (Some(6), Some(6)));
}

#[test]
fn rubblebelt_raiders_attacking_alone_gets_one_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[RUBBLEBELT_RAIDERS, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, &RUBBLEBELT_RAIDERS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me], P1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, me), 1);
}

#[test]
fn shattering_blow_exiles_an_artifact_only() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[SHATTERING_BLOW])
            .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS]),
        &[(ManaType::Red, 2)],
    )
    .build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHATTERING_BLOW,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTERING_BLOW,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(
        exiled_owned_by(&s, P1)
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Ornithopter")
    );
}

#[test]
fn primal_visitation_gives_plus_three_and_haste() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[PRIMAL_VISITATION])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        &[
            (ManaType::Red, 1),
            (ManaType::Green, 1),
            (ManaType::Colorless, 3),
        ],
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIMAL_VISITATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn biovisionary_wins_with_four_of_them_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BIOVISIONARY, BIOVISIONARY, BIOVISIONARY, BIOVISIONARY],
        )
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

#[test]
fn biovisionary_with_three_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOVISIONARY, BIOVISIONARY, BIOVISIONARY])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty(), "no trigger without four");
    assert_eq!(s.status, GameStatus::InProgress);
}

#[test]
fn dinrova_horror_bounces_a_permanent_and_its_owner_discards() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[DINROVA_HORROR])
            .hand(P1, &[SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        &[
            (ManaType::Blue, 1),
            (ManaType::Black, 1),
            (ManaType::Colorless, 4),
        ],
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &DINROVA_HORROR, vec![], Payment::from_pool()));
    let s = settle_trigger(&s, vec![Target::Object(bears)]);
    // P1 holds the Angel and the returned Bears: discards one of them.
    assert_eq!(s.player(P1).hand.len(), 2);
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P1, vec![angel]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Charms, planeswalker and other gold spells -----

/// Casts `card` from P0's hand with the modes (and X) given, paying with the
/// pool, and resolves it.
fn cast_modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
    x: u32,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let builder = GameAction::cast(P0, id);
    let builder = if modes.len() == 1 {
        builder.mode(modes[0])
    } else {
        builder.modes(modes)
    };
    resolve_top(&act(
        s,
        builder
            .targets(targets)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
    ))
}

fn flying_token(power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature_token("Bird", &[Color::Blue], &["Bird"], power, toughness)
        .with_keywords(&[Keyword::Flying])
}

#[test]
fn dimir_charm_counters_a_sorcery_but_not_other_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[CRATERIZE, GRIZZLY_BEARS])
        .hand(P0, &[DIMIR_CHARM])
        .battlefield(P0, &[FOREST])
        .mana(P1, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast(
        &s,
        P1,
        &CRATERIZE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let craterize = spell_at(&s, 0);
    let id = s.find_in_hand(P0, &DIMIR_CHARM).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .mode(0)
            .targets(vec![Target::Object(craterize)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.find_in_graveyard(P1, &CRATERIZE).is_some(), "countered");
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn dimir_charm_cant_counter_a_creature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DIMIR_CHARM])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bears = spell_at(&s, 0);
    let id = s.find_in_hand(P0, &DIMIR_CHARM).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, id)
                .mode(0)
                .targets(vec![Target::Object(bears)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn dimir_charm_destroys_a_creature_with_power_two_or_less() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[DIMIR_CHARM])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL]),
        &[(ManaType::Blue, 1), (ManaType::Black, 1)],
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let id = s.find_in_hand(P0, &DIMIR_CHARM).unwrap();
    let cast_on = |s: &GameState, t: ObjectId| {
        apply(
            s,
            GameAction::cast(P0, id)
                .mode(1)
                .targets(vec![Target::Object(t)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_on(&s, angel).is_err(), "power 4");
    let s = resolve_top(&cast_on(&s, bears).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn dimir_charm_puts_one_of_three_back_and_mills_the_rest() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[DIMIR_CHARM])
            .library(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, LLANOWAR_ELVES, FOREST]),
        &[(ManaType::Blue, 1), (ManaType::Black, 1)],
    )
    .build();
    let s = cast_modes(&s, &DIMIR_CHARM, vec![2], vec![Target::Player(P1)], 0);
    let angel = s
        .player(P1)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel");
    let angel = angel.expect("the Angel is still in the library");
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).library[0], angel, "on top");
    assert_eq!(
        s.player(P1).graveyard.len(),
        2,
        "the other two looked-at cards"
    );
}

#[test]
fn gruul_charm_stops_creatures_without_flying_from_blocking() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[GRUUL_CHARM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8]),
        &[(ManaType::Red, 1), (ManaType::Green, 1)],
    )
    .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_modes(&s, &GRUUL_CHARM, vec![0], vec![], 0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mine], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(theirs, mine)]).is_err());
}

#[test]
fn gruul_charm_regains_control_of_permanents_you_own() {
    let s = Scenario::new()
        .hand(P0, &[GRUUL_CHARM, HARMLESS_OFFERING])
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = give_away(&s, P0, bears);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    let id = s.find_in_hand(P0, &GRUUL_CHARM).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .mode(1)
            .payment(Payment::tap(&lands))
            .build(),
    ));
    assert_eq!(s.object(bears).map(|o| o.controller), Some(P0));
}

#[test]
fn gruul_charm_deals_three_to_each_flier() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[GRUUL_CHARM])
            .battlefield(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .permanent(P1, flying_token(2, 2)),
        &[(ManaType::Red, 1), (ManaType::Green, 1)],
    )
    .build();
    let s = cast_modes(&s, &GRUUL_CHARM, vec![2], vec![], 0);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
        "4/4 survives"
    );
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "no flying"
    );
    assert!(
        s.permanents().all(|o| o.card.name != "Bird Token"),
        "the 2/2 flier died"
    );
}

#[test]
fn orzhov_charm_returns_a_creature_and_its_auras() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[ORZHOV_CHARM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &GIFT_OF_ORZHOVA, P0, &GRIZZLY_BEARS),
        &[(ManaType::White, 1), (ManaType::Black, 1)],
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_modes(&s, &ORZHOV_CHARM, vec![0], vec![Target::Object(bears)], 0);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_hand(P0, &GIFT_OF_ORZHOVA).is_some(),
        "the Aura too"
    );
}

#[test]
fn orzhov_charm_destroys_a_creature_and_costs_its_toughness() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[ORZHOV_CHARM])
            .battlefield(P1, &[SERRA_ANGEL]),
        &[(ManaType::White, 1), (ManaType::Black, 1)],
    )
    .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_modes(&s, &ORZHOV_CHARM, vec![1], vec![Target::Object(angel)], 0);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 16);
}

#[test]
fn orzhov_charm_reanimates_a_creature_with_mana_value_one_or_less() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[ORZHOV_CHARM])
            .graveyard(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS]),
        &[(ManaType::White, 1), (ManaType::Black, 1)],
    )
    .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let id = s.find_in_hand(P0, &ORZHOV_CHARM).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, id)
                .mode(2)
                .targets(vec![Target::Object(bears)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 2"
    );
    let s = cast_modes(&s, &ORZHOV_CHARM, vec![2], vec![Target::Object(elves)], 0);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

#[test]
fn simic_charm_pumps_hexproofs_or_bounces() {
    let base = || {
        pool(
            Scenario::new()
                .hand(P0, &[SIMIC_CHARM])
                .battlefield(P0, &[GRIZZLY_BEARS])
                .battlefield(P1, &[GRIZZLY_BEARS]),
            &[(ManaType::Green, 1), (ManaType::Blue, 1)],
        )
        .build()
    };
    let s = base();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let pumped = cast_modes(&s, &SIMIC_CHARM, vec![0], vec![Target::Object(mine)], 0);
    assert_eq!(pt(&pumped, mine), (Some(5), Some(5)));
    let hexproof = cast_modes(&s, &SIMIC_CHARM, vec![1], vec![], 0);
    assert!(hexproof.has_keyword(mine, Keyword::Hexproof));
    assert!(!hexproof.has_keyword(theirs, Keyword::Hexproof));
    let bounced = cast_modes(&s, &SIMIC_CHARM, vec![2], vec![Target::Object(theirs)], 0);
    assert!(bounced.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn merciless_eviction_exiles_one_kind_of_permanent() {
    let base = || {
        pool(
            Scenario::new()
                .hand(P0, &[MERCILESS_EVICTION])
                .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER, DOMRI_RADE])
                .attached(P1, &GIFT_OF_ORZHOVA, P0, &GRIZZLY_BEARS),
            &[
                (ManaType::White, 1),
                (ManaType::Black, 1),
                (ManaType::Colorless, 4),
            ],
        )
        .build()
    };
    let on_bf = |s: &GameState, name: &str| s.permanents().any(|o| o.card.name == name);
    let artifacts = cast_modes(&base(), &MERCILESS_EVICTION, vec![0], vec![], 0);
    assert!(!on_bf(&artifacts, "Ornithopter") && on_bf(&artifacts, "Grizzly Bears"));
    let creatures = cast_modes(&base(), &MERCILESS_EVICTION, vec![1], vec![], 0);
    assert!(!on_bf(&creatures, "Grizzly Bears") && on_bf(&creatures, "Domri Rade"));
    assert!(!on_bf(&creatures, "Ornithopter"), "an artifact creature");
    let enchantments = cast_modes(&base(), &MERCILESS_EVICTION, vec![2], vec![], 0);
    assert!(!on_bf(&enchantments, "Gift of Orzhova") && on_bf(&enchantments, "Grizzly Bears"));
    let walkers = cast_modes(&base(), &MERCILESS_EVICTION, vec![3], vec![], 0);
    assert!(!on_bf(&walkers, "Domri Rade") && on_bf(&walkers, "Ornithopter"));
}

#[test]
fn clan_defiance_runs_each_chosen_mode_with_the_same_x() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[CLAN_DEFIANCE])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .permanent(P1, flying_token(2, 2)),
        &[
            (ManaType::Red, 1),
            (ManaType::Green, 1),
            (ManaType::Colorless, 2),
        ],
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bird = s
        .permanents()
        .find(|o| o.card.name == "Bird Token")
        .map(|o| o.id)
        .unwrap();
    let s = cast_modes(
        &s,
        &CLAN_DEFIANCE,
        vec![0, 1, 2],
        vec![
            Target::Object(bird),
            Target::Object(bears),
            Target::Player(P1),
        ],
        2,
    );
    assert_eq!(s.player(P1).life, 18);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.permanents().all(|o| o.card.name != "Bird Token"));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "no target"
    );
    let _ = angel;
}

#[test]
fn clan_defiance_may_choose_just_one_mode() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[CLAN_DEFIANCE])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        &[
            (ManaType::Red, 1),
            (ManaType::Green, 1),
            (ManaType::Colorless, 1),
        ],
    )
    .build();
    let id = s.find_in_hand(P0, &CLAN_DEFIANCE).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .modes(vec![2])
            .targets(vec![Target::Player(P1)])
            .x(1)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn mystic_genesis_counters_a_spell_and_makes_an_ooze_of_its_mana_value() {
    let s = pool(
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[SERRA_ANGEL])
            .hand(P0, &[MYSTIC_GENESIS]),
        &[
            (ManaType::Green, 1),
            (ManaType::Blue, 2),
            (ManaType::Colorless, 2),
        ],
    )
    .mana(P1, ManaType::White, 5)
    .build();
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let angel = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTIC_GENESIS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let ooze = s
        .permanents()
        .find(|o| o.card.name == "Ooze Token")
        .expect("an Ooze");
    assert_eq!(ooze.controller, P0);
    assert_eq!(pt(&s, ooze.id), (Some(5), Some(5)));
}

#[test]
fn domri_rade_plus_one_takes_a_creature_from_the_top() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[DOMRI_RADE])
            .library(P0, &[top, FOREST])
            .build()
    };
    let s = build(GRIZZLY_BEARS);
    let domri = s.find_on_battlefield(P0, &DOMRI_RADE).unwrap();
    let i = ability_index(&s, domri, "+1: Look at the top card");
    let s = resolve_top(&activate(&s, P0, domri, i, vec![], Payment::default()).unwrap());
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let top = s.player(P0).library[0];
        choose(&s, P0, vec![top])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(domri).unwrap().counter(&CounterKind::Loyalty), 4);
    let s = build(FOREST);
    let domri = s.find_on_battlefield(P0, &DOMRI_RADE).unwrap();
    let s = resolve_top(&activate(&s, P0, domri, i, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none(), "a land isn't offered");
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn domri_rade_minus_two_makes_your_creature_fight_another() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_RADE, SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let domri = s.find_on_battlefield(P0, &DOMRI_RADE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, domri, "−2: Target creature you control fights");
    for bad in [
        vec![Target::Object(angel), Target::Object(angel)],
        vec![Target::Object(theirs), Target::Object(angel)],
    ] {
        assert!(
            activate(&s, P0, domri, i, bad, Payment::default()).is_err(),
            "same creature / not yours"
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            domri,
            i,
            vec![Target::Object(angel), Target::Object(theirs)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(domri).unwrap().counter(&CounterKind::Loyalty), 1);
}

#[test]
fn domri_rade_minus_seven_gives_an_emblem_that_empowers_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_RADE, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &DOMRI_RADE, CounterKind::Loyalty, 4)
        .build();
    let domri = s.find_on_battlefield(P0, &DOMRI_RADE).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, domri, "−7: You get an emblem");
    let s = resolve_top(&activate(&s, P0, domri, i, vec![], Payment::default()).unwrap());
    for k in [
        Keyword::DoubleStrike,
        Keyword::Trample,
        Keyword::Hexproof,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(mine, k), "{k:?}");
        assert!(!s.has_keyword(theirs, k), "{k:?} only for your creatures");
    }
}

#[test]
fn gruul_ragebeast_makes_each_entering_creature_fight_an_opposing_one() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[GRUUL_RAGEBEAST])
            .hand(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        &[(ManaType::White, 5)],
    )
    .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    let s = settle_trigger(&s, vec![Target::Object(theirs)]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

#[test]
fn gruul_ragebeast_fights_when_it_enters_itself() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[GRUUL_RAGEBEAST])
            .battlefield(P1, &[SERRA_ANGEL]),
        &[
            (ManaType::Red, 1),
            (ManaType::Green, 1),
            (ManaType::Colorless, 5),
        ],
    )
    .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRUUL_RAGEBEAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_trigger(&s, vec![Target::Object(angel)]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "6 damage");
}

#[test]
fn gruul_ragebeast_needs_an_opposing_creature_to_trigger() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[GRUUL_RAGEBEAST])
            .hand(P0, &[GRIZZLY_BEARS]),
        &[(ManaType::Green, 2)],
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "no target, no trigger");
}

#[test]
fn high_priest_of_penance_destroys_a_nonland_permanent_when_dealt_damage() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[HIGH_PRIEST_OF_PENANCE])
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .hand(P0, &[LIGHTNING_BOLT]),
        &[(ManaType::Red, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &HIGH_PRIEST_OF_PENANCE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    // Dealt lethal damage, it still triggers; a land isn't a legal target.
    let s = settle_trigger(&s, vec![Target::Object(bears)]);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HIGH_PRIEST_OF_PENANCE).is_some());
}

#[test]
fn high_priest_of_penance_may_decline_to_destroy() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[HIGH_PRIEST_OF_PENANCE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SHOCK]),
        &[(ManaType::Red, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &HIGH_PRIEST_OF_PENANCE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    let s = settle_trigger(&s, vec![Target::Object(bears)]);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Auras, Guildmages and the rest of the gold creatures -----

#[test]
fn one_thousand_lashes_stops_combat_and_abilities_and_drains_its_controller() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[ONE_THOUSAND_LASHES])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8]),
        &[(ManaType::White, 2), (ManaType::Black, 2)],
    )
    .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ONE_THOUSAND_LASHES,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    // Its mana ability can't be activated either.
    assert!(
        apply(
            &s,
            GameAction::activate(P1, elves, 0).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 19, "its controller lost 1 life");
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn one_thousand_lashes_enchanted_creature_cant_attack() {
    let s = Scenario::new()
        .hand(P0, &[ONE_THOUSAND_LASHES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ONE_THOUSAND_LASHES,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
}

#[test]
fn soul_ransom_steals_the_creature_and_an_opponent_can_buy_it_back() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[SOUL_RANSOM])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[FOREST, FOREST, MOUNTAIN])
            .library(P0, &[FOREST; 5]),
        &[(ManaType::Blue, 3), (ManaType::Black, 1)],
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_RANSOM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0, "you control it");
    let aura = s.find_on_battlefield(P0, &SOUL_RANSOM).unwrap();
    let i = ability_index(&s, aura, "Discard two cards");
    let two = s.player(P1).hand[..2].to_vec();
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Discard(*id)).collect(),
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, aura, i, vec![], pay(&[])).is_err(),
        "only your opponents may activate it"
    );
    // The opponent needs priority: pass to them with the stack empty is a
    // step change, so activate in the main phase once it's theirs.
    let s = act(&s, GameAction::pass(P0));
    let s = if s.priority == Some(P1) {
        s
    } else {
        panic!("expected priority for P1: {:?}", s.priority)
    };
    let s = resolve_top(&activate(&s, P1, aura, i, vec![], pay(&two)).unwrap());
    assert!(s.find_in_graveyard(P1, &SOUL_RANSOM).is_none());
    assert!(
        s.find_in_graveyard(P0, &SOUL_RANSOM).is_some(),
        "its owner's"
    );
    assert_eq!(s.object(bears).unwrap().controller, P1, "back");
    assert_eq!(s.player(P0).hand.len(), 2, "its controller drew two");
}

#[test]
fn obzedat_drains_and_returns_with_haste_at_your_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[OBZEDAT_GHOST_COUNCIL])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 2)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OBZEDAT_GHOST_COUNCIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_trigger(&s, vec![Target::Player(P1)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(
        s.find_on_battlefield(P0, &OBZEDAT_GHOST_COUNCIL).is_none(),
        "exiled"
    );
    // Not at the opponent's upkeep, but at yours.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &OBZEDAT_GHOST_COUNCIL).is_none());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = settle_trigger(&resolve_stack(&s), vec![Target::Player(P1)]);
    let me = s
        .find_on_battlefield(P0, &OBZEDAT_GHOST_COUNCIL)
        .expect("returned");
    assert!(s.has_keyword(me, Keyword::Haste));
    assert_eq!(
        (s.player(P0).life, s.player(P1).life),
        (24, 16),
        "enters again"
    );
}

#[test]
fn obzedat_may_stay_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[OBZEDAT_GHOST_COUNCIL])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.find_on_battlefield(P0, &OBZEDAT_GHOST_COUNCIL).is_some());
    assert!(s.stack.is_empty(), "nothing was set up");
}

#[test]
fn skarrg_guildmage_gives_trample_and_animates_a_land() {
    let s = pool(
        Scenario::new().battlefield(P0, &[SKARRG_GUILDMAGE, GRIZZLY_BEARS, FOREST]),
        &[
            (ManaType::Red, 2),
            (ManaType::Green, 2),
            (ManaType::Colorless, 1),
        ],
    )
    .build();
    let me = s.find_on_battlefield(P0, &SKARRG_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, me, "gain trample");
    let j = ability_index(&s, me, "4/4 Elemental");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Trample) && s.has_keyword(me, Keyword::Trample));
    assert!(
        !s.has_keyword(forest, Keyword::Trample),
        "a land, not yet a creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            j,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
    assert_eq!(pt(&s, forest), (Some(4), Some(4)));
    assert!(!s.has_keyword(forest, Keyword::Trample), "it came later");
}

#[test]
fn sunhome_guildmage_pumps_the_team_and_makes_hasty_soldiers() {
    let s = pool(
        Scenario::new().battlefield(P0, &[SUNHOME_GUILDMAGE, GRIZZLY_BEARS]),
        &[
            (ManaType::Red, 2),
            (ManaType::White, 2),
            (ManaType::Colorless, 3),
        ],
    )
    .build();
    let me = s.find_on_battlefield(P0, &SUNHOME_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, me, "+1/+0");
    let j = ability_index(&s, me, "Soldier");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bears), (Some(3), Some(2)));
    let s = resolve_top(&activate(&s, P0, me, j, vec![], Payment::from_pool()).unwrap());
    let soldier = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Soldier Token")
        .expect("a Soldier");
    assert!(s.has_keyword(soldier.id, Keyword::Haste));
    assert_eq!(pt(&s, soldier.id), (Some(1), Some(1)));
    let colors = s.characteristics(soldier.id).unwrap().colors;
    assert!(colors.len() == 2 && colors.contains(&Color::White) && colors.contains(&Color::Red));
}

#[test]
fn zameck_guildmage_adds_counters_cumulatively_and_draws_by_removing_one() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[ZAMECK_GUILDMAGE])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 4]),
        &[(ManaType::Green, 4), (ManaType::Blue, 2)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &ZAMECK_GUILDMAGE).unwrap();
    let i = ability_index(&s, me, "additional +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus_counters(&s, bears), 2, "cumulative");
    assert_eq!(plus_counters(&s, me), 0, "already on the battlefield");
}

#[test]
fn zameck_guildmage_removes_a_counter_to_draw() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[ZAMECK_GUILDMAGE, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .library(P0, &[FOREST; 4]),
        &[(ManaType::Green, 1), (ManaType::Blue, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &ZAMECK_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, me, "Draw a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    bears,
                    CounterKind::PlusOnePlusOne,
                    1,
                )])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 0);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn vizkopa_guildmage_gives_lifelink_and_drains_for_life_you_gain() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[VIZKOPA_GUILDMAGE, GRIZZLY_BEARS])
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8]),
        &[
            (ManaType::White, 2),
            (ManaType::Black, 2),
            (ManaType::Colorless, 2),
        ],
    )
    .build();
    let me = s.find_on_battlefield(P0, &VIZKOPA_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, me, "gains lifelink");
    let j = ability_index(&s, me, "Whenever you gain life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&activate(&s, P0, me, j, vec![], Payment::from_pool()).unwrap());
    let s = hit_unblocked(&s, bears);
    let s = resolve_stack(&s);
    // 2 combat damage, then 2 lost for the 2 gained.
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn duskmantle_guildmage_drains_for_each_card_put_into_their_graveyard() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[DUSKMANTLE_GUILDMAGE])
            .library(P1, &[FOREST; 6])
            .library(P0, &[FOREST; 6]),
        &[
            (ManaType::Blue, 2),
            (ManaType::Black, 2),
            (ManaType::Colorless, 3),
        ],
    )
    .build();
    let me = s.find_on_battlefield(P0, &DUSKMANTLE_GUILDMAGE).unwrap();
    let i = ability_index(&s, me, "Whenever a card is put");
    let j = ability_index(&s, me, "mills two");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            j,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18, "one for each milled card");
}

#[test]
fn duskmantle_seer_makes_each_player_lose_life_equal_to_their_top_card() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DUSKMANTLE_SEER])
        .library(P0, &[SERRA_ANGEL, FOREST, FOREST, FOREST])
        .library(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_stack(&s);
    // The Angel (5) and the Bears (2): both are put into their owner's hand.
    assert_eq!(s.player(P0).life, 15);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn duskmantle_seer_with_a_land_on_top_loses_no_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DUSKMANTLE_SEER])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn deathpact_angel_leaves_a_cleric_that_brings_it_back() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[DEATHPACT_ANGEL])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT]),
        &[(ManaType::Red, 2)],
    )
    .build();
    let angel = s.find_on_battlefield(P0, &DEATHPACT_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let bolt = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(angel)],
            Payment {
                pool: Some(vec![0]),
                ..Payment::default()
            },
        ))
    };
    let s = bolt(&s);
    let s = bolt(&s);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &DEATHPACT_ANGEL).is_some());
    let cleric = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Cleric Token")
        .expect("a Cleric token");
    assert_eq!(pt(&s, cleric.id), (Some(1), Some(1)));
}

#[test]
fn deathpact_angel_cleric_returns_a_card_named_deathpact_angel() {
    let s = pool(
        Scenario::new()
            .permanent(
                P0,
                cards::token(&cards::token_ids::CLERIC_1_1_WHITE_BLACK).unwrap(),
            )
            .graveyard(P0, &[DEATHPACT_ANGEL, GRIZZLY_BEARS]),
        &[
            (ManaType::White, 1),
            (ManaType::Black, 2),
            (ManaType::Colorless, 3),
        ],
    )
    .build();
    let cleric = s
        .permanents()
        .find(|o| o.card.name == "Cleric Token")
        .map(|o| o.id)
        .unwrap();
    let i = ability_index(&s, cleric, "Return a card named Deathpact Angel");
    let angel = s.find_in_graveyard(P0, &DEATHPACT_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            cleric,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "only a card with that name"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cleric,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &DEATHPACT_ANGEL).is_some());
    assert!(s.object(cleric).is_none(), "sacrificed as a cost");
}

#[test]
fn signal_the_clans_puts_one_of_three_different_creatures_into_your_hand() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[SIGNAL_THE_CLANS])
            .library(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL, FOREST]),
        &[(ManaType::Red, 1), (ManaType::Green, 1)],
    )
    .build();
    let found: Vec<ObjectId> = s.player(P0).library[..3].to_vec();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIGNAL_THE_CLANS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, found);
    assert_eq!(s.player(P0).hand.len(), 1, "one of them, at random");
    assert_eq!(s.player(P0).library.len(), 3, "the rest are shuffled in");
}

#[test]
fn signal_the_clans_with_a_repeated_name_only_shuffles() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[SIGNAL_THE_CLANS])
            .library(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, SERRA_ANGEL, FOREST]),
        &[(ManaType::Red, 1), (ManaType::Green, 1)],
    )
    .build();
    let found: Vec<ObjectId> = s.player(P0).library[..3].to_vec();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIGNAL_THE_CLANS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, found);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn unexpected_results_may_cast_a_nonland_card_for_free() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[UNEXPECTED_RESULTS])
            .library(P0, &[GRIZZLY_BEARS]),
        &[(ManaType::Green, 3), (ManaType::Blue, 1)],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNEXPECTED_RESULTS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_some(), "the free cast is offered");
    let top = s.player(P0).library[0];
    let s = resolve_stack(&cast_from(&s, P0, top, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P0, &UNEXPECTED_RESULTS).is_some(),
        "not returned for a nonland"
    );
}

#[test]
fn unexpected_results_returns_to_hand_when_a_land_is_put_onto_the_battlefield() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[UNEXPECTED_RESULTS])
            .library(P0, &[FOREST]),
        &[(ManaType::Green, 3), (ManaType::Blue, 1)],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNEXPECTED_RESULTS,
        vec![],
        Payment::from_pool(),
    ));
    let yes = option(&s, P0, 1);
    assert!(yes.find_on_battlefield(P0, &FOREST).is_some());
    assert!(yes.find_in_hand(P0, &UNEXPECTED_RESULTS).is_some());
    assert!(yes.find_in_graveyard(P0, &UNEXPECTED_RESULTS).is_none());
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P0, &FOREST).is_none());
    assert!(no.find_in_graveyard(P0, &UNEXPECTED_RESULTS).is_some());
}

#[test]
fn vizkopa_confessor_exiles_one_of_the_revealed_cards_for_life_paid() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[VIZKOPA_CONFESSOR])
            .hand(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST]),
        &[(ManaType::White, 3), (ManaType::Black, 3)],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIZKOPA_CONFESSOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_trigger(&s, vec![Target::Player(P1)]);
    // Pay 2 life.
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, 2);
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 18);
    // The opponent picks two of their cards to reveal.
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![angel, bears]);
    // You choose one of the revealed cards and exile it.
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_none());
    assert!(exiled_owned_by(&s, P1).len() == 1);
}

fn confessor_with(life: usize, hand: &[OracleId]) -> GameState {
    let s = pool(
        Scenario::new()
            .hand(P0, &[VIZKOPA_CONFESSOR])
            .hand(P1, hand),
        &[(ManaType::White, 3), (ManaType::Black, 3)],
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIZKOPA_CONFESSOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_trigger(&s, vec![Target::Player(P1)]);
    let s = option(&s, P0, life);
    if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        pay(&s, P0, Some(Payment::default()))
    } else {
        s
    }
}

#[test]
fn vizkopa_confessor_paying_no_life_reveals_nothing() {
    let s = confessor_with(0, &[GRIZZLY_BEARS, FOREST]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(exiled_owned_by(&s, P1).is_empty());
}

#[test]
fn vizkopa_confessor_with_fewer_cards_than_life_paid_reveals_the_whole_hand() {
    let s = confessor_with(3, &[GRIZZLY_BEARS]);
    assert_eq!(s.player(P0).life, 17);
    // The only card is revealed and exiled without a choice.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).hand.len(), 0);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

#[test]
fn lazav_becomes_a_copy_of_a_creature_card_put_into_an_opponents_graveyard() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[LAZAV_DIMIR_MASTERMIND])
            .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
            .hand(P0, &[SHOCK, SHOCK]),
        &[(ManaType::Red, 2)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &LAZAV_DIMIR_MASTERMIND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(s.has_keyword(me, Keyword::Hexproof));
    let one = Payment {
        pool: Some(vec![0]),
        ..Payment::default()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        one.clone(),
    ));
    let s = settle_trigger(&s, vec![]);
    let s = option(&s, P0, 1);
    let c = s.characteristics(me).unwrap();
    assert_eq!(c.name, "Lazav, Dimir Mastermind");
    assert_eq!(pt(&s, me), (Some(2), Some(2)), "a copy of Grizzly Bears");
    assert!(c.has_subtype("Bear"));
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(s.has_keyword(me, Keyword::Hexproof));
    // It kept the ability, so it can copy again.
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![Target::Object(elves)], one));
    let s = settle_trigger(&s, vec![]);
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, me), (Some(1), Some(1)), "a copy of Llanowar Elves");
    assert_eq!(
        s.characteristics(me).unwrap().name,
        "Lazav, Dimir Mastermind"
    );
}

#[test]
fn lazav_may_decline_and_ignores_your_own_and_token_creatures() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[LAZAV_DIMIR_MASTERMIND, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .permanent(
                P1,
                CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 1, 1),
            )
            .hand(P0, &[SHOCK, SHOCK]),
        &[(ManaType::Red, 2)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &LAZAV_DIMIR_MASTERMIND).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let token = s
        .permanents()
        .find(|o| o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    let pay1 = Payment {
        pool: Some(vec![0]),
        ..Payment::default()
    };
    // Your own creature card: no trigger.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(mine)],
        pay1.clone(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
    // An opponent's token isn't a card.
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![Target::Object(token)], pay1));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(
        s.characteristics(me).unwrap().name,
        "Lazav, Dimir Mastermind"
    );
}

#[test]
fn lazav_declining_keeps_its_own_characteristics() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[LAZAV_DIMIR_MASTERMIND])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SHOCK]),
        &[(ManaType::Red, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &LAZAV_DIMIR_MASTERMIND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle_trigger(&s, vec![]);
    let s = option(&s, P0, 0);
    assert_eq!(pt(&s, me), (Some(3), Some(3)));
}

#[test]
fn bane_alley_broker_draws_exiles_face_down_and_returns_a_card() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[BANE_ALLEY_BROKER])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[SERRA_ANGEL, FOREST]),
        &[(ManaType::Blue, 1), (ManaType::Black, 1)],
    )
    .build();
    let me = s.find_on_battlefield(P0, &BANE_ALLEY_BROKER).unwrap();
    let i = ability_index(&s, me, "Draw a card");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::default()).unwrap());
    // Two cards in hand: the Bears and the Angel; exile one of them.
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    // Untap it (a new turn would do): use a fresh copy for the return.
    let s = resolve_stack(&s);
    assert!(s.object(me).unwrap().tapped);
}

#[test]
fn bane_alley_broker_with_an_empty_hand_exiles_the_card_it_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[BANE_ALLEY_BROKER])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let me = s.find_on_battlefield(P0, &BANE_ALLEY_BROKER).unwrap();
    let i = ability_index(&s, me, "Draw a card");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn bane_alley_broker_returns_a_card_exiled_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[BANE_ALLEY_BROKER, ISLAND, SWAMP])
        .library(P0, &[SERRA_ANGEL, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST; 4])
        .build();
    let me = s.find_on_battlefield(P0, &BANE_ALLEY_BROKER).unwrap();
    let lands: Vec<ObjectId> = [ISLAND, SWAMP]
        .iter()
        .map(|l| s.find_on_battlefield(P0, l).unwrap())
        .collect();
    let i = ability_index(&s, me, "Draw a card");
    let j = ability_index(&s, me, "Return a card exiled");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::default()).unwrap());
    // Next turn it untaps.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&activate(&s, P0, me, j, vec![], Payment::tap(&lands)).unwrap());
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let e = exiled_owned_by(&s, P0)[0];
        choose(&s, P0, vec![e])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(exiled_owned_by(&s, P0).is_empty());
}

#[test]
fn borborygmos_enraged_puts_revealed_lands_into_hand_and_the_rest_into_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BORBORYGMOS_ENRAGED])
        .library(P0, &[FOREST, GRIZZLY_BEARS, MOUNTAIN, SERRA_ANGEL])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, &BORBORYGMOS_ENRAGED).unwrap();
    assert!(s.has_keyword(me, Keyword::Trample));
    let s = resolve_top(&hit_unblocked(&s, me));
    let mut s = s;
    for _ in 0..3 {
        if s.pending.is_some() {
            let cands = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseCards { candidates, .. },
                    ..
                }) => candidates.clone(),
                _ => break,
            };
            s = choose(&s, P0, cands);
        }
    }
    assert_eq!(s.player(P0).hand.len(), 2, "the two lands");
    assert!(s.find_in_hand(P0, &FOREST).is_some() && s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "only the top three");
    assert_eq!(s.player(P1).life, 13, "7 trample damage");
}

#[test]
fn borborygmos_enraged_discards_a_land_for_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BORBORYGMOS_ENRAGED])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield(P0, &BORBORYGMOS_ENRAGED).unwrap();
    let i = ability_index(&s, me, "Discard a land card");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Discard(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, me, i, vec![Target::Player(P1)], pay(bears)).is_err(),
        "only a land card"
    );
    let s = resolve_top(&activate(&s, P0, me, i, vec![Target::Player(P1)], pay(forest)).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn aurelias_fury_divides_damage_taps_creatures_and_stops_noncreature_spells() {
    let s = pool(
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[AURELIAS_FURY])
            .battlefield(P1, &[SERRA_ANGEL, MOUNTAIN, FOREST, FOREST])
            .hand(P1, &[SHOCK, GRIZZLY_BEARS]),
        &[
            (ManaType::Red, 1),
            (ManaType::White, 1),
            (ManaType::Colorless, 3),
        ],
    )
    .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lands = |s: &GameState, name: &str| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.name == name)
            .map(|o| o.id)
            .collect()
    };
    let s = act(&s, GameAction::pass(P1));
    // X = 3: two to the Angel, one to its controller.
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &AURELIAS_FURY,
        vec![
            Target::Object(angel),
            Target::Object(angel),
            Target::Player(P1),
        ],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::tap(&lands(&s, "Mountain"))
        )
        .is_err(),
        "players dealt damage this way can't cast noncreature spells"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &GRIZZLY_BEARS,
            vec![],
            Payment::tap(&lands(&s, "Forest"))
        )
        .map_err(|e| panic!("{e}"))
        .is_ok(),
        "creature spells are fine"
    );
}

#[test]
fn aurelias_fury_leaves_an_undamaged_player_free_to_cast() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[AURELIAS_FURY, SHOCK])
            .battlefield(P0, &[MOUNTAIN])
            .battlefield(P1, &[SERRA_ANGEL]),
        &[
            (ManaType::Red, 1),
            (ManaType::White, 1),
            (ManaType::Colorless, 2),
        ],
    )
    .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &AURELIAS_FURY,
        vec![Target::Object(angel), Target::Object(angel)],
        2,
        Payment {
            pool: Some(vec![0, 1, 2, 3]),
            ..Payment::default()
        },
    ));
    assert!(s.object(angel).unwrap().tapped);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain])
        )
        .is_ok(),
        "the caster wasn't dealt damage"
    );
}

/// Mind Grind: the opponent reveals until X land cards are revealed and
/// puts every card revealed into their graveyard (rule 701.20a); the rest
/// of the library stays.
#[test]
fn mind_grind_mills_until_x_lands() {
    let s = rich(Scenario::new())
        .hand(P0, &[MIND_GRIND])
        .library(P1, &[ISLAND, GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, SWAMP])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MIND_GRIND,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).library.len(), 2);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &MIND_GRIND).is_some());
}

/// Mind Grind ruling: "X can't be 0" — cast with X = 0 is refused, and
/// `can_cast` offers it (with X = 1) as `apply` accepts that (rules 107.3,
/// 601.2b).
#[test]
fn mind_grind_x_cant_be_zero() {
    let s = rich(Scenario::new())
        .hand(P0, &[MIND_GRIND])
        .library(P1, &[ISLAND])
        .build();
    let id = s.find_in_hand(P0, &MIND_GRIND).unwrap();
    let zero = GameAction::cast(P0, id)
        .x(0)
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&s, zero, &ApplyFlags::NONE).is_err());
    assert!(queries::can_cast(&s, id, false, None));
}

/// Mind Grind ruling: an opponent with fewer than X land cards in their
/// library reveals the whole library and puts it all into the graveyard.
#[test]
fn mind_grind_with_too_few_lands_mills_the_whole_library() {
    let s = rich(Scenario::new())
        .hand(P0, &[MIND_GRIND])
        .library(P1, &[ISLAND, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MIND_GRIND,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(s.player(P1).library.is_empty());
}

/// Assemble the Legion: each upkeep adds a muster counter, then makes a
/// hasty 1/1 red and white Soldier for each counter (counting the new one).
#[test]
fn assemble_the_legion_musters_a_growing_army() {
    let muster = || CounterKind::Named("muster".into());
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .battlefield(P0, &[ASSEMBLE_THE_LEGION])
        .counters(P0, &ASSEMBLE_THE_LEGION, muster(), 2)
        .build();
    let legion = s.find_on_battlefield(P0, &ASSEMBLE_THE_LEGION).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.object(legion).unwrap().counter(&muster()), 3);
    let soldiers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Soldier Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(soldiers.len(), 3);
    for id in soldiers {
        assert!(s.has_keyword(id, Keyword::Haste));
        assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
    }
}

/// Rule 120.3: a player dealt damage meanwhile by something else (Vengeful
/// Archon, as it prevents this damage) isn't dealt damage this way.
#[test]
fn aurelias_fury_looks_at_its_own_damage() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[AURELIAS_FURY, SHOCK])
        .battlefield(P1, &[VENGEFUL_ARCHON])
        .build();
    let archon = bf(&s, P1, &VENGEFUL_ARCHON);
    let fury = s.find_in_hand(P0, &AURELIAS_FURY).unwrap();
    let fury = GameAction::cast(P0, fury)
        .x(2)
        .targets(vec![Target::Player(P1); 2]);
    let s = act(&s, fury.payment(Payment::from_pool()).build());
    let s = act(&s, GameAction::pass(P0));
    let shield = GameAction::activate(P1, archon, 1).x(2);
    let shield = shield.targets(vec![Target::Player(P0)]);
    let s = resolve_stack(&act(&s, shield.payment(Payment::from_pool()).build()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 20));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(queries::can_cast(&s, shock, false, None));
}

/// Fathom Mage: "Whenever a +1/+1 counter is put on this creature, you may
/// draw a card.": once for each counter (603.2c).
#[test]
fn fathom_mage_triggers_for_each_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FATHOM_MAGE])
        .hand(P0, &[DRAGONSCALE_BOON])
        .unknown_library(P0, 5)
        .build();
    let mage = bf(&s, P0, &FATHOM_MAGE);
    let s = play(&s, P0, &DRAGONSCALE_BOON, vec![Target::Object(mage)]);
    assert_eq!(pt(&s, mage), (Some(3), Some(3)));
    assert_eq!(s.stack.len(), 2);
}
