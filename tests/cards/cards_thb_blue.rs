//! Theros Beyond Death (THB): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn counters(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne) as i32
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 casts a plain enchantment (Nyxborn Courser, in hand with {1}{W}{W}) and settles.
fn enchantment_enters(s: &GameState) -> GameState {
    settle(&cast(s, P0, &NYXBORN_COURSER, vec![], Payment::from_pool()))
}

// ----- Alirios, Enraptured ---------------------------------------------------------------

/// Alirios, Enraptured: enters tapped and makes a Reflection.
#[test]
fn alirios_enters_tapped_with_a_reflection() {
    let s = Scenario::new()
        .hand(P0, &[ALIRIOS_ENRAPTURED])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ALIRIOS_ENRAPTURED,
        vec![],
        Payment::from_pool(),
    ));
    let alirios = s.find_on_battlefield(P0, &ALIRIOS_ENRAPTURED).unwrap();
    assert!(s.object(alirios).unwrap().tapped);
    let reflections = named(&s, P0, "Reflection Token");
    assert_eq!(reflections.len(), 1);
    assert_eq!(
        (s.power(reflections[0]), s.toughness(reflections[0])),
        (Some(3), Some(2))
    );
}

/// Alirios: doesn't untap while you control a Reflection.
#[test]
fn alirios_stays_tapped_while_you_control_a_reflection() {
    for reflection in [true, false] {
        let mut sc = Scenario::new()
            .battlefield_tapped(P0, &[ALIRIOS_ENRAPTURED])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if reflection {
            sc = sc.permanent(P0, cards::token(&cards::token_ids::REFLECTION).unwrap());
        }
        let s = sc.build();
        let alirios = s.find_on_battlefield(P0, &ALIRIOS_ENRAPTURED).unwrap();
        let s = advance_until(&s, |n| {
            n.turn.number == 3 && n.turn.step == Step::PrecombatMain
        });
        assert_eq!(s.object(alirios).unwrap().tapped, reflection);
    }
}

// ----- Ashiok's Erasure ------------------------------------------------------------------

/// Ashiok's Erasure: exiles a spell; its owner's opponents can't cast spells with that name; if
/// it leaves, the exiled card returns to its owner's hand.
#[test]
fn ashioks_erasure_exiles_a_spell_and_stops_its_name() {
    let s = Scenario::new()
        .hand(P0, &[ASHIOKS_ERASURE])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, REVOKE_EXISTENCE])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::White, 2)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &ASHIOKS_ERASURE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "the Bolt never resolved");
    exiled(&s, &LIGHTNING_BOLT);
    // P1 can't cast another Lightning Bolt.
    let s = if s.priority == Some(P1) {
        s
    } else {
        act(&s, GameAction::pass(P0))
    };
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    // The Erasure leaving the battlefield returns the card to its owner's hand.
    let erasure = s.find_on_battlefield(P0, &ASHIOKS_ERASURE).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &REVOKE_EXISTENCE,
        vec![Target::Object(erasure)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P1).hand.len(),
        2,
        "the second Bolt and the exiled one"
    );
}

// ----- Brine Giant -----------------------------------------------------------------------

/// Brine Giant: costs {1} less for each enchantment you control.
#[test]
fn brine_giant_has_affinity_for_enchantments() {
    let build = |enchantments: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[BRINE_GIANT])
            .battlefield(P0, enchantments)
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let s = build(&[]);
    assert!(try_cast(&s, P0, &BRINE_GIANT, vec![], Payment::from_pool()).is_err());
    let s = build(&[NYXBORN_COURSER, NYXBORN_SEAGUARD, WITNESS_OF_TOMORROWS]);
    let s = settle(&cast(&s, P0, &BRINE_GIANT, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BRINE_GIANT).is_some());
}

// ----- Callaphe, Beloved of the Sea ------------------------------------------------------

/// Callaphe: power equals your devotion to blue; spells your opponents cast that target your
/// creatures and enchantments cost {1} more.
#[test]
fn callaphe_has_devotion_power_and_taxes_targeting() {
    let s = Scenario::new()
        .battlefield(P0, &[CALLAPHE_BELOVED_OF_THE_SEA, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let callaphe = s
        .find_on_battlefield(P0, &CALLAPHE_BELOVED_OF_THE_SEA)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        (s.power(callaphe), s.toughness(callaphe)),
        (Some(2), Some(3))
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(callaphe)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "creatures you control have it too"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Chain to Memory -------------------------------------------------------------------

/// Chain to Memory: -4/-0 and scry 2.
#[test]
fn chain_to_memory_shrinks_power_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[CHAIN_TO_MEMORY])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CHAIN_TO_MEMORY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(4)));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

