//! Behaviour tests for the white cards of Secret Lair Drop (SLD): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Its upkeep roll, from the graveyard: a 1 returns it, nothing else does.
#[test]
fn arden_angel_returns_on_a_one() {
    let mut returned = 0;
    for seed in 0..40 {
        let s = at_upkeep_of(Scenario::new().seed(seed).graveyard(P0, &[ARDEN_ANGEL]), P0);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        let back = s.find_on_battlefield(P0, &ARDEN_ANGEL).is_some();
        assert_eq!(back, s.find_in_graveyard(P0, &ARDEN_ANGEL).is_none());
        returned += usize::from(back);
    }
    assert!((3..20).contains(&returned), "{returned} of 40");
}

/// Rule 603.4: nothing triggers on the battlefield, nor on the opponent's
/// upkeep.
#[test]
fn arden_angel_rolls_only_from_the_graveyard_on_your_upkeep() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[ARDEN_ANGEL]), P0);
    assert!(s.stack.is_empty());
    let s = at_upkeep_of(Scenario::new().graveyard(P0, &[ARDEN_ANGEL]), P1);
    assert!(s.stack.is_empty());
}

/// Both a 0/7 and a bear hit for their toughness, raised by the cards in
/// hand as the ability resolves.
#[test]
fn baldin_century_herdmaster_makes_toughness_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[BALDIN_CENTURY_HERDMASTER, GRIZZLY_BEARS])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let (baldin, bears) = (
        bf(&s, P0, &BALDIN_CENTURY_HERDMASTER),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = attack(&s, P0, &[baldin, bears], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(baldin), Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, baldin), (0, 10));
    assert_eq!(pt(&s, bears), (2, 5));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 5);
}

/// "Up to" one hundred: no targets is fine. "During your turn": on the
/// opponent's, creatures deal damage equal to their power again.
#[test]
fn baldin_century_herdmaster_counts_only_during_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BALDIN_CENTURY_HERDMASTER])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &BALDIN_CENTURY_HERDMASTER)], P1);
    let s = choose_targets(&s, P0, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 13);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BALDIN_CENTURY_HERDMASTER])
        .battlefield(P1, &[ORNITHOPTER])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &ORNITHOPTER)], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
}

/// Vikya, Scorching Stalwart: training, attacking with a stronger creature.
#[test]
fn vikya_trains_beside_a_stronger_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VIKYA_SCORCHING_STALWART, HILL_GIANT])
        .build();
    let vikya = bf(&s, P0, &VIKYA_SCORCHING_STALWART);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(
        pt(&resolve_stack(&attack(&s, P0, &[vikya, giant], P1)), vikya),
        (3, 5)
    );
    assert!(attack(&s, P0, &[vikya], P1).stack.is_empty());
}

/// Vikya: {4}{R}, {Q}, discard a card: damage equal to her power to any
/// target, and a card if excess damage was dealt to a creature.
#[test]
fn vikya_deals_her_power_and_draws_for_excess_to_a_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[VIKYA_SCORCHING_STALWART])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 5)
        .build();
    let vikya = bf(&s, P0, &VIKYA_SCORCHING_STALWART);
    let i = ability_index(&s, vikya, "excess damage");
    let discarding = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..Payment::from_pool()
    };
    let run = |target: Target| {
        resolve_top(&activate(&s, P0, vikya, i, vec![target], discarding.clone()).unwrap())
    };
    let hit = run(Target::Player(P1));
    assert_eq!(hit.player(P1).life, 18);
    assert!(hit.player(P0).hand.is_empty(), "discarded, none drawn");
    assert!(!hit.object(vikya).unwrap().tapped);
    // Exactly lethal: no excess.
    let bears = run(Target::Object(bf(&s, P1, &GRIZZLY_BEARS)));
    assert!(bears.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(bears.player(P0).hand.is_empty());
    let elves = run(Target::Object(bf(&s, P1, &LLANOWAR_ELVES)));
    assert_eq!(elves.player(P0).hand.len(), 1);
}

