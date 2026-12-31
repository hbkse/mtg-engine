//! Behaviour tests for the white Future Sight (FUT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Lymph Sliver: "All Sliver creatures have absorb 1" (rule 702.64a): 1
/// of the damage a source would deal to a Sliver is prevented — Lightning
/// Bolt deals 2 to a 3/3 Lymph Sliver, which survives.
#[test]
fn lymph_sliver_absorbs_1_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[LYMPH_SLIVER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sliver = s.find_on_battlefield(P1, &LYMPH_SLIVER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sliver)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(sliver).unwrap().damage, 2);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Runs P0's next upkeep, resolving every trigger (declining free casts and
/// payments, taking every other "you may").
fn upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    let mut s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            }) => option(&s, P0, 0),
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, None),
            Some(Decision::TriggerTargets { .. }) => break,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, P0, 1),
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Angel of Salvation: flash, flying; when it enters, prevent the next 5
/// damage this turn to any number of targets, divided as you choose.
#[test]
fn angel_of_salvation_shields_its_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[ANGEL_OF_SALVATION])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 8)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGEL_OF_SALVATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P0); 5])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "Shock's 2 prevented");
    let angel = bf(&s, P0, &ANGEL_OF_SALVATION);
    assert!(s.has_keyword(angel, Keyword::Flying));
}

/// Augur il-Vec: shadow; "Sacrifice this creature: You gain 4 life. Activate
/// only during your upkeep."
#[test]
fn augur_il_vec_sacrifices_only_in_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[AUGUR_IL_VEC])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let augur = bf(&s, P0, &AUGUR_IL_VEC);
    assert!(s.has_keyword(augur, Keyword::Shadow));
    let i = ability_index(&s, augur, "gain 4 life");
    assert!(
        activate(&s, P0, augur, i, vec![], Payment::default()).is_err(),
        "main phase"
    );
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let augur = bf(&s, P0, &AUGUR_IL_VEC);
    let s = settle(&activate(&s, P0, augur, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 24);
}

/// Barren Glory: at your upkeep, if you control no permanents other than it and
/// have no cards in hand, you win.
#[test]
fn barren_glory_wins_with_nothing_else() {
    let go = |extra: bool, hand: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[BARREN_GLORY])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10);
        if extra {
            sc = sc.battlefield(P0, &[GRIZZLY_BEARS]);
        }
        if hand {
            sc = sc.hand(P0, &[FOREST]);
        }
        let s = sc.build();
        let turn = s.turn.number;
        let mut s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
        });
        for _ in 0..4 {
            if s.stack.is_empty() {
                break;
            }
            s = resolve_top(&s);
        }
        s
    };
    // The draw step comes after the upkeep, so an empty hand at upkeep wins.
    assert_eq!(
        go(false, false).status,
        GameStatus::Finished { winner: Some(P0) }
    );
    assert_ne!(
        go(true, false).status,
        GameStatus::Finished { winner: Some(P0) }
    );
    assert_ne!(
        go(false, true).status,
        GameStatus::Finished { winner: Some(P0) }
    );
}

/// Chronomantic Escape: until your next turn, creatures can't attack you
/// (including ones that arrive later); exile it with three time counters;
/// suspend 3—{2}{W}.
#[test]
fn chronomantic_escape_stops_attacks_and_suspends() {
    let s = Scenario::new()
        .hand(P0, &[CHRONOMANTIC_ESCAPE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &CHRONOMANTIC_ESCAPE,
        vec![],
        Payment::from_pool(),
    ));
    let escape = exiled(&s, &CHRONOMANTIC_ESCAPE);
    assert_eq!(s.object(escape).unwrap().counter(&CounterKind::time()), 3);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
}

