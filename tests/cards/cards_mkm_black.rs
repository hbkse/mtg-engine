//! Behaviour tests for the black Murders at Karlov Manor (MKM) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A {0} sorcery destroying every creature.
fn test_wrath() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-wrath"), "Test Wrath", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    )
}

/// Case of the Gorgon's Kiss: "When this Case enters, destroy up to one
/// target creature that was dealt damage this turn": a creature Shocked
/// this turn can be destroyed; one that wasn't dealt damage can't be
/// targeted.
#[test]
fn case_of_the_gorgons_kiss_destroys_a_creature_dealt_damage_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, CASE_OF_THE_GORGONS_KISS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CASE_OF_THE_GORGONS_KISS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Bears weren't dealt damage"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Case of the Gorgon's Kiss: "To solve — Three or more creature cards
/// were put into graveyards from anywhere this turn. Solved — This Case is
/// a 4/4 Gorgon creature with deathtouch and lifelink in addition to its
/// other types." Two creature cards aren't enough; three are.
#[test]
fn case_of_the_gorgons_kiss_solves_after_three_creature_cards_and_becomes_a_gorgon() {
    let run = |cards: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_GORGONS_KISS])
            .battlefield(P1, cards)
            .card_in_hand(P0, test_wrath())
            .build();
        let case = s
            .find_on_battlefield(P0, &CASE_OF_THE_GORGONS_KISS)
            .unwrap();
        assert!(!s.characteristics(case).unwrap().is_creature());
        let wrath = s.find_in_hand_named(P0, "Test Wrath").unwrap();
        let s = resolve_top(&cast_from(&s, P0, wrath, vec![], Payment::from_pool()).unwrap());
        (through_end_step(&s), case)
    };
    let (s, case) = run(&[GRIZZLY_BEARS, HILL_GIANT]);
    assert!(!is_solved(&s, case), "only two creature cards");

    let (s, case) = run(&[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB]);
    assert!(is_solved(&s, case));
    let chars = s.characteristics(case).unwrap();
    assert!(chars.is_creature() && chars.has_type(CardType::Enchantment));
    assert!(chars.has_subtype("Gorgon") && chars.has_subtype("Case"));
    assert_eq!((s.power(case), s.toughness(case)), (Some(4), Some(4)));
    assert!(s.has_keyword(case, Keyword::Deathtouch));
    assert!(s.has_keyword(case, Keyword::Lifelink));
}

/// Case of the Stashed Skeleton: "When this Case enters, create a 2/1 black
/// Skeleton creature token and suspect it. To solve — You control no
/// suspected Skeletons." The suspected Skeleton keeps it unsolved; once it's
/// gone, the Case solves at the end step.
#[test]
fn case_of_the_stashed_skeleton_makes_a_suspected_skeleton_and_solves_without_one() {
    let s = Scenario::new()
        .hand(P0, &[CASE_OF_THE_STASHED_SKELETON])
        .card_in_hand(P0, test_wrath())
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CASE_OF_THE_STASHED_SKELETON,
        vec![],
        Payment::from_pool(),
    ));
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_STASHED_SKELETON)
        .unwrap();
    let skeleton = s.find_on_battlefield_named(P0, "Skeleton Token").unwrap();
    assert_eq!(
        (s.power(skeleton), s.toughness(skeleton)),
        (Some(2), Some(1))
    );
    assert!(s.object(skeleton).unwrap().suspected);
    assert!(s.has_keyword(skeleton, Keyword::Menace));

    let kept = through_end_step(&s);
    assert!(!is_solved(&kept, case), "a suspected Skeleton remains");

    let wrath = s.find_in_hand_named(P0, "Test Wrath").unwrap();
    let s = resolve_top(&cast_from(&s, P0, wrath, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Skeleton Token").is_none());
    let s = through_end_step(&s);
    assert!(is_solved(&s, case));
}

/// Case of the Stashed Skeleton: "Solved — {1}{B}, Sacrifice this Case:
/// Search your library for a card, put it into your hand, then shuffle.
/// Activate only as a sorcery." Not while unsolved; once solved, it tutors.
#[test]
fn case_of_the_stashed_skeleton_tutors_once_solved() {
    let build = |solved: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_STASHED_SKELETON])
            .library(P0, &[FOREST, SERRA_ANGEL])
            .mana(P0, ManaType::Black, 2);
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_STASHED_SKELETON);
        }
        sc.build()
    };
    let s = build(false);
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_STASHED_SKELETON)
        .unwrap();
    let i = ability_index(&s, case, "Search your library");
    assert!(activate(&s, P0, case, i, vec![], Payment::from_pool()).is_err());

    let s = build(true);
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_STASHED_SKELETON)
        .unwrap();
    let s = settle(&activate(&s, P0, case, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &CASE_OF_THE_STASHED_SKELETON)
            .is_none()
    );
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// A test instant: "Suspect target creature."
fn suspect_spell(id: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::suspect(Objects::Target(0)),
    )
}

