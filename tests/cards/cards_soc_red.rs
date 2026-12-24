//! Behaviour tests for the red Secrets of Strixhaven Commander (SOC) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    // Rule 111.4: a token given no name is called its subtypes and "Token".
    let token = format!("{name} Token");
    s.permanents()
        .filter(|o| {
            o.controller == p && o.card.is_token && (o.card.name == name || o.card.name == token)
        })
        .map(|o| o.id)
        .collect()
}

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::default()
    }
}

/// From P1's end step to P0's first main phase, its triggers on the stack.
fn to_first_main(scenario: Scenario) -> GameState {
    let s = scenario
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P1, 10)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    })
}

#[test]
fn advanced_reconstruction_exiles_a_card_to_play_this_turn() {
    // The milled card is the only one in the graveyard: it's exiled, and it
    // may be played this turn, paying its cost.
    let s = to_first_main(
        Scenario::new()
            .battlefield(P0, &[ADVANCED_RECONSTRUCTION, MOUNTAIN])
            .library(P0, &[FOREST, SHOCK, SHOCK]),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let shock = exiled(&s, &SHOCK);
    assert!(s.player(P0).graveyard.is_empty());
    let mountain = bf(&s, P0, &MOUNTAIN);
    assert!(
        cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).is_err(),
        "not for free"
    );
    let cast = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    assert_eq!(resolve_top(&cast).player(P1).life, 18);

    // Not on a later turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    let shock = exiled(&s, &SHOCK);
    assert!(
        cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain])
        )
        .is_err()
    );
}

#[test]
fn advanced_reconstruction_plays_an_exiled_land() {
    // "Play": a land too, with the turn's land play.
    let s = to_first_main(
        Scenario::new()
            .battlefield(P0, &[ADVANCED_RECONSTRUCTION])
            .library(P0, &[SHOCK, FOREST, SHOCK]),
    );
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    bf(&s, P0, &FOREST);
}

#[test]
fn advanced_reconstruction_chooses_among_the_whole_graveyard_at_random() {
    // The card exiled needn't be the one milled; nobody chooses.
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..20 {
        let s = to_first_main(
            Scenario::new()
                .seed(seed)
                .battlefield(P0, &[ADVANCED_RECONSTRUCTION])
                .graveyard(P0, &[BEAR_CUB])
                .library(P0, &[FOREST, SHOCK, FOREST]),
        );
        let s = resolve_top(&s);
        assert!(s.pending.is_none());
        assert_eq!(s.exile.len(), 1);
        assert_eq!(s.player(P0).graveyard.len(), 1);
        seen.insert(s.object(s.exile[0]).unwrap().card.name.clone());
    }
    assert_eq!(seen.len(), 2, "{seen:?}");
}

#[test]
fn advanced_reconstruction_levels() {
    // Level 2: two cards leaving the graveyard together trigger it once.
    let s = Scenario::new()
        .battlefield(P0, &[ADVANCED_RECONSTRUCTION])
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[PULL_FROM_THE_GRAVE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &ADVANCED_RECONSTRUCTION, "Level 2", vec![]).unwrap());
    let cards = s.player(P0).graveyard.clone();
    let targets = cards.iter().map(|c| Target::Object(*c)).collect();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22, "Pull from the Grave's own 2 life");

    // Level 3: {2} less from anywhere but the hand. Think Twice's flashback
    // {2}{U} is {U}; from hand it's still {1}{U}.
    let build = |level| {
        Scenario::new()
            .battlefield(P0, &[ADVANCED_RECONSTRUCTION])
            .class_level(P0, &ADVANCED_RECONSTRUCTION, level)
            .graveyard(P0, &[THINK_TWICE])
            .hand(P0, &[THINK_TWICE])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let from_graveyard = |s: &GameState| {
        let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
        cast_from(s, P0, card, vec![], flashback())
    };
    assert!(from_graveyard(&build(2)).is_err());
    let s = build(3);
    assert!(try_cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()).is_err());
    let s = from_graveyard(&s).unwrap();
    // The card left the graveyard as it was cast: level 2 triggers.
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
}

