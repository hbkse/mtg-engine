//! Behaviour tests for the red Zendikar (ZEN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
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

fn kicked() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Chandra Ablaze +1: discard a card; if it was red, 4 damage to the
/// target chosen on activation. A nonred discard or an empty hand deals no
/// damage.
#[test]
fn chandra_ablaze_plus_one_needs_a_red_discard() {
    let setup = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[CHANDRA_ABLAZE])
            .hand(P0, hand)
            .build()
    };
    let go = |hand: &[OracleId], pick: &OracleId| {
        let s = setup(hand);
        let c = bf(&s, P0, &CHANDRA_ABLAZE);
        let t =
            settle(&activate(&s, P0, c, 0, vec![Target::Player(P1)], Payment::default()).unwrap());
        let t = if t.pending.is_some() {
            let card = t.find_in_hand(P0, pick).unwrap();
            settle(&choose(&t, P0, vec![card]))
        } else {
            t
        };
        (t.player(P1).life, t.player(P0).hand.len())
    };
    assert_eq!(go(&[LIGHTNING_BOLT, FOREST], &LIGHTNING_BOLT), (16, 1));
    assert_eq!(go(&[LIGHTNING_BOLT, FOREST], &FOREST), (20, 1));
    // A single card is discarded at once.
    assert_eq!(go(&[LIGHTNING_BOLT], &LIGHTNING_BOLT), (16, 0));
    // An empty hand: nothing happens, loyalty is still gained.
    assert_eq!(go(&[], &LIGHTNING_BOLT), (20, 0));
    let s = setup(&[]);
    let c = bf(&s, P0, &CHANDRA_ABLAZE);
    let t = settle(&activate(&s, P0, c, 0, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(t.object(c).unwrap().counter(&CounterKind::Loyalty), 6);
}

/// Chandra Ablaze -2: each player discards their hand, then draws three.
#[test]
fn chandra_ablaze_minus_two_wheels_both_hands() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_ABLAZE])
        .hand(P0, &[FOREST])
        .hand(P1, &[ISLAND, SWAMP])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let c = bf(&s, P0, &CHANDRA_ABLAZE);
    let mut t = activate(&s, P0, c, 1, vec![], Payment::default()).unwrap();
    for _ in 0..6 {
        t = match t.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { count, .. },
                ..
            }) => {
                let hand: Vec<ObjectId> =
                    t.player(player).hand.iter().copied().take(count).collect();
                choose(&t, player, hand)
            }
            None if !t.stack.is_empty() => resolve_top(&t),
            _ => break,
        };
    }
    assert_eq!(t.player(P0).hand.len(), 3);
    assert_eq!(t.player(P1).hand.len(), 3);
    assert!(t.find_in_graveyard(P0, &FOREST).is_some());
    assert!(t.find_in_graveyard(P1, &ISLAND).is_some());
    assert!(t.find_in_graveyard(P1, &SWAMP).is_some());
    assert_eq!(t.object(c).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// Chandra Ablaze -7: cast red instant and sorcery cards from your graveyard
/// free (a nonred one isn't offered).
#[test]
fn chandra_ablaze_minus_seven_casts_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_ABLAZE])
        .counters(P0, &CHANDRA_ABLAZE, CounterKind::Loyalty, 2)
        .graveyard(P0, &[LIGHTNING_BOLT, GIANT_GROWTH, GRIZZLY_BEARS])
        .build();
    let c = bf(&s, P0, &CHANDRA_ABLAZE);
    let t = settle(&activate(&s, P0, c, 2, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the cast choice, got {:?}", t.pending);
    };
    let bolt = t.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert_eq!(cards, vec![bolt]);
    let t = cast_from(&t, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let t = settle(&t);
    let t = if t.pending.is_some() {
        option(&t, P0, 0)
    } else {
        t
    };
    let t = settle(&t);
    assert_eq!(t.player(P1).life, 17);
}

/// Electropotence: when a creature you control enters you may pay {2}{R};
/// that creature deals damage equal to its power to the chosen target.
#[test]
fn electropotence_shoots_with_the_new_creature() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[ELECTROPOTENCE])
            .hand(P0, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let t = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
        let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
        let t = resolve_top(&t);
        let t = pay(&t, P0, pay_it.then(Payment::from_pool));
        let t = settle(&t);
        assert_eq!(t.player(P1).life, if pay_it { 17 } else { 20 });
    }
}

