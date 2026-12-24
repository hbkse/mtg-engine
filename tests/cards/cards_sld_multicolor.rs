//! Behaviour tests for the multicolour cards of Secret Lair Drop (SLD): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The opponent gets three Walkers on your upkeep; tapping Hansk kills one,
/// and its death draws a card. Your own Zombie dying doesn't.
#[test]
fn hansk_slayer_zealot_hunts_walkers() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[HANSK_SLAYER_ZEALOT, WALKING_CORPSE])
            .hand(P0, &[SHOCK]),
        P0,
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let walkers: Vec<_> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name == "Walker")
        .collect();
    assert_eq!(walkers.len(), 3);
    assert_eq!(pt(&s, walkers[0]), (2, 2));
    let hand = s.player(P0).hand.len();
    let shot = use_ability(
        &s,
        P0,
        &HANSK_SLAYER_ZEALOT,
        "2 damage",
        vec![Target::Object(walkers[0])],
    );
    let s = resolve_stack(&shot.unwrap());
    assert!(!s.permanents_controlled_by(P1).contains(&walkers[0]));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(corpse)]);
    assert!(s.stack.is_empty());
}

/// Skulk, and as many cards as his power as it resolves.
#[test]
fn gregor_shrewd_magistrate_draws_his_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GREGOR_SHREWD_MAGISTRATE])
        .battlefield(P1, &[GRIZZLY_BEARS, ELVISH_MYSTIC])
        .hand(P0, &[GIANT_GROWTH])
        .unknown_library(P0, 10)
        .step(Step::DeclareAttackers)
        .build();
    let gregor = bf(&s, P0, &GREGOR_SHREWD_MAGISTRATE);
    let blockers = to_declare_blockers(&attack(&s, P0, &[gregor], P1));
    let theirs = |c: &OracleId| bf(&s, P1, c);
    assert!(try_declare_blocks(&blockers, P1, &[(theirs(&GRIZZLY_BEARS), gregor)]).is_err());
    assert!(try_declare_blocks(&blockers, P1, &[(theirs(&ELVISH_MYSTIC), gregor)]).is_ok());
    let s = hit_unblocked(&s, gregor);
    let s = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    let s = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(gregor)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Two Walkers as she enters; with both attacking beside her she's
/// indestructible, with one she isn't.
#[test]
fn enkira_hostile_scavenger_leads_walkers() {
    let s = Scenario::new()
        .hand(P0, &[ENKIRA_HOSTILE_SCAVENGER])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&play(&s, P0, &ENKIRA_HOSTILE_SCAVENGER, vec![]));
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
    assert!(s.find_on_battlefield_named(P0, "Walker").is_some());

    for (zombies, indestructible) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[ENKIRA_HOSTILE_SCAVENGER, GRIZZLY_BEARS])
            .battlefield(P0, &vec![WALKING_CORPSE; 2])
            .step(Step::DeclareAttackers)
            .build();
        let enkira = bf(&s, P0, &ENKIRA_HOSTILE_SCAVENGER);
        let mut attackers = vec![enkira, bf(&s, P0, &GRIZZLY_BEARS)];
        attackers.extend(
            s.find_all_on_battlefield(P0, &WALKING_CORPSE)
                .into_iter()
                .take(zombies),
        );
        let s = resolve_stack(&attack(&s, P0, &attackers, P1));
        assert_eq!(
            s.has_keyword(enkira, Keyword::Indestructible),
            indestructible
        );
    }
}

/// She must be blocked only while equipped.
#[test]
fn enkira_hostile_scavenger_must_be_blocked_while_equipped() {
    for equipped in [false, true] {
        let mut scenario = Scenario::new()
            .battlefield(P0, &[ENKIRA_HOSTILE_SCAVENGER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .step(Step::DeclareAttackers);
        if equipped {
            scenario = scenario.attached(P0, &BONESPLITTER, P0, &ENKIRA_HOSTILE_SCAVENGER);
        }
        let s = scenario.build();
        let s = attack(&s, P0, &[bf(&s, P0, &ENKIRA_HOSTILE_SCAVENGER)], P1);
        let s = to_declare_blockers(&s);
        assert_eq!(try_declare_blocks(&s, P1, &[]).is_err(), equipped);
    }
}

/// Her mana pays for an artifact spell, not for a creature.
#[test]
fn hargilde_kindly_runechanter_pays_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[HARGILDE_KINDLY_RUNECHANTER])
        .hand(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let hargilde = bf(&s, P0, &HARGILDE_KINDLY_RUNECHANTER);
    let i = s
        .abilities_of(hargilde)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, hargilde, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    bf(&play(&s, P0, &MIND_STONE, vec![]), P0, &MIND_STONE);
}

/// Eleven cards after the draw: a free instant or sorcery. Ten: nothing. And
/// eleven may be kept.
#[test]
fn cecily_haunted_mage_casts_with_eleven_cards() {
    for (others, offered) in [(8, false), (9, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[CECILY_HAUNTED_MAGE])
            .hand(P0, &[LAVA_AXE])
            .unknown_hand(P0, others)
            .unknown_library(P0, 5)
            .step(Step::DeclareAttackers)
            .build();
        assert_eq!(s.max_hand_size(P0), Some(11));
        assert_eq!(s.max_hand_size(P1), Some(7));
        let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &CECILY_HAUNTED_MAGE)], P1));
        assert_eq!(s.player(P0).life, 19);
        assert_eq!(s.player(P0).hand.len(), others + 2);
        assert_eq!(s.pending.is_some(), offered);
        if offered {
            let axe = s.find_in_hand(P0, &LAVA_AXE).unwrap();
            let s = cast_from(&s, P0, axe, vec![Target::Player(P1)], free()).unwrap();
            assert_eq!(resolve_stack(&s).player(P1).life, 15);
        }
    }
}

/// The second spell each turn, not the first or third: untap a creature, and
/// a Clue.
#[test]
fn elmar_ulvenwald_informant_investigates_on_the_second_spell() {
    let mut s = Scenario::new()
        .battlefield(P0, &[ELMAR_ULVENWALD_INFORMANT])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    for clues in [0, 1, 1] {
        s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![Target::Object(giant)]);
        }
        s = resolve_stack(&s);
        assert_eq!(
            s.find_all_on_battlefield(P0, &cards::token_ids::CLUE).len(),
            clues
        );
        assert_eq!(s.object(giant).unwrap().tapped, clues == 0);
    }
}

/// A charge counter as Immard enters (there's none to remove, rule 608.2d);
/// removing it as he attacks deals 4 damage or protects him.
#[test]
fn immard_the_stormcleaver_spends_his_charge() {
    let s = Scenario::new()
        .hand(P0, &[IMMARD_THE_STORMCLEAVER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&play(&s, P0, &IMMARD_THE_STORMCLEAVER, vec![]));
    assert!(s.pending.is_none());
    let charge = CounterKind::Named("charge".into());
    let immard = bf(&s, P0, &IMMARD_THE_STORMCLEAVER);
    assert_eq!(s.object(immard).unwrap().counter(&charge), 1);

    let s = Scenario::new()
        .battlefield(P0, &[IMMARD_THE_STORMCLEAVER])
        .counters(P0, &IMMARD_THE_STORMCLEAVER, charge.clone(), 1)
        .step(Step::DeclareAttackers)
        .build();
    let immard = bf(&s, P0, &IMMARD_THE_STORMCLEAVER);
    let s = resolve_top(&attack(&s, P0, &[immard], P1));
    let put = option(&s, P0, 0);
    assert_eq!(put.object(immard).unwrap().counter(&charge), 2);
    assert!(put.stack.is_empty() && put.pending.is_none());
    let removed = option(&s, P0, 1);
    assert_eq!(removed.object(immard).unwrap().counter(&charge), 0);
    let s = choose_targets(&option(&removed, P0, 0), P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 16);
    let s = resolve_top(&option(&removed, P0, 1));
    assert!(s.has_keyword(immard, Keyword::Lifelink));
    assert!(s.has_keyword(immard, Keyword::Indestructible));
}

/// The new Treasure (mana value 0) becomes an artifact with mana value 1,
/// tapped; an artifact creature can't be sacrificed for it.
#[test]
fn iron_man_titan_of_innovation_upgrades_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_TITAN_OF_INNOVATION, MEMNITE, MIND_STONE])
        .library(P0, &[SOL_RING, MIND_STONE, GRIZZLY_BEARS, BONESPLITTER])
        .step(Step::DeclareAttackers)
        .build();
    let s = resolve_top(&attack(
        &s,
        P0,
        &[bf(&s, P0, &IRON_MAN_TITAN_OF_INNOVATION)],
        P1,
    ));
    let treasure = bf(&s, P0, &cards::token_ids::TREASURE);
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::Sacrifice {
                candidates,
                optional: true,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2);
    assert!(candidates.contains(&treasure) && !candidates.contains(&bf(&s, P0, &MEMNITE)));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = choose(&s, P0, vec![treasure]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2);
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    assert!(s.object(bf(&s, P0, &SOL_RING)).unwrap().tapped);
}

