//! Behaviour tests for the green Outlaws of Thunder Junction (OTJ) cards:
//! each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Aloe Alchemist: "When this card becomes plotted, target creature gets
/// +3/+2 and gains trample until end of turn. Plot {1}{G}".
#[test]
fn aloe_alchemist_pumps_a_creature_as_it_becomes_plotted() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ALOE_ALCHEMIST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &ALOE_ALCHEMIST).unwrap();
    let s = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

use mtg_engine::cards::token_ids;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    let c = s.characteristics(id).unwrap();
    (c.power, c.toughness)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

fn tap_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

/// Saddles `mount` by tapping `saddlers`, resolves it, advances to the
/// declaration of attackers and attacks with the Mount alone.
fn attack_saddled(s: &GameState, mount: ObjectId, saddlers: &[ObjectId]) -> GameState {
    let i = ability_index(s, mount, "Saddle");
    let s = resolve_top(&activate(s, P0, mount, i, vec![], tap_payment(saddlers)).unwrap());
    assert!(s.object(mount).unwrap().saddled);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[mount], P1)
}

/// Attacks with `mount` without saddling it.
fn attack_unsaddled(s: &GameState, mount: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[mount], P1)
}

fn treasure() -> CardDefinition {
    mtg_engine::cards::tokens::token(&token_ids::TREASURE).unwrap()
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.controller == p && o.card.name == name)
        })
        .count()
}

/// Ankle Biter: "Deathtouch".
#[test]
fn ankle_biter_kills_what_it_damages() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ANKLE_BITER])
        .step(Step::DeclareAttackers)
        .build();
    let angel = bf(&s, P0, &GRIZZLY_BEARS);
    let biter = bf(&s, P1, &ANKLE_BITER);
    assert!(s.has_keyword(biter, Keyword::Deathtouch));
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, biter, angel);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P1, &ANKLE_BITER).is_none());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "1 damage is lethal"
    );
}

/// Beastbond Outcaster: "When this creature enters, if you control a
/// creature with power 4 or greater, draw a card." Itself (3/3) doesn't
/// count, nor does the opponent's creature.
#[test]
fn beastbond_outcaster_draws_with_a_big_creature() {
    let run = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[BEASTBOND_OUTCASTER])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Green, 3)
            .build();
        let before = s.player(P0).hand.len();
        let s = cast(&s, P0, &BEASTBOND_OUTCASTER, vec![], Payment::from_pool());
        let s = settle(&s);
        assert!(s.find_on_battlefield(P0, &BEASTBOND_OUTCASTER).is_some());
        s.player(P0).hand.len() + 1 - before
    };
    assert_eq!(run(&[SERRA_ANGEL], &[]), 1, "a 4/4");
    assert_eq!(run(&[BEAR_CUB], &[]), 0, "only a 2/2");
    assert_eq!(run(&[], &[SERRA_ANGEL]), 0, "the opponent's 4/4");
    assert_eq!(run(&[], &[]), 0, "itself is a 3/3");
}

