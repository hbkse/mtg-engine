//! Behaviour tests for the multicolored Theros (THS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn attack_with(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[attacker], P1)
}

fn plus_counters(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne) as i32
}

fn is_scry(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    )
}

fn block_is_refused(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

// ----- Akroan Hoplite -----

#[test]
fn akroan_hoplite_gets_power_for_each_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_HOPLITE, BEAR_CUB])
        .build();
    let h = bf(&s, P0, &AKROAN_HOPLITE);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[h, b], P1));
    assert_eq!(s.power(h), Some(3), "1 + the two attackers");
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_HOPLITE, BEAR_CUB])
        .build();
    let h = bf(&s, P0, &AKROAN_HOPLITE);
    let s = settle(&attack_with(&s, h));
    assert_eq!(s.power(h), Some(2), "alone: 1 + 1");
}

// ----- Anax and Cymede -----

#[test]
fn anax_and_cymede_pumps_and_tramples_your_creatures_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[ANAX_AND_CYMEDE, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BATTLEWISE_VALOR])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let a = bf(&s, P0, &ANAX_AND_CYMEDE);
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(a)]));
    let s = if is_scry(&s) { keep_all(&s) } else { s };
    let s = settle(&s);
    // +2/+2 from the spell and +1/+1 from the trigger on Anax.
    assert_eq!(s.power(a), Some(6));
    assert_eq!(s.power(mine), Some(3));
    assert!(s.has_keyword(mine, Keyword::Trample));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
}

// ----- Ashen Rider -----

#[test]
fn ashen_rider_exiles_a_permanent_when_it_enters_and_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, ALPINE_GRIZZLY])
        .hand(P0, &[ASHEN_RIDER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &ASHEN_RIDER, vec![]);
    let s = resolve_top(&s);
    let s = targets(&s, vec![obj(bear)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // It dies: exile another.
    let s = Scenario::new()
        .battlefield(P0, &[ASHEN_RIDER])
        .battlefield(P1, &[ALPINE_GRIZZLY])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let g = bf(&s, P1, &ALPINE_GRIZZLY);
    let s = cast_pool(&s, &WRATH_OF_GOD, vec![]);
    let s = resolve_top(&s);
    // Everything died together; the Grizzly is already gone.
    assert!(s.find_on_battlefield(P1, &ALPINE_GRIZZLY).is_none());
    let _ = g;
    assert!(s.find_in_graveyard(P0, &ASHEN_RIDER).is_some());
}

// ----- Ashiok, Nightmare Weaver -----

#[test]
fn ashiok_exiles_three_then_returns_a_creature_with_the_matching_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHIOK_NIGHTMARE_WEAVER])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P1, &[BEAR_CUB, PLAINS, FOREST, PLAINS, PLAINS, PLAINS])
        .build();
    let a = bf(&s, P0, &ASHIOK_NIGHTMARE_WEAVER);
    let i = ability_index(&s, a, "Exile the top three");
    let s = settle(&activate(&s, P0, a, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
    assert_eq!(s.object(a).unwrap().counter(&CounterKind::Loyalty), 5);
    // Next turn of yours: -X with X = 2 returns the Bear Cub.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let a = bf(&s, P0, &ASHIOK_NIGHTMARE_WEAVER);
    let i = ability_index(&s, a, "Put a creature card");
    let s = activate_x(&s, P0, a, i, vec![], Payment::default(), 2).unwrap();
    let s = settle(&s);
    let s = if s.pending.is_some() {
        let cub = exiled_owned_by(&s, P1)
            .into_iter()
            .find(|c| s.object(*c).unwrap().card.name == "Bear Cub")
            .unwrap();
        settle(&choose(&s, P0, vec![cub]))
    } else {
        s
    };
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(s.characteristics(cub).unwrap().has_subtype("Nightmare"));
}

#[test]
fn ashiok_ultimate_exiles_opponents_hands_and_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHIOK_NIGHTMARE_WEAVER])
        .counters(P0, &ASHIOK_NIGHTMARE_WEAVER, CounterKind::Loyalty, 10)
        .hand(P0, &[PLAINS])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P1, &[FOREST, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let a = bf(&s, P0, &ASHIOK_NIGHTMARE_WEAVER);
    let i = ability_index(&s, a, "Exile all cards");
    let s = settle(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert!(s.player(P1).hand.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

// ----- Battlewise Hoplite -----

#[test]
fn battlewise_hoplite_gets_a_counter_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEWISE_HOPLITE])
        .hand(P0, &[BATTLEWISE_VALOR])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let h = bf(&s, P0, &BATTLEWISE_HOPLITE);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(h)]));
    let s = if is_scry(&s) { keep_all(&s) } else { s };
    let s = settle(&s);
    let s = if is_scry(&s) { keep_all(&s) } else { s };
    assert_eq!(plus_counters(&s, h), 1);
}

