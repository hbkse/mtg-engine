//! Behaviour tests for the black Worldwake (WWK) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Abyssal Persecutor: "You can't win the game and your opponents can't
/// lose the game" (rules 104.2b, 104.3e). Ruling: an opponent's life can
/// reach 0 and they keep playing; once Persecutor leaves, they lose as a
/// state-based action.
#[test]
fn abyssal_persecutor_keeps_an_opponent_at_zero_life_in_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &[ABYSSAL_PERSECUTOR])
        .hand(P0, &[LIGHTNING_BOLT, MURDER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .life(P1, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 0);
    assert!(!s.is_finished());
    let persecutor = s.find_on_battlefield(P0, &ABYSSAL_PERSECUTOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(persecutor)],
        Payment::from_pool(),
    ));
    assert!(s.is_finished());
}

/// Bloodhusk Ritualist: kicked twice, the opponent discards two cards.
#[test]
fn bloodhusk_ritualist_discards_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[BLOODHUSK_RITUALIST])
        .hand(P1, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Black, 5)
        .build();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Kicker { times: 2 }];
    let s = resolve_top(&cast(&s, P0, &BLOODHUSK_RITUALIST, vec![], p));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = if s.pending.is_some() {
        let hand = s.player(P1).hand.clone();
        choose(&s, P1, hand[..2].to_vec())
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Agadeem Occultist to Jagwasp Swarm -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Answers every pending sacrifice choice with the first candidates.
fn sacrifice_first(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..12 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => choose(&s, player, candidates.into_iter().take(count).collect()),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Agadeem Occultist: {T}: reanimate a creature card from an opponent's
/// graveyard if its mana value is at most the number of Allies you control.
#[test]
fn agadeem_occultist_reanimates_cheap_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                AGADEEM_OCCULTIST,
                STONEWORK_PUMA,
                STONEWORK_PUMA,
                STONEWORK_PUMA,
            ],
        )
        .graveyard(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let occultist = bf(&s, P0, &AGADEEM_OCCULTIST);
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, occultist, "Put target creature card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            occultist,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &HILL_GIANT).is_some(),
        "mana value 4, four Allies"
    );

    // Too few Allies: nothing happens.
    let s = Scenario::new()
        .battlefield(P0, &[AGADEEM_OCCULTIST])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let occultist = bf(&s, P0, &AGADEEM_OCCULTIST);
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, occultist, "Put target creature card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            occultist,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Anowon, the Ruin Sage: each upkeep of yours, each player sacrifices a
/// non-Vampire creature.
#[test]
fn anowon_makes_everyone_sacrifice_non_vampires() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[ANOWON_THE_RUIN_SAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = sacrifice_first(&s);
    assert!(
        s.find_on_battlefield(P0, &ANOWON_THE_RUIN_SAGE).is_some(),
        "a Vampire"
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Bojuka Brigand: can't block; +1/+1 counter (optional) when it or another Ally enters.
#[test]
fn bojuka_brigand_grows_with_allies() {
    let s = Scenario::new()
        .hand(P0, &[BOJUKA_BRIGAND, STONEWORK_PUMA])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &BOJUKA_BRIGAND, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let brigand = bf(&s, P0, &BOJUKA_BRIGAND);
    assert_eq!((s.power(brigand), s.toughness(brigand)), (Some(2), Some(2)));
    let s = resolve_top(&cast(&s, P0, &STONEWORK_PUMA, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.power(brigand), Some(2), "declined");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BOJUKA_BRIGAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let brigand = bf(&s, P0, &BOJUKA_BRIGAND);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: brigand,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "can't block");
}

/// Butcher of Malakir: whenever it or another creature you control dies, each
/// opponent sacrifices a creature.
#[test]
fn butcher_of_malakir_punishes_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[BUTCHER_OF_MALAKIR, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    let s = sacrifice_first(&s);
    let left = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name != "Forest")
        .count();
    assert_eq!(left, 1, "the opponent sacrificed one creature");
    let butcher = bf(&s, P0, &BUTCHER_OF_MALAKIR);
    assert!(s.has_keyword(butcher, Keyword::Flying));
}

/// Caustic Crawler: landfall, you may give target creature -1/-1 until end of turn.
#[test]
fn caustic_crawler_shrinks_a_creature_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[CAUSTIC_CRAWLER])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[FOREST])
        .build();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = play_land(&s, P0, &FOREST);
    let s = choose_targets(&s, P0, vec![Target::Object(elves)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
}

/// Corrupted Zendikon: the land is a 3/3 black Ooze creature; if it dies the land
/// card returns to hand.
#[test]
fn corrupted_zendikon_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[CORRUPTED_ZENDIKON])
        .hand(P1, &[TERMINATE])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORRUPTED_ZENDIKON,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Ooze"));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &TERMINATE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Dead Reckoning: put a creature card from your graveyard on top of your
