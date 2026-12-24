//! Behaviour tests for the multicolored Conflux (CON) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map(|o| o.counter(&CounterKind::PlusOnePlusOne))
        .unwrap_or(0)
}

/// Apocalypse Hydra: X +1/+1 counters, or 2X when X is 5 or more; {1}{R},
/// remove a counter: 1 damage to any target.
#[test]
fn apocalypse_hydra_enters_with_counters() {
    for (x, counters) in [(0, 0), (4, 4), (5, 10)] {
        let s = Scenario::new()
            .hand(P0, &[APOCALYPSE_HYDRA])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, x)
            .build();
        let t = resolve_top(&cast_x(
            &s,
            P0,
            &APOCALYPSE_HYDRA,
            vec![],
            x,
            Payment::from_pool(),
        ));
        if x == 0 {
            // A 0/0 dies at once.
            let t = act(&t, GameAction::pass(P0));
            assert!(t.find_on_battlefield(P0, &APOCALYPSE_HYDRA).is_none());
            continue;
        }
        let h = bf(&t, P0, &APOCALYPSE_HYDRA);
        assert_eq!(counters_on(&t, h), counters, "X = {x}");
        assert_eq!(t.power(h), Some(counters as i32));
    }
    let s = Scenario::new()
        .battlefield(P0, &[APOCALYPSE_HYDRA])
        .counters(P0, &APOCALYPSE_HYDRA, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let h = bf(&s, P0, &APOCALYPSE_HYDRA);
    let i = ability_index(&s, h, "1 damage");
    let t = resolve_top(
        &activate(&s, P0, h, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(t.player(P1).life, 19);
    assert_eq!(counters_on(&t, h), 2);
}

/// Blood Tyrant: at your upkeep each player loses 1 life and it gets a
/// counter for each life lost (two).
#[test]
fn blood_tyrant_drains_everyone_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_TYRANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let t = bf(&s, P0, &BLOOD_TYRANT);
    assert!(s.has_keyword(t, Keyword::Flying) && s.has_keyword(t, Keyword::Trample));
    let turn = s.turn.number;
    let u = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let u = settle(&u);
    assert_eq!((u.player(P0).life, u.player(P1).life), (19, 19));
    assert_eq!(counters_on(&u, t), 2);
    assert_eq!(u.power(t), Some(7));
}

/// Charnelhoard Wurm: trample; whenever it damages an opponent you may
/// return a card from your graveyard to your hand.
#[test]
fn charnelhoard_wurm_returns_a_card() {
    let setup = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CHARNELHOARD_WURM])
            .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    for accept in [true, false] {
        let s = setup();
        let w = bf(&s, P0, &CHARNELHOARD_WURM);
        assert!(s.has_keyword(w, Keyword::Trample));
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        let t = attack(&s, P0, &[w], P1);
        let t = advance_until(&t, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        let t = choose_targets(&t, P0, vec![Target::Object(forest)]);
        let t = settle(&t);
        let t = settle(&option(&t, P0, usize::from(accept)));
        assert_eq!(t.find_in_hand(P0, &FOREST).is_some(), accept);
        assert_eq!(t.player(P1).life, 14);
    }
}

