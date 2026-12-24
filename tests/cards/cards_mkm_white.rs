//! Behaviour tests for the white Murders at Karlov Manor (MKM) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Defenestrated Phantom: "Disguise {4}{W}": cast face down for {3} as a 2/2
/// with ward {2}, turned face up for {4}{W} into a 4/3 flier.
#[test]
fn defenestrated_phantom_is_cast_disguised_and_turned_up_for_its_disguise_cost() {
    let s = Scenario::new()
        .hand(P0, &[DEFENESTRATED_PHANTOM])
        .mana(P0, ManaType::White, 8)
        .build();
    let card = s.find_in_hand(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = act(&s, GameAction::cast(P0, card).payment(disguise()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert_eq!(s.abilities_of(id), vec![Ability::ward("{2}", 0)]);
    assert!(!s.has_keyword(id, Keyword::Flying));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(3)));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.player(P0).mana_pool.is_empty(), "{{3}} then {{4}}{{W}}");
}

/// Aurelia's Vindicator: "Disguise {X}{3}{W}", "When this creature is turned
/// face up, exile up to X other target creatures from the battlefield
/// and/or creature cards from graveyards." and "When this creature leaves
/// the battlefield, return the exiled cards to their owners' hands."
#[test]
fn aurelias_vindicator_exiles_up_to_x_and_returns_them_when_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[AURELIAS_VINDICATOR, MURDER])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 9)
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_hand(P0, &AURELIAS_VINDICATOR).unwrap();
    let disguise = Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise.clone()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let dead = s.player(P1).graveyard[0];
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(disguise)
            .x(2)
            .build(),
    );
    let three = vec![
        Target::Object(cub),
        Target::Object(dead),
        Target::Object(bears),
    ];
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: three
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to X = 2"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(cub), Target::Object(dead)],
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 2);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(id)],
        Payment::from_pool(),
    )));
    assert!(s.exile.is_empty());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Case File Auditor: "When this creature enters and whenever you solve a
/// Case, look at the top six cards of your library. You may reveal an
/// enchantment card from among them and put it into your hand. Put the
/// rest on the bottom of your library in a random order."
#[test]
fn case_file_auditor_digs_for_an_enchantment_on_entering_and_solving() {
    let s = Scenario::new()
        .hand(P0, &[CASE_FILE_AUDITOR])
        .library(P0, &[FOREST, CASE_OF_THE_UNEATEN_FEAST, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CASE_FILE_AUDITOR,
        vec![],
        Payment::from_pool(),
    )));
    let feast = find_in_library(&s, P0, &CASE_OF_THE_UNEATEN_FEAST).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not an enchantment"
    );
    let s = choose(&s, P0, vec![feast]);
    assert!(s.find_in_hand(P0, &CASE_OF_THE_UNEATEN_FEAST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);

    // Solving a Case triggers it too.
    let s = Scenario::new()
        .battlefield(P0, &[CASE_FILE_AUDITOR, CASE_OF_THE_PILFERED_PROOF])
        .battlefield(P0, &[FORENSIC_RESEARCHER, TUNNEL_SURVEYOR])
        .library(P0, &[CASE_OF_THE_UNEATEN_FEAST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "solving a Case triggered the Auditor");
    let s = resolve_top(&s);
    let feast = find_in_library(&s, P0, &CASE_OF_THE_UNEATEN_FEAST).unwrap();
    let s = choose(&s, P0, vec![feast]);
    assert!(s.find_in_hand(P0, &CASE_OF_THE_UNEATEN_FEAST).is_some());
}

/// Case File Auditor: "You may spend mana as though it were mana of any
/// color to cast Case spells." Red mana pays Case of the Uneaten Feast's
/// {W}, not a Bear's {1}{G}.
#[test]
fn case_file_auditor_lets_any_mana_cast_cases() {
    let s = Scenario::new()
        .battlefield(P0, &[CASE_FILE_AUDITOR])
        .hand(P0, &[CASE_OF_THE_UNEATEN_FEAST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &CASE_OF_THE_UNEATEN_FEAST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &CASE_OF_THE_UNEATEN_FEAST)
            .is_some()
    );
}

/// Case of the Gateway Express: "When this Case enters, choose target
/// creature you don't control. Each creature you control deals 1 damage to
/// that creature." Three creatures deal 1 each: a 3/3 dies, each creature a
/// separate source.
#[test]
fn case_of_the_gateway_express_has_each_creature_deal_1_damage() {
    let s = Scenario::new()
        .hand(P0, &[CASE_OF_THE_GATEWAY_EXPRESS])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CASE_OF_THE_GATEWAY_EXPRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let sources: std::collections::BTreeSet<ObjectId> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DamageDealt { source, .. } => Some(*source),
            _ => None,
        })
        .collect();
    assert_eq!(sources.len(), 3);
}