/// library; it deals damage equal to that card's power to target creature.
#[test]
fn dead_reckoning_burns_with_a_buried_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[DEAD_RECKONING])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAD_RECKONING,
        vec![Target::Object(angel), Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "4 damage");
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Serra Angel");

    // Declined: nothing moves.
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[DEAD_RECKONING])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAD_RECKONING,
        vec![Target::Object(angel), Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Death's Shadow: 13/13 that gets -X/-X for your life total, continuously.
#[test]
fn deaths_shadow_shrinks_with_your_life() {
    for (life, expected) in [(5, 8), (1, 12), (12, 1)] {
        let s = Scenario::new()
            .life(P0, life)
            .battlefield(P0, &[DEATHS_SHADOW])
            .build();
        let id = bf(&s, P0, &DEATHS_SHADOW);
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(expected), Some(expected))
        );
    }
    // It tracks the life total.
    let s = Scenario::new()
        .life(P0, 5)
        .battlefield(P0, &[DEATHS_SHADOW])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = bf(&s, P0, &DEATHS_SHADOW);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(id), s.toughness(id)), (Some(10), Some(10)));
}

/// Jagwasp Swarm: a 3/2 flier.
#[test]
fn jagwasp_swarm_flies() {
    let s = Scenario::new().battlefield(P0, &[JAGWASP_SWARM]).build();
    let id = bf(&s, P0, &JAGWASP_SWARM);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
}

/// Death's Shadow at a negative life total (kept in the game by Platinum Angel):
/// X is 0, so it stays 13/13.
#[test]
fn deaths_shadow_is_thirteen_at_negative_life() {
    let s = Scenario::new()
        .life(P0, -3)
        .battlefield(P0, &[DEATHS_SHADOW, PLATINUM_ANGEL])
        .build();
    let id = bf(&s, P0, &DEATHS_SHADOW);
    assert_eq!((s.power(id), s.toughness(id)), (Some(13), Some(13)));
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked(times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times }],
        ..Payment::from_pool()
    }
}

