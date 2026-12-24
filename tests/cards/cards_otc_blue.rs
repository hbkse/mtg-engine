//! Behaviour tests for the blue Outlaws of Thunder Junction Commander (OTC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn blue(n: u32) -> Scenario {
    Scenario::new().mana(P0, ManaType::Blue, n)
}

/// The card offered for casting while something resolves.
fn offered(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected the cast, got {other:?}"),
    }
}

/// Arcane Heist: "You may cast target instant or sorcery card from an
/// opponent's graveyard without paying its mana cost. If that spell would be
/// put into their graveyard, exile it instead. Cipher".
#[test]
fn arcane_heist_casts_their_card_and_exiles_it() {
    let s = blue(4)
        .hand(P0, &[ARCANE_HEIST])
        .battlefield(P0, &[MEMNITE])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS, DIVINATION])
        .unknown_library(P0, 5)
        .build();
    let mine = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    for wrong in [mine, bears] {
        assert!(
            try_cast(
                &s,
                P0,
                &ARCANE_HEIST,
                vec![Target::Object(wrong)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = play(&s, P0, &ARCANE_HEIST, vec![Target::Object(bolt)]);
    let card = offered(&s);
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap();
    // Cipher, after the spell's other effects (702.99a).
    let memnite = bf(&s, P0, &MEMNITE);
    let s = choose(&s, P0, vec![memnite]);
    exiled(&s, &ARCANE_HEIST);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    exiled(&s, &LIGHTNING_BOLT);

    // The encoded creature hits: a copy of Arcane Heist, free.
    let s = resolve_top(&hit_unblocked(&s, memnite));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let divination = s.find_in_graveyard(P1, &DIVINATION).unwrap();
    let s = cast_from(&s, P0, *copy, vec![Target::Object(divination)], free()).unwrap();
    let s = resolve_top(&s);
    let card = offered(&s);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 2);
    exiled(&s, &DIVINATION);
}

/// Arcane Heist: the cast is a "may", and so is encoding; a card not cast
/// stays in the graveyard.
#[test]
fn arcane_heist_may_be_declined() {
    let s = blue(4)
        .hand(P0, &[ARCANE_HEIST])
        .battlefield(P0, &[MEMNITE])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = play(&s, P0, &ARCANE_HEIST, vec![Target::Object(bolt)]);
    let s = option(&s, P0, 0);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &ARCANE_HEIST).is_some());
    assert!(s.stack.is_empty());
}

/// Lock and Load: "Draw a card, then draw a card for each other instant and
/// sorcery spell you've cast this turn."
#[test]
fn lock_and_load_counts_the_other_spells() {
    let s = blue(10)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LOCK_AND_LOAD, LIGHTNING_BOLT, DIVINATION, MEMNITE])
        .unknown_library(P0, 10)
        .build();
    let alone = play(&s, P0, &LOCK_AND_LOAD, vec![]);
    assert_eq!(alone.player(P0).library.len(), 9, "only the one card");
    let s = play(&s, P0, &MEMNITE, vec![]);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = play(&s, P0, &DIVINATION, vec![]);
    let library = s.player(P0).library.len();
    let s = play(&s, P0, &LOCK_AND_LOAD, vec![]);
    assert_eq!(library - s.player(P0).library.len(), 3, "1 + 2");
}

/// Lock and Load: "Plot {3}{U}".
#[test]
fn lock_and_load_plotted() {
    let build = |n| {
        blue(n)
            .hand(P0, &[LOCK_AND_LOAD])
            .unknown_library(P0, 8)
            .unknown_library(P1, 8)
            .build()
    };
    let plot = |s: &GameState| {
        let c = s.find_in_hand(P0, &LOCK_AND_LOAD).unwrap();
        apply(
            s,
            GameAction::plot(P0, c)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(plot(&build(3)).is_err());
    let s = plot(&build(4)).unwrap();
    let card = exiled(&s, &LOCK_AND_LOAD);
    assert!(
        cast_from(&s, P0, card, vec![], free()).is_err(),
        "this turn"
    );
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let library = g.s.player(P0).library.len();
    let s = resolve_top(&cast_from(&g.s, P0, card, vec![], free()).unwrap());
    assert_eq!(library - s.player(P0).library.len(), 1);
}

/// P1 has cast a Divination on their turn and P0's Smirking Spelljacker,
/// cast in response, has exiled it.
fn spelljacked() -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[DIVINATION, SWORDS_TO_PLOWSHARES])
        .hand(P0, &[SMIRKING_SPELLJACKER])
        .mana(P1, ManaType::Blue, 3)
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SMIRKING_SPELLJACKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let spell = spell_at(&s, 0);
        choose_targets(&s, P0, vec![Target::Object(spell)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).library.len(), 9, "Divination didn't resolve");
    exiled(&s, &DIVINATION);
    s
}

