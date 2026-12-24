//! Strixhaven: School of Mages (STX): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Retriever Phoenix -----------------------------------------------------------------

/// Retriever Phoenix: cast, it enters and its controller learns.
#[test]
fn retriever_phoenix_learns_when_cast() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .hand(P0, &[RETRIEVER_PHOENIX])
        .sideboard(P0, &[REDIRECT_LIGHTNING])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETRIEVER_PHOENIX,
        vec![],
        Payment::from_pool(),
    ));
    let phoenix = s.find_on_battlefield(P0, &RETRIEVER_PHOENIX).unwrap();
    assert!(s.has_keyword(phoenix, Keyword::Flying));
    assert!(s.has_keyword(phoenix, Keyword::Haste));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &REDIRECT_LIGHTNING).is_some());
}

/// Retriever Phoenix in the graveyard: learning, its owner may return it
/// instead (rules 113.6b, 614.1a); not cast, it doesn't learn again.
#[test]
fn retriever_phoenix_returns_instead_of_learning() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .graveyard(P0, &[RETRIEVER_PHOENIX])
        .hand(P0, &[POP_QUIZ])
        .library(P0, &[ISLAND, ISLAND])
        .sideboard(P0, &[REDIRECT_LIGHTNING])
        .build();
    let s = resolve_top(&cast(&s, P0, &POP_QUIZ, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &RETRIEVER_PHOENIX).is_some());
    assert!(s.stack.is_empty(), "not cast: no learn trigger");
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// Declining, its owner learns as usual and the Phoenix stays.
#[test]
fn retriever_phoenix_may_stay_in_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .graveyard(P0, &[RETRIEVER_PHOENIX])
        .hand(P0, &[POP_QUIZ])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let s = resolve_top(&cast(&s, P0, &POP_QUIZ, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &RETRIEVER_PHOENIX).is_some());
}

fn hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

/// Academic Dispute: "Target creature blocks this turn if able. You may have
/// it gain reach until end of turn. Learn."
#[test]
fn academic_dispute_forces_a_block_and_may_give_reach() {
    for reach in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[ACADEMIC_DISPUTE])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .sideboard(P0, &[EXPANDED_ANATOMY])
            .mana(P0, ManaType::Red, 1)
            .build();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ACADEMIC_DISPUTE,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, usize::from(reach));
        assert_eq!(s.has_keyword(lions, Keyword::Reach), reach);
        let s = option(&s, P0, 0);
        assert!(hand_has(&s, P0, &EXPANDED_ANATOMY));
    }
}

/// Ardent Dustspeaker.
#[test]
fn ardent_dustspeaker_recycles_a_spell_for_two_playable_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDENT_DUSTSPEAKER])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .step(Step::DeclareAttackers)
        .build();
    let dustspeaker = s.find_on_battlefield(P0, &ARDENT_DUSTSPEAKER).unwrap();
    let s = attack(&s, P0, &[dustspeaker], P1);
    let s = resolve_top(&s);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![cub]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant or sorcery card"
    );
    let s = choose(&s, P0, vec![bolt]);
    assert_eq!(s.player(P0).library.len(), 2, "one back, two exiled");
    exiled(&s, &ISLAND);
    exiled(&s, &FOREST);
}

