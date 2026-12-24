//! Behaviour tests for the blue Murders at Karlov Manor (MKM) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Bubble Smuggler: "Disguise {5}{U}" and "As this creature is turned face
/// up, put four +1/+1 counters on it."
#[test]
fn bubble_smuggler_gets_four_counters_as_its_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[BUBBLE_SMUGGLER])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let card = s.find_in_hand(P0, &BUBBLE_SMUGGLER).unwrap();
    let disguise = Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise.clone()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise).build(),
    );
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(5)));
}

/// Bubble Smuggler cast face up enters without counters.
#[test]
fn bubble_smuggler_cast_face_up_has_no_counters() {
    let s = Scenario::new()
        .hand(P0, &[BUBBLE_SMUGGLER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUBBLE_SMUGGLER,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &BUBBLE_SMUGGLER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
}

/// Cryptic Coat: "When this Equipment enters, cloak the top card of your
/// library, then attach this Equipment to it": a face-down 2/2 with ward
/// {2}, which the Coat makes 3/2 and unblockable; "{1}{U}: Return this
/// Equipment to its owner's hand."
#[test]
fn cryptic_coat_cloaks_the_top_card_and_equips_it() {
    let s = Scenario::new()
        .hand(P0, &[CRYPTIC_COAT])
        .library(P0, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast(&s, P0, &CRYPTIC_COAT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "its enters trigger");
    let s = resolve_top(&s);
    let coat = s.find_on_battlefield(P0, &CRYPTIC_COAT).unwrap();
    let cloaked = s.object(coat).unwrap().attached_to.expect("attached");
    let o = s.object(cloaked).unwrap();
    assert!(o.face_down && o.card.oracle_id == Some(BEAR_CUB));
    assert!(s.abilities_of(cloaked).contains(&Ability::ward("{2}", 0)));
    assert_eq!((s.power(cloaked), s.toughness(cloaked)), (Some(3), Some(2)));
    assert!(s.cant_be_blocked(cloaked));
    let index = s
        .abilities_of(coat)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, coat, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &CRYPTIC_COAT).is_some());
    assert_eq!((s.power(cloaked), s.toughness(cloaked)), (Some(2), Some(2)));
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

/// Behind the Mask: "you may collect evidence 6 ... target artifact or
/// creature becomes an artifact creature with base power and toughness 4/3.
/// If evidence was collected, it has base power and toughness 1/1 ...
/// instead."
#[test]
fn behind_the_mask_makes_a_4_3_or_with_evidence_a_1_1() {
    let s = Scenario::new()
        .hand(P0, &[BEHIND_THE_MASK])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mask = s.find_in_hand(P0, &BEHIND_THE_MASK).unwrap();
    let plain = resolve_top(&act(
        &s,
        GameAction::cast(P0, mask)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(
        (plain.power(bear), plain.toughness(bear)),
        (Some(4), Some(3))
    );
    let c = plain.characteristics(bear).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.is_creature());
    assert!(
        c.has_subtype("Bear"),
        "it keeps its creature types (205.1b)"
    );
    let evidence = s.player(P0).graveyard.clone();
    let paid = resolve_top(&act(
        &s,
        GameAction::cast(P0, mask)
            .targets(vec![Target::Object(bear)])
            .payment(collecting(evidence, true))
            .build(),
    ));
    assert_eq!((paid.power(bear), paid.toughness(bear)), (Some(1), Some(1)));
    assert!(
        paid.player(P0)
            .graveyard
            .iter()
            .all(|id| { paid.object(*id).unwrap().card.oracle_id == Some(BEHIND_THE_MASK) })
    );
}

/// Crimestopper Sprite: "you may collect evidence 6 ... When this creature
/// enters, tap target creature. If evidence was collected, put a stun
/// counter on it."
#[test]
fn crimestopper_sprite_taps_and_with_evidence_stuns() {
    let run = |collect: bool| {
        let s = Scenario::new()
            .hand(P0, &[CRIMESTOPPER_SPRITE])
            .battlefield(P1, &[BEAR_CUB])
            .graveyard(P0, &[MURDER, MURDER])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let sprite = s.find_in_hand(P0, &CRIMESTOPPER_SPRITE).unwrap();
        let payment = if collect {
            collecting(s.player(P0).graveyard.clone(), true)
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&act(
            &s,
            GameAction::cast(P0, sprite).payment(payment).build(),
        ));
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
        let o = s.object(bear).unwrap();
        (
            o.tapped,
            o.counters.get(&CounterKind::Named("stun".into())).copied(),
        )
    };
    assert_eq!(run(false), (true, None));
    assert_eq!(run(true), (true, Some(1)));
}

/// Forensic Researcher: "{T}: Untap another target permanent you control."
/// and "{T}, Collect evidence 3: Tap target creature you don't control."
#[test]
fn forensic_researcher_untaps_and_collects_evidence_to_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[FORENSIC_RESEARCHER])
        .battlefield_tapped(P0, &[ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[MURDER, SHOCK])
        .build();
    let researcher = s.find_on_battlefield(P0, &FORENSIC_RESEARCHER).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let untap = ability_index(&s, researcher, "Untap another");
    assert!(
        activate(
            &s,
            P0,
            researcher,
            untap,
            vec![Target::Object(researcher)],
            Payment::default()
        )
        .is_err(),
        "another permanent"
    );
    let s1 = resolve_top(
        &activate(
            &s,
            P0,
            researcher,
            untap,
            vec![Target::Object(island)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s1.object(island).unwrap().tapped);
    let tap = ability_index(&s, researcher, "Collect evidence 3");
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    assert!(
        activate(
            &s,
            P0,
            researcher,
            tap,
            vec![Target::Object(bear)],
            collecting(vec![shock], false)
        )
        .is_err(),
        "1 < 3"
    );
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            researcher,
            tap,
            vec![Target::Object(bear)],
            collecting(vec![murder], false),
        )
        .unwrap(),
    );
    assert!(s2.object(bear).unwrap().tapped);
    assert_eq!(s2.player(P0).graveyard, vec![shock]);
}

/// Surveillance Monitor: "When this creature enters, you may collect
/// evidence 4." and "Whenever you collect evidence, create a 1/1 colorless
/// Thopter artifact creature token with flying."
#[test]
fn surveillance_monitor_makes_a_thopter_when_evidence_is_collected() {
    let s = Scenario::new()
        .hand(P0, &[SURVEILLANCE_MONITOR])
        .graveyard(P0, &[MURDER, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SURVEILLANCE_MONITOR,
        vec![],
        Payment::from_pool(),
    )));
    let thopters = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Thopter Token")
            .count()
    };
    let declined = pay(&s, P0, None);
    assert_eq!(thopters(&declined), 0);
    let evidence = s.player(P0).graveyard.clone();
    let paid = resolve_top(&pay(&s, P0, Some(collecting(evidence, false))));
    assert_eq!(thopters(&paid), 1);
}