/// Betrayal at the Vault: "Target creature you control deals damage equal
/// to its power to each of two other target creatures."
#[test]
fn betrayal_at_the_vault_hits_two_other_creatures() {
    let position = || {
        Scenario::new()
            .hand(P0, &[BETRAYAL_AT_THE_VAULT])
            .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    let s = position();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let cast_with = |targets: Vec<Target>| {
        try_cast(
            &s,
            P0,
            &BETRAYAL_AT_THE_VAULT,
            targets,
            Payment::from_pool(),
        )
    };
    // The first target must be a creature I control; the other two differ
    // from it and from each other.
    assert!(cast_with(vec![obj(bears), obj(elves), obj(cub)]).is_err());
    assert!(cast_with(vec![obj(angel), obj(angel), obj(cub)]).is_err());
    assert!(cast_with(vec![obj(angel), obj(cub), obj(cub)]).is_err());
    let after = resolve_top(&cast_with(vec![obj(angel), obj(bears), obj(elves)]).unwrap());
    assert!(after.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(after.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(after.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // The other targets may be my own creatures.
    let after = resolve_top(&cast_with(vec![obj(angel), obj(cub), obj(bears)]).unwrap());
    assert!(after.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(after.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Bristlepack Sentry: "Defender. As long as you control a creature with
/// power 4 or greater, this creature can attack as though it didn't have
/// defender."
#[test]
fn bristlepack_sentry_attacks_only_beside_a_big_creature() {
    let can_attack = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[BRISTLEPACK_SENTRY])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .step(Step::DeclareAttackers)
            .build();
        let sentry = bf(&s, P0, &BRISTLEPACK_SENTRY);
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: sentry,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(can_attack(&[SERRA_ANGEL], &[]), "a 4/4 of mine");
    assert!(!can_attack(&[BEAR_CUB], &[]), "only a 2/2");
    assert!(!can_attack(&[], &[SERRA_ANGEL]), "the opponent's 4/4");
    assert!(!can_attack(&[], &[]), "alone (a 3/3 itself)");
}

/// Bristly Bill, Spine Sower: "Landfall — Whenever a land you control
/// enters, put a +1/+1 counter on target creature. {3}{G}{G}: Double the
/// number of +1/+1 counters on each creature you control."
#[test]
fn bristly_bill_landfall_and_doubling() {
    let s = Scenario::new()
        .battlefield(P0, &[BRISTLY_BILL_SPINE_SOWER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST])
        .build();
    let bill = bf(&s, P0, &BRISTLY_BILL_SPINE_SOWER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play_land(&s, P0, &FOREST);
    let s = trigger_targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, cub), 1);
    // Doubling: each creature I control, not the opponent's.
    let s = Scenario::new()
        .battlefield(P0, &[BRISTLY_BILL_SPINE_SOWER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
        .counters(
            P0,
            &BRISTLY_BILL_SPINE_SOWER,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Green, 5)
        .build();
    let bill2 = bf(&s, P0, &BRISTLY_BILL_SPINE_SOWER);
    let cub2 = bf(&s, P0, &BEAR_CUB);
    let bears2 = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, bill2, "Double the number");
    let s = resolve_top(&activate(&s, P0, bill2, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, cub2), 6);
    assert_eq!(counters(&s, bill2), 2);
    assert_eq!(
        counters(&s, bears2),
        2,
        "the opponent's creature is untouched"
    );
    let _ = (bill, bears);
}

/// Cactarantula: "This spell costs {1} less to cast if you control a
/// Desert. Reach. Whenever this creature becomes the target of a spell or
/// ability an opponent controls, you may draw a card."
#[test]
fn cactarantula_costs_less_with_a_desert() {
    let try_with = |desert: bool, mana: u32| {
        let mut scenario =
            Scenario::new()
                .hand(P0, &[CACTARANTULA])
                .mana(P0, ManaType::Green, mana);
        if desert {
            scenario = scenario.battlefield(P0, &[SANDSTORM_VERGE]);
        }
        try_cast(
            &scenario.build(),
            P0,
            &CACTARANTULA,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(try_with(true, 5), "{{5}} with a Desert");
    assert!(!try_with(true, 4));
    assert!(!try_with(false, 5), "full price without one");
    assert!(try_with(false, 6));
}

#[test]
fn cactarantula_draws_when_an_opponent_targets_it() {
    let run = |opponent_targets: bool| {
        let s = Scenario::new()
            .active_player(if opponent_targets { P1 } else { P0 })
            .battlefield(P0, &[CACTARANTULA])
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Red, 1)
            .build();
        let spider = bf(&s, P0, &CACTARANTULA);
        let caster = if opponent_targets { P1 } else { P0 };
        let s = cast(
            &s,
            caster,
            &LIGHTNING_BOLT,
            vec![obj(spider)],
            Payment::from_pool(),
        );
        if !opponent_targets {
            assert_eq!(s.stack.len(), 1, "no trigger for my own spell");
            return 0;
        }
        assert_eq!(s.stack.len(), 2, "the trigger is above the bolt");
        let s = resolve_top(&s);
        // "You may": decline first, then accept.
        let declined = option(&s, P0, 0);
        assert_eq!(declined.player(P0).library.len(), 2);
        let s = option(&s, P0, 1);
        2 - s.player(P0).library.len()
    };
    assert_eq!(run(true), 1);
    assert_eq!(run(false), 0);
}

/// Colossal Rattlewurm: "Colossal Rattlewurm has flash as long as you
/// control a Desert. Trample. {1}{G}, Exile this card from your graveyard:
/// Search your library for a Desert card, put it onto the battlefield
/// tapped, then shuffle."
#[test]
fn colossal_rattlewurm_has_flash_with_a_desert() {
    let try_cast_at_end = |desert: bool| {
        let mut scenario = Scenario::new()
            .step(Step::End)
            .hand(P0, &[COLOSSAL_RATTLEWURM])
            .mana(P0, ManaType::Green, 4);
        if desert {
            scenario = scenario.battlefield(P0, &[SANDSTORM_VERGE]);
        }
        try_cast(
            &scenario.build(),
            P0,
            &COLOSSAL_RATTLEWURM,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(try_cast_at_end(true));
    assert!(!try_cast_at_end(false));
}

#[test]
fn colossal_rattlewurm_fetches_a_desert_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[COLOSSAL_RATTLEWURM])
        .library(P0, &[FOREST, SANDSTORM_VERGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wurm = s.find_in_graveyard(P0, &COLOSSAL_RATTLEWURM).unwrap();
    let i = ability_index(&s, wurm, "Search your library for a Desert");
    let s = resolve_top(&activate(&s, P0, wurm, i, vec![], Payment::from_pool()).unwrap());
    let verge = find_in_library(&s, P0, &SANDSTORM_VERGE).unwrap();
    assert_eq!(card_candidates(&s), vec![verge], "only the Desert");
    let s = choose(&s, P0, vec![verge]);
    let verge = bf(&s, P0, &SANDSTORM_VERGE);
    assert!(s.object(verge).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &COLOSSAL_RATTLEWURM).is_none());
    assert!(
        s.exile.iter().any(|id| s
            .object(*id)
            .is_some_and(|o| o.owner == P0 && o.card.name == "Colossal Rattlewurm")),
        "exiled as a cost"
    );
}

/// Drover Grizzly: "Whenever this creature attacks while saddled,
/// creatures you control gain trample until end of turn."
#[test]
fn drover_grizzly_gives_trample_when_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[DROVER_GRIZZLY, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let grizzly = bf(&s, P0, &DROVER_GRIZZLY);
    let cub = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let trample = |s: &GameState, id| {
        s.characteristics(id)
            .unwrap()
            .has_printed_keyword(Keyword::Trample)
    };
    let after = resolve_top(&attack_saddled(&s, grizzly, &[elves]));
    assert!(trample(&after, grizzly));
    assert!(trample(&after, cub));
    assert!(trample(&after, elves));
    assert!(!trample(&after, bears), "only creatures I control");
    let after = attack_unsaddled(&s, grizzly);
    assert!(after.stack.is_empty(), "not saddled: no trigger");
    assert!(!trample(&after, cub));
}

/// Freestrider Commando: "This creature enters with two +1/+1 counters on
/// it if it wasn't cast or no mana was spent to cast it."
#[test]
fn freestrider_commando_gets_counters_when_cast_for_free() {
    let s = Scenario::new()
        .hand(P0, &[FREESTRIDER_COMMANDO])
        .mana(P0, ManaType::Green, 3)
        .build();
    let paid = resolve_top(&cast(
        &s,
        P0,
        &FREESTRIDER_COMMANDO,
        vec![],
        Payment::from_pool(),
    ));
    let commando = bf(&paid, P0, &FREESTRIDER_COMMANDO);
    assert_eq!(counters(&paid, commando), 0, "cast with mana");
    assert_eq!(pt(&paid, commando), (Some(3), Some(3)));
    // Plotted, then cast for free on a later turn: no mana was spent.
    let plotted = Scenario::new()
        .hand(P0, &[FREESTRIDER_COMMANDO])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = plotted.find_in_hand(P0, &FREESTRIDER_COMMANDO).unwrap();
    let plotted = act(
        &plotted,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let exiled = *plotted.exile.last().unwrap();
    let mut g = Game { s: plotted };
    g.advance_to(3, Step::PrecombatMain);
    g.act(
        GameAction::cast(P0, exiled)
            .payment(Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            })
            .build(),
    );
    g.resolve_top();
    let commando = bf(&g.s, P0, &FREESTRIDER_COMMANDO);
    assert_eq!(counters(&g.s, commando), 2, "no mana spent");
    assert_eq!(pt(&g.s, commando), (Some(5), Some(5)));
}

/// Full Steam Ahead: "Until end of turn, each creature you control gets
/// +2/+2 and gains trample and 'This creature can't be blocked by more than
/// one creature.'"
#[test]
fn full_steam_ahead_pumps_my_creatures_and_limits_blockers() {
    let s = Scenario::new()
        .hand(P0, &[FULL_STEAM_AHEAD])
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let their_cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FULL_STEAM_AHEAD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    assert!(
        s.characteristics(bears)
            .unwrap()
            .has_printed_keyword(Keyword::Trample)
    );
    assert_eq!(pt(&s, elves), (Some(1), Some(1)), "not the opponent's");
    // A creature that arrives later isn't affected (rule 611.2c).
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let late = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, late), (Some(2), Some(2)));
    // The pumped creature can't be double blocked.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let double = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: elves,
                    attacker: bears,
                },
                BlockDeclaration {
                    blocker: their_cub,
                    attacker: bears,
                },
            ],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(double.is_err());
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: elves,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// Giant Beaver: "Vigilance. Whenever this creature attacks while saddled,
/// put a +1/+1 counter on target creature that saddled it this turn."
#[test]
fn giant_beaver_grows_a_creature_that_saddled_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_BEAVER, BEAR_CUB, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .build();
    let beaver = bf(&s, P0, &GIANT_BEAVER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert!(s.has_keyword(beaver, Keyword::Vigilance));
    let s = attack_saddled(&s, beaver, &[cub, bears]);
    // Only a creature that saddled it is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(elves)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, cub), 1);
    assert_eq!(counters(&s, bears), 0);
}

/// Gold Rush: "Create a Treasure token. Until end of turn, up to one target
/// creature gets +2/+2 for each Treasure you control."
#[test]
fn gold_rush_counts_the_new_treasure_too() {
    let s = Scenario::new()
        .hand(P0, &[GOLD_RUSH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, treasure())
        .permanent(P1, treasure())
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let after = resolve_top(&cast(
        &s,
        P0,
        &GOLD_RUSH,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&after, P0, "Treasure Token"), 2);
    // Two Treasures of mine (not the opponent's): +4/+4.
    assert_eq!(pt(&after, bears), (Some(6), Some(6)));
    // Up to one target: with none, only the Treasure.
    let none = resolve_top(&cast(&s, P0, &GOLD_RUSH, vec![], Payment::from_pool()));
    assert_eq!(tokens_named(&none, P0, "Treasure Token"), 2);
    assert_eq!(pt(&none, bears), (Some(2), Some(2)));
}

/// Goldvein Hydra: "Vigilance, trample, haste. This creature enters with X
/// +1/+1 counters on it. When this creature dies, create a number of tapped
/// Treasure tokens equal to its power."
#[test]
fn goldvein_hydra_leaves_treasures_equal_to_its_power() {
    let s = Scenario::new()
        .hand(P0, &[GOLDVEIN_HYDRA, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GOLDVEIN_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let hydra = bf(&s, P0, &GOLDVEIN_HYDRA);
    assert_eq!(counters(&s, hydra), 3);
    assert_eq!(pt(&s, hydra), (Some(3), Some(3)));
    for k in [Keyword::Vigilance, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(hydra, k));
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(hydra)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert_eq!(tokens_named(&s, P0, "Treasure Token"), 3);
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    assert!(s.object(treasure).unwrap().tapped);
}

/// Intrepid Stablemaster: "Reach. {T}: Add {G}. {T}: Add two mana of any one
/// color. Spend this mana only to cast Mount or Vehicle spells."
#[test]
fn intrepid_stablemaster_two_mana_for_mounts_and_vehicles() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[INTREPID_STABLEMASTER])
            .hand(P0, &[STUBBORN_BURROWFIEND, GRIZZLY_BEARS, MOBILE_HOMESTEAD])
            .build()
    };
    let s = position();
    let master = bf(&s, P0, &INTREPID_STABLEMASTER);
    let two = |s: &GameState| {
        activate_for_mana(s, P0, master, 2, Payment::default(), ManaType::Green).unwrap()
    };
    let one = activate_for_mana(&s, P0, master, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Green), 1);
    let s2 = two(&s);
    assert_eq!(s2.player(P0).mana_pool.get(ManaType::Green), 2);
    // A Mount spell and a Vehicle spell can use it; a plain creature can't.
    assert!(try_cast(&s2, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s2, P0, &STUBBORN_BURROWFIEND, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&s2, P0, &MOBILE_HOMESTEAD, vec![], Payment::from_pool()).is_ok());
}

/// Map the Frontier: "Search your library for up to two basic land cards
/// and/or Desert cards, put them onto the battlefield tapped, then shuffle."
#[test]
fn map_the_frontier_finds_basics_and_deserts() {
    let s = Scenario::new()
        .hand(P0, &[MAP_THE_FRONTIER])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                FOREST,
                SANDSTORM_VERGE,
                ISLAND,
                EXOTIC_ORCHARD,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAP_THE_FRONTIER,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let verge = find_in_library(&s, P0, &SANDSTORM_VERGE).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let mut candidates = card_candidates(&s);
    candidates.sort();
    let mut expected = vec![forest, verge, island];
    expected.sort();
    assert_eq!(candidates, expected, "basic lands and Deserts only");
    let s = choose(&s, P0, vec![verge, island]);
    for (card, _) in [(SANDSTORM_VERGE, 0), (ISLAND, 0)] {
        let land = bf(&s, P0, &card);
        assert!(s.object(land).unwrap().tapped);
    }
    assert!(find_in_library(&s, P0, &FOREST).is_some());
}

fn choose_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected an object choice, got {other:?}"),
    }
}

/// Ornery Tumblewagg: "At the beginning of combat on your turn, put a
/// +1/+1 counter on target creature. Whenever this creature attacks while
/// saddled, double the number of +1/+1 counters on target creature. Saddle 2."
#[test]
fn ornery_tumblewagg_adds_a_counter_at_the_beginning_of_my_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNERY_TUMBLEWAGG, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = trigger_targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, cub), 1);
    // Not at the beginning of the opponent's combat.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ORNERY_TUMBLEWAGG, BEAR_CUB])
        .unknown_library(P1, 5)
        .step(Step::PrecombatMain)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
}