#[test]
fn ardent_dustspeaker_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDENT_DUSTSPEAKER])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .step(Step::DeclareAttackers)
        .build();
    let dustspeaker = s.find_on_battlefield(P0, &ARDENT_DUSTSPEAKER).unwrap();
    let s = attack(&s, P0, &[dustspeaker], P1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Blood Age General: "{T}: Attacking Spirits get +1/+0 until end of turn."
#[test]
fn blood_age_general_pumps_attacking_spirits_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_AGE_GENERAL, FUMING_EFFIGY, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let general = s.find_on_battlefield(P0, &BLOOD_AGE_GENERAL).unwrap();
    let effigy = s.find_on_battlefield(P0, &FUMING_EFFIGY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[effigy, cub], P1);
    let index = ability_index(&s, general, "Attacking Spirits");
    let s = resolve_top(&activate(&s, P0, general, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(effigy), Some(5));
    assert_eq!(s.power(cub), Some(2), "not a Spirit");
}

/// Crackle with Power: five times X damage to each of up to X targets.
#[test]
fn crackle_with_power_deals_five_x_to_each_of_up_to_x_targets() {
    let s = Scenario::new()
        .hand(P0, &[CRACKLE_WITH_POWER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 8)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &CRACKLE_WITH_POWER).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .targets(vec![Target::Player(P1), Target::Object(angel)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.player(P1).life, 10, "ten damage each");
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Draconic Intervention.
#[test]
fn draconic_intervention_deals_the_exiled_cards_mana_value_and_exiles_what_dies() {
    let s = Scenario::new()
        .hand(P0, &[DRACONIC_INTERVENTION])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .battlefield(P0, &[BEAR_CUB, ANCESTOR_DRAGON])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub_card = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let dragon = s.find_on_battlefield(P0, &ANCESTOR_DRAGON).unwrap();
    let pay = |card: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(&s, P0, &DRACONIC_INTERVENTION, vec![], pay(cub_card)).is_err(),
        "an instant or sorcery card"
    );
    let s = resolve_top(&cast(&s, P0, &DRACONIC_INTERVENTION, vec![], pay(bolt)));
    // Mana value 1 to each non-Dragon creature: the Lions die and are exiled.
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.object(dragon).unwrap().damage, 0, "a Dragon");
    exiled(&s, &DRACONIC_INTERVENTION);
}

/// Dragon's Approach.
#[test]
fn dragons_approach_deals_three_to_each_opponent() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONS_APPROACH])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONS_APPROACH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn dragons_approach_with_four_copies_in_the_graveyard_fetches_a_dragon() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONS_APPROACH])
        .graveyard(P0, &[DRAGONS_APPROACH; 4])
        .library(P0, &[BEAR_CUB, ANCESTOR_DRAGON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONS_APPROACH,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    // Exactly four copies: they are exiled without a choice, then the search.
    let dragon = find_in_library(&s, P0, &ANCESTOR_DRAGON).unwrap();
    let s = choose(&s, P0, vec![dragon]);
    assert!(s.find_on_battlefield(P0, &ANCESTOR_DRAGON).is_some());
    assert!(s.find_in_graveyard(P0, &DRAGONS_APPROACH).is_none());
}

/// Efreet Flamepainter.
#[test]
fn efreet_flamepainter_casts_a_graveyard_spell_free_and_exiles_it() {
    let s = Scenario::new()
        .battlefield(P0, &[EFREET_FLAMEPAINTER])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let efreet = s.find_on_battlefield(P0, &EFREET_FLAMEPAINTER).unwrap();
    assert!(s.has_keyword(efreet, Keyword::DoubleStrike));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = attack(&s, P0, &[efreet], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    // The free cast is offered; the Bolt is cast without paying its cost.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let life = s.player(P1).life;
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, life - 3);
    exiled(&s, &LIGHTNING_BOLT);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
}

/// Enthusiastic Study.
#[test]
fn enthusiastic_study_gives_plus_three_plus_one_trample_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[ENTHUSIASTIC_STUDY])
        .battlefield(P0, &[BEAR_CUB])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTHUSIASTIC_STUDY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Trample));
    let s = option(&s, P0, 0);
    assert!(hand_has(&s, P0, &EXPANDED_ANATOMY));
}

