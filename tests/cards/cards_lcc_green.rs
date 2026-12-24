//! Behaviour tests for The Lost Caverns of Ixalan Commander (LCC) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The card a discover offers to cast.
fn discovered(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected the discover cast, got {other:?}"),
    }
}

fn murder(s: &GameState, target: ObjectId) -> GameState {
    play(s, P0, &MURDER, vec![Target::Object(target)])
}

/// Eight permanent cards in the graveyard: a creature, an artifact and six
/// lands, with an instant that doesn't count.
const DESCENDED: [OracleId; 9] = [
    GRIZZLY_BEARS,
    SOL_RING,
    LIGHTNING_BOLT,
    FOREST,
    FOREST,
    FOREST,
    FOREST,
    FOREST,
    FOREST,
];

/// Bygone Marvels: with eight permanent cards in the graveyard it's copied
/// twice, each copy with new targets if you choose; the spell is exiled.
#[test]
fn bygone_marvels_descend_eight_copies_it_twice() {
    let s = Scenario::new()
        .graveyard(P0, &DESCENDED)
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[BYGONE_MARVELS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let in_graveyard = |s: &GameState, c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let bears = in_graveyard(&s, &GRIZZLY_BEARS);
    let ring = in_graveyard(&s, &SOL_RING);
    let forest = in_graveyard(&s, &FOREST);
    let try_at = |target: ObjectId| {
        let card = s.find_in_hand(P0, &BYGONE_MARVELS).unwrap();
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(
        try_at(in_graveyard(&s, &LIGHTNING_BOLT)).is_err(),
        "not a permanent card"
    );
    assert!(
        try_at(s.find_in_graveyard(P1, &HILL_GIANT).unwrap()).is_err(),
        "not yours"
    );
    let s = try_at(bears).unwrap();
    assert_eq!(s.stack.len(), 2, "the cast trigger");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    assert_eq!(s.stack.len(), 3);
    let s = resolve_stack(&s);
    for c in [GRIZZLY_BEARS, SOL_RING, FOREST] {
        assert!(s.find_in_hand(P0, &c).is_some());
    }
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1, "only the card itself");
}

/// Bygone Marvels with seven permanent cards isn't copied; countered in
/// response to its trigger, it still is (ruling).
#[test]
fn bygone_marvels_without_descend_eight_and_countered() {
    let s = Scenario::new()
        .graveyard(P0, &DESCENDED[..8])
        .hand(P0, &[BYGONE_MARVELS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &BYGONE_MARVELS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "seven permanent cards");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    exiled(&s, &BYGONE_MARVELS);

    let s = Scenario::new()
        .graveyard(P0, &DESCENDED)
        .hand(P0, &[BYGONE_MARVELS])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = cast(
        &s,
        P0,
        &BYGONE_MARVELS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let marvels = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(marvels)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BYGONE_MARVELS).is_some());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &BYGONE_MARVELS).is_some());
}