/// Whether the engine refuses to accept these trigger targets.
fn targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// The Clue tokens `player` controls.
fn clues(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.card.name == "Clue Token" && o.controller == player)
        .count()
}

/// The disguise payment (casting face down, or turning face up).
fn disguise() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    }
}

/// A payment from the pool that collects evidence with `cards` (rule
/// 701.59a), for the spell's optional additional cost when `optional`.
fn collecting(cards: Vec<ObjectId>, optional: bool) -> Payment {
    let mut additional = vec![AdditionalCost::CollectEvidence(cards)];
    if optional {
        additional.insert(0, AdditionalCost::OptionalCost);
    }
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

/// Agency Coroner: "{2}{B}, Sacrifice another creature: Draw a card. If the
/// sacrificed creature was suspected, draw two cards instead."
#[test]
fn agency_coroner_draws_two_for_a_suspected_sacrifice() {
    for suspected in [false, true] {
        let s = Scenario::new()
            .battlefield(P0, &[AGENCY_CORONER, GRIZZLY_BEARS])
            .card_in_hand(P0, suspect_spell("suspect-a"))
            .library(P0, &[FOREST, ISLAND, PLAINS])
            .mana(P0, ManaType::Black, 3)
            .build();
        let coroner = s.find_on_battlefield(P0, &AGENCY_CORONER).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let mut s = s;
        if suspected {
            s = resolve_top(&cast(
                &s,
                P0,
                &OracleId::new("suspect-a"),
                vec![Target::Object(bears)],
                Payment::from_pool(),
            ));
        }
        let i = ability_index(&s, coroner, "Sacrifice another creature");
        let pay_with = |id| Payment {
            additional: vec![AdditionalCost::Sacrifice(id)],
            ..Payment::from_pool()
        };
        assert!(
            activate(&s, P0, coroner, i, vec![], pay_with(coroner)).is_err(),
            "another creature"
        );
        let s = resolve_top(&activate(&s, P0, coroner, i, vec![], pay_with(bears)).unwrap());
        assert_eq!(
            s.player(P0).library.len(),
            if suspected { 1 } else { 2 },
            "two cards drawn for a suspected sacrifice, otherwise one"
        );
    }
}

/// Alley Assailant: "This creature enters tapped.", "Disguise {4}{B}{B}" and
/// "When this creature is turned face up, target opponent loses 3 life and
/// you gain 3 life."
#[test]
fn alley_assailant_enters_tapped_and_drains_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[ALLEY_ASSAILANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALLEY_ASSAILANT,
        vec![],
        Payment::from_pool(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().tapped);

    let s = Scenario::new()
        .hand(P0, &[ALLEY_ASSAILANT])
        .mana(P0, ManaType::Black, 9)
        .build();
    let card = s.find_in_hand(P0, &ALLEY_ASSAILANT).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert!(!s.object(id).unwrap().tapped, "face down: no abilities");
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
}

/// Barbed Servitor: "Indestructible", "When this creature enters, suspect
/// it.", "Whenever this creature deals combat damage to a player, you draw a
/// card and you lose 1 life." and "Whenever this creature is dealt damage,
/// target opponent loses that much life."
#[test]
fn barbed_servitor_is_suspected_draws_and_punishes_damage() {
    let s = Scenario::new()
        .hand(P0, &[BARBED_SERVITOR])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BARBED_SERVITOR,
        vec![],
        Payment::from_pool(),
    ));
    let servitor = s.find_on_battlefield(P0, &BARBED_SERVITOR).unwrap();
    assert!(s.object(servitor).unwrap().suspected);
    assert!(s.has_keyword(servitor, Keyword::Menace));

    let s = Scenario::new()
        .battlefield(P0, &[BARBED_SERVITOR])
        .library(P0, &[FOREST])
        .build();
    let servitor = s.find_on_battlefield(P0, &BARBED_SERVITOR).unwrap();
    let s = hit_unblocked(&s, servitor);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[BARBED_SERVITOR])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let servitor = s.find_on_battlefield(P0, &BARBED_SERVITOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(servitor)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert!(
        s.find_on_battlefield(P0, &BARBED_SERVITOR).is_some(),
        "indestructible"
    );
}

