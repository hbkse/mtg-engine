//! Behaviour tests for the blue New Phyrexia (NPH) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Chained Throatseeker: "This creature can't attack unless defending
/// player is poisoned" (rules 508.1c, 122.1f: one or more poison counters).
#[test]
fn chained_throatseeker_attacks_only_a_poisoned_player() {
    for poison in [0, 1] {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CHAINED_THROATSEEKER])
            .build();
        s.player_mut(P1).set_poison(poison);
        let seeker = s.find_on_battlefield(P0, &CHAINED_THROATSEEKER).unwrap();
        let s = to_declare_attackers(&s);
        assert_eq!(
            try_declare_attack(&s, P0, &[seeker], P1).is_ok(),
            poison > 0
        );
    }
}

/// Jin-Gitaxias, Core Augur: "At the beginning of your end step, draw
/// seven cards." "Each opponent's maximum hand size is reduced by seven."
/// The opponent discards their whole hand in their cleanup step.
#[test]
fn jin_gitaxias_core_augur_empties_the_opponents_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[JIN_GITAXIAS_CORE_AUGUR])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    assert_eq!(s.max_hand_size(P1), Some(0));
    assert_eq!(s.max_hand_size(P0), Some(7));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 7);
    let s = advance_until(&s, |s| matches!(s.pending, Some(Decision::Discard { .. })));
    let hand = s.player(P1).hand.clone();
    assert_eq!(
        s.pending,
        Some(Decision::Discard {
            player: P1,
            count: hand.len()
        }),
        "turn {} {:?}",
        s.turn.number,
        s.turn.step
    );
    let s = choose(&s, P1, hand);
    assert!(s.player(P1).hand.is_empty(), "discarded down to none");
    assert_eq!(s.player(P1).graveyard.len(), 4);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Argent Mutation: "Target permanent becomes an artifact in addition to its
/// other types until end of turn. Draw a card."
#[test]
fn argent_mutation_makes_an_artifact_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ARGENT_MUTATION])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ARGENT_MUTATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let ch = c.characteristics(bears).unwrap();
    assert!(ch.has_type(CardType::Artifact) && ch.has_type(CardType::Creature));
    assert_eq!(c.player(P0).hand.len(), 1);
}

/// Argent Mutation ruling: if the permanent is an illegal target on
/// resolution, nothing happens, and you don't draw.
#[test]
fn argent_mutation_fizzles_without_a_draw() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ARGENT_MUTATION, SHOCK])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = cast(
        &s,
        P0,
        &ARGENT_MUTATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = cast(
        &c,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = settle(&c);
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(c.player(P0).hand.len(), 0, "no card drawn");
}

/// Arm with Aether: "Until end of turn, creatures you control gain 'Whenever
/// this creature deals damage to an opponent, you may return target creature
/// that player controls to its owner's hand.'"
#[test]
fn arm_with_aether_bounces_the_damaged_players_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ARM_WITH_AETHER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ARM_WITH_AETHER,
        vec![],
        Payment::from_pool(),
    ));
    let a = attack(&to_declare_attackers(&c), P0, &[bears], P1);
    let hit = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    // The trigger targets a creature the damaged player controls.
    let hit = choose_targets(&hit, P0, vec![Target::Object(giant)]);
    let hit = resolve_top(&hit);
    let yes = option(&hit, P0, 1);
    assert!(yes.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(yes.player(P1).life, 18);
    let no = option(&hit, P0, 0);
    assert!(no.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Arm with Aether ruling: only creatures on the battlefield as it resolves
/// gain the ability.
#[test]
fn arm_with_aether_skips_later_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ARM_WITH_AETHER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ARM_WITH_AETHER,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&cast(&c, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let granted = c
        .abilities_of(bears)
        .iter()
        .any(|a| matches!(a, Ability::Triggered(_)));
    assert!(!granted, "a later creature has no granted trigger");
}

/// Blighted Agent: "Infect. This creature can't be blocked."
#[test]
fn blighted_agent_is_unblockable_poison() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTED_AGENT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let agent = s.find_on_battlefield(P0, &BLIGHTED_AGENT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(agent, Keyword::Infect));
    let a = attack(&to_declare_attackers(&s), P0, &[agent], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(bears, agent)]).is_err());
    assert_eq!(hit_unblocked(&s, agent).player(P1).poison(), 1);
}

