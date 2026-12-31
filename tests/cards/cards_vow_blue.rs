//! Behaviour tests for the blue Innistrad: Crimson Vow (VOW) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Casts `card` from P0's hand paying from the pool, then settles.
fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Answers a pending trigger-target decision with `targets`.
fn targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    settle(&choose_targets(s, P0, targets))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn in_exile(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.name == name)
}

fn disturb(targets: Vec<Target>) -> (Vec<Target>, Payment) {
    (
        targets,
        Payment {
            alternative: Some(AlternativeCost::Disturb),
            ..Payment::from_pool()
        },
    )
}

// ---------------------------------------------------------------------------
// Cards

/// Biolume Egg: defender; scry 2; when you sacrifice it, it returns
/// transformed at the next end step.
#[test]
fn biolume_egg_returns_as_a_serpent_after_being_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[BIOLUME_EGG_BIOLUME_SERPENT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast_and_settle(&s, &BIOLUME_EGG_BIOLUME_SERPENT, vec![]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let egg = s
        .find_on_battlefield(P0, &BIOLUME_EGG_BIOLUME_SERPENT)
        .unwrap();
    assert!(s.has_keyword(egg, Keyword::Defender));

    // Sacrifice it to Fleshtaker.
    let s = Scenario::new()
        .battlefield(P0, &[BIOLUME_EGG_BIOLUME_SERPENT, FLESHTAKER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let egg = s
        .find_on_battlefield(P0, &BIOLUME_EGG_BIOLUME_SERPENT)
        .unwrap();
    let fleshtaker = s.find_on_battlefield(P0, &FLESHTAKER).unwrap();
    let i = ability_index(&s, fleshtaker, "Sacrifice another creature");
    let s = activate(
        &s,
        P0,
        fleshtaker,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(egg)],
            ..Payment::default()
        },
    )
    .unwrap();
    let mut s = settle(&s);
    while s.pending.is_some() {
        s = if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ) {
            keep_all(&s)
        } else {
            panic!("unexpected {:?}", s.pending)
        };
        s = settle(&s);
    }
    assert!(
        s.find_on_battlefield(P0, &BIOLUME_EGG_BIOLUME_SERPENT)
            .is_none()
    );
    let s = through_end_step(&s);
    let serpent = s
        .find_on_battlefield(P0, &BIOLUME_EGG_BIOLUME_SERPENT)
        .unwrap();
    assert_eq!(face_name(&s, serpent), "Biolume Serpent");
    assert_eq!((s.power(serpent), s.toughness(serpent)), (Some(4), Some(4)));
}

/// Biolume Serpent: "Sacrifice two Islands: This creature can't be blocked
/// this turn."
#[test]
fn biolume_serpent_sacrifices_two_islands_to_be_unblockable() {
    let build = |islands: usize| {
        let mut b = Scenario::new().battlefield_transformed(P0, &[BIOLUME_EGG_BIOLUME_SERPENT]);
        for _ in 0..islands {
            b = b.battlefield(P0, &[ISLAND]);
        }
        b.build()
    };
    let s = build(1);
    let serpent = s
        .find_on_battlefield(P0, &BIOLUME_EGG_BIOLUME_SERPENT)
        .unwrap();
    let i = ability_index(&s, serpent, "Sacrifice two Islands");
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    assert!(
        activate(
            &s,
            P0,
            serpent,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(islands[0])],
                ..Payment::default()
            }
        )
        .is_err()
    );
    let s = build(2);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            serpent_id(&s),
            i,
            vec![],
            Payment {
                additional: islands
                    .iter()
                    .map(|id| AdditionalCost::Sacrifice(*id))
                    .collect(),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_all_on_battlefield(P0, &ISLAND).is_empty());
}

fn serpent_id(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &BIOLUME_EGG_BIOLUME_SERPENT)
        .unwrap()
}