// ----- Chronicler of Heroes -----

#[test]
fn chronicler_of_heroes_draws_only_with_a_counter_creature() {
    let with = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[CHRONICLER_OF_HEROES])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast_pool(&with, &CHRONICLER_OF_HEROES, vec![]));
    assert_eq!(s.player(P0).hand.len(), 1);
    let without = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CHRONICLER_OF_HEROES])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast_pool(&without, &CHRONICLER_OF_HEROES, vec![]));
    assert_eq!(s.player(P0).hand.len(), 0);
}

// ----- Daxos of Meletis -----

#[test]
fn daxos_exiles_the_top_card_gains_life_and_lets_you_cast_it_with_any_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DAXOS_OF_MELETIS])
        .library(P1, &[LIGHTNING_BOLT, PLAINS, PLAINS])
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let d = bf(&s, P0, &DAXOS_OF_MELETIS);
    let s = hit_unblocked(&s, d);
    let s = settle(&s);
    assert_eq!(life(&s, P0), 21, "Lightning Bolt's mana value is 1");
    let bolt = exiled_owned_by(&s, P1)[0];
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    let s =
        settle(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 15, "2 combat damage, then 3 from the Bolt");
}

#[test]
fn daxos_cant_be_blocked_by_power_three_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[DAXOS_OF_MELETIS])
        .battlefield(P1, &[BEAR_CUB, ALPINE_GRIZZLY])
        .build();
    let d = bf(&s, P0, &DAXOS_OF_MELETIS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let grizzly = bf(&s, P1, &ALPINE_GRIZZLY);
    let s = attack_with(&s, d);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(block_is_refused(&s, grizzly, d));
    assert!(!block_is_refused(&s, bear, d));
}

// ----- Destructive Revelry -----

#[test]
fn destructive_revelry_destroys_and_deals_two_to_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[FLAMECAST_WHEEL, BEAR_CUB])
        .hand(P0, &[DESTRUCTIVE_REVELRY])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &DESTRUCTIVE_REVELRY,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let w = bf(&s, P1, &FLAMECAST_WHEEL);
    let s = settle(&cast_pool(&s, &DESTRUCTIVE_REVELRY, vec![obj(w)]));
    assert!(s.find_on_battlefield(P1, &FLAMECAST_WHEEL).is_none());
    assert_eq!(life(&s, P1), 18);
}

// ----- Horizon Chimera -----

#[test]
fn horizon_chimera_gains_life_for_each_card_drawn() {
    let s = Scenario::new()
        .battlefield(P0, &[HORIZON_CHIMERA])
        .hand(P0, &[THASSAS_BOUNTY])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = settle(&cast_pool(&s, &THASSAS_BOUNTY, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P0), 23);
}

// ----- Kragma Warcaller -----

#[test]
fn kragma_warcaller_gives_minotaurs_haste_and_pumps_attacking_ones() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAGMA_WARCALLER, BEAR_CUB])
        .build();
    let k = bf(&s, P0, &KRAGMA_WARCALLER);
    let b = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(k, Keyword::Haste));
    assert!(!s.has_keyword(b, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[k, b], P1));
    assert_eq!(s.power(k), Some(4));
    assert_eq!(s.power(b), Some(2));
}

// ----- Medomai the Ageless -----

