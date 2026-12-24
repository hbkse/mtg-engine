//! Turn structure and combat steps (rules 500-514): combat damage
//! assignment among several blockers and with trample (510.1c, 510.1e,
//! 702.19b), first-strike and regular damage steps (510.4), and creatures
//! staying in combat once declared (506.4a).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn assign(target: Target, amount: u32) -> DamageAssignment {
    DamageAssignment { target, amount }
}

fn assign_damage(player: PlayerId, assignment: Vec<DamageAssignment>) -> GameAction {
    GameAction::AssignCombatDamage { player, assignment }
}

fn test_creature(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{2}",
        &["Beast"],
        power,
        toughness,
    )
    .with_keywords(keywords)
}

#[test]
fn attacker_divides_damage_among_two_blockers_as_its_controller_chooses() {
    // Rule 510.1c: Gigantosaurus (10/10) blocked by two Bear Cubs (2/2)
    // assigns its damage divided as P0 chooses; nothing needs to go to the
    // first blocker.
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GIGANTOSAURUS])
            .battlefield(P1, &[BEAR_CUB, BEAR_CUB]),
    );
    let giant = g.bf(P0, &GIGANTOSAURUS);
    let cubs = g.s.find_all_on_battlefield(P1, &BEAR_CUB);
    g.attack(P0, &[giant], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[(cubs[0], giant), (cubs[1], giant)]);
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(
        g.s.pending,
        Some(Decision::AssignCombatDamage {
            over_planeswalker: None,
            player: P0,
            attacker: giant,
            amount: 10,
            blockers: vec![(cubs[0], 2), (cubs[1], 2)],
            trample_to: None,
            as_though_unblocked: None,
            divided_among: vec![],
            undivided: false,
        })
    );
    assert_eq!(g.s.priority, None, "rule 510.2: no priority before damage");

    // Rule 510.1e: an assignment that breaks the rules is rejected.
    let too_little = assign_damage(P0, vec![assign(Target::Object(cubs[1]), 9)]);
    assert!(matches!(
        g.rejected(too_little),
        InvalidAction::InvalidChoice { .. }
    ));
    let to_player = assign_damage(
        P0,
        vec![
            assign(Target::Object(cubs[1]), 2),
            assign(Target::Player(P1), 8),
        ],
    );
    assert!(
        matches!(g.rejected(to_player), InvalidAction::InvalidChoice { .. }),
        "no trample, so nothing reaches the player"
    );
    let twice = assign_damage(
        P0,
        vec![
            assign(Target::Object(cubs[1]), 5),
            assign(Target::Object(cubs[1]), 5),
        ],
    );
    assert!(matches!(
        g.rejected(twice),
        InvalidAction::InvalidChoice { .. }
    ));

    g.act(assign_damage(
        P0,
        vec![
            assign(Target::Object(cubs[0]), 0),
            assign(Target::Object(cubs[1]), 10),
        ],
    ));
    // Rule 510.3: damage dealt, then the active player gets priority.
    assert_eq!(g.s.pending, None);
    assert_eq!(g.s.priority, Some(P0));
    assert!(g.s.object(cubs[1]).is_none(), "the second cub died");
    let first = g.s.object(cubs[0]).expect("the first cub was spared");
    assert_eq!(first.damage, 0);
    assert_eq!(
        g.s.object(giant).unwrap().damage,
        4,
        "both blockers deal their damage"
    );
    assert_eq!(g.life(P1), 20);
}

#[test]
fn trample_assigns_lethal_to_the_blocker_before_the_player() {
    // Rule 702.19b: Tajuru Pathwarden (5/4, trample) blocked by a Bear Cub.
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TAJURU_PATHWARDEN])
            .battlefield(P1, &[BEAR_CUB]),
    );
    let pathwarden = g.bf(P0, &TAJURU_PATHWARDEN);
    let cub = g.bf(P1, &BEAR_CUB);
    g.attack(P0, &[pathwarden], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[(cub, pathwarden)]);
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(
        g.s.pending,
        Some(Decision::AssignCombatDamage {
            over_planeswalker: None,
            player: P0,
            attacker: pathwarden,
            amount: 5,
            blockers: vec![(cub, 2)],
            trample_to: Some(Target::Player(P1)),
            as_though_unblocked: None,
            divided_among: vec![],
            undivided: false,
        })
    );
    let short = assign_damage(
        P0,
        vec![
            assign(Target::Object(cub), 1),
            assign(Target::Player(P1), 4),
        ],
    );
    assert!(
        matches!(g.rejected(short), InvalidAction::InvalidChoice { .. }),
        "the blocker must be assigned lethal damage first"
    );
    // More than lethal to the blocker is allowed.
    g.act(assign_damage(
        P0,
        vec![
            assign(Target::Object(cub), 4),
            assign(Target::Player(P1), 1),
        ],
    ));
    assert_eq!(g.life(P1), 19);
    assert!(g.s.object(cub).is_none());
}