/// Case of the Gateway Express: "To solve — Three or more creatures
/// attacked this turn. Solved — Creatures you control get +1/+0." Two
/// attackers don't solve it, three do; solved, creatures get +1/+0.
#[test]
fn case_of_the_gateway_express_solves_after_three_attackers() {
    let run = |attackers: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CASE_OF_THE_GATEWAY_EXPRESS])
            .battlefield(P0, attackers)
            .build();
        let ids: Vec<ObjectId> = attackers
            .iter()
            .flat_map(|c| s.find_all_on_battlefield(P0, c))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let s = attack(&s, P0, &ids, P1);
        let case = s
            .find_on_battlefield(P0, &CASE_OF_THE_GATEWAY_EXPRESS)
            .unwrap();
        let s = through_end_step(&s);
        (is_solved(&s, case), s)
    };
    assert!(!run(&[GRIZZLY_BEARS, BEAR_CUB]).0);
    let (solved, s) = run(&[GRIZZLY_BEARS, BEAR_CUB, SAVANNAH_LIONS]);
    assert!(solved);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
}

/// Case of the Pilfered Proof: "Whenever a Detective you control enters or
/// is turned face up, put a +1/+1 counter on it." A Detective entering
/// gets one, a Bear doesn't, and a disguised Detective turned face up gets
/// one.
#[test]
fn case_of_the_pilfered_proof_counters_detectives_entering_or_turned_up() {
    let disguised = CardDefinition::creature(
        OracleId::new("test-detective"),
        "Test Detective",
        "{0}",
        &["Human", "Detective"],
        1,
        1,
    )
    .with_ability(Ability::disguise("{0}"));
    let s = Scenario::new()
        .battlefield(P0, &[CASE_OF_THE_PILFERED_PROOF])
        .hand(P0, &[FORENSIC_RESEARCHER, GRIZZLY_BEARS])
        .card_in_hand(P0, disguised)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORENSIC_RESEARCHER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the Detective entered");
    let s = resolve_top(&s);
    let researcher = s.find_on_battlefield(P0, &FORENSIC_RESEARCHER).unwrap();
    assert_eq!(s.power(researcher), Some(2));

    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a Bear isn't a Detective");

    let card = s.find_in_hand_named(P0, "Test Detective").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "face down it isn't a Detective");
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            })
            .build(),
    );
    assert_eq!(s.stack.len(), 1, "turned face up");
    let s = resolve_top(&s);
    assert_eq!(s.power(id), Some(2));
}

/// Case of the Pilfered Proof: "To solve — You control three or more
/// Detectives. Solved — If one or more tokens would be created under your
/// control, those tokens plus a Clue token are created instead." Three
/// Detectives solve it; solved, investigating makes two Clues.
#[test]
fn case_of_the_pilfered_proof_solves_with_three_detectives_and_adds_clues() {
    let run = |detectives: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_PILFERED_PROOF])
            .battlefield(P0, detectives)
            .build();
        let case = s
            .find_on_battlefield(P0, &CASE_OF_THE_PILFERED_PROOF)
            .unwrap();
        is_solved(&through_end_step(&s), case)
    };
    assert!(!run(&[FORENSIC_RESEARCHER, TUNNEL_SURVEYOR]));
    assert!(run(&[
        FORENSIC_RESEARCHER,
        TUNNEL_SURVEYOR,
        FORENSIC_RESEARCHER
    ]));

    let investigate =
        CardDefinition::instant(OracleId::new("test-investigate"), "Test Investigate", "{0}")
            .spell(vec![], Effect::investigate());
    let clues = |solved: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_PILFERED_PROOF])
            .card_in_hand(P0, investigate.clone());
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_PILFERED_PROOF);
        }
        let s = sc.build();
        let card = s.find_in_hand_named(P0, "Test Investigate").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count()
    };
    assert_eq!(clues(false), 1);
    assert_eq!(clues(true), 2);
}

/// Case of the Uneaten Feast: "Whenever a creature you control enters, you
/// gain 1 life. To solve — You've gained 5 or more life this turn." Four
/// life isn't enough; five is.
#[test]
fn case_of_the_uneaten_feast_gains_life_and_solves_at_five() {
    let run = |life: i32| {
        let gain = CardDefinition::instant(OracleId::new("test-gain"), "Test Gain", "{0}")
            .spell(vec![], Effect::gain_life(life));
        let s = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_UNEATEN_FEAST])
            .hand(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, gain)
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
        assert_eq!(s.stack.len(), 1, "the Bears entered");
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, 21);
        let card = s.find_in_hand_named(P0, "Test Gain").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        let case = s
            .find_on_battlefield(P0, &CASE_OF_THE_UNEATEN_FEAST)
            .unwrap();
        is_solved(&through_end_step(&s), case)
    };
    assert!(!run(3));
    assert!(run(4));
}