#[test]
fn ornery_tumblewagg_doubles_counters_when_it_attacks_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNERY_TUMBLEWAGG, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
        .build();
    let wagg = bf(&s, P0, &ORNERY_TUMBLEWAGG);
    let cub = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let i = ability_index(&s, wagg, "Saddle");
    let s = resolve_top(&activate(&s, P0, wagg, i, vec![], tap_payment(&[cub])).unwrap());
    let s = advance_until(&s, |s| s.pending.is_some());
    // The beginning of combat trigger: a counter on the Elves.
    let s = resolve_top(&trigger_targets(&s, vec![obj(elves)]));
    assert_eq!(counters(&s, elves), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[wagg], P1);
    let s = trigger_targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, cub), 6, "doubled");
    assert_eq!(counters(&s, elves), 1);
}

/// Outcaster Greenblade: "When this creature enters, search your library for
/// a basic land card or a Desert card, reveal it, put it into your hand,
/// then shuffle. This creature gets +1/+1 for each Desert you control."
#[test]
fn outcaster_greenblade_fetches_a_basic_or_desert() {
    let s = Scenario::new()
        .hand(P0, &[OUTCASTER_GREENBLADE])
        .library(
            P0,
            &[GRIZZLY_BEARS, FOREST, SANDSTORM_VERGE, EXOTIC_ORCHARD],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUTCASTER_GREENBLADE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let verge = find_in_library(&s, P0, &SANDSTORM_VERGE).unwrap();
    let mut candidates = card_candidates(&s);
    candidates.sort();
    let mut expected = vec![forest, verge];
    expected.sort();
    assert_eq!(candidates, expected, "not the creature or the other land");
    let s = choose(&s, P0, vec![verge]);
    assert!(s.find_in_hand(P0, &SANDSTORM_VERGE).is_some());
}

#[test]
fn outcaster_greenblade_grows_with_my_deserts() {
    let run = |mine: usize, theirs: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[OUTCASTER_GREENBLADE])
            .battlefield(P0, &vec![SANDSTORM_VERGE; mine])
            .battlefield(P1, &vec![SANDSTORM_VERGE; theirs])
            .build();
        pt(&s, bf(&s, P0, &OUTCASTER_GREENBLADE))
    };
    assert_eq!(run(0, 0), (Some(1), Some(2)));
    assert_eq!(run(2, 0), (Some(3), Some(4)));
    assert_eq!(
        run(0, 3),
        (Some(1), Some(2)),
        "the opponent's Deserts don't count"
    );
}