/// Elemental Appeal: a 7/1 trample, haste Elemental exiled at the next end
/// step; kicked, +7/+0 (not a 14/1 token).
#[test]
fn elemental_appeal_makes_a_fleeting_elemental() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[ELEMENTAL_APPEAL])
            .mana(P0, ManaType::Red, 4)
            .mana(P0, ManaType::Colorless, 5)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let token = |s: &GameState| {
        s.permanents()
            .find(|o| o.card.name == "Elemental Token" && o.controller == P0)
            .map(|o| o.id)
            .expect("an Elemental token")
    };
    let t = resolve_top(&cast(
        &setup(),
        P0,
        &ELEMENTAL_APPEAL,
        vec![],
        Payment::from_pool(),
    ));
    let e = token(&t);
    assert_eq!((t.power(e), t.toughness(e)), (Some(7), Some(1)));
    assert!(t.has_keyword(e, Keyword::Trample) && t.has_keyword(e, Keyword::Haste));
    let end = advance_until(&t, |s| s.turn.step == Step::End);
    let end = settle(&end);
    assert!(end.permanents().all(|o| o.card.name != "Elemental Token"));
    assert!(!exiled_owned_by(&end, P0).is_empty() || end.object(e).is_none());
    let t = resolve_top(&cast(&setup(), P0, &ELEMENTAL_APPEAL, vec![], kicked()));
    let e = token(&t);
    assert_eq!((t.power(e), t.toughness(e)), (Some(14), Some(1)));
}

/// Geyser Glider: landfall gives flying until end of turn.
#[test]
fn geyser_glider_flies_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[GEYSER_GLIDER])
        .hand(P0, &[MOUNTAIN])
        .build();
    let g = bf(&s, P0, &GEYSER_GLIDER);
    assert!(!s.has_keyword(g, Keyword::Flying));
    let t = settle(&play_land(&s, P0, &MOUNTAIN));
    assert!(t.has_keyword(g, Keyword::Flying));
    assert_eq!((t.power(g), t.toughness(g)), (Some(4), Some(4)));
}

/// Goblin Bushwhacker: kicked, your creatures get +1/+0 and haste (the ones
/// there as it resolves, itself included); unkicked has no trigger.
#[test]
fn goblin_bushwhacker_kicked_hastes_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GOBLIN_BUSHWHACKER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = settle(&cast(&s, P0, &GOBLIN_BUSHWHACKER, vec![], kicked()));
    let b = bf(&t, P0, &GOBLIN_BUSHWHACKER);
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(2)));
    assert!(t.has_keyword(bears, Keyword::Haste));
    assert_eq!(t.power(b), Some(2));
    assert!(t.has_keyword(b, Keyword::Haste));
    assert_eq!(t.power(giant), Some(3));
    assert!(!t.has_keyword(giant, Keyword::Haste));
    let t = settle(&cast(
        &s,
        P0,
        &GOBLIN_BUSHWHACKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(t.power(bears), Some(2));
    assert!(!t.has_keyword(bears, Keyword::Haste));
}

/// Goblin Guide: haste; when it attacks the defending player reveals their
/// top card and takes it into hand if it's a land.
#[test]
fn goblin_guide_gives_the_defender_lands() {
    let run = |top: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GOBLIN_GUIDE])
            .library(P1, &[top, GRIZZLY_BEARS, FOREST])
            .unknown_library(P0, 10)
            .build();
        let g = bf(&s, P0, &GOBLIN_GUIDE);
        assert!(s.has_keyword(g, Keyword::Haste));
        let t = settle(&attack(&s, P0, &[g], P1));
        (t.player(P1).hand.len(), t.player(P1).library.len())
    };
    assert_eq!(run(FOREST), (1, 2));
    // A nonland card stays on top.
    assert_eq!(run(HILL_GIANT), (0, 3));
}

/// Goblin Ruinblaster: haste; kicked, destroys a nonbasic land only.
#[test]
fn goblin_ruinblaster_kicked_destroys_a_nonbasic_land() {
    let s = Scenario::new()
        .battlefield(P1, &[PLATEAU, FOREST])
        .hand(P0, &[GOBLIN_RUINBLASTER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let plateau = bf(&s, P1, &PLATEAU);
    let forest = bf(&s, P1, &FOREST);
    let t = resolve_top(&cast(&s, P0, &GOBLIN_RUINBLASTER, vec![], kicked()));
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(plateau)]));
    assert!(t.find_on_battlefield(P1, &PLATEAU).is_none());
    assert!(t.find_on_battlefield(P1, &FOREST).is_some());
    let r = bf(&t, P0, &GOBLIN_RUINBLASTER);
    assert!(t.has_keyword(r, Keyword::Haste));
    let t = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_RUINBLASTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert!(t.find_on_battlefield(P1, &PLATEAU).is_some());
}