#[test]
fn furygale_flocking() {
    // Two instants and a sorcery in the graveyard (the creature card
    // doesn't count): {5}{R}{R}.
    let build = |mana| {
        Scenario::new()
            .graveyard(P0, &[SHOCK, SHOCK, LAVA_AXE, BEAR_CUB])
            .hand(P0, &[FURYGALE_FLOCKING])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    assert!(
        try_cast(
            &build(6),
            P0,
            &FURYGALE_FLOCKING,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = play(&build(7), P0, &FURYGALE_FLOCKING, vec![]);
    let tokens = tokens_named(&s, P0, "Elemental");
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        assert_eq!(pt(&s, *t), (3, 3));
        assert!(s.has_keyword(*t, Keyword::Flying));
        assert!(s.has_keyword(*t, Keyword::Haste));
    }
    // Both must attack the opponent.
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &tokens[..1], P1).is_err());
    let s = attack(&s, P0, &tokens, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 14);

    // "This turn", "until end of turn": on P0's next turn they needn't.
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(!s.has_keyword(tokens[0], Keyword::Haste));
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
}

#[test]
fn furygale_flocking_attacks_only_if_able_and_the_player() {
    // A cost to attack the player leaves them free not to.
    let s = Scenario::new()
        .battlefield(P1, &[PROPAGANDA])
        .hand(P0, &[FURYGALE_FLOCKING])
        .mana(P0, ManaType::Red, 10)
        .build();
    let s = to_declare_attackers(&play(&s, P0, &FURYGALE_FLOCKING, vec![]));
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());

    // Attacking the player's planeswalker doesn't do.
    let s = Scenario::new()
        .battlefield(P1, &[QUINTORIUS_HISTORY_CHASER])
        .hand(P0, &[FURYGALE_FLOCKING])
        .mana(P0, ManaType::Red, 10)
        .build();
    let s = to_declare_attackers(&play(&s, P0, &FURYGALE_FLOCKING, vec![]));
    let walker = bf(&s, P1, &QUINTORIUS_HISTORY_CHASER);
    let at = |target: AttackTarget| {
        let attackers = tokens_named(&s, P0, "Elemental")
            .into_iter()
            .map(|attacker| AttackDeclaration { attacker, target })
            .collect();
        apply(
            &s,
            GameAction::declare_attackers(P0, attackers).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at(AttackTarget::Planeswalker(walker)).is_err());
    assert!(at(AttackTarget::Player(P1)).is_ok());
}

#[test]
fn naktamun_lorespinner() {
    let at_upkeep = |mine, theirs| {
        at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE])
                .unknown_hand(P0, mine)
                .unknown_hand(P1, theirs),
            P0,
        )
    };
    let card = &NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE;
    // Two cards each: it doesn't trigger.
    assert!(at_upkeep(2, 2).stack.is_empty());
    // Either player with one card is enough, and only the upkeep matters.
    for (mine, theirs) in [(1, 5), (5, 1), (0, 0)] {
        let s = at_upkeep(mine, theirs);
        assert_eq!(s.stack.len(), 1, "{mine} {theirs}");
        let s = resolve_top(&s);
        assert!(is_prepared(&s, bf(&s, P0, card)));
    }
    // Not at the opponent's upkeep.
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE])
            .unknown_hand(P0, 1),
        P1,
    );
    assert!(s.stack.is_empty());

    // Checked again as it resolves: no player has one or fewer by then.
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[THINK_TWICE])
            .graveyard(P0, &[THINK_TWICE])
            .unknown_hand(P1, 3),
        P0,
    );
    assert_eq!(s.stack.len(), 1);
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = cast_from(
        &s,
        P0,
        think,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::tap(&islands[..3])
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = resolve_top(&s);
    assert!(!is_prepared(&s, bf(&s, P0, card)));
}