/// Basilica Stalker: "Whenever this creature deals combat damage to a
/// player, you gain 1 life and surveil 1." and "Disguise {4}{B}".
#[test]
fn basilica_stalker_gains_life_and_surveils_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BASILICA_STALKER])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let stalker = s.find_on_battlefield(P0, &BASILICA_STALKER).unwrap();
    let s = hit_unblocked(&s, stalker);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Cerebral Confiscation: "Choose one — • Target opponent discards two
/// cards. • Target opponent reveals their hand. You choose a nonland card
/// from it. That player discards that card."
#[test]
fn cerebral_confiscation_discards_two_or_a_chosen_nonland() {
    let build = || {
        Scenario::new()
            .hand(P0, &[CEREBRAL_CONFISCATION])
            .hand(P1, &[FOREST, ISLAND, GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = cast_mode(
        &build(),
        P0,
        &CEREBRAL_CONFISCATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![bears, forest]);
    assert_eq!(s.player(P1).hand.len(), 1);

    let s = build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_mode(
        &s,
        P0,
        &CEREBRAL_CONFISCATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    );
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land"
    );
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Clandestine Meddler: "When this creature enters, suspect up to one other
/// target creature you control." and "Whenever one or more suspected
/// creatures you control attack, surveil 1."
#[test]
fn clandestine_meddler_suspects_another_and_surveils_when_they_attack() {
    let s = Scenario::new()
        .hand(P0, &[CLANDESTINE_MEDDLER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLANDESTINE_MEDDLER,
        vec![],
        Payment::from_pool(),
    ));
    let meddler = s.find_on_battlefield(P0, &CLANDESTINE_MEDDLER).unwrap();
    assert!(targets_refused(&s, vec![Target::Object(meddler)]), "other");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().suspected);

    // A suspected creature attacking surveils; an unsuspected one doesn't.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, CLANDESTINE_MEDDLER])
        .card_in_hand(P0, suspect_spell("suspect-a"))
        .library(P0, &[FOREST, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let meddler = s.find_on_battlefield(P0, &CLANDESTINE_MEDDLER).unwrap();
    let to_attackers = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let quiet = attack(&to_attackers(&s), P0, &[meddler], P1);
    assert!(quiet.stack.is_empty(), "not suspected");
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-a"),
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = attack(&to_attackers(&s), P0, &[bears, meddler], P1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Deadly Cover-Up with evidence and an empty opponent's graveyard: no card
/// is exiled, so there is no owner to search: no search, no shuffle.
#[test]
fn deadly_cover_up_with_nothing_to_exile_searches_nothing() {
    let s = Scenario::new()
        .hand(P0, &[DEADLY_COVER_UP])
        .graveyard(P0, &[MURDER, HILL_GIANT])
        .hand(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Black, 5)
        .build();
    let evidence = vec![
        s.find_in_graveyard(P0, &MURDER).unwrap(),
        s.find_in_graveyard(P0, &HILL_GIANT).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADLY_COVER_UP,
        vec![],
        collecting(evidence, true),
    ));
    assert!(s.pending.is_none());
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player: P1, .. })),
        "no shuffle"
    );
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Deadly Cover-Up: "As an additional cost to cast this spell, you may
/// collect evidence 6. Destroy all creatures. If evidence was collected,
/// exile a card from an opponent's graveyard. Then search its owner's
/// graveyard, hand, and library for any number of cards with that name and
/// exile them. That player shuffles, then draws a card for each card
/// exiled from their hand this way."
#[test]
fn deadly_cover_up_destroys_and_with_evidence_purges_a_name() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DEADLY_COVER_UP])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .graveyard(P0, &[MURDER, HILL_GIANT])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[GRIZZLY_BEARS, FOREST])
            .library(P1, &[FOREST, GRIZZLY_BEARS, ISLAND])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    // Without evidence: only the destruction.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &DEADLY_COVER_UP,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).graveyard.len(), 2, "Bears and the Cub");
    assert_eq!(s.exile.len(), 0);

    // With evidence: exile a card from their graveyard, then every card
    // with its name from their graveyard, hand and library.
    let s = build();
    let gy_bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let evidence = vec![
        s.find_in_graveyard(P0, &MURDER).unwrap(),
        s.find_in_graveyard(P0, &HILL_GIANT).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADLY_COVER_UP,
        vec![],
        collecting(evidence, true),
    ));
    // First the card to exile from their graveyard (their Bears, not the
    // Cub), then the search of their graveyard, hand and library.
    let mut s = s;
    s = choose(&s, P0, vec![gy_bears]);
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    {
        s = choose(&s, P0, candidates);
    }
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Grizzly Bears")
            .count(),
        3,
        "graveyard, hand and library"
    );
    assert_eq!(
        s.player(P1).hand.len(),
        2,
        "Forest, plus a draw for the hand's Bears"
    );
}