// ----- Deny the Divine -------------------------------------------------------------------

/// Deny the Divine: counters a creature or enchantment spell and exiles it.
#[test]
fn deny_the_divine_counters_and_exiles() {
    let s = Scenario::new()
        .hand(P0, &[DENY_THE_DIVINE])
        .hand(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::White, 5)
        .active_player(P1)
        .build();
    let angel_cast = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let spell = angel_cast.stack[0].source_object();
    let s = act(&angel_cast, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &DENY_THE_DIVINE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

/// Deny the Divine can't target a noncreature, nonenchantment spell.
#[test]
fn deny_the_divine_needs_a_creature_or_enchantment_spell() {
    let s = Scenario::new()
        .hand(P0, &[DENY_THE_DIVINE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &DENY_THE_DIVINE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Eidolon of Philosophy / Elite Instructor ------------------------------------------

/// Eidolon of Philosophy: {6}{U}, sacrifice it: draw three cards.
#[test]
fn eidolon_of_philosophy_draws_three() {
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_PHILOSOPHY])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let eidolon = s.find_on_battlefield(P0, &EIDOLON_OF_PHILOSOPHY).unwrap();
    let index = ability_index(&s, eidolon, "Draw three cards");
    let s = settle(&activate(&s, P0, eidolon, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &EIDOLON_OF_PHILOSOPHY).is_some());
}

/// Elite Instructor: loots when it enters.
#[test]
fn elite_instructor_loots() {
    let s = Scenario::new()
        .hand(P0, &[ELITE_INSTRUCTOR, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ELITE_INSTRUCTOR,
        vec![],
        Payment::from_pool(),
    ));
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Ichthyomorphosis ------------------------------------------------------------------

/// Ichthyomorphosis: the enchanted creature is a blue Fish 0/1 with no abilities.
#[test]
fn ichthyomorphosis_makes_a_zero_one_fish() {
    let s = Scenario::new()
        .hand(P0, &[ICHTHYOMORPHOSIS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ICHTHYOMORPHOSIS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(1)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_subtype("Fish") && !c.has_subtype("Angel"));
    assert_eq!(c.colors, vec![Color::Blue]);
}

// ----- Kiora Bests the Sea God -----------------------------------------------------------

/// Kiora Bests the Sea God I: an 8/8 hexproof Kraken.
#[test]
fn kiora_bests_the_sea_god_makes_a_kraken() {
    let s = Scenario::new()
        .hand(P0, &[KIORA_BESTS_THE_SEA_GOD])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &KIORA_BESTS_THE_SEA_GOD,
        vec![],
        Payment::from_pool(),
    ));
    let kraken = named(&s, P0, "Kraken Token")[0];
    assert_eq!((s.power(kraken), s.toughness(kraken)), (Some(8), Some(8)));
    assert!(s.has_keyword(kraken, Keyword::Hexproof));
}

/// Kiora Bests the Sea God II and III: tap and freeze their nonlands; steal a permanent.
#[test]
fn kiora_bests_the_sea_god_taps_then_steals() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_BESTS_THE_SEA_GOD])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.number == 3
            && n.turn.step == Step::PrecombatMain
            && (n.pending.is_some() || !n.stack.is_empty())
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.object(cub).unwrap().tapped);
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.object(forest).unwrap().tapped, "lands stay untapped");
}

// ----- Memory Drain / Medomai's Prophecy -------------------------------------------------

