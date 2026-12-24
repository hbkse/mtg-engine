//! Assassin's Creed (ACR) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// An Assassin with nothing else to it.
fn killer() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-killer"),
        "Killer",
        "{1}",
        &["Assassin"],
        2,
        2,
    )
}

fn named(s: &GameState, name: &str) -> ObjectId {
    s.find_on_battlefield_named(P0, name).unwrap()
}

fn libraries(s: Scenario) -> Scenario {
    s.unknown_library(P0, 10).unknown_library(P1, 10)
}

/// Battlefield Improvisation: the Equipment moves only if the creature is
/// attacking, and any number of them may.
#[test]
fn battlefield_improvisation_equips_an_attacking_creature() {
    let start = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BONESPLITTER, HOOKBLADE])
        .hand(P0, &[BATTLEFIELD_IMPROVISATION])
        .build();
    let bear = bf(&start, P0, &BEAR_CUB);
    let mut s = attack(&start, P0, &[bear], P1);
    s.players[0].mana_pool.add(ManaType::White, 2);
    let s = play(&s, P0, &BATTLEFIELD_IMPROVISATION, vec![obj(bear)]);
    assert_eq!(pt(&s, bear), (4, 4));
    let both = vec![bf(&s, P0, &BONESPLITTER), bf(&s, P0, &HOOKBLADE)];
    let none = choose(&s, P0, vec![]);
    assert_eq!(pt(&none, bear), (4, 4), "you may");
    let s = choose(&s, P0, both);
    assert_eq!(pt(&s, bear), (7, 4), "+2/+0 and +1/+0 more");
}

#[test]
fn battlefield_improvisation_only_pumps_a_creature_that_isnt_attacking() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB, BONESPLITTER])
        .hand(P0, &[BATTLEFIELD_IMPROVISATION])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &BATTLEFIELD_IMPROVISATION, vec![obj(bear)]);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bear), (4, 4));
}

/// Caduceus, Staff of Hermes: at 30 life the creature is a bigger one that
/// can't be dealt damage; below it, it has only lifelink.
#[test]
fn caduceus_protects_the_creature_at_thirty_life() {
    let at = |life| {
        let s = plenty(Scenario::new(), P0)
            .life(P0, life)
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &CADUCEUS_STAFF_OF_HERMES, P0, &BEAR_CUB)
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let bear = bf(&s, P0, &BEAR_CUB);
        assert!(s.has_keyword(bear, Keyword::Lifelink));
        let indestructible = s.has_keyword(bear, Keyword::Indestructible);
        let size = pt(&s, bear);
        let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(bear)]);
        let damage = s
            .object(bear)
            .filter(|o| o.is_on_battlefield())
            .map(|o| o.damage);
        (size, indestructible, damage)
    };
    assert_eq!(at(30), ((7, 7), true, Some(0)));
    assert_eq!(at(29), ((2, 2), false, None));
}

/// Ruling: damage dealt at the same time as the life that reaches 30 isn't
/// prevented, but the creature is indestructible before it could die.
#[test]
fn caduceus_reaching_thirty_with_the_same_damage() {
    let s = libraries(Scenario::new())
        .life(P0, 28)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .attached(P0, &CADUCEUS_STAFF_OF_HERMES, P0, &BEAR_CUB)
        .build();
    let (bear, dragon) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &SHIVAN_DRAGON));
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let s = block(&to_declare_blockers(&s), P1, dragon, bear);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 30);
    assert_eq!(s.object(bear).unwrap().damage, 5);
    assert_eq!(pt(&s, bear), (7, 7));
}

#[test]
fn detained_by_legionnaires_stops_attacks() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &DETAINED_BY_LEGIONNAIRES, P0, &BEAR_CUB)
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(try_declare_attack(&s, P0, &[bear], P1).is_err());
}