/// Fervent Mastery.
#[test]
fn fervent_mastery_tutors_three_then_discards_three_at_random() {
    let s = Scenario::new()
        .hand(P0, &[FERVENT_MASTERY])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &FERVENT_MASTERY,
        vec![],
        Payment::from_pool(),
    ));
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    {
        s = choose(&s, P0, candidates.into_iter().take(3).collect());
    }
    assert_eq!(s.player(P0).hand.len(), 0, "three found, three discarded");
    assert_eq!(s.player(P0).graveyard.len(), 4, "the spell and the three");
}

#[test]
fn fervent_mastery_for_four_makes_an_opponent_discard_and_redraw() {
    let s = Scenario::new()
        .hand(P0, &[FERVENT_MASTERY])
        .hand(P1, &[ISLAND, FOREST])
        .unknown_library(P1, 4)
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand(P0, &FERVENT_MASTERY).unwrap();
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], alt).unwrap());
    let both = s.player(P1).hand.clone();
    let s = choose(&s, P1, both);
    assert_eq!(s.player(P1).hand.len(), 2, "two discarded, two drawn");
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// First Day of Class.
#[test]
fn first_day_of_class_buffs_creatures_that_enter_this_turn_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[FIRST_DAY_OF_CLASS, BEAR_CUB])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIRST_DAY_OF_CLASS,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&choose(&s, P0, vec![]), P0, 0);
    assert!(hand_has(&s, P0, &EXPANDED_ANATOMY));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(cub), Some(3));
    assert!(s.has_keyword(cub, Keyword::Haste));
}

/// Fuming Effigy: "Whenever one or more cards leave your graveyard, this
/// creature deals 1 damage to each opponent."
#[test]
fn fuming_effigy_pings_when_cards_leave_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[FUMING_EFFIGY])
        .graveyard(P0, &[UNWILLING_INGREDIENT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let effigy = s.find_on_battlefield(P0, &FUMING_EFFIGY).unwrap();
    assert_eq!((s.power(effigy), s.toughness(effigy)), (Some(4), Some(3)));
    let ingredient = s.find_in_graveyard(P0, &UNWILLING_INGREDIENT).unwrap();
    let index = ability_index(&s, ingredient, "You draw a card");
    let s = activate(&s, P0, ingredient, index, vec![], Payment::from_pool()).unwrap();
    // The exile is a cost: the trigger goes on the stack above the ability.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Hall Monitor.
#[test]
fn hall_monitor_stops_a_creature_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[HALL_MONITOR, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let monitor = s.find_on_battlefield(P0, &HALL_MONITOR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(monitor, Keyword::Haste));
    let index = ability_index(&s, monitor, "can't block");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            monitor,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: cub,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

/// Heated Debate: can't be countered; 4 damage to a creature or planeswalker.
#[test]
fn heated_debate_deals_four_and_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[HEATED_DEBATE])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &HEATED_DEBATE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "not countered"
    );
}

/// Igneous Inspiration: 3 damage to any target, then learn.
#[test]
fn igneous_inspiration_deals_three_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[IGNEOUS_INSPIRATION])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IGNEOUS_INSPIRATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let s = option(&s, P0, 0);
    assert!(hand_has(&s, P0, &EXPANDED_ANATOMY));
}

/// Illuminate History.
#[test]
fn illuminate_history_rummages_and_makes_a_spirit_with_seven_cards_in_the_graveyard() {
    for (graveyard, spirit) in [(5usize, true), (3, false)] {
        let s = Scenario::new()
            .hand(P0, &[ILLUMINATE_HISTORY, ISLAND, FOREST])
            .graveyard(P0, &vec![OPT; graveyard])
            .library(P0, &[BEAR_CUB, SERRA_ANGEL, MOUNTAIN])
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ILLUMINATE_HISTORY,
            vec![],
            Payment::from_pool(),
        ));
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = choose(&s, P0, vec![island, forest]);
        assert_eq!(s.player(P0).hand.len(), 2, "two discarded, two drawn");
        // The graveyard has the discards: 2 + the others (the spell isn't there yet).
        assert_eq!(
            s.find_on_battlefield_named(P0, "Spirit Token").is_some(),
            spirit,
            "{} cards in the graveyard",
            graveyard + 2
        );
    }
}

