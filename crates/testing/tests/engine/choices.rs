//! Choices made while an effect resolves (rule 608.2d) and as a permanent
//! enters (614.12): discards, scry, surveil, searches, looking at and
//! revealing cards, "you may" and pay-or-else effects (ward included),
//! sacrifices, piles, modal spells, and chosen names, types and colors;
//! choices another player makes, a color chosen as it resolves, card types,
//! basic land types and listed creature types chosen as a permanent enters,
//! random choices, and counters distributed among untargeted objects.

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn burglar_rat_makes_each_opponent_discard_their_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[BURGLAR_RAT])
        .hand(P1, &[FOREST, PLAINS, ISLAND])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(&s, P0, &BURGLAR_RAT, vec![], Payment::tap(&swamps)));
    assert_eq!(s.stack.len(), 1, "enters trigger");
    let s = resolve_top(&s);
    // Resolution is paused on the opponent's choice (rule 701.9b).
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P1,
                choice: EffectChoice::Discard { count: 1, .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    assert!(s.priority.is_none());
    let plains = s.find_in_hand(P1, &PLAINS).unwrap();
    // The chooser must be the right player, and the card must be theirs.
    assert!(matches!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![plains]
            },
            &ApplyFlags::NONE
        )
        .unwrap_err(),
        InvalidAction::WrongPlayer { .. }
    ));
    let s = choose(&s, P1, vec![plains]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_graveyard(P1, &PLAINS).is_some());
    assert_eq!(
        s.priority,
        Some(P0),
        "the active player gets priority after resolution"
    );
    assert!(s.paused_resolution.is_none());

    // A one-card hand needs no decision.
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[BURGLAR_RAT])
        .hand(P1, &[FOREST])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BURGLAR_RAT,
        vec![],
        Payment::tap(&swamps),
    )));
    assert!(s.pending.is_none());
    assert!(s.player(P1).hand.is_empty());
}

#[test]
fn refute_counters_then_draws_and_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[ISLAND; 3])
        .hand(P0, &[BEAR_CUB])
        .hand(P1, &[REFUTE, PLAINS])
        .library(P1, &[SWAMP])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests));
    let bear_spell = s.stack[0].source_object();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &REFUTE,
        vec![Target::Object(bear_spell)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "countered");
    assert_eq!(s.player(P1).hand.len(), 2, "drew the Swamp");
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::Discard { count: 1, .. },
            ..
        })
    ));
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![swamp]);
    assert!(s.stack.is_empty());
    assert!(
        s.find_in_graveyard(P1, &REFUTE).is_some(),
        "the instant finished resolving"
    );
}

#[test]
fn opt_scries_then_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, PLAINS])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let forest = s.player(P0).library[0];
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::tap(&[island])));
    assert!(
        matches!(&s.pending, Some(Decision::EffectChoice { choice: EffectChoice::Scry { looked }, .. }) if looked == &vec![forest])
    );
    // Bottom the Forest: the draw gets the Plains.
    let bottomed = choose(&s, P0, vec![forest]);
    assert!(bottomed.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(bottomed.player(P0).library.len(), 1);
    // Keep it on top: the draw gets the Forest.
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn temples_enter_tapped_and_scry() {
    let s = Scenario::new()
        .hand(P0, &[TEMPLE_OF_ABANDON])
        .library(P0, &[FOREST, PLAINS])
        .build();
    let s = play_land(&s, P0, &TEMPLE_OF_ABANDON);
    let temple = s.find_on_battlefield(P0, &TEMPLE_OF_ABANDON).unwrap();
    assert!(s.object(temple).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library[1], top, "bottomed");
}

#[test]
fn surveil_and_mill() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNE_SEALED_WALL])
        .library(P0, &[FOREST, PLAINS])
        .build();
    let wall = s.find_on_battlefield(P0, &RUNE_SEALED_WALL).unwrap();
    let top = s.player(P0).library[0];
    let s = activate(&s, P0, wall, 1, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[CROW_OF_DARK_TIDINGS])
        .library(P0, &[FOREST; 5])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CROW_OF_DARK_TIDINGS,
        vec![],
        Payment::tap(&swamps),
    )));
    assert_eq!(s.player(P0).library.len(), 3, "milled two");
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn evolving_wilds_searches_for_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLVING_WILDS])
        .library(P0, &[BEAR_CUB, FOREST, PLAINS])
        .build();
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let forest = s.player(P0).library[1];
    let s = activate(&s, P0, wilds, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(wilds).is_none(), "sacrificed as a cost");
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards {
                max: 1, candidates, ..
            },
            ..
        }) => {
            assert_eq!(candidates.len(), 2, "only the basic lands");
        }
        other => panic!("{other:?}"),
    }
    // Can't take the creature.
    let bear = s.player(P0).library[0];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("shuffles"))
    );
}