/// He counts himself and your other creatures, not your opponent's.
#[test]
fn black_panther_wakandan_king_surveys_the_realm() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[BLACK_PANTHER_WAKANDAN_KING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let mut s = s;
    for (n, card) in [(1, &BLACK_PANTHER_WAKANDAN_KING), (2, &GRIZZLY_BEARS)] {
        s = play(&s, P0, card, vec![]);
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![Target::Object(forest)]);
        }
        assert_eq!(s.stack.len(), 1);
        s = resolve_top(&s);
        assert_eq!(
            s.object(forest)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            n
        );
    }
}

/// All the counters move, with that much life and a card; with none to
/// move, or onto the same land (rule 122.5), nothing.
#[test]
fn black_panther_wakandan_king_mines_vibranium() {
    for (land, counters, onto, life, cards) in [
        (FOREST, 3, GRIZZLY_BEARS, 23, 1),
        (FOREST, 0, GRIZZLY_BEARS, 20, 0),
        (DRYAD_ARBOR, 2, DRYAD_ARBOR, 20, 0),
    ] {
        let mut scenario = Scenario::new()
            .battlefield(
                P0,
                &[BLACK_PANTHER_WAKANDAN_KING, land.clone(), GRIZZLY_BEARS],
            )
            .mana(P0, ManaType::Green, 3)
            .unknown_library(P0, 5);
        if counters > 0 {
            scenario = scenario.counters(P0, &land, CounterKind::PlusOnePlusOne, counters);
        }
        let s = scenario.build();
        let (from, to) = (bf(&s, P0, &land), bf(&s, P0, &onto));
        let targets = vec![Target::Object(from), Target::Object(to)];
        let s = use_ability(
            &s,
            P0,
            &BLACK_PANTHER_WAKANDAN_KING,
            "Mine Vibranium",
            targets,
        );
        let s = resolve_top(&s.unwrap());
        assert_eq!(
            s.object(to).unwrap().counter(&CounterKind::PlusOnePlusOne),
            counters
        );
        assert_eq!(s.player(P0).life, life);
        assert_eq!(s.player(P0).hand.len(), cards);
    }
}

/// Her power counts the Equipment she just picked up, an opponent's too.
#[test]
fn amy_rose_shares_her_power() {
    let s = Scenario::new()
        .battlefield(P0, &[AMY_ROSE, GRIZZLY_BEARS])
        .battlefield(P1, &[BONESPLITTER])
        .step(Step::DeclareAttackers)
        .build();
    let (amy, bears) = (bf(&s, P0, &AMY_ROSE), bf(&s, P0, &GRIZZLY_BEARS));
    let splitter = bf(&s, P1, &BONESPLITTER);
    let s = attack(&s, P0, &[amy, bears], P1);
    let with = choose_targets(
        &s,
        P0,
        vec![Target::Object(splitter), Target::Object(bears)],
    );
    let with = resolve_top(&with);
    assert_eq!(with.object(splitter).unwrap().attached_to, Some(amy));
    assert_eq!(pt(&with, amy), (5, 3));
    assert_eq!(pt(&with, bears), (7, 2));
    let without = choose_targets(&s, P0, vec![Target::Unchosen, Target::Object(bears)]);
    let without = resolve_top(&without);
    assert_eq!(pt(&without, bears), (5, 2));
    let on_herself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Unchosen, Target::Object(amy)],
    };
    assert!(apply(&s, on_herself, &ApplyFlags::NONE).is_err());
}

/// The opponent chooses: discard a card, even with an empty hand (rule
/// 701.55b), or let you put a Construct, Robot or Vehicle in.
#[test]
fn dr_eggman_offers_a_villainous_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[DR_EGGMAN])
        .hand(P0, &[MEMNITE, SMUGGLERS_COPTER, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 5)
        .build();
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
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
    let discarded = option(&s, P1, 0);
    assert!(discarded.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(discarded.stack.is_empty() && discarded.pending.is_none());
    let s = option(&s, P1, 1);
    let hand = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let bears = GameAction::ChooseObjects {
        player: P0,
        objects: vec![hand(&GRIZZLY_BEARS)],
    };
    assert!(apply(&s, bears, &ApplyFlags::NONE).is_err());
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).hand.len(), 4);
    bf(
        &choose(&s, P0, vec![hand(&SMUGGLERS_COPTER)]),
        P0,
        &SMUGGLERS_COPTER,
    );
    bf(&choose(&s, P0, vec![hand(&MEMNITE)]), P0, &MEMNITE);

    let empty = Scenario::new()
        .battlefield(P0, &[DR_EGGMAN])
        .hand(P0, &[MEMNITE])
        .unknown_library(P0, 5);
    let s = option(&through_end_step(&empty.build()), P1, 0);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_hand(P0, &MEMNITE).is_some());
}

/// A creature token's death, once a turn; a card's death isn't one.
#[test]
fn joel_resolute_survivor_mourns_one_token_a_turn() {
    let soldier = || CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1);
    let mut s = Scenario::new()
        .battlefield(P0, &[JOEL_RESOLUTE_SURVIVOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, soldier())
        .permanent(P0, soldier())
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .build();
    let joel = bf(&s, P0, &JOEL_RESOLUTE_SURVIVOR);
    let soldier = |s: &GameState, p| s.find_on_battlefield_named(p, "Soldier Token").unwrap();
    let shot = [
        (bf(&s, P1, &GRIZZLY_BEARS), 0),
        (soldier(&s, P1), 1),
        (soldier(&s, P0), 1),
    ];
    for (i, (target, counters)) in shot.into_iter().enumerate() {
        s = resolve_stack(&play(&s, P0, &SHOCK, vec![Target::Object(target)]));
        assert_eq!(
            s.object(joel)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            counters
        );
        assert_eq!(s.player(P0).hand.len(), 2 - i + counters as usize);
    }
}

