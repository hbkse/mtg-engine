//! Behaviour tests for the blue Aether Revolt (AER) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Mechanized Production: each upkeep, a token copy of the enchanted
/// artifact; with eight sharing a name, you win.
#[test]
fn mechanized_production_copies_and_wins_with_eight() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ORNITHOPTER,
                ORNITHOPTER,
                ORNITHOPTER,
                ORNITHOPTER,
                ORNITHOPTER,
                ORNITHOPTER,
                ORNITHOPTER,
            ],
        )
        .hand(P0, &[MECHANIZED_PRODUCTION])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MECHANIZED_PRODUCTION,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Mechanized Production: fewer than eight alike, only the copy.
#[test]
fn mechanized_production_copies_the_enchanted_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .hand(P0, &[MECHANIZED_PRODUCTION])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MECHANIZED_PRODUCTION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Skyship Plunderer: combat damage to a player gives another counter of
/// each kind on the target, energy on a player included.
#[test]
fn skyship_plunderer_adds_energy_and_counters() {
    let mut s = Scenario::new()
        .battlefield(P0, &[SKYSHIP_PLUNDERER])
        .build();
    s.player_mut(P0).set_energy(2);
    s.player_mut(P0).set_poison(1);
    let plunderer = s.find_on_battlefield(P0, &SKYSHIP_PLUNDERER).unwrap();
    s.object_mut(plunderer).unwrap().summoning_sick = false;
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[plunderer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).energy(), s.player(P0).poison()), (3, 2));
}

// ----- Shared helpers ------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

/// P1 (the active player) casts `card` with `mana` of `color`; P0 then has
/// priority with it on the stack (at index 0).
fn p1_casts(
    scenario: Scenario,
    card: &OracleId,
    color: ManaType,
    mana: u32,
    targets: Vec<Target>,
) -> GameState {
    let s = scenario
        .active_player(P1)
        .hand(P1, std::slice::from_ref(card))
        .mana(P1, color, mana)
        .build();
    let s = cast(&s, P1, card, targets, Payment::from_pool());
    act(&s, GameAction::pass(P1))
}

/// P1's Lightning Bolt aimed at P0 is on the stack, P0 has priority.
fn bolt_in_flight(scenario: Scenario) -> GameState {
    p1_casts(
        scenario,
        &LIGHTNING_BOLT,
        ManaType::Red,
        1,
        vec![Target::Player(P0)],
    )
}

/// Answers a pending discard with the first card in hand.
fn discard_first(s: &GameState) -> GameState {
    if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        })
    ) {
        let card = s.player(P0).hand[0];
        choose(s, P0, vec![card])
    } else {
        s.clone()
    }
}

/// A payment tapping `artifacts` for improvise, the rest from the pool.
fn improvising(artifacts: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Improvise(artifacts)],
        ..Payment::from_pool()
    }
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

/// Casts `card` from P0's hand with `mana` blue and resolves it and its
/// enters trigger.
fn cast_blue(card: &OracleId, mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Blue, mana)
        .build();
    settle(&resolve_top(&cast(
        &s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )))
}

// ----- Blue spells and creatures ----------------------------------------------