#[test]
fn pilfer_chooses_from_a_revealed_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[PILFER])
        .hand(P1, &[FOREST, BEAR_CUB, OPT])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILFER,
        vec![Target::Player(P1)],
        Payment::tap(&swamps),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice:
                EffectChoice::ChooseCards {
                    candidates,
                    min: 1,
                    max: 1,
                    ..
                },
            ..
        }) => {
            assert_eq!(*player, P0, "the caster chooses");
            assert_eq!(candidates.len(), 2, "nonland cards only");
        }
        other => panic!("{other:?}"),
    }
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "must choose one"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn look_at_the_top_cards() {
    // Squad Rallier: top four, may take a creature with power <= 2, rest to the bottom.
    let s = Scenario::new()
        .battlefield(P0, &[SQUAD_RALLIER, PLAINS, PLAINS, PLAINS])
        .library(P0, &[FOREST, SAVANNAH_LIONS, SERRA_ANGEL, BEAR_CUB, ISLAND])
        .build();
    let rallier = s.find_on_battlefield(P0, &SQUAD_RALLIER).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let lions = s.player(P0).library[1];
    let island = s.player(P0).library[4];
    let s = resolve_top(&activate(&s, P0, rallier, 0, vec![], Payment::tap(&plains)).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards {
                candidates, looked, ..
            },
            ..
        }) => {
            assert_eq!(looked.len(), 4);
            assert_eq!(
                candidates.len(),
                2,
                "Lions and Bear Cub; the Angel's power is 4"
            );
        }
        other => panic!("{other:?}"),
    }
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(
        s.player(P0).library[0],
        island,
        "the untouched fifth card is now on top"
    );
    assert_eq!(s.player(P0).library.len(), 4);

    // Gutless Plunderer (raid): top three, one back on top, rest to graveyard.
    let s = Scenario::new()
        .attacked_this_turn(true)
        .step(Step::PostcombatMain)
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[GUTLESS_PLUNDERER])
        .library(P0, &[FOREST, PLAINS, ISLAND, SWAMP])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let plains = s.player(P0).library[1];
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GUTLESS_PLUNDERER,
        vec![],
        Payment::tap(&swamps),
    )));
    let s = choose(&s, P0, vec![plains]);
    assert_eq!(s.player(P0).library[0], plains);
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn reveal_until_and_optional_search() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPINNER_OF_SOULS, BEAR_CUB])
        .library(P0, &[FOREST, PLAINS, SERRA_ANGEL, ISLAND])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[HEROS_DOWNFALL])
        .build();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s); // Spinner trigger -> "you may"
    let s = apply(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 1,
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        3,
        "Forest and Plains went to the bottom, Island untouched"
    );
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.oracle_id,
        Some(ISLAND)
    );

    // Fierce Empath: may search for a creature with mana value 6+.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[FIERCE_EMPATH])
        .library(P0, &[SERRA_ANGEL, GIGANTOSAURUS, TERROR_OF_MOUNT_VELUS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FIERCE_EMPATH,
        vec![],
        Payment::tap(&forests),
    )));
    let s = apply(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 1,
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates.len(), 1, "only the Terror has mana value 6+"),
        other => panic!("{other:?}"),
    }
    let terror = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(TERROR_OF_MOUNT_VELUS))
        .unwrap();
    let s = choose(&s, P0, vec![terror]);
    assert!(s.find_in_hand(P0, &TERROR_OF_MOUNT_VELUS).is_some());
}

#[test]
fn affectionate_indrik_may_fight() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[AFFECTIONATE_INDRIK])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AFFECTIONATE_INDRIK,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bear)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    let indrik = s.find_on_battlefield(P0, &AFFECTIONATE_INDRIK).unwrap();

    let fought = apply(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 1,
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(fought.object(bear).is_none(), "the bear took 4");
    assert_eq!(
        fought.object(indrik).unwrap().damage,
        2,
        "the indrik took 2 (rule 701.14a)"
    );

    let declined = apply(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 0,
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(declined.object(bear).is_some());
    assert_eq!(declined.object(indrik).unwrap().damage, 0);
}

#[test]
fn ward_counters_unless_the_caster_pays() {
    // Rule 702.21a: Tolarian Terror has ward {2}.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TOLARIAN_TERROR])
        .battlefield(P1, &[MOUNTAIN; 4])
        .hand(P1, &[SCORCHING_DRAGONFIRE])
        .build();
    let terror = s.find_on_battlefield(P0, &TOLARIAN_TERROR).unwrap();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &SCORCHING_DRAGONFIRE,
        vec![Target::Object(terror)],
        Payment::tap(&mountains[..2]),
    );
    assert_eq!(s.stack.len(), 2, "the ward trigger is above the spell");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::PayCost { life: 0, .. },
            ..
        })
    ));
    // Only mana to pay, for the ability of the Terror.
    let request = queries::request(&s).unwrap();
    assert_eq!(request.about, [terror]);
    assert_eq!(
        request.asked,
        queries::Asked::Payment {
            costs: vec![],
            any_number_of_times: false,
            most_times: None,
            has_x: false,
        }
    );
    // Decline: the spell is countered (701.6a).
    let declined = pay(&s, P1, None);
    assert!(declined.stack.is_empty());
    assert!(
        declined
            .find_in_graveyard(P1, &SCORCHING_DRAGONFIRE)
            .is_some()
    );
    assert_eq!(declined.object(terror).unwrap().damage, 0);
    // Pay {2} with the other two Mountains: the spell stays and resolves.
    let paid = pay(&s, P1, Some(Payment::tap(&mountains[2..])));
    assert_eq!(paid.stack.len(), 1);
    let paid = resolve_top(&paid);
    assert_eq!(paid.object(terror).unwrap().damage, 3);
}

#[test]
fn ward_can_ask_for_life() {
    // Sire of Seven Deaths: Ward—Pay 7 life (rule 119.4: paying life).
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SIRE_OF_SEVEN_DEATHS])
        .battlefield(P1, &[MOUNTAIN; 2])
        .hand(P1, &[SCORCHING_DRAGONFIRE])
        .build();
    let sire = s.find_on_battlefield(P0, &SIRE_OF_SEVEN_DEATHS).unwrap();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P1,
        &SCORCHING_DRAGONFIRE,
        vec![Target::Object(sire)],
        Payment::tap(&mountains),
    ));
    let s = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(s.player(P1).life, 13);
    assert_eq!(s.stack.len(), 1, "paid: the spell survives");
}

#[test]
fn you_may_pay_during_resolution() {
    // Mentor of the Meek: "you may pay {1}. If you do, draw a card."
    let s = Scenario::new()
        .battlefield(P0, &[MENTOR_OF_THE_MEEK, PLAINS, PLAINS])
        .hand(P0, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST; 3])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVANNAH_LIONS,
        vec![],
        Payment::tap(&plains[..1]),
    ));
    assert_eq!(s.stack.len(), 1, "Mentor's trigger");
    let s = resolve_top(&s);
    let hand_before = s.player(P0).hand.len();
    // Rule 608.2g: mana abilities may be activated while paying.
    let paid = pay(&s, P0, Some(Payment::tap(&plains[1..])));
    assert_eq!(paid.player(P0).hand.len(), hand_before + 1);
    assert!(paid.pending.is_none());
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).hand.len(), hand_before);
    // Can't pay from an empty pool.
    assert!(matches!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        ),
        Err(InvalidAction::CannotPayCost { .. })
    ));
}