/// Cemetery Illuminator: exile a card from a graveyard when it enters or
/// attacks; once each turn cast a spell from the top of your library sharing a
/// card type with a card exiled with it.
#[test]
fn cemetery_illuminator_casts_from_the_top_of_the_library() {
    let s = Scenario::new()
        .hand(P0, &[CEMETERY_ILLUMINATOR])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SAVANNAH_LIONS, SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_and_settle(&s, &CEMETERY_ILLUMINATOR, vec![]);
    let s = if s.pending.is_some() {
        let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
        settle(&choose(&s, P0, vec![bears]))
    } else {
        s
    };
    assert!(in_exile(&s, "Grizzly Bears"));
    // The top card is a creature, like the exiled card.
    let top = *s.player(P0).library.first().unwrap();
    let s = settle(&cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    // Once each turn.
    let top = *s.player(P0).library.first().unwrap();
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
}

/// Chill of the Grave: costs {1} less with a Zombie; taps, holds, draws.
#[test]
fn chill_of_the_grave_taps_and_draws() {
    let build = |board: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, board)
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[CHILL_OF_THE_GRAVE])
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let s = build(&[]);
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CHILL_OF_THE_GRAVE,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(&[SCRAPSKIN_DRAKE]);
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &CHILL_OF_THE_GRAVE, vec![Target::Object(lions)]);
    assert!(s.object(lions).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Cobbled Lancer: exile a creature card from your graveyard to cast it;
/// from the graveyard, {3}{U} and exile it to draw.
#[test]
fn cobbled_lancer_costs_a_graveyard_creature_and_draws_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[COBBLED_LANCER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let t = cast_with(
        &s,
        &COBBLED_LANCER,
        Payment {
            additional: vec![AdditionalCost::Exile(bears)],
            ..Payment::from_pool()
        },
    );
    assert!(t.find_on_battlefield(P0, &COBBLED_LANCER).is_some());
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    // Without a creature card to exile it can't be cast.
    let none = Scenario::new()
        .hand(P0, &[COBBLED_LANCER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(try_cast(&none, P0, &COBBLED_LANCER, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .graveyard(P0, &[COBBLED_LANCER])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let lancer = s.find_in_graveyard(P0, &COBBLED_LANCER).unwrap();
    let i = ability_index(&s, lancer, "Draw a card");
    let s = settle(&activate(&s, P0, lancer, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &COBBLED_LANCER).is_none());
}

fn cast_with(s: &GameState, card: &OracleId, payment: Payment) -> GameState {
    settle(&cast(s, P0, card, vec![], payment))
}

/// Consuming Tide: each player keeps one nonland permanent; the rest return
/// to hands; draw for each opponent with more cards in hand.
#[test]
fn consuming_tide_returns_all_but_one_permanent_each() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[CONSUMING_TIDE])
        .unknown_hand(P1, 3)
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(&s, &CONSUMING_TIDE, vec![]);
    let s = choose(&s, P0, vec![giant]);
    let s = choose(&s, P1, vec![angel]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "lands stay");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    // Bears in hand; the opponent has 4 cards against my 1: I draw one.
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Cradle of Safety: flash; hexproof until end of turn; +1/+1.
#[test]
fn cradle_of_safety_protects_and_pumps_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CRADLE_OF_SAFETY])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CRADLE_OF_SAFETY,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = cast_and_settle(&s, &CRADLE_OF_SAFETY, vec![Target::Object(bears)]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
}

/// Cruel Witness: surveil 1 whenever you cast a noncreature spell.
#[test]
fn cruel_witness_surveils_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUEL_WITNESS])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert!(s.pending.is_none(), "a creature spell");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Dreadlight Monstrosity: ward {2}; unblockable only if you own a card in
/// exile.
#[test]
fn dreadlight_monstrosity_needs_an_exiled_card() {
    let build = |exiled: bool| {
        let b = Scenario::new()
            .battlefield(P0, &[DREADLIGHT_MONSTROSITY])
            .mana(P0, ManaType::Blue, 5);
        if exiled {
            b.exile(P0, &[GRIZZLY_BEARS]).build()
        } else {
            b.build()
        }
    };
    let s = build(false);
    let m = s.find_on_battlefield(P0, &DREADLIGHT_MONSTROSITY).unwrap();
    let i = ability_index(&s, m, "can't be blocked");
    assert!(activate(&s, P0, m, i, vec![], Payment::from_pool()).is_err());
    let s = build(true);
    let m = s.find_on_battlefield(P0, &DREADLIGHT_MONSTROSITY).unwrap();
    assert!(activate(&s, P0, m, i, vec![], Payment::from_pool()).is_ok());
}

/// Dreamshackle Geist: at the beginning of combat choose up to one: tap, or
/// hold a creature.
#[test]
fn dreamshackle_geist_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAMSHACKLE_GEIST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let s = option(&s, P0, 0);
    let s = targets(&s, vec![Target::Object(lions)]);
    assert!(s.object(lions).unwrap().tapped);
}

/// Fear of Death: mill two; enchanted creature gets -X/-0, X the cards in your
/// graveyard.
#[test]
fn fear_of_death_shrinks_by_graveyard_size() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FEAR_OF_DEATH])
        .unknown_library(P0, 3)
        .graveyard(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_and_settle(&s, &FEAR_OF_DEATH, vec![Target::Object(giant)]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(0), Some(3)));
}