/// Three mana, three Cordyceps Infected for you, and Abby for your opponent.
#[test]
fn abby_merciless_soldier_enters_under_an_opponents_control() {
    let s = Scenario::new()
        .hand(P0, &[ABBY_MERCILESS_SOLDIER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &ABBY_MERCILESS_SOLDIER,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let tokens = s.permanents_controlled_by(P0);
    assert_eq!(tokens.len(), 3);
    assert_eq!(
        s.characteristics(tokens[0]).unwrap().name,
        "Cordyceps Infected"
    );
    assert_eq!(pt(&s, tokens[0]), (1, 1));
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    let abby = bf(&s, P1, &ABBY_MERCILESS_SOLDIER);
    assert_eq!(s.object(abby).unwrap().owner, P0);
}

/// 2 life and another creature: 2 damage and indestructible. She can't
/// sacrifice herself.
#[test]
fn ellie_vengeful_hunter_sacrifices_another() {
    let s = Scenario::new()
        .battlefield(P0, &[ELLIE_VENGEFUL_HUNTER, GRIZZLY_BEARS])
        .build();
    let ellie = bf(&s, P0, &ELLIE_VENGEFUL_HUNTER);
    let i = ability_index(&s, ellie, "Pay 2 life");
    let at = |sacrificed| {
        activate(
            &s,
            P0,
            ellie,
            i,
            vec![Target::Player(P1)],
            sacrificing(sacrificed),
        )
    };
    assert!(at(ellie).is_err());
    let s = at(bf(&s, P0, &GRIZZLY_BEARS)).unwrap();
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.has_keyword(ellie, Keyword::Indestructible));
}

/// One trigger for the attack, X the greatest power among the artifact
/// creatures attacking, not the others'.
#[test]
fn aloy_savior_of_meridian_discovers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ALOY_SAVIOR_OF_MERIDIAN, MEMNITE, BRONZE_SABLE, HILL_GIANT],
        )
        .library(P0, &[FOREST, HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let [memnite, sable, giant] = [&MEMNITE, &BRONZE_SABLE, &HILL_GIANT].map(|c| bf(&s, P0, c));
    let alone = attack(&s, P0, &[giant], P1);
    assert!(alone.stack.is_empty());
    let s = attack(&s, P0, &[memnite, sable, giant], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    bf(&s, P0, &GRIZZLY_BEARS);
}

/// Rule 608.2h: an attacker that died in response counts with the power it
/// last had.
#[test]
fn aloy_savior_of_meridian_remembers_a_dead_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[ALOY_SAVIOR_OF_MERIDIAN, MEMNITE, BRONZE_SABLE])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let [memnite, sable] = [&MEMNITE, &BRONZE_SABLE].map(|c| bf(&s, P0, c));
    let s = attack(&s, P0, &[memnite, sable], P1);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(sable)]);
    assert!(s.find_in_graveyard(P0, &BRONZE_SABLE).is_some());
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { choice: EffectChoice::CastIfAble { card, .. }, .. }) if card == bears
    ));
}

/// The lone attacker of a player gains double strike or can't be blocked;
/// another attacker of a planeswalker doesn't matter, one of the player does.
#[test]
fn jin_sakai_ghost_of_tsushima_helps_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[JIN_SAKAI_GHOST_OF_TSUSHIMA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, JACE_BELEREN])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let (jin, bears) = (
        bf(&s, P0, &JIN_SAKAI_GHOST_OF_TSUSHIMA),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    assert!(attack(&s, P0, &[jin, bears], P1).pending.is_none());
    let jace = AttackTarget::Planeswalker(bf(&s, P1, &JACE_BELEREN));
    let attackers = [(bears, AttackTarget::Player(P1)), (jin, jace)]
        .map(|(attacker, target)| AttackDeclaration { attacker, target });
    let apart = act(
        &s,
        GameAction::declare_attackers(P0, attackers.to_vec()).build(),
    );
    assert!(matches!(apart.pending, Some(Decision::TriggerMode { .. })));
    let standoff = resolve_top(&option(&apart, P0, 0));
    assert!(standoff.has_keyword(bears, Keyword::DoubleStrike));
    assert!(!standoff.has_keyword(jin, Keyword::DoubleStrike));

    let ghost = resolve_top(&option(&attack(&s, P0, &[jin], P1), P0, 1));
    let ghost = advance_until(&ghost, |s| {
        !s.stack.is_empty() || s.turn.step == Step::EndOfCombat
    });
    assert_eq!(ghost.player(P1).life, 18);
    assert_eq!(resolve_top(&ghost).player(P0).hand.len(), 1);
}

/// Rule 603.4: "if no other creatures are attacking that player" is checked
/// again as it resolves: Ellie's attacking token, made first, spoils it.
#[test]
fn jin_sakai_ghost_of_tsushima_checks_again() {
    let s = Scenario::new()
        .battlefield(P0, &[JIN_SAKAI_GHOST_OF_TSUSHIMA, ELLIE_BRICK_MASTER])
        .step(Step::DeclareAttackers)
        .build();
    let jin = bf(&s, P0, &JIN_SAKAI_GHOST_OF_TSUSHIMA);
    let s = option(&attack(&s, P0, &[jin], P1), P0, 0);
    let ellie = bf(&s, P0, &ELLIE_BRICK_MASTER);
    assert_eq!(s.stack[1].source_object(), ellie);
    let s = resolve_stack(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Cordyceps Infected")
            .is_some()
    );
    assert!(!s.has_keyword(jin, Keyword::DoubleStrike));
}

/// Another legendary creature: the opponent sacrifices a nontoken creature,
/// loses 3 life, and you draw. A token sacrificed draws nothing.
#[test]
fn baron_vladimir_harkonnen_taxes_the_opponent() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BARON_VLADIMIR_HARKONNEN,
                ISAMARU_HOUND_OF_KONDA,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .permanent(
            P1,
            CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1),
        )
        .hand(P0, &[DIABOLIC_EDICT])
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 5)
        .build();
    let baron = bf(&s, P0, &BARON_VLADIMIR_HARKONNEN);
    let i = ability_index(&s, baron, "Sacrifice another legendary");
    let at = |sacrificed| {
        activate(
            &s,
            P0,
            baron,
            i,
            vec![Target::Player(P1)],
            sacrificing(sacrificed),
        )
    };
    assert!(at(baron).is_err());
    assert!(at(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    let s = resolve_stack(&at(bf(&s, P0, &ISAMARU_HOUND_OF_KONDA)).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = play(&s, P0, &DIABOLIC_EDICT, vec![Target::Player(P1)]);
    assert!(s.permanents_controlled_by(P1).is_empty());
    assert!(s.stack.is_empty());
}

/// Two lands a turn, a counter for each; a Desert also gives keywords.
#[test]
fn chani_blade_of_sietch_tabr_rewards_a_desert() {
    let mut s = Scenario::new()
        .battlefield(P0, &[CHANI_BLADE_OF_SIETCH_TABR, GRIZZLY_BEARS])
        .hand(P0, &[FOREST, DESERT, ISLAND])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    for (n, land) in [(1, &FOREST), (2, &DESERT)] {
        s = play_land(&s, P0, land);
        s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        assert_eq!(
            s.object(bears)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            n
        );
        for keyword in [Keyword::Vigilance, Keyword::Hexproof, Keyword::Haste] {
            assert_eq!(s.has_keyword(bears, keyword), n == 2);
        }
    }
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, island).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Sophina, Spearsage Deserter: a Clue for each nontoken attacking creature.
#[test]
fn sophina_investigates_for_each_nontoken_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[SOPHINA_SPEARSAGE_DESERTER, RAGING_GOBLIN, HILL_GIANT])
        .battlefield(P0, &[LAVALEAPER])
        .hand(P0, &[DRAGON_FODDER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = to_declare_attackers(&play(&s, P0, &DRAGON_FODDER, vec![]));
    let token = s.find_on_battlefield_named(P0, "Goblin Token").unwrap();
    let attackers = [
        bf(&s, P0, &SOPHINA_SPEARSAGE_DESERTER),
        bf(&s, P0, &RAGING_GOBLIN),
        token,
    ];
    let s = resolve_stack(&attack(&s, P0, &attackers, P1));
    let clues = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Clue Token")
        .count();
    assert_eq!(clues, 2, "not the token, nor the Giant at home");
}

/// Othelm, Sigardian Outcast: returns a creature card that died this turn,
/// tapped; not one that was milled, nor a noncreature card.
#[test]
fn othelm_returns_a_creature_that_died_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[OTHELM_SIGARDIAN_OUTCAST, GRIZZLY_BEARS, SOL_RING])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard_this_turn(P0, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, DISENCHANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let ring = Target::Object(bf(&s, P0, &SOL_RING));
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![bears]);
    let s = play(&s, P0, &DISENCHANT, vec![ring]);
    let back = |card: &OracleId| {
        let card = s.find_in_graveyard(P0, card).unwrap();
        use_ability(
            &s,
            P0,
            &OTHELM_SIGARDIAN_OUTCAST,
            "Return it",
            vec![Target::Object(card)],
        )
    };
    assert!(back(&HILL_GIANT).is_err());
    assert!(back(&SERRA_ANGEL).is_err(), "put there from the library");
    assert!(back(&SOL_RING).is_err());
    let s = resolve_top(&back(&GRIZZLY_BEARS).unwrap());
    assert!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
}