/// Case of the Uneaten Feast: "Solved — Sacrifice this Case: Creature cards
/// in your graveyard gain 'You may cast this card from your graveyard'
/// until end of turn." Not while unsolved; once solved, the Bears in the
/// graveyard can be cast from there.
#[test]
fn case_of_the_uneaten_feast_lets_creature_cards_be_cast_from_the_graveyard() {
    let build = |solved: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_UNEATEN_FEAST])
            .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Green, 2);
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_UNEATEN_FEAST);
        }
        sc.build()
    };
    let s = build(false);
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_UNEATEN_FEAST)
        .unwrap();
    let i = ability_index(&s, case, "Sacrifice this Case");
    assert!(activate(&s, P0, case, i, vec![], Payment::default()).is_err());

    let s = build(true);
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_UNEATEN_FEAST)
        .unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, case, i, vec![], Payment::default()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &CASE_OF_THE_UNEATEN_FEAST)
            .is_none()
    );
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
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

/// Resolves everything on the stack.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Absolving Lammasu: "When this creature enters, all suspected creatures
/// are no longer suspected." and "When this creature dies, you gain 3 life
/// and suspect up to one target creature an opponent controls."
#[test]
fn absolving_lammasu_clears_suspects_and_suspects_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[ABSOLVING_LAMMASU])
        .card_in_hand(P0, suspect_spell("suspect-a"))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-a"),
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().suspected);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABSOLVING_LAMMASU,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_all(&s);
    assert!(!s.object(bears).unwrap().suspected);

    let s = Scenario::new()
        .battlefield(P0, &[ABSOLVING_LAMMASU, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lammasu = s.find_on_battlefield(P0, &ABSOLVING_LAMMASU).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(lammasu)],
        Payment::from_pool(),
    ));
    assert!(
        targets_refused(&s, vec![Target::Object(cub)]),
        "an opponent's"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.object(bears).unwrap().suspected);
}

/// Assemble the Players: "You may look at the top card of your library any
/// time. Once each turn, you may cast a creature spell with power 2 or less
/// from the top of your library."
#[test]
fn assemble_the_players_casts_a_small_creature_from_the_top_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSEMBLE_THE_PLAYERS])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 4)
        .build();
    let top = s.player(P0).library[0];
    assert!(
        cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err(),
        "a 3-power creature"
    );
    let s = Scenario::new()
        .battlefield(P0, &[ASSEMBLE_THE_PLAYERS])
        .library(P0, &[GRIZZLY_BEARS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let top = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let next = s.player(P0).library[0];
    assert!(
        cast_from(&s, P0, next, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
}

/// Assemble the Players' ruling (rules 601.3e, 708.4): a disguise card on
/// top may be cast face down from there, as a 2/2, whatever its own power.
#[test]
fn assemble_the_players_casts_a_disguise_card_face_down() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSEMBLE_THE_PLAYERS])
        .library(P0, &[RIFTBURST_HELLION, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let top = s.player(P0).library[0];
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            top,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let down = *s.battlefield.last().unwrap();
    assert!(s.object(down).unwrap().face_down);
}

/// Auspicious Arrival: "Target creature gets +2/+2 until end of turn.
/// Investigate."
#[test]
fn auspicious_arrival_pumps_and_investigates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[AUSPICIOUS_ARRIVAL])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AUSPICIOUS_ARRIVAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count(),
        1
    );
}

/// Call a Surprise Witness: "Return target creature card with mana value 3
/// or less from your graveyard to the battlefield. Put a flying counter on
/// it. It's a Spirit in addition to its other types."
#[test]
fn call_a_surprise_witness_returns_a_small_creature_as_a_flying_spirit() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[CALL_A_SURPRISE_WITNESS])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CALL_A_SURPRISE_WITNESS,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 4"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_A_SURPRISE_WITNESS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.characteristics(bears).unwrap().has_subtype("Spirit"));
    assert!(s.characteristics(bears).unwrap().has_subtype("Bear"));
}

/// Call a Surprise Witness puts the flying counter on after the creature is
/// on the battlefield: it entered without flying, so Watcher of the
/// Spheres ("whenever another creature you control with flying enters")
/// doesn't trigger.
#[test]
fn call_a_surprise_witness_returns_the_creature_before_its_counter() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[WATCHER_OF_THE_SPHERES])
        .hand(P0, &[CALL_A_SURPRISE_WITNESS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_A_SURPRISE_WITNESS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.stack.is_empty(), "it entered without flying: no trigger");
}