/// Conspiracy Unraveler: "You may collect evidence 10 rather than pay the
/// mana cost for spells you cast."
#[test]
fn conspiracy_unraveler_casts_spells_by_collecting_evidence() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSPIRACY_UNRAVELER])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[MURDER, MURDER, MURDER, BEAR_CUB])
        .build();
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let evidence = s.player(P0).graveyard.clone();
    let allowed = |cards: Vec<ObjectId>| Payment {
        alternative: Some(AlternativeCost::Allowed),
        additional: vec![AdditionalCost::CollectEvidence(cards)],
        ..Payment::default()
    };
    assert!(
        apply(
            &s,
            GameAction::cast(P0, murder)
                .targets(vec![Target::Object(bear)])
                .payment(allowed(evidence[..3].to_vec()))
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "9 < 10"
    );
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, murder)
            .targets(vec![Target::Object(bear)])
            .payment(allowed(evidence))
            .build(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.exile.len(), 4);
}

/// Forensic Gadgeteer: "Whenever you cast an artifact spell, investigate."
/// and "Activated abilities of artifacts you control cost {1} less to
/// activate. This effect can't reduce the mana in that cost to less than
/// one mana."
#[test]
fn forensic_gadgeteer_investigates_and_makes_clues_cost_one() {
    let s = Scenario::new()
        .battlefield(P0, &[FORENSIC_GADGETEER])
        .hand(P0, &[CRYPTEX])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 2)
        .build();
    let s = cast(&s, P0, &CRYPTEX, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let clue = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Clue Token")
        .map(|o| o.id)
        .expect("investigated");
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let draw = ability_index(&s, clue, "Draw a card");
    let s = resolve_top(&activate(&s, P0, clue, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1, "{{2}} cost {{1}}");
}

/// A {1} instant that does nothing much (gain 1 life).
fn test_instant() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-instant"), "Test Instant", "{1}")
        .spell(vec![], Effect::gain_life(1))
}

/// Case of the Ransacked Lab: "Instant and sorcery spells you cast cost {1}
/// less to cast. To solve — You've cast four or more instant and sorcery
/// spells this turn. Solved — Whenever you cast an instant or sorcery
/// spell, draw a card." Four {1} instants cost nothing; three don't solve
/// it, four do; unsolved, casting draws nothing.
#[test]
fn case_of_the_ransacked_lab_discounts_and_solves_after_four_spells() {
    let run = |n: usize| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_RANSACKED_LAB])
            .unknown_library(P0, 5);
        for _ in 0..n {
            sc = sc.card_in_hand(P0, test_instant());
        }
        let mut s = sc.build();
        for _ in 0..n {
            let card = s.find_in_hand_named(P0, "Test Instant").unwrap();
            s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
            assert_eq!(s.stack.len(), 1, "no draw trigger while unsolved");
            s = resolve_top(&s);
        }
        assert_eq!(s.player(P0).life, 20 + n as i32);
        let case = s
            .find_on_battlefield(P0, &CASE_OF_THE_RANSACKED_LAB)
            .unwrap();
        is_solved(&through_end_step(&s), case)
    };
    assert!(!run(3));
    assert!(run(4));
}