/// Chancellor of the Spires: "You may reveal this card from your opening hand.
/// If you do, at the beginning of the first upkeep, each opponent mills seven
/// cards."
#[test]
fn chancellor_of_the_spires_mills_seven_at_the_first_upkeep() {
    let mut deck0: Vec<OracleId> = vec![CHANCELLOR_OF_THE_SPIRES];
    deck0.extend(vec![ISLAND; 20]);
    let mut deck1: Vec<OracleId> = vec![];
    deck1.extend(vec![FOREST; 20]);
    let g = Game::new(&deck0, &deck1);
    let chancellor = g.hand(P0, &CHANCELLOR_OF_THE_SPIRES);
    let s = choose(&g.s, P0, vec![chancellor]);
    assert!(s.find_in_hand(P0, &CHANCELLOR_OF_THE_SPIRES).is_some());
    let before = s.player(P1).library.len();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P1).library.len(), before - 7);
    assert_eq!(s.player(P1).graveyard.len(), 7);
    assert_eq!(s.player(P0).graveyard.len(), 0);
}

/// Chancellor of the Spires: "Flying. When this creature enters, you may cast
/// target instant or sorcery card from an opponent's graveyard without paying
/// its mana cost."
#[test]
fn chancellor_of_the_spires_casts_an_opponents_spell() {
    let build = || {
        Scenario::new()
            .hand(P0, &[CHANCELLOR_OF_THE_SPIRES])
            .graveyard(P0, &[SHOCK])
            .graveyard(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = build();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CHANCELLOR_OF_THE_SPIRES,
        vec![],
        Payment::from_pool(),
    ));
    let chancellor = c
        .find_on_battlefield(P0, &CHANCELLOR_OF_THE_SPIRES)
        .unwrap();
    assert!(c.has_keyword(chancellor, Keyword::Flying));
    for bad in [mine, bears] {
        assert!(
            apply(
                &c,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only an instant or sorcery card in an opponent's graveyard"
        );
    }
    let c = choose_targets(&c, P0, vec![Target::Object(bolt)]);
    let c = resolve_top(&c);
    let offer = match c.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => card,
        other => panic!("expected a cast offer, got {other:?}"),
    };
    let cast_it = cast_from(&c, P0, offer, vec![Target::Player(P1)], free()).unwrap();
    let done = settle(&cast_it);
    assert_eq!(done.player(P1).life, 17);
}

/// Corrupted Resolve: "Counter target spell if its controller is poisoned."
#[test]
fn corrupted_resolve_counters_only_a_poisoned_players_spell() {
    for poison in [0, 1] {
        let mut s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[CORRUPTED_RESOLVE])
            .mana(P1, ManaType::Green, 2)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        s.player_mut(P1).set_poison(poison);
        let c = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let spell = spell_at(&c, 0);
        let c = act(&c, GameAction::pass(P1));
        let c = settle(&cast(
            &c,
            P0,
            &CORRUPTED_RESOLVE,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        ));
        assert_eq!(
            c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
            poison > 0,
            "poison {poison}"
        );
    }
}

/// Deceiver Exarch: "Flash. When this creature enters, choose one — Untap
/// target permanent you control; or tap target permanent an opponent
/// controls."
#[test]
fn deceiver_exarch_untaps_or_taps() {
    let build = || {
        Scenario::new()
            .battlefield_tapped(P0, &[SOL_RING])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[DECEIVER_EXARCH])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DECEIVER_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 0);
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(ring)]));
    assert!(!c.object(ring).unwrap().tapped);
    let c = resolve_top(&cast(
        &s,
        P0,
        &DECEIVER_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 1);
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert!(c.object(bears).unwrap().tapped);
}