/// Geistlight Snare: cheaper with a Spirit and with an enchantment; counter
/// unless its controller pays {3}.
#[test]
fn geistlight_snare_counters_unless_they_pay() {
    let build = |board: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, board)
            .hand(P0, &[GEISTLIGHT_SNARE])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Red, 4)
            .build()
    };
    // No Spirit or enchantment: {2}{U}; one blue mana isn't enough.
    let s = build(&[]);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let bolt = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &GEISTLIGHT_SNARE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A Spirit and an enchantment: {U}.
    let s = build(&[WANDERLIGHT_SPIRIT, NECRODUALITY]);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let bolt = spell_at(&s, 0);
    let t = cast(
        &s,
        P0,
        &GEISTLIGHT_SNARE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    // They decline to pay: countered.
    let declined = resolve_top(&t);
    let declined = pay(&declined, P1, None);
    assert_eq!(declined.player(P0).life, 20);
    // They pay {3}: the Bolt resolves.
    let paid = resolve_top(&t);
    let paid = pay(&paid, P1, Some(Payment::from_pool()));
    let paid = settle(&paid);
    assert_eq!(paid.player(P0).life, 17);
}

/// Geralf, Visionary Stitcher: Zombies you control have flying; sacrifice
/// another nontoken creature for an X/X Zombie, X its toughness.
#[test]
fn geralf_makes_zombies_the_size_of_the_sacrificed_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[GERALF_VISIONARY_STITCHER, HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let geralf = s
        .find_on_battlefield(P0, &GERALF_VISIONARY_STITCHER)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, geralf, "Sacrifice another nontoken creature");
    let pay_with = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    // Another creature only.
    assert!(activate(&s, P0, geralf, i, vec![], pay_with(geralf)).is_err());
    let s = settle(&activate(&s, P0, geralf, i, vec![], pay_with(giant)).unwrap());
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(3), Some(3)));
    assert!(s.has_keyword(zombie, Keyword::Flying));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

/// Hullbreaker Horror: can't be countered; whenever you cast a spell, bounce.
#[test]
fn hullbreaker_horror_resists_counters_and_bounces_on_casts() {
    let s = Scenario::new()
        .hand(P0, &[HULLBREAKER_HORROR])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Blue, 7)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &HULLBREAKER_HORROR, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HULLBREAKER_HORROR).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[HULLBREAKER_HORROR])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

/// Necroduality: a nontoken Zombie entering makes a token copy.
#[test]
fn necroduality_copies_nontoken_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[NECRODUALITY])
        .hand(P0, &[SCRAPSKIN_DRAKE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(named(&s, P0, "Grizzly Bears"), 1, "not a Zombie");
    let s = cast_and_settle(&s, &SCRAPSKIN_DRAKE, vec![]);
    assert_eq!(named(&s, P0, "Scrapskin Drake"), 2);
}

/// Patchwork Crawler: exile a creature card from your graveyard for a
/// counter; it has the activated abilities of those cards.
#[test]
fn patchwork_crawler_grows_and_gains_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[PATCHWORK_CRAWLER])
        .graveyard(P0, &[GAVONY_TRAPPER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let crawler = s.find_on_battlefield(P0, &PATCHWORK_CRAWLER).unwrap();
    let trapper = s.find_in_graveyard(P0, &GAVONY_TRAPPER).unwrap();
    let i = ability_index(&s, crawler, "Exile target creature card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crawler,
            i,
            vec![Target::Object(trapper)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, crawler), 1);
    // "{2}, {T}: Tap target creature" now belongs to the Crawler.
    let _ = ability_index(&s, crawler, "Tap target creature");
}

/// Scattered Thoughts: two of the top four to hand, the rest to the graveyard.
#[test]
fn scattered_thoughts_splits_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[SCATTERED_THOUGHTS])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = cast_and_settle(&s, &SCATTERED_THOUGHTS, vec![]);
    let s = choose(&s, P0, vec![forest, swamp]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(find_in_library(&s, P0, &PLAINS).is_some());
}

/// Screaming Swarm: attackers mill a player; from the graveyard it goes
/// second from the top.
#[test]
fn screaming_swarm_mills_per_attacker_and_returns_to_the_library() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCREAMING_SWARM, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let swarm = s.find_on_battlefield(P0, &SCREAMING_SWARM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[swarm, bears], P1);
    let s = targets(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 2);

    let s = Scenario::new()
        .graveyard(P0, &[SCREAMING_SWARM])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard(P0, &SCREAMING_SWARM).unwrap();
    let i = ability_index(&s, card, "second from the top");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let second = s.player(P0).library[1];
    assert_eq!(s.object(second).unwrap().card.name, "Screaming Swarm");
}