/// Contest of Claws: the excess damage (damage already marked counts) is
/// what it discovers for.
#[test]
fn contest_of_claws_discovers_for_the_excess() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CONTEST_OF_CLAWS])
        // Bear Cub (mana value 2) is too big for discover 1.
        .library(P0, &[FOREST, BEAR_CUB, SAVANNAH_LIONS, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &CONTEST_OF_CLAWS).unwrap();
    for targets in [[bears, giant], [giant, giant]] {
        let targets = targets.map(Target::Object).to_vec();
        assert!(cast_from(&s, P0, card, targets, Payment::from_pool()).is_err());
    }
    let s = play(
        &s,
        P0,
        &CONTEST_OF_CLAWS,
        vec![Target::Object(giant), Target::Object(bears)],
    );
    let lions = discovered(&s);
    assert_eq!(s.object(lions).unwrap().card.name, "Savannah Lions");
    let cast_it = resolve_top(&cast_from(&s, P0, lions, vec![], free()).unwrap());
    assert!(cast_it.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(cast_it.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Contest of Claws with no excess damage doesn't discover.
#[test]
fn contest_of_claws_without_excess_doesnt_discover() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CONTEST_OF_CLAWS])
        .library(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = play(
        &s,
        P0,
        &CONTEST_OF_CLAWS,
        vec![Target::Object(bears), Target::Object(cub)],
    );
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Curious Altisaur draws for each Dinosaur of yours that connects, itself
/// included, not for another creature.
#[test]
fn curious_altisaur_draws_for_dinosaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[CURIOUS_ALTISAUR, NEST_ROBBER, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let attackers = [CURIOUS_ALTISAUR, NEST_ROBBER, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    assert!(!s.object(attackers[0]).unwrap().tapped, "vigilance");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_stack(&s).player(P0).hand.len(), 2);
}

/// Deeproot Historian gives retrace to Merfolk and Druid cards in your
/// graveyard, and to no other card there.
#[test]
fn deeproot_historian_gives_retrace() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPROOT_HISTORIAN])
        .graveyard(P0, &[SWORN_GUARDIAN, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .graveyard(P1, &[HEADWATER_SENTRIES])
        .hand(P0, &[FOREST, HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let retrace = |s: &GameState, owner: PlayerId, card: &OracleId, discard: &OracleId| {
        let id = s.find_in_graveyard(owner, card).unwrap();
        let discarded = s.find_in_hand(P0, discard).unwrap();
        cast_from(
            s,
            P0,
            id,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(discarded)],
                ..Payment::from_pool()
            },
        )
    };
    // Sworn Guardian is a Merfolk, Llanowar Elves a Druid.
    for card in [SWORN_GUARDIAN, LLANOWAR_ELVES] {
        assert!(
            retrace(&s, P0, &card, &HILL_GIANT).is_err(),
            "discards a land card"
        );
        let s = resolve_top(&retrace(&s, P0, &card, &FOREST).unwrap());
        assert!(s.find_on_battlefield(P0, &card).is_some());
        assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    }
    assert!(retrace(&s, P0, &GRIZZLY_BEARS, &FOREST).is_err());
    assert!(retrace(&s, P1, &HEADWATER_SENTRIES, &FOREST).is_err());
    let guardian = s.find_in_graveyard(P0, &SWORN_GUARDIAN).unwrap();
    assert!(
        cast_from(&s, P0, guardian, vec![], Payment::from_pool()).is_err(),
        "without discarding"
    );
}

/// Dinosaur Egg evolves; as it dies you may discover its toughness as it
/// last existed.
#[test]
fn dinosaur_egg_evolves_and_hatches() {
    let s = Scenario::new()
        .battlefield(P0, &[DINOSAUR_EGG])
        .hand(P0, &[HILL_GIANT, MURDER])
        // Discover 4: Colossal Dreadmaw (6) is too big, Serra Angel (5) too.
        .library(P0, &[COLOSSAL_DREADMAW, SERRA_ANGEL, HEADWATER_SENTRIES])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let egg = bf(&s, P0, &DINOSAUR_EGG);
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, egg), (1, 4), "evolved: 3 power is greater than 0");
    let s = resolve_top(&murder(&s, egg));
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert_eq!(declined.player(P0).library.len(), 3);
    let s = option(&s, P0, 1);
    let found = discovered(&s);
    assert_eq!(s.object(found).unwrap().card.name, "Headwater Sentries");
    let s = resolve_top(&cast_from(&s, P0, found, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &HEADWATER_SENTRIES).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Sunfrill Imitator becomes another Dinosaur of yours but keeps its name
/// and this ability, so it can change again; you may decline.
#[test]
fn sunfrill_imitator_copies_but_keeps_its_name_and_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNFRILL_IMITATOR, COLOSSAL_DREADMAW, HILL_GIANT])
        .battlefield(P1, &[NEST_ROBBER])
        .build();
    let imitator = bf(&s, P0, &SUNFRILL_IMITATOR);
    let dreadmaw = bf(&s, P0, &COLOSSAL_DREADMAW);
    let s = attack(&to_declare_attackers(&s), P0, &[imitator], P1);
    let refused = |target: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(target)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(imitator), "another");
    assert!(refused(bf(&s, P0, &HILL_GIANT)), "not a Dinosaur");
    assert!(refused(bf(&s, P1, &NEST_ROBBER)), "not yours");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(dreadmaw)]));
    let declined = option(&s, P0, 0);
    assert_eq!(pt(&declined, imitator), (3, 3));
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, imitator), (6, 6));
    let now = s.characteristics(imitator).unwrap();
    assert_eq!(now.name, "Sunfrill Imitator");
    assert!(s.has_keyword(imitator, Keyword::Trample));
    assert_eq!(now.mana_value(), 6);
    ability_index(&s, imitator, "you may have it become a copy");
}

/// Sunfrill Imitator copying a legendary Dinosaur is legendary, but its name
/// keeps the legend rule from applying (ruling).
#[test]
fn sunfrill_imitator_copies_a_legend() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNFRILL_IMITATOR, PANTLAZA_SUN_FAVORED])
        .build();
    let imitator = bf(&s, P0, &SUNFRILL_IMITATOR);
    let pantlaza = bf(&s, P0, &PANTLAZA_SUN_FAVORED);
    let s = attack(&to_declare_attackers(&s), P0, &[imitator], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pantlaza)]));
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none(), "no legend rule choice");
    assert!(
        s.characteristics(imitator)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    assert_eq!(pt(&s, imitator), (4, 4));
    assert!(s.object(pantlaza).unwrap().is_on_battlefield());
}

/// Tributary Instructor mentors an attacker with lesser power, and draws as
/// a creature of yours with a +1/+1 counter dies.
#[test]
fn tributary_instructor_mentors_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIBUTARY_INSTRUCTOR, GRIZZLY_BEARS])
        .build();
    let instructor = bf(&s, P0, &TRIBUTARY_INSTRUCTOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[instructor, bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_ones(&s, bears), 1);

    let kill = |player: PlayerId, card: OracleId, counters: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[TRIBUTARY_INSTRUCTOR])
            .battlefield(player, std::slice::from_ref(&card))
            .counters(player, &card, CounterKind::PlusOnePlusOne, counters)
            .hand(P0, &[MURDER])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Black, 3)
            .build();
        let target = bf(&s, player, &card);
        resolve_stack(&murder(&s, target)).player(P0).hand.len()
    };
    assert_eq!(kill(P0, GRIZZLY_BEARS, 1), 1);
    assert_eq!(kill(P0, GRIZZLY_BEARS, 0), 0);
    assert_eq!(kill(P1, GRIZZLY_BEARS, 1), 0);
}