/// Charnelhoard Wurm (ruling; 603.3d): dealt lethal damage as it deals
/// damage to the opponent, it's in the graveyard by the time its trigger is
/// put on the stack, so it can be the target.
#[test]
fn charnelhoard_wurm_can_return_itself() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHARNELHOARD_WURM])
        .battlefield(P1, &[TYPHOID_RATS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let w = bf(&s, P0, &CHARNELHOARD_WURM);
    let rats = bf(&s, P1, &TYPHOID_RATS);
    let s = attack(&s, P0, &[w], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: rats,
                attacker: w,
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 15, "5 trampled over");
    let wurm = s
        .find_in_graveyard(P0, &CHARNELHOARD_WURM)
        .expect("died to deathtouch at the same time");
    let s = choose_targets(&s, P0, vec![Target::Object(wurm)]);
    let s = settle(&option(&settle(&s), P0, 1));
    assert!(s.find_in_hand(P0, &CHARNELHOARD_WURM).is_some());
}

/// Child of Alara: trample; when it dies destroy all nonland permanents
/// (lands stay).
#[test]
fn child_of_alara_wipes_the_board_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CHILD_OF_ALARA, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT, ISLAND])
        .hand(P0, &[BLAZE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let child = bf(&s, P0, &CHILD_OF_ALARA);
    assert!(s.has_keyword(child, Keyword::Trample));
    let t = settle(&cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Object(child)],
        6,
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &CHILD_OF_ALARA).is_none());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
    assert!(t.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Conflux: search for a white, a blue, a black, a red and a green card (you
/// needn't find all five); each card matches one colour.
#[test]
fn conflux_finds_one_card_of_each_color() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[CONFLUX])
            .library(
                P0,
                &[
                    SAVANNAH_LIONS,
                    CLOUDHEATH_DRAKE,
                    ROTTING_RATS,
                    HILL_GIANT,
                    GRIZZLY_BEARS,
                    FOREST,
                ],
            )
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let t = resolve_top(&cast(&s, P0, &CONFLUX, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    // The Forest (colourless) isn't offered.
    assert_eq!(candidates.len(), 5);
    let u = choose(&t, P0, candidates.clone());
    assert_eq!(u.player(P0).hand.len(), 5);
    // Two cards of the same colour can't both be found for different colours.
    let two: Vec<ObjectId> = candidates.iter().copied().take(2).collect();
    let v = choose(&t, P0, two);
    assert_eq!(v.player(P0).hand.len(), 2);
    // Finding none is allowed.
    let w = choose(&t, P0, vec![]);
    assert!(w.player(P0).hand.is_empty());
}

/// Countersquall: counter a noncreature spell, its controller loses 2 life;
/// a creature spell isn't a legal target.
#[test]
fn countersquall_counters_noncreature_spells() {
    let setup = |card: OracleId, targets: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[COUNTERSQUALL])
            .hand(P1, std::slice::from_ref(&card))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P1, ManaType::Red, 4)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = cast(
            &s,
            P1,
            &card,
            if targets {
                vec![Target::Object(bears)]
            } else {
                vec![]
            },
            Payment::from_pool(),
        );
        act(&s, GameAction::pass(P1))
    };
    let s = setup(LIGHTNING_BOLT, true);
    let bolt = spell_at(&s, 0);
    let t = resolve_stack(&cast(
        &s,
        P0,
        &COUNTERSQUALL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 18);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = setup(HILL_GIANT, false);
    let giant = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &COUNTERSQUALL,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Elder Mastery: +3/+3 and flying; whenever the enchanted creature deals
/// damage to a player that player discards two cards.
#[test]
fn elder_mastery_makes_the_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ELDER_MASTERY])
        .hand(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &ELDER_MASTERY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(5), Some(5)));
    assert!(t.has_keyword(bears, Keyword::Flying));
    let t = attack(&to_declare_attackers(&t), P0, &[bears], P1);
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. })) || !s.stack.is_empty()
    });
    let t = settle(&t);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::Discard { count, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected a discard, got {:?}", t.pending);
    };
    assert_eq!((player, count), (P1, 2));
    let picks: Vec<ObjectId> = t.player(P1).hand.iter().copied().take(2).collect();
    let t = choose(&t, P1, picks);
    assert_eq!(t.player(P1).hand.len(), 1);
    assert_eq!(t.player(P1).life, 15);
}