/// Case of the Ransacked Lab, solved: casting an instant draws a card.
#[test]
fn case_of_the_ransacked_lab_draws_once_solved() {
    let s = Scenario::new()
        .battlefield(P0, &[CASE_OF_THE_RANSACKED_LAB])
        .solved(P0, &CASE_OF_THE_RANSACKED_LAB)
        .card_in_hand(P0, test_instant())
        .unknown_library(P0, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Instant").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the draw trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Case of the Filched Falcon: "When this Case enters, investigate. To
/// solve — You control three or more artifacts." Its Clue and two Sol
/// Rings solve it; the Clue alone doesn't.
#[test]
fn case_of_the_filched_falcon_investigates_and_solves_with_three_artifacts() {
    let run = |rings: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[CASE_OF_THE_FILCHED_FALCON])
            .battlefield(P0, rings)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = cast(
            &s,
            P0,
            &CASE_OF_THE_FILCHED_FALCON,
            vec![],
            Payment::from_pool(),
        );
        let s = resolve_top(&resolve_top(&s));
        assert!(s.find_on_battlefield_named(P0, "Clue Token").is_some());
        let case = s
            .find_on_battlefield(P0, &CASE_OF_THE_FILCHED_FALCON)
            .unwrap();
        is_solved(&through_end_step(&s), case)
    };
    assert!(!run(&[]));
    assert!(run(&[SOL_RING, SOL_RING]));
}

/// Case of the Filched Falcon: "Solved — {2}{U}, Sacrifice this Case: Put
/// four +1/+1 counters on target noncreature artifact. It becomes a 0/0
/// Bird creature with flying in addition to its other types." Only once
/// solved, and not on an artifact creature; the Sol Ring becomes a 4/4
/// flier for good.
#[test]
fn case_of_the_filched_falcon_animates_a_noncreature_artifact_once_solved() {
    let build = |solved: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_FILCHED_FALCON, SOL_RING, ORNITHOPTER])
            .mana(P0, ManaType::Blue, 3);
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_FILCHED_FALCON);
        }
        sc.build()
    };
    let s = build(false);
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_FILCHED_FALCON)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, case, "Put four +1/+1 counters");
    assert!(
        activate(
            &s,
            P0,
            case,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = build(true);
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_FILCHED_FALCON)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    assert!(
        activate(
            &s,
            P0,
            case,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool()
        )
        .is_err(),
        "Ornithopter is a creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            case,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let chars = s.characteristics(ring).unwrap();
    assert!(chars.is_creature() && chars.has_type(CardType::Artifact));
    assert!(chars.has_subtype("Bird"));
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(4), Some(4)));
    assert!(s.has_keyword(ring, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.characteristics(ring).unwrap().is_creature(), "no end");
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

/// Resolves everything on the stack (stopping at a decision).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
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

/// Agency Outfitter: "When this creature enters, you may search your
/// graveyard, hand and/or library for a card named Magnifying Glass and/or
/// a card named Thinking Cap and put them onto the battlefield. If you
/// search your library this way, shuffle."
#[test]
fn agency_outfitter_fetches_the_two_artifacts_from_any_zone() {
    // A {0} instant putting both from the hand on top of the library.
    let stash = CardDefinition::instant(OracleId::new("test-stash"), "Test Stash", "{0}").spell(
        vec![],
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::card_in_hand().any_of(vec![
                ObjectFilter::card_in_hand().named("Magnifying Glass"),
                ObjectFilter::card_in_hand().named("Thinking Cap"),
            ])),
            position: LibraryPosition::Top,
        },
    );
    let s = Scenario::new()
        .hand(P0, &[AGENCY_OUTFITTER])
        .hand(P0, &[MAGNIFYING_GLASS])
        .hand(P0, &[THINKING_CAP])
        .card_in_hand(P0, stash)
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let stash = s.find_in_hand_named(P0, "Test Stash").unwrap();
    let s = resolve_top(&cast_from(&s, P0, stash, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).library.len(), 3);
    let s = resolve_all(&cast(
        &s,
        P0,
        &AGENCY_OUTFITTER,
        vec![],
        Payment::from_pool(),
    ));
    // "You may": yes, then the library alone (the third zone).
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 2);
    let found: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name != "Forest")
        .collect();
    assert_eq!(found.len(), 2);
    let s = choose(&s, P0, found);
    assert!(
        s.find_on_battlefield_named(P0, "Magnifying Glass")
            .is_some()
    );
    assert!(s.find_on_battlefield_named(P0, "Thinking Cap").is_some());
    assert_eq!(s.player(P0).library.len(), 1);

    // The hand and the graveyard, no library (nothing to shuffle), one
    // each; and declining ("you may") leaves everything where it is.
    for decline in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[AGENCY_OUTFITTER])
            .hand(P0, &[THINKING_CAP])
            .graveyard(P0, &[MAGNIFYING_GLASS])
            .mana(P0, ManaType::Blue, 6)
            .build();
        let s = resolve_all(&cast(
            &s,
            P0,
            &AGENCY_OUTFITTER,
            vec![],
            Payment::from_pool(),
        ));
        if decline {
            let s = option(&s, P0, 0);
            assert!(s.find_on_battlefield_named(P0, "Thinking Cap").is_none());
            assert!(s.find_in_hand_named(P0, "Thinking Cap").is_some());
            continue;
        }
        let s = option(&s, P0, 1);
        let s = option(&s, P0, 3);
        let both = [
            s.find_in_hand_named(P0, "Thinking Cap").unwrap(),
            s.find_in_graveyard_named(P0, "Magnifying Glass").unwrap(),
        ];
        let s = choose(&s, P0, both.to_vec());
        assert!(
            s.find_on_battlefield_named(P0, "Magnifying Glass")
                .is_some()
        );
        assert!(s.find_on_battlefield_named(P0, "Thinking Cap").is_some());
    }
}