/// Mire's Toll: the target player reveals as many cards of their choice as
/// you control Swamps, you choose one of them, they discard it.
#[test]
fn mires_toll_reveals_per_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, ISLAND])
        .hand(P0, &[MIRES_TOLL])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let lions = s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &MIRES_TOLL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Two Swamps: P1 reveals two cards of their choice; I choose from those.
    let t = choose(&t, P1, vec![bears, giant]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        player,
        ..
    }) = t.pending.clone()
    else {
        panic!("expected my choice, got {:?}", t.pending);
    };
    assert_eq!(player, P0);
    assert_eq!(candidates.len(), 2);
    assert!(candidates.contains(&bears) && candidates.contains(&giant));
    assert!(!candidates.contains(&lions));
    let t = choose(&t, P0, vec![giant]);
    assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(t.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

/// Mire's Toll: with more Swamps than cards in hand the player reveals their
/// whole hand; with no Swamps nothing is revealed or discarded.
#[test]
fn mires_toll_edges() {
    let few = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MIRES_TOLL])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let t = settle(&resolve_top(&cast(
        &few,
        P0,
        &MIRES_TOLL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert!(t.pending.is_none());
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let none = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[MIRES_TOLL])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let t = settle(&resolve_top(&cast(
        &none,
        P0,
        &MIRES_TOLL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert!(t.pending.is_none(), "{:?}", t.pending);
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

fn trap_position(attackers: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, attackers)
        .hand(P0, &[NEMESIS_TRAP])
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ids: Vec<ObjectId> = attackers
        .iter()
        .map(|a| s.find_on_battlefield(P1, a).unwrap())
        .collect();
    let t = attack(&s, P1, &ids, P0);
    // The attacking player passes; I get priority in the declare attackers
    // step.
    act(&t, GameAction::pass(P1))
}

fn alt() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// Nemesis Trap: {B}{B} instead while a white creature attacks (any
/// attacker may be targeted); it's exiled and its token copy is exiled at
/// the next end step.
#[test]
fn nemesis_trap_copies_the_attacker_until_end_of_turn() {
    let t = trap_position(&[SAVANNAH_LIONS, HILL_GIANT]);
    let giant = t.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Cheap mode with a non-white target: still legal.
    let u = try_cast(&t, P0, &NEMESIS_TRAP, vec![Target::Object(giant)], alt())
        .expect("a white creature is attacking");
    let u = settle(&resolve_top(&u));
    assert!(u.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(!exiled_owned_by(&u, P1).is_empty());
    // The token copy is mine, a Hill Giant that isn't attacking.
    let copy = u.find_on_battlefield(P0, &HILL_GIANT).expect("token copy");
    assert_eq!(u.power(copy), Some(3));
    // It leaves at the beginning of the end step.
    let u = advance_until(&u, |s| s.turn.step == Step::End && s.priority.is_some());
    let u = settle(&u);
    assert!(u.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// Nemesis Trap: without a white attacker the {B}{B} cost isn't available;
/// only an attacking creature can be targeted.
#[test]
fn nemesis_trap_needs_a_white_attacker_for_the_cheap_cost() {
    let t = trap_position(&[HILL_GIANT]);
    let giant = t.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(try_cast(&t, P0, &NEMESIS_TRAP, vec![Target::Object(giant)], alt()).is_err());
    let white = trap_position(&[SAVANNAH_LIONS]);
    assert!(try_cast(&white, P0, &NEMESIS_TRAP, vec![Target::Player(P1)], alt()).is_err());
}

/// Quag Vampires: multikicker {1}{B}; each kick is a +1/+1 counter; swampwalk.
#[test]
fn quag_vampires_grow_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[QUAG_VAMPIRES])
        .mana(P0, ManaType::Black, 5)
        .build();
    for times in [0u32, 2] {
        let t = settle(&cast(&s, P0, &QUAG_VAMPIRES, vec![], kicked(times)));
        let v = t.find_on_battlefield(P0, &QUAG_VAMPIRES).unwrap();
        let n = 1 + times as i32;
        assert_eq!((t.power(v), t.toughness(v)), (Some(n), Some(n)));
        assert!(t.has_keyword(v, Keyword::Swampwalk));
    }
}

/// Quest for the Nihil Stone: each card an opponent discards is a chance
/// for a quest counter (Mind Rot discards two).
#[test]
fn quest_for_the_nihil_stone_counts_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_THE_NIHIL_STONE])
        .hand(P0, &[MIND_ROT])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let q = s
        .find_on_battlefield(P0, &QUEST_FOR_THE_NIHIL_STONE)
        .unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let mut t = settle(&t);
    let mut answered = 0;
    for yes in [1, 0] {
        if matches!(t.pending, Some(Decision::EffectChoice { .. })) {
            t = settle(&option(&t, P0, yes));
            answered += 1;
        }
    }
    assert_eq!(answered, 2, "one trigger per discarded card");
    assert_eq!(
        t.object(q)
            .unwrap()
            .counter(&CounterKind::Named("quest".into())),
        1
    );
}

/// Quest for the Nihil Stone: at an opponent's upkeep, with two quest counters
/// and that player's hand empty, you may make them lose 5 life.
#[test]
fn quest_for_the_nihil_stone_drains_an_empty_handed_opponent() {
    let run = |counters: u32, hand: &[OracleId], accept: bool| {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[QUEST_FOR_THE_NIHIL_STONE])
            .counters(
                P0,
                &QUEST_FOR_THE_NIHIL_STONE,
                CounterKind::Named("quest".into()),
                counters,
            )
            .hand(P1, hand)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let t = advance_until(&s, |s| {
            s.turn.active_player == P1
                && s.turn.step == Step::Upkeep
                && (s.priority.is_some() || s.pending.is_some())
        });
        let t = settle(&t);
        let asked = matches!(t.pending, Some(Decision::EffectChoice { .. }));
        let t = if asked {
            settle(&option(&t, P0, usize::from(accept)))
        } else {
            t
        };
        (asked, t.player(P1).life)
    };
    assert_eq!(run(2, &[], true), (true, 15));
    assert_eq!(run(3, &[], false), (true, 20));
    // Fewer than two counters, or a card in hand: it never triggers.
    assert_eq!(run(1, &[], true), (false, 20));
    assert_eq!(run(2, &[GRIZZLY_BEARS], true), (false, 20));
}

/// Ruthless Cullblade: +2/+1 while an opponent has 10 or less life (not
/// yours).
#[test]
fn ruthless_cullblade_grows_against_low_life() {
    let size = |mine: i32, theirs: i32| {
        let s = Scenario::new()
            .battlefield(P0, &[RUTHLESS_CULLBLADE])
            .life(P0, mine)
            .life(P1, theirs)
            .build();
        let c = s.find_on_battlefield(P0, &RUTHLESS_CULLBLADE).unwrap();
        (s.power(c), s.toughness(c))
    };
    assert_eq!(size(20, 11), (Some(2), Some(1)));
    assert_eq!(size(20, 10), (Some(4), Some(2)));
    assert_eq!(size(5, 20), (Some(2), Some(1)));
}

/// Scrib Nibblers: exile the top card of target player's library; a land
/// gains 1 life. Landfall untaps it (optionally).
#[test]
fn scrib_nibblers_exiles_and_untaps() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[SCRIB_NIBBLERS])
            .library(P1, &[top])
            .hand(P0, &[SWAMP])
            .build()
    };
    let s = build(FOREST);
    let n = s.find_on_battlefield(P0, &SCRIB_NIBBLERS).unwrap();
    let i = ability_index(&s, n, "Exile the top card");
    let t =
        settle(&activate(&s, P0, n, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(t.player(P0).life, 21);
    assert!(!exiled_owned_by(&t, P1).is_empty());
    assert!(t.object(n).unwrap().tapped);
    // Landfall: decline, then (separately) accept.
    let u = settle(&play_land(&t, P0, &SWAMP));
    let declined = settle(&option(&u, P0, 0));
    assert!(declined.object(n).unwrap().tapped);
    let accepted = settle(&option(&u, P0, 1));
    assert!(!accepted.object(n).unwrap().tapped);
    // A nonland card: no life.
    let s = build(GRIZZLY_BEARS);
    let n = s.find_on_battlefield(P0, &SCRIB_NIBBLERS).unwrap();
    let t =
        settle(&activate(&s, P0, n, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(t.player(P0).life, 20);
    assert!(!exiled_owned_by(&t, P1).is_empty());
}

/// Shoreline Salvager: combat damage to a player and you control an Island:
/// you may draw.
#[test]
fn shoreline_salvager_draws_with_an_island() {
    let run = |lands: &[OracleId], accept: bool| {
        let mut mine = vec![SHORELINE_SALVAGER];
        mine.extend_from_slice(lands);
        let s = Scenario::new()
            .battlefield(P0, &mine)
            .library(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .unknown_library(P1, 10)
            .build();
        let a = s.find_on_battlefield(P0, &SHORELINE_SALVAGER).unwrap();
        let t = settle(&hit_unblocked(&s, a));
        let asked = matches!(t.pending, Some(Decision::EffectChoice { .. }));
        let t = if asked {
            settle(&option(&t, P0, usize::from(accept)))
        } else {
            t
        };
        assert_eq!(t.player(P1).life, 17);
        (asked, t.find_in_hand(P0, &GRIZZLY_BEARS).is_some())
    };
    assert_eq!(run(&[ISLAND], true), (true, true));
    assert_eq!(run(&[ISLAND], false), (true, false));
    assert_eq!(run(&[SWAMP], true), (false, false));
}

/// Smother: destroys a creature with mana value 3 or less; it can't be
/// regenerated.
#[test]
fn smother_checks_mana_value_and_stops_regeneration() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, DRUDGE_SKELETONS])
        .hand(P0, &[SMOTHER])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let skel = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SMOTHER,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &SMOTHER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // The opponent regenerates in response; it dies anyway.
    let t = cast(
        &s,
        P0,
        &SMOTHER,
        vec![Target::Object(skel)],
        Payment::from_pool(),
    );
    let t = act(&t, GameAction::pass(P0));
    let i = ability_index(&t, skel, "Regenerate");
    let t = activate(&t, P1, skel, i, vec![], Payment::from_pool()).unwrap();
    let t = settle(&resolve_stack(&t));
    assert!(t.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
    assert!(t.find_in_graveyard(P1, &DRUDGE_SKELETONS).is_some());
}

/// Tomb Hex: -2/-2, or -4/-4 if a land entered under your control this turn.
#[test]
fn tomb_hex_checks_landfall_on_resolution() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TOMB_HEX, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &TOMB_HEX,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(giant), t.toughness(giant)), (Some(1), Some(1)));
    let landed = play_land(&s, P0, &ISLAND);
    let t = resolve_top(&cast(
        &landed,
        P0,
        &TOMB_HEX,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Urge to Feed: -3/-3, then untapped Vampires you choose are tapped and get
/// a +1/+1 counter, even the targeted one (it survives at 1/1).
#[test]
fn urge_to_feed_tap_vampires_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[QUAG_VAMPIRES, GRIZZLY_BEARS, RUTHLESS_CULLBLADE])
        .battlefield_tapped(P0, &[SHORELINE_SALVAGER])
        .counters(P0, &QUAG_VAMPIRES, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[URGE_TO_FEED])
        .mana(P0, ManaType::Black, 2)
        .build();
    let quag = s.find_on_battlefield(P0, &QUAG_VAMPIRES).unwrap();
    let cull = s.find_on_battlefield(P0, &RUTHLESS_CULLBLADE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(quag), s.toughness(quag)), (Some(3), Some(3)));
    let t = resolve_top(&cast(
        &s,
        P0,
        &URGE_TO_FEED,
        vec![Target::Object(quag)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the Vampire choice, got {:?}", t.pending);
    };
    // Only untapped Vampires: not the Bears, not the tapped Surrakar.
    assert!(candidates.contains(&quag) && candidates.contains(&cull));
    assert!(!candidates.contains(&bears));
    assert_eq!(candidates.len(), 2);
    let t = settle(&choose(&t, P0, vec![quag, cull]));
    assert!(t.object(quag).unwrap().tapped && t.object(cull).unwrap().tapped);
    assert_eq!((t.power(quag), t.toughness(quag)), (Some(1), Some(1)));
    assert_eq!((t.power(cull), t.toughness(cull)), (Some(3), Some(2)));
    // Choosing none: the targeted Vampire dies.
    let u = resolve_top(&cast(
        &s,
        P0,
        &URGE_TO_FEED,
        vec![Target::Object(quag)],
        Payment::from_pool(),
    ));
    let u = settle(&choose(&u, P0, vec![]));
    assert!(u.find_on_battlefield(P0, &QUAG_VAMPIRES).is_none());
}

// ----- Rulings -----------------------------------------------------------------

/// Anowon, the Ruin Sage (ruling): each player chooses, then all the chosen
/// creatures are sacrificed at the same time: "whenever one or more
/// creatures die" triggers once.
#[test]
fn anowon_sacrifices_happen_at_once() {
    let mourner = CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever one or more creatures die, you gain 1 life."),
        );
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[ANOWON_THE_RUIN_SAGE, GRIZZLY_BEARS])
        .permanent(P0, mourner)
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let mut s = resolve_top(&s);
    for _ in 0..2 {
        if let Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Sacrifice { candidates, .. },
            ..
        }) = s.pending.clone()
        {
            s = choose(&s, player, candidates[..1].to_vec());
        }
    }
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 21, "one event");
}

