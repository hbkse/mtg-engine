//! Behaviour tests for the white Commander 2015 (C15) cards, each checked
//! against its Oracle text and its rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

// ----- Dawnbreak Reclaimer ---------------------------------------------------

/// P0's end step, Dawnbreak Reclaimer's trigger resolving.
fn reclaiming(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNBREAK_RECLAIMER])
        .graveyard(P0, mine)
        .graveyard(P1, theirs)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    resolve_top(&s)
}

fn chooser(s: &GameState) -> (PlayerId, Vec<ObjectId>) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => (*player, candidates.clone()),
        other => panic!("expected a choice of a card, got {other:?}"),
    }
}

#[test]
fn dawnbreak_reclaimer_returns_your_pick_and_theirs() {
    let s = reclaiming(
        &[SERRA_ANGEL, LLANOWAR_ELVES, FOREST],
        &[GRIZZLY_BEARS, HILL_GIANT, LIGHTNING_BOLT],
    );
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    // You choose in the opponent's graveyard, creature cards only.
    let (player, candidates) = chooser(&s);
    assert_eq!((player, candidates.len()), (P0, 2));
    assert!(candidates.contains(&giant));
    let s = choose(&s, P0, vec![giant]);
    // Then that player in yours.
    let (player, candidates) = chooser(&s);
    assert_eq!((player, candidates.len()), (P1, 2));
    assert!(candidates.contains(&elves));
    let s = choose(&s, P1, vec![elves]);

    let returned = option(&s, P0, 1);
    assert!(returned.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(returned.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(returned.find_in_graveyard(P0, &SERRA_ANGEL).is_some());

    let kept = option(&s, P0, 0);
    assert_eq!(kept.player(P0).graveyard.len(), 3);
    assert_eq!(kept.player(P1).graveyard.len(), 3);
}

/// Ruling: with no creature card in any opponent's graveyard, "you'll still
/// have the option to return a creature card from your graveyard"; the other
/// way round, the same.
#[test]
fn dawnbreak_reclaimer_returns_only_one_when_a_graveyard_has_no_creature() {
    let s = reclaiming(&[SERRA_ANGEL], &[LIGHTNING_BOLT]);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());

    let s = reclaiming(&[], &[HILL_GIANT]);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());

    let s = reclaiming(&[FOREST], &[]);
    assert!(s.pending.is_none(), "nothing to return");
}

// ----- Oreskos Explorer ------------------------------------------------------

fn exploring(mine: usize, theirs: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ORESKOS_EXPLORER])
        .battlefield(P0, &vec![FOREST; mine])
        .battlefield(P1, &vec![FOREST; theirs])
        .library(P0, &[ISLAND, PLAINS, TUNDRA])
        .library(P0, &[MOUNTAIN; 20])
        .mana(P0, ManaType::White, 2)
        .build();
    resolve_stack(&play(&s, P0, &ORESKOS_EXPLORER, vec![]))
}

/// "Plains cards" have the subtype; X is one in a two-player game.
#[test]
fn oreskos_explorer_finds_a_plains_when_the_opponent_has_more_lands() {
    let s = exploring(1, 2);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let tundra = find_in_library(&s, P0, &TUNDRA).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    for bad in [vec![island], vec![plains, tundra]] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: bad,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&s, P0, vec![tundra]);
    assert!(s.find_in_hand(P0, &TUNDRA).is_some());
    assert_eq!(s.player(P0).library.len(), 22);
}

/// Ruling: "If no player controls more lands than you do, you'll still
/// search and shuffle your library, although you can't find any cards."
#[test]
fn oreskos_explorer_only_shuffles_when_nobody_has_more_lands() {
    let s = exploring(2, 2);
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![]),
        None => s,
    };
    assert!(s.player(P0).hand.is_empty());
    let names: Vec<&str> = s
        .player(P0)
        .library
        .iter()
        .take(3)
        .map(|id| s.object(*id).unwrap().card.name.as_str())
        .collect();
    assert_ne!(names, ["Island", "Plains", "Tundra"], "shuffled");
}

// ----- Kalemne's Captain -----------------------------------------------------