/// Memory Drain: counter target spell, scry 2.
#[test]
fn memory_drain_counters_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[MEMORY_DRAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &MEMORY_DRAIN,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Medomai's Prophecy I: scry 2.
#[test]
fn medomais_prophecy_scries_first() {
    let s = Scenario::new()
        .hand(P0, &[MEDOMAIS_PROPHECY])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MEDOMAIS_PROPHECY,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    assert!(s.find_on_battlefield(P0, &MEDOMAIS_PROPHECY).is_some());
}

/// Medomai's Prophecy II and III: choose a card name; the first time you cast a spell with that
/// name this turn, draw two cards.
#[test]
fn medomais_prophecy_draws_two_for_the_chosen_name() {
    let s = Scenario::new()
        .battlefield(P0, &[MEDOMAIS_PROPHECY])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    // Chapter II on turn 3: choose a name.
    let s = advance_until(&s, |n| {
        n.turn.number == 3
            && n.turn.step == Step::PrecombatMain
            && (n.pending.is_some() || !n.stack.is_empty())
    });
    let s = settle(&s);
    assert!(s.pending.is_some(), "a name to choose");
    let s = name(&s, P0, "Lightning Bolt");
    // Chapter III on turn 5.
    let s = advance_until(&s, |n| {
        n.turn.number == 5
            && n.turn.step == Step::PrecombatMain
            && (n.pending.is_some() || !n.stack.is_empty())
    });
    let mut s = settle(&s);
    s.player_mut(P0).mana_pool.add(ManaType::Red, 2);
    let hand = s.player(P0).hand.len();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 2, "drew two");
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand - 2 + 2, "only the first time");
}

// ----- Nadir Kraken ----------------------------------------------------------------------

/// Nadir Kraken: whenever you draw, you may pay {1} for a counter and a Tentacle.
#[test]
fn nadir_kraken_grows_when_you_pay_after_drawing() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[NADIR_KRAKEN])
            .hand(P0, &[OPT])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let kraken = s.find_on_battlefield(P0, &NADIR_KRAKEN).unwrap();
        let s = settle(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
        let s = if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ) {
            keep_all(&s)
        } else {
            s
        };
        let s = settle(&s);
        let s = pay(
            &s,
            P0,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        assert_eq!(counters(&s, kraken), i32::from(pays));
        assert_eq!(named(&s, P0, "Tentacle Token").len(), usize::from(pays));
    }
}

// ----- Naiad of Hidden Coves -------------------------------------------------------------

/// Naiad of Hidden Coves: spells you cast cost {1} less during turns other than yours.
#[test]
fn naiad_of_hidden_coves_discounts_on_opponents_turns() {
    let build = |opponents_turn: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[NAIAD_OF_HIDDEN_COVES])
            .hand(P0, &[VEXING_GULL])
            .mana(P0, ManaType::Blue, 2);
        if opponents_turn {
            sc = sc.active_player(P1);
        }
        sc.build()
    };
    let s = act(&build(true), GameAction::pass(P1));
    assert!(
        try_cast(&s, P0, &VEXING_GULL, vec![], Payment::from_pool()).is_ok(),
        "{{1}}{{U}} on the opponent's turn"
    );
    let s = build(false);
    assert!(
        try_cast(&s, P0, &VEXING_GULL, vec![], Payment::from_pool()).is_err(),
        "no discount on your own turn"
    );
    // An opponent's spells aren't discounted, even on their own turn.
    let s = Scenario::new()
        .battlefield(P0, &[NAIAD_OF_HIDDEN_COVES])
        .hand(P1, &[VEXING_GULL])
        .mana(P1, ManaType::Blue, 2)
        .active_player(P1)
        .build();
    assert!(try_cast(&s, P1, &VEXING_GULL, vec![], Payment::from_pool()).is_err());
}

// ----- Nyxborn Seaguard / Riptide Turtle / Vexing Gull -----------------------------------

/// Nyxborn Seaguard: a 2/5 enchantment creature.
#[test]
fn nyxborn_seaguard_is_a_two_five_enchantment_creature() {
    let s = Scenario::new().battlefield(P0, &[NYXBORN_SEAGUARD]).build();
    let id = s.find_on_battlefield(P0, &NYXBORN_SEAGUARD).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(5)));
    assert!(
        s.characteristics(id)
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
}

/// Riptide Turtle and Vexing Gull: flash; defender / flying.
#[test]
fn turtle_and_gull_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[RIPTIDE_TURTLE, VEXING_GULL])
        .build();
    let turtle = s.find_on_battlefield(P0, &RIPTIDE_TURTLE).unwrap();
    let gull = s.find_on_battlefield(P0, &VEXING_GULL).unwrap();
    assert!(s.has_keyword(turtle, Keyword::Defender));
    assert!(s.has_keyword(turtle, Keyword::Flash));
    assert!(s.has_keyword(gull, Keyword::Flying));
    assert!(s.has_keyword(gull, Keyword::Flash));
    // Flash: cast on the opponent's turn.
    let s = Scenario::new()
        .hand(P0, &[VEXING_GULL])
        .mana(P0, ManaType::Blue, 3)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &VEXING_GULL, vec![], Payment::from_pool()).is_ok());
}