/// Benthic Criminologists: "Whenever this creature enters or attacks, you
/// may sacrifice an artifact. If you do, draw a card."
#[test]
fn benthic_criminologists_sacrifice_an_artifact_to_draw() {
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[BENTHIC_CRIMINOLOGISTS])
            .battlefield(P0, &[CRYPTIC_COAT])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, 5)
            .build();
        let coat = s.find_on_battlefield(P0, &CRYPTIC_COAT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BENTHIC_CRIMINOLOGISTS,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = choose(&s, P0, if sacrifice { vec![coat] } else { vec![] });
        let s = resolve_all(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &CRYPTIC_COAT).is_none(),
            sacrifice
        );
        assert_eq!(s.player(P0).hand.len(), usize::from(sacrifice));
    }
}

/// Burden of Proof: "Enchanted creature gets +2/+2 as long as it's a
/// Detective you control. Otherwise, it has base power and toughness 1/1
/// and can't block Detectives."
#[test]
fn burden_of_proof_buffs_your_detectives_and_shrinks_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[BURDEN_OF_PROOF, BURDEN_OF_PROOF])
        .battlefield(P0, &[FORENSIC_RESEARCHER])
        .battlefield(P1, &[FORENSIC_RESEARCHER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &FORENSIC_RESEARCHER).unwrap();
    let theirs = s.find_on_battlefield(P1, &FORENSIC_RESEARCHER).unwrap();
    let on = |s: &GameState, id| {
        resolve_top(&cast(
            s,
            P0,
            &BURDEN_OF_PROOF,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let s = on(&s, mine);
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(5)));
    // An opponent's Detective isn't "a Detective you control".
    let s = on(&s, theirs);
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(1)));

    // A creature that can't block Detectives still blocks other creatures.
    let s = Scenario::new()
        .hand(P0, &[BURDEN_OF_PROOF])
        .step(Step::PrecombatMain)
        .battlefield(P0, &[FORENSIC_RESEARCHER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let researcher = s.find_on_battlefield(P0, &FORENSIC_RESEARCHER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURDEN_OF_PROOF,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[researcher, cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block_it = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block_it(researcher).is_err(), "can't block a Detective");
    assert!(block_it(cub).is_ok());
}

/// Candlestick: "Equipped creature gets +1/+1 and has 'Whenever this
/// creature attacks, surveil 2.'", "{2}, Sacrifice this Equipment: Draw a
/// card." and "Equip {2}"
#[test]
fn candlestick_equips_surveils_on_attack_and_draws_as_a_clue() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CANDLESTICK, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[CANDLESTICK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let candlestick = s.find_on_battlefield(P0, &CANDLESTICK).unwrap();
    assert!(s.characteristics(candlestick).unwrap().has_subtype("Clue"));
    let i = ability_index(&s, candlestick, "Draw a card");
    let s = resolve_top(&activate(&s, P0, candlestick, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Cold Case Cracker: "When this creature dies, investigate."
#[test]
fn cold_case_cracker_investigates_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[COLD_CASE_CRACKER])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cracker = s.find_on_battlefield(P0, &COLD_CASE_CRACKER).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cracker)],
        Payment::from_pool(),
    ));
    assert_eq!(clues(&s, P0), 1);
}

