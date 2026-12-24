//! Behaviour tests for the black Future Sight (FUT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Stronghold Rats: "Shadow. Whenever this creature deals combat damage to
/// a player, each player discards a card." A creature without shadow can't
/// block it (rule 702.28b); unblocked, both players discard — its
/// controller too.
#[test]
fn stronghold_rats_has_shadow_and_makes_each_player_discard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STRONGHOLD_RATS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST])
        .build();
    let rats = s.find_on_battlefield(P0, &STRONGHOLD_RATS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[rats], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, rats)]).is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.player(P0).hand.is_empty());
    assert!(s.player(P1).hand.is_empty());
}

/// Frenzy Sliver: "All Sliver creatures have frenzy 1" (rule 702.68a): a
/// Sliver that attacks and isn't blocked gets +1/+0.
#[test]
fn frenzy_sliver_pumps_unblocked_slivers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FRENZY_SLIVER, FRENZY_SLIVER])
        .battlefield(P1, &[GIANT_SPIDER])
        .build();
    let slivers = s.find_all_on_battlefield(P0, &FRENZY_SLIVER);
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &slivers, P1));
    let s = block(&s, P1, spider, slivers[0]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // Two Frenzy Slivers: each Sliver has frenzy 1 twice.
    assert_eq!(s.player(P1).life, 17);
}

/// Bitter Ordeal: one permanent died this turn: one copy, two cards
/// exiled from the target's library.
#[test]
fn bitter_ordeal_gravestorm_copies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BITTER_ORDEAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let mut s = cast(
        &s,
        P0,
        &BITTER_ORDEAL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    for _ in 0..30 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            Some(_) => {
                let top = s.player(P1).library[0];
                choose(&s, P0, vec![top])
            }
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
}

/// Deepcavern Imp: "Flying, haste"; "Echo—Discard a card." Its echo is
/// paid by discarding; with an empty hand it's sacrificed.
#[test]
fn deepcavern_imp_echo_is_a_discard() {
    let s = Scenario::new()
        .hand(P0, &[DEEPCAVERN_IMP, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEEPCAVERN_IMP, vec![], Payment::from_pool()));
    let imp = s.find_on_battlefield(P0, &DEEPCAVERN_IMP).unwrap();
    assert!(s.has_keyword(imp, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert!(s.object(imp).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Street Wraith: "Cycling—Pay 2 life." No mana: 2 life and the card,
/// for a new card.
#[test]
fn street_wraith_cycles_for_two_life() {
    let s = Scenario::new()
        .hand(P0, &[STREET_WRAITH])
        .library(P0, &[FOREST])
        .build();
    let card = s.find_in_hand(P0, &STREET_WRAITH).unwrap();
    let index = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &STREET_WRAITH).is_some());
}

/// Fleshwrither: "Transfigure {1}{B}{B}": sacrificed, it finds a creature
/// card with mana value 4 (the Hill Giant, not the Grizzly Bears) and puts
/// it onto the battlefield; only as a sorcery.
#[test]
fn fleshwrither_transfigures_into_a_four_drop() {
    let s = Scenario::new()
        .battlefield(P0, &[FLESHWRITHER])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let me = s.find_on_battlefield(P0, &FLESHWRITHER).unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::from_pool()).unwrap());
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &FLESHWRITHER).is_some());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Augur of Skulls: "{1}{B}: Regenerate"; "Sacrifice this creature: Target
/// player discards two cards. Activate only during your upkeep."
#[test]
fn augur_of_skulls_makes_a_player_discard_in_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[AUGUR_OF_SKULLS])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let augur = bf(&s, P0, &AUGUR_OF_SKULLS);
    let i = ability_index(&s, augur, "discards two cards");
    assert!(
        activate(
            &s,
            P0,
            augur,
            i,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err(),
        "main phase"
    );
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let augur = bf(&s, P0, &AUGUR_OF_SKULLS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            augur,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    let picks: Vec<_> = s.player(P1).hand.iter().copied().take(2).collect();
    let s = choose(&s, P1, picks);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Cutthroat il-Dal: hellbent — shadow as long as you have no cards in hand.
#[test]
fn cutthroat_il_dal_has_shadow_only_when_hellbent() {
    let s = Scenario::new()
        .battlefield(P0, &[CUTTHROAT_IL_DAL])
        .hand(P0, &[FOREST])
        .build();
    let c = bf(&s, P0, &CUTTHROAT_IL_DAL);
    assert!(!s.has_keyword(c, Keyword::Shadow));
    let s = Scenario::new().battlefield(P0, &[CUTTHROAT_IL_DAL]).build();
    let c = bf(&s, P0, &CUTTHROAT_IL_DAL);
    assert!(s.has_keyword(c, Keyword::Shadow));
}

/// Festering March: creatures your opponents control get -1/-1 until end of
/// turn; exile it with three time counters; suspend 3—{2}{B}.
#[test]
fn festering_march_shrinks_opponents_and_goes_to_exile() {
    let s = Scenario::new()
        .hand(P0, &[FESTERING_MARCH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let mine = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS)[0];
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &FESTERING_MARCH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mine), Some(2));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "2/2 became 1/1"
    );
    assert_eq!(
        s.object(exiled(&s, &FESTERING_MARCH))
            .unwrap()
            .counter(&CounterKind::time()),
        3
    );
}