// ----- Rowan, Scholar of Sparks // Will, Scholar of Frost --------------------------------

fn drain_r(mut s: GameState, p: PlayerId, target: Option<Target>) -> GameState {
    loop {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, p, target.into_iter().collect());
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            return s;
        }
    }
}

fn loyalty_of(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Rowan and Will: instant and sorcery spells you cast cost {1} less.
#[test]
fn rowan_and_will_discount_instants_and_sorceries() {
    for back in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[MIGHT_OF_MURASA, GRIZZLY_BEARS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1);
        sc = if back {
            sc.battlefield_transformed(P0, &[ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST])
        } else {
            sc.battlefield(P0, &[ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST])
        };
        let s = sc.build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        // {1}{G} costs {G}; a creature spell costs full price.
        let s = cast(
            &s,
            P0,
            &MIGHT_OF_MURASA,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        assert!(s.player(P0).mana_pool.is_empty());
    }
}

#[test]
fn rowan_does_not_discount_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

#[test]
fn rowan_pings_for_one_or_three_after_three_draws() {
    let build = |draws: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST])
            .unknown_library(P0, 6);
        if draws {
            sc = sc.hand(P0, &[CONCENTRATE]).mana(P0, ManaType::Blue, 4);
        }
        sc.build()
    };
    for (draws, damage) in [(false, 1), (true, 3)] {
        let s = build(draws);
        let rowan = s
            .find_on_battlefield(P0, &ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST)
            .unwrap();
        // Concentrate ({2}{U}{U}, instant discount {1}) draws three.
        let s = if draws {
            resolve_top(&cast(&s, P0, &CONCENTRATE, vec![], Payment::from_pool()))
        } else {
            s
        };
        let i = ability_index(&s, rowan, "Rowan deals 1 damage");
        let s = resolve_top(&activate(&s, P0, rowan, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P1).life, 20 - damage);
        assert_eq!(loyalty_of(&s, rowan), 3);
    }
}

