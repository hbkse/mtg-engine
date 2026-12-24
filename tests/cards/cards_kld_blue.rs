//! Behaviour tests for the blue Kaladesh (KLD) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P0's upkeep of turn 3, with the trigger(s) on the stack, if any.
fn to_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep)
}

/// Padeem, Consul of Innovation: at the beginning of your upkeep, if you
/// control the artifact with the greatest mana value (or tied), draw a
/// card; not when an opponent's artifact's is greater, nor with no artifact.
#[test]
fn padeem_draws_with_the_greatest_artifact() {
    let board = |mine: &[OracleId], theirs: &[OracleId]| {
        let mut p0 = vec![PADEEM_CONSUL_OF_INNOVATION];
        p0.extend_from_slice(mine);
        Scenario::new()
            .battlefield(P0, &p0)
            .battlefield(P1, theirs)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let hand = |s: &GameState| {
        let s = to_upkeep(s);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        s.player(P0).hand.len()
    };
    let start = |s: &GameState| s.player(P0).hand.len();
    let s = board(&[SOL_RING], &[ORNITHOPTER]);
    assert_eq!(hand(&s), start(&s) + 1, "Padeem's, before the draw step");
    let s = board(&[ORNITHOPTER], &[SOL_RING]);
    assert_eq!(hand(&s), start(&s), "the opponent's is greater");
    let s = board(&[], &[]);
    assert_eq!(hand(&s), start(&s), "no artifact");
}

/// Padeem: artifacts you control have hexproof.
#[test]
fn padeem_gives_your_artifacts_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[PADEEM_CONSUL_OF_INNOVATION, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .build();
    let mine = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let theirs = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(s.has_keyword(mine, Keyword::Hexproof));
    assert!(!s.has_keyword(theirs, Keyword::Hexproof));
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

/// Whether choosing `targets` for the pending trigger is refused.
fn refuses_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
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

/// Draws and discards: answers a pending discard with the first card.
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

/// Answers a pending "put the rest on the bottom" ordering.
fn order_rest(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, *player, cards.clone()),
        _ => s.clone(),
    }
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

// ----- Blue spells ------------------------------------------------------------

/// Aether Tradewinds: return target permanent you control and target
/// permanent you don't control.
#[test]
fn aether_tradewinds_returns_one_of_each() {
    let s = Scenario::new()
        .hand(P0, &[AETHER_TRADEWINDS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AETHER_TRADEWINDS,
            vec![Target::Object(theirs), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &AETHER_TRADEWINDS,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Ceremonious Rejection: counters a colorless spell only.
#[test]
fn ceremonious_rejection_counters_colorless_spells() {
    let s = p1_casts(
        Scenario::new()
            .hand(P0, &[CEREMONIOUS_REJECTION])
            .mana(P0, ManaType::Blue, 1),
        &SOL_RING,
        ManaType::Colorless,
        1,
        vec![],
    );
    let ring = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &CEREMONIOUS_REJECTION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    let s = bolt_in_flight(Scenario::new().hand(P0, &[CEREMONIOUS_REJECTION]).mana(
        P0,
        ManaType::Blue,
        1,
    ));
    let bolt = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &CEREMONIOUS_REJECTION,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Curio Vendor: a 2/1.
#[test]
fn curio_vendor_is_a_two_one() {
    let s = Scenario::new().battlefield(P0, &[CURIO_VENDOR]).build();
    let id = s.find_on_battlefield(P0, &CURIO_VENDOR).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
}

/// Disappearing Act: return a permanent you control as an additional cost;
/// counter target spell.
#[test]
fn disappearing_act_returns_a_permanent_to_counter() {
    let setup = || {
        bolt_in_flight(
            Scenario::new()
                .hand(P0, &[DISAPPEARING_ACT])
                .battlefield(P0, &[GRIZZLY_BEARS])
                .mana(P0, ManaType::Blue, 3),
        )
    };
    let s = setup();
    let bolt = spell_at(&s, 0);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DISAPPEARING_ACT,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "the cost needs a permanent"
    );
    let paid = Payment {
        additional: vec![AdditionalCost::Return(bears)],
        ..Payment::from_pool()
    };
    let s = settle(&cast(
        &s,
        P0,
        &DISAPPEARING_ACT,
        vec![Target::Object(bolt)],
        paid,
    ));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Dramatic Reversal: untap your nonland permanents (not lands, not theirs).
#[test]
fn dramatic_reversal_untaps_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[DRAMATIC_REVERSAL])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, ISLAND])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAMATIC_REVERSAL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(island).unwrap().tapped);
    assert!(s.object(theirs).unwrap().tapped);
}

/// Experimental Aviator: flying; two 1/1 flying Thopters.
#[test]
fn experimental_aviator_makes_two_thopters() {
    let s = Scenario::new()
        .hand(P0, &[EXPERIMENTAL_AVIATOR])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &EXPERIMENTAL_AVIATOR,
        vec![],
        Payment::from_pool(),
    )));
    let aviator = s.find_on_battlefield(P0, &EXPERIMENTAL_AVIATOR).unwrap();
    assert!(s.has_keyword(aviator, Keyword::Flying));
    assert_eq!(named_count(&s, P0, "Thopter Token"), 2);
}