/// Wernog, Rider's Chaplain: the opponent investigates or loses 1 life, and
/// you investigate once, and once more if they did; entering and leaving.
#[test]
fn wernog_offers_a_clue_as_he_enters_and_leaves() {
    let clues = |s: &GameState, p| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Clue Token")
            .count()
    };
    let s = Scenario::new()
        .hand(P0, &[WERNOG_RIDERS_CHAPLAIN, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &WERNOG_RIDERS_CHAPLAIN,
        vec![],
        Payment::from_pool(),
    );
    let asked = resolve_stack(&s);
    let refused = option(&asked, P1, 0);
    assert_eq!((clues(&refused, P0), clues(&refused, P1)), (1, 0));
    assert_eq!(refused.player(P1).life, 19);
    let s = option(&asked, P1, 1);
    assert_eq!((clues(&s, P0), clues(&s, P1)), (2, 1));
    assert_eq!(s.player(P1).life, 20);
    // Leaving the battlefield.
    let wernog = bf(&s, P0, &WERNOG_RIDERS_CHAPLAIN);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wernog)],
        Payment::from_pool(),
    );
    let s = option(&resolve_stack(&s), P1, 0);
    assert_eq!((clues(&s, P0), clues(&s, P1)), (3, 1));
    assert_eq!(s.player(P1).life, 19);
}

/// The Howling Abomination: trample from your third spell of the turn.
#[test]
fn the_howling_abomination_tramples_after_three_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HOWLING_ABOMINATION])
        .hand(P0, &[ORNITHOPTER, ORNITHOPTER, ORNITHOPTER])
        .build();
    let howler = bf(&s, P0, &THE_HOWLING_ABOMINATION);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert!(!s.has_keyword(howler, Keyword::Trample));
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert!(s.has_keyword(howler, Keyword::Trample));
}

/// The Howling Abomination: any spell that targets it, whoever's, but no
/// ability.
#[test]
fn the_howling_abomination_grows_when_a_spell_targets_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_HOWLING_ABOMINATION])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let howler = bf(&s, P0, &THE_HOWLING_ABOMINATION);
    let pinged = use_ability(
        &s,
        P1,
        &PRODIGAL_SORCERER,
        "damage",
        vec![Target::Object(howler)],
    )
    .unwrap();
    assert_eq!(pinged.stack.len(), 1);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(howler)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, howler), (7, 7));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// Zethi, Arcane Blademaster: kicked twice, she exiles up to two instant
/// cards with a kick counter on each; unkicked, none.
#[test]
fn zethi_exiles_an_instant_for_each_kick() {
    let s = Scenario::new()
        .hand(P0, &[ZETHI_ARCANE_BLADEMASTER])
        .graveyard(P0, &[LIGHTNING_BOLT, GIANT_GROWTH, OPT, DIVINATION])
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let kicked_times = |times| {
        let payment = Payment {
            additional: vec![AdditionalCost::Kicker { times }],
            ..Payment::from_pool()
        };
        let payment = if times == 0 {
            Payment::from_pool()
        } else {
            payment
        };
        resolve_top(&cast(&s, P0, &ZETHI_ARCANE_BLADEMASTER, vec![], payment))
    };
    let unkicked = kicked_times(0);
    assert!(
        apply(
            &unkicked,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(
                    unkicked.find_in_graveyard(P0, &OPT).unwrap()
                )]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to none"
    );
    let s = kicked_times(2);
    let [bolt, growth, opt, sorcery] = [&LIGHTNING_BOLT, &GIANT_GROWTH, &OPT, &DIVINATION]
        .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()));
    let theirs = Target::Object(s.find_in_graveyard(P1, &SHOCK).unwrap());
    let targeting = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(targeting(vec![sorcery]).is_err());
    assert!(targeting(vec![theirs]).is_err());
    assert!(targeting(vec![bolt, growth, opt]).is_err());
    let s = resolve_top(&targeting(vec![bolt, growth]).unwrap());
    let kick = CounterKind::Named("kick".into());
    for card in [&LIGHTNING_BOLT, &GIANT_GROWTH] {
        assert_eq!(s.object(exiled(&s, card)).unwrap().counter(&kick), 1);
    }
}

/// Zethi attacking: each exiled card you own with a kick counter is copied,
/// and the copies may be cast, paying for them; the cards stay in exile.
#[test]
fn zethi_attacking_casts_copies_of_the_kicked_instants() {
    let kick = || CounterKind::Named("kick".into());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZETHI_ARCANE_BLADEMASTER])
        .exile(P0, &[LIGHTNING_BOLT, GIANT_GROWTH, OPT])
        .exile(P1, &[SHOCK])
        .counters(P0, &LIGHTNING_BOLT, kick(), 1)
        .counters(P0, &GIANT_GROWTH, kick(), 1)
        .counters(P1, &SHOCK, kick(), 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let zethi = bf(&s, P0, &ZETHI_ARCANE_BLADEMASTER);
    let s = resolve_top(&attack(&s, P0, &[zethi], P1));
    let copies = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) => copies.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(copies.len(), 2, "not the Opt, nor the opponent's Shock");
    let bolt = *copies
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Lightning Bolt")
        .unwrap();
    let growth = *copies.iter().find(|id| **id != bolt).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            growth,
            vec![Target::Object(zethi)],
            Payment::from_pool()
        )
        .is_err(),
        "no green mana"
    );
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let s = resolve_stack(&option(&s, P0, 0));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.exile.len(), 4, "the cards themselves stay");
}

/// Tadeas, Juniper Ascendant: hexproof unless he's attacking.
#[test]
fn tadeas_has_hexproof_unless_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TADEAS_JUNIPER_ASCENDANT])
        .build();
    let tadeas = bf(&s, P0, &TADEAS_JUNIPER_ASCENDANT);
    assert!(s.has_keyword(tadeas, Keyword::Hexproof));
    let s = attack(&s, P0, &[tadeas], P1);
    assert!(!s.has_keyword(tadeas, Keyword::Hexproof));
}

/// Tadeas: an attacker with reach untaps and can't be blocked by a creature
/// with greater power, as the powers are when blocks are declared.
#[test]
fn tadeas_untaps_attackers_with_reach_and_weakens_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TADEAS_JUNIPER_ASCENDANT, GIANT_SPIDER, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH])
        .hand(P1, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let spider = bf(&s, P0, &GIANT_SPIDER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[spider, cub], P1);
    assert_eq!(s.stack.len(), 1, "only the Spider has reach");
    let s = resolve_top(&s);
    assert!(!s.object(spider).unwrap().tapped);
    assert!(s.object(cub).unwrap().tapped);
    let blocks = to_declare_blockers(&s);
    assert!(try_declare_blocks(&blocks, P1, &[(giant, spider)]).is_err());
    assert!(try_declare_blocks(&blocks, P1, &[(giant, cub)]).is_ok());
    assert!(try_declare_blocks(&blocks, P1, &[(bears, spider)]).is_ok());
    // The attacker grows after the ability resolved.
    let grown = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(spider)],
        Payment::from_pool(),
    ));
    let blocks = to_declare_blockers(&grown);
    assert!(try_declare_blocks(&blocks, P1, &[(giant, spider)]).is_ok());
    // A blocker grows after it resolved.
    let s = act(&s, GameAction::pass(P0));
    let bigger = resolve_top(&cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let blocks = to_declare_blockers(&bigger);
    assert!(try_declare_blocks(&blocks, P1, &[(bears, spider)]).is_err());
}