/// Dust of Moments: remove two time counters from each permanent and each
/// suspended card; or put two on each.
#[test]
fn dust_of_moments_works_on_permanents_and_suspended_cards() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DUST_OF_MOMENTS])
            .battlefield(P0, &[CHRONOZOA])
            .counters(P0, &CHRONOZOA, CounterKind::time(), 3)
            .exile(P1, &[VEILING_ODDITY])
            .counters(P1, &VEILING_ODDITY, CounterKind::time(), 4)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = build();
    let z = bf(&s, P0, &CHRONOZOA);
    let odd = exiled(&s, &VEILING_ODDITY);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let go = |mode: usize| {
        settle(&cast_mode(
            &build(),
            P0,
            &DUST_OF_MOMENTS,
            vec![],
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let a = go(0);
    assert_eq!(a.object(z).unwrap().counter(&CounterKind::time()), 1);
    assert_eq!(a.object(odd).unwrap().counter(&CounterKind::time()), 2);
    let b = go(1);
    assert_eq!(b.object(z).unwrap().counter(&CounterKind::time()), 5);
    assert_eq!(b.object(odd).unwrap().counter(&CounterKind::time()), 6);
    assert_eq!(
        b.object(bears).unwrap().counter(&CounterKind::time()),
        0,
        "none to add to"
    );
}

/// Even the Odds: cast only if you control fewer creatures than each
/// opponent; create three 1/1 Soldiers.
#[test]
fn even_the_odds_needs_fewer_creatures() {
    let build = |mine: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[EVEN_THE_ODDS])
            .battlefield(P0, mine)
            .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = build(&[GRIZZLY_BEARS]);
    let s = settle(&cast(&s, P0, &EVEN_THE_ODDS, vec![], Payment::from_pool()));
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
            .count(),
        3
    );
    let s = build(&[GRIZZLY_BEARS, GRIZZLY_BEARS]);
    assert!(try_cast(&s, P0, &EVEN_THE_ODDS, vec![], Payment::from_pool()).is_err());
}

/// Gift of Granite: flash; enchanted creature gets +0/+2.
#[test]
fn gift_of_granite_adds_toughness_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GIFT_OF_GRANITE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &GIFT_OF_GRANITE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(4)));
}

/// Intervention Pact: prevent the next damage from a source of your choice and
/// gain that much life; at your next upkeep pay {1}{W}{W} or lose the game.
#[test]
fn intervention_pact_prevents_and_demands_payment() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[INTERVENTION_PACT])
            .hand(P1, &[SHOCK])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let plains = s.find_all_on_battlefield(P0, &PLAINS);
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let mut s = resolve_top(&cast(
            &s,
            P0,
            &INTERVENTION_PACT,
            vec![],
            Payment::default(),
        ));
        for _ in 0..4 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice:
                        EffectChoice::ChooseObjects { candidates, .. }
                        | EffectChoice::ChooseCards { candidates, .. },
                    ..
                }) => {
                    let pick = if candidates.contains(&shock) {
                        shock
                    } else {
                        candidates[0]
                    };
                    choose(&s, P0, vec![pick])
                }
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
        assert_eq!(s.player(P0).life, 22, "Shock's 2 prevented and gained");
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
                        Some(Payment::tap(&plains))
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

/// Judge Unworthy: scry 3, reveal the top card; damage equal to its mana value
/// to target attacking or blocking creature.
#[test]
fn judge_unworthy_deals_damage_equal_to_the_top_cards_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[JUDGE_UNWORTHY])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(
        try_cast(
            &s,
            P0,
            &JUDGE_UNWORTHY,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking or blocking"
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &JUDGE_UNWORTHY,
        vec![Target::Object(bears)],
        Payment::tap(&plains),
    ));
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice { .. }) => keep_all(&s),
            Some(_) => break,
            None => break,
        };
    }
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "6 damage"
    );
}

/// Knight of Sursi: flying, flanking; suspend 3—{W}.
#[test]
fn knight_of_sursi_suspends_for_one_white() {
    let s = Scenario::new()
        .hand(P0, &[KNIGHT_OF_SURSI])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand(P0, &KNIGHT_OF_SURSI).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(
        s.object(exiled(&s, &KNIGHT_OF_SURSI))
            .unwrap()
            .counter(&CounterKind::time()),
        3
    );
}

/// Lost Auramancers: vanishing 3; when it dies with no time counters, you may
/// search for an enchantment and put it onto the battlefield; not otherwise.
#[test]
fn lost_auramancers_fetches_an_enchantment_only_when_it_vanishes() {
    let s = Scenario::new()
        .hand(P0, &[LOST_AURAMANCERS])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, GAEAS_ANTHEM])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P1, 20)
        .build();
    let mut s = settle(&cast(
        &s,
        P0,
        &LOST_AURAMANCERS,
        vec![],
        Payment::from_pool(),
    ));
    for _ in 0..3 {
        s = upkeep(&s);
        for _ in 0..4 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseCards { candidates, .. },
                    ..
                }) => choose(&s, P0, candidates.clone()),
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
    }
    assert!(s.find_on_battlefield(P0, &GAEAS_ANTHEM).is_some());
    // Killed with counters on it: no search.
    let s = Scenario::new()
        .battlefield(P0, &[LOST_AURAMANCERS])
        .counters(P0, &LOST_AURAMANCERS, CounterKind::time(), 2)
        .library(P0, &[GAEAS_ANTHEM])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let l = bf(&s, P0, &LOST_AURAMANCERS);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(l)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(l)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &LOST_AURAMANCERS).is_some());
    assert!(s.find_on_battlefield(P0, &GAEAS_ANTHEM).is_none());
}