/// Outcaster Trailblazer: "When this creature enters, add one mana of any
/// color. Whenever another creature you control with power 4 or greater
/// enters, draw a card."
#[test]
fn outcaster_trailblazer_adds_a_mana_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[OUTCASTER_TRAILBLAZER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUTCASTER_TRAILBLAZER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // The mana is asked for as a color: red.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { .. },
            ..
        })
    ));
    let s = option(&s, P0, 3);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 0);
}

#[test]
fn outcaster_trailblazer_draws_for_other_big_creatures() {
    let run = |cast_it: &OracleId, theirs: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[OUTCASTER_TRAILBLAZER])
            .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
            .hand(P1, &[SERRA_ANGEL])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::White, 5)
            .mana(P0, ManaType::Green, 2)
            .mana(P1, ManaType::White, 5)
            .active_player(if theirs { P1 } else { P0 })
            .build();
        let who = if theirs { P1 } else { P0 };
        let before = s.player(P0).library.len();
        let s = resolve_top(&cast(&s, who, cast_it, vec![], Payment::from_pool()));
        let s = settle(&s);
        before - s.player(P0).library.len()
    };
    assert_eq!(run(&SERRA_ANGEL, false), 1, "my 4/4");
    assert_eq!(run(&BEAR_CUB, false), 0, "a 2/2");
    assert_eq!(run(&SERRA_ANGEL, true), 0, "the opponent's 4/4");
}