#[test]
fn rowan_s_emblem_copies_your_instants_and_sorceries_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST])
        .counters(
            P0,
            &ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST,
            CounterKind::Loyalty,
            2,
        )
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST)
        .unwrap();
    let i = ability_index(&s, rowan, "emblem");
    let s = resolve_top(&activate(&s, P0, rowan, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST)
            .is_none(),
        "Rowan used up his loyalty; the emblem stays"
    );
    // Paying: the Bolt is copied.
    let mut paid = s.clone();
    paid.player_mut(P0).mana_pool.add(ManaType::Red, 3);
    let paid = cast(
        &paid,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let paid = resolve_top(&paid);
    let paid = pay(&paid, P0, Some(Payment::from_pool()));
    let paid = if matches!(paid.pending, Some(Decision::EffectChoice { .. })) {
        choose_targets(&paid, P0, vec![Target::Player(P1)])
    } else {
        paid
    };
    let paid = drain_r(paid, P0, None);
    assert_eq!(paid.player(P1).life, 14, "the Bolt and its copy");
    // Declining: just the Bolt.
    let mut declined = s.clone();
    declined.player_mut(P0).mana_pool.add(ManaType::Red, 3);
    let declined = cast(
        &declined,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let declined = resolve_top(&declined);
    let declined = pay(&declined, P0, None);
    let declined = drain_r(declined, P0, None);
    assert_eq!(declined.player(P1).life, 17);
}

fn will(extra: u32) -> GameState {
    Scenario::new()
        .battlefield_transformed(P0, &[ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST])
        .counters(
            P0,
            &ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST,
            CounterKind::Loyalty,
            extra,
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build()
}

#[test]
fn will_shrinks_a_creature_until_your_next_turn_and_draws_two() {
    let s = will(0);
    let will = s
        .find_on_battlefield(P0, &ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST)
        .unwrap();
    assert_eq!(face_name(&s, will), "Will, Scholar of Frost");
    assert_eq!(loyalty_of(&s, will), 4);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, will, "base power and toughness");
    let shrunk = resolve_top(
        &activate(
            &s,
            P0,
            will,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        (shrunk.power(giant), shrunk.toughness(giant)),
        (Some(0), Some(2))
    );
    let later = advance_until(&shrunk, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep
    });
    assert_eq!(
        (later.power(giant), later.toughness(giant)),
        (Some(3), Some(3))
    );
    // Up to one: no target at all is fine.
    let none = resolve_top(&activate(&s, P0, will, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(none.power(giant), Some(3));
    // -3: draw two.
    let i = ability_index(&s, will, "Draw two");
    let drew = resolve_top(&activate(&s, P0, will, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 2);
}

#[test]
fn will_exiles_up_to_five_permanents_and_their_controllers_get_elementals() {
    let s = will(3);
    let will = s
        .find_on_battlefield(P0, &ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, will, "Exile up to five");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            will,
            i,
            vec![
                Target::Object(bears),
                Target::Object(giant),
                Target::Object(angel),
            ],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let count = |p: PlayerId| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Elemental Token")
            .count()
    };
    assert_eq!(count(P0), 1);
    assert_eq!(count(P1), 2);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Illustrious Historian: "{5}, Exile this card from your graveyard: Create a
/// tapped 3/2 red and white Spirit creature token."
#[test]
fn illustrious_historian_exiles_itself_for_a_tapped_spirit() {
    let s = Scenario::new()
        .graveyard(P0, &[ILLUSTRIOUS_HISTORIAN])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_graveyard(P0, &ILLUSTRIOUS_HISTORIAN).unwrap();
    let index = ability_index(&s, card, "Create a tapped");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    exiled(&s, &ILLUSTRIOUS_HISTORIAN);
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert!(s.object(spirit).unwrap().tapped);
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(2)));
}

/// Mascot Interception.
#[test]
fn mascot_interception_steals_untaps_and_pumps_a_creature_for_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[MASCOT_INTERCEPTION])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASCOT_INTERCEPTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(!s.object(angel).unwrap().tapped);
    assert_eq!(s.power(angel), Some(6));
    assert!(s.has_keyword(angel, Keyword::Haste));
}

#[test]
fn mascot_interception_costs_three_less_against_a_creature_token() {
    let token = |id| cards::token(id).unwrap();
    let s = Scenario::new()
        .hand(P0, &[MASCOT_INTERCEPTION])
        .permanent(P1, token(&cards::token_ids::SPIRIT_3_2_WHITE_RED))
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spirit = s.find_on_battlefield_named(P1, "Spirit Token").unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MASCOT_INTERCEPTION,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASCOT_INTERCEPTION,
        vec![Target::Object(spirit)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(spirit).unwrap().controller, P0);
}

/// Pigment Storm: 5 damage, excess to the creature's controller.
#[test]
fn pigment_storm_sends_the_excess_damage_to_the_creatures_controller() {
    let s = Scenario::new()
        .hand(P0, &[PIGMENT_STORM])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIGMENT_STORM,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P1).life, 16, "5 damage minus the 1 toughness");
}

