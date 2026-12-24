//! Behaviour tests for the red cards whose first printing in scope is in
//! Murders at Karlov Manor Commander (MKC): each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn damage(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

// ----- Prisoner's Dilemma ---------------------------------------------------------------------

/// The opponent chooses: silence is 4 damage to them, snitch 8.
#[test]
fn prisoners_dilemma_deals_4_for_silence_or_8_for_snitch() {
    let s = pool_for(
        Scenario::new().hand(P0, &[PRISONERS_DILEMMA]),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let s = play(&s, P0, &PRISONERS_DILEMMA, vec![]);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })),
        "{:?}",
        s.pending
    );
    let silence = option(&s, P1, 0);
    assert_eq!((silence.player(P0).life, silence.player(P1).life), (20, 16));
    let snitch = option(&s, P1, 1);
    assert_eq!((snitch.player(P0).life, snitch.player(P1).life), (20, 12));
}

/// "Flashback {5}{R}{R}".
#[test]
fn prisoners_dilemma_has_flashback() {
    let s = pool_for(
        Scenario::new().graveyard(P0, &[PRISONERS_DILEMMA]),
        P0,
        "{5}{R}{R}",
    )
    .build();
    let card = s.find_in_graveyard(P0, &PRISONERS_DILEMMA).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P1).life, 16);
    exiled(&s, &PRISONERS_DILEMMA);
}

// ----- Showstopping Surprise ------------------------------------------------------------------

/// "Turn it face up if it's face down. Then it deals damage equal to its
/// power to each other creature": the power it has face up.
#[test]
fn showstopping_surprise_turns_it_face_up_first() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GLACIAL_STALKER, SHOWSTOPPING_SURPRISE])
            .battlefield(P0, &[COLOSSAL_DREADMAW])
            .battlefield(P1, &[COLOSSAL_DREADMAW]),
        P0,
    )
    .build();
    let (s, stalker) = play_face_down(&s, P0, &GLACIAL_STALKER);
    assert_eq!(pt(&s, stalker), (2, 2));
    let s = play(
        &s,
        P0,
        &SHOWSTOPPING_SURPRISE,
        vec![Target::Object(stalker)],
    );
    assert!(!s.object(stalker).unwrap().face_down);
    assert_eq!(pt(&s, stalker), (4, 5));
    assert_eq!(damage(&s, stalker), 0);
    assert_eq!(damage(&s, bf(&s, P0, &COLOSSAL_DREADMAW)), 4);
    assert_eq!(damage(&s, bf(&s, P1, &COLOSSAL_DREADMAW)), 4);
    assert_eq!(s.player(P1).life, 20);
}

/// A face-up creature deals its damage all the same; an opponent's creature
/// can't be chosen.
#[test]
fn showstopping_surprise_works_with_a_face_up_creature() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SHOWSTOPPING_SURPRISE])
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[COLOSSAL_DREADMAW]),
        P0,
    )
    .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let dreadmaw = bf(&s, P1, &COLOSSAL_DREADMAW);
    let cast_at = |id| {
        try_cast(
            &s,
            P0,
            &SHOWSTOPPING_SURPRISE,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(cast_at(dreadmaw).is_err());
    let s = resolve_top(&cast_at(giant).unwrap());
    assert_eq!(damage(&s, dreadmaw), 3);
    assert_eq!(damage(&s, giant), 0);
}

/// Ruling: one that can't be turned face up stays face down and still deals
/// damage equal to its power.
#[test]
fn showstopping_surprise_with_a_creature_that_cant_be_turned_face_up() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .hand(P0, &[GLACIAL_STALKER, SHOWSTOPPING_SURPRISE])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[KARLOV_WATCHDOG, COLOSSAL_DREADMAW])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let (s, stalker) = play_face_down(&s, P0, &GLACIAL_STALKER);
    // The opponent's turn: the Watchdog's rule applies.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOWSTOPPING_SURPRISE,
        vec![Target::Object(stalker)],
        Payment::tap(&lands),
    ));
    assert!(s.object(stalker).unwrap().face_down);
    assert_eq!(damage(&s, bf(&s, P1, &COLOSSAL_DREADMAW)), 2);
}

// ----- Tesak, Judith's Hellhound --------------------------------------------------------------