/// "When this creature becomes monstrous, exile all artifacts and
/// enchantments"; once monstrous, it can't become monstrous again.
#[test]
fn kalemnes_captain_exiles_artifacts_and_enchantments_once() {
    let s = plenty(
        Scenario::new()
            .battlefield(
                P0,
                &[KALEMNES_CAPTAIN, SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS],
            )
            .battlefield(P1, &[ORNITHOPTER, FOREST])
            .hand(P0, &[THOUGHT_VESSEL]),
        P0,
    )
    .build();
    let captain = bf(&s, P0, &KALEMNES_CAPTAIN);
    let s = use_ability(&s, P0, &KALEMNES_CAPTAIN, "Monstrosity", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(is_monstrous(&s, captain));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, captain), (8, 8));
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());

    let s = play(&s, P0, &THOUGHT_VESSEL, vec![]);
    let s = use_ability(&s, P0, &KALEMNES_CAPTAIN, "Monstrosity", vec![]).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, captain), (8, 8));
    assert!(s.find_on_battlefield(P0, &THOUGHT_VESSEL).is_some());
}

// ----- Bastion Protector -----------------------------------------------------

/// Without a commander (rule 903.3) nothing gets the bonus, the Protector
/// itself included.
#[test]
fn bastion_protector_helps_no_creature_that_isnt_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[BASTION_PROTECTOR, GRIZZLY_BEARS])
        .build();
    for (card, size) in [(&BASTION_PROTECTOR, (3, 3)), (&GRIZZLY_BEARS, (2, 2))] {
        let id = bf(&s, P0, card);
        assert_eq!(pt(&s, id), size);
        assert!(!s.has_keyword(id, Keyword::Indestructible));
    }
}

// ----- Grasp of Fate ---------------------------------------------------------

/// Grasp of Fate cast and on the battlefield, its trigger's target asked for.
fn grasping(theirs: &[OracleId]) -> GameState {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GRASP_OF_FATE, DEMYSTIFY])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, theirs),
        P0,
    )
    .build();
    play(&s, P0, &GRASP_OF_FATE, vec![])
}