/// Pillardrop Warden.
#[test]
fn pillardrop_warden_sacrifices_itself_to_return_an_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[PILLARDROP_WARDEN])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let warden = s.find_on_battlefield(P0, &PILLARDROP_WARDEN).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(warden, Keyword::Reach));
    let index = ability_index(&s, warden, "Return target instant");
    assert!(
        activate(
            &s,
            P0,
            warden,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            warden,
            index,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(hand_has(&s, P0, &LIGHTNING_BOLT));
    assert!(s.find_on_battlefield(P0, &PILLARDROP_WARDEN).is_none());
}

/// Start from Scratch.
#[test]
fn start_from_scratch_pings_or_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[START_FROM_SCRATCH])
        .battlefield(P1, &[SOL_RING, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ping = resolve_top(&cast_mode(
        &s,
        P0,
        &START_FROM_SCRATCH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(ping.player(P1).life, 19);
    let card = s.find_in_hand(P0, &START_FROM_SCRATCH).unwrap();
    let wrong = apply(
        &s,
        GameAction::cast(P0, card)
            .mode(Some(1))
            .targets(vec![Target::Object(cub)])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(wrong.is_err(), "an artifact");
    let destroy = resolve_top(&cast_mode(
        &s,
        P0,
        &START_FROM_SCRATCH,
        vec![Target::Object(ring)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(destroy.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Storm-Kiln Artist.
#[test]
fn storm_kiln_artist_grows_with_artifacts_and_makes_treasure_on_magecraft() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_KILN_ARTIST, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let artist = s.find_on_battlefield(P0, &STORM_KILN_ARTIST).unwrap();
    assert_eq!(s.power(artist), Some(3), "your artifacts only");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert_eq!(s.power(artist), Some(4));
}

/// Sudden Breakthrough.
#[test]
fn sudden_breakthrough_pumps_gives_first_strike_and_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[SUDDEN_BREAKTHROUGH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUDDEN_BREAKTHROUGH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(4));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Tome Shredder.
#[test]
fn tome_shredder_exiles_an_instant_or_sorcery_from_the_graveyard_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[TOME_SHREDDER])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .build();
    let shredder = s.find_on_battlefield(P0, &TOME_SHREDDER).unwrap();
    assert!(s.has_keyword(shredder, Keyword::Haste));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, shredder, "Put a +1/+1 counter");
    let with = |card: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, shredder, index, vec![], with(cub)).is_err());
    let s = resolve_top(&activate(&s, P0, shredder, index, vec![], with(bolt)).unwrap());
    assert_eq!(s.power(shredder), Some(3));
    exiled(&s, &LIGHTNING_BOLT);
}

/// Twinscroll Shaman: a 1/2 with double strike.
#[test]
fn twinscroll_shaman_has_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[TWINSCROLL_SHAMAN])
        .build();
    let shaman = s.find_on_battlefield(P0, &TWINSCROLL_SHAMAN).unwrap();
    assert!(s.has_keyword(shaman, Keyword::DoubleStrike));
    assert_eq!((s.power(shaman), s.toughness(shaman)), (Some(1), Some(2)));
}

// ----- Lorehold Apprentice, Command, Excavation, Pledgemage; Make Your Mark -----

fn spirit_token() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-spirit"),
        "Test Spirit",
        "{1}",
        &["Spirit"],
        1,
        1,
    )
}

/// Lorehold Apprentice: magecraft gives your Spirits "{T}: deals 1 damage to each opponent" until end of turn.
#[test]
fn lorehold_apprentice_lets_spirits_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[LOREHOLD_APPRENTICE, GRIZZLY_BEARS])
        .permanent(P0, spirit_token())
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spirit = s.find_on_battlefield_named(P0, "Test Spirit").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let i = ability_index(&s, spirit, "deals 1 damage to each opponent");
    let life = s.player(P1).life;
    let s = resolve_top(&activate(&s, P0, spirit, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, life - 1);
    // A Bear isn't a Spirit: it didn't get the ability.
    assert!(activate(&s, P0, bears, 0, vec![], Payment::default()).is_err());
}

/// Lorehold Apprentice: nothing happens for a spell that isn't an instant or sorcery.
#[test]
fn lorehold_apprentice_ignores_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[LOREHOLD_APPRENTICE])
        .permanent(P0, spirit_token())
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let spirit = s.find_on_battlefield_named(P0, "Test Spirit").unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert!(activate(&s, P0, spirit, 0, vec![], Payment::default()).is_err());
}