/// Tadeas: one card when one or more of your creatures connect.
#[test]
fn tadeas_draws_one_card_for_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TADEAS_JUNIPER_ASCENDANT, BEAR_CUB, HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let attackers = [bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT)];
    let s = advance_until(&attack(&s, P0, &attackers, P1), |s| {
        s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Lara Croft: exiles a legendary artifact or land card from any graveyard
/// with a discovery counter on it.
#[test]
fn lara_croft_marks_a_legendary_card_from_a_graveyard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LARA_CROFT_TOMB_RAIDER])
        .graveyard(P0, &[SOL_RING, FOREST, KARAKAS])
        .graveyard(P1, &[MOX_AMBER])
        .build();
    let lara = bf(&s, P0, &LARA_CROFT_TOMB_RAIDER);
    let s = attack(&s, P0, &[lara], P1);
    let target = |p, card: &OracleId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(s.find_in_graveyard(p, card).unwrap())],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(P0, &SOL_RING).is_err(), "not legendary");
    assert!(target(P0, &FOREST).is_err(), "not legendary");
    assert!(target(P0, &KARAKAS).is_ok());
    let s = resolve_top(&target(P1, &MOX_AMBER).unwrap());
    let mox = exiled(&s, &MOX_AMBER);
    let discovery = CounterKind::Named("discovery".into());
    assert_eq!(s.object(mox).unwrap().counter(&discovery), 1);
}

/// Lara Croft: one card with a discovery counter may be played this turn,
/// whoever owns it.
#[test]
fn lara_croft_plays_one_discovered_card_a_turn() {
    let discovery = || CounterKind::Named("discovery".into());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LARA_CROFT_TOMB_RAIDER])
        .exile(P0, &[KARAKAS, GRIZZLY_BEARS])
        .exile(P1, &[MOX_AMBER])
        .counters(P0, &KARAKAS, discovery(), 1)
        .counters(P1, &MOX_AMBER, discovery(), 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let lara = bf(&s, P0, &LARA_CROFT_TOMB_RAIDER);
    let mox = exiled(&s, &MOX_AMBER);
    let karakas = exiled(&s, &KARAKAS);
    let land = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, karakas).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_top(&attack(&s, P0, &[lara], P1));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let played = land(&s).unwrap();
    assert!(
        cast_from(&played, P0, mox, vec![], Payment::default()).is_err(),
        "one card"
    );
    let cast = resolve_top(&cast_from(&s, P0, mox, vec![], Payment::default()).unwrap());
    assert!(cast.find_on_battlefield(P0, &MOX_AMBER).is_some());
    assert!(land(&cast).is_err());
    let next = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(land(&next).is_err(), "only this turn");
}

/// Lara Croft: with no target the marked cards may still be played; no
/// Treasure without an attack.
#[test]
fn lara_croft_needs_no_target_and_raids_only_after_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LARA_CROFT_TOMB_RAIDER])
        .exile(P1, &[KARAKAS])
        .counters(P1, &KARAKAS, CounterKind::Named("discovery".into()), 1)
        .build();
    let lara = bf(&s, P0, &LARA_CROFT_TOMB_RAIDER);
    let home = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(
        home.find_on_battlefield_named(P0, "Treasure Token")
            .is_none()
    );
    let s = attack(&s, P0, &[lara], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    let s = advance_until(&resolve_top(&s), |s| s.turn.step == Step::PostcombatMain);
    let karakas = exiled(&s, &KARAKAS);
    let s = act(&s, GameAction::play_land(P0, karakas).build());
    assert!(s.find_on_battlefield(P0, &KARAKAS).is_some());
}

/// The Fifteenth Doctor: mills three as he enters and may take an artifact
/// card with mana value 2 or 3 from among them.
#[test]
fn the_fifteenth_doctor_mills_three_and_takes_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[THE_FIFTEENTH_DOCTOR])
        .library(P0, &[MIND_STONE, SOL_RING, GRIZZLY_BEARS, FOREST])
        .graveyard(P0, &[ARCANE_SIGNET])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_FIFTEENTH_DOCTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 1);
    let pick = |card: &OracleId| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![s.find_in_graveyard(P0, card).unwrap()],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&SOL_RING).is_err(), "mana value 1");
    assert!(pick(&GRIZZLY_BEARS).is_err());
    assert!(pick(&ARCANE_SIGNET).is_err(), "not milled this way");
    let taken = pick(&MIND_STONE).unwrap();
    assert!(taken.find_in_hand(P0, &MIND_STONE).is_some());
    let none = choose(&s, P0, vec![]);
    assert!(none.player(P0).hand.is_empty());
}

/// The Fifteenth Doctor: the first nonartifact spell each turn has improvise,
/// an artifact spell before it notwithstanding; the second doesn't.
#[test]
fn the_fifteenth_doctor_gives_the_first_nonartifact_spell_improvise() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THE_FIFTEENTH_DOCTOR, SOL_RING, SOL_RING, SOL_RING, SOL_RING],
        )
        .hand(P0, &[ORNITHOPTER, HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let rings = s.find_all_on_battlefield(P0, &SOL_RING);
    let improvised = |s: &GameState, with: &[ObjectId]| {
        let payment = Payment {
            additional: vec![AdditionalCost::Improvise(with.to_vec())],
            ..Payment::from_pool()
        };
        try_cast(s, P0, &HILL_GIANT, vec![], payment)
    };
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let s = resolve_top(&improvised(&s, &rings[..3]).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(improvised(&s, &rings[3..]).is_err());
}

/// Wolverine: doubles his damage, and grows at the end step if he dealt
/// damage to another creature, even one that died of it.
#[test]
fn wolverine_doubles_damage_and_grows_after_fighting() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WOLVERINE_BEST_THERE_IS])
        .battlefield(P1, &[SQUIRE])
        .build();
    let wolverine = bf(&s, P0, &WOLVERINE_BEST_THERE_IS);
    let squire = bf(&s, P1, &SQUIRE);
    let attacking = attack(&s, P0, &[wolverine], P1);
    let s = block(&to_declare_blockers(&attacking), P1, squire, wolverine);
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P1, &SQUIRE).is_some());
    assert_eq!(pt(&s, wolverine), (3, 3));
    // A player isn't a creature.
    let s = through_end_step(&attacking);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(pt(&s, wolverine), (2, 2));
}

/// Wolverine: {1}{G}: regenerate him.
#[test]
fn wolverine_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[WOLVERINE_BEST_THERE_IS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wolverine = bf(&s, P0, &WOLVERINE_BEST_THERE_IS);
    let i = ability_index(&s, wolverine, "Regenerate");
    let green = Payment::from_pool().with_pool(vec![0, 1]);
    let s = resolve_top(&activate(&s, P0, wolverine, i, vec![], green).unwrap());
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(wolverine)]);
    let o = s.object(wolverine).expect("regenerated");
    assert!(o.tapped);
    assert_eq!(o.damage, 0);
}

/// Storm, Force of Nature: after her combat damage, the next instant or
/// sorcery spell has storm: a copy for each spell cast before it this turn.
#[test]
fn storm_gives_the_next_instant_or_sorcery_storm() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_FORCE_OF_NATURE, MOUNTAIN, MOUNTAIN])
        .hand(
            P0,
            &[ORNITHOPTER, ORNITHOPTER, LIGHTNING_BOLT, LIGHTNING_BOLT],
        )
        .build();
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let storm = bf(&s, P0, &STORM_FORCE_OF_NATURE);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_stack(&hit_unblocked(&s, storm));
    assert_eq!(s.player(P1).life, 17);
    let bolt = |s: &GameState, land| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[land]),
        )
    };
    let mut s = bolt(&s, lands[0]);
    assert_eq!(s.stack.len(), 2, "the storm trigger");
    s = resolve_top(&s);
    while s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(s.stack.len(), 3, "the spell and two copies");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 8);
    // Only the next one.
    assert_eq!(bolt(&s, lands[1]).stack.len(), 1);
}