/// Baral, Chief of Compliance: instant and sorcery spells cost {1} less.
#[test]
fn baral_makes_instants_and_sorceries_cheaper() {
    let with = Scenario::new()
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[BARAL_CHIEF_OF_COMPLIANCE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(&with, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    let without = Scenario::new()
        .hand(P0, &[DIVINATION])
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(try_cast(&without, P0, &DIVINATION, vec![], Payment::from_pool()).is_err());
}

/// Baral: whenever a spell or ability you control counters a spell, you may
/// draw then discard.
#[test]
fn baral_loots_when_you_counter_a_spell() {
    let setup = || {
        bolt_in_flight(
            Scenario::new()
                .hand(P0, &[DISALLOW])
                .unknown_hand(P0, 1)
                .unknown_library(P0, 3)
                .battlefield(P0, &[BARAL_CHIEF_OF_COMPLIANCE])
                .mana(P0, ManaType::Blue, 2),
        )
    };
    let s = setup();
    let bolt = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &DISALLOW,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "countered, for {{U}}{{U}}");
    let yes = settle(&discard_first(&option(&s, P0, 1)));
    assert_eq!(yes.player(P0).hand.len(), 1);
    assert_eq!(
        yes.player(P0).graveyard.len(),
        2,
        "Disallow and the discard"
    );
    let no = settle(&option(&s, P0, 0));
    assert_eq!(no.player(P0).graveyard.len(), 1);
}

/// Baral's Expertise: return up to three artifacts and/or creatures; cast a
/// spell with mana value 4 or less free.
#[test]
fn barals_expertise_returns_three_and_casts_free() {
    let s = Scenario::new()
        .hand(P0, &[BARALS_EXPERTISE, SOL_RING, HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, ARCANE_SIGNET, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let signet = s.find_on_battlefield(P1, &ARCANE_SIGNET).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BARALS_EXPERTISE,
            vec![
                Target::Object(bears),
                Target::Object(giant),
                Target::Object(signet),
                Target::Object(angel)
            ],
            Payment::from_pool()
        )
        .is_err(),
        "at most three"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &BARALS_EXPERTISE,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARALS_EXPERTISE,
        vec![
            Target::Object(bears),
            Target::Object(giant),
            Target::Object(signet),
        ],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &ARCANE_SIGNET).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    let s = settle(&cast_from(&s, P0, ring, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Bastion Inventor: hexproof; improvise.
#[test]
fn bastion_inventor_is_cast_with_improvise() {
    let s = Scenario::new()
        .hand(P0, &[BASTION_INVENTOR])
        .battlefield(P0, &[SOL_RING, SOL_RING, SOL_RING, SOL_RING, SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let rings = s.find_all_on_battlefield(P0, &SOL_RING);
    assert!(try_cast(&s, P0, &BASTION_INVENTOR, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &BASTION_INVENTOR,
        vec![],
        improvising(rings.clone()),
    ));
    let inventor = s.find_on_battlefield(P0, &BASTION_INVENTOR).unwrap();
    assert!(s.has_keyword(inventor, Keyword::Hexproof));
    assert!(rings.iter().all(|r| s.object(*r).unwrap().tapped));
}

/// Disallow: counter target spell.
#[test]
fn disallow_counters_a_spell() {
    let s = bolt_in_flight(
        Scenario::new()
            .hand(P0, &[DISALLOW])
            .mana(P0, ManaType::Blue, 3),
    );
    let bolt = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &DISALLOW,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
}

/// Dispersal Technician: you may return target artifact to its owner's hand.
#[test]
fn dispersal_technician_may_return_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[DISPERSAL_TECHNICIAN])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISPERSAL_TECHNICIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, P0, vec![Target::Object(ring)]);
    let yes = settle(&option(&s, P0, 1));
    assert!(yes.find_in_hand(P1, &SOL_RING).is_some());
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Efficient Construction: a Thopter for each artifact spell you cast.
#[test]
fn efficient_construction_makes_thopters_for_artifact_spells() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .battlefield(P0, &[EFFICIENT_CONSTRUCTION])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(named_count(&s, P0, "Thopter Token"), 0);
    let s = settle(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(named_count(&s, P0, "Thopter Token"), 1);
}

/// Hinterland Drake: flying; can't block artifact creatures.
#[test]
fn hinterland_drake_cant_block_artifact_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HINTERLAND_DRAKE])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let drake = s.find_on_battlefield(P0, &HINTERLAND_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[thopter, bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: drake,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(thopter).is_err());
    assert!(blocks(bears).is_ok());
}

/// Ice Over: the enchanted permanent doesn't untap.
#[test]
fn ice_over_keeps_a_permanent_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .attached(P0, &ICE_OVER, P1, &HILL_GIANT)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(giant).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Ice Over enchants an artifact or creature only.
#[test]
fn ice_over_refuses_lands() {
    let s = Scenario::new()
        .hand(P0, &[ICE_OVER])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ICE_OVER,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Illusionist's Stratagem: flicker up to two creatures you control; draw.
#[test]
fn illusionists_stratagem_flickers_two_creatures_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[ILLUSIONISTS_STRATAGEM])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ILLUSIONISTS_STRATAGEM,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_ne!(back, bears);
    assert_eq!(counters_on(&s, back), 0);
    assert_ne!(s.find_on_battlefield(P0, &HILL_GIANT).unwrap(), giant);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Leave in the Dust: return a nonland permanent; draw a card.
#[test]
fn leave_in_the_dust_bounces_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[LEAVE_IN_THE_DUST])
        .battlefield(P1, &[HILL_GIANT, ISLAND])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LEAVE_IN_THE_DUST,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEAVE_IN_THE_DUST,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Metallic Rebuke: improvise; counter unless its controller pays {3}.
#[test]
fn metallic_rebuke_counters_unless_they_pay_three() {
    let setup = || {
        bolt_in_flight(
            Scenario::new()
                .hand(P0, &[METALLIC_REBUKE])
                .battlefield(P0, &[SOL_RING, SOL_RING])
                .mana(P0, ManaType::Blue, 1)
                .mana(P1, ManaType::Colorless, 3),
        )
    };
    let s = setup();
    let bolt = spell_at(&s, 0);
    let rings = s.find_all_on_battlefield(P0, &SOL_RING);
    let s = resolve_top(&cast(
        &s,
        P0,
        &METALLIC_REBUKE,
        vec![Target::Object(bolt)],
        improvising(rings),
    ));
    let paid = settle(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 17);
    let declined = settle(&pay(&s, P1, None));
    assert_eq!(declined.player(P0).life, 20);
}

/// Quicksmith Spy: the artifact gains "{T}: Draw a card" while you control
/// the Spy.
#[test]
fn quicksmith_spy_lets_an_artifact_draw() {
    let s = Scenario::new()
        .hand(P0, &[QUICKSMITH_SPY, LIGHTNING_BOLT])
        .battlefield(P0, &[ARCANE_SIGNET])
        .battlefield(P1, &[SOL_RING])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let signet = s.find_on_battlefield(P0, &ARCANE_SIGNET).unwrap();
    let theirs = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let before = s.abilities_of(signet).len();
    let s = resolve_top(&cast(&s, P0, &QUICKSMITH_SPY, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = target_trigger(&s, P0, vec![Target::Object(signet)]);
    assert_eq!(s.abilities_of(signet).len(), before + 1);
    let i = ability_index(&s, signet, "Draw a card");
    let drew = settle(&activate(&s, P0, signet, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 2, "Bolt and the card drawn");
    let spy = s.find_on_battlefield(P0, &QUICKSMITH_SPY).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(spy)],
        Payment::from_pool(),
    ));
    assert_eq!(s.abilities_of(signet).len(), before, "the Spy left");
}

/// Reverse Engineer: improvise; draw three cards.
#[test]
fn reverse_engineer_draws_three_with_improvise() {
    let s = Scenario::new()
        .hand(P0, &[REVERSE_ENGINEER])
        .battlefield(P0, &[SOL_RING, SOL_RING, SOL_RING])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let rings = s.find_all_on_battlefield(P0, &SOL_RING);
    let s = resolve_top(&cast(&s, P0, &REVERSE_ENGINEER, vec![], improvising(rings)));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Salvage Scuttler: attacking, return an artifact you control to hand.
#[test]
fn salvage_scuttler_returns_an_artifact_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SALVAGE_SCUTTLER, SOL_RING, ARCANE_SIGNET])
        .build();
    let scuttler = s.find_on_battlefield(P0, &SALVAGE_SCUTTLER).unwrap();
    let signet = s.find_on_battlefield(P0, &ARCANE_SIGNET).unwrap();
    let s = resolve_top(&attack(&s, P0, &[scuttler], P1));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![signet])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ARCANE_SIGNET).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Take into Custody: tap target creature; it doesn't untap during its