/// Distract the Guards for its freerunning cost, once an Assassin connected.
#[test]
fn distract_the_guards_freerunning() {
    let s = libraries(Scenario::new())
        .permanent(P0, killer())
        .hand(P0, &[DISTRACT_THE_GUARDS])
        .build();
    let freerunning = || Payment {
        alternative: Some(AlternativeCost::Freerunning),
        ..Payment::from_pool()
    };
    let two_mana = |s: &GameState| {
        let mut s = s.clone();
        s.players[0].mana_pool.add(ManaType::White, 2);
        s
    };
    let before = two_mana(&s);
    assert!(try_cast(&before, P0, &DISTRACT_THE_GUARDS, vec![], freerunning()).is_err());
    let s = hit_unblocked(&s, named(&s, "Killer"));
    let s = two_mana(&advance_until(&s, |s| s.turn.step == Step::PostcombatMain));
    let s = resolve_top(&cast(&s, P0, &DISTRACT_THE_GUARDS, vec![], freerunning()));
    let rogues: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Human Rogue Token" && o.controller == P0)
        .map(|o| s.characteristics(o.id).unwrap())
        .collect();
    assert_eq!(rogues.len(), 3);
    for r in rogues {
        assert_eq!(r.subtypes, ["Human", "Rogue"]);
        assert_eq!(r.colors, [Color::White]);
    }
}

/// Escarpment Fortress: "Whenever you attack with two or more creatures".
#[test]
fn escarpment_fortress_draws_for_two_attackers() {
    let s = libraries(Scenario::new())
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ESCARPMENT_FORTRESS, BEAR_CUB, ISAMARU_HOUND_OF_KONDA])
        .build();
    let (bear, dog) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &ISAMARU_HOUND_OF_KONDA));
    let fortress = bf(&s, P0, &ESCARPMENT_FORTRESS);
    assert_eq!(pt(&s, bear), (3, 2));
    assert_eq!(pt(&s, fortress), (3, 5), "other creatures");
    assert!(try_declare_attack(&s, P0, &[fortress], P1).is_err());
    assert!(attack(&s, P0, &[bear], P1).stack.is_empty());
    let s = resolve_top(&attack(&s, P0, &[bear, dog], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Fall of the First Civilization, chapter by chapter.
#[test]
fn fall_of_the_first_civilization_draws_and_exiles() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[FALL_OF_THE_FIRST_CIVILIZATION])
        .build();
    let s = play(&s, P0, &FALL_OF_THE_FIRST_CIVILIZATION, vec![]);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.pending.is_some()
            || !s.stack.is_empty()
    });
    let theirs = bf(&s, P1, &SOL_RING);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            assert!(
                apply(
                    &s,
                    GameAction::ChooseTargets {
                        player: P0,
                        targets: vec![obj(bf(&s, P0, &SOL_RING))],
                    },
                    &ApplyFlags::NONE
                )
                .is_err(),
                "an artifact an opponent controls"
            );
            choose_targets(&s, P0, vec![obj(theirs)])
        }
        _ => s,
    };
    let s = resolve_top(&s);
    exiled(&s, &SOL_RING);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

#[test]
fn fall_of_the_first_civilization_leaves_three_nonland_permanents_each() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[FALL_OF_THE_FIRST_CIVILIZATION, FOREST])
            .battlefield(
                P0,
                &[BEAR_CUB, SOL_RING, BONESPLITTER, ISAMARU_HOUND_OF_KONDA],
            )
            .battlefield(P1, &[AIR_ELEMENTAL, SHIVAN_DRAGON, ISLAND])
            .counters(P0, &FALL_OF_THE_FIRST_CIVILIZATION, CounterKind::lore(), 1),
        P0,
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let kept = [BEAR_CUB, SOL_RING, BONESPLITTER];
    let bear = bf(&s, P0, &BEAR_CUB);
    let forest = bf(&s, P0, &FOREST);
    let two = vec![bear, bf(&s, P0, &SOL_RING)];
    let answer = |objects| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(answer(two.clone()).is_err(), "three of them");
    assert!(answer([two, vec![forest]].concat()).is_err(), "nonland");
    let s = choose(&s, P0, kept.iter().map(|c| bf(&s, P0, c)).collect());
    for c in kept {
        bf(&s, P0, &c);
    }
    bf(&s, P0, &FOREST);
    assert!(s.find_on_battlefield(P0, &ISAMARU_HOUND_OF_KONDA).is_none());
    assert!(
        s.find_on_battlefield(P0, &FALL_OF_THE_FIRST_CIVILIZATION)
            .is_none()
    );
    // P1 has only two: both stay, with the land.
    for c in [AIR_ELEMENTAL, SHIVAN_DRAGON, ISLAND] {
        bf(&s, P1, &c);
    }
}