/// Esper Cormorants and Fusion Elemental: statlines.
#[test]
fn cormorants_and_fusion_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[ESPER_CORMORANTS, FUSION_ELEMENTAL])
        .build();
    let c = bf(&s, P0, &ESPER_CORMORANTS);
    let f = bf(&s, P0, &FUSION_ELEMENTAL);
    assert!(s.has_keyword(c, Keyword::Flying));
    assert_eq!((s.power(c), s.toughness(c)), (Some(3), Some(3)));
    assert!(
        s.characteristics(c)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert_eq!((s.power(f), s.toughness(f)), (Some(8), Some(8)));
}

/// Exploding Borders: fetch a basic land tapped, then X damage to a player
/// or planeswalker, X the basic land types after the fetch.
#[test]
fn exploding_borders_counts_after_the_fetch() {
    let setup = |library: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[FOREST])
            .hand(P0, &[EXPLODING_BORDERS])
            .library(P0, library)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = setup(&[GRIZZLY_BEARS, ISLAND]);
    let t = resolve_top(&cast(
        &s,
        P0,
        &EXPLODING_BORDERS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    let t = choose(&t, P0, candidates);
    let island = bf(&t, P0, &ISLAND);
    assert!(t.object(island).unwrap().tapped);
    // Forest + the fetched Island: two types.
    assert_eq!(t.player(P1).life, 18);
    // No basic land to find: damage for the one type already there.
    let s = setup(&[GRIZZLY_BEARS]);
    let t = resolve_top(&cast(
        &s,
        P0,
        &EXPLODING_BORDERS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let t = if t.pending.is_some() {
        choose(&t, P0, vec![])
    } else {
        t
    };
    assert_eq!(t.player(P1).life, 19);
}

/// Giltspire Avenger: exalted, and {T}: destroy a creature that dealt damage
/// to you this turn (not one that didn't).
#[test]
fn giltspire_avenger_destroys_the_creature_that_hit_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GILTSPIRE_AVENGER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let g = bf(&s, P0, &GILTSPIRE_AVENGER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, g, "Destroy target creature");
    let t = attack(&s, P1, &[bears], P0);
    let t = advance_until(&t, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(t.player(P0).life, 18);
    let t = act(&t, GameAction::pass(P1));
    // The Giant didn't damage anyone.
    assert!(
        activate(
            &t,
            P0,
            g,
            i,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err()
    );
    let u = settle(
        &activate(
            &t,
            P0,
            g,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(u.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(u.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Goblin Outlander: protection from white (a white spell can't target it).
#[test]
fn goblin_outlander_has_protection_from_white() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_OUTLANDER, GRIZZLY_BEARS])
        .hand(P1, &[PATH_TO_EXILE])
        .mana(P1, ManaType::White, 1)
        .active_player(P1)
        .build();
    let g = bf(&s, P0, &GOBLIN_OUTLANDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P1,
            &PATH_TO_EXILE,
            vec![Target::Object(g)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &PATH_TO_EXILE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Gwafa Hazid, Profiteer: {W}{U},{T}: a bribery counter on a creature you
/// don't control and its controller draws; bribed creatures can't attack or
/// block (only while Gwafa is on the battlefield).
#[test]
fn gwafa_hazid_bribes_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GWAFA_HAZID_PROFITEER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 10)
        .build();
    let gwafa = bf(&s, P0, &GWAFA_HAZID_PROFITEER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, gwafa, "bribery");
    // Only creatures you don't control.
    assert!(
        activate(
            &s,
            P0,
            gwafa,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(
        &activate(
            &s,
            P0,
            gwafa,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let bribery = CounterKind::Named("bribery".into());
    assert_eq!(t.object(giant).unwrap().counter(&bribery), 1);
    assert_eq!(t.player(P1).hand.len(), 1);
    // It can't block.
    let blocking = advance_until(&attack(&to_declare_attackers(&t), P0, &[bears], P1), |s| {
        s.turn.step == Step::DeclareBlockers
    });
    assert!(try_declare_blocks(&blocking, P1, &[(giant, bears)]).is_err());
}

/// Gwafa Hazid: a bribed creature can't attack.
#[test]
fn gwafa_hazid_stops_bribed_creatures_attacking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GWAFA_HAZID_PROFITEER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P1, &HILL_GIANT, CounterKind::Named("bribery".into()), 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
    // Without Gwafa the counter does nothing.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::Named("bribery".into()), 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
}

/// Hellkite Hatchling: devour 1; flying and trample only if it devoured a
/// creature.
#[test]
fn hellkite_hatchling_flies_if_it_devoured() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[HELLKITE_HATCHLING])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &HELLKITE_HATCHLING,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let t = settle(&choose(&s, P0, candidates));
    let h = bf(&t, P0, &HELLKITE_HATCHLING);
    assert_eq!((t.power(h), t.toughness(h)), (Some(3), Some(3)));
    assert!(t.has_keyword(h, Keyword::Flying) && t.has_keyword(h, Keyword::Trample));
    // Not devouring: a plain 2/2.
    let u = settle(&choose(&s, P0, vec![]));
    let h = bf(&u, P0, &HELLKITE_HATCHLING);
    assert_eq!((u.power(h), u.toughness(h)), (Some(2), Some(2)));
    assert!(!u.has_keyword(h, Keyword::Flying));
    assert!(!u.has_keyword(h, Keyword::Trample));
}

/// Jhessian Balmgiver: {T}: prevent the next 1 damage to any target this
/// turn; {T}: target creature can't be blocked this turn.
#[test]
fn jhessian_balmgiver_prevents_and_evades() {
    let s = Scenario::new()
        .battlefield(P0, &[JHESSIAN_BALMGIVER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = bf(&s, P0, &JHESSIAN_BALMGIVER);
    let prevent = ability_index(&s, b, "Prevent");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            b,
            prevent,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    let t = resolve_top(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 18);
    // Unblockable.
    let s = Scenario::new()
        .battlefield(P0, &[JHESSIAN_BALMGIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let b = bf(&s, P0, &JHESSIAN_BALMGIVER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, b, "can't be blocked");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let t = advance_until(&attack(&to_declare_attackers(&t), P0, &[bears], P1), |s| {
        s.turn.step == Step::DeclareBlockers
    });
    assert!(try_declare_blocks(&t, P1, &[(giant, bears)]).is_err());
}

/// Knight of the Reliquary: +1/+1 per land card in your graveyard; {T},
/// sacrifice a Forest or Plains: fetch a land onto the battlefield.
#[test]
fn knight_of_the_reliquary_grows_and_fetches() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_RELIQUARY, FOREST, ISLAND])
        .graveyard(P0, &[FOREST, SWAMP, GRIZZLY_BEARS])
        .graveyard(P1, &[MOUNTAIN])
        .library(P0, &[GRIZZLY_BEARS, MOUNTAIN])
        .build();
    let k = bf(&s, P0, &KNIGHT_OF_THE_RELIQUARY);
    assert_eq!((s.power(k), s.toughness(k)), (Some(4), Some(4)));
    let forest = bf(&s, P0, &FOREST);
    let island = bf(&s, P0, &ISLAND);
    let i = ability_index(&s, k, "Search your library");
    let pay = |land| Payment {
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, k, i, vec![], pay(island)).is_err());
    let t = resolve_top(&activate(&s, P0, k, i, vec![], pay(forest)).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    assert_eq!(candidates.len(), 1);
    let t = choose(&t, P0, candidates);
    let mountain = bf(&t, P0, &MOUNTAIN);
    assert!(!t.object(mountain).unwrap().tapped);
    // The sacrificed Forest is a land card in the graveyard now: 3 lands.
    assert_eq!((t.power(k), t.toughness(k)), (Some(5), Some(5)));
}

/// Knotvine Mystic: {1},{T}: add {R}{G}{W}.
#[test]
fn knotvine_mystic_makes_three_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[KNOTVINE_MYSTIC])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let m = bf(&s, P0, &KNOTVINE_MYSTIC);
    let i = s
        .abilities_of(m)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let t = activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(t.player(P0).mana_pool.total(), 3);
    assert!(t.object(m).unwrap().tapped);
    // Without the {1} it can't be activated.
    let s = Scenario::new().battlefield(P0, &[KNOTVINE_MYSTIC]).build();
    assert!(activate(&s, P0, m, i, vec![], Payment::from_pool()).is_err());
}

/// Maelstrom Archangel: flying; whenever it deals combat damage to a player
/// you may cast a spell from your hand free (declining is allowed).
#[test]
fn maelstrom_archangel_casts_a_free_spell() {
    let setup = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MAELSTROM_ARCHANGEL])
            .hand(P0, &[GRIZZLY_BEARS, FOREST])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = setup();
    let a = bf(&s, P0, &MAELSTROM_ARCHANGEL);
    assert!(s.has_keyword(a, Keyword::Flying));
    let t = advance_until(&attack(&s, P0, &[a], P1), |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, lands, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the cast choice, got {:?}", t.pending);
    };
    // Spells only: the Forest can't be cast (and no land play here).
    assert_eq!(cards.len(), 1);
    assert!(lands.is_empty());
    let bears = cards[0];
    let u = cast_from(&t, P0, bears, vec![], free()).unwrap();
    let u = settle(&u);
    assert!(u.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(u.player(P1).life, 15);
    // Declined.
    let s = setup();
    let a = bf(&s, P0, &MAELSTROM_ARCHANGEL);
    let t = advance_until(&attack(&s, P0, &[a], P1), |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    let u = settle(&option(&t, P0, 0));
    assert!(u.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(u.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Magister Sphinx to Zombie Outlander -----

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Magister Sphinx: flying; the target player's life total becomes 10 (gaining
/// or losing the difference).
#[test]
fn magister_sphinx_sets_a_life_total_to_ten() {
    for (target, life, expected) in [(P1, 20, 10), (P0, 4, 10)] {
        let s = Scenario::new()
            .life(target, life)
            .hand(P0, &[MAGISTER_SPHINX])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MAGISTER_SPHINX,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(target)]);
        let s = resolve_top(&s);
        assert_eq!(s.player(target).life, expected);
        let sphinx = on_battlefield(&s, P0, &MAGISTER_SPHINX);
        assert!(s.has_keyword(sphinx, Keyword::Flying));
    }
}

/// Malfegor: discard your hand, then each opponent sacrifices a creature for
/// each card discarded.
#[test]
fn malfegor_makes_opponents_sacrifice_for_each_card_discarded() {
    let s = Scenario::new()
        .hand(P0, &[MALFEGOR, SHOCK, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &MALFEGOR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Sacrifice { .. },
            ..
        }) => choose(&s, player, vec![bears, giant]),
        other => panic!("expected the sacrifice choice, got {other:?}"),
    };
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());

    // An empty hand: nothing is sacrificed.
    let s = Scenario::new()
        .hand(P0, &[MALFEGOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &MALFEGOR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Meglonoth: vigilance, trample; when it blocks a creature it deals damage
/// equal to its power to that creature's controller.
#[test]
fn meglonoth_hurts_the_attackers_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MEGLONOTH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let meglonoth = on_battlefield(&s, P0, &MEGLONOTH);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(meglonoth, Keyword::Vigilance));
    assert!(s.has_keyword(meglonoth, Keyword::Trample));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: meglonoth,
                attacker: bears,
            }],
        )
        .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).life,
        14,
        "6 damage to the attacker's controller"
    );
}

/// The Outlanders: protection from a colour (a creature of that colour can't
/// block them; others can).
#[test]
fn the_outlanders_have_protection_from_a_colour() {
    for (outlander, bad_blocker, good_blocker) in [
        (NACATL_OUTLANDER, PRODIGAL_SORCERER, GRIZZLY_BEARS),
        (VALERON_OUTLANDER, VAMPIRE_NIGHTHAWK, GRIZZLY_BEARS),
        (VEDALKEN_OUTLANDER, HILL_GIANT, GRIZZLY_BEARS),
        (ZOMBIE_OUTLANDER, GRIZZLY_BEARS, HILL_GIANT),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&outlander))
            .battlefield(P1, &[bad_blocker.clone(), good_blocker.clone()])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let attacker = on_battlefield(&s, P0, &outlander);
        let bad = on_battlefield(&s, P1, &bad_blocker);
        let good = on_battlefield(&s, P1, &good_blocker);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[attacker], P1);
        let s = to_declare_blockers(&s);
        let block = |blocker| {
            apply(
                &s,
                GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }])
                    .build(),
                &ApplyFlags::NONE,
            )
        };
        assert!(
            block(bad).is_err(),
            "{outlander}: can't be blocked by that colour"
        );
        assert!(block(good).is_ok());
    }
    // Targeting: a black spell can't target Valeron Outlander.
    let s = Scenario::new()
        .battlefield(P0, &[VALERON_OUTLANDER])
        .hand(P1, &[DOOM_BLADE])
        .mana(P1, ManaType::Black, 2)
        .build();
    let id = on_battlefield(&s, P0, &VALERON_OUTLANDER);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &DOOM_BLADE,
            vec![Target::Object(id)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rhox Bodyguard: exalted and 3 life when it enters.
#[test]
fn rhox_bodyguard_gains_life_and_has_exalted() {
    let s = Scenario::new()
        .hand(P0, &[RHOX_BODYGUARD])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &RHOX_BODYGUARD, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .battlefield(P0, &[RHOX_BODYGUARD, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Scarland Thrinax: sacrifice a creature (any, itself too) for a +1/+1 counter.
#[test]
fn scarland_thrinax_eats_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SCARLAND_THRINAX, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let thrinax = on_battlefield(&s, P0, &SCARLAND_THRINAX);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, thrinax, "Sacrifice a creature");
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, thrinax, i, vec![], pay(giant)).is_err(),
        "yours"
    );
    let s = resolve_top(&activate(&s, P0, thrinax, i, vec![], pay(bears)).unwrap());
    assert_eq!((s.power(thrinax), s.toughness(thrinax)), (Some(3), Some(3)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Shambling Remains: can't block; unearth {B}{R}.
#[test]
fn shambling_remains_cant_block_and_unearths() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHAMBLING_REMAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let remains = on_battlefield(&s, P0, &SHAMBLING_REMAINS);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: remains,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());

    let s = Scenario::new()
        .graveyard(P0, &[SHAMBLING_REMAINS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_graveyard(P0, &SHAMBLING_REMAINS).unwrap();
    let i = ability_index(&s, card, "nearth");
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, card, i)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &SHAMBLING_REMAINS).is_some());
}