// ----- Omen of the Sea -------------------------------------------------------------------

/// Omen of the Sea: flash; scry 2 then draw; {2}{U}, sacrifice: scry 2.
#[test]
fn omen_of_the_sea_scries_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[OMEN_OF_THE_SEA])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &OMEN_OF_THE_SEA,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let omen = s.find_on_battlefield(P0, &OMEN_OF_THE_SEA).unwrap();
    let index = ability_index(&s, omen, "Scry 2");
    let s = settle(&activate(&s, P0, omen, index, vec![], Payment::from_pool()).unwrap());
    let _ = keep_all(&s);
}

// ----- Protean Thaumaturge ---------------------------------------------------------------

/// Protean Thaumaturge: constellation, you may become a copy of another target creature, keeping this ability.
#[test]
fn protean_thaumaturge_copies_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PROTEAN_THAUMATURGE])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[NYXBORN_COURSER])
        .mana(P0, ManaType::White, 3)
        .build();
    let thaum = s.find_on_battlefield(P0, &PROTEAN_THAUMATURGE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &NYXBORN_COURSER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let s = option(&s, P0, 1);
    assert_eq!(face_name(&s, thaum), "Serra Angel");
    assert!(s.has_keyword(thaum, Keyword::Flying));
    ability_index(&s, thaum, "Constellation");
}

// ----- Sage of Mysteries -----------------------------------------------------------------

/// Sage of Mysteries: constellation, target player mills two cards.
#[test]
fn sage_of_mysteries_mills_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_MYSTERIES])
        .hand(P0, &[NYXBORN_COURSER])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &NYXBORN_COURSER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).library.len(), 3);
}

// ----- Sea God's Scorn -------------------------------------------------------------------

/// Sea God's Scorn: return up to three creatures and/or enchantments to their owners' hands.
#[test]
fn sea_gods_scorn_bounces_up_to_three() {
    let s = Scenario::new()
        .hand(P0, &[SEA_GODS_SCORN])
        .battlefield(P1, &[BEAR_CUB, NYXBORN_COURSER, GRIZZLY_BEARS, GOLDEN_EGG])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let courser = s.find_on_battlefield(P1, &NYXBORN_COURSER).unwrap();
    let egg = s.find_on_battlefield(P1, &GOLDEN_EGG).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SEA_GODS_SCORN,
            vec![Target::Object(egg)],
            Payment::from_pool()
        )
        .is_err(),
        "creatures and enchantments only"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SEA_GODS_SCORN,
        vec![Target::Object(cub), Target::Object(courser)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
}

// ----- Shimmerwing Chimera ---------------------------------------------------------------

/// Shimmerwing Chimera: at your upkeep, return up to one other enchantment you control.
#[test]
fn shimmerwing_chimera_returns_another_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIMMERWING_CHIMERA, NYXBORN_COURSER])
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let chimera = s.find_on_battlefield(P0, &SHIMMERWING_CHIMERA).unwrap();
    let courser = s.find_on_battlefield(P0, &NYXBORN_COURSER).unwrap();
    assert!(s.has_keyword(chimera, Keyword::Flying));
    let s = advance_until(&s, |n| {
        n.turn.number == 2 && n.turn.step == Step::Upkeep && n.pending.is_some()
    });
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(courser)]));
    assert!(s.find_in_hand(P0, &NYXBORN_COURSER).is_some());
    assert!(s.find_on_battlefield(P0, &SHIMMERWING_CHIMERA).is_some());
}

// ----- Shoal Kraken ----------------------------------------------------------------------

/// Shoal Kraken: constellation, you may draw a card, then discard a card.
#[test]
fn shoal_kraken_loots_on_constellation() {
    let s = Scenario::new()
        .battlefield(P0, &[SHOAL_KRAKEN])
        .hand(P0, &[NYXBORN_COURSER])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &NYXBORN_COURSER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &ISLAND).is_some() || s.find_in_graveyard(P0, &ISLAND).is_some());
}