/// Coveted Falcon: "Whenever this creature attacks, gain control of target
/// permanent you own but don't control."
#[test]
fn coveted_falcon_takes_back_a_permanent_you_own() {
    let s = Scenario::new()
        .battlefield(P0, &[COVETED_FALCON, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let falcon = s.find_on_battlefield(P0, &COVETED_FALCON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = give_away(&s, P0, bears);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[falcon], P1);
    assert!(
        targets_refused(&s, vec![Target::Object(falcon)]),
        "you control it"
    );
    assert!(
        targets_refused(&s, vec![Target::Object(cub)]),
        "you don't own it"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.object(bears).unwrap().controller, P0);
}

/// Coveted Falcon: "Disguise {1}{U}" and "When this creature is turned face
/// up, target opponent gains control of any number of target permanents you
/// control. Draw a card for each one they gained control of this way."
#[test]
fn coveted_falcon_gives_permanents_away_for_cards() {
    for given in [1usize, 2] {
        let s = Scenario::new()
            .hand(P0, &[COVETED_FALCON])
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
            .library(P0, &[FOREST, ISLAND, PLAINS])
            .mana(P0, ManaType::Blue, 5)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let card = s.find_in_hand(P0, &COVETED_FALCON).unwrap();
        let s = resolve_top(&act(
            &s,
            GameAction::cast(P0, card).payment(disguise()).build(),
        ));
        let id = *s.battlefield.last().unwrap();
        let s = act(
            &s,
            GameAction::turn_face_up(P0, id).payment(disguise()).build(),
        );
        let mut targets = vec![Target::Player(P1), Target::Object(bears)];
        if given == 2 {
            targets.push(Target::Object(cub));
        }
        let s = resolve_top(&choose_targets(&s, P0, targets));
        assert_eq!(s.object(bears).unwrap().controller, P1);
        assert_eq!(
            s.object(cub).unwrap().controller,
            if given == 2 { P1 } else { P0 }
        );
        assert_eq!(s.player(P0).hand.len(), given);
    }
}

/// Curious Inquiry: "Enchanted creature gets +1/+1 and has 'Whenever this
/// creature deals combat damage to a player, investigate.'"
#[test]
fn curious_inquiry_investigates_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[CURIOUS_INQUIRY])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURIOUS_INQUIRY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    // The unenchanted Bear Cub investigates nothing.
    let s2 = hit_unblocked(&s, cub);
    assert!(s2.stack.is_empty());
    let s = hit_unblocked(&s, bears);
    let s = resolve_top(&s);
    assert_eq!(clues(&s, P0), 1);
    assert_eq!(s.player(P1).life, 17);
}

/// Deduce: "Draw a card. Investigate."
#[test]
fn deduce_draws_and_investigates() {
    let s = Scenario::new()
        .hand(P0, &[DEDUCE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEDUCE, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(clues(&s, P0), 1);
}

/// Dramatic Accusation: "When this Aura enters, tap enchanted creature.",
/// "Enchanted creature doesn't untap during its controller's untap step."
/// and "{U}{U}: Shuffle enchanted creature into its owner's library."
#[test]
fn dramatic_accusation_taps_locks_and_shuffles_away() {
    let s = Scenario::new()
        .hand(P0, &[DRAMATIC_ACCUSATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &DRAMATIC_ACCUSATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    // Through the opponent's untap step: still tapped.
    let locked = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(locked.object(bears).unwrap().tapped);
    let aura = s.find_on_battlefield(P0, &DRAMATIC_ACCUSATION).unwrap();
    let i = ability_index(&s, aura, "Shuffle enchanted creature");
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Eliminate the Impossible: "Investigate. Creatures your opponents control
/// get -2/-0 until end of turn. If any of them are suspected, they're no
/// longer suspected."
#[test]
fn eliminate_the_impossible_shrinks_and_unsuspects_their_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ELIMINATE_THE_IMPOSSIBLE])
        .card_in_hand(P0, suspect_spell("suspect-a"))
        .card_in_hand(P0, suspect_spell("suspect-b"))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-a"),
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-b"),
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).unwrap().suspected);
    assert!(s.object(mine).unwrap().suspected);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELIMINATE_THE_IMPOSSIBLE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(1));
    assert_eq!(s.power(cub), Some(0));
    assert_eq!(s.power(mine), Some(2));
    assert!(!s.object(giant).unwrap().suspected);
    assert!(s.object(mine).unwrap().suspected, "only theirs");
    assert_eq!(clues(&s, P0), 1);
}

/// Exit Specialist: "This creature can't be blocked by creatures with power
/// 3 or greater.", "Disguise {1}{U}" and "When this creature is turned face
/// up, return another target creature to its owner's hand."
#[test]
fn exit_specialist_evades_big_creatures_and_bounces_when_turned_up() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EXIT_SPECIALIST])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let specialist = s.find_on_battlefield(P0, &EXIT_SPECIALIST).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[specialist], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block_with = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: specialist,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block_with(giant).is_err(), "power 3");
    assert!(block_with(bears).is_ok());

    let s = Scenario::new()
        .hand(P0, &[EXIT_SPECIALIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &EXIT_SPECIALIST).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    assert!(
        targets_refused(&s, vec![Target::Object(id)]),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Fae Flight: "Flash", "When this Aura enters, enchanted creature gains
/// hexproof until end of turn." and "Enchanted creature gets +1/+0 and has
/// flying."
#[test]
fn fae_flight_gives_flying_and_temporary_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[FAE_FLIGHT])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &FAE_FLIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "hexproof"
    );
}