#[test]
fn haystack_hides_your_creature() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[HAYSTACK, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let theirs = bf(&s, P1, &AIR_ELEMENTAL);
    assert!(use_ability(&s, P0, &HAYSTACK, "phases out", vec![obj(theirs)]).is_err());
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&use_ability(&s, P0, &HAYSTACK, "phases out", vec![obj(bear)]).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(bf(&s, P0, &BEAR_CUB), bear, "back before your untap step");
}

#[test]
fn hookblade_gives_flying_on_your_turn_only() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HOOKBLADE])
        .build();
    let s = play(&s, P0, &HOOKBLADE, vec![]);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![obj(bear)]),
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (3, 2));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bear, Keyword::Flying));
    assert_eq!(pt(&s, bear), (3, 2));
}

/// Layla Hassan: when she enters, and once whenever Assassins connect.
#[test]
fn layla_hassan_returns_historic_cards() {
    let s = plenty(libraries(Scenario::new()), P0)
        .permanent(P0, killer())
        .permanent(P0, killer())
        .hand(P0, &[LAYLA_HASSAN])
        .graveyard(P0, &[SOL_RING, BEAR_CUB, ISAMARU_HOUND_OF_KONDA])
        .build();
    let s = play(&s, P0, &LAYLA_HASSAN, vec![]);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not historic"
    );
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(ring)]));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    let killers: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Killer")
        .map(|o| o.id)
        .collect();
    let s = attack(&to_declare_attackers(&s), P0, &killers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            let dog = s.find_in_graveyard(P0, &ISAMARU_HOUND_OF_KONDA).unwrap();
            choose_targets(&s, P0, vec![obj(dog)])
        }
        _ => s,
    };
    assert_eq!(s.stack.len(), 1, "one trigger for both");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISAMARU_HOUND_OF_KONDA).is_some());
}

/// Senu returns from exile attacking once a legendary creature you control
/// attacks unblocked.
#[test]
fn senu_returns_attacking() {
    let s = libraries(Scenario::new())
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .exile(P0, &[SENU_KEEN_EYED_PROTECTOR])
        .build();
    let (dog, bear) = (bf(&s, P0, &ISAMARU_HOUND_OF_KONDA), bf(&s, P0, &BEAR_CUB));
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let unblocked = |attackers: &[ObjectId]| {
        let s = to_declare_blockers(&attack(&s, P0, attackers, P1));
        try_declare_blocks(&s, P1, &[]).unwrap()
    };
    assert!(unblocked(&[bear]).stack.is_empty(), "not legendary");
    let blocked = to_declare_blockers(&attack(&s, P0, &[dog], P1));
    assert!(block(&blocked, P1, air, dog).stack.is_empty());
    let s = unblocked(&[dog]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let senu = bf(&s, P0, &SENU_KEEN_EYED_PROTECTOR);
    assert!(!s.object(senu).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16, "2 from each");
}

#[test]
fn senu_exiles_herself_for_life_and_scry() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[SENU_KEEN_EYED_PROTECTOR])
        .build();
    let s = use_ability(&s, P0, &SENU_KEEN_EYED_PROTECTOR, "scry 2", vec![]).unwrap();
    exiled(&s, &SENU_KEEN_EYED_PROTECTOR);
    let s = keep_all(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn settlement_blacksmith_needs_an_equipment() {
    let drawn = |board: &[OracleId]| {
        let s = plenty(libraries(Scenario::new()), P0)
            .battlefield(P0, board)
            .hand(P0, &[SETTLEMENT_BLACKSMITH])
            .build();
        resolve_stack(&play(&s, P0, &SETTLEMENT_BLACKSMITH, vec![]))
            .player(P0)
            .hand
            .len()
    };
    assert_eq!(drawn(&[BONESPLITTER]), 1);
    assert_eq!(drawn(&[SOL_RING]), 0);
}

/// Tax Collector's Tax, from your turn until your next one.
#[test]
fn tax_collector_taxes_until_your_next_turn() {
    let s = plenty(libraries(Scenario::new()), P0)
        .hand(P0, &[TAX_COLLECTOR, OPT])
        .hand(P1, &[OPT])
        .build();
    let s = resolve_top(&option(&play(&s, P0, &TAX_COLLECTOR, vec![]), P0, 0));
    let casts = |s: &GameState, p: PlayerId, blue: u32| {
        let mut s = s.clone();
        s.players[p.0 as usize].mana_pool = Default::default();
        s.players[p.0 as usize].mana_pool.add(ManaType::Blue, blue);
        try_cast(&s, p, &OPT, vec![], Payment::from_pool()).is_ok()
    };
    assert!(casts(&s, P0, 1), "your own spells don't cost more");
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(!casts(&theirs, P1, 1));
    assert!(casts(&theirs, P1, 2));
    let yours = advance_until(&theirs, |s| s.turn.number == 3 && s.priority == Some(P1));
    assert!(casts(&yours, P1, 1), "your next turn began");
}

#[test]
fn tax_collector_detains() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[TAX_COLLECTOR])
        .build();
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = option(&play(&s, P0, &TAX_COLLECTOR, vec![]), P0, 1);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![obj(air)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && (matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
                || s.turn.step == Step::EndOfCombat)
    });
    assert!(try_declare_attack(&s, P1, &[air], P0).is_err());
}