/// Delney, Streetwise Lookout: "Creatures you control with power 2 or less
/// can't be blocked by creatures with power 3 or greater." and "If a
/// triggered ability of a creature you control with power 2 or less
/// triggers, that ability triggers an additional time."
#[test]
fn delney_protects_small_attackers_and_doubles_their_triggers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DELNEY_STREETWISE_LOOKOUT, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: cub
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "power 3 can't block it"
    );
    let _ = block(&s, P1, bears, cub);

    let big = CardDefinition::creature(
        OracleId::new("test-big"),
        "Test Big",
        "{0}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When this creature enters, investigate."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[DELNEY_STREETWISE_LOOKOUT])
        .hand(P0, &[NOVICE_INSPECTOR])
        .card_in_hand(P0, big)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOVICE_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2, "power 1: triggers twice");
    let s = resolve_all(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count(),
        2
    );
    let card = s.find_in_hand_named(P0, "Test Big").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "power 3: once");
}

/// Doorkeeper Thrull: "Artifacts and creatures entering don't cause
/// abilities to trigger."
#[test]
fn doorkeeper_thrull_stops_creature_and_artifact_enter_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[DOORKEEPER_THRULL])
        .hand(P0, &[NOVICE_INSPECTOR, MAKESHIFT_BINDING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOVICE_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.stack.is_empty(),
        "the creature's enters trigger didn't happen"
    );
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count(),
        0
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAKESHIFT_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.pending.is_some() || !s.stack.is_empty(),
        "an enchantment still triggers"
    );
}

/// Due Diligence: "When this Aura enters, target creature you control other
/// than enchanted creature gets +2/+2 and gains vigilance until end of
/// turn. Enchanted creature gets +2/+2 and has vigilance."
#[test]
fn due_diligence_pumps_the_enchanted_creature_and_another() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[DUE_DILIGENCE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUE_DILIGENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        targets_refused(&s, vec![Target::Object(bears)]),
        "the enchanted creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
}

/// Essence of Antiquity: "Disguise {2}{W}" and "When this creature is
/// turned face up, creatures you control gain hexproof until end of turn.
/// Untap them."
#[test]
fn essence_of_antiquity_untaps_and_protects_your_creatures_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[ESSENCE_OF_ANTIQUITY])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .build();
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let card = s.find_in_hand(P0, &ESSENCE_OF_ANTIQUITY).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    let s = resolve_top(&act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(s.has_keyword(id, Keyword::Hexproof));
}

/// Forum Familiar: "Disguise {1}{W}" and "When this creature is turned face
/// up, return another target permanent you control to its owner's hand and
/// put a +1/+1 counter on this creature."
#[test]
fn forum_familiar_bounces_another_permanent_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[FORUM_FAMILIAR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let card = s.find_in_hand(P0, &FORUM_FAMILIAR).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    assert!(
        targets_refused(&s, vec![Target::Object(id)]),
        "another permanent"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Griffnaut Tracker: "When this creature enters, exile up to two target
/// cards from a single graveyard."
#[test]
fn griffnaut_tracker_exiles_two_cards_from_one_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GRIFFNAUT_TRACKER])
        .graveyard(P1, &[GRIZZLY_BEARS, MURDER])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let murder = s.find_in_graveyard(P1, &MURDER).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRIFFNAUT_TRACKER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        targets_refused(&s, vec![Target::Object(bears), Target::Object(shock)]),
        "two graveyards"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(murder)],
    ));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Haazda Vigilante: "Whenever this creature enters or attacks, put a +1/+1
/// counter on target creature you control with power 2 or less."
#[test]
fn haazda_vigilante_counters_a_small_creature_entering_and_attacking() {
    let s = Scenario::new()
        .hand(P0, &[HAAZDA_VIGILANTE])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAAZDA_VIGILANTE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(targets_refused(&s, vec![Target::Object(giant)]), "power 3");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(3));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HAAZDA_VIGILANTE, BEAR_CUB])
        .build();
    let vigilante = s.find_on_battlefield(P0, &HAAZDA_VIGILANTE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[vigilante], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(3));
}

