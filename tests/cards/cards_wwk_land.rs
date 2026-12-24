//! Behaviour tests for the Worldwake (WWK) lands: each test plays or activates
//! the land and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn is_creature_land(s: &GameState, id: ObjectId) -> (bool, bool) {
    let c = s.characteristics(id).unwrap();
    (
        c.types.contains(&CardType::Land),
        c.types.contains(&CardType::Creature),
    )
}

/// The five manlands: still lands while animated, with their stats, and the
/// creature part ends at end of turn.
#[test]
fn manlands_animate_for_a_turn_and_stay_lands() {
    for (land, cost, colors, p, t, keyword) in [
        (
            CELESTIAL_COLONNADE,
            [
                (ManaType::White, 1),
                (ManaType::Blue, 1),
                (ManaType::Colorless, 3),
            ],
            "W/U",
            4,
            4,
            Some(Keyword::Flying),
        ),
        (
            CREEPING_TAR_PIT,
            [
                (ManaType::Blue, 1),
                (ManaType::Black, 1),
                (ManaType::Colorless, 1),
            ],
            "U/B",
            3,
            2,
            None,
        ),
        (
            STIRRING_WILDWOOD,
            [
                (ManaType::Green, 1),
                (ManaType::White, 1),
                (ManaType::Colorless, 1),
            ],
            "G/W",
            3,
            4,
            Some(Keyword::Reach),
        ),
        (
            LAVACLAW_REACHES,
            [
                (ManaType::Black, 1),
                (ManaType::Red, 1),
                (ManaType::Colorless, 1),
            ],
            "B/R",
            2,
            2,
            None,
        ),
        (
            RAGING_RAVINE,
            [
                (ManaType::Red, 1),
                (ManaType::Green, 1),
                (ManaType::Colorless, 2),
            ],
            "R/G",
            3,
            3,
            None,
        ),
    ] {
        let mut sc = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .library(P0, &[FOREST; 6])
            .library(P1, &[FOREST; 6]);
        for (m, n) in cost {
            sc = sc.mana(P0, m, n);
        }
        let s = sc.build();
        let id = bf(&s, P0, &land);
        assert_eq!(is_creature_land(&s, id), (true, false), "{colors}");
        let i = ability_index(&s, id, "becomes");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(
            is_creature_land(&s, id),
            (true, true),
            "{land}: still a land"
        );
        assert_eq!((s.power(id), s.toughness(id)), (Some(p), Some(t)));
        if let Some(k) = keyword {
            assert!(s.has_keyword(id, k));
        }
        let s = advance_until(&s, |s| s.turn.number >= 2);
        assert_eq!(
            is_creature_land(&s, id),
            (true, false),
            "{land}: ends with the turn"
        );
    }
}

/// Creeping Tar Pit can't be blocked the turn it's animated.
#[test]
fn creeping_tar_pit_is_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[CREEPING_TAR_PIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let pit = bf(&s, P0, &CREEPING_TAR_PIT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, pit, "becomes");
    let s = resolve_top(&activate(&s, P0, pit, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[pit], P1);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: pit,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

/// Lavaclaw Reaches: while a creature it has "{X}: +X/+0".
#[test]
fn lavaclaw_reaches_pumps_with_x() {
    let s = Scenario::new()
        .battlefield(P0, &[LAVACLAW_REACHES])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let id = bf(&s, P0, &LAVACLAW_REACHES);
    let i = ability_index(&s, id, "becomes");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let j = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.text.as_deref().is_some_and(|t| t.starts_with("{X}"))))
        .unwrap();
    let s = resolve_top(
        &activate_x(&s, P0, id, j, vec![], Payment::from_pool(), 3)
            .unwrap_or_else(|e| panic!("{e}")),
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(2)));
}

/// Raging Ravine: the counter from attacking stays across turns, and counts
/// whenever it's a creature again; activating twice gives two triggers.
#[test]
fn raging_ravine_keeps_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGING_RAVINE, MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ravine = bf(&s, P0, &RAGING_RAVINE);
    let i = ability_index(&s, ravine, "becomes");
    let s = resolve_top(&activate(&s, P0, ravine, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[ravine], P1);
    let s = resolve_top(&s);
    assert_eq!((s.power(ravine), s.toughness(ravine)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| {
        s.turn.number >= 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(is_creature_land(&s, ravine), (true, false));
    assert_eq!(
        s.object(ravine)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1,
        "the counter stays on the land"
    );
    // Animated again two turns later: 4/4 straight away.
    let mut s = s;
    for (l, m) in [
        (bf(&s, P0, &MOUNTAIN), ManaType::Red),
        (bf(&s, P0, &FOREST), ManaType::Green),
    ] {
        s = activate_for_mana(&s, P0, l, 0, Payment::default(), m).unwrap();
    }
    let others: Vec<ObjectId> = s
        .permanents()
        .filter(|o| {
            o.controller == P0
                && !o.tapped
                && (o.card.name == "Mountain" || o.card.name == "Forest")
        })
        .map(|o| o.id)
        .collect();
    for l in others {
        s = activate_for_mana(&s, P0, l, 0, Payment::default(), ManaType::Colorless).unwrap();
    }
    let i = ability_index(&s, ravine, "becomes");
    let s = resolve_top(&activate(&s, P0, ravine, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(ravine), s.toughness(ravine)), (Some(4), Some(4)));
}

/// Dread Statuary: {4}: a 4/2 Golem artifact creature until end of turn, still a land.
#[test]
fn dread_statuary_becomes_a_golem() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_STATUARY])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let id = bf(&s, P0, &DREAD_STATUARY);
    let i = ability_index(&s, id, "Golem");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Land));
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Artifact));
    assert!(c.has_subtype("Golem"));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(2)));
}

