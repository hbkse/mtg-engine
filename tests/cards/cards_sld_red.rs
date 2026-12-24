//! Behaviour tests for the red cards of Secret Lair Drop (SLD): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Four combat damage: a sorcery with mana value 4 or less, no instant, for
/// nothing.
#[test]
fn aisha_of_sparks_and_smoke_casts_a_sorcery_for_her_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[AISHA_OF_SPARKS_AND_SMOKE])
        .hand(P0, &[VOLCANIC_HAMMER, LAVA_AXE, LIGHTNING_BOLT])
        .step(Step::DeclareAttackers)
        .build();
    let aisha = bf(&s, P0, &AISHA_OF_SPARKS_AND_SMOKE);
    let s = resolve_top(&hit_unblocked(&s, aisha));
    assert_eq!(s.player(P1).life, 16);
    let at = |card: &OracleId| {
        cast_from(
            &s,
            P0,
            s.find_in_hand(P0, card).unwrap(),
            vec![Target::Player(P1)],
            free(),
        )
    };
    assert!(at(&LAVA_AXE).is_err());
    assert!(at(&LIGHTNING_BOLT).is_err());
    // Her own prowess triggers above it.
    let s = resolve_stack(&at(&VOLCANIC_HAMMER).unwrap());
    assert_eq!(s.player(P1).life, 13);
    assert_eq!(pt(&s, aisha), (5, 3));
}

/// Damage to a blocker counts too, and "you may" can be declined.
#[test]
fn aisha_of_sparks_and_smoke_triggers_on_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[AISHA_OF_SPARKS_AND_SMOKE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[VOLCANIC_HAMMER])
        .mana(P0, ManaType::White, 1)
        .step(Step::DeclareAttackers)
        .build();
    let aisha = bf(&s, P0, &AISHA_OF_SPARKS_AND_SMOKE);
    let s = attack(&s, P0, &[aisha], P1);
    let s = resolve_top(&use_ability(&s, P0, &AISHA_OF_SPARKS_AND_SMOKE, "{R/W}", vec![]).unwrap());
    assert!(s.has_keyword(aisha, Keyword::FirstStrike));
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bf(&s, P1, &HILL_GIANT), aisha);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 0);
    bf(&s, P0, &AISHA_OF_SPARKS_AND_SMOKE);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &VOLCANIC_HAMMER).is_some());
}

/// Your attack on your opponent makes a tapped, attacking token of yours; an
/// attack on you makes nothing.
#[test]
fn ellie_brick_master_adds_an_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[ELLIE_BRICK_MASTER, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let token = s
        .find_on_battlefield_named(P0, "Cordyceps Infected")
        .unwrap();
    assert!(s.object(token).unwrap().tapped);
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Fungus") && c.has_subtype("Zombie"));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELLIE_BRICK_MASTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &GRIZZLY_BEARS)], P0);
    assert!(s.stack.is_empty());
}

/// Rule 508.3e: attacking a planeswalker isn't attacking its controller.
#[test]
fn ellie_brick_master_ignores_an_attack_on_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[ELLIE_BRICK_MASTER, GRIZZLY_BEARS])
        .battlefield(P1, &[JACE_BELEREN])
        .step(Step::DeclareAttackers)
        .build();
    let at = AttackDeclaration {
        attacker: bf(&s, P0, &GRIZZLY_BEARS),
        target: AttackTarget::Planeswalker(bf(&s, P1, &JACE_BELEREN)),
    };
    let s = act(&s, GameAction::declare_attackers(P0, vec![at]).build());
    assert!(s.stack.is_empty());
}

/// Five damage, five Blood; one sacrificed for its own cost makes Jaws bite.
#[test]
fn jaws_relentless_predator_smells_blood() {
    let s = Scenario::new()
        .battlefield(P0, &[JAWS_RELENTLESS_PREDATOR])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &JAWS_RELENTLESS_PREDATOR)));
    assert_eq!(s.player(P1).life, 15);
    let blood = s.find_all_on_battlefield(P0, &cards::token_ids::BLOOD);
    assert_eq!(blood.len(), 5);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let i = ability_index(&s, blood[0], "Discard a card");
    let discarding = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &FOREST).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&activate(&s, P0, blood[0], i, vec![], discarding).unwrap());
    assert_eq!(s.player(P1).life, 14);
}

/// Anyone's noncreature artifact, destroyed; not an artifact creature.
#[test]
fn jaws_relentless_predator_triggers_on_destroyed_artifacts() {
    for (artifact, life) in [(SOL_RING, 19), (MEMNITE, 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[JAWS_RELENTLESS_PREDATOR])
            .battlefield(P1, std::slice::from_ref(&artifact))
            .hand(P0, &[SHATTER])
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = play(
            &s,
            P0,
            &SHATTER,
            vec![Target::Object(bf(&s, P1, &artifact))],
        );
        let s = resolve_stack(&s);
        assert!(s.find_in_graveyard(P1, &artifact).is_some());
        assert_eq!(s.player(P1).life, life);
    }
}