/// Furtive Courier: "This creature can't be blocked as long as you've
/// sacrificed an artifact this turn." and "Whenever this creature attacks,
/// draw a card, then discard a card."
#[test]
fn furtive_courier_is_unblockable_after_an_artifact_sacrifice_and_loots() {
    let run = |sacrifice: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[FURTIVE_COURIER, CANDLESTICK])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[PLAINS])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let candlestick = s.find_on_battlefield(P0, &CANDLESTICK).unwrap();
        let courier = s.find_on_battlefield(P0, &FURTIVE_COURIER).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let mut s = s;
        if sacrifice {
            let i = ability_index(&s, candlestick, "Draw a card");
            s = resolve_top(
                &activate(&s, P0, candlestick, i, vec![], Payment::from_pool()).unwrap(),
            );
        }
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[courier], P1);
        // The loot: draw a card, then discard a card.
        let s = resolve_top(&s);
        let drawn = s.player(P0).hand.clone();
        let s = choose(&s, P0, vec![*drawn.last().unwrap()]);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: courier,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(run(false), "blockable");
    assert!(!run(true), "unblockable after sacrificing an artifact");
}

/// Hotshot Investigators: "If you controlled it" is control, not ownership:
/// your creature an opponent controls returns to your hand without a Clue.
#[test]
fn hotshot_investigators_investigate_for_control_not_ownership() {
    let s = Scenario::new()
        .hand(P0, &[HOTSHOT_INVESTIGATORS, HARMLESS_OFFERING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = give_away(&s, P0, bears);
    let s = Scenario::new().mana(P0, ManaType::Blue, 6).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOTSHOT_INVESTIGATORS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(clues(&s, P0), 0, "P1 controlled it");
}

/// Hotshot Investigators: "When this creature enters, return up to one other
/// target creature to its owner's hand. If you controlled it, investigate."
#[test]
fn hotshot_investigators_bounce_and_investigate_only_for_your_creature() {
    for (mine, expected) in [(true, 1), (false, 0)] {
        let s = Scenario::new()
            .hand(P0, &[HOTSHOT_INVESTIGATORS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 6)
            .build();
        let target = if mine {
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()
        } else {
            s.find_on_battlefield(P1, &BEAR_CUB).unwrap()
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &HOTSHOT_INVESTIGATORS,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
        assert_eq!(clues(&s, P0), expected);
        let (owner, card) = if mine {
            (P0, GRIZZLY_BEARS)
        } else {
            (P1, BEAR_CUB)
        };
        assert!(s.find_in_hand(owner, &card).is_some());
    }
    // No target at all: nothing happens, no Clue.
    let s = Scenario::new()
        .hand(P0, &[HOTSHOT_INVESTIGATORS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &HOTSHOT_INVESTIGATORS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(clues(&s, P0), 0);
}

/// Intrude on the Mind: "Reveal the top five cards of your library and
/// separate them into two piles. An opponent chooses one of those piles.
/// Put that pile into your hand and the other into your graveyard. Create a
/// 0/0 colorless Thopter artifact creature token with flying, then put a
/// +1/+1 counter on it for each card put into your graveyard this way."
#[test]
fn intrude_on_the_mind_splits_piles_and_sizes_the_thopter() {
    let s = Scenario::new()
        .hand(P0, &[INTRUDE_ON_THE_MIND])
        .library(P0, &[FOREST, ISLAND, MURDER, SHOCK, GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTRUDE_ON_THE_MIND,
        vec![],
        Payment::from_pool(),
    ));
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice:
                EffectChoice::SeparatePiles {
                    cards, chooser: P1, ..
                },
            ..
        }) => cards.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(looked.len(), 5);
    // One card in the first pile, four in the second; the opponent takes
    // the first for your hand.
    let s = choose(&s, P0, looked[..1].to_vec());
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(4), Some(4)));
    assert!(s.has_keyword(thopter, Keyword::Flying));
}

/// Jaded Analyst: "Defender" and "Whenever you draw your second card each
/// turn, this creature loses defender and gains vigilance until end of
/// turn."
#[test]
fn jaded_analyst_loses_defender_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[JADED_ANALYST])
        .hand(P0, &[DEDUCE, DEDUCE])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let analyst = s.find_on_battlefield(P0, &JADED_ANALYST).unwrap();
    let s = resolve_all(&cast(&s, P0, &DEDUCE, vec![], Payment::from_pool()));
    assert!(s.has_keyword(analyst, Keyword::Defender), "one draw");
    assert!(!s.has_keyword(analyst, Keyword::Vigilance));
    let s = resolve_all(&cast(&s, P0, &DEDUCE, vec![], Payment::from_pool()));
    assert!(!s.has_keyword(analyst, Keyword::Defender));
    assert!(s.has_keyword(analyst, Keyword::Vigilance));
}