#[test]
fn naktamun_lorespinner_wheel_of_fortune() {
    let s = Scenario::new()
        .battlefield(P0, &[NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE])
        .prepared(P0, &NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE)
        .hand(P0, &[FOREST, SHOCK])
        .hand(P1, &[ISLAND])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Red, 3)
        .build();
    let jackal = bf(&s, P0, &NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE);
    let s = cast_prepared(&s, P0, jackal, vec![], Payment::from_pool()).unwrap();
    assert!(!is_prepared(&s, jackal), "casting it unprepares it");
    let s = resolve_top(&s);
    for (p, discarded) in [(P0, 2), (P1, 1)] {
        assert_eq!(s.player(p).graveyard.len(), discarded);
        assert_eq!(s.player(p).hand.len(), 7);
    }
}

#[test]
fn prismari_pianist() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMARI_PIANIST])
        .hand(P0, &[SHOCK, LAVA_AXE, BLAZE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let count = |s: &GameState| tokens_named(s, P0, "Elemental").len();
    // Mana value 1: one token, before the spell resolves.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(count(&s), 1);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(pt(&s, tokens_named(&s, P0, "Elemental")[0]), (1, 1));
    let s = resolve_top(&s);
    // Mana value 5: three.
    let s = cast(
        &s,
        P0,
        &LAVA_AXE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(count(&s), 4);

    // {X}{R}: the X chosen counts: X = 4 is 5, X = 3 is 4.
    for (x, tokens) in [(3, 1), (4, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[PRISMARI_PIANIST])
            .hand(P0, &[BLAZE])
            .mana(P0, ManaType::Red, x + 1)
            .build();
        let s = cast_x(
            &s,
            P0,
            &BLAZE,
            vec![Target::Player(P1)],
            x,
            Payment::from_pool(),
        );
        assert_eq!(count(&resolve_stack(&s)), tokens, "X = {x}");
    }

    // A creature spell doesn't trigger it, nor an opponent's spell.
    let s = Scenario::new()
        .battlefield(P0, &[PRISMARI_PIANIST])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
}

#[test]
fn prismari_pianist_counts_a_countered_spell_as_it_was() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMARI_PIANIST])
        .hand(P0, &[BLAZE])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 5)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        4,
        Payment::from_pool(),
    );
    let blaze = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(blaze)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(tokens_named(&s, P0, "Elemental").len(), 3);
}

#[test]
fn relic_retriever() {
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_RETRIEVER])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[RAISE_DEAD])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // Nothing left: no Treasure.
    let none = through_end_step(&s);
    assert!(tokens_named(&none, P0, "Treasure").is_empty());
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = through_end_step(&play(&s, P0, &RAISE_DEAD, vec![Target::Object(bear)]));
    assert_eq!(tokens_named(&s, P0, "Treasure").len(), 1);
    // The next end step looks at that turn only.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = through_end_step(&s);
    assert_eq!(tokens_named(&s, P0, "Treasure").len(), 1);

    // Each end step: an opponent's turn too; an opponent's graveyard isn't
    // yours.
    let crypt = |owner: PlayerId| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[RELIC_RETRIEVER])
            .battlefield(P1, &[TORMODS_CRYPT])
            .graveyard(owner, &[BEAR_CUB])
            .build();
        let s = use_ability(
            &s,
            P1,
            &TORMODS_CRYPT,
            "graveyard",
            vec![Target::Player(owner)],
        )
        .unwrap();
        through_end_step(&resolve_top(&s))
    };
    assert_eq!(tokens_named(&crypt(P0), P0, "Treasure").len(), 1);
    assert!(tokens_named(&crypt(P1), P0, "Treasure").is_empty());
}

#[test]
fn renegade_bull_grows_with_each_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_BULL])
        .hand(P0, &[BLAZE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bull = bf(&s, P0, &RENEGADE_BULL);
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20, "before the spell resolves");
    assert_eq!(pt(&s, bull), (4, 5));
}