/// Must be blocked; the attackers of the player get +1/+0 for each creature
/// that player controls, the attacker of a planeswalker nothing.
#[test]
fn jurin_leading_the_charge_pumps_the_players_attackers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                JURIN_LEADING_THE_CHARGE,
                GRIZZLY_BEARS,
                HILL_GIANT,
                ELVISH_MYSTIC,
            ],
        )
        .battlefield(P1, &[JACE_BELEREN, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let [jurin, bears, giant, mystic] = [
        &JURIN_LEADING_THE_CHARGE,
        &GRIZZLY_BEARS,
        &HILL_GIANT,
        &ELVISH_MYSTIC,
    ]
    .map(|c| bf(&s, P0, c));
    let jace = bf(&s, P1, &JACE_BELEREN);
    let attackers = [
        (jurin, AttackTarget::Player(P1)),
        (bears, AttackTarget::Player(P1)),
        (giant, AttackTarget::Planeswalker(jace)),
    ]
    .map(|(attacker, target)| AttackDeclaration { attacker, target });
    let s = act(
        &s,
        GameAction::declare_attackers(P0, attackers.to_vec()).build(),
    );
    let s = resolve_top(&s);
    assert_eq!(pt(&s, jurin), (6, 6));
    assert_eq!(pt(&s, bears), (4, 2));
    assert_eq!(pt(&s, giant), (3, 3));
    assert_eq!(pt(&s, mystic), (1, 1));
    let s = to_declare_blockers(&s);
    let theirs = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs, jurin)]).is_ok());
}

/// Themberchaud: as he enters, damage equal to your Mountains to each other
/// creature without flying and each player.
#[test]
fn themberchaud_burns_the_ground_for_each_mountain() {
    let s = Scenario::new()
        .hand(P0, &[THEMBERCHAUD])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[MOUNTAIN, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_stack(&play(&s, P0, &THEMBERCHAUD, vec![]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().damage, 0);
    assert_eq!(s.object(bf(&s, P0, &THEMBERCHAUD)).unwrap().damage, 0);
}

/// Themberchaud: exerted as he attacks, he gains flying until end of turn and
/// doesn't untap in your next untap step.
#[test]
fn themberchaud_exerted_flies_and_stays_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THEMBERCHAUD])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let t = bf(&s, P0, &THEMBERCHAUD);
    let plain = attack(&s, P0, &[t], P1);
    assert!(plain.stack.is_empty());
    let s = resolve_top(&attack_exerting(&s, P0, &[t], &[t], P1));
    assert!(s.has_keyword(t, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(t).unwrap().tapped);
    assert!(!s.has_keyword(t, Keyword::Flying));
}

/// Knuckles the Echidna: one Treasure however many creatures connect at once.
#[test]
fn knuckles_makes_one_treasure_for_each_combat_damage() {
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
            .count()
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KNUCKLES_THE_ECHIDNA, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let knuckles = bf(&s, P0, &KNUCKLES_THE_ECHIDNA);
    let run = |attackers: &[ObjectId]| {
        advance_until(&attack(&s, P0, attackers, P1), |s| {
            s.turn.step == Step::PostcombatMain
        })
    };
    assert_eq!(treasures(&run(&[bears, giant])), 1);
    // First strike damage, then the rest.
    assert_eq!(treasures(&run(&[knuckles, bears])), 2);
}

/// Knuckles: thirty artifacts at your upkeep win the game; 29 don't.
#[test]
fn knuckles_wins_with_thirty_artifacts() {
    let run = |n: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[KNUCKLES_THE_ECHIDNA])
            .battlefield(P0, &vec![ORNITHOPTER; n])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        resolve_stack(&at_upkeep_of(s, P0)).player(P0).status
    };
    assert_eq!(run(30), PlayerStatus::Won);
    assert_eq!(run(29), PlayerStatus::InGame);
}

/// Kratos, God of War: all creatures have haste, and at each player's end
/// step he deals them damage for each of their creatures that didn't attack.
#[test]
fn kratos_god_of_war_punishes_creatures_that_stayed_home() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[KRATOS_GOD_OF_WAR, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kratos = bf(&s, P0, &KRATOS_GOD_OF_WAR);
    assert!(s.has_keyword(bf(&s, P1, &SERRA_ANGEL), Keyword::Haste));
    let s = attack(&to_declare_attackers(&s), P0, &[kratos], P1);
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).life, 18, "the bears and the giant");
    assert_eq!(s.player(P1).life, 16, "Kratos's double strike");
    // The opponent's own end step: the Angel didn't attack.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = through_end_step(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 15));
}

/// Maximus, Knight Apparent: searches for an Equipment with mana value 2.
#[test]
fn maximus_finds_an_equipment_with_mana_value_two() {
    let s = Scenario::new()
        .hand(P0, &[MAXIMUS_KNIGHT_APPARENT])
        .library(P0, &[VULSHOK_MORNINGSTAR, BONESPLITTER, MIND_STONE, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let asked = resolve_stack(&cast(
        &s,
        P0,
        &MAXIMUS_KNIGHT_APPARENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(option(&asked, P0, 0).player(P0).hand.is_empty());
    let searching = option(&asked, P0, 1);
    let pick = |card: &OracleId| {
        apply(
            &searching,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&searching, P0, card).unwrap()],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&BONESPLITTER).is_err(), "mana value 1");
    assert!(pick(&MIND_STONE).is_err(), "not an Equipment");
    let s = pick(&VULSHOK_MORNINGSTAR).unwrap();
    assert!(s.find_in_hand(P0, &VULSHOK_MORNINGSTAR).is_some());
}

/// Maximus: {1}, sacrifice an artifact: two energy.
#[test]
fn maximus_turns_an_artifact_into_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[MAXIMUS_KNIGHT_APPARENT, ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let maximus = bf(&s, P0, &MAXIMUS_KNIGHT_APPARENT);
    let i = ability_index(&s, maximus, "Sacrifice an artifact");
    let with = |id| activate(&s, P0, maximus, i, vec![], sacrificing(id));
    assert!(with(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    let s = resolve_top(&with(bf(&s, P0, &ORNITHOPTER)).unwrap());
    assert_eq!(s.player(P0).energy(), 2);
}