/// Skyward Eye Prophets: vigilance; {T}: reveal the top card, a land goes onto
/// the battlefield, anything else into your hand.
#[test]
fn skyward_eye_prophets_put_lands_in_play_and_spells_in_hand() {
    for (top, land) in [(FOREST, true), (SERRA_ANGEL, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SKYWARD_EYE_PROPHETS])
            .library(P0, &[top.clone(), SWAMP])
            .build();
        let prophets = on_battlefield(&s, P0, &SKYWARD_EYE_PROPHETS);
        assert!(s.has_keyword(prophets, Keyword::Vigilance));
        let i = ability_index(&s, prophets, "Reveal");
        let s = resolve_top(&activate(&s, P0, prophets, i, vec![], Payment::default()).unwrap());
        assert_eq!(s.find_on_battlefield(P0, &top).is_some(), land);
        assert_eq!(s.find_in_hand(P0, &top).is_some(), !land);
    }
}

/// Sludge Strider: when another artifact you control enters or leaves, you may
/// pay {1}: target player loses 1 life and you gain 1.
#[test]
fn sludge_strider_drains_when_artifacts_come_and_go() {
    let s = Scenario::new()
        .battlefield(P0, &[SLUDGE_STRIDER])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));

    // Declined.
    let s = Scenario::new()
        .battlefield(P0, &[SLUDGE_STRIDER])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));

    // Leaving: Sol Ring is destroyed.
    let s = Scenario::new()
        .battlefield(P0, &[SLUDGE_STRIDER, SOL_RING])
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = on_battlefield(&s, P0, &SOL_RING);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = match s.pending.clone() {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    // The Strider itself entering doesn't trigger it.
    let s = Scenario::new()
        .hand(P0, &[SLUDGE_STRIDER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SLUDGE_STRIDER, vec![], Payment::from_pool()));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Sphinx Summoner: flying; search for an artifact creature card (it must be
/// both), optionally.
#[test]
fn sphinx_summoner_fetches_an_artifact_creature() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SPHINX_SUMMONER])
            .library(P0, &[GRIZZLY_BEARS, SOL_RING, ORNITHOPTER, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let thopter = find_in_library(&s, P0, &ORNITHOPTER).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPHINX_SUMMONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![thopter]);
    assert!(!candidates.contains(&bears) && !candidates.contains(&ring));
    let s = choose(&s, P0, vec![thopter]);
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());

    let s = setup();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPHINX_SUMMONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_none());
}