/// controller's next untap step.
#[test]
fn take_into_custody_taps_and_freezes() {
    let s = Scenario::new()
        .hand(P0, &[TAKE_INTO_CUSTODY])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAKE_INTO_CUSTODY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(giant).unwrap().tapped, "stays tapped");
}

/// Trophy Mage: you may search for an artifact card with mana value 3.
#[test]
fn trophy_mage_fetches_a_three_mana_artifact() {
    let three = || CardDefinition::artifact(OracleId::new("test-artifact-3"), "Test Gizmo", "{3}");
    let setup = || {
        Scenario::new()
            .hand(P0, &[TROPHY_MAGE])
            .card_in_library(P0, three())
            .library(P0, &[SOL_RING, ARCANE_SIGNET])
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = setup();
    let gizmo = find_in_library(&s, P0, &OracleId::new("test-artifact-3")).unwrap();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &TROPHY_MAGE,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ring]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 1"
    );
    let s = choose(&s, P0, vec![gizmo]);
    assert!(
        s.find_in_hand(P0, &OracleId::new("test-artifact-3"))
            .is_some()
    );
    let s = setup();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &TROPHY_MAGE,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 0);
    assert!(s.player(P0).hand.is_empty());
}

/// Whir of Invention: improvise; search for an artifact with mana value X
/// or less and put it onto the battlefield.
#[test]
fn whir_of_invention_puts_an_artifact_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[WHIR_OF_INVENTION])
        .library(P0, &[ARCANE_SIGNET, SOL_RING])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let signet = find_in_library(&s, P0, &ARCANE_SIGNET).unwrap();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WHIR_OF_INVENTION,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![signet]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 2 is more than X"
    );
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Wind-Kin Raiders: flying; improvise.
#[test]
fn wind_kin_raiders_is_cast_with_improvise() {
    let s = Scenario::new()
        .hand(P0, &[WIND_KIN_RAIDERS])
        .battlefield(P0, &[SOL_RING, SOL_RING, SOL_RING, SOL_RING])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let rings = s.find_all_on_battlefield(P0, &SOL_RING);
    let s = resolve_top(&cast(&s, P0, &WIND_KIN_RAIDERS, vec![], improvising(rings)));
    let raiders = s.find_on_battlefield(P0, &WIND_KIN_RAIDERS).unwrap();
    assert!(s.has_keyword(raiders, Keyword::Flying));
}