/// Patient Naturalist: "When this creature enters, mill three cards. Put a
/// land card from among the milled cards into your hand. If you can't,
/// create a Treasure token."
#[test]
fn patient_naturalist_takes_a_milled_land_or_makes_a_treasure() {
    // `lands` is how many milled lands the choice offers (0: none is asked).
    let run = |library: &[OracleId], lands: usize| {
        let s = Scenario::new()
            .hand(P0, &[PATIENT_NATURALIST])
            .library(P0, library)
            .mana(P0, ManaType::Green, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &PATIENT_NATURALIST,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        if lands > 0 {
            let candidates = card_candidates(&s);
            assert_eq!(candidates.len(), lands);
            choose(&s, P0, vec![candidates[0]])
        } else {
            assert!(s.pending.is_none(), "no land to choose");
            s
        }
    };
    let s = run(&[GRIZZLY_BEARS, FOREST, BEAR_CUB, ISLAND], 1);
    assert_eq!(s.player(P0).hand.len(), 1, "the one milled land");
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_none());
    let s = run(&[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES, FOREST], 0);
    assert!(
        s.find_on_battlefield_named(P0, "Treasure Token").is_some(),
        "no land milled"
    );
    assert!(s.player(P0).hand.is_empty());
    let s = run(&[FOREST, ISLAND, BEAR_CUB, FOREST], 2);
    assert_eq!(s.player(P0).hand.len(), 1, "only one of the two lands");
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_none());
}

/// Railway Brawler: "Reach, trample. Whenever another creature you control
/// enters, put X +1/+1 counters on it, where X is its power."
#[test]
fn railway_brawler_grows_other_creatures_as_they_enter() {
    let run = |card: &OracleId, theirs: bool| {
        let s = Scenario::new()
            .active_player(if theirs { P1 } else { P0 })
            .battlefield(P0, &[RAILWAY_BRAWLER])
            .hand(P0, &[GRIZZLY_BEARS, ANKLE_BITER])
            .hand(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 4)
            .mana(P1, ManaType::Green, 4)
            .build();
        let who = if theirs { P1 } else { P0 };
        let s = settle(&resolve_top(&cast(
            &s,
            who,
            card,
            vec![],
            Payment::from_pool(),
        )));
        let id = s.find_on_battlefield(who, card).unwrap();
        (counters(&s, id), pt(&s, id))
    };
    assert_eq!(
        run(&GRIZZLY_BEARS, false),
        (2, (Some(4), Some(4))),
        "X is 2"
    );
    assert_eq!(run(&ANKLE_BITER, false), (1, (Some(2), Some(2))), "X is 1");
    assert_eq!(run(&GRIZZLY_BEARS, true).0, 0, "not the opponent's");
    let s = Scenario::new().battlefield(P0, &[RAILWAY_BRAWLER]).build();
    let brawler = bf(&s, P0, &RAILWAY_BRAWLER);
    assert!(s.has_keyword(brawler, Keyword::Reach));
    assert!(s.has_keyword(brawler, Keyword::Trample));
}

/// Rambling Possum: "Whenever this creature attacks while saddled, it gets
/// +1/+2 until end of turn. Then you may return any number of creatures
/// that saddled it this turn to their owner's hand."
#[test]
fn rambling_possum_may_return_the_creatures_that_saddled_it() {
    let position = || {
        Scenario::new()
            .battlefield(
                P0,
                &[RAMBLING_POSSUM, BEAR_CUB, LLANOWAR_ELVES, GRIZZLY_BEARS],
            )
            .build()
    };
    let s = position();
    let possum = bf(&s, P0, &RAMBLING_POSSUM);
    let cub = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack_saddled(&s, possum, &[cub, elves]));
    assert_eq!(pt(&s, possum), (Some(4), Some(5)));
    let mut candidates = choose_candidates(&s);
    candidates.sort();
    let mut expected = vec![cub, elves];
    expected.sort();
    assert_eq!(candidates, expected, "only the creatures that saddled it");
    let returned = choose(&s, P0, vec![cub]);
    assert!(returned.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(returned.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(returned.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Any number, none included.
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let both = choose(&s, P0, vec![cub, elves]);
    assert!(both.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(both.find_in_hand(P0, &BEAR_CUB).is_some());
    let _ = bears;
}

/// Raucous Entertainer: "{1}, {T}: Put a +1/+1 counter on each creature you
/// control that entered this turn."
#[test]
fn raucous_entertainer_counters_the_creatures_that_entered_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RAUCOUS_ENTERTAINER, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let entertainer = bf(&s, P0, &RAUCOUS_ENTERTAINER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, entertainer, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, entertainer, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, bears), 1, "it entered this turn");
    assert_eq!(counters(&s, cub), 0, "it was already there");
    assert_eq!(counters(&s, entertainer), 0);
    assert_eq!(counters(&s, bf(&s, P1, &LLANOWAR_ELVES)), 0);
}

/// Reach for the Sky: "Flash. Enchant creature. Enchanted creature gets
/// +3/+2 and has reach. When this Aura is put into a graveyard from the
/// battlefield, draw a card."
#[test]
fn reach_for_the_sky_buffs_and_draws_when_it_goes_to_the_graveyard() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[REACH_FOR_THE_SKY, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &REACH_FOR_THE_SKY,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    s.player_mut(P0).mana_pool.add(ManaType::Red, 2);
    assert_eq!(pt(&s, bears), (Some(5), Some(4)));
    assert!(
        s.characteristics(bears)
            .unwrap()
            .has_printed_keyword(Keyword::Reach)
    );
    let before = s.player(P0).hand.len();
    for _ in 0..2 {
        s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![obj(bears)],
            Payment::from_pool(),
        ));
    }
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &REACH_FOR_THE_SKY).is_some());
    assert_eq!(s.player(P0).hand.len(), before - 2 + 1, "drew a card");
}