/// Inside Source: "When this creature enters, create a 2/2 white and blue
/// Detective creature token." and "{3}, {T}: Target Detective you control
/// gets +2/+0 and gains vigilance until end of turn. Activate only as a
/// sorcery."
#[test]
fn inside_source_makes_a_detective_and_pumps_detectives() {
    let s = Scenario::new()
        .hand(P0, &[INSIDE_SOURCE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_all(&cast(&s, P0, &INSIDE_SOURCE, vec![], Payment::from_pool()));
    let detective = s.find_on_battlefield_named(P0, "Detective Token").unwrap();
    assert_eq!(
        (s.power(detective), s.toughness(detective)),
        (Some(2), Some(2))
    );

    let s = Scenario::new()
        .battlefield(P0, &[INSIDE_SOURCE, FORENSIC_RESEARCHER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let source = s.find_on_battlefield(P0, &INSIDE_SOURCE).unwrap();
    let researcher = s.find_on_battlefield(P0, &FORENSIC_RESEARCHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, source, "Target Detective");
    assert!(
        activate(
            &s,
            P0,
            source,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not a Detective"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            source,
            i,
            vec![Target::Object(researcher)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(researcher), Some(3));
    assert!(s.has_keyword(researcher, Keyword::Vigilance));
}

/// Karlov Watchdog: "Whenever you attack with three or more creatures,
/// creatures you control get +1/+1 until end of turn." and "Permanents
/// your opponents control can't be turned face up during your turn."
#[test]
fn karlov_watchdog_pumps_a_three_creature_attack() {
    let run = |attackers: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KARLOV_WATCHDOG, BEAR_CUB, GRIZZLY_BEARS])
            .build();
        let ids: Vec<ObjectId> = attackers
            .iter()
            .map(|c| s.find_on_battlefield(P0, c).unwrap())
            .collect();
        attack(&s, P0, &ids, P1)
    };
    let s = run(&[KARLOV_WATCHDOG, BEAR_CUB]);
    assert!(s.stack.is_empty(), "two attackers");
    let s = run(&[KARLOV_WATCHDOG, BEAR_CUB, GRIZZLY_BEARS]);
    let s = resolve_top(&s);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

/// Karlov Watchdog: "Permanents your opponents control can't be turned face
/// up during your turn."
#[test]
fn karlov_watchdog_stops_opponents_turning_face_up_on_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KARLOV_WATCHDOG])
        .hand(P1, &[FORUM_FAMILIAR])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P1, ManaType::White, 8)
        .build();
    let card = s.find_in_hand(P1, &FORUM_FAMILIAR).unwrap();
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P1, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    // Their own turn: allowed (it's not P0's turn).
    let up = |s: &GameState| {
        apply(
            s,
            GameAction::turn_face_up(P1, id).payment(disguise()).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(up(&s).is_ok());
    // P0's turn: refused.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::White, 2);
    assert!(
        apply(
            &s,
            GameAction::turn_face_up(P1, id).payment(disguise()).build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// Krovod Haunch: "Equipped creature gets +2/+0.", "{2}, {T}, Sacrifice
/// this Equipment: You gain 3 life." and "When this Equipment is put into a
/// graveyard from the battlefield, you may pay {1}{W}. If you do, create two
/// 1/1 white Dog creature tokens."
#[test]
fn krovod_haunch_equips_and_leaves_dogs_when_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[KROVOD_HAUNCH, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let haunch = s.find_on_battlefield(P0, &KROVOD_HAUNCH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, haunch, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            haunch,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(4));

    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[KROVOD_HAUNCH])
            .mana(P0, ManaType::White, 4)
            .build();
        let haunch = s.find_on_battlefield(P0, &KROVOD_HAUNCH).unwrap();
        let i = ability_index(&s, haunch, "gain 3 life");
        let s = activate(&s, P0, haunch, i, vec![], Payment::from_pool()).unwrap();
        // The graveyard trigger sits above the ability.
        let s = resolve_top(&s);
        let s = if pay_it {
            pay(&s, P0, Some(Payment::from_pool()))
        } else {
            pay(&s, P0, None)
        };
        let s = resolve_all(&s);
        assert_eq!(s.player(P0).life, 23);
        let dogs = s
            .permanents()
            .filter(|o| o.card.name == "Dog Token")
            .count();
        assert_eq!(dogs, if pay_it { 2 } else { 0 });
    }
}

/// Makeshift Binding: "When this enchantment enters, exile target creature
/// an opponent controls until this enchantment leaves the battlefield. You
/// gain 2 life."
#[test]
fn makeshift_binding_exiles_a_creature_until_it_leaves() {
    let destroy = CardDefinition::instant(OracleId::new("test-destroy"), "Test Destroy", "{0}")
        .spell(
            vec![TargetSpec::permanent()],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .hand(P0, &[MAKESHIFT_BINDING])
        .card_in_hand(P0, destroy)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAKESHIFT_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        targets_refused(&s, vec![Target::Object(cub)]),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 22);
    let binding = s.find_on_battlefield(P0, &MAKESHIFT_BINDING).unwrap();
    let card = s.find_in_hand_named(P0, "Test Destroy").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(binding)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Marketwatch Phantom: "Whenever another creature you control with power
/// 2 or less enters, this creature gains flying until end of turn."
#[test]
fn marketwatch_phantom_gains_flying_when_a_small_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[MARKETWATCH_PHANTOM])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let phantom = s.find_on_battlefield(P0, &MARKETWATCH_PHANTOM).unwrap();
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "power 3");
    assert!(!s.has_keyword(phantom, Keyword::Flying));
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_all(&s);
    assert!(s.has_keyword(phantom, Keyword::Flying));
}

/// Museum Nightwatch: "When this creature dies, create a 2/2 white and blue
/// Detective creature token." and "Disguise {1}{W}".
#[test]
fn museum_nightwatch_leaves_a_detective_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MUSEUM_NIGHTWATCH])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let watch = s.find_on_battlefield(P0, &MUSEUM_NIGHTWATCH).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(watch)],
        Payment::from_pool(),
    ));
    let detective = s.find_on_battlefield_named(P0, "Detective Token").unwrap();
    assert_eq!(
        (s.power(detective), s.toughness(detective)),
        (Some(2), Some(2))
    );
}