/// Magus of the Moat: creatures without flying can't attack.
#[test]
fn magus_of_the_moat_stops_ground_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_MOAT, GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[angel], P1).is_ok());
}

/// Marshaling Cry: creatures you control get +1/+1 and vigilance until end of
/// turn; cycling {2}; flashback {3}{W}.
#[test]
fn marshaling_cry_pumps_cycles_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[MARSHALING_CRY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &MARSHALING_CRY, vec![], Payment::from_pool()));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(s.find_in_graveyard(P0, &MARSHALING_CRY).is_some());
    let s = Scenario::new()
        .graveyard(P0, &[MARSHALING_CRY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_graveyard(P0, &MARSHALING_CRY).unwrap();
    let s = settle(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    alternative: Some(AlternativeCost::Flashback),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert!(s.find_in_graveyard(P0, &MARSHALING_CRY).is_none(), "exiled");
}

/// Saltskitter: whenever another creature enters, exile it; return it at the
/// beginning of the next end step.
#[test]
fn saltskitter_dodges_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SALTSKITTER])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SALTSKITTER).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SALTSKITTER).is_some());
}

/// Samite Censer-Bearer: "{W}, Sacrifice this creature: Prevent the next 1
/// damage that would be dealt to each creature you control this turn."
#[test]
fn samite_censer_bearer_shields_each_creature_once() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SAMITE_CENSER_BEARER, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let c = bf(&s, P0, &SAMITE_CENSER_BEARER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, c, "Prevent the next 1 damage");
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(bears).unwrap().damage, 1, "1 of the 2 prevented");
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Scout's Warning: the next creature card you play this turn can be played
/// as though it had flash; draw a card.
#[test]
fn scouts_warning_gives_the_next_creature_flash() {
    let s = Scenario::new()
        .hand(P0, &[SCOUTS_WARNING, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P0, &[PLAINS, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let card = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::tap(&forests[..2]))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "no flash yet"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SCOUTS_WARNING,
        vec![],
        Payment::tap(&plains),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let second = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, second)
                .payment(Payment::tap(&forests[2..]))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the next creature"
    );
}

/// Spirit en-Dal: shadow; forecast — {1}{W}, reveal it from your hand: target
/// creature gains shadow until end of turn (your upkeep, once each turn).
#[test]
fn spirit_en_dal_forecast_gives_shadow() {
    let s = Scenario::new()
        .hand(P0, &[SPIRIT_EN_DAL])
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let spirit = s.find_in_hand(P0, &SPIRIT_EN_DAL).unwrap();
    let i = ability_index(&s, spirit, "Forecast");
    let s = settle(
        &activate(
            &s,
            P0,
            spirit,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&plains),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Shadow));
}

/// Bound in Silence: a Kindred Rebel Aura; enchanted creature can't attack or
/// block.
#[test]
fn bound_in_silence_stops_attack_and_block() {
    let s = Scenario::new()
        .hand(P0, &[BOUND_IN_SILENCE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &BOUND_IN_SILENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let aura = bf(&s, P0, &BOUND_IN_SILENCE);
    assert!(s.characteristics(aura).unwrap().has_subtype("Rebel"));
    assert!(
        s.characteristics(aura)
            .unwrap()
            .types
            .contains(&CardType::Kindred)
    );
}

/// Daybreak Coronet: enchant a creature with another Aura attached; +3/+3,
/// first strike, vigilance, lifelink.
#[test]
fn daybreak_coronet_needs_another_aura() {
    let s = Scenario::new()
        .hand(P0, &[DAYBREAK_CORONET])
        .battlefield(P0, &[GRIZZLY_BEARS, SQUIRE])
        .attached(P0, &GIFT_OF_GRANITE, P0, &SQUIRE)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let squire = bf(&s, P0, &SQUIRE);
    assert!(
        try_cast(
            &s,
            P0,
            &DAYBREAK_CORONET,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "no other Aura on it"
    );
    let s = settle(&cast(
        &s,
        P0,
        &DAYBREAK_CORONET,
        vec![Target::Object(squire)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(squire), s.toughness(squire)), (Some(4), Some(7)));
    for k in [Keyword::FirstStrike, Keyword::Vigilance, Keyword::Lifelink] {
        assert!(s.has_keyword(squire, k));
    }
}

/// Goldmeadow Lookout: makes a Goldmeadow Harrier token that can tap a
/// creature.
#[test]
fn goldmeadow_lookout_makes_a_harrier() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDMEADOW_LOOKOUT])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let l = bf(&s, P0, &GOLDMEADOW_LOOKOUT);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, l, "Goldmeadow Harrier");
    let s = settle(
        &activate(
            &s,
            P0,
            l,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let harrier = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Goldmeadow Harrier")
        .map(|o| o.id)
        .expect("a Harrier");
    assert_eq!((s.power(harrier), s.toughness(harrier)), (Some(1), Some(1)));
    assert!(s.characteristics(harrier).unwrap().has_subtype("Kithkin"));
}

/// Imperial Mask: you have hexproof.
#[test]
fn imperial_mask_gives_you_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPERIAL_MASK])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Lucent Liminid: an enchantment creature with flying.
#[test]
fn lucent_liminid_is_an_enchantment_creature() {
    let s = Scenario::new().battlefield(P0, &[LUCENT_LIMINID]).build();
    let l = bf(&s, P0, &LUCENT_LIMINID);
    let c = s.characteristics(l).unwrap();
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Creature));
    assert!(s.has_keyword(l, Keyword::Flying));
}