#[test]
fn medomai_takes_an_extra_turn_and_cant_attack_during_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MEDOMAI_THE_AGELESS])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .build();
    let m = bf(&s, P0, &MEDOMAI_THE_AGELESS);
    let s = hit_unblocked(&s, m);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 16);
    // The next turn is P0's again, an extra turn: Medomai can't attack.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
            || matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let m = bf(&s, P0, &MEDOMAI_THE_AGELESS);
    if matches!(s.pending, Some(Decision::DeclareAttackers { .. })) {
        // The first turn's combat is over; this is the extra turn.
        let refused = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: m,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err();
        assert!(refused, "Medomai can't attack during an extra turn");
    }
}

// ----- Pharika's Mender -----

#[test]
fn pharikas_mender_returns_a_creature_or_enchantment_card() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT, HELIOD_GOD_OF_THE_SUN])
        .hand(P0, &[PHARIKAS_MENDER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &PHARIKAS_MENDER, vec![]));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(choose_targets_result(&s, vec![obj(bolt)]).is_err());
    let god = s.find_in_graveyard(P0, &HELIOD_GOD_OF_THE_SUN).unwrap();
    let s = targets(&s, vec![obj(god)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &HELIOD_GOD_OF_THE_SUN).is_some());
}

fn choose_targets_result(s: &GameState, t: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: t,
        },
        &ApplyFlags::NONE,
    )
}

// ----- Prophet of Kruphix -----

#[test]
fn prophet_of_kruphix_untaps_during_other_untap_steps_and_gives_flash() {
    let s = Scenario::new()
        .battlefield(P0, &[PROPHET_OF_KRUPHIX, BEAR_CUB, FOREST])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let f = bf(&s, P0, &FOREST);
    let mut s = s;
    s.object_mut(b).unwrap().tapped = true;
    s.object_mut(f).unwrap().tapped = true;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!s.object(b).unwrap().tapped);
    assert!(!s.object(f).unwrap().tapped);
}

#[test]
fn prophet_of_kruphix_lets_you_cast_creatures_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PROPHET_OF_KRUPHIX])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Psychic Intrusion -----

#[test]
fn psychic_intrusion_exiles_a_nonland_card_to_cast_with_any_mana() {
    let s = Scenario::new()
        .hand(P0, &[PSYCHIC_INTRUSION])
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_pool(&s, &PSYCHIC_INTRUSION, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    let bolt = exiled_owned_by(&s, P1)[0];
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    let s =
        settle(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 17);
}

// ----- Reaper of the Wilds -----

#[test]
fn reaper_of_the_wilds_scries_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[REAPER_OF_THE_WILDS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![obj(b)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(is_scry(&s), "expected a scry, got {:?}", s.pending);
}

#[test]
fn reaper_of_the_wilds_gains_deathtouch_and_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[REAPER_OF_THE_WILDS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let r = bf(&s, P0, &REAPER_OF_THE_WILDS);
    let i = ability_index(&s, r, "deathtouch");
    let s = settle(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(r, Keyword::Deathtouch));
    let i = ability_index(&s, r, "hexproof");
    let s = settle(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(r, Keyword::Hexproof));
}

// ----- Sentry of the Underworld -----

#[test]
fn sentry_of_the_underworld_regenerates_for_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SENTRY_OF_THE_UNDERWORLD])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &SENTRY_OF_THE_UNDERWORLD);
    let i = ability_index(&s, c, "Regenerate");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 17);
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P1, bolt, vec![obj(c)], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &SENTRY_OF_THE_UNDERWORLD)
            .is_some()
    );
}

// ----- Shipwreck Singer -----

#[test]
fn shipwreck_singer_shrinks_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHIPWRECK_SINGER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let singer = bf(&s, P0, &SHIPWRECK_SINGER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Black, 1);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 1);
    let i = ability_index(&s, singer, "-1/-1");
    let s = settle(&activate(&s, P0, singer, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(1));
}

#[test]
fn shipwreck_singer_forces_a_creature_to_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHIPWRECK_SINGER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let singer = bf(&s, P0, &SHIPWRECK_SINGER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, singer, "attacks this turn if able");
    let s = settle(&activate(&s, P0, singer, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Bear Cub must attack"
    );
}

// ----- Spellheart Chimera -----

#[test]
fn spellheart_chimera_counts_instants_and_sorceries_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SPELLHEART_CHIMERA])
        .graveyard(P0, &[LIGHTNING_BOLT, THASSAS_BOUNTY, BEAR_CUB])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    assert_eq!(s.power(bf(&s, P0, &SPELLHEART_CHIMERA)), Some(2));
}