/// Neighborhood Guardian: "Whenever another creature you control with power
/// 2 or less enters, target creature you control gets +1/+1 until end of
/// turn."
#[test]
fn neighborhood_guardian_pumps_when_a_small_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[NEIGHBORHOOD_GUARDIAN])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let guardian = s.find_on_battlefield(P0, &NEIGHBORHOOD_GUARDIAN).unwrap();
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "power 3");
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(guardian)]));
    assert_eq!(s.power(guardian), Some(3));
}

/// No Witnesses: "Each player who controls the most creatures investigates.
/// Then destroy all creatures."
#[test]
fn no_witnesses_investigates_for_the_leaders_then_destroys_everything() {
    let run = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[NO_WITNESSES])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .mana(P0, ManaType::White, 4)
            .build();
        let s = resolve_top(&cast(&s, P0, &NO_WITNESSES, vec![], Payment::from_pool()));
        let clues = |p: PlayerId| {
            s.permanents()
                .filter(|o| o.card.name == "Clue Token" && o.controller == p)
                .count()
        };
        assert_eq!(
            s.permanents()
                .filter(|o| o.card.types.contains(&CardType::Creature))
                .count(),
            0
        );
        (clues(P0), clues(P1))
    };
    assert_eq!(run(&[GRIZZLY_BEARS, BEAR_CUB], &[HILL_GIANT]), (1, 0));
    assert_eq!(run(&[GRIZZLY_BEARS], &[HILL_GIANT, BEAR_CUB]), (0, 1));
    assert_eq!(run(&[GRIZZLY_BEARS], &[HILL_GIANT]), (1, 1));
}

/// Not on My Watch: "Exile target attacking creature."
#[test]
fn not_on_my_watch_exiles_an_attacking_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[NOT_ON_MY_WATCH])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &NOT_ON_MY_WATCH,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOT_ON_MY_WATCH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Novice Inspector: "When this creature enters, investigate."
#[test]
fn novice_inspector_investigates() {
    let s = Scenario::new()
        .hand(P0, &[NOVICE_INSPECTOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &NOVICE_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count(),
        1
    );
}

/// On the Job: "Creatures you control get +2/+1 until end of turn.
/// Investigate."
#[test]
fn on_the_job_pumps_the_team_and_investigates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ON_THE_JOB])
        .mana(P0, ManaType::White, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &ON_THE_JOB, vec![], Payment::from_pool()));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(4), Some(3)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count(),
        1
    );
}

/// Perimeter Enforcer: "Whenever another Detective you control enters and
/// whenever a Detective you control is turned face up, this creature gets
/// +1/+1 until end of turn."
#[test]
fn perimeter_enforcer_grows_for_detectives_entering_and_turning_up() {
    let disguised = CardDefinition::creature(
        OracleId::new("test-detective"),
        "Test Detective",
        "{0}",
        &["Human", "Detective"],
        1,
        1,
    )
    .with_ability(Ability::disguise("{0}"));
    let s = Scenario::new()
        .battlefield(P0, &[PERIMETER_ENFORCER])
        .hand(P0, &[FORENSIC_RESEARCHER, GRIZZLY_BEARS])
        .card_in_hand(P0, disguised)
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Green, 2)
        .build();
    let enforcer = s.find_on_battlefield(P0, &PERIMETER_ENFORCER).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &FORENSIC_RESEARCHER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(enforcer), Some(2));
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(enforcer), Some(2), "a Bear isn't a Detective");
    let card = s.find_in_hand_named(P0, "Test Detective").unwrap();
    let s = resolve_all(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            })
            .build(),
    ));
    assert_eq!(s.power(enforcer), Some(2), "face down it isn't a Detective");
    let id = *s.battlefield.last().unwrap();
    let s = resolve_all(&act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            })
            .build(),
    ));
    assert_eq!(s.power(enforcer), Some(3));
}