fn to_my_attack(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let jacker = bf(&s, P0, &SMIRKING_SPELLJACKER);
    attack(&s, P0, &[jacker], P1)
}

/// Smirking Spelljacker: "When this creature enters, exile target spell an
/// opponent controls. Whenever this creature attacks, if a card is exiled
/// with it, you may cast the exiled card without paying its mana cost."
#[test]
fn smirking_spelljacker_steals_a_spell() {
    let s = resolve_top(&to_my_attack(&spelljacked()));
    let card = exiled(&s, &DIVINATION);
    let library = s.player(P0).library.len();
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(library - s.player(P0).library.len(), 2);
    assert!(s.find_in_graveyard(P1, &DIVINATION).is_some());
    // Nothing exiled with it any more: the next attack triggers nothing.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = to_my_attack(&s);
    assert!(s.stack.is_empty());
}

/// Smirking Spelljacker: not casting the card leaves it exiled for a later
/// attack.
#[test]
fn smirking_spelljacker_may_wait() {
    let s = resolve_top(&to_my_attack(&spelljacked()));
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. },
            ..
        })
    ) {
        option(&s, P0, 0)
    } else {
        panic!("offered the card: {:?}", s.pending)
    };
    exiled(&s, &DIVINATION);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = to_my_attack(&s);
    assert_eq!(s.stack.len(), 1);
}

/// Smirking Spelljacker entering with no spell of an opponent's to exile:
/// its attack doesn't trigger.
#[test]
fn smirking_spelljacker_without_a_spell() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SMIRKING_SPELLJACKER])
        .build();
    let jacker = bf(&s, P0, &SMIRKING_SPELLJACKER);
    assert!(attack(&s, P0, &[jacker], P1).stack.is_empty());
}

/// Smirking Spelljacker exiles only an opponent's spell.
#[test]
fn smirking_spelljacker_ignores_your_own_spell() {
    let s = blue(5)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[SMIRKING_SPELLJACKER, LIGHTNING_BOLT])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment {
            pool: Some(vec![5]),
            ..Payment::from_pool()
        },
    );
    let s = cast(&s, P0, &SMIRKING_SPELLJACKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "only the Bolt: no target, no trigger");
}

/// Thunderclap Drake: "Instant and sorcery spells you cast cost {1} less to
/// cast."
#[test]
fn thunderclap_drake_makes_instants_and_sorceries_cheaper() {
    let s = blue(2)
        .battlefield(P0, &[THUNDERCLAP_DRAKE])
        .hand(P0, &[DIVINATION, COUNTERSPELL, KROVIKAN_SCOUNDREL])
        .unknown_library(P0, 3)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &THUNDERCLAP_DRAKE), Keyword::Flying));
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert_eq!(s.player(P0).library.len(), 1);

    // Not a creature spell, and never the colored mana of an instant.
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERCLAP_DRAKE])
        .hand(P0, &[ORNITHOPTER, KROVIKAN_SCOUNDREL, COUNTERSPELL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 0)
        .build();
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    let spell = Target::Object(spell_at(&s, 0));
    assert!(try_cast(&s, P0, &COUNTERSPELL, vec![spell], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERCLAP_DRAKE])
        .hand(P0, &[KROVIKAN_SCOUNDREL])
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(try_cast(&s, P0, &KROVIKAN_SCOUNDREL, vec![], Payment::from_pool()).is_err());
}