/// Living Conundrum: "Hexproof", "If you would draw a card while your
/// library has no cards in it, skip that draw instead." and "As long as
/// there are no cards in your library, this creature has base power and
/// toughness 10/10 and has flying and vigilance."
#[test]
fn living_conundrum_skips_empty_draws_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_CONUNDRUM])
        .hand(P0, &[DEDUCE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let conundrum = s.find_on_battlefield(P0, &LIVING_CONUNDRUM).unwrap();
    assert_eq!(
        (s.power(conundrum), s.toughness(conundrum)),
        (Some(2), Some(5))
    );
    assert!(!s.has_keyword(conundrum, Keyword::Flying));
    let s = resolve_all(&cast(&s, P0, &DEDUCE, vec![], Payment::from_pool()));
    // The one card was drawn; the library is empty now.
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(
        (s.power(conundrum), s.toughness(conundrum)),
        (Some(10), Some(10))
    );
    assert!(s.has_keyword(conundrum, Keyword::Flying));
    assert!(s.has_keyword(conundrum, Keyword::Vigilance));

    // Drawing from the empty library is skipped: no loss.
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_CONUNDRUM])
        .hand(P0, &[DEDUCE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_all(&cast(&s, P0, &DEDUCE, vec![], Payment::from_pool()));
    assert_eq!(s.status, GameStatus::InProgress);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Lost in the Maze: "Flash", "When this enchantment enters, tap X target
/// creatures. Put a stun counter on each of those creatures you don't
/// control." and "Tapped creatures you control have hexproof."
#[test]
fn lost_in_the_maze_taps_x_creatures_and_stuns_the_opponents() {
    let s = Scenario::new()
        .hand(P0, &[LOST_IN_THE_MAZE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &LOST_IN_THE_MAZE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(
        targets_refused(&s, vec![Target::Object(cub)]),
        "X is 2: two targets"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(cub), Target::Object(bears)],
    ));
    let stun = |id| {
        s.object(id)
            .unwrap()
            .counter(&CounterKind::Named("stun".into()))
    };
    assert!(s.object(cub).unwrap().tapped && s.object(bears).unwrap().tapped);
    assert!(!s.object(giant).unwrap().tapped);
    assert_eq!((stun(cub), stun(bears)), (0, 1));
    assert!(s.has_keyword(cub, Keyword::Hexproof), "tapped, yours");
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
}

/// Mistway Spy: "Flying", "Disguise {1}{U}" and "When this creature is
/// turned face up, until end of turn, whenever a creature you control deals
/// combat damage to a player, investigate."
#[test]
fn mistway_spy_investigates_on_combat_damage_after_turning_up() {
    let s = Scenario::new()
        .hand(P0, &[MISTWAY_SPY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &MISTWAY_SPY).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    let s = resolve_top(&s);
    let s = hit_unblocked(&s, bears);
    let s = resolve_top(&s);
    assert_eq!(clues(&s, P0), 1);

    // Without turning it up, nothing investigates.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, MISTWAY_SPY])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = hit_unblocked(&s, bears);
    assert!(s.stack.is_empty());
}

/// Out Cold cast with no target ("up to two") still investigates.
#[test]
fn out_cold_with_no_target_investigates() {
    let s = Scenario::new()
        .hand(P0, &[OUT_COLD])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &OUT_COLD, vec![], Payment::from_pool()));
    assert_eq!(clues(&s, P0), 1);
}

/// Out Cold: "This spell can't be countered.", "Tap up to two target
/// creatures and put a stun counter on each of them. Investigate."
#[test]
fn out_cold_taps_stuns_investigates_and_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[OUT_COLD])
        .hand(P1, &[REASONABLE_DOUBT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &OUT_COLD,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    );
    let out_cold = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &REASONABLE_DOUBT,
        vec![Target::Object(out_cold)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = resolve_all(&s);
    let stun = |id| {
        s.object(id)
            .unwrap()
            .counter(&CounterKind::Named("stun".into()))
    };
    assert!(s.object(bears).unwrap().tapped && s.object(giant).unwrap().tapped);
    assert_eq!((stun(bears), stun(giant)), (1, 1));
    assert_eq!(clues(&s, P0), 1);
}

/// Proft's Eidetic Memory: "When Proft's Eidetic Memory enters, draw a
/// card.", "You have no maximum hand size." and "At the beginning of combat
/// on your turn, if you've drawn more than one card this turn, put X +1/+1
/// counters on target creature you control, where X is the number of cards
/// you've drawn this turn minus one."
#[test]
fn profts_eidetic_memory_draws_and_counts_this_turns_extra_draws() {
    let run = |extra_draws: usize| {
        let s = Scenario::new()
            .hand(P0, &[PROFTS_EIDETIC_MEMORY])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, ISLAND, PLAINS, MOUNTAIN, SWAMP])
            .mana(P0, ManaType::Blue, 2 + 2 * extra_draws as u32)
            .build();
        let mut s = resolve_all(&cast(
            &s,
            P0,
            &PROFTS_EIDETIC_MEMORY,
            vec![],
            Payment::from_pool(),
        ));
        for _ in 0..extra_draws {
            let s2 = Scenario::new().hand(P0, &[DEDUCE]).add_to(&s);
            s = resolve_all(&cast(&s2, P0, &DEDUCE, vec![], Payment::from_pool()));
        }
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
                || !s.stack.is_empty()
                || s.turn.step == Step::DeclareAttackers
        });
        (s, bears)
    };
    // One card drawn (the enters trigger): no counters, no trigger.
    let (s, _) = run(0);
    assert!(s.stack.is_empty());
    // Three cards drawn this turn: two counters.
    let (s, bears) = run(2);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
}