/// Extract a Confession: "As an additional cost to cast this spell, you may
/// collect evidence 6. Each opponent sacrifices a creature of their choice.
/// If evidence was collected, instead each opponent sacrifices a creature
/// with the greatest power among creatures they control."
#[test]
fn extract_a_confession_sacrifices_their_choice_or_their_biggest() {
    let build = || {
        Scenario::new()
            .hand(P0, &[EXTRACT_A_CONFESSION])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .graveyard(P0, &[MURDER, HILL_GIANT])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = resolve_top(&cast(
        &build(),
        P0,
        &EXTRACT_A_CONFESSION,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());

    let s = build();
    let evidence = vec![
        s.find_in_graveyard(P0, &MURDER).unwrap(),
        s.find_in_graveyard(P0, &HILL_GIANT).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXTRACT_A_CONFESSION,
        vec![],
        collecting(evidence, true),
    ));
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "the greatest power"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Festerleech: "Whenever this creature deals combat damage to a player, you
/// mill two cards." and "{1}{B}: This creature gets +2/+2 until end of turn.
/// Activate only once each turn."
#[test]
fn festerleech_mills_and_grows_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FESTERLEECH])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let leech = s.find_on_battlefield(P0, &FESTERLEECH).unwrap();
    let s = hit_unblocked(&s, leech);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[FESTERLEECH])
        .mana(P0, ManaType::Black, 4)
        .build();
    let leech = s.find_on_battlefield(P0, &FESTERLEECH).unwrap();
    let i = ability_index(&s, leech, "+2/+2");
    let s = resolve_top(&activate(&s, P0, leech, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(leech), s.toughness(leech)), (Some(3), Some(3)));
    assert!(
        activate(&s, P0, leech, i, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
}

/// Homicide Investigator: "Whenever one or more nontoken creatures you
/// control die, investigate. This ability triggers only once each turn."
#[test]
fn homicide_investigator_investigates_once_each_turn_for_nontoken_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[HOMICIDE_INVESTIGATOR, GRIZZLY_BEARS, BEAR_CUB])
        .permanent(
            P0,
            CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1),
        )
        .hand(P0, &[MURDER, MURDER, MURDER])
        .mana(P0, ManaType::Black, 9)
        .build();
    let goblin = s.find_on_battlefield_named(P0, "Goblin Token").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let kill = |s: &GameState, id| {
        settle(&cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let s = kill(&s, goblin);
    assert_eq!(clues(&s, P0), 0, "a token");
    let s = kill(&s, bears);
    assert_eq!(clues(&s, P0), 1);
    let s = kill(&s, cub);
    assert_eq!(clues(&s, P0), 1, "only once each turn");
}

/// Hunted Bonebrute: "Menace", "When this creature enters, target opponent
/// creates two 1/1 white Dog creature tokens.", "When this creature dies,
/// each opponent loses 3 life." and "Disguise {1}{B}"
#[test]
fn hunted_bonebrute_gives_dogs_and_drains_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[HUNTED_BONEBRUTE, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNTED_BONEBRUTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let dogs: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Dog Token" && o.controller == P1)
        .collect();
    assert_eq!(dogs.len(), 2);
    let brute = s.find_on_battlefield(P0, &HUNTED_BONEBRUTE).unwrap();
    assert_eq!((s.power(brute), s.toughness(brute)), (Some(6), Some(2)));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(brute)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Illicit Masquerade: "Flash", "When this enchantment enters, put an
/// impostor counter on each creature you control." and "Whenever a creature
/// you control with an impostor counter on it dies, exile it. Return up to
/// one other target creature card from your graveyard to the battlefield."
#[test]
fn illicit_masquerade_exiles_the_dead_and_reanimates_another() {
    let s = Scenario::new()
        .hand(P0, &[ILLICIT_MASQUERADE, MURDER, GRIZZLY_BEARS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 7)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ILLICIT_MASQUERADE,
        vec![],
        Payment::from_pool(),
    ));
    let impostor = CounterKind::Named("impostor".into());
    assert_eq!(s.object(bears).unwrap().counter(&impostor), 1);

    // A creature entering later has no counter: its death is nothing.
    let after = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let late = after
        .find_all_on_battlefield(P0, &GRIZZLY_BEARS)
        .into_iter()
        .find(|id| *id != bears)
        .unwrap();
    let after = settle(&cast(
        &after,
        P0,
        &MURDER,
        vec![Target::Object(late)],
        Payment::from_pool(),
    ));
    assert!(
        after.pending.is_none() && after.stack.is_empty(),
        "no impostor counter"
    );

    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // The dead Bears are in the graveyard now: not a legal "other" target.
    let dead = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        targets_refused(&s, vec![Target::Object(dead)]),
        "other card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears"),
        "the dead creature was exiled"
    );
}