/// Selhoff Entomber: {T}, discard a creature card: draw a card.
#[test]
fn selhoff_entomber_loots_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[SELHOFF_ENTOMBER])
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 2)
        .build();
    let e = s.find_on_battlefield(P0, &SELHOFF_ENTOMBER).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, e, "Discard a creature card");
    let pay_with = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, e, i, vec![], pay_with(forest)).is_err());
    let s = settle(&activate(&s, P0, e, i, vec![], pay_with(bears)).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Serpentine Ambush: a blue Serpent with base 5/5 until end of turn.
#[test]
fn serpentine_ambush_makes_a_blue_serpent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SERPENTINE_AMBUSH])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &SERPENTINE_AMBUSH, vec![Target::Object(bears)]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let ch = s.characteristics(bears).unwrap();
    assert_eq!(ch.colors, vec![Color::Blue]);
    assert!(ch.has_subtype("Serpent"));
}

/// Skywarp Skaab: you may exile two creature cards from your graveyard; if
/// you do, draw a card.
#[test]
fn skywarp_skaab_exiles_two_creature_cards_to_draw() {
    let build = |gy: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[SKYWARP_SKAAB])
            .graveyard(P0, gy)
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Blue, 5)
            .build()
    };
    let s = cast_and_settle(
        &build(&[GRIZZLY_BEARS, SAVANNAH_LIONS]),
        &SKYWARP_SKAAB,
        vec![],
    );
    let s = option(&s, P0, 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&choose(&s, P0, vec![bears, lions]));
    assert!(in_exile(&s, "Grizzly Bears"));
    assert!(in_exile(&s, "Savannah Lions"));
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = cast_and_settle(
        &build(&[GRIZZLY_BEARS, SAVANNAH_LIONS]),
        &SKYWARP_SKAAB,
        vec![],
    );
    let s = settle(&option(&s, P0, 0));
    assert_eq!(s.player(P0).hand.len(), 0);

    // One creature card isn't enough: no choice at all.
    let s = cast_and_settle(&build(&[GRIZZLY_BEARS]), &SKYWARP_SKAAB, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Soulcipher Board: three omen counters; creature cards entering your
/// graveyard remove them; at none it transforms into a Spirit.
#[test]
fn soulcipher_board_transforms_when_out_of_omens() {
    let s = Scenario::new()
        .hand(P0, &[SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast_and_settle(&s, &SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT, vec![]);
    let board = s
        .find_on_battlefield(P0, &SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT)
        .unwrap();
    assert_eq!(
        s.object(board)
            .unwrap()
            .counters
            .get(&CounterKind::Named("omen".into())),
        Some(&3)
    );

    let s = Scenario::new()
        .battlefield(P0, &[SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT, GRIZZLY_BEARS])
        .counters(
            P0,
            &SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT,
            CounterKind::Named("omen".into()),
            1,
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let board = s
        .find_on_battlefield(P0, &SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT)
        .unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(face_name(&s, board), "Cipherbound Spirit");
    assert_eq!((s.power(board), s.toughness(board)), (Some(3), Some(2)));
    assert!(s.has_keyword(board, Keyword::Flying));
}

/// Soulcipher Board: "{1}{U}, {T}: Look at the top two cards of your library.
/// Put one of them into your graveyard."
#[test]
fn soulcipher_board_mills_one_of_the_top_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let board = s
        .find_on_battlefield(P0, &SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT)
        .unwrap();
    let i = ability_index(&s, board, "Look at the top two");
    let s = resolve_top(&activate(&s, P0, board, i, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some());
}

/// Steelclad Spirit: defender; an enchantment entering lets it attack.
#[test]
fn steelclad_spirit_attacks_after_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[STEELCLAD_SPIRIT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[BORROWED_TIME])
        .mana(P0, ManaType::White, 3)
        .build();
    let spirit = s.find_on_battlefield(P0, &STEELCLAD_SPIRIT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BORROWED_TIME, vec![], Payment::from_pool()));
    // The Aura's own trigger and Steelclad's: settle with the target.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        targets(&s, vec![Target::Object(lions)])
    } else {
        s
    };
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: spirit,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );

    // Without an enchantment it can't.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STEELCLAD_SPIRIT])
        .build();
    let spirit = s.find_on_battlefield(P0, &STEELCLAD_SPIRIT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: spirit,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Stormchaser Drake: draw when a spell you control targets it.
#[test]
fn stormchaser_drake_draws_when_your_spell_targets_it() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMCHASER_DRAKE])
        .hand(P0, &[HOMESTEAD_COURAGE])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let drake = s.find_on_battlefield(P0, &STORMCHASER_DRAKE).unwrap();
    let s = cast(
        &s,
        P0,
        &HOMESTEAD_COURAGE,
        vec![Target::Object(drake)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);

    // An opponent's spell doesn't draw.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STORMCHASER_DRAKE])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let drake = s.find_on_battlefield(P0, &STORMCHASER_DRAKE).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(drake)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
}