/// Hellfire Mongrel: at each opponent's upkeep, 2 damage if they have two or
/// fewer cards in hand.
#[test]
fn hellfire_mongrel_punishes_small_hands() {
    for (hand, life) in [(2usize, 18), (3, 20)] {
        let cards = [FOREST, ISLAND, SWAMP];
        let s = Scenario::new()
            .battlefield(P0, &[HELLFIRE_MONGREL])
            .hand(P1, &cards[..hand])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let t = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep
        });
        let t = settle(&t);
        // P1 drew for the turn only after the upkeep.
        assert_eq!(t.player(P1).life, life, "{hand} cards");
    }
}

/// Hellkite Charger: flying, haste; attacking, you may pay {5}{R}{R} to
/// untap the attackers and get an additional combat phase.
#[test]
fn hellkite_charger_extra_combat() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HELLKITE_CHARGER])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 5)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let c = bf(&s, P0, &HELLKITE_CHARGER);
        assert!(s.has_keyword(c, Keyword::Flying) && s.has_keyword(c, Keyword::Haste));
        let t = attack(&s, P0, &[c], P1);
        let t = resolve_top(&t);
        let t = pay(&t, P0, pay_it.then(Payment::from_pool));
        let t = settle(&t);
        assert_eq!(t.object(c).unwrap().tapped, !pay_it);
        // Count the beginnings of combat from here to the second main phase.
        let mut combats = 0;
        let mut t = t;
        for _ in 0..60 {
            if t.turn.step == Step::EndOfCombat {
                combats += 1;
            }
            if t.turn.step == Step::End {
                break;
            }
            t = match t.pending.clone() {
                None => act(&t, GameAction::pass(t.priority.unwrap())),
                Some(Decision::DeclareAttackers { player }) => {
                    act(&t, GameAction::declare_attackers(player, vec![]).build())
                }
                Some(Decision::DeclareBlockers { player, .. }) => {
                    act(&t, GameAction::declare_blockers(player, vec![]).build())
                }
                Some(other) => panic!("unexpected {other:?}"),
            };
        }
        (combats, t.player(P1).life)
    };
    let (with, _) = run(true);
    let (without, _) = run(false);
    assert!(with > without, "extra combat: {with} vs {without}");
}

/// Highland Berserker: whenever it or another Ally enters you may give your
/// Allies first strike (not non-Allies).
#[test]
fn highland_berserker_grants_first_strike_to_allies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, UMARA_RAPTOR])
        .hand(P0, &[HIGHLAND_BERSERKER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let raptor = bf(&s, P0, &UMARA_RAPTOR);
    let t = settle(&cast(
        &s,
        P0,
        &HIGHLAND_BERSERKER,
        vec![],
        Payment::from_pool(),
    ));
    // Answer the Raptor's counter "no" and the Berserker's "yes", whichever
    // is asked first.
    let mut t = t;
    for _ in 0..4 {
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { text, .. },
            player,
            ..
        }) = t.pending.clone()
        {
            let yes = text.as_deref().is_some_and(|x| x.contains("first strike"));
            t = settle(&option(&t, player, usize::from(yes)));
        }
    }
    let berserker = bf(&t, P0, &HIGHLAND_BERSERKER);
    assert!(t.has_keyword(berserker, Keyword::FirstStrike));
    assert!(t.has_keyword(raptor, Keyword::FirstStrike));
    assert!(!t.has_keyword(bears, Keyword::FirstStrike));
}