/// Vikya: excess damage to a planeswalker isn't "dealt to a creature".
#[test]
fn vikya_doesnt_draw_for_excess_to_a_planeswalker() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[VIKYA_SCORCHING_STALWART])
        .attached(P0, &HOLY_STRENGTH, P0, &VIKYA_SCORCHING_STALWART)
        .attached(P0, &HOLY_STRENGTH, P0, &VIKYA_SCORCHING_STALWART)
        .battlefield(P1, &[JACE_BELEREN])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 5)
        .build();
    let jace = bf(&s, P1, &JACE_BELEREN);
    let vikya = bf(&s, P0, &VIKYA_SCORCHING_STALWART);
    let i = ability_index(&s, vikya, "excess damage");
    let discarding = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..Payment::from_pool()
    };
    let s =
        resolve_top(&activate(&s, P0, vikya, i, vec![Target::Object(jace)], discarding).unwrap());
    assert!(s.find_in_graveyard(P1, &JACE_BELEREN).is_some());
    assert!(s.player(P0).hand.is_empty());
}

/// Vikya: {Q} needs her tapped, and there must be a card to discard.
#[test]
fn vikya_must_be_tapped_and_a_card_discarded() {
    let untapped = Scenario::new()
        .battlefield(P0, &[VIKYA_SCORCHING_STALWART])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let empty_handed = Scenario::new()
        .battlefield_tapped(P0, &[VIKYA_SCORCHING_STALWART])
        .mana(P0, ManaType::Red, 5)
        .build();
    for s in [untapped, empty_handed] {
        assert!(
            use_ability(
                &s,
                P0,
                &VIKYA_SCORCHING_STALWART,
                "excess damage",
                vec![Target::Player(P1)]
            )
            .is_err()
        );
    }
}

/// Rashel, Fist of Torm: each Aura you control has exalted, whatever it's
/// attached to; an opponent's doesn't.
#[test]
fn rashel_gives_your_auras_exalted() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RASHEL_FIST_OF_TORM, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &HOLY_STRENGTH, P0, &RASHEL_FIST_OF_TORM)
        .attached(P0, &PACIFISM, P1, &HILL_GIANT)
        .attached(P1, &UNHOLY_STRENGTH, P1, &HILL_GIANT)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let rashel = bf(&s, P0, &RASHEL_FIST_OF_TORM);
    let alone = attack(&s, P0, &[bears], P1);
    assert_eq!(alone.stack.len(), 2, "one for each Aura of theirs");
    assert_eq!(pt(&resolve_stack(&alone), bears), (4, 4));
    assert!(attack(&s, P0, &[bears, rashel], P1).stack.is_empty());
}

/// Lucy MacLean: you may have the player other than a token's controller
/// create a copy of it, drawing if that's an opponent; once each turn.
#[test]
fn lucy_maclean_shares_your_token_and_draws() {
    let named = |s: &GameState, p, n: &str| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == n)
            .count()
    };
    let s = Scenario::new()
        .battlefield(P0, &[LUCY_MACLEAN_POSITIVELY_ARMED])
        .hand(P0, &[DRAGON_FODDER, DRAGON_FODDER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 4)
        .build();
    // Two Goblins: it triggers for each.
    let s = play(&s, P0, &DRAGON_FODDER, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P0)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "its controller isn't a legal target"
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(named(&s, P1, "Goblin Token"), 1);
    assert_eq!(s.player(P0).hand.len(), 2, "the other spell and a card");
    // Done this turn: the second does nothing, and no later token triggers it.
    let s = resolve_stack(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(named(&s, P1, "Goblin Token"), 1);
    let s = play(&s, P0, &DRAGON_FODDER, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(named(&s, P0, "Goblin Token"), 4);
}

/// Lucy MacLean: for an opponent's token you're the only target, and you
/// draw nothing; declining leaves the turn's one use.
#[test]
fn lucy_maclean_copies_an_opponents_token_without_drawing() {
    let named = |s: &GameState, p, n: &str| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == n)
            .count()
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LUCY_MACLEAN_POSITIVELY_ARMED])
        .hand(P1, &[DRAGON_FODDER])
        .unknown_library(P0, 5)
        .mana(P1, ManaType::Red, 2)
        .build();
    let mut s = play(&s, P1, &DRAGON_FODDER, vec![]);
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    }
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(named(&s, P0, "Goblin Token"), 0);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(named(&s, P0, "Goblin Token"), 1);
    assert!(s.player(P0).hand.is_empty());
}