#[test]
fn loses_life_unless_they_discard() {
    // Painful Quandary: an opponent casting a spell loses 5 unless they discard.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PAINFUL_QUANDARY])
        .battlefield(P1, &[FOREST; 2])
        .hand(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests)));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::Discard {
                count: 1,
                optional: true,
                ..
            },
            ..
        })
    ));
    let kept = choose(&s, P1, vec![]);
    assert_eq!(kept.player(P1).life, 15);
    assert!(kept.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    let lions = s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap();
    let discarded = choose(&s, P1, vec![lions]);
    assert_eq!(discarded.player(P1).life, 20);
    assert!(discarded.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn you_may_sacrifice_when_attacking() {
    // Vampire Gourmand: sacrifice another creature to draw and be unblockable.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VAMPIRE_GOURMAND, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST; 2])
        .build();
    let gourmand = s.find_on_battlefield(P0, &VAMPIRE_GOURMAND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[gourmand], P1));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { optional: true, .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let err = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: lions,
                attacker: gourmand,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalBlocker { .. }), "{err}");
}

#[test]
fn each_player_sacrifices_in_apnap_order() {
    // An ad-hoc sorcery: "Each player sacrifices a creature."
    let edict = CardDefinition::sorcery(OracleId::new("test-edict"), "Test Edict", "{B}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature().you_control(),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .card_in_hand(P0, edict)
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let card = s.find_in_hand_named(P0, "Test Edict").unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::tap(&[swamp]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    // Active player first (rule 101.4).
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Sacrifice { count: 1, .. },
            ..
        })
    ));
    let my_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![their_bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not yours"
    );
    let s = choose(&s, P0, vec![my_bear]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = choose(&s, P1, vec![their_bear]);
    assert!(s.pending.is_none());
    assert_eq!(s.creatures_controlled_by(P0).len(), 1);
    assert_eq!(s.creatures_controlled_by(P1).len(), 1);
    assert!(s.find_in_graveyard_named(P0, "Test Edict").is_some());
}

#[test]
fn liliana_keeps_one_permanent_of_each_type() {
    let mut liliana = cards::card(&LILIANA_DREADHORDE_GENERAL).unwrap().clone();
    liliana.loyalty = Some(9);
    let s = Scenario::new()
        .permanent(P0, liliana)
        .battlefield(
            P1,
            &[BEAR_CUB, SAVANNAH_LIONS, FOREST, PLAINS, GILDED_LOTUS],
        )
        .build();
    let liliana = s
        .find_on_battlefield(P0, &LILIANA_DREADHORDE_GENERAL)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let lotus = s.find_on_battlefield(P1, &GILDED_LOTUS).unwrap();
    let s = resolve_top(&activate(&s, P0, liliana, 3, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ));
    // Two creatures kept: rejected. Forgetting the artifact: rejected.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bear, lions, forest, lotus]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bear, forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P1, vec![bear, forest, lotus]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &PLAINS).is_some());
    assert!(s.find_on_battlefield(P1, &GILDED_LOTUS).is_some());
}

#[test]
fn same_name_destruction_and_owner_top_or_bottom() {
    // Maelstrom Pulse hits every Bear Cub.
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, FOREST, FOREST, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[MAELSTROM_PULSE])
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_land())
        .map(|o| o.id)
        .collect();
    let target = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAELSTROM_PULSE,
        vec![Target::Object(target)],
        Payment::tap(&lands),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());

    // Uncharted Voyage: the owner chooses top (0) or bottom (1).
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNCHARTED_VOYAGE])
        .library(P1, &[FOREST, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNCHARTED_VOYAGE,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));
    // The request says which permanent it's about.
    let about = queries::request(&s).unwrap().about;
    assert_eq!(about.len(), 1);
    assert_eq!(s.object(about[0]).unwrap().card.oracle_id, Some(BEAR_CUB));
    let s = option(&s, P1, 1);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.oracle_id, Some(BEAR_CUB));
}

#[test]
fn curator_of_destinies_piles() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[CURATOR_OF_DESTINIES])
        .library(P0, &[BEAR_CUB, FOREST, PLAINS, SWAMP, MOUNTAIN, ISLAND])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURATOR_OF_DESTINIES,
        vec![],
        Payment::tap(&islands),
    ));
    // The enters trigger resolves: P0 separates the top five into piles.
    let s = resolve_top(&s);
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
    let s = choose(&s, P0, looked[..2].to_vec());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChoosePile { .. },
            ..
        })
    ));
    // Rule 700.3: each option of the request shows its pile.
    let queries::Asked::Option { shows, .. } = queries::request(&s).unwrap().asked else {
        panic!("a pile is an option");
    };
    let sizes: Vec<usize> = shows
        .iter()
        .map(|p| match p {
            queries::Shown::Pile(cards) => cards.len(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(sizes, [2, 3]);
    // The opponent chooses which pile P0 gets: the small one.
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.pending.is_none() && s.priority == Some(P0));
}

#[test]
fn modal_spells_need_a_mode_and_use_its_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, EXPEDITION_MAP])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ABRADE])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let map = s.find_on_battlefield(P0, &EXPEDITION_MAP).unwrap();
    let abrade = s.find_in_hand(P0, &ABRADE).unwrap();
    let try_cast = |mode: Option<usize>, target: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, abrade)
                .targets(vec![Target::Object(target)])
                .payment(Payment::tap(&mountains))
                .mode(mode)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        matches!(
            try_cast(None, bear).unwrap_err(),
            InvalidAction::InvalidChoice { .. }
        ),
        "rule 700.2a"
    );
    assert!(
        matches!(
            try_cast(Some(1), bear).unwrap_err(),
            InvalidAction::IllegalTarget { .. }
        ),
        "mode 2 wants an artifact"
    );
    assert!(matches!(
        try_cast(Some(5), bear).unwrap_err(),
        InvalidAction::InvalidChoice { .. }
    ));
    let burned = resolve_top(&try_cast(Some(0), bear).unwrap());
    assert!(burned.object(bear).is_none());
    let smashed = resolve_top(&try_cast(Some(1), map).unwrap());
    assert!(smashed.object(map).is_none());
    assert!(smashed.object(bear).is_some());
}