/// Syphon Essence: counter a creature or planeswalker spell; create a Blood
/// token.
#[test]
fn syphon_essence_counters_a_creature_spell_and_makes_blood() {
    let build = |card: OracleId| {
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[SYPHON_ESSENCE])
            .hand(P1, &[card])
            .mana(P0, ManaType::Blue, 3)
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let s = build(GRIZZLY_BEARS);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &SYPHON_ESSENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(named(&s, P0, "Blood Token"), 1);

    // A noncreature spell is no target.
    let s = build(LIGHTNING_BOLT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let bolt = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &SYPHON_ESSENCE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Thirst for Discovery: draw three, then discard two unless you discard a
/// basic land.
#[test]
fn thirst_for_discovery_discards_a_basic_land_or_two_cards() {
    let build = || {
        Scenario::new()
            .hand(P0, &[THIRST_FOR_DISCOVERY, FOREST])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = cast_and_settle(&build(), &THIRST_FOR_DISCOVERY, vec![]);
    let s = pay_discard_land(&s, true);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    let s = cast_and_settle(&build(), &THIRST_FOR_DISCOVERY, vec![]);
    let s = pay_discard_land(&s, false);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Answers Thirst for Discovery's "discard a basic land card" choice.
fn pay_discard_land(s: &GameState, discard_land: bool) -> GameState {
    if discard_land {
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        settle(&choose(s, P0, vec![forest]))
    } else {
        let s = choose(s, P0, vec![]);
        let hand = s.player(P0).hand.clone();
        settle(&choose(&s, P0, hand[..2].to_vec()))
    }
}

/// Wanderlight Spirit: flying; can block only creatures with flying.
#[test]
fn wanderlight_spirit_blocks_only_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WANDERLIGHT_SPIRIT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let spirit = s.find_on_battlefield(P0, &WANDERLIGHT_SPIRIT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[bears, angel], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let decl = |attacker| {
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: spirit,
                attacker,
            }],
        )
        .build()
    };
    assert!(apply(&s, decl(bears), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, decl(angel), &ApplyFlags::NONE).is_ok());
}

/// Whispering Wizard: a Spirit for the first noncreature spell each turn.
#[test]
fn whispering_wizard_makes_one_spirit_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WHISPERING_WIZARD])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(named(&s, P0, "Spirit Token"), 1);
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(named(&s, P0, "Spirit Token"), 1, "only once each turn");
}

/// Witness the Future: shuffle up to four cards from a graveyard into the
/// library, then take one of your top four.
#[test]
fn witness_the_future_shuffles_and_finds() {
    let s = Scenario::new()
        .hand(P0, &[WITNESS_THE_FUTURE])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(
        &s,
        &WITNESS_THE_FUTURE,
        vec![
            Target::Player(P0),
            Target::Object(bears),
            Target::Object(lions),
        ],
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    // Take one of the top four.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 4);
    let s = choose(&s, P0, vec![candidates[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Wretched Throng: when it dies, fetch another by name.
#[test]
fn wretched_throng_fetches_another_when_it_dies() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[WRETCHED_THRONG])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, WRETCHED_THRONG])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let throng = s.find_on_battlefield(P0, &WRETCHED_THRONG).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(throng)]);
    let s = option(&s, P0, 1);
    let other = find_in_library(&s, P0, &WRETCHED_THRONG).unwrap();
    let s = choose(&s, P0, vec![other]);
    assert!(s.find_in_hand(P0, &WRETCHED_THRONG).is_some());

    let s = build();
    let throng = s.find_on_battlefield(P0, &WRETCHED_THRONG).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(throng)]);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &WRETCHED_THRONG).is_none());
}

// ---------------------------------------------------------------------------
// Disturb cards