/// It Doesn't Add Up: "Return target creature card from your graveyard to
/// the battlefield. Suspect it."
#[test]
fn it_doesnt_add_up_reanimates_a_suspect() {
    let s = Scenario::new()
        .hand(P0, &[IT_DOESNT_ADD_UP])
        .graveyard(P0, &[GRIZZLY_BEARS, MURDER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &IT_DOESNT_ADD_UP,
            vec![Target::Object(murder)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature card"
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IT_DOESNT_ADD_UP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().suspected);
}

/// Lead Pipe: "Equipped creature gets +2/+0.", "Whenever equipped creature
/// dies, each opponent loses 1 life.", "{2}, Sacrifice this Equipment: Draw
/// a card." and "Equip {2}"
#[test]
fn lead_pipe_equips_punishes_a_death_and_draws_as_a_clue() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LEAD_PIPE, P0, &GRIZZLY_BEARS)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);

    let s = Scenario::new()
        .battlefield(P0, &[LEAD_PIPE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let pipe = s.find_on_battlefield(P0, &LEAD_PIPE).unwrap();
    assert!(s.characteristics(pipe).unwrap().has_subtype("Clue"));
    let i = ability_index(&s, pipe, "Draw a card");
    let s = resolve_top(&activate(&s, P0, pipe, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // Not for an unequipped creature's death.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LEAD_PIPE])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
}

/// Leering Onlooker: "{2}{B}{B}, Exile this card from your graveyard: Create
/// two tapped 1/1 black Bat creature tokens with flying."
#[test]
fn leering_onlooker_makes_bats_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[LEERING_ONLOOKER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_graveyard(P0, &LEERING_ONLOOKER).unwrap();
    let i = ability_index(&s, card, "Bat");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let bats: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Bat Token")
        .collect();
    assert_eq!(bats.len(), 2);
    assert!(bats.iter().all(|b| b.tapped));
    assert!(s.find_in_graveyard(P0, &LEERING_ONLOOKER).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Long Goodbye: "This spell can't be countered." and "Destroy target
/// creature or planeswalker with mana value 3 or less."
#[test]
fn long_goodbye_destroys_a_cheap_creature_and_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[LONG_GOODBYE])
        .hand(P1, &[REASONABLE_DOUBT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LONG_GOODBYE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 4"
    );
    let s = cast(
        &s,
        P0,
        &LONG_GOODBYE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &REASONABLE_DOUBT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Macabre Reconstruction: "This spell costs {2} less to cast if a creature
/// card was put into your graveyard from anywhere this turn. Return up to
/// two target creature cards from your graveyard to your hand."
#[test]
fn macabre_reconstruction_is_cheaper_after_a_creature_card_hits_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[MACABRE_RECONSTRUCTION])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, MURDER])
        .mana(P0, ManaType::Black, 2)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &MACABRE_RECONSTRUCTION,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "no discount: {{3}}{{B}}"
    );
    // A creature card dies this turn: {1}{B} is enough afterwards.
    let s = Scenario::new()
        .hand(P0, &[MACABRE_RECONSTRUCTION, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB, MURDER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(
        try_cast(
            &s,
            P0,
            &MACABRE_RECONSTRUCTION,
            vec![Target::Object(murder)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature card"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MACABRE_RECONSTRUCTION,
        vec![Target::Object(bears), Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    // A land that was a creature as it was put there isn't a creature card.
    let s = Scenario::new()
        .hand(P0, &[MACABRE_RECONSTRUCTION, STONE_RAIN])
        .battlefield(P0, &[SILVANUSS_INVOKER, FOREST])
        .mana(P0, ManaType::Colorless, 9)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let invoker = s.find_on_battlefield(P0, &SILVANUSS_INVOKER).unwrap();
    let land = || vec![Target::Object(forest)];
    let s = resolve_top(&activate(&s, P0, invoker, 0, land(), Payment::from_pool()).unwrap());
    assert!(s.is_creature(forest));
    let s = resolve_top(&cast(&s, P0, &STONE_RAIN, land(), Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let macabre = s.find_in_hand(P0, &MACABRE_RECONSTRUCTION).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(cast_from(&s, P0, macabre, vec![], Payment::from_pool()).is_err());
}

/// Massacre Girl, Known Killer: "Menace", "Creatures you control have
/// wither." and "Whenever a creature an opponent controls dies, if its
/// toughness was less than 1, draw a card."
#[test]
fn massacre_girl_draws_when_a_creature_dies_with_no_toughness() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[MASSACRE_GIRL_KNOWN_KILLER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SLICE_FROM_THE_SHADOWS, MURDER])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Black, 6)
            .build()
    };
    let s = build();
    let girl = s
        .find_on_battlefield(P0, &MASSACRE_GIRL_KNOWN_KILLER)
        .unwrap();
    assert!(s.has_keyword(girl, Keyword::Wither));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Wither), "only yours");
    // Murder: toughness 2 when it died.
    let s2 = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s2.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s2.player(P0).hand.len(), 1, "no draw");
    // -2/-2: toughness 0.
    let s3 = settle(&cast_x(
        &s,
        P0,
        &SLICE_FROM_THE_SHADOWS,
        vec![Target::Object(bears)],
        2,
        Payment::from_pool(),
    ));
    assert!(s3.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s3.player(P0).hand.len(), 2, "drew a card");
}

/// Nightdrinker Moroii: "When this creature enters, you lose 3 life." and
/// "Disguise {B}{B}": turning it face up isn't entering.
#[test]
fn nightdrinker_moroii_costs_three_life_only_when_cast_face_up() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTDRINKER_MOROII])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &NIGHTDRINKER_MOROII,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);

    let s = Scenario::new()
        .hand(P0, &[NIGHTDRINKER_MOROII])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s.find_in_hand(P0, &NIGHTDRINKER_MOROII).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = settle(&act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Outrageous Robbery: "Target opponent exiles the top X cards of their
/// library face down. You may look at and play those cards for as long as
/// they remain exiled. If you cast a spell this way, you may spend mana as
/// though it were mana of any type to cast it."
#[test]
fn outrageous_robbery_lets_you_play_their_exiled_cards_with_any_mana() {
    let s = Scenario::new()
        .hand(P0, &[OUTRAGEOUS_ROBBERY])
        .library(P1, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &OUTRAGEOUS_ROBBERY,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    // You may look at them (and the opponent may not).
    assert!(!s.view_for(P0).object(bears).unwrap().card.unknown);
    assert!(s.view_for(P1).object(bears).unwrap().card.unknown);
    // Red mana pays for the Bears' {1}{G}.
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Persuasive Interrogators: "When this creature enters, investigate." and
/// "Whenever you sacrifice a Clue, target opponent gets two poison
/// counters."
#[test]
fn persuasive_interrogators_poison_when_you_sacrifice_a_clue() {
    let s = Scenario::new()
        .hand(P0, &[PERSUASIVE_INTERROGATORS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &PERSUASIVE_INTERROGATORS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(clues(&s, P0), 1);
    let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
    let i = ability_index(&s, clue, "Draw a card");
    let s = activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).poison(), 2);
}

/// Polygraph Orb: "When this artifact enters, look at the top four cards of
/// your library. Put two of them into your hand and the rest into your
/// graveyard. You lose 2 life." and "{2}, {T}, Collect evidence 3: Each
/// opponent loses 3 life unless they discard a card or sacrifice a
/// creature."
#[test]
fn polygraph_orb_digs_and_squeezes_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[POLYGRAPH_ORB])
        .library(P0, &[FOREST, ISLAND, PLAINS, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &POLYGRAPH_ORB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let top = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, top);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).life, 18);

    // The activated ability: discard, sacrifice, or lose 3 life.
    let build = || {
        Scenario::new()
            .battlefield(P0, &[POLYGRAPH_ORB])
            .graveyard(P0, &[MURDER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[FOREST, ISLAND])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let activate_it = |s: &GameState| {
        let orb = s.find_on_battlefield(P0, &POLYGRAPH_ORB).unwrap();
        let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
        let i = ability_index(s, orb, "Collect evidence 3");
        resolve_top(&activate(s, P0, orb, i, vec![], collecting(vec![murder], false)).unwrap())
    };
    // Declining both: 3 life.
    let s = activate_it(&build());
    let s = option(&s, P1, 2);
    assert_eq!(s.player(P1).life, 17);
    // Discarding a card instead.
    let s = activate_it(&build());
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = option(&s, P1, 0);
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).hand.len(), 1);
    // Or sacrificing a creature.
    let s = activate_it(&build());
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = option(&s, P1, 1);
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Presumed Dead: "Until end of turn, target creature gets +2/+0 and gains
/// 'When this creature dies, return it to the battlefield under its owner's
/// control and suspect it.'"
#[test]
fn presumed_dead_returns_the_creature_suspected() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PRESUMED_DEAD, MURDER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRESUMED_DEAD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(back).unwrap().suspected);
    assert_eq!(s.power(back), Some(2), "a new object: no +2/+0");
}