/// Rise of the Varmints: "Create X 2/1 green Varmint creature tokens, where
/// X is the number of creature cards in your graveyard."
#[test]
fn rise_of_the_varmints_counts_creature_cards_in_my_graveyard() {
    let run = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[RISE_OF_THE_VARMINTS])
            .graveyard(P0, mine)
            .graveyard(P1, theirs)
            .mana(P0, ManaType::Green, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RISE_OF_THE_VARMINTS,
            vec![],
            Payment::from_pool(),
        ));
        let n = tokens_named(&s, P0, "Varmint Token");
        if n > 0 {
            let token = s.find_on_battlefield_named(P0, "Varmint Token").unwrap();
            assert_eq!(pt(&s, token), (Some(2), Some(1)));
        }
        n
    };
    assert_eq!(
        run(
            &[GRIZZLY_BEARS, BEAR_CUB, FOREST, LIGHTNING_BOLT],
            &[BEAR_CUB]
        ),
        2
    );
    assert_eq!(run(&[FOREST], &[BEAR_CUB]), 0);
}

/// Spinewoods Armadillo: "Reach. Ward {3}. {1}{G}, Discard this card:
/// Search your library for a basic land card or a Desert card, reveal it,
/// put it into your hand, then shuffle. You gain 3 life."
#[test]
fn spinewoods_armadillo_cycles_for_a_land_and_life() {
    let s = Scenario::new()
        .hand(P0, &[SPINEWOODS_ARMADILLO])
        .library(
            P0,
            &[GRIZZLY_BEARS, FOREST, SANDSTORM_VERGE, EXOTIC_ORCHARD],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &SPINEWOODS_ARMADILLO).unwrap();
    let i = ability_index(&s, card, "Discard this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &SPINEWOODS_ARMADILLO).is_some());
    assert_eq!(card_candidates(&s).len(), 2, "a basic or a Desert");
    let verge = find_in_library(&s, P0, &SANDSTORM_VERGE).unwrap();
    let s = choose(&s, P0, vec![verge]);
    assert!(s.find_in_hand(P0, &SANDSTORM_VERGE).is_some());
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn spinewoods_armadillo_has_ward_3() {
    let run = |pays: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SPINEWOODS_ARMADILLO])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 4)
            .build();
        let armadillo = bf(&s, P0, &SPINEWOODS_ARMADILLO);
        assert!(s.has_keyword(armadillo, Keyword::Reach));
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(armadillo)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if pays {
            pay(&s, P1, Some(Payment::from_pool()))
        } else {
            pay(&s, P1, None)
        };
        let s = settle(&s);
        s.object(armadillo).unwrap().damage
    };
    assert_eq!(run(true), 3, "ward paid: the Bolt resolves");
    assert_eq!(run(false), 0, "ward unpaid: the Bolt is countered");
}

/// Spinewoods Paladin: "Trample. When this creature enters, you gain 3 life."
#[test]
fn spinewoods_paladin_gains_3_life() {
    let s = Scenario::new()
        .hand(P0, &[SPINEWOODS_PALADIN])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SPINEWOODS_PALADIN,
        vec![],
        Payment::from_pool(),
    )));
    let paladin = bf(&s, P0, &SPINEWOODS_PALADIN);
    assert!(s.has_keyword(paladin, Keyword::Trample));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(pt(&s, paladin), (Some(5), Some(4)));
}

/// Stubborn Burrowfiend: "Whenever this creature becomes saddled for the
/// first time each turn, mill two cards, then this creature gets +X/+X until
/// end of turn, where X is the number of creature cards in your graveyard."
#[test]
fn stubborn_burrowfiend_grows_the_first_time_it_is_saddled_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[STUBBORN_BURROWFIEND, BEAR_CUB, GRIZZLY_BEARS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(
            P0,
            &[BEAR_CUB, GRIZZLY_BEARS, FOREST, FOREST, FOREST, FOREST],
        )
        .build();
    let fiend = bf(&s, P0, &STUBBORN_BURROWFIEND);
    let cub = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, fiend, "Saddle");
    let s = activate(&s, P0, fiend, i, vec![], tap_payment(&[cub])).unwrap();
    let s = settle(&resolve_top(&s));
    assert!(s.object(fiend).unwrap().saddled);
    // Two creature cards milled, three in the graveyard: +3/+3.
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(pt(&s, fiend), (Some(5), Some(5)));
    // Saddled again the same turn: not the first time.
    let s = activate(&s, P0, fiend, i, vec![], tap_payment(&[elves])).unwrap();
    let s = settle(&resolve_top(&s));
    assert_eq!(s.player(P0).graveyard.len(), 3, "nothing milled");
    assert_eq!(pt(&s, fiend), (Some(5), Some(5)));
}