/// Binding Geist: attacks to shrink a creature; disturb for Spectral Binding.
#[test]
fn binding_geist_shrinks_an_attacker_and_has_disturb() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BINDING_GEIST_SPECTRAL_BINDING])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let geist = s
        .find_on_battlefield(P0, &BINDING_GEIST_SPECTRAL_BINDING)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[geist], P1);
    let s = targets(&s, vec![Target::Object(giant)]);
    assert_eq!(s.power(giant), Some(1));

    let s = Scenario::new()
        .graveyard(P0, &[BINDING_GEIST_SPECTRAL_BINDING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s
        .find_in_graveyard(P0, &BINDING_GEIST_SPECTRAL_BINDING)
        .unwrap();
    let (targets, payment) = disturb(vec![Target::Object(giant)]);
    let s = settle(&cast_from(&s, P0, card, targets, payment).unwrap());
    assert_eq!(s.power(giant), Some(1));
    let aura = s
        .find_on_battlefield(P0, &BINDING_GEIST_SPECTRAL_BINDING)
        .unwrap();
    assert_eq!(face_name(&s, aura), "Spectral Binding");
}

/// Gutter Skulker: unblockable while attacking alone; disturb.
#[test]
fn gutter_skulker_is_unblockable_when_attacking_alone() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GUTTER_SKULKER_GUTTER_SHORTCUT, GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .build()
    };
    let s = build();
    let skulker = s
        .find_on_battlefield(P0, &GUTTER_SKULKER_GUTTER_SHORTCUT)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let blocker = |attacker| {
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: lions,
                attacker,
            }],
        )
        .build()
    };
    let alone = attack(&s, P0, &[skulker], P1);
    let alone = advance_until(&alone, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(apply(&alone, blocker(skulker), &ApplyFlags::NONE).is_err());
    let both = attack(&s, P0, &[skulker, bears], P1);
    let both = advance_until(&both, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(apply(&both, blocker(skulker), &ApplyFlags::NONE).is_ok());

    // Gutter Shortcut on the Bears via disturb.
    let s = Scenario::new()
        .graveyard(P0, &[GUTTER_SKULKER_GUTTER_SHORTCUT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_graveyard(P0, &GUTTER_SKULKER_GUTTER_SHORTCUT)
        .unwrap();
    let (targets, payment) = disturb(vec![Target::Object(bears)]);
    let s = settle(&cast_from(&s, P0, card, targets, payment).unwrap());
    let aura = s
        .find_on_battlefield(P0, &GUTTER_SKULKER_GUTTER_SHORTCUT)
        .unwrap();
    assert_eq!(face_name(&s, aura), "Gutter Shortcut");
}

/// Lantern Bearer: flying; Lanterns' Lift gives +1/+1 and flying.
#[test]
fn lantern_bearer_has_disturb_for_lanterns_lift() {
    let s = Scenario::new()
        .graveyard(P0, &[LANTERN_BEARER_LANTERNS_LIFT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_graveyard(P0, &LANTERN_BEARER_LANTERNS_LIFT)
        .unwrap();
    let (targets, payment) = disturb(vec![Target::Object(bears)]);
    let s = settle(&cast_from(&s, P0, card, targets, payment).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));

    let s = Scenario::new()
        .battlefield(P0, &[LANTERN_BEARER_LANTERNS_LIFT])
        .build();
    let b = s
        .find_on_battlefield(P0, &LANTERN_BEARER_LANTERNS_LIFT)
        .unwrap();
    assert!(s.has_keyword(b, Keyword::Flying));
}

/// Mirrorhall Mimic: enters as a copy of a creature, as a Spirit too; disturb
/// for Ghastly Mimicry.
#[test]
fn mirrorhall_mimic_copies_a_creature_and_has_disturb() {
    let s = Scenario::new()
        .hand(P0, &[MIRRORHALL_MIMIC_GHASTLY_MIMICRY])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRRORHALL_MIMIC_GHASTLY_MIMICRY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let s = choose(&s, P0, vec![giant]);
    let copy = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(3), Some(3)));
    assert!(s.characteristics(copy).unwrap().has_subtype("Spirit"));
    assert!(s.characteristics(copy).unwrap().has_subtype("Giant"));

    // Ghastly Mimicry copies the enchanted creature at your upkeep.
    let s = Scenario::new()
        .graveyard(P0, &[MIRRORHALL_MIMIC_GHASTLY_MIMICRY])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s
        .find_in_graveyard(P0, &MIRRORHALL_MIMIC_GHASTLY_MIMICRY)
        .unwrap();
    let (targets, payment) = disturb(vec![Target::Object(giant)]);
    let s = settle(&cast_from(&s, P0, card, targets, payment).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Hill Giant"), 1);
}

/// Mischievous Catgeist: draw on combat damage to a player; Catlike
/// Curiosity grants that.
#[test]
fn mischievous_catgeist_draws_and_its_aura_grants_the_same() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MISCHIEVOUS_CATGEIST_CATLIKE_CURIOSITY])
        .unknown_library(P0, 2)
        .build();
    let cat = s
        .find_on_battlefield(P0, &MISCHIEVOUS_CATGEIST_CATLIKE_CURIOSITY)
        .unwrap();
    let s = attack(&s, P0, &[cat], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .graveyard(P0, &[MISCHIEVOUS_CATGEIST_CATLIKE_CURIOSITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_graveyard(P0, &MISCHIEVOUS_CATGEIST_CATLIKE_CURIOSITY)
        .unwrap();
    let (targets, payment) = disturb(vec![Target::Object(bears)]);
    let s = settle(&cast_from(&s, P0, card, targets, payment).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Inspired Idea: "Draw three cards. [Your maximum hand size is reduced by
/// three for the rest of the game.]" with cleave {3}{U}{U} (rules 402.2,
/// 702.148).
#[test]
fn inspired_idea_draws_three_and_reduces_hand_size_unless_cleaved() {
    let s = Scenario::new()
        .hand(P0, &[INSPIRED_IDEA])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 6)
        .build();
    let card = s.find_in_hand(P0, &INSPIRED_IDEA).unwrap();
    let plain = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plain.player(P0).hand.len(), 3);
    assert_eq!(plain.max_hand_size(P0), Some(4));
    let cleaved = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Cleave),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(cleaved.player(P0).hand.len(), 3);
    assert_eq!(cleaved.max_hand_size(P0), Some(7));
}

/// Jacob Hauken: the card exiled face down can be looked at by its exiler
/// only (406.3); once it transforms, Hauken's Insight plays it for free
/// (607.1b: the faces' abilities are linked), once each turn.
#[test]
fn jacob_hauken_exiles_face_down_and_hauken_s_insight_plays_it() {
    let s = Scenario::new()
        .battlefield(P0, &[JACOB_HAUKEN_INSPECTOR_HAUKENS_INSIGHT])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let jacob = s
        .find_on_battlefield(P0, &JACOB_HAUKEN_INSPECTOR_HAUKENS_INSIGHT)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, jacob, 0, vec![], Payment::default()).unwrap());
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    let exiled = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Exile)
        .unwrap()
        .id;
    assert!(s.object(exiled).unwrap().face_down);
    assert!(s.visible_to(exiled, P0), "its exiler may look");
    assert!(!s.visible_to(exiled, P1));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(face_name(&s, jacob), "Hauken's Insight");
    // Playing it for free from among the cards exiled with it.
    let free = Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], free).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