/// Deceiver Exarch has flash: it can be cast on the opponent's turn.
#[test]
fn deceiver_exarch_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DECEIVER_EXARCH])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &DECEIVER_EXARCH, vec![], Payment::from_pool()).is_ok());
}

/// Defensive Stance: "Enchanted creature gets -1/+1."
#[test]
fn defensive_stance_shifts_power_to_toughness() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &DEFENSIVE_STANCE, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(3)));
}

fn life_payment(n: u32) -> Payment {
    Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    }
}

/// Gitaxian Probe: "({U/P} can be paid with either {U} or 2 life.) Look at
/// target player's hand. Draw a card." Ruling: you draw even if their hand is
/// empty.
#[test]
fn gitaxian_probe_looks_and_draws_for_two_life() {
    let s = Scenario::new()
        .hand(P0, &[GITAXIAN_PROBE])
        .hand(P1, &[SHOCK])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GITAXIAN_PROBE,
        vec![Target::Player(P1)],
        life_payment(1),
    ));
    assert_eq!(c.player(P0).life, 18);
    assert_eq!(c.player(P0).hand.len(), 1);
    // An empty hand still draws.
    let s = Scenario::new()
        .hand(P0, &[GITAXIAN_PROBE])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GITAXIAN_PROBE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).life, 20);
    assert_eq!(c.player(P0).hand.len(), 1);
}

/// Impaler Shrike: "Flying. Whenever this creature deals combat damage to a
/// player, you may sacrifice it. If you do, draw three cards."
#[test]
fn impaler_shrike_sacrifices_for_three_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPALER_SHRIKE])
        .library(P0, &[ISLAND, FOREST, ISLAND, FOREST, ISLAND])
        .build();
    let shrike = s.find_on_battlefield(P0, &IMPALER_SHRIKE).unwrap();
    assert!(s.has_keyword(shrike, Keyword::Flying));
    let c = resolve_top(&hit_unblocked(&s, shrike));
    let yes = settle(&choose(&c, P0, vec![shrike]));
    assert!(yes.find_on_battlefield(P0, &IMPALER_SHRIKE).is_none());
    assert_eq!(yes.player(P0).hand.len(), 3);
    assert_eq!(yes.player(P1).life, 17);
    let no = settle(&choose(&c, P0, vec![]));
    assert!(no.find_on_battlefield(P0, &IMPALER_SHRIKE).is_some());
    assert_eq!(no.player(P0).hand.len(), 0);
}

/// Mental Misstep: "Counter target spell with mana value 1." Sol Ring is one,
/// Grizzly Bears two.
#[test]
fn mental_misstep_counters_only_mana_value_one() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SOL_RING])
        .hand(P0, &[MENTAL_MISSTEP])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let c = cast(&s, P1, &SOL_RING, vec![], Payment::from_pool());
    let spell = spell_at(&c, 0);
    let c = act(&c, GameAction::pass(P1));
    let c = settle(&cast(
        &c,
        P0,
        &MENTAL_MISSTEP,
        vec![Target::Object(spell)],
        life_payment(1),
    ));
    assert_eq!(c.player(P0).life, 18);
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    // A mana value 2 spell isn't a legal target.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MENTAL_MISSTEP])
        .mana(P1, ManaType::Green, 2)
        .build();
    let c = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&c, 0);
    let c = act(&c, GameAction::pass(P1));
    assert!(
        try_cast(
            &c,
            P0,
            &MENTAL_MISSTEP,
            vec![Target::Object(spell)],
            life_payment(1)
        )
        .is_err()
    );
}