#[test]
fn boros_charm_and_valorous_stance_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, PLAINS])
        .hand(P0, &[BOROS_CHARM])
        .build();
    let lands: Vec<ObjectId> = [MOUNTAIN, PLAINS]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BOROS_CHARM,
        vec![Target::Player(P1)],
        Payment::tap(&lands),
        Some(0),
    ));
    assert_eq!(s.player(P1).life, 16);

    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[VALOROUS_STANCE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let stance = s.find_in_hand(P0, &VALOROUS_STANCE).unwrap();
    let err = apply(
        &s,
        GameAction::cast(P0, stance)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::tap(&plains))
            .mode(1)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::IllegalTarget { .. }),
        "toughness 2 < 4"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &VALOROUS_STANCE,
        vec![Target::Object(angel)],
        Payment::tap(&plains),
        Some(1),
    ));
    assert!(s.object(angel).is_none());
}

#[test]
fn banner_of_kinship_counts_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[BANNER_OF_KINSHIP])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BANNER_OF_KINSHIP,
        vec![],
        Payment::tap(&forests),
    ));
    let banner = enter_choice_for(&s, &BANNER_OF_KINSHIP);
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "".into()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = name(&s, P0, "Bear");
    assert_eq!(
        s.object(banner)
            .unwrap()
            .counter(&CounterKind::Named("fellowship".into())),
        2
    );
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(s.power(bears[0]), Some(4));
    assert_eq!(s.toughness(bears[1]), Some(4));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(lions), Some(2));
    assert_eq!(s.priority, Some(P0));
}

#[test]
fn heraldic_banner_chooses_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST, FOREST, FOREST])
        .hand(P0, &[HERALDIC_BANNER])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HERALDIC_BANNER,
        vec![],
        Payment::tap(&forests),
    ));
    let banner = enter_choice_for(&s, &HERALDIC_BANNER);
    let s = option(&s, P0, GREEN);
    assert_eq!(s.object(banner).unwrap().chosen_color, Some(Color::Green));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(s.power(lions), Some(2));
    // {T}: Add one mana of the chosen color.
    let s = activate(&s, P0, banner, 2, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn uncharted_haven_enters_tapped_and_taps_for_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[UNCHARTED_HAVEN])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let land = s.find_in_hand(P0, &UNCHARTED_HAVEN).unwrap();
    let s = apply(
        &s,
        GameAction::play_land(P0, land).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let haven = enter_choice_for(&s, &UNCHARTED_HAVEN);
    let s = option(&s, P0, GREEN);
    assert!(s.object(haven).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = activate(&s, P0, haven, 2, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn adaptive_automaton_is_the_chosen_type_and_pumps_others() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST, FOREST])
        .hand(P0, &[ADAPTIVE_AUTOMATON])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADAPTIVE_AUTOMATON,
        vec![],
        Payment::tap(&forests),
    ));
    let automaton = enter_choice_for(&s, &ADAPTIVE_AUTOMATON);
    let s = name(&s, P0, "Bear");
    let chars = s.characteristics(automaton).unwrap();
    assert!(
        chars.subtypes.contains(&"Bear".to_string())
            && chars.subtypes.contains(&"Construct".to_string())
    );
    assert_eq!(s.power(automaton), Some(2), "not itself");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(3));
}

#[test]
fn diamond_mare_gains_life_for_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[DIAMOND_MARE, BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIAMOND_MARE,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    enter_choice_for(&s, &DIAMOND_MARE);
    let s = option(&s, P0, GREEN);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests[2..]));
    assert_eq!(s.stack.len(), 2, "the Mare triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn sorcerous_spyglass_locks_nonmana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[SORCEROUS_SPYGLASS])
        .battlefield(P1, &[STEEL_HELLKITE, GILDED_LOTUS, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BEAR_CUB])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SORCEROUS_SPYGLASS,
        vec![],
        Payment::tap(&forests),
    ));
    let bear_in_hand = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    match &s.pending {
        Some(Decision::EnterChoice { looked, .. }) => assert_eq!(looked, &vec![bear_in_hand]),
        other => panic!("{other:?}"),
    }
    let s = name(&s, P0, "Steel Hellkite");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let hellkite = s.find_on_battlefield(P1, &STEEL_HELLKITE).unwrap();
    let lotus = s.find_on_battlefield(P1, &GILDED_LOTUS).unwrap();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    assert!(matches!(
        activate(&s, P1, hellkite, 1, vec![], Payment::tap(&mountains)),
        Err(InvalidAction::InvalidChoice { .. })
    ));
    // Mana abilities, and other sources, still work.
    let lotus_mana = apply(
        &s,
        GameAction::activate(P1, lotus, 0)
            .mana_choice(ManaType::Red)
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(lotus_mana.is_ok(), "{lotus_mana:?}");
}

fn zero_cost() -> Cost {
    Cost::Mana(ManaCost::parse("{0}").unwrap())
}

/// A 1/4 with one "{0}: [effect]" ability.
fn with_ability(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", &[], 1, 4)
        .with_ability(Ability::activated(vec![zero_cost()], targets, effect))
}

fn pending_player(s: &GameState) -> PlayerId {
    s.pending.as_ref().expect("a decision").player()
}