/// Gibbering Descent: at each player's upkeep that player loses 1 life and
/// discards a card; hellbent: skip your upkeep with no cards in hand.
#[test]
fn gibbering_descent_drains_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[GIBBERING_DESCENT])
        .hand(P0, &[FOREST, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let pick = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![pick]);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn gibbering_descent_hellbent_skips_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[GIBBERING_DESCENT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    // P0 has no cards in hand at its upkeep: no trigger, the draw step comes.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Draw
    });
    assert_eq!(s.player(P0).life, 20);
}

/// Grave Peril: when a nonblack creature enters, sacrifice it; if you do,
/// destroy that creature.
#[test]
fn grave_peril_destroys_the_first_nonblack_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVE_PERIL])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GRAVE_PERIL).is_some());
}

/// Ichor Slick: -3/-3; cycling {2}; madness {3}{B}.
#[test]
fn ichor_slick_shrinks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ICHOR_SLICK])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &ICHOR_SLICK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "3/3 minus 3/3 dies"
    );
}

/// Lost Hours: you choose a nonland card from the target player's hand; they
/// put it third from the top of their library.
#[test]
fn lost_hours_puts_a_card_third_from_the_top() {
    let s = Scenario::new()
        .hand(P0, &[LOST_HOURS])
        .hand(P1, &[FOREST, SHOCK])
        .library(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast(
        &s,
        P0,
        &LOST_HOURS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    for _ in 0..3 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => {
                assert_eq!(candidates, &vec![shock], "nonland only");
                choose(&s, P0, vec![shock])
            }
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    let lib = &s.player(P1).library;
    assert_eq!(s.object(lib[2]).unwrap().card.name, "Shock");
}

/// Lost Hours on yourself: the opponent saw the hand too (701.20a), so they
/// know the card third from the top.
#[test]
fn lost_hours_on_yourself_reveals_your_hand() {
    let s = Scenario::new()
        .hand(P0, &[LOST_HOURS, SHOCK, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let target = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P0, &LOST_HOURS, target, Payment::from_pool()));
    assert!(s.visible_to(shock, P1));
    let s = choose(&s, P0, vec![shock]);
    assert!(s.knows(s.player(P0).library[2], P1));
}

/// Magus of the Abyss: at each player's upkeep, that player's nonartifact
/// creature of their choice is destroyed (not regenerable).
#[test]
fn magus_of_the_abyss_destroys_a_creature_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_ABYSS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && (!s.stack.is_empty() || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
    });
    let mut s = s;
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { player, .. }) => {
                let bears = bf(&s, P1, &GRIZZLY_BEARS);
                choose_targets(&s, *player, vec![Target::Object(bears)])
            }
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Minions' Murmurs: draw X cards and lose X life, X = creatures you control.
#[test]
fn minions_murmurs_draws_and_loses_for_each_creature() {
    let s = Scenario::new()
        .hand(P0, &[MINIONS_MURMURS])
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .unknown_library(P0, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MINIONS_MURMURS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
}

/// Nihilith: fear, suspend 7—{1}{B}; whenever a card is put into an opponent's
/// graveyard, if it's suspended, you may remove a time counter from it.
#[test]
fn nihilith_loses_time_counters_when_opponent_cards_die() {
    let s = Scenario::new()
        .exile(P0, &[NIHILITH])
        .counters(P0, &NIHILITH, CounterKind::time(), 7)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let nih = exiled(&s, &NIHILITH);
    let mut s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice { .. }) => option(&s, P0, 1),
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.object(nih).unwrap().counter(&CounterKind::time()) <= 6,
        "a counter was removed"
    );
}