/// Mindculling: "You draw two cards and target opponent discards two cards."
#[test]
fn mindculling_draws_two_and_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[MINDCULLING])
        .hand(P1, &[SHOCK, ISLAND, FOREST])
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &MINDCULLING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).hand.len(), 2);
    let a = c.find_in_hand(P1, &SHOCK).unwrap();
    let b = c.find_in_hand(P1, &ISLAND).unwrap();
    let c = settle(&choose(&c, P1, vec![a, b]));
    assert_eq!(c.player(P1).hand.len(), 1);
    assert_eq!(c.player(P1).graveyard.len(), 2);
    // With no cards in hand the opponent discards nothing and you still draw.
    let s = Scenario::new()
        .hand(P0, &[MINDCULLING])
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &MINDCULLING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).hand.len(), 2);
}

/// Numbing Dose: "Enchant artifact or creature. Enchanted permanent doesn't
/// untap during its controller's untap step. At the beginning of the upkeep of
/// enchanted permanent's controller, that player loses 1 life."
#[test]
fn numbing_dose_keeps_it_tapped_and_drains_its_controller() {
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::End)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .attached(P0, &NUMBING_DOSE, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P1 && !s.stack.is_empty()
    });
    // The untap step has passed: the unenchanted creature untapped.
    assert!(c.object(bears).unwrap().tapped);
    assert!(!c.object(giant).unwrap().tapped);
    let c = resolve_top(&c);
    assert_eq!(c.player(P1).life, 19);
    assert_eq!(c.player(P0).life, 20);
}

/// Numbing Dose can enchant an artifact (and an untapped permanent).
#[test]
fn numbing_dose_enchants_artifacts_and_creatures_only() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, FOREST])
        .hand(P0, &[NUMBING_DOSE])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &NUMBING_DOSE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &NUMBING_DOSE,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Phyrexian Ingester: "Imprint — When this creature enters, you may exile
/// target nontoken creature. This creature gets +X/+Y, where X is the exiled
/// creature card's power and Y is its toughness." The card's: a counter the
/// permanent had isn't counted.
#[test]
fn phyrexian_ingester_gets_the_exiled_creatures_size() {
    let s = Scenario::new()
        .hand(P0, &[PHYREXIAN_INGESTER])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_INGESTER,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Object(giant)]);
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    let ingester = yes.find_on_battlefield(P0, &PHYREXIAN_INGESTER).unwrap();
    assert!(yes.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(
        (yes.power(ingester), yes.toughness(ingester)),
        (Some(6), Some(6))
    );
    let no = option(&c, P0, 0);
    let ingester = no.find_on_battlefield(P0, &PHYREXIAN_INGESTER).unwrap();
    assert_eq!(no.power(ingester), Some(3));
    assert!(no.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Phyrexian Metamorph: "You may have this creature enter as a copy of any
/// artifact or creature on the battlefield, except it's an artifact in
/// addition to its other types." Copying a noncreature artifact makes it
/// no creature (ruling); declining leaves a 0/0 that dies.
#[test]
fn phyrexian_metamorph_copies_artifacts_and_creatures() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PHYREXIAN_METAMORPH])
            .battlefield(P1, &[HILL_GIANT, SOL_RING])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_METAMORPH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(c.pending, Some(Decision::EnterAsCopy { .. })));
    let as_giant = choose(&c, P0, vec![giant]);
    let copy = as_giant.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let ch = as_giant.characteristics(copy).unwrap();
    assert!(ch.has_type(CardType::Artifact) && ch.has_type(CardType::Creature));
    assert_eq!(as_giant.power(copy), Some(3));
    let as_ring = choose(&c, P0, vec![ring]);
    let copy = as_ring.find_on_battlefield(P0, &SOL_RING).unwrap();
    let ch = as_ring.characteristics(copy).unwrap();
    assert!(ch.has_type(CardType::Artifact) && !ch.has_type(CardType::Creature));
    let nothing = act(&choose(&c, P0, vec![]), GameAction::pass(P0));
    assert!(
        nothing
            .find_on_battlefield(P0, &PHYREXIAN_METAMORPH)
            .is_none()
    );
}