/// Rule 608.2d: "Target opponent may have you [A]. If they don't, [B]":
/// the opponent makes the choice as it resolves; "you" is still the
/// ability's controller.
#[test]
fn another_player_makes_the_choice_an_effect_offers() {
    let intimidator = with_ability(
        "Intimidator",
        vec![TargetSpec::opponent()],
        Effect::ChosenBy {
            chooser: PlayerRef::Target(0),
            effect: Box::new(Effect::ChoiceOf(vec![
                Effect::gain_life(3),
                Effect::plus_one_counters_on_self(2),
            ])),
        },
    );
    let s = Scenario::new().permanent(P0, intimidator).build();
    let me = s.find_on_battlefield_named(P0, "Intimidator").unwrap();
    let s = resolve_top(
        &activate(&s, P0, me, 0, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(pending_player(&s), P1, "the opponent chooses");
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 0
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P1, 1);
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 608.2d / 106.4: "choose a player. That player adds two mana of any
/// one color they choose": the options say who adds it, and that player
/// chooses the color.
#[test]
fn a_chosen_player_adds_mana_of_a_color_they_choose() {
    let adds = |player| Effect::ForEachPlayer {
        players: player,
        effect: Box::new(Effect::produce(ManaProduce::Choice {
            options: vec![
                ManaType::White,
                ManaType::Blue,
                ManaType::Black,
                ManaType::Red,
                ManaType::Green,
            ],
            count: 2,
        })),
    };
    let vendor = with_ability(
        "Vendor",
        vec![],
        Effect::ChoiceOf(vec![
            adds(PlayerRef::Controller),
            adds(PlayerRef::EachOpponent),
        ]),
    );
    let s = Scenario::new().permanent(P0, vendor).build();
    let me = s.find_on_battlefield_named(P0, "Vendor").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    assert_eq!(
        mtg_engine::queries::choice_labels(&s),
        [
            "Add 2 mana of any one color",
            "Each opponent adds 2 mana of any one color"
        ]
    );
    let s = option(&s, P0, 1);
    assert_eq!(pending_player(&s), P1, "the opponent names the color");
    let s = option(&s, P1, 3);
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rule 608.2d: "That creature's controller may have this deal 1 damage to
/// it": a "may" another player decides.
#[test]
fn another_player_decides_a_may() {
    let monolith = with_ability(
        "Monolith",
        vec![TargetSpec::creature()],
        Effect::ChosenBy {
            chooser: PlayerRef::ControllerOfTarget(0),
            effect: Box::new(Effect::Optional {
                effect: Box::new(Effect::damage(1, 0)),
            }),
        },
    );
    let s = Scenario::new()
        .permanent(P0, monolith)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let me = s.find_on_battlefield_named(P0, "Monolith").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(pending_player(&s), P1);
    let s = option(&s, P1, 1);
    assert_eq!(s.object(bear).unwrap().damage, 1);
}

/// Rules 608.2d / 105.3: "choose a color; this becomes the color of your
/// choice and gains hexproof from that color until end of turn".
#[test]
fn choose_a_color_as_it_resolves() {
    let gecko = with_ability(
        "Gecko",
        vec![],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_chosen_color: true,
                    ..Default::default()
                }),
            ),
            Effect::gain_ability(
                Objects::This,
                Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
    );
    let shock = CardDefinition::instant(OracleId::new("red-shock"), "Red Shock", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0));
    let s = Scenario::new()
        .permanent(P0, gecko)
        .card_in_hand(P1, shock)
        .mana(P1, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield_named(P0, "Gecko").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Color,
            ..
        })
    ));
    let s = option(&s, P0, 3); // red
    assert_eq!(s.characteristics(me).unwrap().colors, vec![Color::Red]);
    // Hexproof from red: the opponent's red spell can't target it.
    let mut s = s;
    s.priority = Some(P1);
    let shock = s.find_in_hand_named(P1, "Red Shock").unwrap();
    assert!(
        cast_from(
            &s,
            P1,
            shock,
            vec![Target::Object(me)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        cast_from(
            &s,
            P1,
            shock,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Rules 608.2d / 611.2c / 105.3: a color chosen as an effect resolves is
/// fixed into it: Mondo Gecko activated choosing white, then green, is
/// green (the later effect) and has hexproof from white and from green,
/// each activation's own color, not the source's latest choice twice.
#[test]
fn a_color_chosen_on_resolution_is_fixed_into_the_effect() {
    let s = Scenario::new()
        .battlefield(P0, &[MONDO_GECKO])
        .hand(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, GOBLIN_BOARDERS])
        .build();
    let gecko = s.find_on_battlefield(P0, &MONDO_GECKO).unwrap();
    let index = ability_index(&s, gecko, "Discard a card");
    let activate_choosing = |s: &GameState, color: Color| {
        let card = s.find_in_hand(P0, &FOREST).unwrap();
        let mut payment = Payment::from_pool();
        payment.additional = vec![AdditionalCost::Discard(card)];
        let s = resolve_top(&activate(s, P0, gecko, index, vec![], payment).unwrap());
        let option_index = Color::ALL.iter().position(|c| *c == color).unwrap();
        option(&s, P0, option_index)
    };
    let s = activate_choosing(&s, Color::White);
    let s = activate_choosing(&s, Color::Green);
    assert_eq!(s.characteristics(gecko).unwrap().colors, vec![Color::Green]);
    let spec = TargetSpec::creature();
    let can_target = |source: &OracleId| {
        let src = s.find_on_battlefield(P1, source).unwrap();
        s.legal_targets(&spec, P1, Some(src))
            .contains(&Target::Object(gecko))
    };
    assert!(!can_target(&SERRA_ANGEL), "hexproof from white");
    assert!(!can_target(&BEAR_CUB), "hexproof from green");
    assert!(can_target(&GOBLIN_BOARDERS), "not from red");
}

/// Rules 614.12a / 105.3: "As this enters, choose a color. [It] is the
/// chosen color."
#[test]
fn a_permanent_is_the_color_chosen_as_it_entered() {
    let relic = CardDefinition::artifact(OracleId::new("relic"), "Relic", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_chosen_color: true,
                ..Default::default()
            },
        }));
    let s = cast_to_enter_choice(relic);
    let s = option(&s, P0, 4); // green
    let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
    assert_eq!(s.characteristics(relic).unwrap().colors, vec![Color::Green]);
}