/// Dinosaur Egg dying with toughness below 0 discovers 0 (107.1b).
#[test]
fn dinosaur_egg_shrunk_to_death_discovers_zero() {
    let shrink = CardDefinition::instant(OracleId::new("test-shrink"), "test-shrink", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::pump(Objects::Target(0), -5, -5),
    );
    let s = Scenario::new()
        .battlefield(P0, &[DINOSAUR_EGG])
        .card_in_hand(P0, shrink)
        .library(P0, &[SAVANNAH_LIONS, ORNITHOPTER, FOREST])
        .build();
    let egg = Target::Object(bf(&s, P0, &DINOSAUR_EGG));
    let s = play(&s, P0, &OracleId::new("test-shrink"), vec![egg]);
    let s = option(&resolve_top(&s), P0, 1);
    let found = discovered(&s);
    assert_eq!(s.object(found).unwrap().card.name, "Ornithopter");
}

/// Contest of Claws: for a source with deathtouch 1 damage is lethal, so the
/// rest is excess (120.4a).
#[test]
fn contest_of_claws_counts_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONGLOVE_WINNOWER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CONTEST_OF_CLAWS])
        .library(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let targets = vec![
        Target::Object(bf(&s, P0, &MOONGLOVE_WINNOWER)),
        Target::Object(bf(&s, P1, &HILL_GIANT)),
    ];
    let s = play(&s, P0, &CONTEST_OF_CLAWS, targets);
    let found = discovered(&s);
    assert_eq!(
        s.object(found).unwrap().card.name,
        "Savannah Lions",
        "discover 1"
    );
}

/// Scion of Calamity: myriad makes no token against the only opponent; its
/// combat damage to a player destroys an artifact or enchantment of theirs.
#[test]
fn scion_of_calamity_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_CALAMITY, SOL_RING])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .build();
    let scion = bf(&s, P0, &SCION_OF_CALAMITY);
    let s = attack(&to_declare_attackers(&s), P0, &[scion], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2, "no token");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 15);
    let aim = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(aim(bf(&s, P0, &SOL_RING)).is_err(), "not theirs");
    assert!(aim(bf(&s, P1, &GRIZZLY_BEARS)).is_err(), "a creature");
    for card in [SOL_RING, GLORIOUS_ANTHEM] {
        let after = resolve_top(&aim(bf(&s, P1, &card)).unwrap());
        assert!(after.find_in_graveyard(P1, &card).is_some());
    }
}

/// Uses `P0`'s Map on their Grizzly Bears.
fn map_on_bears(s: &GameState) -> GameState {
    let map = s.find_on_battlefield_named(P0, "Map Token").unwrap();
    let i = ability_index(s, map, "explores");
    let bears = Target::Object(bf(s, P0, &GRIZZLY_BEARS));
    resolve_top(&activate(s, P0, map, i, vec![bears], Payment::from_pool()).unwrap())
}

/// Topography Tracker makes a Map as it enters, and each explore of a
/// creature of yours becomes two, one after the other.
#[test]
fn topography_tracker_explores_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TOPOGRAPHY_TRACKER])
        .library(P0, &[HILL_GIANT, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&play(&s, P0, &TOPOGRAPHY_TRACKER, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = map_on_bears(&s);
    assert_eq!(plus_ones(&s, bears), 1);
    let giant = s.player(P0).library[0];
    // Into the graveyard: the second explore finds the Forest.
    let gone = choose(&s, P0, vec![giant]);
    assert!(gone.pending.is_none());
    assert!(gone.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(gone.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(plus_ones(&gone, bears), 1);
    // Left on top: the second explore reveals it again.
    let again = keep_or_none(&s);
    assert_eq!(plus_ones(&again, bears), 2);
    let done = keep_or_none(&again);
    assert!(done.pending.is_none());
    assert_eq!(done.player(P0).library.len(), 3);
}

/// Answers the explore's question with no card: it stays on top.
fn keep_or_none(s: &GameState) -> GameState {
    assert!(s.pending.is_some());
    choose(s, P0, vec![])
}

/// Two Trackers: four explores. An opponent's creature explores once.
#[test]
fn topography_tracker_twice_and_the_opponents_creatures() {
    let map = cards::token(&cards::token_ids::MAP).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[TOPOGRAPHY_TRACKER, TOPOGRAPHY_TRACKER, GRIZZLY_BEARS])
        .permanent(P0, map)
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert_eq!(map_on_bears(&s).player(P0).hand.len(), 4);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TOPOGRAPHY_TRACKER])
        .hand(P1, &[MERFOLK_BRANCHWALKER])
        .library(P1, &[FOREST; 6])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&play(&s, P1, &MERFOLK_BRANCHWALKER, vec![]));
    assert_eq!(s.player(P1).hand.len(), 1);
}