// ----- Starlit Mantle --------------------------------------------------------------------

/// Starlit Mantle: flash; enchant a creature you control; hexproof until end of turn; +1/+1.
#[test]
fn starlit_mantle_gives_hexproof_and_a_bonus() {
    let s = Scenario::new()
        .hand(P0, &[STARLIT_MANTLE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STARLIT_MANTLE,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = settle(&cast(
        &s,
        P0,
        &STARLIT_MANTLE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
}

// ----- Stern Dismissal -------------------------------------------------------------------

/// Stern Dismissal: return a creature or enchantment an opponent controls to its owner's hand.
#[test]
fn stern_dismissal_bounces_an_opponents_permanent() {
    let s = Scenario::new()
        .hand(P0, &[STERN_DISMISSAL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STERN_DISMISSAL,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &STERN_DISMISSAL,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Stinging Lionfish / Wavebreak Hippocamp -------------------------------------------

/// Wavebreak Hippocamp: draw whenever you cast your first spell during each opponent's turn;
/// not on your own turn, not for the second spell.
#[test]
fn wavebreak_hippocamp_draws_for_the_first_spell_on_an_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WAVEBREAK_HIPPOCAMP])
        .hand(P0, &[CHAIN_TO_MEMORY, CHAIN_TO_MEMORY])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 2)
        .active_player(P1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &CHAIN_TO_MEMORY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "one card cast, one drawn, one left"
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &CHAIN_TO_MEMORY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "no draw for the second spell");
    // On your own turn: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[WAVEBREAK_HIPPOCAMP])
        .hand(P0, &[CHAIN_TO_MEMORY])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CHAIN_TO_MEMORY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Stinging Lionfish: the first spell on an opponent's turn may tap or untap a nonland permanent.
#[test]
fn stinging_lionfish_taps_or_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[STINGING_LIONFISH])
        .hand(P0, &[CHAIN_TO_MEMORY])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .active_player(P1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &CHAIN_TO_MEMORY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.object(cub).unwrap().tapped);
}

/// Kiora Bests the Sea God III: gain control of target permanent an opponent controls and untap it.
#[test]
fn kiora_bests_the_sea_god_steals_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_BESTS_THE_SEA_GOD])
        .counters(P0, &KIORA_BESTS_THE_SEA_GOD, CounterKind::lore(), 1)
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.number == 3
            && n.turn.step == Step::PrecombatMain
            && (n.pending.is_some() || !n.stack.is_empty())
    });
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a permanent an opponent controls"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(!s.object(angel).unwrap().tapped);
}

// ----- Thassa, Deep-Dwelling -------------------------------------------------------------

/// Thassa, Deep-Dwelling: not a creature below five devotion to blue; flickers another creature
/// at your end step; {3}{U} taps another creature.
#[test]
fn thassa_deep_dwelling_flickers_and_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[THASSA_DEEP_DWELLING])
        .build();
    let thassa = s.find_on_battlefield(P0, &THASSA_DEEP_DWELLING).unwrap();
    assert!(
        !s.characteristics(thassa)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    // Thassa {3}{U} (1) + Callaphe {1}{U}{U} (2) + Nyxborn Seaguard {2}{U}{U} (2) = 5.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                THASSA_DEEP_DWELLING,
                CALLAPHE_BELOVED_OF_THE_SEA,
                NYXBORN_SEAGUARD,
                ELITE_INSTRUCTOR,
            ],
        )
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .step(Step::PostcombatMain)
        .unknown_library(P0, 6)
        .build();
    let thassa = s.find_on_battlefield(P0, &THASSA_DEEP_DWELLING).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        s.characteristics(thassa)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    assert!(s.has_keyword(thassa, Keyword::Indestructible));
    let index = ability_index(&s, thassa, "Tap another target creature");
    assert!(
        activate(
            &s,
            P0,
            thassa,
            index,
            vec![Target::Object(thassa)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let tapped = settle(
        &activate(
            &s,
            P0,
            thassa,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(tapped.object(cub).unwrap().tapped);
    // At your end step: exile and return another creature (its enters trigger loots).
    let instructor = s.find_on_battlefield(P0, &ELITE_INSTRUCTOR).unwrap();
    let s = advance_until(&s, |n| n.turn.step == Step::End && n.pending.is_some());
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(instructor)]));
    assert!(s.find_on_battlefield(P0, &ELITE_INSTRUCTOR).is_some());
    assert_ne!(
        s.find_on_battlefield(P0, &ELITE_INSTRUCTOR).unwrap(),
        instructor,
        "a new object"
    );
}

// ----- Thassa's Intervention -------------------------------------------------------------

/// Thassa's Intervention: look at the top X, up to two to hand; or counter unless they pay twice X.
#[test]
fn thassas_intervention_digs_for_two() {
    let s = Scenario::new()
        .hand(P0, &[THASSAS_INTERVENTION])
        .library(P0, &[ISLAND, FOREST, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.find_in_hand(P0, &THASSAS_INTERVENTION).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment::from_pool())
            .mode(Some(0))
            .build(),
    ));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![island, forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some() && s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Thassa's Intervention: counter target spell unless its controller pays twice X.
#[test]
fn thassas_intervention_counters_unless_twice_x_is_paid() {
    for pays in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[THASSAS_INTERVENTION])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 4)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 2)
            .active_player(P1)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P1));
        let card = s.find_in_hand(P0, &THASSAS_INTERVENTION).unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bolt)])
                .x(1)
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
        );
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P1,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = settle(&s);
        assert_eq!(s.player(P0).life, if pays { 17 } else { 20 });
    }
}