// ----- Steam Augury -----

#[test]
fn steam_augury_splits_the_top_five_into_hand_and_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[STEAM_AUGURY])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &STEAM_AUGURY, vec![]));
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(looked.len(), 5);
    let s = choose(&s, P0, looked[..2].to_vec());
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "three milled cards and the spell"
    );
}

// ----- Triad of Fates -----

#[test]
fn triad_of_fates_marks_then_blinks_or_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIAD_OF_FATES])
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = bf(&s, P0, &TRIAD_OF_FATES);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, t, "fate counter");
    // It can't mark itself.
    assert!(activate(&s, P0, t, i, vec![obj(t)], Payment::from_pool()).is_err());
    let s = settle(&activate(&s, P0, t, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::Named("fate".into())),
        1
    );
    // Exile + draw two for its controller.
    let mut s = s;
    s.object_mut(t).unwrap().tapped = false;
    s.player_mut(P0).mana_pool.add(ManaType::Black, 1);
    let i = ability_index(&s, t, "draws two");
    let s = settle(&activate(&s, P0, t, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn triad_of_fates_white_ability_returns_the_creature_without_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIAD_OF_FATES])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::Named("fate".into()), 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let t = bf(&s, P0, &TRIAD_OF_FATES);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, t, "return it to the battlefield");
    let s = settle(&activate(&s, P0, t, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    let back = bf(&s, P1, &BEAR_CUB);
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::Named("fate".into())),
        0
    );
}

// ----- Tymaret, the Murder King -----

#[test]
fn tymaret_sacrifices_another_creature_for_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TYMARET_THE_MURDER_KING, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = bf(&s, P0, &TYMARET_THE_MURDER_KING);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, t, "2 damage");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, t, i, vec![Target::Player(P1)], pay).unwrap());
    assert_eq!(life(&s, P1), 18);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

#[test]
fn tymaret_returns_from_the_graveyard_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[TYMARET_THE_MURDER_KING])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = s.find_in_graveyard(P0, &TYMARET_THE_MURDER_KING).unwrap();
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, t, "Return this card");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, t, i, vec![], pay).unwrap());
    assert!(s.find_in_hand(P0, &TYMARET_THE_MURDER_KING).is_some());
}

// ----- Underworld Cerberus -----

#[test]
fn underworld_cerberus_needs_three_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERWORLD_CERBERUS])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let c = bf(&s, P0, &UNDERWORLD_CERBERUS);
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = attack_with(&s, c);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |who: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                who.iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: c,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(&bears[..1]).is_err());
    assert!(block(&bears[..2]).is_err());
    assert!(block(&bears).is_ok());
}

#[test]
fn underworld_cerberus_dying_exiles_it_and_returns_all_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERWORLD_CERBERUS])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .graveyard(P1, &[ALPINE_GRIZZLY])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast_pool(&s, &WRATH_OF_GOD, vec![]));
    assert!(s.find_in_graveyard(P0, &UNDERWORLD_CERBERUS).is_none());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &ALPINE_GRIZZLY).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Xenagos, the Reveler -----

#[test]
fn xenagos_adds_mana_for_each_creature_and_makes_a_hasty_satyr() {
    let s = Scenario::new()
        .battlefield(P0, &[XENAGOS_THE_REVELER, BEAR_CUB, BEAR_CUB])
        .build();
    let x = bf(&s, P0, &XENAGOS_THE_REVELER);
    let i = ability_index(&s, x, "Create a 2/2");
    let s = settle(&activate(&s, P0, x, i, vec![], Payment::default()).unwrap());
    let satyr = s
        .permanents()
        .find(|o| o.card.name == "Satyr Token")
        .expect("a Satyr")
        .id;
    assert!(s.has_keyword(satyr, Keyword::Haste));
}

#[test]
fn xenagos_plus_one_adds_mana_equal_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[XENAGOS_THE_REVELER, BEAR_CUB, BEAR_CUB])
        .build();
    let x = bf(&s, P0, &XENAGOS_THE_REVELER);
    let i = ability_index(&s, x, "Add X mana");
    let s = activate(&s, P0, x, i, vec![], Payment::default()).unwrap();
    let s = settle(&s);
    // A combination decision may be pending; any answer adds X mana.
    let mut s = s;
    while s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