/// Inferno Trap: {R} instead only if two or more different creatures dealt
/// you damage this turn; 4 damage to target creature.
#[test]
fn inferno_trap_needs_two_damaging_creatures() {
    let setup = |attackers: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, attackers)
            .battlefield(P1, &[HILL_GIANT])
            .battlefield(P0, &[MOUNTAIN])
            .hand(P0, &[INFERNO_TRAP])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let ids: Vec<ObjectId> = s
            .permanents()
            .filter(|o| {
                attackers
                    .iter()
                    .any(|a| o.card.oracle_id.as_ref() == Some(a))
            })
            .map(|o| o.id)
            .collect();
        let s = attack(&s, P1, &ids, P0);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        act(&s, GameAction::pass(P1))
    };
    let alt = |s: &GameState| Payment {
        mana_sources: vec![ManaSource::new(bf(s, P0, &MOUNTAIN), 0, None)],
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let s = setup(&[GRIZZLY_BEARS]);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_cast(&s, P0, &INFERNO_TRAP, vec![Target::Object(giant)], alt(&s)).is_err());
    let s = setup(&[GRIZZLY_BEARS, SAVANNAH_LIONS]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = settle(
        &try_cast(&s, P0, &INFERNO_TRAP, vec![Target::Object(giant)], alt(&s))
            .expect("two creatures dealt damage"),
    );
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Kazuul Warlord: a +1/+1 counter on each Ally creature you control when it
/// or another Ally enters (non-Allies get none).
#[test]
fn kazuul_warlord_pumps_every_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[ONDU_CLERIC, GRIZZLY_BEARS])
        .hand(P0, &[KAZUUL_WARLORD])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let cleric = bf(&s, P0, &ONDU_CLERIC);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut t = settle(&cast(&s, P0, &KAZUUL_WARLORD, vec![], Payment::from_pool()));
    for _ in 0..6 {
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { text, .. },
            player,
            ..
        }) = t.pending.clone()
        {
            // Decline the Cleric's life gain, take the counters.
            let yes = text.as_deref().is_some_and(|x| x.contains("+1/+1"));
            t = settle(&option(&t, player, usize::from(yes)));
        }
    }
    let warlord = bf(&t, P0, &KAZUUL_WARLORD);
    let counters = |id| t.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(warlord), 1);
    assert_eq!(counters(cleric), 1);
    assert_eq!(counters(bears), 0);
}

/// Lavaball Trap: {3}{R}{R} instead if an opponent had two or more lands
/// enter this turn; destroys two target lands and deals 4 damage to each
/// creature.
#[test]
fn lavaball_trap_burns_the_board() {
    let setup = |both: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
            .battlefield(P1, &[ISLAND])
            .hand(P1, &[PLAINS, KOR_CARTOGRAPHER])
            .library(P1, &[PLAINS])
            .hand(P0, &[LAVABALL_TRAP])
            .mana(P1, ManaType::White, 1)
            .mana(P1, ManaType::Colorless, 3)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = play_land(&s, P1, &PLAINS);
        let s = if both {
            let mut t = resolve_top(&cast(
                &s,
                P1,
                &KOR_CARTOGRAPHER,
                vec![],
                Payment::from_pool(),
            ));
            t = resolve_top(&t);
            t = option(&t, P1, 1);
            if let Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) = t.pending.clone()
            {
                t = choose(&t, P1, candidates);
            }
            t
        } else {
            s
        };
        act(&s, GameAction::pass(P1))
    };
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = setup(false);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name != "Island")
        .map(|o| o.id)
        .collect();
    assert!(!lands.is_empty());
    let island = bf(&s, P1, &ISLAND);
    let plains = lands[0];
    assert!(
        try_cast(
            &s,
            P0,
            &LAVABALL_TRAP,
            vec![Target::Object(island), Target::Object(plains)],
            alt.clone()
        )
        .is_err()
    );
    let s = setup(true);
    let island = bf(&s, P1, &ISLAND);
    let plains = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Plains")
        .map(|o| o.id)
        .unwrap();
    let t = settle(
        &try_cast(
            &s,
            P0,
            &LAVABALL_TRAP,
            vec![Target::Object(island), Target::Object(plains)],
            alt,
        )
        .expect("two lands entered"),
    );
    assert!(t.find_on_battlefield(P1, &ISLAND).is_none());
    // 4 damage to each creature, ours included: the 3/3 and 2/2 die.
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
}

/// Magma Rift: sacrifice a land as an additional cost; 5 damage to a
/// creature.
#[test]
fn magma_rift_sacrifices_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MAGMA_RIFT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let forest = bf(&s, P0, &FOREST);
    // No sacrifice named: refused.
    assert!(
        try_cast(
            &s,
            P0,
            &MAGMA_RIFT,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(&cast(
        &s,
        P0,
        &MAGMA_RIFT,
        vec![Target::Object(giant)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(forest)],
            ..Payment::from_pool()
        },
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_on_battlefield(P0, &FOREST).is_none());
    assert!(t.find_in_graveyard(P0, &FOREST).is_some());
}

/// Molten Ravager: a 0/4 that gets +1/+0 for each {R}.
#[test]
fn molten_ravager_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLTEN_RAVAGER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let m = bf(&s, P0, &MOLTEN_RAVAGER);
    assert_eq!((s.power(m), s.toughness(m)), (Some(0), Some(4)));
    let i = ability_index(&s, m, "+1/+0");
    let mut t = s;
    for _ in 0..3 {
        t = resolve_top(&activate(&t, P0, m, i, vec![], Payment::from_pool()).unwrap());
    }
    assert_eq!((t.power(m), t.toughness(m)), (Some(3), Some(4)));
}