// ----- Thassa's Oracle -------------------------------------------------------------------

/// Thassa's Oracle: look at the top X (devotion to blue), one on top, the rest on the bottom;
/// you win if X is at least your library size.
#[test]
fn thassas_oracle_wins_with_enough_devotion() {
    let s = Scenario::new()
        .hand(P0, &[THASSAS_ORACLE])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(&s, P0, &THASSAS_ORACLE, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        let island = find_in_library(&s, P0, &ISLAND).unwrap();
        settle(&choose(&s, P0, vec![island]))
    } else {
        s
    };
    // Devotion to blue is 2 and the library has two cards: the opponent loses.
    assert!(!s.player(P1).in_game());
}

/// Thassa's Oracle: no win when the library is bigger than the devotion.
#[test]
fn thassas_oracle_does_not_win_with_a_large_library() {
    let s = Scenario::new()
        .hand(P0, &[THASSAS_ORACLE])
        .library(P0, &[ISLAND, FOREST, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(&s, P0, &THASSAS_ORACLE, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        settle(&choose(&s, P0, vec![forest]))
    } else {
        s
    };
    assert!(s.player(P1).in_game());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(FOREST));
}

// ----- Thirst for Meaning ----------------------------------------------------------------

/// Thirst for Meaning: draw three, then discard two unless you discard an enchantment card.
#[test]
fn thirst_for_meaning_discards_two_or_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[THIRST_FOR_MEANING])
        .library(P0, &[NYXBORN_COURSER, ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THIRST_FOR_MEANING,
        vec![],
        Payment::from_pool(),
    ));
    let courser = s.find_in_hand(P0, &NYXBORN_COURSER).unwrap();
    let s = choose(&s, P0, vec![courser]);
    assert!(s.pending.is_none(), "an enchantment is enough");
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = Scenario::new()
        .hand(P0, &[THIRST_FOR_MEANING])
        .library(P0, &[ISLAND, FOREST, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THIRST_FOR_MEANING,
        vec![],
        Payment::from_pool(),
    ));
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand.into_iter().take(2).collect());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Threnody Singer -------------------------------------------------------------------

/// Threnody Singer: flash, flying; -X/-0 on a creature an opponent controls, X devotion to blue.
#[test]
fn threnody_singer_shrinks_power_by_devotion() {
    let s = Scenario::new()
        .hand(P0, &[THRENODY_SINGER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &THRENODY_SINGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = settle(&s);
    let singer = s.find_on_battlefield(P0, &THRENODY_SINGER).unwrap();
    assert!(s.has_keyword(singer, Keyword::Flying) && s.has_keyword(singer, Keyword::Flash));
    assert_eq!(
        s.power(angel),
        Some(3),
        "devotion to blue is 1 (the Singer)"
    );
}

// ----- Thryx, the Sudden Storm -----------------------------------------------------------

/// Thryx: flash, flying; your spells with mana value 5 or greater cost {1} less and can't be countered.
#[test]
fn thryx_discounts_and_protects_big_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THRYX_THE_SUDDEN_STORM])
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P1, &[COUNTERSPELL, COUNTERSPELL])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let thryx = s.find_on_battlefield(P0, &THRYX_THE_SUDDEN_STORM).unwrap();
    assert!(s.has_keyword(thryx, Keyword::Flash) && s.has_keyword(thryx, Keyword::Flying));
    // Serra Angel (mana value 5) costs {2}{W}{W}.
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel_spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(angel_spell)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
        "can't be countered"
    );
}