/// Lorehold Pledgemage: first strike; +1/+0 for each instant or sorcery you cast.
#[test]
fn lorehold_pledgemage_grows_on_magecraft() {
    let s = Scenario::new()
        .battlefield(P0, &[LOREHOLD_PLEDGEMAGE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let p = s.find_on_battlefield(P0, &LOREHOLD_PLEDGEMAGE).unwrap();
    assert!(s.has_keyword(p, Keyword::FirstStrike));
    assert_eq!(s.power(p), Some(2));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(p), Some(3));
}

/// Make Your Mark: +1/+0, and a 3/2 Spirit if that creature dies this turn.
#[test]
fn make_your_mark_leaves_a_spirit_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MAKE_YOUR_MARK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAKE_YOUR_MARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let spirit = s
        .find_on_battlefield_named(P0, "Spirit Token")
        .expect("a Spirit");
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(2)));
}

#[test]
fn make_your_mark_makes_no_spirit_if_the_creature_survives() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MAKE_YOUR_MARK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAKE_YOUR_MARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Spirit Token").is_none());
}

fn command(
    modes: Vec<usize>,
    targets: Vec<Target>,
    s: &GameState,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &LOREHOLD_COMMAND).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

fn command_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LOREHOLD_COMMAND])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build()
}

/// Lorehold Command: a Spirit token and a team pump.
#[test]
fn lorehold_command_makes_a_spirit_and_pumps_the_team() {
    let s = command_position();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&command(vec![0, 1], vec![], &s).unwrap());
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    // The token entered before the pump resolved: it gets it too.
    assert_eq!(s.power(spirit), Some(4));
}

/// Lorehold Command: 3 damage to any target and a player gains 3 life; or sacrifice and draw two.
#[test]
fn lorehold_command_damages_and_gains_life() {
    let s = command_position();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let life = s.player(P0).life;
    let s = resolve_top(
        &command(
            vec![2, 3],
            vec![Target::Object(theirs), Target::Player(P0)],
            &s,
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, life + 3);
    // Then the sacrifice (the only permanent is chosen for us or asked) and two cards.
    let s = if s.pending.is_some() {
        choose(&s, P0, s.permanents_controlled_by(P0))
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Lorehold Command: exactly two distinct modes.
#[test]
fn lorehold_command_needs_two_different_modes() {
    let s = command_position();
    assert!(command(vec![0], vec![], &s).is_err());
    assert!(command(vec![1, 1], vec![], &s).is_err());
    assert!(command(vec![0, 1, 3], vec![], &s).is_err());
}

/// Lorehold Excavation: each end step mill a card; a land gains 1 life, otherwise 1 damage.
#[test]
fn lorehold_excavation_mills_and_gains_or_pings() {
    for (top, life0, life1) in [(FOREST, 21, 20), (GRIZZLY_BEARS, 20, 19)] {
        let s = Scenario::new()
            .battlefield(P0, &[LOREHOLD_EXCAVATION])
            .library(P0, &[top.clone(), FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).graveyard.len(), 1);
        assert_eq!(s.player(P0).life, life0);
        assert_eq!(s.player(P1).life, life1);
    }
}

/// Lorehold Excavation: {5}, exile a creature card from your graveyard: a tapped 3/2 Spirit.
#[test]
fn lorehold_excavation_exiles_a_creature_for_a_tapped_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[LOREHOLD_EXCAVATION])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let e = s.find_on_battlefield(P0, &LOREHOLD_EXCAVATION).unwrap();
    let i = ability_index(&s, e, "Exile a creature card");
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let wrong = Payment {
        additional: vec![AdditionalCost::Exile(shock)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, e, i, vec![], wrong).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, e, i, vec![], pay).unwrap());
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert!(s.object(spirit).unwrap().tapped);
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(2)));
}

// ----- Grinning Ignus --------------------------------------------------------------------