/// Throw from the Saddle: "Target creature you control gets +1/+1 until end
/// of turn. Put a +1/+1 counter on it instead if it's a Mount. Then it deals
/// damage equal to its power to target creature you don't control."
#[test]
fn throw_from_the_saddle_pumps_or_counters_then_bites() {
    let run = |mine: &OracleId| {
        let s = Scenario::new()
            .hand(P0, &[THROW_FROM_THE_SADDLE])
            .battlefield(P0, &[mine.clone(), GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Green, 2)
            .build();
        let me = bf(&s, P0, mine);
        let theirs = bf(&s, P1, &SERRA_ANGEL);
        let elves = bf(&s, P0, &GRIZZLY_BEARS);
        // The second target must be one I don't control.
        assert!(
            try_cast(
                &s,
                P0,
                &THROW_FROM_THE_SADDLE,
                vec![obj(me), obj(elves)],
                Payment::from_pool()
            )
            .is_err()
        );
        assert!(
            try_cast(
                &s,
                P0,
                &THROW_FROM_THE_SADDLE,
                vec![obj(theirs), obj(theirs)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &THROW_FROM_THE_SADDLE,
            vec![obj(me), obj(theirs)],
            Payment::from_pool(),
        ));
        (
            counters(&s, me),
            pt(&s, me),
            s.object(theirs).unwrap().damage,
        )
    };
    // A Mount gets a counter, a plain creature the +1/+1 until end of turn;
    // either way the damage is its new power.
    assert_eq!(run(&STUBBORN_BURROWFIEND), (1, (Some(3), Some(3)), 3));
    assert_eq!(run(&BEAR_CUB), (0, (Some(3), Some(3)), 3));
    assert_eq!(run(&LLANOWAR_ELVES), (0, (Some(2), Some(2)), 2));
}

/// Tumbleweed Rising: "Create an X/X green Elemental creature token, where X
/// is the greatest power among creatures you control."
#[test]
fn tumbleweed_rising_is_as_big_as_my_biggest_creature() {
    let run = |mine: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[TUMBLEWEED_RISING])
            .battlefield(P0, mine)
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = settle(&resolve_top(&cast(
            &s,
            P0,
            &TUMBLEWEED_RISING,
            vec![],
            Payment::from_pool(),
        )));
        s.find_on_battlefield_named(P0, "Elemental Token")
            .map(|id| pt(&s, id))
    };
    assert_eq!(run(&[BEAR_CUB, SERRA_ANGEL]), Some((Some(4), Some(4))));
    assert_eq!(run(&[BEAR_CUB]), Some((Some(2), Some(2))), "not their 4/4");
    assert_eq!(run(&[]), None, "a 0/0 dies");
}

/// Voracious Varmint: "Vigilance. {1}, Sacrifice this creature: Destroy
/// target artifact or enchantment."
#[test]
fn voracious_varmint_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[VORACIOUS_VARMINT, GRIZZLY_BEARS])
        .battlefield(P1, &[GOLD_PAN, FOREST, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let varmint = bf(&s, P0, &VORACIOUS_VARMINT);
    assert!(s.has_keyword(varmint, Keyword::Vigilance));
    let pan = bf(&s, P1, &GOLD_PAN);
    let i = ability_index(&s, varmint, "Destroy target artifact");
    for illegal in [bf(&s, P1, &FOREST), bf(&s, P1, &LLANOWAR_ELVES)] {
        assert!(activate(&s, P0, varmint, i, vec![obj(illegal)], Payment::from_pool()).is_err());
    }
    let s =
        resolve_top(&activate(&s, P0, varmint, i, vec![obj(pan)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &GOLD_PAN).is_none());
    assert!(
        s.find_on_battlefield(P0, &VORACIOUS_VARMINT).is_none(),
        "sacrificed"
    );
}

/// Casts a spree spell from P0's hand with the chosen modes (indices) and
/// the targets of those modes in order, paying from the pool.
fn spree_cast(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

fn bolt_the_opponent(s: &GameState) -> GameState {
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
}

/// Dance of the Tumbleweeds: "+ {1} — Search your library for a basic land
/// card or a Desert card, put it onto the battlefield, then shuffle. + {3}
/// — Create an X/X green Elemental creature token, where X is the number of
/// lands you control." Both: {1}{G} + {1} + {3}; the fetched land counts.
#[test]
fn dance_of_the_tumbleweeds_fetches_a_land_and_makes_an_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[DANCE_OF_THE_TUMBLEWEEDS])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SANDSTORM_VERGE, ISLAND])
        .mana(P0, ManaType::Green, 6)
        .build();
    let verge = find_in_library(&s, P0, &SANDSTORM_VERGE).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = spree_cast(&s, &DANCE_OF_THE_TUMBLEWEEDS, vec![0, 1], vec![]);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let candidates = card_candidates(&s);
    assert!(!candidates.contains(&bears), "not a creature card");
    assert_eq!(candidates.len(), 3, "two basics and a Desert");
    let s = choose(&s, P0, vec![verge]);
    let verge = bf(&s, P0, &SANDSTORM_VERGE);
    assert!(!s.object(verge).unwrap().tapped, "untapped");
    let elemental = s
        .battlefield
        .iter()
        .copied()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Elemental Token")
        })
        .expect("an Elemental token");
    assert_eq!(pt(&s, elemental), (Some(4), Some(4)), "four lands");
    assert_eq!(
        s.characteristics(elemental).unwrap().colors,
        vec![Color::Green]
    );
}