// ----- Rulings ---------------------------------------------------------------

/// Goblin Guide (ruling): attacking a planeswalker, its controller is the
/// defending player who reveals.
#[test]
fn zra_goblin_guide_attacking_a_planeswalker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_GUIDE])
        .battlefield(P1, &[CHANDRA_ABLAZE])
        .library(P1, &[FOREST, HILL_GIANT])
        .unknown_library(P0, 10)
        .build();
    let g = bf(&s, P0, &GOBLIN_GUIDE);
    let chandra = bf(&s, P1, &CHANDRA_ABLAZE);
    let t = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: g,
                target: AttackTarget::Planeswalker(chandra),
            }],
        )
        .build(),
    );
    let t = settle(&t);
    assert!(t.find_in_hand(P1, &FOREST).is_some());
}

/// Hellkite Charger (rule 500.8; rulings): each payment adds exactly one
/// combat phase directly after this one, with no main phase between; the
/// Charger attacks again in it and may pay again. With `payments`
/// payments, the turn has 1 + `payments` combat phases and one postcombat
/// main phase.
#[test]
fn zra_hellkite_charger_adds_one_combat_phase_per_payment() {
    let run = |payments: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HELLKITE_CHARGER])
            .battlefield(P0, &[MOUNTAIN; 14])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let c = bf(&s, P0, &HELLKITE_CHARGER);
        let mut left = payments;
        let mut combats = 1;
        let mut mains = 0;
        let mut t = attack(&s, P0, &[c], P1);
        let mut step = t.turn.step;
        for _ in 0..200 {
            if t.turn.step != step {
                step = t.turn.step;
                match step {
                    Step::BeginningOfCombat => combats += 1,
                    Step::PostcombatMain => mains += 1,
                    _ => {}
                }
            }
            if step == Step::End {
                break;
            }
            t = match t.pending.clone() {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => {
                    let payment = (left > 0).then(|| {
                        left -= 1;
                        let lands: Vec<ObjectId> = t
                            .permanents()
                            .filter(|o| o.controller == P0 && o.card.is_land() && !o.tapped)
                            .take(7)
                            .map(|o| o.id)
                            .collect();
                        Payment::tap(&lands)
                    });
                    pay(&t, P0, payment)
                }
                Some(Decision::DeclareAttackers { player }) => {
                    let untapped = !t.object(c).unwrap().tapped;
                    if untapped {
                        attack(&t, player, &[c], P1)
                    } else {
                        act(&t, GameAction::declare_attackers(player, vec![]).build())
                    }
                }
                Some(Decision::DeclareBlockers { player, .. }) => {
                    act(&t, GameAction::declare_blockers(player, vec![]).build())
                }
                Some(other) => panic!("unexpected {other:?}"),
                None => act(&t, GameAction::pass(t.priority.unwrap())),
            };
        }
        (combats, mains, t.player(P1).life)
    };
    assert_eq!(run(0), (1, 1, 15));
    assert_eq!(run(1), (2, 1, 10), "one extra combat, then the main phase");
    assert_eq!(run(2), (3, 1, 5), "paid again in the second combat");
}

// ----- Murasa Pyromancer to Zektar Shrine Expedition -----

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::Named(name.into()))
        .copied()
        .unwrap_or(0)
}

fn quest_counters(n: u32) -> (CounterKind, u32) {
    (CounterKind::Named("quest".into()), n)
}

/// Murasa Pyromancer: when it or another Ally enters, it may deal damage equal
/// to the number of Allies you control to target creature.
#[test]
fn murasa_pyromancer_hits_for_each_ally() {
    for (answer, dies) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[TUKTUK_GRUNTS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[MURASA_PYROMANCER])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &MURASA_PYROMANCER,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(
            s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
            dies,
            "two Allies: 2 damage"
        );
    }
}