/// Repeat Offender: "{2}{B}: If this creature is suspected, put a +1/+1
/// counter on it. Otherwise, suspect it."
#[test]
fn repeat_offender_suspects_then_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[REPEAT_OFFENDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let offender = s.find_on_battlefield(P0, &REPEAT_OFFENDER).unwrap();
    let i = ability_index(&s, offender, "suspect it");
    let s = resolve_top(&activate(&s, P0, offender, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(offender).unwrap().suspected);
    assert_eq!(s.power(offender), Some(2));
    let s = resolve_top(&activate(&s, P0, offender, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(offender), Some(3));
}

/// Rot Farm Mortipede: "Whenever one or more creature cards leave your
/// graveyard, this creature gets +1/+0 and gains menace and lifelink until
/// end of turn."
#[test]
fn rot_farm_mortipede_grows_when_a_creature_card_leaves_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ROT_FARM_MORTIPEDE])
        .hand(P0, &[MACABRE_RECONSTRUCTION, MURDER])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let mortipede = s.find_on_battlefield(P0, &ROT_FARM_MORTIPEDE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MACABRE_RECONSTRUCTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mortipede), Some(4));
    assert!(s.has_keyword(mortipede, Keyword::Menace));
    assert!(s.has_keyword(mortipede, Keyword::Lifelink));

    // A noncreature card leaving the graveyard doesn't: Tenth District
    // Hero exiles a Murder to collect evidence.
    let s = Scenario::new()
        .battlefield(P0, &[ROT_FARM_MORTIPEDE, TENTH_DISTRICT_HERO])
        .graveyard(P0, &[MURDER])
        .mana(P0, ManaType::White, 2)
        .build();
    let hero = s.find_on_battlefield(P0, &TENTH_DISTRICT_HERO).unwrap();
    let mortipede = s.find_on_battlefield(P0, &ROT_FARM_MORTIPEDE).unwrap();
    let shock = s.find_in_graveyard(P0, &MURDER).unwrap();
    let i = ability_index(&s, hero, "Human Detective");
    let s = activate(
        &s,
        P0,
        hero,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::CollectEvidence(vec![shock])],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "only the ability itself");
    assert_eq!(s.power(mortipede), Some(3));
}