#[test]
fn haukens_insight_exiles_the_top_card_each_upkeep() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[JACOB_HAUKEN_INSPECTOR_HAUKENS_INSIGHT])
        .library(P0, &[ISLAND, HILL_GIANT, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .build();
    let s = advance_until(&s, |n| n.turn.number == 3 && !n.stack.is_empty());
    let s = resolve_top(&s);
    let exiled = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Exile)
        .unwrap()
        .id;
    assert!(s.object(exiled).unwrap().face_down);
    assert!(s.visible_to(exiled, P0));
    assert!(!s.visible_to(exiled, P1));
}

// ----- Cleave and exploit ------------------------------------------------------------------

fn cleaved() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Cleave),
        ..Payment::from_pool()
    }
}

/// Casts an exploit creature, sacrifices `victim` to it and returns the
/// state with the exploit trigger (if it has targets) waiting for them.
fn exploit(s: &GameState, card: &OracleId, victim: ObjectId) -> GameState {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    choose(&s, P0, vec![victim])
}

#[test]
fn alchemists_retrieval_bounces_your_permanent_or_any_when_cleaved() {
    let s = Scenario::new()
        .hand(P0, &[ALCHEMISTS_RETRIEVAL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &ALCHEMISTS_RETRIEVAL).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let own = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(own.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let cleaved = settle(&cast_from(&s, P0, card, vec![Target::Object(giant)], cleaved()).unwrap());
    assert!(cleaved.find_in_hand(P1, &HILL_GIANT).is_some());
}

#[test]
fn diver_skaab_sends_a_creature_to_its_owners_library() {
    let s = Scenario::new()
        .hand(P0, &[DIVER_SKAAB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = exploit(&s, &DIVER_SKAAB, bears);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let s = settle(&option(&s, P1, 0));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).library.len(), 3);
}

#[test]
fn lunar_rejection_bounces_a_wolf_or_any_creature_when_cleaved() {
    let s = Scenario::new()
        .hand(P0, &[LUNAR_REJECTION])
        .battlefield(P1, &[AMBUSH_WOLF, HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let wolf = s.find_on_battlefield(P1, &AMBUSH_WOLF).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &LUNAR_REJECTION).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let plain = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(wolf)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(plain.find_in_hand(P1, &AMBUSH_WOLF).is_some());
    assert_eq!(plain.player(P0).hand.len(), 1);
    let cleaved = settle(&cast_from(&s, P0, card, vec![Target::Object(giant)], cleaved()).unwrap());
    assert!(cleaved.find_in_hand(P1, &HILL_GIANT).is_some());
}

#[test]
fn overcharged_amalgam_counters_a_spell_when_it_exploits() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[OVERCHARGED_AMALGAM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERCHARGED_AMALGAM,
        vec![],
        Payment::from_pool(),
    ));
    let amalgam = s.find_on_battlefield(P0, &OVERCHARGED_AMALGAM).unwrap();
    assert!(s.has_keyword(amalgam, Keyword::Flash) && s.has_keyword(amalgam, Keyword::Flying));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "Lightning Bolt was countered");
}