/// Templar Knight: five attacking untapped Templar Knights, tapped for it.
#[test]
fn templar_knight_five_attackers_find_a_legendary_artifact() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEMPLAR_KNIGHT; 6])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[SOL_RING, URZAS_SYLEX, FOREST])
        .build();
    let knights = s.find_all_on_battlefield(P0, &TEMPLAR_KNIGHT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let attackers = [&knights[..5], &[bear]].concat();
    let mut s = attack(&s, P0, &attackers, P1);
    s.players[0].mana_pool.add(ManaType::White, 1);
    let i = ability_index(&s, knights[5], "Tap five");
    let try_with = |tap: &[ObjectId]| activate(&s, P0, knights[5], i, vec![], tapping(tap));
    assert!(try_with(&knights[..4]).is_err(), "five of them");
    assert!(try_with(&knights[1..6]).is_err(), "all attacking");
    assert!(
        try_with(&[&knights[..4], &[bear]].concat()).is_err(),
        "all Templar Knights"
    );
    let s = resolve_top(&try_with(&knights[..5]).unwrap());
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let sylex = find_in_library(&s, P0, &URZAS_SYLEX).unwrap();
    let find = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(find(ring).is_err(), "not legendary");
    let s = find(sylex).unwrap();
    bf(&s, P0, &URZAS_SYLEX);
}

#[test]
fn what_must_be_done_destroys_artifacts_and_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SOL_RING, FOREST])
        .battlefield(P1, &[BEAR_CUB, FALL_OF_THE_FIRST_CIVILIZATION])
        .hand(P0, &[WHAT_MUST_BE_DONE])
        .build();
    let s = cast_mode(
        &s,
        P0,
        &WHAT_MUST_BE_DONE,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    bf(&s, P0, &FOREST);
    bf(&s, P1, &FALL_OF_THE_FIRST_CIVILIZATION);
}

/// What Must Be Done: the counters are for a creature only.
#[test]
fn what_must_be_done_returns_a_historic_permanent() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[SOL_RING, ISAMARU_HOUND_OF_KONDA, BEAR_CUB])
        .hand(P0, &[WHAT_MUST_BE_DONE])
        .build();
    let returned = |card: &OracleId| {
        let target = obj(s.find_in_graveyard(P0, card).unwrap());
        let spell = s.find_in_hand(P0, &WHAT_MUST_BE_DONE).unwrap();
        let s = apply(
            &s,
            GameAction::cast(P0, spell)
                .targets(vec![target])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE,
        )
        .ok()?;
        let s = resolve_top(&s);
        Some(plus(&s, bf(&s, P0, card)))
    };
    assert_eq!(returned(&ISAMARU_HOUND_OF_KONDA), Some(2));
    assert_eq!(returned(&SOL_RING), Some(0));
    assert_eq!(returned(&BEAR_CUB), None, "not historic");
}