/// Slice from the Shadows: "This spell can't be countered." and "Target
/// creature gets -X/-X until end of turn."
#[test]
fn slice_from_the_shadows_shrinks_by_x() {
    let s = Scenario::new()
        .hand(P0, &[SLICE_FROM_THE_SHADOWS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SLICE_FROM_THE_SHADOWS,
        vec![Target::Object(giant)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    let s = Scenario::new()
        .hand(P0, &[SLICE_FROM_THE_SHADOWS])
        .hand(P1, &[REASONABLE_DOUBT])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_x(
        &s,
        P0,
        &SLICE_FROM_THE_SHADOWS,
        vec![Target::Object(giant)],
        3,
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &REASONABLE_DOUBT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "not countered"
    );
}

/// Slimy Dualleech: "At the beginning of combat on your turn, target creature
/// you control with power 2 or less gets +1/+0 and gains deathtouch until
/// end of turn."
#[test]
fn slimy_dualleech_boosts_a_small_creature_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIMY_DUALLEECH, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
    });
    assert!(targets_refused(&s, vec![Target::Object(giant)]), "power 3");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// Snarling Gorehound: "Menace" and "Whenever another creature you control
/// with power 2 or less enters, surveil 1."
#[test]
fn snarling_gorehound_surveils_for_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SNARLING_GOREHOUND])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(s.pending.is_none() && s.stack.is_empty(), "power 3");
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Soul Enervation: "Flash", "When this enchantment enters, target creature
/// gets -4/-4 until end of turn." and "Whenever one or more creature cards
/// leave your graveyard, each opponent loses 1 life and you gain 1 life."
#[test]
fn soul_enervation_shrinks_and_drains_when_creatures_leave_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_ENERVATION, MACABRE_RECONSTRUCTION])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 8)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_ENERVATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = settle(&cast(
        &s,
        P0,
        &MACABRE_RECONSTRUCTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Toxin Analysis: "Target creature gains deathtouch and lifelink until end
/// of turn. Investigate."
#[test]
fn toxin_analysis_grants_deathtouch_and_lifelink_and_investigates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TOXIN_ANALYSIS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOXIN_ANALYSIS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert_eq!(clues(&s, P0), 1);
}

/// Undercity Eliminator: "When this creature enters, you may sacrifice an
/// artifact or creature. When you do, exile target creature an opponent
/// controls."
#[test]
fn undercity_eliminator_sacrifices_to_exile() {
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[UNDERCITY_ELIMINATOR])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 5)
            .build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &UNDERCITY_ELIMINATOR,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = choose(&s, P0, if sacrifice { vec![cub] } else { vec![] });
        let s = if sacrifice {
            let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
            assert!(
                targets_refused(
                    &s,
                    vec![Target::Object(
                        s.find_on_battlefield(P0, &UNDERCITY_ELIMINATOR).unwrap()
                    )]
                ),
                "an opponent's creature"
            );
            resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]))
        } else {
            s
        };
        assert_eq!(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
            sacrifice
        );
        assert_eq!(s.find_on_battlefield(P0, &BEAR_CUB).is_none(), sacrifice);
    }
}