/// Dance of the Tumbleweeds's token mode alone counts only your lands.
#[test]
fn dance_of_the_tumbleweeds_counts_only_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[DANCE_OF_THE_TUMBLEWEEDS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&spree_cast(&s, &DANCE_OF_THE_TUMBLEWEEDS, vec![1], vec![]));
    let elemental = s
        .battlefield
        .iter()
        .copied()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Elemental Token")
        })
        .unwrap();
    assert_eq!(pt(&s, elemental), (Some(2), Some(2)));
}

/// Freestrider Lookout: "Whenever you commit a crime, look at the top five
/// cards of your library. You may put a land card from among them onto the
/// battlefield tapped. Put the rest on the bottom of your library in a
/// random order. This ability triggers only once each turn."
#[test]
fn freestrider_lookout_puts_a_land_onto_the_battlefield_on_a_crime() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[FREESTRIDER_LOOKOUT])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    FOREST,
                    ISLAND,
                    SAVANNAH_LIONS,
                    SERRA_ANGEL,
                    SWAMP,
                ],
            )
            .build()
    };
    let s = build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = resolve_top(&bolt_the_opponent(&s));
    let candidates = card_candidates(&s);
    assert_eq!(candidates.len(), 2, "only the lands among the top five");
    assert!(
        !candidates.contains(&swamp),
        "the sixth card isn't looked at"
    );
    let s = choose(&s, P0, vec![forest]);
    let land = bf(&s, P0, &FOREST);
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(
        s.player(P0).library[0],
        swamp,
        "the rest went to the bottom"
    );
    // Once each turn.
    let s = resolve_everything(&bolt_the_opponent(&s));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 5);
    // Declining puts everything on the bottom.
    let s = resolve_top(&bolt_the_opponent(&build()));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).library.len(), 6);
    assert_eq!(s.player(P0).library[0], swamp);
}

fn resolve_everything(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Hardbristle Bandit: "{T}: Add one mana of any color. Whenever you commit
/// a crime, untap this creature. This ability triggers only once each
/// turn."
#[test]
fn hardbristle_bandit_untaps_on_a_crime_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HARDBRISTLE_BANDIT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bandit = bf(&s, P0, &HARDBRISTLE_BANDIT);
    let mana = s
        .characteristics(bandit)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let tap = |s: &GameState| {
        activate_for_mana(s, P0, bandit, mana, Payment::default(), ManaType::Blue).unwrap()
    };
    let s = tap(&s);
    assert!(s.object(bandit).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 3, "one more mana");
    // A crime untaps it.
    let s = resolve_everything(&bolt_the_opponent(&s));
    assert!(!s.object(bandit).unwrap().tapped);
    // The second crime this turn doesn't.
    let s = tap(&s);
    let s = resolve_everything(&bolt_the_opponent(&s));
    assert!(s.object(bandit).unwrap().tapped);
}

/// Smuggler's Surprise: "+ {2} — Mill four cards. You may put up to two
/// creature and/or land cards from among the milled cards into your hand."
/// ({G} + {2}); the fifth card isn't milled and a noncreature, nonland card
/// isn't eligible.
#[test]
fn smugglers_surprise_mills_four_and_takes_two_creatures_or_lands() {
    let s = Scenario::new()
        .hand(P0, &[SMUGGLERS_SURPRISE])
        .library(
            P0,
            &[GRIZZLY_BEARS, FOREST, SHOCK, SAVANNAH_LIONS, SERRA_ANGEL],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&spree_cast(&s, &SMUGGLERS_SURPRISE, vec![0], vec![]));
    assert_eq!(s.player(P0).graveyard.len(), 4, "four milled");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let candidates = card_candidates(&s);
    assert_eq!(candidates.len(), 3, "bears, forest, lions");
    let s = choose(&s, P0, vec![bears, forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

/// Smuggler's Surprise: "+ {4}{G} — You may put up to two creature cards
/// from your hand onto the battlefield." ({G} + {4}{G})
#[test]
fn smugglers_surprise_puts_creatures_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                SMUGGLERS_SURPRISE,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                SERRA_ANGEL,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = spree_cast(&s, &SMUGGLERS_SURPRISE, vec![1], vec![]);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![bears, angel]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "not a creature");
}

/// Smuggler's Surprise: "+ {1} — Creatures you control with power 4 or
/// greater gain hexproof and indestructible until end of turn." Only those
/// with power 4 or more as it resolves, and only yours.
#[test]
fn smugglers_surprise_protects_the_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SMUGGLERS_SURPRISE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&spree_cast(&s, &SMUGGLERS_SURPRISE, vec![2], vec![]));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Hexproof));
    assert!(s.has_keyword(angel, Keyword::Indestructible));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
    let theirs = bf(&s, P1, &SERRA_ANGEL);
    assert!(!s.has_keyword(theirs, Keyword::Indestructible));
}

/// Trash the Town: "+ {2} — Put two +1/+1 counters on target creature. +
/// {1} — Target creature gains trample until end of turn." ({G} + {2} +
/// {1})
#[test]
fn trash_the_town_counters_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[TRASH_THE_TOWN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = spree_cast(
        &s,
        &TRASH_THE_TOWN,
        vec![0, 1],
        vec![obj(bears), obj(lions)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bears), 2);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    assert!(s.has_keyword(lions, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Trample));
}

/// Trash the Town: "+ {1} — Until end of turn, target creature gains
/// 'Whenever this creature deals combat damage to a player, draw two
/// cards.'" ({G} + {1})
#[test]
fn trash_the_town_gives_a_creature_a_draw_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TRASH_THE_TOWN])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&spree_cast(&s, &TRASH_THE_TOWN, vec![2], vec![obj(bears)]));
    let s = hit_unblocked(&s, bears);
    let s = resolve_everything(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew two cards");
    assert_eq!(s.player(P1).life, 18);
}