/// Miles "Tails" Prower: a Vehicle that flies draws a card, one that doesn't
/// gets a flying counter.
#[test]
fn miles_draws_for_a_flying_vehicle_and_lifts_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[MILES_TAILS_PROWER])
        .hand(P0, &[SMUGGLERS_COPTER, RENEGADE_FREIGHTER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let flying = CounterKind::Named("flying".into());
    let copter = resolve_stack(&cast(
        &s,
        P0,
        &SMUGGLERS_COPTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(copter.player(P0).hand.len(), 2);
    let id = bf(&copter, P0, &SMUGGLERS_COPTER);
    assert_eq!(copter.object(id).unwrap().counter(&flying), 0);
    let freighter = resolve_stack(&cast(
        &copter,
        P0,
        &RENEGADE_FREIGHTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(freighter.player(P0).hand.len(), 1);
    let id = bf(&freighter, P0, &RENEGADE_FREIGHTER);
    assert_eq!(freighter.object(id).unwrap().counter(&flying), 1);
    assert!(freighter.has_keyword(id, Keyword::Flying));
}

/// Shadow the Hedgehog: a card when he or another creature of yours with
/// flash or haste dies.
#[test]
fn shadow_draws_when_a_quick_creature_dies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SHADOW_THE_HEDGEHOG, RAGING_GOBLIN, AMBUSH_VIPER, BEAR_CUB],
        )
        .battlefield(P1, &[RAGING_GOBLIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let drawn = |id| {
        resolve_stack(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
        .player(P0)
        .hand
        .len()
    };
    assert_eq!(drawn(bf(&s, P0, &SHADOW_THE_HEDGEHOG)), 1);
    assert_eq!(drawn(bf(&s, P0, &RAGING_GOBLIN)), 1);
    assert_eq!(drawn(bf(&s, P0, &AMBUSH_VIPER)), 1);
    assert_eq!(drawn(bf(&s, P0, &BEAR_CUB)), 0);
    assert_eq!(drawn(bf(&s, P1, &RAGING_GOBLIN)), 0);
}

/// Shadow: a spell paid for with an artifact's mana has split second; one
/// paid for with lands doesn't, nor an opponent's.
#[test]
fn shadow_gives_split_second_to_spells_paid_with_artifact_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_THE_HEDGEHOG, SOL_RING, FOREST, FOREST])
        .battlefield(P1, &[SOL_RING, MOUNTAIN])
        .hand(P0, &[MIND_STONE])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let respond = |paid: Payment| {
        let s = cast(&s, P0, &MIND_STONE, vec![], paid);
        let s = act(&s, GameAction::pass(P0));
        let mountain = bf(&s, P1, &MOUNTAIN);
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain]),
        )
    };
    assert!(respond(Payment::tap(&[bf(&s, P0, &SOL_RING)])).is_err());
    assert!(respond(Payment::tap(&s.find_all_on_battlefield(P0, &FOREST))).is_ok());
}

/// Sonic the Hedgehog: attacking, a +1/+1 counter on each of your creatures
/// with flash or haste.
#[test]
fn sonic_speeds_up_your_quick_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SONIC_THE_HEDGEHOG, AMBUSH_VIPER, BEAR_CUB])
        .battlefield(P1, &[RAGING_GOBLIN])
        .build();
    let sonic = bf(&s, P0, &SONIC_THE_HEDGEHOG);
    let s = resolve_top(&attack(&s, P0, &[sonic], P1));
    assert_eq!(pt(&s, sonic), (3, 5));
    assert_eq!(pt(&s, bf(&s, P0, &AMBUSH_VIPER)), (3, 2));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &RAGING_GOBLIN)), (1, 1));
}

/// Sonic: a tapped Treasure for each of your quick creatures dealt damage,
/// even lethal damage.
#[test]
fn sonic_makes_a_tapped_treasure_when_a_quick_creature_is_hurt() {
    let s = Scenario::new()
        .battlefield(P0, &[SONIC_THE_HEDGEHOG, RAGING_GOBLIN, BEAR_CUB])
        .hand(P0, &[PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    let treasures: Vec<bool> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .map(|o| o.tapped)
        .collect();
    assert_eq!(treasures, [true, true], "Sonic and the Goblin");
}

/// Nathan Drake: attacking, the top card of each library is exiled and one
/// spell may be cast from among them; mana is any color for a card you don't
/// own only.
#[test]
fn nathan_drake_casts_one_of_the_exiled_cards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NATHAN_DRAKE_TREASURE_HUNTER, FOREST, FOREST])
        .library(P0, &[SHOCK, FOREST])
        .library(P1, &[LIGHTNING_BOLT, FOREST])
        .build();
    let nathan = bf(&s, P0, &NATHAN_DRAKE_TREASURE_HUNTER);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&attack(&s, P0, &[nathan], P1));
    let (shock, bolt) = (exiled(&s, &SHOCK), exiled(&s, &LIGHTNING_BOLT));
    let casting = |s: &GameState, card, land| {
        cast_from(s, P0, card, vec![Target::Player(P1)], Payment::tap(&[land]))
    };
    assert!(casting(&s, shock, forests[0]).is_err(), "you own it");
    let cast = casting(&s, bolt, forests[0]).unwrap();
    assert!(cast.pending.is_none(), "a spell, not two");
    assert_eq!(resolve_top(&cast).player(P1).life, 17);
    let declined = option(&s, P0, 0);
    assert!(casting(&declined, bolt, forests[0]).is_err());
}

/// Nathan Drake: abilities of permanents you control but don't own take mana
/// of any color.
#[test]
fn nathan_drake_pays_any_color_for_borrowed_abilities() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[NATHAN_DRAKE_TREASURE_HUNTER, SHIVAN_DRAGON, FOREST, FOREST],
        )
        .battlefield(P1, &[DRAGON_HATCHLING])
        .hand(P0, &[ACT_OF_TREASON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let hatchling = bf(&s, P1, &DRAGON_HATCHLING);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![Target::Object(hatchling)]);
    let pump = |s: &GameState, id| {
        let i = ability_index(s, id, "+1/+0");
        activate(s, P0, id, i, vec![], Payment::tap(&forests[..1]))
    };
    assert!(pump(&s, bf(&s, P0, &SHIVAN_DRAGON)).is_err());
    let s = resolve_top(&pump(&s, hatchling).unwrap());
    assert_eq!(pt(&s, hatchling), (1, 1));
}

/// Mohiam: look at the top card of a library; it may go to the graveyard.
#[test]
fn mohiam_looks_at_a_library_and_may_bin_the_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MOHIAM_IMPERIAL_TRUTHSAYER])
        .library(P1, &[LIGHTNING_BOLT, FOREST])
        .build();
    let asked = resolve_top(
        &use_ability(
            &s,
            P0,
            &MOHIAM_IMPERIAL_TRUTHSAYER,
            "Look at the top card",
            vec![Target::Player(P1)],
        )
        .unwrap(),
    );
    let bolt = asked.player(P1).library[0];
    assert_eq!(choose(&asked, P0, vec![]).player(P1).library.len(), 2);
    let s = choose(&asked, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Mohiam: for {2} at your end step, the top card of two players' libraries
/// is exiled; a nonland card costs its owner its mana value in life and is
/// plotted for them; a land isn't.
#[test]
fn mohiam_plots_the_top_card_of_two_libraries() {
    let build = |yours: OracleId| {
        Scenario::new()
            .battlefield(P0, &[MOHIAM_IMPERIAL_TRUTHSAYER, SWAMP, SWAMP])
            .library(P0, &[yours, FOREST, FOREST, FOREST])
            .library(P1, &[SERRA_ANGEL, FOREST, FOREST, FOREST])
            .build()
    };
    let at_end = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = at_end(&build(FOREST));
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.exile.is_empty());
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1), Target::Player(P1)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "two players"
    );
    let targets = || vec![Target::Player(P0), Target::Player(P1)];
    let s = resolve_top(&choose_targets(&s, P0, targets()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 15));
    let angel = exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().plotted_turn, Some(1));
    assert!(
        s.object(*s.exile.iter().find(|id| **id != angel).unwrap())
            .unwrap()
            .plotted_turn
            .is_none()
    );
    // Its owner casts it on a later turn, for nothing.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&cast_from(&s, P1, angel, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // Both nonland: each owner loses their own card's.
    let s = at_end(&build(DIVINATION));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    let s = resolve_top(&choose_targets(&s, P0, targets()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 15));
}