#[test]
fn grasp_of_fate_exiles_until_it_leaves() {
    let s = grasping(&[GRIZZLY_BEARS, FOREST, SOL_RING]);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ring = bf(&s, P1, &SOL_RING);
    let forest = bf(&s, P1, &FOREST);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    for bad in [
        vec![obj(forest)],
        vec![obj(lions)],
        vec![obj(bears), obj(ring)],
    ] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: bad,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    exiled(&s, &GRIZZLY_BEARS);
    let grasp = bf(&s, P0, &GRASP_OF_FATE);
    let s = play(&s, P0, &DEMYSTIFY, vec![obj(grasp)]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// "Up to one"; ruling: "If Grasp of Fate leaves the battlefield before its
/// triggered ability resolves, no nonland permanents will be exiled."
#[test]
fn grasp_of_fate_may_take_nothing_and_takes_nothing_once_gone() {
    let s = grasping(&[GRIZZLY_BEARS]);
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(none.exile.is_empty());

    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let grasp = bf(&s, P0, &GRASP_OF_FATE);
    let s = play(&s, P0, &DEMYSTIFY, vec![obj(grasp)]);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Shielded by Faith -----------------------------------------------------

/// Shielded by Faith on P0's Grizzly Bears.
fn shielded(hand: &[OracleId]) -> GameState {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SHIELDED_BY_FAITH])
            .hand(P0, hand)
            .battlefield(P0, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    play(&s, P0, &SHIELDED_BY_FAITH, vec![obj(bears)])
}

#[test]
fn shielded_by_faith_makes_its_creature_indestructible() {
    let s = shielded(&[LIGHTNING_BOLT]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(bears)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn shielded_by_faith_may_move_to_a_creature_that_enters() {
    let s = shielded(&[LLANOWAR_ELVES]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, P0, &LLANOWAR_ELVES, vec![]));
    let elves = bf(&s, P0, &LLANOWAR_ELVES);

    let moved = option(&s, P0, 1);
    assert!(moved.has_keyword(elves, Keyword::Indestructible));
    assert!(!moved.has_keyword(bears, Keyword::Indestructible));

    let stayed = option(&s, P0, 0);
    assert!(!stayed.has_keyword(elves, Keyword::Indestructible));
    assert!(stayed.has_keyword(bears, Keyword::Indestructible));
}

/// Rule 701.3b: it doesn't move onto a creature it can't enchant.
#[test]
fn shielded_by_faith_stays_put_when_the_creature_is_protected_from_white() {
    let s = shielded(&[BLACK_KNIGHT]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, P0, &BLACK_KNIGHT, vec![]));
    let s = match s.pending {
        Some(_) => option(&s, P0, 1),
        None => s,
    };
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(s.find_on_battlefield(P0, &SHIELDED_BY_FAITH).is_some());
}

// ----- Righteous Confluence --------------------------------------------------

fn righteous(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &RIGHTEOUS_CONFLUENCE).unwrap();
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

fn before_righteous(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    plenty(
        Scenario::new()
            .hand(P0, &[RIGHTEOUS_CONFLUENCE])
            .hand(P1, &[DEMYSTIFY])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .mana(P1, ManaType::White, 1),
        P0,
    )
    .build()
}

/// Ruling: the third mode three times is three life-gaining events: Karlov
/// gets six counters.
#[test]
fn righteous_confluence_gains_life_three_separate_times() {
    let s = before_righteous(&[KARLOV_OF_THE_GHOST_COUNCIL], &[]);
    let s = resolve_stack(&righteous(&s, vec![2, 2, 2], vec![]).unwrap());
    assert_eq!(s.player(P0).life, 35);
    let karlov = bf(&s, P0, &KARLOV_OF_THE_GHOST_COUNCIL);
    assert_eq!(pt(&s, karlov), (8, 8));
}

#[test]
fn righteous_confluence_makes_a_knight_and_exiles_two_enchantments() {
    let s = before_righteous(&[], &[GLORIOUS_ANTHEM, HOWLING_MINE, HARDENED_SCALES]);
    let anthem = bf(&s, P1, &GLORIOUS_ANTHEM);
    let scales = bf(&s, P1, &HARDENED_SCALES);
    let mine = bf(&s, P1, &HOWLING_MINE);
    assert!(righteous(&s, vec![0, 1, 1], vec![obj(anthem), obj(mine)]).is_err());
    assert!(
        righteous(&s, vec![0, 1], vec![obj(anthem)]).is_err(),
        "three"
    );
    let s = righteous(&s, vec![0, 1, 1], vec![obj(anthem), obj(scales)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
    let knight = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert_eq!(pt(&s, knight), (2, 2));
    assert!(s.has_keyword(knight, Keyword::Vigilance));
}

/// Ruling: with every target illegal the spell doesn't resolve, the modes
/// without targets included; with one still legal it does.
#[test]
fn righteous_confluence_fizzles_only_when_every_target_is_gone() {
    let s = before_righteous(&[], &[GLORIOUS_ANTHEM, HARDENED_SCALES]);
    let anthem = bf(&s, P1, &GLORIOUS_ANTHEM);
    let scales = bf(&s, P1, &HARDENED_SCALES);
    let answered = |targets: Vec<Target>, modes: Vec<usize>| {
        let s = righteous(&s, modes, targets).unwrap();
        let s = act(&s, GameAction::pass(P0));
        let s = play(&s, P1, &DEMYSTIFY, vec![obj(anthem)]);
        resolve_stack(&s)
    };
    let fizzled = answered(vec![obj(anthem)], vec![0, 1, 2]);
    assert_eq!(fizzled.player(P0).life, 20);
    assert!(fizzled.permanents_controlled_by(P0).is_empty());

    let resolved = answered(vec![obj(anthem), obj(scales)], vec![1, 1, 2]);
    assert_eq!(resolved.player(P0).life, 25);
    assert_eq!(exiled_owned_by(&resolved, P1).len(), 1);
}

// ----- Herald of the Host ----------------------------------------------------

/// Ruling: "If the defending player is your only opponent, no tokens are put
/// onto the battlefield."
#[test]
fn herald_of_the_host_attacks_alone_against_one_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_THE_HOST])
        .build();
    let herald = bf(&s, P0, &HERALD_OF_THE_HOST);
    assert!(s.has_keyword(herald, Keyword::Flying));
    let s = attack(&to_declare_attackers(&s), P0, &[herald], P1);
    assert!(!s.object(herald).unwrap().tapped, "vigilance");
    assert_eq!(s.stack.len(), 1, "myriad");
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield.len(), 1);
}