/// Failed Inspection: counter target spell; draw a card, then discard a
/// card.
#[test]
fn failed_inspection_counters_and_loots() {
    let s = bolt_in_flight(
        Scenario::new()
            .hand(P0, &[FAILED_INSPECTION])
            .unknown_hand(P0, 1)
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 4),
    );
    let bolt = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &FAILED_INSPECTION,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = settle(&discard_first(&s));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).hand.len(), 1, "drew one, discarded one");
    assert_eq!(s.player(P0).graveyard.len(), 2, "the spell and the discard");
}

/// Glint-Nest Crane: flying; look at four, may take an artifact.
#[test]
fn glint_nest_crane_takes_an_artifact_from_the_top_four() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[GLINT_NEST_CRANE])
            .library(
                P0,
                &[GRIZZLY_BEARS, SOL_RING, ARCANE_SIGNET, ISLAND, SOL_RING],
            )
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let s = setup();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLINT_NEST_CRANE,
        vec![],
        Payment::from_pool(),
    ));
    let crane = s.find_on_battlefield(P0, &GLINT_NEST_CRANE).unwrap();
    assert!(s.has_keyword(crane, Keyword::Flying));
    let s = resolve_top(&s);
    // A nonartifact card isn't a candidate; the fifth card isn't looked at.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = order_rest(&choose(&s, P0, vec![ring]));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    // Taking none puts all four on the bottom.
    let s = setup();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLINT_NEST_CRANE,
        vec![],
        Payment::from_pool(),
    ));
    let s = order_rest(&choose(&resolve_top(&s), P0, vec![]));
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Insidious Will: counter; change targets; copy an instant or sorcery.
#[test]
fn insidious_will_counters_redirects_and_copies() {
    let setup = || {
        bolt_in_flight(
            Scenario::new()
                .hand(P0, &[INSIDIOUS_WILL])
                .mana(P0, ManaType::Blue, 4),
        )
    };
    let s = setup();
    let bolt = spell_at(&s, 0);
    let countered = settle(&cast_mode(
        &s,
        P0,
        &INSIDIOUS_WILL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(countered.player(P0).life, 20);
    let s = setup();
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &INSIDIOUS_WILL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(1),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 17);
    let s = setup();
    let bolt = spell_at(&s, 0);
    let mut s = cast_mode(
        &s,
        P0,
        &INSIDIOUS_WILL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(2),
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P0).life, 17, "the original");
    assert_eq!(s.player(P1).life, 17, "the copy");
}

/// Long-Finned Skywhale: flying; can block only creatures with flying.
#[test]
fn long_finned_skywhale_blocks_only_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LONG_FINNED_SKYWHALE])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let whale = s.find_on_battlefield(P0, &LONG_FINNED_SKYWHALE).unwrap();
    assert!(s.has_keyword(whale, Keyword::Flying));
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
                    blocker: whale,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(thopter).is_ok());
    assert!(blocks(bears).is_err());
}