/// Casts an inline card from P0's hand and resolves it, up to its "as this
/// enters" choice.
fn cast_to_enter_choice(card: CardDefinition) -> GameState {
    let name = card.name.clone();
    let s = Scenario::new().card_in_hand(P0, card).build();
    let card = s.find_in_hand_named(P0, &name).unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

fn enter_options(s: &GameState) -> Vec<String> {
    match &s.pending {
        Some(Decision::EnterChoice { options, .. }) => options.clone(),
        other => panic!("expected an enter choice, got {other:?}"),
    }
}

fn try_name(s: &GameState, name: &str) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseName {
            player: P0,
            name: name.into(),
        },
        &ApplyFlags::NONE,
    )
}

/// Rule 614.12a: "As this enters, choose black or red": answered as any
/// color is, by its place among the five, and no other color is offered or
/// taken.
#[test]
fn choose_one_of_two_colors_as_it_enters() {
    let equity = CardDefinition::artifact(OracleId::new("equity"), "Equity", "{0}").with_ability(
        Ability::as_enters_choose_among(EnterChoiceKind::Color, &["black", "red"]),
    );
    let s = cast_to_enter_choice(equity);
    assert_eq!(queries::choice_order(&s), vec![2, 3]);
    assert_eq!(queries::choice_labels(&s)[2], "Black");
    let pick = |option| {
        apply(
            &s,
            GameAction::ChooseOption { player: P0, option },
            &ApplyFlags::NONE,
        )
    };
    for refused in [0, 1, 4] {
        assert!(pick(refused).is_err(), "{refused}");
    }
    let s = pick(3).unwrap();
    let equity = s.find_on_battlefield_named(P0, "Equity").unwrap();
    assert_eq!(s.object(equity).unwrap().chosen_color, Some(Color::Red));
}

/// Rule 614.12a: "As this enters, choose a card type other than creature.
/// Spells of the chosen type cost {1} more to cast."
#[test]
fn choose_a_card_type_as_it_enters() {
    let weaver = CardDefinition::artifact(OracleId::new("weaver"), "Weaver", "{0}")
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::CardType,
            &[
                "Artifact",
                "Battle",
                "Enchantment",
                "Instant",
                "Kindred",
                "Land",
                "Planeswalker",
                "Sorcery",
            ],
        ))
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().chosen_card_type(),
            amount: 1,
        }));
    let s = cast_to_enter_choice(weaver);
    assert_eq!(enter_options(&s).len(), 8);
    assert!(try_name(&s, "Creature").is_err());
    let s = name(&s, P0, "Instant");
    let weaver = s.find_on_battlefield_named(P0, "Weaver").unwrap();
    assert_eq!(
        s.object(weaver).unwrap().chosen_card_type,
        Some(CardType::Instant)
    );
    let spark = CardDefinition::instant(OracleId::new("spark"), "Spark", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new().card_in_hand(P0, spark).add_to(&s);
    let spark = s.find_in_hand_named(P0, "Spark").unwrap();
    assert!(
        cast_from(&s, P0, spark, vec![], Payment::from_pool()).is_err(),
        "it costs {{1}} more now"
    );
}

/// Rules 614.12a / 305.6: "As this land enters, choose a basic land type.
/// This land is the chosen type" (and so has that type's mana ability).
#[test]
fn choose_a_basic_land_type_as_it_enters() {
    let passage = CardDefinition::land(OracleId::new("passage"), "Passage")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::BasicLandType))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        }));
    let s = Scenario::new().card_in_hand(P0, passage).build();
    let s = play_land(&s, P0, &OracleId::new("passage"));
    assert_eq!(
        enter_options(&s),
        vec!["Plains", "Island", "Swamp", "Mountain", "Forest"]
    );
    assert!(try_name(&s, "Wastes").is_err());
    let s = name(&s, P0, "Island");
    let land = s.find_on_battlefield_named(P0, "Passage").unwrap();
    assert!(
        s.characteristics(land)
            .unwrap()
            .subtypes
            .contains(&"Island".to_string())
    );
    let ability = s
        .characteristics(land)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("the Island's mana ability (rule 305.6)");
    let s = apply(
        &s,
        GameAction::activate(P0, land, ability).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Rule 614.12a: "As this enters, choose Elemental, Elf, ..., or Treefolk".
#[test]
fn choose_among_listed_creature_types_as_it_enters() {
    let pennant = CardDefinition::artifact(OracleId::new("pennant"), "Pennant", "{0}")
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::CreatureType,
            &["Elemental", "Elf", "Faerie"],
        ));
    let s = cast_to_enter_choice(pennant);
    assert_eq!(enter_options(&s), vec!["Elemental", "Elf", "Faerie"]);
    assert!(try_name(&s, "Human").is_err());
    let s = name(&s, P0, "Elf");
    let pennant = s.find_on_battlefield_named(P0, "Pennant").unwrap();
    assert_eq!(
        s.object(pennant).unwrap().chosen_creature_type.as_deref(),
        Some("Elf")
    );
}

/// "Put a random creature card from among [the top cards] onto the
/// battlefield": no player chooses; only matching cards can be picked.
#[test]
fn a_random_choice_among_cards() {
    let barrel = with_ability(
        "Barrel",
        vec![],
        Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                },
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                count: 1,
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    );
    let mut seen = vec![];
    for seed in 0..8 {
        let s = Scenario::new()
            .seed(seed)
            .permanent(P0, barrel.clone())
            .library(P0, &[FOREST, BEAR_CUB, FOREST, SAVANNAH_LIONS, SERRA_ANGEL])
            .build();
        let me = s.find_on_battlefield_named(P0, "Barrel").unwrap();
        let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
        assert!(s.pending.is_none());
        let entered: Vec<OracleId> = [BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL, FOREST]
            .into_iter()
            .filter(|c| s.find_on_battlefield(P0, c).is_some())
            .collect();
        assert_eq!(entered.len(), 1, "one card, seed {seed}");
        assert!(entered[0] == BEAR_CUB || entered[0] == SAVANNAH_LIONS);
        seen.push(entered[0].clone());
    }
    assert!(seen.contains(&BEAR_CUB) && seen.contains(&SAVANNAH_LIONS));
}