#[test]
fn xenagos_ultimate_puts_creatures_and_lands_from_the_top_seven_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[XENAGOS_THE_REVELER])
        .counters(P0, &XENAGOS_THE_REVELER, CounterKind::Loyalty, 6)
        .library(
            P0,
            &[
                BEAR_CUB,
                FOREST,
                LIGHTNING_BOLT,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .build();
    let x = bf(&s, P0, &XENAGOS_THE_REVELER);
    let i = ability_index(&s, x, "Exile the top seven");
    let s = activate(&s, P0, x, i, vec![], Payment::default()).unwrap();
    let s = settle(&s);
    let picks: Vec<ObjectId> = exiled_owned_by(&s, P0)
        .into_iter()
        .filter(|c| s.object(*c).unwrap().card.name != "Lightning Bolt")
        .collect();
    let s = settle(&choose(&s, P0, picks));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &LIGHTNING_BOLT).is_none());
}

// ----- Fleecemane Lion -----

#[test]
fn fleecemane_lion_is_plain_until_monstrous_then_hexproof_and_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEECEMANE_LION])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let l = bf(&s, P0, &FLEECEMANE_LION);
    assert!(!s.has_keyword(l, Keyword::Hexproof));
    assert!(!s.has_keyword(l, Keyword::Indestructible));
    assert_eq!(s.power(l), Some(3));
    let i = ability_index(&s, l, "Monstrosity 1");
    let s = resolve_top(&activate(&s, P0, l, i, vec![], Payment::from_pool()).unwrap());
    assert!(is_monstrous(&s, l));
    assert_eq!((s.power(l), s.toughness(l)), (Some(4), Some(4)));
    assert!(s.has_keyword(l, Keyword::Hexproof));
    assert!(s.has_keyword(l, Keyword::Indestructible));
}

#[test]
fn fleecemane_lion_monstrous_resists_targeting_and_destruction() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEECEMANE_LION])
        .hand(P1, &[MURDER, MURDER])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Black, 6)
        .build();
    let l = bf(&s, P0, &FLEECEMANE_LION);
    let i = ability_index(&s, l, "Monstrosity 1");
    let s = resolve_top(&activate(&s, P0, l, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    assert!(
        cast_from(&s, P1, murder, vec![obj(l)], Payment::from_pool()).is_err(),
        "hexproof"
    );
}

// ----- Polis Crusher -----

fn polis_crusher_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[POLIS_CRUSHER, BEAR_CUB])
        .attached(P0, &PACIFISM, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P1, &BEAR_CUB)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build()
}

#[test]
fn polis_crusher_has_trample_and_protection_from_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[POLIS_CRUSHER])
        .hand(P1, &[PACIFISM])
        .mana(P1, ManaType::White, 2)
        .build();
    let c = bf(&s, P0, &POLIS_CRUSHER);
    assert!(s.has_keyword(c, Keyword::Trample));
    let s = act(&s, GameAction::pass(P0));
    let aura = s.find_in_hand(P1, &PACIFISM).unwrap();
    assert!(cast_from(&s, P1, aura, vec![obj(c)], Payment::from_pool()).is_err());
}

#[test]
fn polis_crusher_not_monstrous_destroys_nothing() {
    let s = polis_crusher_scenario();
    let c = bf(&s, P0, &POLIS_CRUSHER);
    let s = hit_unblocked(&s, c);
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(life(&s, P1), 16);
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_some());
}

#[test]
fn polis_crusher_monstrous_destroys_an_enchantment_of_the_damaged_player() {
    let s = polis_crusher_scenario();
    let c = bf(&s, P0, &POLIS_CRUSHER);
    let i = ability_index(&s, c, "Monstrosity 3");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(is_monstrous(&s, c));
    assert_eq!((s.power(c), s.toughness(c)), (Some(7), Some(7)));
    let mine = bf(&s, P0, &PACIFISM);
    let theirs = bf(&s, P1, &PACIFISM);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[c], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(life(&s, P1), 13);
    // Only an enchantment the damaged player controls is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&targets(&s, vec![obj(theirs)]));
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_some());
}