#[test]
fn deathtouch_makes_one_damage_lethal_for_trample() {
    // Rules 702.2c / 702.19b: a 3/3 with deathtouch and trample blocked by
    // Gigantosaurus needs to assign only 1 to it.
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(
                P0,
                test_creature("Viper", 3, 3, &[Keyword::Deathtouch, Keyword::Trample]),
            )
            .battlefield(P1, &[GIGANTOSAURUS]),
    );
    let viper = g.s.find_on_battlefield_named(P0, "Viper").unwrap();
    let giant = g.bf(P1, &GIGANTOSAURUS);
    g.attack(P0, &[viper], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[(giant, viper)]);
    g.advance_to(1, Step::CombatDamage);
    let Some(Decision::AssignCombatDamage { blockers, .. }) = g.s.pending.clone() else {
        panic!("expected a damage assignment, got {:?}", g.s.pending);
    };
    assert_eq!(blockers, vec![(giant, 1)]);
    g.act(assign_damage(
        P0,
        vec![
            assign(Target::Object(giant), 1),
            assign(Target::Player(P1), 2),
        ],
    ));
    assert_eq!(g.life(P1), 18);
    assert!(g.s.object(giant).is_none(), "deathtouch killed it");
}

#[test]
fn a_single_blocker_without_trample_takes_all_the_damage_unasked() {
    // Rule 510.1c: exactly one blocker, so there's nothing to choose.
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GIGANTOSAURUS])
            .battlefield(P1, &[BEAR_CUB]),
    );
    let giant = g.bf(P0, &GIGANTOSAURUS);
    let cub = g.bf(P1, &BEAR_CUB);
    g.attack(P0, &[giant], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[(cub, giant)]);
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(g.s.pending, None);
    assert_eq!(g.s.priority, Some(P0));
    assert!(g.s.object(cub).is_none());
    assert_eq!(g.life(P1), 20);
}

#[test]
fn double_striking_trampler_assigns_in_each_damage_step() {
    // Rule 510.4: a double striker assigns damage in both combat damage
    // steps. Its blocker dies in the first; in the second it is still
    // blocked but nothing blocks it, so with trample all its damage goes to
    // the player (702.19d) without a choice.
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(
                P0,
                test_creature("Rhino", 4, 4, &[Keyword::DoubleStrike, Keyword::Trample]),
            )
            .battlefield(P1, &[BEAR_CUB]),
    );
    let rhino = g.s.find_on_battlefield_named(P0, "Rhino").unwrap();
    let cub = g.bf(P1, &BEAR_CUB);
    g.attack(P0, &[rhino], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[(cub, rhino)]);
    g.advance_to(1, Step::FirstStrikeCombatDamage);
    assert!(matches!(
        g.s.pending,
        Some(Decision::AssignCombatDamage { amount: 4, .. })
    ));
    g.act(assign_damage(
        P0,
        vec![
            assign(Target::Object(cub), 2),
            assign(Target::Player(P1), 2),
        ],
    ));
    assert_eq!(g.life(P1), 18);
    assert!(g.s.object(cub).is_none());
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(g.s.pending, None, "no blockers left: nothing to choose");
    assert_eq!(g.life(P1), 14);
    assert_eq!(g.s.object(rhino).unwrap().damage, 0, "the cub died first");
}

#[test]
fn cant_block_after_blocking_doesnt_remove_the_blocker_from_combat() {
    // Rule 506.4a: an effect that would have stopped a creature from
    // blocking doesn't remove it from combat once it's blocking.
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(
                P0,
                &[BEAR_CUB, SOWER_OF_CHAOS, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .battlefield(P1, &[BEAR_CUB]),
    );
    let attacker = g.bf(P0, &BEAR_CUB);
    let sower = g.bf(P0, &SOWER_OF_CHAOS);
    let mountains = g.s.find_all_on_battlefield(P0, &MOUNTAIN);
    let blocker = g.bf(P1, &BEAR_CUB);
    g.attack(P0, &[attacker], P1);
    // Rule 508.2: after attackers are declared, the active player gets
    // priority.
    assert_eq!((g.s.pending.clone(), g.s.priority), (None, Some(P0)));
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[(blocker, attacker)]);
    g.s = activate(
        &g.s,
        P0,
        sower,
        0,
        vec![Target::Object(blocker)],
        Payment::tap(&mountains),
    )
    .unwrap();
    g.resolve_top();
    assert!(g.s.object(blocker).unwrap().is_blocking(), "still blocking");
    g.advance_to(1, Step::CombatDamage);
    assert!(
        g.s.object(attacker).is_none(),
        "the blocker dealt its damage"
    );
    assert!(g.s.object(blocker).is_none());
    assert_eq!(g.life(P1), 20);
}