/// Rule 608.2d: "distribute three stun counters among any number of tapped
/// creatures your opponents control": each chosen one gets at least one,
/// all are given out.
#[test]
fn distribute_counters_among_untargeted_creatures() {
    let stun = CounterKind::Named("stun".into());
    let wave = with_ability(
        "Wave",
        vec![],
        Effect::DistributeCounters {
            among: ObjectFilter::creature().opponent_controls().tapped(true),
            counter: stun.clone(),
            count: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .permanent(P0, wave)
        .battlefield_tapped(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let me = s.find_on_battlefield_named(P0, "Wave").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    let answer = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(answer(vec![bear, bear]).is_err(), "all three");
    assert!(
        answer(vec![bear, lions, angel]).is_err(),
        "the angel is untapped"
    );
    let s = answer(vec![bear, lions, bear]).unwrap();
    assert_eq!(s.object(bear).unwrap().counter(&stun), 2);
    assert_eq!(s.object(lions).unwrap().counter(&stun), 1);
}

/// Rules 114.4 / 607.2d: "Choose a creature type. You get an emblem with
/// 'Creatures you control of the chosen type get +3/+3'": the emblem's
/// ability refers to the type chosen as it was created.
#[test]
fn an_emblem_keeps_the_type_chosen_as_it_was_created() {
    let scion = with_ability(
        "Scion",
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::anthem(
                    ObjectFilter::creature().you_control().chosen_type(),
                    3,
                    3,
                )],
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, scion)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let me = s.find_on_battlefield_named(P0, "Scion").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    let s = name(&s, P0, "Bear");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.power(lions), Some(2));
}

/// Rules 614.12a / 205.3j: "As this enchantment enters, choose a
/// planeswalker type" (Deification): one of the planeswalker types, which
/// "of the chosen type" then matches.
#[test]
fn choose_a_planeswalker_type_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[DEIFICATION])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEIFICATION, vec![], Payment::from_pool()));
    let options = enter_options(&s);
    assert!(options.contains(&"Jace".to_string()) && options.contains(&"Ajani".to_string()));
    assert!(!options.contains(&"Elf".to_string()));
    assert!(try_name(&s, "Elf").is_err(), "a creature type isn't one");
    let s = name(&s, P0, "jace");
    let deification = s.find_on_battlefield(P0, &DEIFICATION).unwrap();
    assert_eq!(
        s.object(deification)
            .unwrap()
            .chosen_creature_type
            .as_deref(),
        Some("Jace")
    );
}

/// Rules 614.12a / 105.1 / 607.2d: "As this enters, choose two colors":
/// the second must differ from the first; "for each of the chosen colors
/// that spell is, you gain 1 life" counts both (Tablet of the Guilds).
#[test]
fn rule_614_12a_two_chosen_colors() {
    let one_if = |second: bool| Condition::Matches {
        what: Objects::Triggering,
        filter: if second {
            ObjectFilter::spell().second_chosen_color()
        } else {
            ObjectFilter::spell().chosen_color()
        },
    };
    let tablet = CardDefinition::artifact(OracleId::new("test-tablet"), "Test Tablet", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::SecondColor))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::IfElse {
                        condition: Box::new(one_if(false)),
                        then: Box::new(Amount::IfElse {
                            condition: Box::new(one_if(true)),
                            then: Box::new(Amount::Fixed(2)),
                            otherwise: Box::new(Amount::Fixed(1)),
                        }),
                        otherwise: Box::new(Amount::IfElse {
                            condition: Box::new(one_if(true)),
                            then: Box::new(Amount::Fixed(1)),
                            otherwise: Box::new(Amount::Fixed(0)),
                        }),
                    },
                },
            )
            .with_text("Whenever you cast a spell, for each of the chosen colors that spell is, you gain 1 life."),
        );
    let s = Scenario::new()
        .card_in_hand(P0, tablet)
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Tablet").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = option(&s, P0, 2); // black
    assert!(
        matches!(s.pending, Some(Decision::EnterChoice { .. })),
        "the second color: {:?}",
        s.pending
    );
    assert_eq!(queries::choice_labels(&s).len(), 5);
    // The first color isn't offered again; every color offered is accepted.
    let order = queries::choice_order(&s);
    assert_eq!(order, vec![0, 1, 3, 4], "black left out");
    for o in order {
        let answer = GameAction::ChooseOption {
            player: P0,
            option: o,
        };
        assert!(apply(&s, answer, &ApplyFlags::NONE).is_ok(), "option {o}");
    }
    let same = GameAction::ChooseOption {
        player: P0,
        option: 2,
    };
    assert!(
        apply(&s, same, &ApplyFlags::NONE).is_err(),
        "two different colors"
    );
    let s = option(&s, P0, 4); // green
    let tablet = s.find_on_battlefield_named(P0, "Test Tablet").unwrap();
    let o = s.object(tablet).unwrap();
    assert_eq!(
        (o.chosen_color, o.second_chosen_color),
        (Some(Color::Black), Some(Color::Green))
    );
    // A green spell is one of the chosen colors: 1 life.
    let elves = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast_from(&s, P0, elves, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 113.7a / 608.2d: a choice made as an ability resolves holds for the
/// rest of it although its source was sacrificed to activate it: the color,
/// creature type or card type of "all [...] of the chosen [...]", and the
/// color in an ability it grants.
#[test]
fn a_choice_outlives_the_source_sacrificed_for_it() {
    let sacrificed = |name: &str, targets: Vec<TargetSpec>, effect: Effect| {
        CardDefinition::creature(OracleId::new(name), name, "{1}", &[], 1, 4).with_ability(
            Ability::activated(vec![Cost::SacrificeThis], targets, effect),
        )
    };
    let destroy = |filter: ObjectFilter| Effect::Destroy(Objects::Matching(filter));
    let color = sacrificed(
        "By Color",
        vec![],
        Effect::seq(vec![
            Effect::ChooseColor,
            destroy(ObjectFilter::permanent().chosen_color()),
        ]),
    );
    let creature_type = sacrificed(
        "By Type",
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            destroy(ObjectFilter::permanent().chosen_type()),
        ]),
    );
    let card_type = sacrificed(
        "By Card Type",
        vec![],
        Effect::seq(vec![
            Effect::ChoosePermanentType,
            destroy(ObjectFilter::permanent().chosen_card_type()),
        ]),
    );
    let hexproof = sacrificed(
        "Hexproof",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::gain_ability(
                Objects::Target(0),
                Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
    );
    let bear = CardDefinition::creature(OracleId::new("bear"), "Bear", "{1}{G}", &["Bear"], 2, 2);
    let start = Scenario::new()
        .permanent(P0, color)
        .permanent(P0, creature_type)
        .permanent(P0, card_type)
        .permanent(P0, hexproof)
        .permanent(P1, bear)
        .battlefield(P1, &[PLAINS])
        .build();
    let bear = start.find_on_battlefield_named(P1, "Bear").unwrap();
    let gone = |s: &GameState| s.find_on_battlefield_named(P1, "Bear").is_none();
    let begin = |name: &str, targets: Vec<Target>| {
        let source = start.find_on_battlefield_named(P0, name).unwrap();
        resolve_top(&activate(&start, P0, source, 0, targets, Payment::default()).unwrap())
    };
    let s = begin("By Color", vec![]);
    assert!(!gone(&option(&s, P0, 3)), "red");
    assert!(gone(&option(&s, P0, 4)), "green");
    let s = begin("By Type", vec![]);
    assert!(!gone(&name(&s, P0, "Elf")));
    assert!(gone(&name(&s, P0, "Bear")));
    let s = begin("By Card Type", vec![]);
    let nth = |t: CardType| {
        CardType::PERMANENT_TYPES
            .iter()
            .position(|u| *u == t)
            .unwrap()
    };
    assert!(gone(&option(&s, P0, nth(CardType::Creature))));
    let s = option(&s, P0, nth(CardType::Land));
    assert!(!gone(&s));
    assert!(s.find_on_battlefield(P1, &PLAINS).is_none());
    let s = option(&begin("Hexproof", vec![Target::Object(bear)]), P0, 3);
    let filter = |c: Color| Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).color(c));
    let abilities = s.characteristics(bear).unwrap().abilities;
    assert!(abilities.contains(&filter(Color::Red)), "{abilities:?}");
}