#[test]
fn renegade_bull_casts_a_copy_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_BULL])
        .graveyard(P0, &[LAVA_AXE, BLAZE, BEAR_CUB])
        .graveyard(P1, &[SHOCK])
        .step(Step::DeclareAttackers)
        .build();
    let bull = bf(&s, P0, &RENEGADE_BULL);
    let s = attack(&s, P0, &[bull], P1);
    // Only an instant or sorcery card in your graveyard.
    let in_graveyard = |p, card: &OracleId| Target::Object(s.find_in_graveyard(p, card).unwrap());
    for bad in [in_graveyard(P0, &BEAR_CUB), in_graveyard(P1, &SHOCK)] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    // "Up to one".
    let none = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.pending.is_none());
    assert!(none.exile.is_empty());

    let s1 = resolve_top(&choose_targets(&s, P0, vec![in_graveyard(P0, &LAVA_AXE)]));
    let copy = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, free: true },
            ..
        }) => *copy,
        other => panic!("{other:?}"),
    };
    // Declined: the card stays exiled, the copy is gone.
    let declined = option(&s1, P0, 0);
    exiled(&declined, &LAVA_AXE);
    assert_eq!(declined.exile.len(), 1);
    // Cast: 5 damage, and the Bull gets +5/+0 (it's cast).
    let s1 = cast_from(&s1, P0, copy(&s1), vec![Target::Player(P1)], free()).unwrap();
    let s1 = resolve_stack(&s1);
    assert_eq!(s1.player(P1).life, 15);
    assert_eq!(s1.power(bull), Some(5));
    assert_eq!(s1.exile.len(), 1, "the card stays exiled");

    // A copy with {X}: X is 0.
    let s2 = resolve_top(&choose_targets(&s, P0, vec![in_graveyard(P0, &BLAZE)]));
    let id = copy(&s2);
    let with_x = |x| {
        apply(
            &s2,
            GameAction::cast(P0, id)
                .targets(vec![Target::Player(P1)])
                .x(x)
                .payment(free())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(1).is_err());
    assert_eq!(resolve_stack(&with_x(0).unwrap()).player(P1).life, 20);
}

/// Spirit of Resilience with these cards in its controller's graveyard,
/// `spell` cast on `targets` among them and resolved, its trigger on the
/// stack.
fn spirit_after(
    graveyard: &[OracleId],
    spell: &OracleId,
    target: Option<&OracleId>,
) -> (GameState, ObjectId) {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SPIRIT_OF_RESILIENCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, std::slice::from_ref(spell))
        .graveyard(P0, graveyard)
        .build();
    let spirit = bf(&s, P0, &SPIRIT_OF_RESILIENCE);
    let target = target.map(|t| Target::Object(s.find_in_graveyard(P0, t).unwrap()));
    let targets = target.into_iter().collect();
    let s = resolve_top(&cast(&s, P0, spell, targets, Payment::from_pool()));
    (s, spirit)
}

/// Spirit of Resilience: "whenever one or more cards leave your graveyard,
/// put a +1/+1 counter on this creature, then you may have this creature
/// become a copy of an artifact or creature card from among those cards
/// until end of turn", though the card is in a hand by then.
#[test]
fn spirit_of_resilience_becomes_a_card_that_left() {
    let (s, spirit) = spirit_after(&[HILL_GIANT, SOL_RING], &RAISE_DEAD, Some(&HILL_GIANT));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, spirit), (3, 3), "the counter first");
    let declined = option(&s, P0, 0);
    assert_eq!(face_name(&declined, spirit), "Spirit of Resilience");
    let s = option(&s, P0, 1);
    assert_eq!(face_name(&s, spirit), "Hill Giant");
    assert_eq!(pt(&s, spirit), (4, 4));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(face_name(&s, spirit), "Hill Giant");
    let s = Scenario::new()
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(face_name(&s, spirit), "Spirit of Resilience");
    assert_eq!(pt(&s, spirit), (3, 3));
}

/// Spirit of Resilience copies what's printed on the card: Clone, not the
/// Serra Angel it entered as.
#[test]
fn spirit_of_resilience_copies_the_card_not_the_permanent() {
    let (s, spirit) = spirit_after(&[CLONE], &REANIMATE, Some(&CLONE));
    let s = choose(&s, P0, vec![bf(&s, P1, &SERRA_ANGEL)]);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Serra Angel")
            .count(),
        2
    );
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(face_name(&s, spirit), "Clone");
    assert_eq!(pt(&s, spirit), (1, 1));
}