/// Obsidian Fireheart: a blaze counter on a land makes it burn its controller
/// each upkeep, even after the Fireheart is gone; a land with one isn't a target.
#[test]
fn obsidian_fireheart_sets_lands_on_fire() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSIDIAN_FIREHEART, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Red, 5)
        .build();
    let fireheart = on_battlefield(&s, P0, &OBSIDIAN_FIREHEART);
    let forest = on_battlefield(&s, P0, &FOREST);
    let i = ability_index(&s, fireheart, "blaze counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            fireheart,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, forest, "blaze"), 1);
    assert!(
        activate(
            &s,
            P0,
            fireheart,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "already has a blaze counter"
    );
    // The Fireheart dies; the land keeps burning.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(fireheart)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
}

/// Plated Geopede: first strike; landfall +2/+2.
#[test]
fn plated_geopede_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[PLATED_GEOPEDE])
        .hand(P0, &[FOREST])
        .build();
    let geopede = on_battlefield(&s, P0, &PLATED_GEOPEDE);
    assert!(s.has_keyword(geopede, Keyword::FirstStrike));
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!((s.power(geopede), s.toughness(geopede)), (Some(3), Some(3)));
}

/// Punishing Fire: 2 damage to any target; from the graveyard, whenever an
/// opponent gains life, pay {R} to return it.
#[test]
fn punishing_fire_returns_when_an_opponent_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[PUNISHING_FIRE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUNISHING_FIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);

    for (pays, back) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .graveyard(P0, &[PUNISHING_FIRE])
            .hand(P1, &[HEALING_SALVE])
            .mana(P1, ManaType::White, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let id = s.find_in_hand(P1, &HEALING_SALVE).unwrap();
        let s = apply(
            &s,
            GameAction::cast(P1, id)
                .mode(0)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let s = resolve_top(&s);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pays.then(Payment::from_pool));
        assert_eq!(s.find_in_hand(P0, &PUNISHING_FIRE).is_some(), back);
    }
}

/// Pyromancer Ascension: a quest counter for casting an instant or sorcery with
/// the same name as a card in your graveyard; with two counters, copy spells.
#[test]
fn pyromancer_ascension_counts_and_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCER_ASCENSION])
        .graveyard(P0, &[SHOCK])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ascension = on_battlefield(&s, P0, &PYROMANCER_ASCENSION);
    // A Bolt has no namesake in the graveyard.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
    let s = resolve_top(&s);
    // The Shock does.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, ascension, "quest"), 1);

    // Two counters: copy the spell.
    let (kind, n) = quest_counters(2);
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCER_ASCENSION])
        .counters(P0, &PYROMANCER_ASCENSION, kind, n)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "the spell and its copy");
}

/// Quest for Pure Flame: counters for damage to opponents; four and a sacrifice
/// double all your damage this turn.
#[test]
fn quest_for_pure_flame_doubles_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_PURE_FLAME])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let quest = on_battlefield(&s, P0, &QUEST_FOR_PURE_FLAME);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, quest, "quest"), 1);

    let (kind, n) = quest_counters(4);
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_PURE_FLAME])
        .counters(P0, &QUEST_FOR_PURE_FLAME, kind, n)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let quest = on_battlefield(&s, P0, &QUEST_FOR_PURE_FLAME);
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, quest, "double that damage");
    let s = resolve_top(&activate(&s, P0, quest, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &QUEST_FOR_PURE_FLAME).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "2 doubled to 4 kills a 3/3"
    );
}

/// Ruinous Minotaur: damaging an opponent makes you sacrifice a land.
#[test]
fn ruinous_minotaur_sacrifices_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[RUINOUS_MINOTAUR, FOREST, MOUNTAIN])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let minotaur = on_battlefield(&s, P0, &RUINOUS_MINOTAUR);
    let mountain = on_battlefield(&s, P0, &MOUNTAIN);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[minotaur], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve_top(&s);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { .. },
            ..
        }) => choose(&s, P0, vec![mountain]),
        _ => s,
    };
    assert_eq!(s.player(P1).life, 15);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Runeflare Trap: {R} if an opponent drew three or more cards this turn; damage
/// equal to the cards in the target player's hand.
#[test]
fn runeflare_trap_is_cheap_after_three_draws() {
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let setup = |draw: bool| {
        let mut sc = Scenario::new()
            .active_player(P1)
            .hand(P0, &[RUNEFLARE_TRAP])
            .library(P1, &[FOREST; 8])
            .mana(P0, ManaType::Red, 1);
        if draw {
            sc = sc.hand(P1, &[ANCESTRAL_RECALL]).mana(P1, ManaType::Blue, 1);
        }
        sc.build()
    };
    let s = setup(true);
    let s = resolve_top(&cast(
        &s,
        P1,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &RUNEFLARE_TRAP).unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![Target::Player(P1)], alt.clone()).unwrap());
    assert_eq!(s.player(P1).life, 17, "three cards in hand");

    let s = setup(false);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &RUNEFLARE_TRAP).unwrap();
    assert!(cast_from(&s, P0, id, vec![Target::Player(P1)], alt).is_err());
}