/// Muad'Dib: landfall may mill a card; with delirium the top card of your
/// library may be played.
#[test]
fn muaddib_mills_and_plays_off_the_top_with_delirium() {
    let build = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[MUADDIB_PROPHET_FORETOLD])
            .hand(P0, &[FOREST])
            .library(P0, &[OPT, LIGHTNING_BOLT, ISLAND])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let landing =
        |s: &GameState, choice| option(&resolve_top(&play_land(s, P0, &FOREST)), P0, choice);
    let bolt_from_top = |s: &GameState| {
        let top = s.player(P0).library[0];
        cast_from(s, P0, top, vec![Target::Player(P1)], Payment::from_pool())
    };
    let s = build(&[GRIZZLY_BEARS, SOL_RING, ISLAND]);
    assert_eq!(landing(&s, 0).player(P0).library.len(), 3);
    // The Opt is the fourth card type.
    let s = landing(&s, 1);
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(bolt_from_top(&s).is_ok());
    let s = landing(&build(&[GRIZZLY_BEARS, SOL_RING]), 1);
    assert!(bolt_from_top(&s).is_err(), "three card types");
}

/// Muad'Dib: a land on top may be played too.
#[test]
fn muaddib_plays_a_land_off_the_top_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[MUADDIB_PROPHET_FORETOLD])
        .library(P0, &[FOREST, ISLAND])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING, ISLAND, OPT])
        .build();
    let top = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, top).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Princess Irulan: both draw two; the second card gains you 2 life and
/// costs the opponent 2.
#[test]
fn princess_irulan_rewards_your_second_card_and_punishes_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[PRINCESS_IRULAN_CORRINO])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    assert!(
        use_ability(
            &s,
            P0,
            &PRINCESS_IRULAN_CORRINO,
            "each draw two",
            vec![Target::Player(P0)]
        )
        .is_err()
    );
    let s = resolve_stack(
        &use_ability(
            &s,
            P0,
            &PRINCESS_IRULAN_CORRINO,
            "each draw two",
            vec![Target::Player(P1)],
        )
        .unwrap(),
    );
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Bjorna: 1 damage to a creature, and it's goaded.
#[test]
fn bjorna_pings_and_goads() {
    let s = Scenario::new()
        .battlefield(P0, &[BJORNA_NIGHTFALL_ALCHEMIST, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (bjorna, giant) = (
        bf(&s, P0, &BJORNA_NIGHTFALL_ALCHEMIST),
        bf(&s, P1, &HILL_GIANT),
    );
    assert!(s.has_keyword(bjorna, Keyword::Partner));
    let i = ability_index(&s, bjorna, "deals 1 damage");
    let sacrifice = sacrificing(bf(&s, P0, &SOL_RING));
    let at = vec![Target::Object(giant)];
    assert!(activate(&s, P0, bjorna, i, at.clone(), Payment::default()).is_err());
    let s = resolve_top(&activate(&s, P0, bjorna, i, at, sacrifice).unwrap());
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert_eq!(s.goaders(giant), vec![P0]);
}

/// Bohn: a card in your hand has foretell for its cost less {2}; your second
/// spell each turn goads a creature of the opponent's.
#[test]
fn bohn_foretells_and_goads_with_the_second_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BOHN_BEGUILING_BALLADEER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let foretell = GameAction::Foretell {
        player: P0,
        card: s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap(),
        payment: Payment::from_pool(),
    };
    let s = act(&s, foretell);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(s.object(bears).unwrap().face_down);
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = resolve_top(&bolt(&s));
    assert!(s.goaders(giant).is_empty(), "foretelling casts nothing");
    let s = bolt(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.goaders(giant), vec![P0]);
}

/// Atreus: a card for each experience counter, one discarded, 2 damage.
#[test]
fn atreus_draws_for_experience() {
    let mut s = Scenario::new()
        .battlefield(P0, &[ATREUS_IMPULSIVE_SON])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .build();
    s.player_mut(P0).set_counter(CounterKind::experience(), 2);
    let s = use_ability(&s, P0, &ATREUS_IMPULSIVE_SON, "experience", vec![]).unwrap();
    let s = resolve_top(&s);
    let drawn = s.player(P0).hand.clone();
    assert_eq!(drawn.len(), 2);
    let s = choose(&s, P0, vec![drawn[0]]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).life), (1, 18));
}

/// Kratos: one experience counter for attacking with any number of Gods, one
/// for each God that dies, whoever controls it; as many +1/+1 counters at
/// your end step.
#[test]
fn kratos_learns_from_gods_attacking_and_dying() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KRATOS_STOIC_FATHER, ATREUS_IMPULSIVE_SON, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[ATREUS_IMPULSIVE_SON])
        .hand(P0, &[MURDER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let (kratos, bears) = (bf(&s, P0, &KRATOS_STOIC_FATHER), bf(&s, P0, &GRIZZLY_BEARS));
    let experience = |s: &GameState| s.player(P0).counter(&CounterKind::experience());
    let at_attack = to_declare_attackers(&s);
    let alone = attack(&at_attack, P0, &[bears], P1);
    assert!(alone.stack.is_empty(), "no God");
    let gods = [kratos, bf(&s, P0, &ATREUS_IMPULSIVE_SON), bears];
    let s = resolve_stack(&attack(&at_attack, P0, &gods, P1));
    assert_eq!(experience(&s), 1);
    let theirs = vec![Target::Object(bf(&s, P1, &ATREUS_IMPULSIVE_SON))];
    let s = resolve_stack(&cast(&s, P0, &MURDER, theirs, Payment::tap(&swamps)));
    assert_eq!(experience(&s), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (4, 4));
}

/// Rules 601.2d / 602.2b: the thrown Equipment's mana value is divided, and
/// it's caught again at the next combat.
#[test]
fn captain_america_throws_an_equipment_and_catches_it() {
    let mut s = Scenario::new()
        .battlefield(
            P0,
            &[
                CAPTAIN_AMERICA_FIRST_AVENGER,
                LOXODON_WARHAMMER,
                SHORT_SWORD,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cap = bf(&s, P0, &CAPTAIN_AMERICA_FIRST_AVENGER);
    let hammer = bf(&s, P0, &LOXODON_WARHAMMER);
    let sword = bf(&s, P0, &SHORT_SWORD);
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    for equipment in [hammer, sword] {
        s.object_mut(equipment).unwrap().attached_to = Some(cap);
    }
    let throw = |which, targets| {
        let payment = Payment {
            additional: vec![AdditionalCost::Unattach(which)],
            ..Payment::from_pool()
        };
        activate(&s, P0, cap, 0, targets, payment)
    };
    let divided = vec![bears, bears, Target::Player(P1)];
    assert!(
        throw(sword, divided.clone()).is_err(),
        "its mana value is 1"
    );
    let thrown = resolve_top(&throw(hammer, divided).unwrap());
    assert!(thrown.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(thrown.player(P1).life, 19);
    assert_eq!(thrown.object(hammer).unwrap().attached_to, None);
    let s = advance_until(&thrown, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(hammer)]));
    assert_eq!(s.object(hammer).unwrap().attached_to, Some(cap));
}

/// Two of the three cards go face down, one face up; the defending player
/// chooses a pile for your hand and the other stays exiled. At the end step
/// the opponent loses 2 life for that ability, and 2 for a Fact or Fiction.
#[test]
fn the_celestial_toymaker_plays_with_piles() {
    let s = plenty(Scenario::new(), P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_CELESTIAL_TOYMAKER])
        .library(
            P0,
            &[
                FOREST, ISLAND, SWAMP, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[FACT_OR_FICTION])
        .unknown_library(P1, 3)
        .build();
    let toymaker = bf(&s, P0, &THE_CELESTIAL_TOYMAKER);
    let s = resolve_top(&attack(&s, P0, &[toymaker], P1));
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::SeparatePiles { cards, .. },
    }) = &s.pending
    else {
        panic!("expected the piles, got {:?}", s.pending);
    };
    let s = choose(&s, P0, cards[..2].to_vec());
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    let exile = exiled_owned_by(&s, P0);
    let face_down = |id: &&ObjectId| s.object(**id).unwrap().face_down;
    assert_eq!(
        (exile.len(), exile.iter().filter(face_down).count()),
        (3, 2)
    );
    assert!(
        exile
            .iter()
            .filter(face_down)
            .all(|id| !s.visible_to(*id, P1))
    );
    // The face-up pile: the Swamp to hand, the other two stay face down.
    let up = option(&s, P1, 1);
    assert!(up.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(exiled_owned_by(&up, P0).len(), 2);
    let down = option(&s, P1, 0);
    assert!(down.find_in_hand(P0, &FOREST).is_some() && down.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(exiled_owned_by(&down, P0).len(), 1);
    let at_end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::End);
    let life = |s: &GameState| s.player(P1).life;
    let end = at_end(&up);
    assert_eq!(life(&end) - life(&resolve_top(&end)), 2);
    // With a second spell that made piles.
    let mut s = up;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 5);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FACT_OR_FICTION,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&choose(&s, P1, vec![]), P0, 0);
    let end = at_end(&s);
    assert_eq!(life(&end) - life(&resolve_top(&end)), 4);
}