/// Dead Reckoning (ruling): the damage is the card's power as it was in the
/// graveyard: Lord of Extinction (cards in all graveyards) counts itself.
#[test]
fn dead_reckoning_uses_the_power_in_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[LORD_OF_EXTINCTION, FOREST, ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DEAD_RECKONING])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[FOREST; 3])
        .build();
    let lord = s.find_in_graveyard(P0, &LORD_OF_EXTINCTION).unwrap();
    assert_eq!(s.power(lord), Some(3));
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = resolve_top(&cast(
        &s,
        P0,
        &DEAD_RECKONING,
        vec![Target::Object(lord), Target::Object(giant)],
        Payment::from_pool(),
    ));
    let t = option(&t, P0, 1);
    assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some(), "3 damage");
}

/// Kalastria Highborn: "this creature or another Vampire": it counts though
/// Nameless Inversion took its creature types as it dies.
#[test]
fn kalastria_highborn_dies_as_no_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[KALASTRIA_HIGHBORN])
        .hand(P1, &[NAMELESS_INVERSION])
        .mana(P1, ManaType::Black, 2)
        .active_player(P1)
        .build();
    let highborn = s.find_on_battlefield(P0, &KALASTRIA_HIGHBORN).unwrap();
    let s = play(&s, P1, &NAMELESS_INVERSION, vec![Target::Object(highborn)]);
    assert!(s.find_in_graveyard(P0, &KALASTRIA_HIGHBORN).is_some());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
}