/// Eye of Ugin: colorless Eldrazi spells cost {2} less; {7}, {T}: tutor a colorless
/// creature card.
#[test]
fn eye_of_ugin_discounts_eldrazi_and_tutors() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_UGIN])
        .hand(P0, &[ANTICAUSAL_VESTIGE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    assert!(try_cast(&s, P0, &ANTICAUSAL_VESTIGE, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .hand(P0, &[ANTICAUSAL_VESTIGE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    assert!(try_cast(&s, P0, &ANTICAUSAL_VESTIGE, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_UGIN])
        .library(P0, &[GRIZZLY_BEARS, ORNITHOPTER, FOREST])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let eye = bf(&s, P0, &EYE_OF_UGIN);
    let thopter = find_in_library(&s, P0, &ORNITHOPTER).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, eye, "Search");
    let s = resolve_top(&activate(&s, P0, eye, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert!(candidates.contains(&thopter));
    assert!(!candidates.contains(&bears), "green");
    let s = choose(&s, P0, vec![thopter]);
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
}

/// Bojuka Bog: enters tapped; exile target player's graveyard.
#[test]
fn bojuka_bog_exiles_a_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[BOJUKA_BOG])
        .graveyard(P1, &[SHOCK, GRIZZLY_BEARS])
        .graveyard(P0, &[SHOCK])
        .build();
    let s = play_land(&s, P0, &BOJUKA_BOG);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(s.object(bf(&s, P0, &BOJUKA_BOG)).unwrap().tapped);
}

/// Halimar Depths: look at the top three and put them back in any order.
#[test]
fn halimar_depths_reorders_the_top_three() {
    let s = Scenario::new()
        .hand(P0, &[HALIMAR_DEPTHS])
        .library(P0, &[GRIZZLY_BEARS, SHOCK, HILL_GIANT, FOREST])
        .build();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = play_land(&s, P0, &HALIMAR_DEPTHS);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the ordering, got {:?}", s.pending);
    };
    assert_eq!(cards.len(), 3);
    let mut order = cards.clone();
    order.retain(|c| *c != giant);
    order.insert(0, giant);
    let s = choose(&s, P0, order);
    assert_eq!(s.player(P0).library[0], giant);
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Khalni Garden: enters tapped with a 0/1 Plant.
#[test]
fn khalni_garden_makes_a_plant() {
    let s = Scenario::new().hand(P0, &[KHALNI_GARDEN]).build();
    let s = play_land(&s, P0, &KHALNI_GARDEN);
    let s = resolve_top(&s);
    let plant = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Plant Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(plant), s.toughness(plant)), (Some(0), Some(1)));
    assert!(s.object(bf(&s, P0, &KHALNI_GARDEN)).unwrap().tapped);
}

/// Sejiri Steppe: your creature gains protection from a chosen color.
#[test]
fn sejiri_steppe_gives_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SEJIRI_STEPPE])
        .hand(P1, &[DOOM_BLADE])
        .mana(P1, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play_land(&s, P0, &SEJIRI_STEPPE);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 2);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &DOOM_BLADE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from black"
    );
}

/// Smoldering Spires: target creature can't block this turn.
#[test]
fn smoldering_spires_stops_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SMOLDERING_SPIRES])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play_land(&s, P0, &SMOLDERING_SPIRES);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant], P1);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: giant,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

/// Tectonic Edge: destroy a nonbasic land, only if an opponent controls four or
/// more lands.
#[test]
fn tectonic_edge_needs_an_opponent_with_four_lands() {
    let setup = |opp_lands: usize| {
        let mut theirs = vec![COMMAND_TOWER];
        theirs.extend(vec![FOREST; opp_lands - 1]);
        Scenario::new()
            .battlefield(P0, &[TECTONIC_EDGE, FOREST])
            .battlefield(P1, &theirs)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = setup(4);
    let edge = bf(&s, P0, &TECTONIC_EDGE);
    let tower = bf(&s, P1, &COMMAND_TOWER);
    let forest = bf(&s, P1, &FOREST);
    let i = ability_index(&s, edge, "Destroy target");
    assert!(
        activate(
            &s,
            P0,
            edge,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a basic land"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            edge,
            i,
            vec![Target::Object(tower)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &COMMAND_TOWER).is_some());
    assert!(s.find_in_graveyard(P0, &TECTONIC_EDGE).is_some());

    let s = setup(3);
    let edge = bf(&s, P0, &TECTONIC_EDGE);
    let tower = bf(&s, P1, &COMMAND_TOWER);
    let i = ability_index(&s, edge, "Destroy target");
    assert!(
        activate(
            &s,
            P0,
            edge,
            i,
            vec![Target::Object(tower)],
            Payment::from_pool()
        )
        .is_err(),
        "only three lands"
    );
}

/// Raging Ravine: activating it twice gives it two instances of the granted
/// trigger, so it gets two counters when it attacks.
#[test]
fn raging_ravine_activated_twice_gets_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGING_RAVINE])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let ravine = bf(&s, P0, &RAGING_RAVINE);
    let i = ability_index(&s, ravine, "becomes");
    let s = resolve_top(&activate(&s, P0, ravine, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, ravine, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[ravine], P1);
    let s = resolve_top(&s);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(
        s.object(ravine)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}