/// Tesak has unleash; the counter gives it haste and stops it blocking.
#[test]
fn tesak_is_unleashed() {
    let s = pool_for(
        Scenario::new().hand(P0, &[TESAK_JUDITHS_HELLHOUND]),
        P0,
        "{3}{R}",
    )
    .build();
    let s = play(&s, P0, &TESAK_JUDITHS_HELLHOUND, vec![]);
    let tesak = enter_choice_for(&s, &TESAK_JUDITHS_HELLHOUND);
    let with = option(&s, P0, 1);
    assert_eq!(pt(&with, tesak), (4, 4));
    assert!(with.has_keyword(tesak, Keyword::Haste));
    let without = option(&s, P0, 0);
    assert_eq!(pt(&without, tesak), (3, 3));
    assert!(!without.has_keyword(tesak, Keyword::Haste));
}

/// "Other Dogs you control have unleash": asked as a Dog enters, not of
/// another creature; one with a +1/+1 counter can't block.
#[test]
fn tesak_gives_other_dogs_unleash() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .battlefield(P0, &[TESAK_JUDITHS_HELLHOUND])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[ALPINE_WATCHDOG, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(bears.pending.is_none());
    let s = play(&s, P0, &ALPINE_WATCHDOG, vec![]);
    let dog = enter_choice_for(&s, &ALPINE_WATCHDOG);
    for (answer, can_block) in [(1, false), (0, true)] {
        let s = option(&s, P0, answer);
        assert_eq!(pt(&s, dog), if can_block { (2, 2) } else { (3, 3) });
        assert_eq!(s.has_keyword(dog, Keyword::Haste), !can_block);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
        assert_eq!(
            try_declare_blocks(&s, P0, &[(dog, giant)]).is_ok(),
            can_block
        );
    }
}

/// "Creatures you control with counters on them have haste", counters of any
/// kind; not an opponent's.
#[test]
fn tesak_gives_haste_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[TESAK_JUDITHS_HELLHOUND, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("stun".into()), 1)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P1, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P0, &HILL_GIANT), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &SAVANNAH_LIONS), Keyword::Haste));
}

/// "Whenever Tesak attacks, add {R} for each attacking creature", Tesak
/// included, counted as it resolves.
#[test]
fn tesak_adds_red_mana_for_each_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[TESAK_JUDITHS_HELLHOUND, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let tesak = bf(&s, P0, &TESAK_JUDITHS_HELLHOUND);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let at = to_declare_attackers(&s);
    let all = resolve_top(&attack(&at, P0, &[tesak, bears], P1));
    assert_eq!(all.player(P0).mana_pool.get(ManaType::Red), 2);
    let without = attack(&at, P0, &[bears, giant], P1);
    assert!(without.stack.is_empty());
}

// ----- Havoc Eater ----------------------------------------------------------------------------

/// "For each opponent, goad up to one target creature that opponent
/// controls. Put X +1/+1 counters on this creature, where X is the total
/// power of creatures goaded this way."
#[test]
fn havoc_eater_goads_and_grows() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[HAVOC_EATER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS]),
        P0,
    )
    .build();
    let s = play(&s, P0, &HAVOC_EATER, vec![]);
    let eater = bf(&s, P0, &HAVOC_EATER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let aim = |targets| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(aim(vec![Target::Object(mine)]).is_err());
    let one = resolve_top(&aim(vec![Target::Object(giant)]).unwrap());
    assert_eq!(one.goaders(giant), vec![P0]);
    assert_eq!(pt(&one, eater), (6, 6));
    let none = resolve_stack(&aim(vec![]).unwrap());
    assert!(none.goaders(giant).is_empty());
    assert_eq!(pt(&none, eater), (3, 3));
}

// ----- Hot Pursuit ----------------------------------------------------------------------------

/// "Suspect target creature an opponent controls. As long as this
/// enchantment remains on the battlefield, that creature is also goaded":
/// past your next turn, and it stays suspected afterwards.
#[test]
fn hot_pursuit_goads_while_it_remains() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .hand(P0, &[HOT_PURSUIT, DISENCHANT])
            .battlefield(P0, &[PLAINS, PLAINS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &HOT_PURSUIT, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert_eq!(s.goaders(bears), vec![P0]);
    // It must attack; on your next turn it's goaded still.
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && s.turn.step == Step::BeginningOfCombat
    });
    assert!(s.stack.is_empty(), "nobody has lost the game");
    assert_eq!(s.goaders(bears), vec![P0]);
    let pursuit = bf(&s, P0, &HOT_PURSUIT);
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(pursuit)],
        Payment::tap(&lands),
    ));
    assert!(s.goaders(bears).is_empty());
    assert!(s.has_keyword(bears, Keyword::Menace), "still suspected");
}