/// Malik: "you and target opponent each secretly choose a creature that
/// player controls. Then those choices are revealed, and that player
/// sacrifices those creatures. Whenever an opponent sacrifices a creature,
/// you create a Treasure token."
#[test]
fn malik_and_the_opponent_each_choose_a_creature_in_secret() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MALIK_GRIM_MANIPULATOR])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, WALKING_CORPSE])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALIK_GRIM_MANIPULATOR,
        vec![],
        Payment::default(),
    ));
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    };
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bf(&s, P1, &SERRA_ANGEL)]);
    assert!(!log_names(&s, P1, "Serra Angel"));
    let end = |theirs: &OracleId| {
        let s = resolve_stack(&choose(&s, P1, vec![bf(&s, P1, theirs)]));
        let creatures = s.permanents().filter(|o| o.controller == P1).count();
        let treasures = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name.starts_with("Treasure"))
            .count();
        (creatures, treasures)
    };
    assert_eq!(end(&GRIZZLY_BEARS), (1, 2));
    assert_eq!(end(&SERRA_ANGEL), (2, 1), "both chose the same creature");
}

/// Deadpool: "As Deadpool enters, you may exchange his text box and another
/// creature's. At the beginning of your upkeep, you lose 3 life. {3},
/// Sacrifice this creature: Each other player draws a card."
#[test]
fn deadpool_trades_his_text_box() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DEADPOOL_TRADING_CARD])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADPOOL_TRADING_CARD,
        vec![],
        Payment::default(),
    ));
    let life_in_upkeep = |s: &GameState, p: PlayerId| {
        let s = advance_until(s, |s| {
            s.turn.active_player == p && s.turn.step == Step::Draw
        });
        s.player(p).life
    };
    // Kept, it costs its controller life, and hands out a card.
    let kept = choose(&s, P0, vec![]);
    assert_eq!(life_in_upkeep(&kept, P0), 17);
    let sacrificed = use_ability(
        &kept,
        P0,
        &DEADPOOL_TRADING_CARD,
        "Each other player",
        vec![],
    );
    let sacrificed = resolve_top(&sacrificed.unwrap());
    assert_eq!(sacrificed.player(P1).hand.len(), 1);
    assert_eq!(sacrificed.player(P0).hand.len(), 0);
    // Exchanged, the Angel's controller has the drawback.
    let s = choose(&s, P0, vec![angel]);
    let deadpool = bf(&s, P0, &DEADPOOL_TRADING_CARD);
    let flies = |id| s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Vigilance);
    assert!(flies(deadpool) && !s.has_keyword(angel, Keyword::Flying));
    assert_eq!((pt(&s, deadpool), pt(&s, angel)), ((5, 3), (4, 4)));
    assert_eq!(life_in_upkeep(&s, P1), 17);
    assert_eq!(life_in_upkeep(&s, P0), 20);
}

/// The Fourteenth Doctor: "When you cast this spell, reveal the top fourteen
/// cards of your library. Put all Doctor cards revealed this way into your
/// graveyard and the rest on the bottom of your library in a random order.
/// You may have The Fourteenth Doctor enter as a copy of a Doctor card in
/// your graveyard that was put there from your library this turn. If you do,
/// it gains haste until end of turn."
#[test]
fn the_fourteenth_doctor_enters_as_a_doctor_just_milled() {
    let mut library = vec![FOREST; 13];
    library.push(THE_EIGHTH_DOCTOR);
    library.push(THE_NINTH_DOCTOR);
    for top_first in [false, true] {
        let mut library = library.clone();
        if top_first {
            library.reverse();
        }
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[THE_FOURTEENTH_DOCTOR])
            .graveyard(P0, &[THE_FIFTEENTH_DOCTOR])
            .library(P0, &library)
            .library(P1, &[FOREST; 3])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &THE_FOURTEENTH_DOCTOR,
            vec![],
            Payment::default(),
        ));
        // One of the two is below the top fourteen, or both are among them.
        let milled = s.player(P0).graveyard.len() - 1;
        assert!(milled >= 1, "{milled}");
        assert_eq!(s.player(P0).library.len(), 15 - milled);
        let s = resolve_top(&s);
        let copied = [THE_EIGHTH_DOCTOR, THE_NINTH_DOCTOR]
            .into_iter()
            .find(|c| s.find_in_graveyard(P0, c).is_some())
            .unwrap();
        // The Fifteenth Doctor was there already.
        let old = s.find_in_graveyard(P0, &THE_FIFTEENTH_DOCTOR).unwrap();
        let bad = GameAction::ChooseObjects {
            player: P0,
            objects: vec![old],
        };
        assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
        let itself = choose(&s, P0, vec![]);
        let doctor = *itself.battlefield.last().unwrap();
        assert!(!itself.has_keyword(doctor, Keyword::Haste));
        let card = s.find_in_graveyard(P0, &copied).unwrap();
        let s = choose(&s, P0, vec![card]);
        let doctor = *s.battlefield.last().unwrap();
        let printed = &s.object(card).unwrap().card.name;
        assert_eq!(&s.characteristics(doctor).unwrap().name, printed);
        assert!(s.has_keyword(doctor, Keyword::Haste));
    }
}

/// Anowon, an Invisible Stalker (a Rogue) and Grizzly Bears attack and
/// connect; the trigger is still to resolve.
fn anowon_connects(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[ANOWON_THE_RUIN_THIEF, INVISIBLE_STALKER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[INVISIBLE_STALKER])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .library(P1, library)
        .build();
    let anowon = bf(&s, P0, &ANOWON_THE_RUIN_THIEF);
    let stalker = bf(&s, P0, &INVISIBLE_STALKER);
    assert_eq!(pt(&s, stalker), (2, 2));
    assert_eq!(pt(&s, anowon), (2, 4), "other Rogues");
    assert_eq!(pt(&s, bf(&s, P1, &INVISIBLE_STALKER)), (1, 1));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[anowon, stalker, bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.stack.len(), 1, "once for the damage dealt together");
    s
}

/// The player mills for the Rogues' 4 damage, not the Bears' 2 (ruling), and
/// two creature cards draw just one card (ruling).
#[test]
fn anowon_mills_for_the_rogues_damage() {
    let s = resolve_top(&anowon_connects(&[
        SERRA_ANGEL,
        FOREST,
        HILL_GIANT,
        ISLAND,
        SWAMP,
        PLAINS,
    ]));
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn anowon_draws_nothing_without_a_creature_card() {
    let s = resolve_top(&anowon_connects(&[
        FOREST, FOREST, ISLAND, SOL_RING, HILL_GIANT,
    ]));
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P0).hand.len(), 1, "only the Bolt");
}

/// A Rogue that has left since still counts for the damage it dealt.
#[test]
fn anowon_counts_the_damage_of_a_rogue_that_left() {
    let mut s = anowon_connects(&[FOREST, FOREST, ISLAND, SOL_RING, HILL_GIANT]);
    s.players[0].mana_pool.add(ManaType::Red, 1);
    let stalker = bf(&s, P0, &INVISIBLE_STALKER);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(stalker)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &INVISIBLE_STALKER).is_none());
    assert_eq!(s.player(P1).graveyard.len(), 4);
}