/// Rules 614.12a / 201.4a: "As this enters, you and an opponent each choose a
/// card name other than a basic land card name. Spells with the chosen names
/// can't be cast": each names one, and both are "the chosen names".
#[test]
fn you_and_an_opponent_each_choose_a_card_name() {
    let chamber = CardDefinition::artifact(OracleId::new("chamber"), "Chamber", "{0}")
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::NotBasicLandCardName,
        ))
        .with_ability(Ability::as_enters_opponent_chooses(
            EnterChoiceKind::SecondCardName,
        ))
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().chosen_name(),
            casters: Who::Any,
        }));
    let s = Scenario::new()
        .card_in_hand(P0, chamber)
        .hand(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let id = s.find_in_hand_named(P0, "Chamber").unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    assert!(try_name(&s, "Forest").is_err(), "a basic land card name");
    let s = name(&s, P0, "Grizzly Bears");
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    let s = name(&s, P1, "Serra Angel");
    let castable =
        |card: &OracleId, targets| try_cast(&s, P0, card, targets, Payment::from_pool()).is_ok();
    assert!(!castable(&GRIZZLY_BEARS, vec![]));
    assert!(!castable(&SERRA_ANGEL, vec![]));
    assert!(castable(&LIGHTNING_BOLT, vec![Target::Player(P1)]));
}

/// Rules 608.2d / 205.3j: "Choose a planeswalker type. Until end of turn,
/// whenever you activate an ability of a planeswalker of that type, copy
/// that ability": any planeswalker type and nothing else, asked as it
/// resolves; what it made keeps the type chosen (608.2h).
#[test]
fn a_planeswalker_type_chosen_as_it_resolves() {
    let walker = |id: &str, subtype: &str| {
        CardDefinition::planeswalker(OracleId::new(id), id, "{0}", subtype, 3).with_ability(
            Ability::activated(vec![Cost::Loyalty(1)], vec![], Effect::gain_life(1))
                .with_text("+1: You gain 1 life."),
        )
    };
    let echo = CardDefinition::sorcery(OracleId::new("test-echo"), "Test Echo", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChoosePlaneswalkerType,
            Effect::delayed(
                mtg_engine::state::DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::Source(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Planeswalker)
                                .chosen_type(),
                        )),
                ))),
                Effect::CopyAbility {
                    target: Objects::TriggeringOther,
                },
            ),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, echo)
        .permanent(P0, walker("A Jace", "Jace"))
        .permanent(P0, walker("An Ajani", "Ajani"))
        .build();
    let card = s.find_in_hand_named(P0, "Test Echo").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_prompt_from_catalog("the planeswalker type", &s);
    let words = mtg_engine::queries::pending_description(&s).unwrap();
    assert_eq!(words.text, "Choose a planeswalker type");
    assert!(try_name(&s, "Elf").is_err());
    assert!(try_name(&s, "Forest").is_err());
    let s = name(&s, P0, "jace");
    assert!(s.pending.is_none());
    let gained = |walker: &str| {
        let id = s.find_on_battlefield_named(P0, walker).unwrap();
        let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
        resolve_stack(&s).player(P0).life - 20
    };
    assert_eq!(gained("A Jace"), 2, "the ability and its copy");
    assert_eq!(gained("An Ajani"), 1);
}