/// Malfunction: tap the enchanted artifact or creature; it doesn't untap.
#[test]
fn malfunction_taps_and_keeps_it_tapped() {
    let s = Scenario::new()
        .hand(P0, &[MALFUNCTION])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MALFUNCTION,
            vec![Target::Object(
                s.find_on_battlefield(P1, &SOL_RING).unwrap()
            )],
            Payment::from_pool()
        )
        .is_ok(),
        "artifacts too"
    );
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &MALFUNCTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert!(s.object(giant).unwrap().tapped);
    let mut s = s;
    s.object_mut(bears).unwrap().tapped = true;
    let s = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(giant).unwrap().tapped, "doesn't untap");
    assert!(!s.object(bears).unwrap().tapped, "others untap");
    assert!(!s.object(ring).unwrap().tapped);
}

/// Metallurgic Summonings: casting an instant makes an X/X Construct, X its
/// mana value; with six artifacts, exile it to return your instants and
/// sorceries.
#[test]
fn metallurgic_summonings_makes_constructs() {
    let s = Scenario::new()
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[METALLURGIC_SUMMONINGS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let construct = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Construct Token")
        })
        .expect("a Construct");
    assert_eq!(
        (s.power(construct), s.toughness(construct)),
        (Some(3), Some(3))
    );
}