/// Ruling: if it leaves before its first ability resolves, the creature
/// becomes suspected but isn't goaded at all.
#[test]
fn hot_pursuit_gone_first_only_suspects() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[HOT_PURSUIT, DISENCHANT])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &HOT_PURSUIT, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let pursuit = bf(&s, P0, &HOT_PURSUIT);
    let s = resolve_stack(&play(&s, P0, &DISENCHANT, vec![Target::Object(pursuit)]));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert!(s.goaders(bears).is_empty());
}

// ----- Boltbender -----------------------------------------------------------------------------

/// "When this creature is turned face up, you may choose new targets for any
/// number of other spells and/or abilities": of any player, each kept or
/// changed to a legal target.
#[test]
fn boltbender_bends_spells_and_abilities() {
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P0, &[GRIZZLY_BEARS])
                .battlefield(P1, &[PRODIGAL_SORCERER, HILL_GIANT])
                .hand(P0, &[BOLTBENDER, LIGHTNING_BOLT])
                .hand(P1, &[TERROR]),
            P0,
        ),
        P1,
    )
    .build();
    let card = s.find_in_hand(P0, &BOLTBENDER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], disguise()).unwrap());
    let bender = *s.permanents_controlled_by(P0).last().unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &TERROR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let sorcerer = bf(&s, P1, &PRODIGAL_SORCERER);
    let i = ability_index(&s, sorcerer, "damage");
    let at_me = vec![Target::Player(P0)];
    let s = activate(&s, P1, sorcerer, i, at_me, Payment::default()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let up = GameAction::turn_face_up(P0, bender).payment(disguise());
    let s = act(&s, up.build());
    assert_eq!(pt(&s, bender), (4, 2));
    assert_eq!(s.stack.len(), 4);
    let s = resolve_top(&s);
    // The topmost first: the ability, Terror, then the Bolt.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let player = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Player(P1)],
    };
    assert!(
        apply(&s, player, &ApplyFlags::NONE).is_err(),
        "Terror needs a creature"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert!(s.pending.is_none());
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20 - 1 - 3));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    bf(&s, P0, &GRIZZLY_BEARS);
}

/// With nothing else on the stack it does nothing.
#[test]
fn boltbender_alone_does_nothing() {
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = pool_for(Scenario::new().hand(P0, &[BOLTBENDER]), P0, "{4}{R}").build();
    let card = s.find_in_hand(P0, &BOLTBENDER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], disguise()).unwrap());
    let bender = *s.permanents_controlled_by(P0).last().unwrap();
    let up = GameAction::turn_face_up(P0, bender).payment(disguise());
    let s = resolve_top(&act(&s, up.build()));
    assert!(s.pending.is_none() && s.stack.is_empty());
    bf(&s, P0, &BOLTBENDER);
}

/// Mob Verdict: "Each player secretly votes for another player, then those
/// votes are revealed. For each vote an opponent received, Mob Verdict deals 2
/// damage to that player and each creature that player controls. For each vote
/// you received, draw a card."
#[test]
fn mob_verdict_burns_and_draws_for_the_votes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[MOB_VERDICT])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .build();
    let mut s = play(&s, P0, &MOB_VERDICT, vec![]);
    // Each player has one other player to vote for.
    while let Some(pending) = &s.pending {
        let voter = pending.player();
        s = option(&s, voter, 0);
    }
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Rule 701.38d: with an additional vote, the opponent gets two and P0 one;
/// each deals its 2 damage and none is a draw for anyone else.
#[test]
fn mob_verdict_counts_additional_votes() {
    let ballots = CardDefinition::enchantment(OracleId::new("test-ballots"), "Ballots", "{0}")
        .with_ability(Ability::Static(StaticAbility::additional_vote()));
    let s = Scenario::new()
        .permanent(P0, ballots)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[MOB_VERDICT])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .build();
    let mut s = play(&s, P0, &MOB_VERDICT, vec![]);
    while let Some(pending) = &s.pending {
        let voter = pending.player();
        s = option(&s, voter, 0);
    }
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}