/// Seismic Shudder: 1 damage to each creature without flying.
#[test]
fn seismic_shudder_skips_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[SEISMIC_SHUDDER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEISMIC_SHUDDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(on_battlefield(&s, P0, &GRIZZLY_BEARS))
            .unwrap()
            .damage,
        1
    );
    assert_eq!(
        s.object(on_battlefield(&s, P1, &HILL_GIANT))
            .unwrap()
            .damage,
        1
    );
    assert_eq!(
        s.object(on_battlefield(&s, P1, &SERRA_ANGEL))
            .unwrap()
            .damage,
        0
    );
}

/// Shatterskull Giant: a 4/3 with no abilities.
#[test]
fn shatterskull_giant_is_a_four_three() {
    let s = Scenario::new()
        .battlefield(P0, &[SHATTERSKULL_GIANT])
        .build();
    let id = on_battlefield(&s, P0, &SHATTERSKULL_GIANT);
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(3)));
}

/// Spire Barrage: damage equal to the Mountains you control.
#[test]
fn spire_barrage_counts_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[SPIRE_BARRAGE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIRE_BARRAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Torch Slinger: kicked, it deals 2 damage to target creature when it enters.
#[test]
fn torch_slinger_needs_kicker() {
    let setup = || {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[TORCH_SLINGER])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = setup();
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &TORCH_SLINGER, vec![], kicked));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    let s = setup();
    let s = resolve_top(&cast(&s, P0, &TORCH_SLINGER, vec![], Payment::from_pool()));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Tuktuk Grunts: haste; a +1/+1 counter (optional) when it or another Ally enters.
#[test]
fn tuktuk_grunts_grow_with_allies() {
    let s = Scenario::new()
        .hand(P0, &[TUKTUK_GRUNTS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &TUKTUK_GRUNTS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let grunts = on_battlefield(&s, P0, &TUKTUK_GRUNTS);
    assert!(s.has_keyword(grunts, Keyword::Haste));
    assert_eq!((s.power(grunts), s.toughness(grunts)), (Some(3), Some(3)));
}

/// Unstable Footing: damage can't be prevented this turn; kicked, 5 damage to
/// target player or planeswalker.
#[test]
fn unstable_footing_stops_prevention_and_burns_when_kicked() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[UNSTABLE_FOOTING, LIGHTNING_BOLT])
        .hand(P1, &[SHIELDMATES_BLESSING])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::White, 1)
        .build();
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSTABLE_FOOTING,
        vec![],
        Payment::from_pool(),
    ));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHIELDMATES_BLESSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "not prevented"
    );

    let s = Scenario::new()
        .hand(P0, &[UNSTABLE_FOOTING])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSTABLE_FOOTING,
        vec![Target::Player(P1)],
        kicked,
    ));
    assert_eq!(s.player(P1).life, 15);
}

/// Warren Instigator: double strike; when it damages an opponent, you may put a
/// Goblin creature card from your hand onto the battlefield.
#[test]
fn warren_instigator_cheats_goblins_into_play() {
    let s = Scenario::new()
        .battlefield(P0, &[WARREN_INSTIGATOR])
        .hand(P0, &[RAGING_GOBLIN, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let instigator = on_battlefield(&s, P0, &WARREN_INSTIGATOR);
    assert!(s.has_keyword(instigator, Keyword::DoubleStrike));
    let goblin = s.find_in_hand(P0, &RAGING_GOBLIN).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[instigator], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![goblin]);
    assert!(!candidates.contains(&bears));
    let s = choose(&s, P0, vec![goblin]);
    assert!(s.find_on_battlefield(P0, &RAGING_GOBLIN).is_some());
}

/// Zektar Shrine Expedition: landfall quest counters; three and a sacrifice make
/// a 7/1 trample haste Elemental exiled at the next end step.
#[test]
fn zektar_shrine_expedition_makes_a_short_lived_elemental() {
    let (kind, n) = quest_counters(3);
    let s = Scenario::new()
        .battlefield(P0, &[ZEKTAR_SHRINE_EXPEDITION])
        .counters(P0, &ZEKTAR_SHRINE_EXPEDITION, kind, n)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let exp = on_battlefield(&s, P0, &ZEKTAR_SHRINE_EXPEDITION);
    let i = ability_index(&s, exp, "7/1");
    let s = resolve_top(&activate(&s, P0, exp, i, vec![], Payment::default()).unwrap());
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Elemental Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(7), Some(1)));
    assert!(s.has_keyword(token, Keyword::Trample));
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(
        s.permanents()
            .all(|o| !(o.controller == P0 && o.card.name == "Elemental Token"))
    );

    let s = Scenario::new()
        .battlefield(P0, &[ZEKTAR_SHRINE_EXPEDITION])
        .hand(P0, &[FOREST])
        .build();
    let exp = on_battlefield(&s, P0, &ZEKTAR_SHRINE_EXPEDITION);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, exp, "quest"), 1);
}