/// Sanctuary Wall: "{2}{W}, {T}: Tap target creature. You may put a stun
/// counter on it. If you do, put a stun counter on this creature."
#[test]
fn sanctuary_wall_taps_and_may_stun_both() {
    for stun in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[SANCTUARY_WALL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 3)
            .build();
        let wall = s.find_on_battlefield(P0, &SANCTUARY_WALL).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let i = ability_index(&s, wall, "Tap target creature");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                wall,
                i,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        let s = option(&s, P0, usize::from(stun));
        assert!(s.object(bears).unwrap().tapped);
        let stun_counters = |id| {
            s.object(id)
                .unwrap()
                .counter(&CounterKind::Named("stun".into()))
        };
        assert_eq!(stun_counters(bears), u32::from(stun));
        assert_eq!(stun_counters(wall), u32::from(stun));
    }
}

/// Seasoned Consultant: "Whenever you attack with three or more creatures,
/// this creature gets +2/+0 until end of turn."
#[test]
fn seasoned_consultant_grows_on_a_three_creature_attack() {
    let run = |attackers: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SEASONED_CONSULTANT, BEAR_CUB, GRIZZLY_BEARS])
            .build();
        let ids: Vec<ObjectId> = attackers
            .iter()
            .map(|c| s.find_on_battlefield(P0, c).unwrap())
            .collect();
        attack(&s, P0, &ids, P1)
    };
    let s = run(&[SEASONED_CONSULTANT, BEAR_CUB]);
    assert!(s.stack.is_empty());
    let s = resolve_top(&run(&[SEASONED_CONSULTANT, BEAR_CUB, GRIZZLY_BEARS]));
    let c = s.find_on_battlefield(P0, &SEASONED_CONSULTANT).unwrap();
    assert_eq!(s.power(c), Some(3));
}

/// Tenth District Hero: "{1}{W}, Collect evidence 2: This creature becomes a
/// Human Detective with base power and toughness 4/4 and gains vigilance."
/// and "{2}{W}, Collect evidence 4: If this creature is a Detective, it
/// becomes a legendary creature named Mileva, the Stalwart, it has base
/// power and toughness 5/5, and it gains 'Other creatures you control have
/// indestructible.'"
#[test]
fn tenth_district_hero_becomes_a_detective_then_mileva() {
    let s = Scenario::new()
        .battlefield(P0, &[TENTH_DISTRICT_HERO, GRIZZLY_BEARS])
        .graveyard(P0, &[SERRA_ANGEL, MURDER, HILL_GIANT])
        .mana(P0, ManaType::White, 8)
        .build();
    let hero = s.find_on_battlefield(P0, &TENTH_DISTRICT_HERO).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let with = |cards: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::CollectEvidence(cards)],
        ..Payment::from_pool()
    };
    let second = ability_index(&s, hero, "Mileva");
    let first = ability_index(&s, hero, "Human Detective");
    // Not a Detective yet: the second ability does nothing.
    let s = resolve_top(&activate(&s, P0, hero, second, vec![], with(vec![angel])).unwrap());
    assert_eq!(s.characteristics(hero).unwrap().name, "Tenth District Hero");
    let s = resolve_top(&activate(&s, P0, hero, first, vec![], with(vec![murder])).unwrap());
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(4), Some(4)));
    assert!(s.has_keyword(hero, Keyword::Vigilance));
    assert!(s.characteristics(hero).unwrap().has_subtype("Detective"));
    let s = resolve_top(&activate(&s, P0, hero, second, vec![], with(vec![giant])).unwrap());
    assert_eq!(
        s.characteristics(hero).unwrap().name,
        "Mileva, the Stalwart"
    );
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(
        !s.has_keyword(hero, Keyword::Indestructible),
        "other creatures"
    );
}