#[test]
fn metallurgic_summonings_returns_spells_with_six_artifacts() {
    let build = |rings: usize| {
        let mut cards = vec![METALLURGIC_SUMMONINGS];
        cards.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .battlefield(P0, &cards)
            .graveyard(P0, &[LIGHTNING_BOLT, DIVINATION, GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build(6);
    let enchantment = s.find_on_battlefield(P0, &METALLURGIC_SUMMONINGS).unwrap();
    let i = ability_index(&s, enchantment, "Return all instant");
    let s = settle(&activate(&s, P0, enchantment, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &DIVINATION).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &METALLURGIC_SUMMONINGS).is_none());
    let s = build(5);
    let enchantment = s.find_on_battlefield(P0, &METALLURGIC_SUMMONINGS).unwrap();
    let i = ability_index(&s, enchantment, "Return all instant");
    assert!(activate(&s, P0, enchantment, i, vec![], Payment::from_pool()).is_err());
}

/// Nimble Innovator: draw a card on entering.
#[test]
fn nimble_innovator_draws() {
    let s = Scenario::new()
        .hand(P0, &[NIMBLE_INNOVATOR])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &NIMBLE_INNOVATOR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Paradoxical Outcome: return any number of your nonland, nontoken
/// permanents; draw a card for each.
#[test]
fn paradoxical_outcome_draws_for_each_returned() {
    let s = Scenario::new()
        .hand(P0, &[PARADOXICAL_OUTCOME])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    for bad in [island, theirs] {
        assert!(
            try_cast(
                &s,
                P0,
                &PARADOXICAL_OUTCOME,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let two = resolve_top(&cast(
        &s,
        P0,
        &PARADOXICAL_OUTCOME,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(two.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(two.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(two.player(P0).hand.len(), 4, "two returned, two drawn");
    let none = resolve_top(&cast(
        &s,
        P0,
        &PARADOXICAL_OUTCOME,
        vec![],
        Payment::from_pool(),
    ));
    assert!(none.player(P0).hand.is_empty());
}

/// Revolutionary Rebuff: counter a nonartifact spell unless its controller
/// pays {2}.
#[test]
fn revolutionary_rebuff_counters_unless_they_pay() {
    let setup = || {
        bolt_in_flight(
            Scenario::new()
                .hand(P0, &[REVOLUTIONARY_REBUFF])
                .mana(P0, ManaType::Blue, 2)
                .mana(P1, ManaType::Colorless, 2),
        )
    };
    let cast_rebuff = |s: &GameState| {
        let bolt = spell_at(s, 0);
        resolve_top(&cast(
            s,
            P0,
            &REVOLUTIONARY_REBUFF,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        ))
    };
    let s = cast_rebuff(&setup());
    let paid = settle(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 17, "they paid");
    let declined = settle(&pay(&s, P1, None));
    assert_eq!(declined.player(P0).life, 20, "countered");
    let s = p1_casts(
        Scenario::new()
            .hand(P0, &[REVOLUTIONARY_REBUFF])
            .mana(P0, ManaType::Blue, 2),
        &SOL_RING,
        ManaType::Colorless,
        1,
        vec![],
    );
    let ring = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &REVOLUTIONARY_REBUFF,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Saheeli's Artistry: copy an artifact and/or a creature (as an artifact).
#[test]
fn saheelis_artistry_copies_an_artifact_and_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[SAHEELIS_ARTISTRY, SAHEELIS_ARTISTRY])
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 12)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let both = settle(&act(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &SAHEELIS_ARTISTRY).unwrap())
            .targets(vec![Target::Object(ring), Target::Object(bears)])
            .payment(Payment::from_pool())
            .modes(vec![0, 1])
            .build(),
    ));
    assert_eq!(both.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
    let all = both.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert_eq!(all.len(), 2);
    let copy = *all.iter().find(|id| **id != bears).unwrap();
    assert!(
        both.characteristics(copy)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert!(
        !both
            .characteristics(bears)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    let only = settle(&act(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &SAHEELIS_ARTISTRY).unwrap())
            .targets(vec![Target::Object(ring)])
            .payment(Payment::from_pool())
            .modes(vec![0])
            .build(),
    ));
    assert_eq!(only.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
    assert_eq!(only.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 1);
}

/// Select for Inspection: return a tapped creature; scry 1.
#[test]
fn select_for_inspection_bounces_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[SELECT_FOR_INSPECTION])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SELECT_FOR_INSPECTION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELECT_FOR_INSPECTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Shrewd Negotiation: exchange control of your artifact and an artifact or
/// creature you don't control.
#[test]
fn shrewd_negotiation_exchanges_control() {
    let s = Scenario::new()
        .hand(P0, &[SHREWD_NEGOTIATION])
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHREWD_NEGOTIATION,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "the first target must be an artifact"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHREWD_NEGOTIATION,
        vec![Target::Object(ring), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Tezzeret's Ambition: draw three; with no artifacts, discard a card.
#[test]
fn tezzerets_ambition_discards_without_artifacts() {
    let none = Scenario::new()
        .hand(P0, &[TEZZERETS_AMBITION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &none,
        P0,
        &TEZZERETS_AMBITION,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&discard_first(&s));
    assert_eq!(s.player(P0).hand.len(), 2);
    let some = Scenario::new()
        .hand(P0, &[TEZZERETS_AMBITION])
        .battlefield(P0, &[SOL_RING])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &some,
        P0,
        &TEZZERETS_AMBITION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 3);
    let theirs = Scenario::new()
        .hand(P0, &[TEZZERETS_AMBITION])
        .battlefield(P1, &[SOL_RING])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &theirs,
        P0,
        &TEZZERETS_AMBITION,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&discard_first(&s));
    assert_eq!(s.player(P0).hand.len(), 2, "their artifact doesn't count");
}

/// Torrential Gearhulk: flash; when it enters, you may cast an instant card
/// from your graveyard free; exiled afterwards.
#[test]
fn torrential_gearhulk_recasts_an_instant_and_exiles_it() {
    let s = Scenario::new()
        .hand(P0, &[TORRENTIAL_GEARHULK])
        .graveyard(P0, &[LIGHTNING_BOLT, DIVINATION])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORRENTIAL_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let gearhulk = s.find_on_battlefield(P0, &TORRENTIAL_GEARHULK).unwrap();
    assert!(s.has_keyword(gearhulk, Keyword::Flash));
    assert!(refuses_targets(&s, P0, vec![Target::Object(divination)]));
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    exiled(&s, &LIGHTNING_BOLT);
}

/// Vedalken Blademaster: prowess.
#[test]
fn vedalken_blademaster_has_prowess() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[VEDALKEN_BLADEMASTER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield(P0, &VEDALKEN_BLADEMASTER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(4)));
}

/// Weldfast Wingsmith: whenever an artifact you control enters, it gains
/// flying until end of turn (not for another permanent).
#[test]
fn weldfast_wingsmith_flies_when_an_artifact_enters() {
    let setup = |card: OracleId| {
        Scenario::new()
            .hand(P0, &[card])
            .battlefield(P0, &[WELDFAST_WINGSMITH])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = setup(SOL_RING);
    let smith = s.find_on_battlefield(P0, &WELDFAST_WINGSMITH).unwrap();
    assert!(!s.has_keyword(smith, Keyword::Flying));
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.has_keyword(smith, Keyword::Flying));
    let s = setup(GRIZZLY_BEARS);
    let smith = s.find_on_battlefield(P0, &WELDFAST_WINGSMITH).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(!s.has_keyword(smith, Keyword::Flying));
}

// ----- Energy -----------------------------------------------------------------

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

/// Aether Meltdown: flash; you get {E}{E}; enchanted creature gets -4/-0.
#[test]
fn aether_meltdown_weakens_and_gives_energy() {
    let s = Scenario::new()
        .hand(P0, &[AETHER_MELTDOWN])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &AETHER_MELTDOWN,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 2);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(-1), Some(3)));
}

/// Aether Theorist: three {E}; {T}, Pay {E}: scry 1.
#[test]
fn aether_theorist_scries_for_energy() {
    let s = cast_blue(&AETHER_THEORIST, 2);
    assert_eq!(s.player(P0).energy(), 3);
    let mut s = Scenario::new()
        .battlefield(P0, &[AETHER_THEORIST])
        .unknown_library(P0, 3)
        .build();
    s.player_mut(P0).set_energy(1);
    let theorist = s.find_on_battlefield(P0, &AETHER_THEORIST).unwrap();
    let i = ability_index(&s, theorist, "Scry 1");
    let s = settle(&activate(&s, P0, theorist, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    assert!(s.object(theorist).unwrap().tapped);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Aethersquall Ancient: three {E} each upkeep; with eight, return all
/// other creatures as a sorcery.
#[test]
fn aethersquall_ancient_gains_energy_and_bounces_the_board() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[AETHERSQUALL_ANCIENT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0
    }));
    assert_eq!(s.player(P0).energy(), 3);
    let mut s = Scenario::new()
        .battlefield(P0, &[AETHERSQUALL_ANCIENT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let ancient = s.find_on_battlefield(P0, &AETHERSQUALL_ANCIENT).unwrap();
    s.player_mut(P0).set_energy(7);
    let i = ability_index(&s, ancient, "Return all other");
    assert!(activate(&s, P0, ancient, i, vec![], Payment::from_pool()).is_err());
    s.player_mut(P0).set_energy(8);
    let s = settle(&activate(&s, P0, ancient, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    assert!(s.find_on_battlefield(P0, &AETHERSQUALL_ANCIENT).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Confiscation Coup: four {E}, then pay {E} equal to its mana value to
/// gain control.
#[test]
fn confiscation_coup_buys_cheap_permanents() {
    let setup = |card: OracleId| {
        Scenario::new()
            .hand(P0, &[CONFISCATION_COUP])
            .battlefield(P1, &[card])
            .mana(P0, ManaType::Blue, 5)
            .build()
    };
    let s = setup(HILL_GIANT);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFISCATION_COUP,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).energy(), 4);
    let paid = option(&s, P0, 0);
    assert!(paid.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&s, P0, 1);
    assert!(declined.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(declined.player(P0).energy(), 4);
    // Mana value 5 is more than the four {E} you have.
    let s = setup(SERRA_ANGEL);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFISCATION_COUP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).energy(), 4);
}

/// Era of Innovation: when an artifact or Artificer you control enters, pay
/// {1} for {E}{E}; six {E} and a sacrifice draw three.
#[test]
fn era_of_innovation_pays_for_energy_and_draws() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
            .battlefield(P0, &[ERA_OF_INNOVATION])
            .unknown_library(P0, 4)
            .mana(P0, ManaType::Colorless, 2)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = setup();
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).energy(), 2);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).energy(), 0);
    let s = setup();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).energy(), 0, "a nonartifact non-Artificer");
    let mut s = Scenario::new()
        .battlefield(P0, &[ERA_OF_INNOVATION])
        .unknown_library(P0, 4)
        .build();
    let era = s.find_on_battlefield(P0, &ERA_OF_INNOVATION).unwrap();
    s.player_mut(P0).set_energy(6);
    let i = ability_index(&s, era, "Draw three");
    let s = settle(&activate(&s, P0, era, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).energy(), 0);
    assert!(s.find_on_battlefield(P0, &ERA_OF_INNOVATION).is_none());
}