/// Oblivion Crown: flash; enchanted creature has "Discard a card: This creature
/// gets +1/+1 until end of turn."
#[test]
fn oblivion_crown_lets_the_creature_discard_for_a_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &OBLIVION_CROWN, P0, &GRIZZLY_BEARS)
        .hand(P0, &[FOREST])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, bears, "Discard a card");
    let s = settle(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Pooling Venom: whenever enchanted land becomes tapped, its controller loses
/// 2 life; "{3}{B}: Destroy enchanted land."
#[test]
fn pooling_venom_punishes_tapping_and_destroys_the_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .attached(P0, &POOLING_VENOM, P1, &FOREST)
        .mana(P0, ManaType::Black, 4)
        .build();
    let venom = bf(&s, P0, &POOLING_VENOM);
    let forest = bf(&s, P1, &FOREST);
    let i = ability_index(&s, venom, "Destroy enchanted land");
    let s = settle(&activate(&s, P0, venom, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let _ = forest;
}

#[test]
fn pooling_venom_taxes_a_tapped_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .attached(P0, &POOLING_VENOM, P1, &FOREST)
        .active_player(P1)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = activate_for_mana(&s, P1, forest, 0, Payment::default(), ManaType::Green).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Putrid Cyclops: scry 1, reveal the top card; -X/-X where X is its mana
/// value.
#[test]
fn putrid_cyclops_shrinks_by_the_top_cards_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[PUTRID_CYCLOPS])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mut s = resolve_top(&cast(&s, P0, &PUTRID_CYCLOPS, vec![], Payment::from_pool()));
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice { .. }) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            _ => break,
        };
    }
    let c = bf(&s, P0, &PUTRID_CYCLOPS);
    assert_eq!(
        (s.power(c), s.toughness(c)),
        (Some(1), Some(1)),
        "Bears has mana value 2"
    );
}

/// Skirk Ridge Exhumer: makes a Festering Goblin that shrinks a creature when
/// it dies.
#[test]
fn skirk_ridge_exhumer_makes_a_festering_goblin() {
    let s = Scenario::new()
        .battlefield(P0, &[SKIRK_RIDGE_EXHUMER])
        .hand(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let e = bf(&s, P0, &SKIRK_RIDGE_EXHUMER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, e, "Festering Goblin");
    let s = settle(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(
        s.permanents()
            .any(|o| o.controller == P0 && o.card.name == "Festering Goblin")
    );
}

/// Slaughter Pact: destroy target nonblack creature; at your next upkeep pay
/// {2}{B} or lose the game.
#[test]
fn slaughter_pact_destroys_and_demands_payment() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .hand(P0, &[SLAUGHTER_PACT])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[GRIZZLY_BEARS, SQUIRE])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let swamps = s.find_all_on_battlefield(P0, &SWAMP);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = settle(&cast(
            &s,
            P0,
            &SLAUGHTER_PACT,
            vec![Target::Object(bears)],
            Payment::default(),
        ));
        assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
        let turn = s.turn.number;
        let mut s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(
                    &s,
                    P0,
                    if pay_it {
                        Some(Payment::tap(&swamps))
                    } else {
                        None
                    },
                ),
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
        s
    };
    assert_eq!(run(false).status, GameStatus::Finished { winner: Some(P1) });
    assert_eq!(run(true).status, GameStatus::InProgress);
}

/// Bridge from Below: while it's in your graveyard, a nontoken creature put
/// into your graveyard makes a 2/2 Zombie; a creature put into an opponent's
/// graveyard exiles it.
#[test]
fn bridge_from_below_makes_zombies_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[BRIDGE_FROM_BELOW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.permanents()
            .any(|o| o.controller == P0 && o.card.name == "Zombie Token")
    );
    assert!(s.find_in_graveyard(P0, &BRIDGE_FROM_BELOW).is_some());
}

#[test]
fn bridge_from_below_is_exiled_by_an_opponents_dead_creature() {
    let s = Scenario::new()
        .graveyard(P0, &[BRIDGE_FROM_BELOW])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &BRIDGE_FROM_BELOW).is_none(),
        "exiled"
    );
}