/// Grinning Ignus: in a main phase with an empty stack, {R} and returning
/// it to hand adds {C}{C}{R}.
#[test]
fn grinning_ignus_adds_mana_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[GRINNING_IGNUS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ignus = s.find_on_battlefield(P0, &GRINNING_IGNUS).unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, ignus, 0)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(s.find_in_hand(P0, &GRINNING_IGNUS).is_some());
}

/// Grinning Ignus can't pay for a spell being cast (it's on the stack) or
/// be activated on another player's turn (rule 602.5d).
#[test]
fn grinning_ignus_cant_be_activated_outside_sorcery_timing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRINNING_IGNUS])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LAVA_SPIKE])
        .build();
    let ignus = s.find_on_battlefield(P0, &GRINNING_IGNUS).unwrap();
    let spike = s.find_in_hand(P0, &LAVA_SPIKE).unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(ignus, 0, None)],
        ..Payment::from_pool()
    };
    assert!(
        apply(
            &s,
            GameAction::cast(P0, spike)
                .targets(vec![Target::Player(P1)])
                .payment(payment)
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRINNING_IGNUS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ignus = theirs.find_on_battlefield(P0, &GRINNING_IGNUS).unwrap();
    assert!(
        apply(
            &theirs,
            GameAction::activate(P0, ignus, 0)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Conspiracy Theorist ---------------------------------------------------------------

/// Conspiracy Theorist attacks: pay {1} and discard Lightning Bolt to draw;
/// the discard then lets P0 exile the Bolt and cast it this turn.
#[test]
fn conspiracy_theorist_rummages_and_recasts_the_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSPIRACY_THEORIST])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .step(Step::DeclareAttackers)
        .build();
    let theorist = s.find_on_battlefield(P0, &CONSPIRACY_THEORIST).unwrap();
    let s = attack(&s, P0, &[theorist], P1);
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Discard(bolt)],
            pool: Some(vec![0]),
            ..Payment::from_pool()
        }),
    );
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew");
    // The discard trigger.
    let s = resolve_top(&s);
    let in_graveyard = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![in_graveyard]);
    let exiled = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(LIGHTNING_BOLT))
        .expect("the Bolt is exiled");
    let s = cast_from(
        &s,
        P0,
        exiled,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Conspiracy Theorist: with no card in hand, the cost can't be paid, and
/// discarding only lands doesn't trigger its second ability.
#[test]
fn conspiracy_theorist_needs_a_card_to_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSPIRACY_THEORIST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let theorist = s.find_on_battlefield(P0, &CONSPIRACY_THEORIST).unwrap();
    let s = attack(&s, P0, &[theorist], P1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty(), "drew nothing");

    let lands = Scenario::new()
        .battlefield(P0, &[CONSPIRACY_THEORIST])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let theorist = lands.find_on_battlefield(P0, &CONSPIRACY_THEORIST).unwrap();
    let s = resolve_top(&attack(&lands, P0, &[theorist], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        }),
    );
    assert!(s.stack.is_empty(), "a land discard doesn't trigger it");
}

// ----- Explosive Welcome -----------------------------------------------------------------

/// Explosive Welcome: 5 to one target, 3 to another (never the same player
/// twice), then {R}{R}{R}.
#[test]
fn explosive_welcome_hits_two_different_targets_and_adds_mana() {
    let s = Scenario::new()
        .hand(P0, &[EXPLOSIVE_WELCOME])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 8)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &EXPLOSIVE_WELCOME).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Player(P1), Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Player(P1), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 15);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
}

/// Rule 701.17d: a land among any of the cards milled counts.
#[test]
fn lorehold_excavation_notices_a_land_milled_second() {
    let s = Scenario::new()
        .battlefield(P0, &[LOREHOLD_EXCAVATION])
        .battlefield(P1, &[BRUVAC_THE_GRANDILOQUENT])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 20));
}