/// Thunderclap Drake: "{2}{U}, Sacrifice this creature: When you next cast an
/// instant or sorcery spell this turn, copy it for each time you've cast your
/// commander from the command zone this game." With no commander, it triggers
/// and makes no copies.
#[test]
fn thunderclap_drake_makes_no_copies_without_a_commander() {
    let s = blue(3)
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[THUNDERCLAP_DRAKE])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let drake = bf(&s, P0, &THUNDERCLAP_DRAKE);
    let i = ability_index(&s, drake, "Sacrifice this creature");
    let blue_mana = Payment {
        pool: Some(vec![0, 1, 2]),
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, drake, i, vec![], blue_mana).unwrap());
    assert!(s.find_in_graveyard(P0, &THUNDERCLAP_DRAKE).is_some());
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 2, "it triggers");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "and copies nothing");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(bolt(&s).stack.len(), 1, "only the next spell");
}

/// Smirking Spelljacker whose enters trigger happened twice (Panharmonicon)
/// has exiled two cards: "the exiled card" is each of them (rule 607.3).
#[test]
fn smirking_spelljacker_with_two_cards_casts_each() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[PANHARMONICON])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[DIVINATION, LIGHTNING_BOLT])
        .hand(P0, &[SMIRKING_SPELLJACKER])
        .mana(P1, ManaType::Blue, 3)
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    );
    let s = act(&s, GameAction::pass(P1));
    let (divination, bolt) = (spell_at(&s, 0), spell_at(&s, 1));
    let s = cast(&s, P0, &SMIRKING_SPELLJACKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(divination)]);
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    let s = resolve_top(&to_my_attack(&s));
    let (divination, bolt) = (exiled(&s, &DIVINATION), exiled(&s, &LIGHTNING_BOLT));
    let library = s.player(P0).library.len();
    let s = cast_from(&s, P0, divination, vec![], free()).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(library - s.player(P0).library.len(), 2);
    assert_eq!(s.player(P1).life, 17);
}

/// Casts the spell for the Foundry's mana and all that's in the pool.
fn foundry_cast(s: &GameState, card: &OracleId, x: u32) -> GameState {
    let paid = Payment {
        mana_sources: Payment::tap(&[bf(s, P0, &FORGERS_FOUNDRY)]).mana_sources,
        ..Payment::from_pool()
    };
    let s = cast_x(s, P0, card, vec![], x, paid);
    assert!(s.player(P0).mana_pool.units.is_empty());
    s
}

/// Forger's Foundry: a spell with mana value 3 or less paid for with its
/// mana may be exiled as it resolves; "you may" is asked then.
#[test]
fn forgers_foundry_may_exile_the_spell_it_pays_for() {
    let s = blue(2)
        .battlefield(P0, &[FORGERS_FOUNDRY])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 9)
        .build();
    let s = foundry_cast(&s, &DIVINATION, 0);
    assert_eq!(s.stack.len(), 2, "the trigger above the spell");
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(matches!(
        s.pending,
        Some(Decision::OptionalReplacement { player: P0, .. })
    ));
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &DIVINATION).is_some());
    assert!(no.exile.is_empty());
    let yes = option(&s, P0, 1);
    exiled(&yes, &DIVINATION);
    assert!(yes.player(P0).graveyard.is_empty());
}

/// It asks nothing for a creature spell, a spell of mana value 4 (X
/// counted), a spell paid for with other mana, or a countered one.
#[test]
fn forgers_foundry_only_for_cheap_instants_and_sorceries() {
    let setup = |card: OracleId, mana: u32| {
        blue(mana)
            .battlefield(P0, &[FORGERS_FOUNDRY])
            .hand(P0, &[card])
            .hand(P1, &[COUNTERSPELL])
            .mana(P1, ManaType::Blue, 2)
            .unknown_library(P0, 9)
            .build()
    };
    let s = foundry_cast(&setup(HEDRON_CRAB, 0), &HEDRON_CRAB, 0);
    assert_eq!(s.stack.len(), 1);
    for (x, stack) in [(1, 2), (2, 1)] {
        let s = foundry_cast(&setup(MIND_SPRING, x + 1), &MIND_SPRING, x);
        assert_eq!(s.stack.len(), stack);
    }
    let s = setup(DIVINATION, 3);
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = setup(DIVINATION, 2);
    let s = resolve_top(&foundry_cast(&s, &DIVINATION, 0));
    let spell = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![spell],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &DIVINATION).is_some());
}