// ----- Energy -----------------------------------------------------------------

/// Aether Swooper: flying; two {E}; attacking, pay {E}{E} for a Servo.
#[test]
fn aether_swooper_makes_a_servo_for_energy() {
    let s = cast_blue(&AETHER_SWOOPER, 2);
    assert_eq!(s.player(P0).energy(), 2);
    let swooper = s.find_on_battlefield(P0, &AETHER_SWOOPER).unwrap();
    assert!(s.has_keyword(swooper, Keyword::Flying));
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHER_SWOOPER])
        .build();
    s.player_mut(P0).set_energy(2);
    let swooper = s.find_on_battlefield(P0, &AETHER_SWOOPER).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[swooper], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(named_count(&paid, P0, "Servo Token"), 1);
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&attacked, P0, 1);
    assert_eq!(named_count(&declined, P0, "Servo Token"), 0);
}

/// Aethertide Whale: flying; six {E}; Pay four {E}: return it to hand.
#[test]
fn aethertide_whale_returns_itself_for_energy() {
    let s = cast_blue(&AETHERTIDE_WHALE, 6);
    assert_eq!(s.player(P0).energy(), 6);
    let whale = s.find_on_battlefield(P0, &AETHERTIDE_WHALE).unwrap();
    assert!(s.has_keyword(whale, Keyword::Flying));
    let i = ability_index(&s, whale, "Return this creature");
    let s = settle(&activate(&s, P0, whale, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).energy(), 2);
    assert!(s.find_in_hand(P0, &AETHERTIDE_WHALE).is_some());
    let mut poor = Scenario::new().battlefield(P0, &[AETHERTIDE_WHALE]).build();
    poor.player_mut(P0).set_energy(3);
    let whale = poor.find_on_battlefield(P0, &AETHERTIDE_WHALE).unwrap();
    let i = ability_index(&poor, whale, "Return this creature");
    assert!(activate(&poor, P0, whale, i, vec![], Payment::from_pool()).is_err());
}

/// Shielded Aether Thief: flash; whenever it blocks you get {E}; {T}, Pay
/// {E}{E}{E}: draw a card.
#[test]
fn shielded_aether_thief_gets_energy_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHIELDED_AETHER_THIEF])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let thief = s.find_on_battlefield(P0, &SHIELDED_AETHER_THIEF).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(thief, Keyword::Flash));
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = settle(&block(&s, P0, thief, giant));
    assert_eq!(s.player(P0).energy(), 1);
    let mut s = Scenario::new()
        .battlefield(P0, &[SHIELDED_AETHER_THIEF])
        .unknown_library(P0, 3)
        .build();
    s.player_mut(P0).set_energy(3);
    let thief = s.find_on_battlefield(P0, &SHIELDED_AETHER_THIEF).unwrap();
    let i = ability_index(&s, thief, "Draw a card");
    let s = settle(&activate(&s, P0, thief, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).energy(), 0);
}

/// Shipwreck Moray: four {E}; Pay {E}: +2/-2 until end of turn.
#[test]
fn shipwreck_moray_trades_toughness_for_power() {
    let s = cast_blue(&SHIPWRECK_MORAY, 4);
    assert_eq!(s.player(P0).energy(), 4);
    let moray = s.find_on_battlefield(P0, &SHIPWRECK_MORAY).unwrap();
    let i = ability_index(&s, moray, "gets +2/-2");
    let s = settle(&activate(&s, P0, moray, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&activate(&s, P0, moray, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(moray), s.toughness(moray)), (Some(4), Some(1)));
    assert_eq!(s.player(P0).energy(), 2);
}