/// Glimmer of Genius: scry 2, draw two, get {E}{E}.
#[test]
fn glimmer_of_genius_scries_draws_and_gives_energy() {
    let s = Scenario::new()
        .hand(P0, &[GLIMMER_OF_GENIUS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLIMMER_OF_GENIUS,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).energy(), 2);
}

/// Hightide Hermit: defender; four {E}; pay {E}{E} to attack this turn.
#[test]
fn hightide_hermit_attacks_for_energy() {
    let s = cast_blue(&HIGHTIDE_HERMIT, 5);
    assert_eq!(s.player(P0).energy(), 4);
    let hermit = s.find_on_battlefield(P0, &HIGHTIDE_HERMIT).unwrap();
    assert!(s.has_keyword(hermit, Keyword::Defender));
    let mut s = Scenario::new().battlefield(P0, &[HIGHTIDE_HERMIT]).build();
    s.player_mut(P0).set_energy(2);
    let hermit = s.find_on_battlefield(P0, &HIGHTIDE_HERMIT).unwrap();
    let plain = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    assert!(
        apply(
            &plain,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: hermit,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let i = ability_index(&s, hermit, "attack this turn");
    let s = settle(&activate(&s, P0, hermit, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[hermit], P1);
    assert!(s.object(hermit).unwrap().tapped);
}

/// Janjeet Sentry: two {E}; {T}, Pay {E}{E}: you may tap or untap an
/// artifact or creature.
#[test]
fn janjeet_sentry_taps_or_untaps() {
    let s = cast_blue(&JANJEET_SENTRY, 3);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .battlefield(P0, &[JANJEET_SENTRY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    s.player_mut(P0).set_energy(2);
    let sentry = s.find_on_battlefield(P0, &JANJEET_SENTRY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, sentry, "tap or untap");
    let go = |target| {
        resolve_top(
            &activate(
                &s,
                P0,
                sentry,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let tapped = option(&option(&go(bears), P0, 1), P0, 0);
    assert!(tapped.object(bears).unwrap().tapped);
    assert_eq!(tapped.player(P0).energy(), 0);
    let untapped = option(&option(&go(giant), P0, 1), P0, 1);
    assert!(!untapped.object(giant).unwrap().tapped);
    let declined = option(&go(bears), P0, 0);
    assert!(!declined.object(bears).unwrap().tapped);
}

/// Minister of Inquiries: two {E}; {T}, Pay {E}: target player mills three.
#[test]
fn minister_of_inquiries_mills_three() {
    let s = cast_blue(&MINISTER_OF_INQUIRIES, 1);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .battlefield(P0, &[MINISTER_OF_INQUIRIES])
        .unknown_library(P1, 5)
        .build();
    s.player_mut(P0).set_energy(1);
    let minister = s.find_on_battlefield(P0, &MINISTER_OF_INQUIRIES).unwrap();
    let i = ability_index(&s, minister, "mills three");
    let s = settle(
        &activate(
            &s,
            P0,
            minister,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P0).energy(), 0);
}

/// Thriving Turtle: two {E}; attacking, pay {E}{E} for a +1/+1 counter.
#[test]
fn thriving_turtle_pays_energy_for_a_counter() {
    let s = cast_blue(&THRIVING_TURTLE, 1);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THRIVING_TURTLE])
        .build();
    s.player_mut(P0).set_energy(2);
    let turtle = s.find_on_battlefield(P0, &THRIVING_TURTLE).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[turtle], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(counters_on(&paid, turtle), 1);
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&attacked, P0, 1);
    assert_eq!(counters_on(&declined, turtle), 0);
}