/// "You may cast any number of spells from among cards exiled with this
/// artifact without paying their mana costs. Activate only as a sorcery."
#[test]
fn forgers_foundry_casts_what_it_exiled() {
    let turn = |s: &GameState, n: u32, step: Step, mana: u32| {
        let s = advance_until(s, |s| {
            s.turn.number == n && s.turn.step == step && s.priority == Some(P0)
        });
        blue(mana).add_to(&s)
    };
    let mut s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[FORGERS_FOUNDRY])
        .hand(P0, &[DIVINATION, REACH_THROUGH_MISTS])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    for (n, card, mana) in [(3, DIVINATION, 2), (5, REACH_THROUGH_MISTS, 0)] {
        s = turn(&s, n, Step::PrecombatMain, mana);
        s = option(&resolve_stack(&foundry_cast(&s, &card, 0)), P0, 1);
    }
    let use_it = |s: &GameState| use_ability(s, P0, &FORGERS_FOUNDRY, "any number", vec![]);
    assert!(use_it(&turn(&s, 7, Step::Upkeep, 5)).is_err(), "a sorcery");
    let s = turn(&s, 7, Step::PrecombatMain, 5);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&use_it(&s).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. },
            ..
        })
    ));
    // None, one or both, each on the stack as the ability resolves.
    let none = option(&s, P0, 0);
    assert!(none.pending.is_none() && none.stack.is_empty());
    let free_cast =
        |s: &GameState, card: &OracleId| cast_from(s, P0, exiled(s, card), vec![], free()).unwrap();
    let both = free_cast(&free_cast(&s, &REACH_THROUGH_MISTS), &DIVINATION);
    let done = resolve_stack(&both);
    assert!(done.pending.is_none());
    assert_eq!(done.player(P0).hand.len(), hand + 3);
    assert!(done.exile.is_empty(), "into the graveyard as they resolve");
}

/// Smirking Spelljacker killed in response to its attack trigger: a card is
/// still exiled with it (607.2a, 608.2h), so you may cast it all the same.
#[test]
fn smirking_spelljacker_gone_in_response() {
    let s = spelljacked();
    let card = exiled(&s, &DIVINATION);
    let s = act(&to_my_attack(&s), GameAction::pass(P0));
    let (jacker, plains) = (bf(&s, P0, &SMIRKING_SPELLJACKER), bf(&s, P1, &PLAINS));
    let s = resolve_top(&cast(
        &s,
        P1,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(jacker)],
        Payment::tap(&[plains]),
    ));
    assert!(s.find_on_battlefield(P0, &SMIRKING_SPELLJACKER).is_none());
    let s = resolve_top(&s);
    let library = s.player(P0).library.len();
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(library - s.player(P0).library.len(), 2);
}

/// Thunderclap Drake: were every spell a commander, a copy for each cast from
/// the command zone.
#[test]
fn thunderclap_drake_copies_for_each_commander_cast() {
    let s = plenty(Scenario::new(), P0)
        .permanent(P0, with_commanders(&THUNDERCLAP_DRAKE))
        .card_in_command_zone(P0, test_commander())
        .card_in_command_zone(P0, test_commander())
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = cast_test_commanders(&s, P0, 2);
    let drake = bf(&s, P0, &THUNDERCLAP_DRAKE);
    let i = ability_index(&s, drake, "Sacrifice this creature");
    let s = activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap();
    let at = vec![Target::Player(P1)];
    let mut s = cast(
        &resolve_top(&s),
        P0,
        &LIGHTNING_BOLT,
        at.clone(),
        Payment::from_pool(),
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        // Each copy may have new targets.
        s = match s.pending {
            Some(_) => choose_targets(&s, P0, at.clone()),
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 11);
}