/// Paul Atreides: {T} grows your other creatures, only with 4 or more power.
#[test]
fn paul_atreides_needs_four_power_to_grow_the_others() {
    let build = |counters| {
        Scenario::new()
            .battlefield(P0, &[PAUL_ATREIDES_DUCAL_HEIR, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(
                P0,
                &PAUL_ATREIDES_DUCAL_HEIR,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .build()
    };
    let weak = build(2);
    assert!(
        use_ability(
            &weak,
            P0,
            &PAUL_ATREIDES_DUCAL_HEIR,
            "each other creature",
            vec![]
        )
        .is_err()
    );
    let s = build(3);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &PAUL_ATREIDES_DUCAL_HEIR,
            "each other creature",
            vec![],
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bf(&s, P0, &PAUL_ATREIDES_DUCAL_HEIR)), (4, 5));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

/// Paul Atreides: training and vigilance.
#[test]
fn paul_atreides_trains_untapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PAUL_ATREIDES_DUCAL_HEIR, GRIZZLY_BEARS])
        .build();
    let paul = bf(&s, P0, &PAUL_ATREIDES_DUCAL_HEIR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&attack(&s, P0, &[paul, bears], P1));
    assert_eq!(pt(&s, paul), (2, 3));
    assert!(!s.object(paul).unwrap().tapped);
}

/// Greymond: "As Greymond enters, choose two abilities from among first
/// strike, vigilance, and lifelink. Humans you control have each of the
/// chosen abilities. As long as you control four or more Humans, Humans you
/// control get +2/+2."
#[test]
fn greymond_gives_humans_the_two_abilities_chosen() {
    use Keyword::{FirstStrike, Lifelink, Vigilance};
    let enter = |humans: usize| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[GREYMOND_AVACYNS_STALWART])
            .battlefield(P0, &vec![ELITE_VANGUARD; humans])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[ELITE_VANGUARD])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GREYMOND_AVACYNS_STALWART,
            vec![],
            Payment::default(),
        ));
        assert_prompt_from_catalog("Greymond's abilities", &s);
        option(&s, P0, 2)
    };
    let has = |s: &GameState, p, card: &OracleId| {
        let id = bf(s, p, card);
        [FirstStrike, Vigilance, Lifelink].map(|k| s.has_keyword(id, k))
    };
    let s = enter(2);
    assert_eq!(has(&s, P0, &GREYMOND_AVACYNS_STALWART), [false, true, true]);
    assert_eq!(has(&s, P0, &ELITE_VANGUARD), [false, true, true]);
    assert_eq!(has(&s, P0, &GRIZZLY_BEARS), [false; 3]);
    assert_eq!(has(&s, P1, &ELITE_VANGUARD), [false; 3]);
    assert_eq!(pt(&s, bf(&s, P0, &GREYMOND_AVACYNS_STALWART)), (3, 4));
    let s = enter(3);
    assert_eq!(pt(&s, bf(&s, P0, &GREYMOND_AVACYNS_STALWART)), (5, 6));
    assert_eq!(pt(&s, bf(&s, P0, &ELITE_VANGUARD)), (4, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &ELITE_VANGUARD)), (2, 1));
}