// ----- Towering-Wave Mystic --------------------------------------------------------------

/// Towering-Wave Mystic: whenever it deals damage, target player mills that many cards.
#[test]
fn towering_wave_mystic_mills_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TOWERING_WAVE_MYSTIC])
        .unknown_library(P1, 10)
        .step(Step::DeclareAttackers)
        .build();
    let mystic = s.find_on_battlefield(P0, &TOWERING_WAVE_MYSTIC).unwrap();
    let s = attack(&s, P0, &[mystic], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P1).library.len(), 8);
}

// ----- Triton Waverider ------------------------------------------------------------------

/// Triton Waverider: constellation gives it flying until end of turn.
#[test]
fn triton_waverider_gains_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[TRITON_WAVERIDER])
        .hand(P0, &[NYXBORN_COURSER])
        .mana(P0, ManaType::White, 3)
        .build();
    let waverider = s.find_on_battlefield(P0, &TRITON_WAVERIDER).unwrap();
    assert!(!s.has_keyword(waverider, Keyword::Flying));
    let s = enchantment_enters(&s);
    assert!(s.has_keyword(waverider, Keyword::Flying));
}

// ----- Witness of Tomorrows --------------------------------------------------------------

/// Witness of Tomorrows: a 3/4 flying enchantment creature; {3}{U}: scry 1.
#[test]
fn witness_of_tomorrows_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[WITNESS_OF_TOMORROWS])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let witness = s.find_on_battlefield(P0, &WITNESS_OF_TOMORROWS).unwrap();
    assert!(s.has_keyword(witness, Keyword::Flying));
    let index = ability_index(&s, witness, "Scry 1");
    let s = settle(&activate(&s, P0, witness, index, vec![], Payment::from_pool()).unwrap());
    let _ = keep_all(&s);
}

// ----- Swimmer in Nightmares -------------------------------------------------------------

/// Swimmer in Nightmares: +3/+0 with ten or more cards in a single graveyard; unblockable with an Ashiok.
#[test]
fn swimmer_in_nightmares_grows_with_a_full_graveyard() {
    let ten: Vec<OracleId> = std::iter::repeat_n(ISLAND, 10).collect();
    let nine: Vec<OracleId> = std::iter::repeat_n(ISLAND, 9).collect();
    for (graveyard, power) in [(ten, 4), (nine, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[SWIMMER_IN_NIGHTMARES])
            .graveyard(P1, &graveyard)
            .build();
        let swimmer = s.find_on_battlefield(P0, &SWIMMER_IN_NIGHTMARES).unwrap();
        assert_eq!(s.power(swimmer), Some(power));
    }
    // Five and five across two graveyards doesn't count.
    let five: Vec<OracleId> = std::iter::repeat_n(ISLAND, 5).collect();
    let s = Scenario::new()
        .battlefield(P0, &[SWIMMER_IN_NIGHTMARES])
        .graveyard(P0, &five)
        .graveyard(P1, &five)
        .build();
    let swimmer = s.find_on_battlefield(P0, &SWIMMER_IN_NIGHTMARES).unwrap();
    assert_eq!(s.power(swimmer), Some(1));
}

// ----- Sphinx Mindbreaker ----------------------------------------------------------------

/// Sphinx Mindbreaker: a 6/6 flyer; each opponent mills ten.
#[test]
fn sphinx_mindbreaker_mills_ten() {
    let s = Scenario::new()
        .hand(P0, &[SPHINX_MINDBREAKER])
        .unknown_library(P1, 15)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SPHINX_MINDBREAKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).library.len(), 5);
    let sphinx = s.find_on_battlefield(P0, &SPHINX_MINDBREAKER).unwrap();
    assert!(s.has_keyword(sphinx, Keyword::Flying));
}