/// Psychic Barrier: "Counter target creature spell. Its controller loses 1
/// life."
#[test]
fn psychic_barrier_counters_a_creature_spell_and_drains() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .hand(P0, &[PSYCHIC_BARRIER])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let c = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&c, 0);
    let c = act(&c, GameAction::pass(P1));
    let done = settle(&cast(
        &c,
        P0,
        &PSYCHIC_BARRIER,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(done.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(done.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(done.player(P1).life, 19);
    // Not a creature spell.
    let c = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let spell = spell_at(&c, 0);
    let c = act(&c, GameAction::pass(P1));
    assert!(
        try_cast(
            &c,
            P0,
            &PSYCHIC_BARRIER,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Psychic Surgery: "Whenever an opponent shuffles their library, you may look
/// at the top two cards of that library. You may exile one of those cards.
/// Then put the rest on top of that library in any order."
#[test]
fn psychic_surgery_exiles_one_of_the_top_two_after_a_shuffle() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PSYCHIC_SURGERY])
        .hand(P1, &[RAMPANT_GROWTH])
        .library(P1, &[FOREST, SOL_RING, HILL_GIANT, ISLAND, GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let c = resolve_top(&cast(&s, P1, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let forest = find_in_library(&c, P1, &FOREST).unwrap();
    let c = choose(&c, P1, vec![forest]);
    // The shuffle triggered Psychic Surgery.
    let c = if c.pending.is_some() {
        c
    } else {
        resolve_top(&c)
    };
    let yes = option(&c, P0, 1);
    let (candidates, top_two) = match yes.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => (
            candidates,
            yes.player(P1)
                .library
                .iter()
                .take(2)
                .copied()
                .collect::<Vec<_>>(),
        ),
        other => panic!("expected a choice of the top two, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2);
    let mut a = candidates.clone();
    a.sort();
    let mut b = top_two.clone();
    b.sort();
    assert_eq!(a, b, "the top two cards of that library");
    // Rule 701.20e: P0 looks at both cards; P1 doesn't see them.
    for card in &candidates {
        assert!(yes.visible_to(*card, P0), "P0 looked at it");
        assert!(!yes.visible_to(*card, P1), "P1 may not see it");
    }
    let pick = candidates[0];
    let done = settle(&choose(&yes, P0, vec![pick]));
    assert_eq!(
        done.exile.len(),
        1,
        "the card moved (new object, rule 400.7)"
    );
    assert_eq!(done.player(P1).library.len(), 3);
    // Exiling none: the two cards go back on top in an order P0 chooses.
    let none = choose(&yes, P0, vec![]);
    let cards = match none.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => cards,
        other => panic!("expected a reorder prompt, got {other:?}"),
    };
    assert_eq!(cards.len(), 2);
    let mut flipped = cards.clone();
    flipped.reverse();
    let reordered = settle(&choose(&none, P0, flipped.clone()));
    assert!(reordered.pending.is_none());
    assert_eq!(reordered.player(P1).library.len(), 4);
    assert_eq!(reordered.exile.len(), 0);
    // Declining does nothing.
    let no = option(&c, P0, 0);
    assert!(no.pending.is_none());
    assert_eq!(no.player(P1).library.len(), 4);
}

/// Spined Thopter: a 2/1 flying artifact creature, castable with {U} or 2 life.
#[test]
fn spined_thopter_flies_and_costs_life() {
    let s = Scenario::new()
        .hand(P0, &[SPINED_THOPTER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(&s, P0, &SPINED_THOPTER, vec![], life_payment(1)));
    assert_eq!(c.player(P0).life, 18);
    let id = c.find_on_battlefield(P0, &SPINED_THOPTER).unwrap();
    assert!(c.has_keyword(id, Keyword::Flying));
    assert!(c.characteristics(id).unwrap().has_type(CardType::Artifact));
}

/// Spire Monitor: flash and flying.
#[test]
fn spire_monitor_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SPIRE_MONITOR])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let c = resolve_top(&cast(&s, P0, &SPIRE_MONITOR, vec![], Payment::from_pool()));
    let id = c.find_on_battlefield(P0, &SPIRE_MONITOR).unwrap();
    assert!(c.has_keyword(id, Keyword::Flying));
}

/// Tezzeret's Gambit: "Draw two cards, then proliferate."
#[test]
fn tezzerets_gambit_draws_then_proliferates() {
    let mut s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .hand(P0, &[TEZZERETS_GAMBIT])
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    s.player_mut(P1).set_poison(1);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &TEZZERETS_GAMBIT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).hand.len(), 2);
    let c = choose_targets(&c, P0, vec![Target::Object(angel), Target::Player(P1)]);
    assert_eq!(
        c.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
    assert_eq!(c.player(P1).poison(), 2);
}

/// Vapor Snag: "Return target creature to its owner's hand. Its controller
/// loses 1 life." The controller, not the owner, loses it.
#[test]
fn vapor_snag_bounces_and_drains_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[VAPOR_SNAG])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &VAPOR_SNAG,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(c.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(c.player(P1).life, 19);
    assert_eq!(c.player(P0).life, 20);
}

/// Viral Drake: "Flying, infect. {3}{U}: Proliferate."
#[test]
fn viral_drake_proliferates() {
    let mut s = Scenario::new()
        .battlefield(P0, &[VIRAL_DRAKE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    s.player_mut(P1).set_poison(1);
    let drake = s.find_on_battlefield(P0, &VIRAL_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying) && s.has_keyword(drake, Keyword::Infect));
    let i = ability_index(&s, drake, "Proliferate");
    let c = resolve_top(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    assert_eq!(c.player(P1).poison(), 2);
}

/// Wing Splicer: "create a 3/3 colorless Phyrexian Golem artifact creature
/// token. Golem creatures you control have flying."
#[test]
fn wing_splicer_gives_golems_flying() {
    let s = Scenario::new()
        .hand(P0, &[WING_SPLICER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &WING_SPLICER,
        vec![],
        Payment::from_pool(),
    )));
    let golem = c
        .battlefield
        .iter()
        .copied()
        .find(|id| c.object(*id).unwrap().card.is_token)
        .expect("a Golem");
    assert!(c.has_keyword(golem, Keyword::Flying));
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!c.has_keyword(bears, Keyword::Flying));
}

/// Xenograft: "As this enchantment enters, choose a creature type. Each
/// creature you control is the chosen type in addition to its other types."
/// Creature cards in hand and the opponent's creatures aren't affected.
#[test]
fn xenograft_adds_the_chosen_type_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[XENOGRAFT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let c = resolve_top(&cast(&s, P0, &XENOGRAFT, vec![], Payment::from_pool()));
    let c = name(&c, P0, "Pirate");
    assert!(c.characteristics(bears).unwrap().has_subtype("Pirate"));
    assert!(c.characteristics(bears).unwrap().has_subtype("Bear"));
    assert!(!c.characteristics(giant).unwrap().has_subtype("Pirate"));
    assert!(!c.characteristics(lions).unwrap().has_subtype("Pirate"));
}

/// Phyrexian Ingester, its ability triggering twice (Panharmonicon): X and Y
/// are the sums over both exiled cards (607.3).
#[test]
fn phyrexian_ingester_adds_up_two_exiled_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PANHARMONICON])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[PHYREXIAN_INGESTER])
        .build();
    let targets = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
    let mut s = play(&s, P0, &PHYREXIAN_INGESTER, vec![]);
    for t in targets {
        s = choose_targets(&s, P0, vec![Target::Object(t)]);
    }
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(_) => option(&s, P0, 1),
            None => resolve_top(&s),
        };
    }
    assert_eq!(pt(&s, bf(&s, P0, &PHYREXIAN_INGESTER)), (8, 8));
}