/// Spirit of Resilience: once for several cards leaving together; one of the
/// artifact or creature cards among them, though they're hidden in the
/// library by then.
#[test]
fn spirit_of_resilience_chooses_among_shuffled_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SPIRIT_OF_RESILIENCE, ELIXIR_OF_IMMORTALITY])
        .graveyard(P0, &[HILL_GIANT, SHOCK, SOL_RING, FOREST])
        .build();
    let spirit = bf(&s, P0, &SPIRIT_OF_RESILIENCE);
    let [giant, ring] = [&HILL_GIANT, &SOL_RING].map(|id| s.find_in_graveyard(P0, id).unwrap());
    let elixir = bf(&s, P0, &ELIXIR_OF_IMMORTALITY);
    let i = ability_index(&s, elixir, "gain 5 life");
    let s = resolve_top(&activate(&s, P0, elixir, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(*candidates, vec![giant, ring]);
    let s = choose(&s, P0, vec![ring]);
    let copy = s.characteristics(spirit).unwrap();
    assert_eq!(copy.name, "Sol Ring");
    assert!(!copy.is_creature());
}

/// Spirit of Resilience: with no artifact or creature card among them, only
/// the counter.
#[test]
fn spirit_of_resilience_only_grows_for_other_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SPIRIT_OF_RESILIENCE])
        .graveyard(P0, &[THINK_TWICE])
        .unknown_library(P0, 3)
        .build();
    let spirit = bf(&s, P0, &SPIRIT_OF_RESILIENCE);
    let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = cast_from(&s, P0, card, vec![], flashback()).unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "the spell");
    assert_eq!(pt(&s, spirit), (3, 3));
}

/// Fateful Tempest: the cards milled for past votes deal their total mana
/// value to the opponent, and the ones exiled for present votes can be played
/// until the end of your next turn.
#[test]
fn fateful_tempest_follows_the_votes() {
    let mut library = vec![HILL_GIANT, GRIZZLY_BEARS];
    library.extend([FOREST; 8]);
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FATEFUL_TEMPEST])
        .library(P0, &library)
        .unknown_library(P1, 10)
        .build();
    let s = play(&s, P0, &FATEFUL_TEMPEST, vec![]);
    assert_eq!(
        s.pending.as_ref().unwrap().player(),
        P0,
        "starting with you"
    );
    assert_eq!(queries::choice_labels(&s), ["past", "present"]);
    let vote = |mine, theirs| option(&option(&s, P0, mine), P1, theirs);

    let past = vote(0, 0);
    assert_eq!(past.player(P1).life, 14, "four and two");
    assert_eq!(past.player(P0).life, 20);
    assert!(past.exile.is_empty());
    // Milled first, then exiled.
    let split = vote(1, 0);
    assert_eq!(split.player(P1).life, 16);
    assert!(split.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let bears = split.exile[0];
    assert_eq!(split.object(bears).unwrap().card.name, "Grizzly Bears");
    let present = vote(1, 1);
    assert_eq!(present.player(P1).life, 20);
    let giant = present.exile[0];
    assert_eq!(present.exile.len(), 2);
    assert!(cast_from(&present, P0, giant, vec![], Payment::from_pool()).is_ok());
}

/// Fateful Tempest: an exiled land can still be played on your next turn, and
/// not on the one after it.
#[test]
fn fateful_tempest_lasts_until_your_next_turn_ends() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FATEFUL_TEMPEST])
        .library(P0, &[FOREST; 8])
        .unknown_library(P1, 10)
        .build();
    let s = play(&s, P0, &FATEFUL_TEMPEST, vec![]);
    let s = option(&option(&s, P0, 1), P1, 1);
    let land = s.exile[0];
    for (turn, playable) in [(3, true), (5, false)] {
        let s = advance_until(&s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        });
        let play = GameAction::play_land(P0, land).build();
        assert_eq!(apply(&s, play, &ApplyFlags::NONE).is_ok(), playable);
    }
}