/// Death Rattle: delve; destroy target nongreen creature, no regeneration.
#[test]
fn death_rattle_refuses_a_green_creature() {
    let s = Scenario::new()
        .hand(P0, &[DEATH_RATTLE])
        .battlefield(P1, &[GRIZZLY_BEARS, SQUIRE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let squire = bf(&s, P1, &SQUIRE);
    assert!(
        try_cast(
            &s,
            P0,
            &DEATH_RATTLE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &DEATH_RATTLE,
        vec![Target::Object(squire)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SQUIRE).is_some());
}

/// Grave Scrabbler: when it enters, if its madness cost was paid, you may
/// return target creature card from a graveyard to its owner's hand.
#[test]
fn grave_scrabbler_returns_a_creature_only_with_madness() {
    let s = Scenario::new()
        .hand(P0, &[GRAVE_SCRABBLER])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GRAVE_SCRABBLER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "not discarded: no madness"
    );
    assert!(s.find_on_battlefield(P0, &GRAVE_SCRABBLER).is_some());
}

/// Korlash, Heir to Blackblade: P/T equal to your Swamps; "{1}{B}:
/// Regenerate"; grandeur searches two Swamps tapped.
#[test]
fn korlash_counts_swamps_and_has_grandeur() {
    let s = Scenario::new()
        .battlefield(P0, &[KORLASH_HEIR_TO_BLACKBLADE, SWAMP, SWAMP])
        .hand(P0, &[KORLASH_HEIR_TO_BLACKBLADE])
        .library(P0, &[SWAMP, SWAMP, FOREST])
        .build();
    let k = bf(&s, P0, &KORLASH_HEIR_TO_BLACKBLADE);
    assert_eq!((s.power(k), s.toughness(k)), (Some(2), Some(2)));
    let discard = s.find_in_hand(P0, &KORLASH_HEIR_TO_BLACKBLADE).unwrap();
    let i = ability_index(&s, k, "Grandeur");
    let mut s = resolve_top(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(discard)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    assert_eq!(s.find_all_on_battlefield(P0, &SWAMP).len(), 4);
}

/// Snake Cult Initiation: enchanted creature has poisonous 3.
#[test]
fn snake_cult_initiation_poisons_the_player_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SNAKE_CULT_INITIATION, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(s.player(P1).poison(), 3);
}

/// Tombstalker: flying, delve.
#[test]
fn tombstalker_delves() {
    let s = Scenario::new()
        .hand(P0, &[TOMBSTALKER])
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &TOMBSTALKER).unwrap();
    let gy: Vec<_> = s.player(P0).graveyard.clone();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Delve(gy.clone())],
                ..Payment::from_pool()
            })
            .build(),
    ));
    let t = bf(&s, P0, &TOMBSTALKER);
    assert!(s.has_keyword(t, Keyword::Flying));
}

/// Witch's Mist: "{2}{B}, {T}: Destroy target creature that was dealt damage
/// this turn."
#[test]
fn witchs_mist_needs_a_damaged_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCHS_MIST])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let mist = bf(&s, P0, &WITCHS_MIST);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, mist, "Destroy target creature");
    assert!(
        activate(
            &s,
            P0,
            mist,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "undamaged"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = settle(
        &activate(
            &s,
            P0,
            mist,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let _ = bears;
}

/// Yixlid Jailer: cards in graveyards lose all abilities (flashback,
/// graveyard triggers).
#[test]
fn yixlid_jailer_stops_graveyard_abilities() {
    let s = Scenario::new()
        .battlefield(P1, &[YIXLID_JAILER])
        .graveyard(P0, &[BRIDGE_FROM_BELOW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        !s.permanents()
            .any(|o| o.controller == P0 && o.card.name == "Zombie Token"),
        "Bridge from Below has no abilities in the graveyard"
    );
}

/// Rule 603.4: Bridge from Below exiled in response makes no Zombie.
#[test]
fn bridge_from_below_exiled_in_response_makes_no_zombie() {
    let s = Scenario::new()
        .graveyard(P0, &[BRIDGE_FROM_BELOW])
        .battlefield(P0, &[GRIZZLY_BEARS, TORMODS_CRYPT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let crypt = bf(&s, P0, &TORMODS_CRYPT);
    let s = activate(
        &s,
        P0,
        crypt,
        0,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert!(!s.permanents().any(|o| o.card.name == "Zombie Token"));
}