#[test]
fn repository_skaab_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[REPOSITORY_SKAAB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let dead_bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = exploit(&s, &REPOSITORY_SKAAB, bears);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(dead_bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn stitched_assistant_scries_and_draws_only_when_it_exploits() {
    let build = || {
        Scenario::new()
            .hand(P0, &[STITCHED_ASSISTANT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 4)
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = exploit(&s, &STITCHED_ASSISTANT, bears);
    let s = keep_all(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 1);
    // Declining the sacrifice: nothing.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STITCHED_ASSISTANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn wash_away_counters_spells_not_cast_from_hand_or_any_when_cleaved() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[WASH_AWAY])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cast_bolt = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt_spell = spell_at(&cast_bolt, 0);
    let passed = act(&cast_bolt, GameAction::pass(P1));
    let card = passed.find_in_hand(P0, &WASH_AWAY).unwrap();
    assert!(
        cast_from(
            &passed,
            P0,
            card,
            vec![Target::Object(bolt_spell)],
            Payment::from_pool()
        )
        .is_err(),
        "it was cast from its owner's hand"
    );
    let cleaved = settle(
        &cast_from(
            &passed,
            P0,
            card,
            vec![Target::Object(bolt_spell)],
            cleaved(),
        )
        .unwrap(),
    );
    assert_eq!(cleaved.player(P0).life, 20, "countered");
}

#[test]
fn winged_portent_counts_fliers_or_all_creatures_when_cleaved() {
    let s = Scenario::new()
        .hand(P0, &[WINGED_PORTENT])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &WINGED_PORTENT).unwrap();
    let plain = settle(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plain.player(P0).hand.len(), 1);
    let cleaved = settle(&cast_from(&s, P0, card, vec![], cleaved()).unwrap());
    assert_eq!(cleaved.player(P0).hand.len(), 2);
}

/// Soulcipher Board: a token isn't a card (rule 108.2b).
#[test]
fn soulcipher_board_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT])
        .permanent(P0, token)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Biolume Egg, sacrificed with Wheel of Sun and Moon on its owner: it's in
/// the library, so nothing returns (400.7e).
#[test]
fn biolume_egg_in_the_library_does_not_return() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BIOLUME_EGG_BIOLUME_SERPENT, CARRION_FEEDER])
        .hand(P0, &[WHEEL_OF_SUN_AND_MOON])
        .unknown_library(P0, 5)
        .build();
    let serpent = |s: &GameState| {
        let feeder = bf(s, P0, &CARRION_FEEDER);
        let i = ability_index(s, feeder, "Sacrifice a creature");
        let egg = sacrificing(bf(s, P0, &BIOLUME_EGG_BIOLUME_SERPENT));
        let s = resolve_stack(&activate(s, P0, feeder, i, vec![], egg).unwrap());
        through_end_step(&s).find_on_battlefield(P0, &BIOLUME_EGG_BIOLUME_SERPENT)
    };
    assert!(serpent(&s).is_some());
    let s = play(&s, P0, &WHEEL_OF_SUN_AND_MOON, vec![Target::Player(P0)]);
    assert!(serpent(&s).is_none());
}