/// Obsidian Fireheart: the burning land damages the player who controls it when
/// its upkeep comes, so exchanging it away burns the new controller.
#[test]
fn obsidian_fireheart_burns_the_lands_current_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSIDIAN_FIREHEART, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[ROLE_REVERSAL])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let fireheart = on_battlefield(&s, P0, &OBSIDIAN_FIREHEART);
    let forest = on_battlefield(&s, P0, &FOREST);
    let mountain = on_battlefield(&s, P1, &MOUNTAIN);
    let i = ability_index(&s, fireheart, "blaze counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            fireheart,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROLE_REVERSAL,
        vec![Target::Object(forest), Target::Object(mountain)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(forest).unwrap().controller, P1);
    // P1's upkeep: the land (now P1's) deals the damage to P1.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Pyromancer Ascension: whether the second ability triggers is judged as the
/// spell is cast; a counter its first ability adds doesn't count for it.
#[test]
fn pyromancer_ascension_counts_counters_as_the_spell_is_cast() {
    let (kind, n) = quest_counters(1);
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCER_ASCENSION])
        .counters(P0, &PYROMANCER_ASCENSION, kind, n)
        .graveyard(P0, &[SHOCK])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ascension = on_battlefield(&s, P0, &PYROMANCER_ASCENSION);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "only the counter trigger and the spell");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, ascension, "quest"), 2);
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "no copy");
    assert_eq!(s.player(P1).life, 18, "one Shock only");
}

/// Warren Instigator: double strike makes its trigger happen twice, once for
/// each combat damage step.
#[test]
fn warren_instigator_triggers_for_each_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[WARREN_INSTIGATOR])
        .hand(P0, &[RAGING_GOBLIN, RAGING_GOBLIN])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let instigator = on_battlefield(&s, P0, &WARREN_INSTIGATOR);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[instigator], P1);
    let mut s = advance_until(&s, |s| s.player(P1).life < 20);
    for _ in 0..2 {
        s = resolve_top(&s);
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = s.pending.clone()
        {
            s = choose(&s, P0, candidates[..1].to_vec());
        }
        s = advance_until(&s, |s| {
            s.player(P1).life < 19 || s.turn.step == Step::EndOfCombat
        });
    }
    let goblins = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Raging Goblin")
        .count();
    assert_eq!(s.player(P1).life, 18, "two strikes of 1");
    assert_eq!(goblins, 2, "both Goblins came in");
}

/// Pyromancer Ascension: rule 603.2: "while this enchantment has two or more
/// quest counters on it" is only looked at as the spell is cast.
#[test]
fn pyromancer_ascension_copies_even_if_it_loses_its_counters() {
    let (kind, n) = quest_counters(2);
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCER_ASCENSION])
        .battlefield(P1, &[VAMPIRE_HEXMAGE])
        .counters(P0, &PYROMANCER_ASCENSION, kind, n)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ascension = on_battlefield(&s, P0, &PYROMANCER_ASCENSION);
    let hexmage = on_battlefield(&s, P1, &VAMPIRE_HEXMAGE);
    let face = vec![Target::Player(P1)];
    let s = cast(&s, P0, &SHOCK, face, Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let sacrifice = ability_index(&s, hexmage, "Sacrifice");
    let counters_off = vec![Target::Object(ascension)];
    let s = activate(&s, P1, hexmage, sacrifice, counters_off, Payment::default());
    let s = resolve_top(&s.unwrap());
    assert_eq!(counters(&s, ascension, "quest"), 0);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.stack.len(), 2, "the Shock and its copy");
}