/// Unyielding Gatekeeper: "Disguise {1}{W}" and "When this creature is
/// turned face up, exile another target nonland permanent. If you
/// controlled it, return it to the battlefield tapped. Otherwise, its
/// controller creates a 2/2 white and blue Detective creature token."
#[test]
fn unyielding_gatekeeper_blinks_yours_and_replaces_theirs_with_a_detective() {
    for mine in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[UNYIELDING_GATEKEEPER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::White, 5)
            .build();
        let card = s.find_in_hand(P0, &UNYIELDING_GATEKEEPER).unwrap();
        let disguise = || Payment {
            alternative: Some(AlternativeCost::Disguise),
            ..Payment::from_pool()
        };
        let s = resolve_top(&act(
            &s,
            GameAction::cast(P0, card).payment(disguise()).build(),
        ));
        let id = *s.battlefield.last().unwrap();
        let target = if mine {
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()
        } else {
            s.find_on_battlefield(P1, &HILL_GIANT).unwrap()
        };
        let s = act(
            &s,
            GameAction::turn_face_up(P0, id).payment(disguise()).build(),
        );
        assert!(
            targets_refused(&s, vec![Target::Object(id)]),
            "another permanent"
        );
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
        if mine {
            let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
            assert!(s.object(bears).unwrap().tapped);
        } else {
            assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
            assert!(s.find_on_battlefield_named(P1, "Detective Token").is_some());
        }
    }
}

/// Unyielding Gatekeeper's ruling: a permanent you controlled returns
/// under your control, whoever owns it.
#[test]
fn unyielding_gatekeeper_returns_a_stolen_permanent_under_your_control() {
    let s = Scenario::new()
        .hand(P0, &[UNYIELDING_GATEKEEPER])
        .hand(P1, &[HARMLESS_OFFERING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let card = s.find_in_hand(P0, &UNYIELDING_GATEKEEPER).unwrap();
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = Scenario::new().mana(P1, ManaType::Red, 3).add_to(&s);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = give_away(&s, P1, giant);
    let s = act(&s, GameAction::pass(P1));
    let s = Scenario::new().mana(P0, ManaType::White, 2).add_to(&s);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let giant = s
        .find_on_battlefield(P0, &HILL_GIANT)
        .expect("back under P0's control");
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.object(giant).unwrap().owner, P1);
    assert!(s.find_on_battlefield_named(P1, "Detective Token").is_none());
}

/// Wojek Investigator: "At the beginning of your upkeep, investigate once
/// for each opponent who has more cards in hand than you."
#[test]
fn wojek_investigator_investigates_when_an_opponent_has_more_cards() {
    let run = |theirs: usize| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[WOJEK_INVESTIGATOR])
            .unknown_hand(P0, 2)
            .unknown_hand(P1, theirs)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority.is_some()
        });
        let s = resolve_all(&s);
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count()
    };
    assert_eq!(run(3), 1);
    assert_eq!(run(2), 0, "equal hands");
    assert_eq!(run(1), 0);
}

/// Wrench: "Equipped creature gets +1/+1 and has vigilance and '{3}, {T}:
/// Tap target creature.'", "{2}, Sacrifice this Equipment: Draw a card."
/// and "Equip {2}"
#[test]
fn wrench_equips_and_draws_as_a_clue() {
    let s = Scenario::new()
        .battlefield(P0, &[WRENCH, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let wrench = s.find_on_battlefield(P0, &WRENCH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, wrench, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wrench,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let tap = ability_index(&s, bears, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            tap,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
    // It's a Clue: sacrifice it to draw.
    let s = Scenario::new()
        .battlefield(P0, &[WRENCH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let wrench = s.find_on_battlefield(P0, &WRENCH).unwrap();
    assert!(s.characteristics(wrench).unwrap().has_subtype("Clue"));
    let i = ability_index(&s, wrench, "Draw a card");
    let s = resolve_top(&activate(&s, P0, wrench, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &WRENCH).is_none());
}

/// Perimeter Enforcer: "another Detective you control enters" is any
/// Detective permanent, a noncreature changeling artifact too.
#[test]
fn perimeter_enforcer_grows_for_a_noncreature_detective() {
    let s = Scenario::new()
        .battlefield(P0, &[PERIMETER_ENFORCER])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let enforcer = s.find_on_battlefield(P0, &PERIMETER_ENFORCER).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(enforcer), Some(2));
}

/// An enchantment that gains its controller 1 life whenever a permanent of
/// this type enters.
fn watcher_for(subtype: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype(subtype)),
            vec![],
            Effect::gain_life(1),
        ),
    )
}

#[test]
fn call_a_surprise_witness_brings_in_a_spirit() {
    // Rule 611.2e: "it's a Spirit" applies as it enters.
    let s = Scenario::new()
        .permanent(P0, watcher_for("Spirit"))
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CALL_A_SURPRISE_WITNESS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &CALL_A_SURPRISE_WITNESS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21);
}