/// Proft's Eidetic Memory: "You have no maximum hand size."
#[test]
fn profts_eidetic_memory_removes_the_hand_size_limit() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFTS_EIDETIC_MEMORY])
        .unknown_hand(P0, 9)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    // No discard decision at the cleanup step.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.player(P0).hand.len(), 9);
}

/// Projektor Inspector: "Whenever this creature or another Detective you
/// control enters and whenever a Detective you control is turned face up,
/// you may draw a card. If you do, discard a card."
#[test]
fn projektor_inspector_loots_for_detectives() {
    let s = Scenario::new()
        .hand(
            P0,
            &[PROJEKTOR_INSPECTOR, FORENSIC_RESEARCHER, GRIZZLY_BEARS],
        )
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROJEKTOR_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let drawn = *s.player(P0).hand.last().unwrap();
    let s = choose(&s, P0, vec![drawn]);
    assert_eq!(s.player(P0).graveyard.len(), 1);

    // Another Detective entering triggers it; declining does nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORENSIC_RESEARCHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).graveyard.len(), 1);

    // A Bear isn't a Detective.
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Reasonable Doubt: "Counter target spell unless its controller pays {2}.
/// Suspect up to one target creature."
#[test]
fn reasonable_doubt_counters_unless_paid_and_suspects() {
    for pays in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[REASONABLE_DOUBT, SHOCK])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Red, 3)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![],
                ..Payment::from_pool()
            },
        );
        let shock = spell_at(&s, 0);
        let s = cast(
            &s,
            P0,
            &REASONABLE_DOUBT,
            vec![Target::Object(shock), Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if pays {
            pay(&s, P0, Some(Payment::from_pool()))
        } else {
            pay(&s, P0, None)
        };
        assert!(s.object(bears).unwrap().suspected);
        assert_eq!(s.stack.len(), usize::from(pays));
        let s = resolve_all(&s);
        assert_eq!(s.player(P1).life, if pays { 18 } else { 20 });
    }
}

/// Reenact the Crime: "Exile target nonland card in a graveyard that was
/// put there from anywhere this turn. Copy it. You may cast the copy
/// without paying its mana cost."
#[test]
fn reenact_the_crime_copies_a_card_put_into_a_graveyard_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[REENACT_THE_CRIME])
        .graveyard_this_turn(P1, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    for bad in [forest, giant] {
        assert!(
            try_cast(
                &s,
                P0,
                &REENACT_THE_CRIME,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "a land, or put there before this turn"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &REENACT_THE_CRIME,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected a cast-copy decision, got {other:?}"),
    };
    let s = resolve_top(&cast_from(&s, P0, copy, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none(), "exiled");
}

/// Steamcore Scholar: "When this creature enters, draw two cards. Then
/// discard two cards unless you discard an instant or sorcery card or a
/// creature card with flying."
#[test]
fn steamcore_scholar_discards_one_good_card_or_two() {
    let play = |library: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[STEAMCORE_SCHOLAR])
            .library(P0, library)
            .mana(P0, ManaType::Blue, 3)
            .build();
        resolve_all(&cast(
            &s,
            P0,
            &STEAMCORE_SCHOLAR,
            vec![],
            Payment::from_pool(),
        ))
    };
    // An instant: discarding it alone is enough.
    let s = play(&[MURDER, FOREST]);
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let s = choose(&s, P0, vec![murder]);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Or decline and discard two.
    let s = play(&[MURDER, FOREST]);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 0);
    // A creature with flying qualifies; one without doesn't.
    let s = play(&[GRIZZLY_BEARS, WIND_DRAKE]);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let drake = s.find_in_hand(P0, &WIND_DRAKE).unwrap();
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
    let s = choose(&s, P0, vec![drake]);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Nothing qualifying: two discards at once.
    let s = play(&[FOREST, ISLAND]);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Sudden Setback: "The owner of target spell or nonland permanent puts it
/// on their choice of the top or bottom of their library."
#[test]
fn sudden_setback_lets_the_owner_choose_top_or_bottom() {
    for bottom in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[SUDDEN_SETBACK, SHOCK])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P1, &[FOREST, ISLAND])
            .mana(P0, ManaType::Blue, 4)
            .mana(P0, ManaType::Red, 1)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SUDDEN_SETBACK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = option(&s, P1, usize::from(bottom));
        assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
        let lib = &s.player(P1).library;
        let at = if bottom { lib.len() - 1 } else { 0 };
        assert_eq!(s.object(lib[at]).unwrap().card.name, "Grizzly Bears");
    }
    // A spell on the stack.
    let s = Scenario::new()
        .hand(P0, &[SUDDEN_SETBACK, SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUDDEN_SETBACK,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20, "the Shock never resolved");
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Shock"
    );
}

/// Unauthorized Exit: "Return target nonland permanent to its owner's hand.
/// Surveil 1."
#[test]
fn unauthorized_exit_bounces_a_nonland_permanent_and_surveils() {
    let s = Scenario::new()
        .hand(P0, &[UNAUTHORIZED_EXIT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .library(P0, &[ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &UNAUTHORIZED_EXIT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNAUTHORIZED_EXIT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 2, "the spell and the card");
}