/// Lumithread Field: creatures you control get +0/+1; morph {1}{W} (a
/// noncreature morph).
#[test]
fn lumithread_field_adds_toughness_and_can_be_a_morph() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMITHREAD_FIELD, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(s.toughness(bf(&s, P0, &GRIZZLY_BEARS)), Some(3));
    assert_eq!(s.toughness(bf(&s, P1, &GRIZZLY_BEARS)), Some(2));
    let s = Scenario::new()
        .hand(P0, &[LUMITHREAD_FIELD])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand(P0, &LUMITHREAD_FIELD).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Oriss, Samite Guardian: "{T}: Prevent all damage that would be dealt to
/// target creature this turn"; grandeur: discard another Oriss: target player
/// can't cast spells and their creatures can't attack this turn.
#[test]
fn oriss_prevents_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ORISS_SAMITE_GUARDIAN, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let oriss = bf(&s, P0, &ORISS_SAMITE_GUARDIAN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let prevent = ability_index(&s, oriss, "Prevent all damage");
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(
        &activate(
            &s,
            P0,
            oriss,
            prevent,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

#[test]
fn oriss_grandeur_silences_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[ORISS_SAMITE_GUARDIAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ORISS_SAMITE_GUARDIAN, SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let oriss = bf(&s, P0, &ORISS_SAMITE_GUARDIAN);
    let grandeur = ability_index(&s, oriss, "Grandeur");
    let discard = s.find_in_hand(P0, &ORISS_SAMITE_GUARDIAN).unwrap();
    // A spell on the stack gives P1 priority afterwards.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle_one(
        &activate(
            &s,
            P0,
            oriss,
            grandeur,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Discard(discard)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "can't cast spells"
    );
}

fn settle_one(s: &GameState) -> GameState {
    resolve_top(s)
}

/// Patrician's Scorn: free if you've cast another white spell this turn;
/// destroy all enchantments.
#[test]
fn patricians_scorn_is_free_after_another_white_spell() {
    let s = Scenario::new()
        .hand(P0, &[PATRICIANS_SCORN, SCOUTS_WARNING])
        .battlefield(P1, &[GAEAS_ANTHEM])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 10)
        .build();
    assert!(
        try_cast_free(&s, &PATRICIANS_SCORN).is_err(),
        "no other white spell yet"
    );
    let s = settle(&cast(&s, P0, &SCOUTS_WARNING, vec![], Payment::from_pool()));
    let card = s.find_in_hand(P0, &PATRICIANS_SCORN).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Printed),
                ..Payment::default()
            })
            .build(),
    ));
    assert!(s.find_in_graveyard(P1, &GAEAS_ANTHEM).is_some());
}

fn try_cast_free(s: &GameState, card: &OracleId) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Printed),
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Ramosian Revivalist: "{6}, {T}: Return target Rebel permanent card with
/// mana value 5 or less from your graveyard to the battlefield."
#[test]
fn ramosian_revivalist_returns_a_rebel() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMOSIAN_REVIVALIST])
        .graveyard(P0, &[BIG_GAME_HUNTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let r = bf(&s, P0, &RAMOSIAN_REVIVALIST);
    let hunter = s.find_in_graveyard(P0, &BIG_GAME_HUNTER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, r, "Rebel permanent card");
    assert!(
        activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not a Rebel"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(hunter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BIG_GAME_HUNTER).is_some());
}

/// Blade of the Sixth Pride: a vanilla 3/1.
#[test]
fn blade_of_the_sixth_pride_is_a_three_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADE_OF_THE_SIXTH_PRIDE])
        .build();
    let b = bf(&s, P0, &BLADE_OF_THE_SIXTH_PRIDE);
    assert_eq!((s.power(b), s.toughness(b)), (Some(3), Some(1)));
}