// ----- Serpent of Yawning Depths ---------------------------------------------------------

/// Serpent of Yawning Depths: Krakens, Leviathans, Octopuses and Serpents you control can only
/// be blocked by such creatures.
#[test]
fn serpent_of_yawning_depths_limits_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[SERPENT_OF_YAWNING_DEPTHS, SHOAL_KRAKEN, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, NADIR_KRAKEN])
        .step(Step::DeclareAttackers)
        .build();
    let serpent = s
        .find_on_battlefield(P0, &SERPENT_OF_YAWNING_DEPTHS)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let kraken = s.find_on_battlefield(P1, &NADIR_KRAKEN).unwrap();
    let s = attack(&s, P0, &[serpent, cub], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let can_block = |blocker, attacker| {
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!can_block(bears, serpent), "a Bear can't block a Serpent");
    assert!(can_block(kraken, serpent), "a Kraken can");
    assert!(
        can_block(bears, cub),
        "a plain creature can be blocked normally"
    );
}

/// Pays an escape cost from the pool, exiling `exiled` (rule 702.138a).
fn escape_paying(exiled: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

/// The cards in P0's graveyard other than `but`, the first `n` of them.
fn escape_others(s: &GameState, but: ObjectId, n: usize) -> Vec<ObjectId> {
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != but)
        .collect();
    others[..n].to_vec()
}

/// Escapes `card` from P0's graveyard with `n` other cards exiled, then
/// resolves the stack while nothing is asked.
fn escape_and_resolve(s: &GameState, card: &OracleId, n: usize, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).expect("in the graveyard");
    let exiled = escape_others(s, id, n);
    let mut s =
        cast_from(s, P0, id, targets, escape_paying(&exiled)).unwrap_or_else(|e| panic!("{e}"));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

const ESCAPE_FILLER: [OracleId; 8] = [
    FOREST, ISLAND, SWAMP, MOUNTAIN, FOREST, ISLAND, SWAMP, MOUNTAIN,
];

/// Glimpse of Freedom: "Draw a card. Escape—{2}{U}, Exile five other
/// cards from your graveyard."
#[test]
fn glimpse_of_freedom_escapes_and_draws() {
    let s = Scenario::new()
        .graveyard(P0, &[GLIMPSE_OF_FREEDOM])
        .graveyard(P0, &ESCAPE_FILLER[..5])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = escape_and_resolve(&s, &GLIMPSE_OF_FREEDOM, 5, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Escape doesn't exile it as it resolves.
    assert!(s.find_in_graveyard(P0, &GLIMPSE_OF_FREEDOM).is_some());
}

/// Sweet Oblivion: "Target player mills four cards. Escape—{3}{U}, Exile
/// four other cards from your graveyard."
#[test]
fn sweet_oblivion_escapes_and_mills_four() {
    let s = Scenario::new()
        .graveyard(P0, &[SWEET_OBLIVION])
        .graveyard(P0, &ESCAPE_FILLER[..4])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = escape_and_resolve(&s, &SWEET_OBLIVION, 4, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Sleep of the Dead: "Tap target creature. It doesn't untap during its
/// controller's next untap step. Escape—{2}{U}, Exile three other cards."
#[test]
fn sleep_of_the_dead_escapes_and_taps() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SLEEP_OF_THE_DEAD])
        .graveyard(P0, &ESCAPE_FILLER[..3])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = escape_and_resolve(&s, &SLEEP_OF_THE_DEAD, 3, vec![Target::Object(bears)]);
    assert!(s.object(bears).unwrap().tapped);
}

/// Whirlwind Denial: "For each spell and ability your opponents control,
/// counter it unless its controller pays {4}."
#[test]
fn whirlwind_denial_counters_what_isnt_paid_for() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P1, ManaType::Blue, 3)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[WHIRLWIND_DENIAL])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let mut s = resolve_top(&cast(
        &s,
        P1,
        &WHIRLWIND_DENIAL,
        vec![],
        Payment::from_pool(),
    ));
    // Pays {4} for the first Bolt asked about, not for the second.
    let mut paid = false;
    while matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ) {
        s = pay(&s, P0, (!paid).then(Payment::from_pool));
        paid = true;
    }
    assert_eq!(s.stack.len(), 1, "one Bolt countered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}