/// Suicidal Charge: sacrifice it; the opponents' creatures get -1/-1 and must
/// attack this turn (creatures arriving later don't).
#[test]
fn suicidal_charge_forces_the_opponents_creatures_to_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SUICIDAL_CHARGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let charge = on_battlefield(&s, P0, &SUICIDAL_CHARGE);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, charge, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, charge, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
    assert_eq!(
        (s.power(bears), s.toughness(bears)),
        (Some(2), Some(2)),
        "yours"
    );
    let s = to_declare_attackers(&s);
    let none = apply(
        &s,
        GameAction::declare_attackers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "the Hill Giant must attack");
}

/// Suicidal Charge (its ruling): a creature that arrives after it resolved
/// doesn't have to attack.
#[test]
fn suicidal_charge_leaves_later_creatures_alone() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SUICIDAL_CHARGE])
        .hand(P1, &[RAGING_GOBLIN])
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let charge = on_battlefield(&s, P0, &SUICIDAL_CHARGE);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, charge, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, charge, i, vec![], Payment::default()).unwrap());
    let s = resolve_top(&cast(&s, P1, &RAGING_GOBLIN, vec![], Payment::from_pool()));
    let s = to_declare_attackers(&s);
    let none = GameAction::declare_attackers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_ok());
}

/// Vagrant Plowbeasts: {1}: regenerate target creature with power 5 or greater.
#[test]
fn vagrant_plowbeasts_regenerate_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VAGRANT_PLOWBEASTS, GRIZZLY_BEARS])
        .hand(P1, &[DOOM_BLADE])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Black, 2)
        .build();
    let beasts = on_battlefield(&s, P0, &VAGRANT_PLOWBEASTS);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, beasts, "Regenerate");
    assert!(
        activate(
            &s,
            P0,
            beasts,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "power 2"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            beasts,
            i,
            vec![Target::Object(beasts)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(beasts)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &VAGRANT_PLOWBEASTS).is_some(),
        "regenerated"
    );
}

/// Vectis Agents: {U}{B}: -2/-0 and unblockable this turn.
#[test]
fn vectis_agents_slip_past_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[VECTIS_AGENTS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let agents = on_battlefield(&s, P0, &VECTIS_AGENTS);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, agents, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, agents, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(agents), s.toughness(agents)), (Some(2), Some(3)));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[agents], P1);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: agents,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}