/// Unscrupulous Agent: "When this creature enters, target opponent exiles a
/// card from their hand."
#[test]
fn unscrupulous_agent_makes_the_opponent_exile_a_card_of_their_choice() {
    let s = Scenario::new()
        .hand(P0, &[UNSCRUPULOUS_AGENT])
        .hand(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSCRUPULOUS_AGENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.exile.len(), 1);
}

/// Vein Ripper: "Flying", "Ward—Sacrifice a creature." and "Whenever a
/// creature dies, target opponent loses 2 life and you gain 2 life."
#[test]
fn vein_ripper_wards_with_a_sacrifice_and_drains_on_every_death() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[VEIN_RIPPER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let target_it = |s: &GameState| {
        let ripper = s.find_on_battlefield(P0, &VEIN_RIPPER).unwrap();
        resolve_top(&cast(
            s,
            P1,
            &SHOCK,
            vec![Target::Object(ripper)],
            Payment::from_pool(),
        ))
    };
    // Declined: the Shock is countered.
    let s = target_it(&build());
    let s = choose(&s, P1, vec![]);
    assert!(s.stack.is_empty());
    let ripper = s.find_on_battlefield(P0, &VEIN_RIPPER).unwrap();
    assert_eq!(s.object(ripper).unwrap().damage, 0);
    // Paid with the Bears: the Shock resolves, and the creature died.
    let s = target_it(&build());
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    // "Whenever a creature dies": the Bears.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    let ripper = s.find_on_battlefield(P0, &VEIN_RIPPER).unwrap();
    assert_eq!(s.object(ripper).unwrap().damage, 2);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}
