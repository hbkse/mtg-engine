//! Scourge (SCG): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Turning a creature face up costs {2} more, for any player; casting it
/// face down still costs {3}.
#[test]
fn exiled_doomsayer_raises_morph_costs() {
    let s = Scenario::new()
        .battlefield(P1, &[EXILED_DOOMSAYER])
        .hand(P0, &[DERMOPLASM])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let card = s.find_in_hand(P0, &DERMOPLASM).unwrap();
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], morph.clone()).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 5);
    let id = s.permanents_controlled_by(P0)[0];
    let up = GameAction::TurnFaceUp {
        player: P0,
        permanent: id,
        payment: morph,
        x: 0,
    };
    assert!(
        apply(&s, up.clone(), &ApplyFlags::NONE).is_err(),
        "five blue mana for a cost of six"
    );
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = act(&s, up);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 0);
}

/// Force Bubble: damage becomes depletion counters; four break it, and the
/// end step clears fewer.
#[test]
fn force_bubble_holds_three_damage() {
    for (bolts, holds) in [(1, true), (2, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[FORCE_BUBBLE])
            .hand(P0, &vec![LIGHTNING_BOLT; bolts])
            .mana(P0, ManaType::Red, 2)
            .build();
        let depletion = CounterKind::Named("depletion".to_string());
        let mut s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
        let bubble = bf(&s, P0, &FORCE_BUBBLE);
        assert_eq!(s.object(bubble).unwrap().counter(&depletion), 3);
        if bolts == 2 {
            s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
        } else {
            s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
            assert_eq!(s.object(bubble).unwrap().counter(&depletion), 0);
        }
        assert_eq!(s.player(P0).life, 20);
        assert_eq!(s.find_on_battlefield(P0, &FORCE_BUBBLE).is_some(), holds);
    }
}

/// Decree of Justice: X Angels when cast, X Soldiers for X paid when cycled.
#[test]
fn decree_of_justice_makes_angels_or_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[DECREE_OF_JUSTICE])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::White, 8)
        .build();
    let angels = cast_x(&s, P0, &DECREE_OF_JUSTICE, vec![], 2, Payment::from_pool());
    let angels = resolve_top(&angels);
    let all = angels.creatures_controlled_by(P0);
    assert_eq!(all.len(), 2);
    assert_eq!(pt(&angels, all[0]), (4, 4));

    let s = resolve_top(&cycle(&s, P0, &DECREE_OF_JUSTICE));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let all = s.creatures_controlled_by(P0);
    assert_eq!(all.len(), 5);
    assert_eq!(pt(&s, all[0]), (1, 1));
}

/// Dimensional Breach: each upkeep, one of that player's exiled cards comes
/// back.
#[test]
fn dimensional_breach_returns_a_card_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, STORM_CROW])
        .hand(P0, &[DIMENSIONAL_BREACH])
        .mana(P0, ManaType::White, 7)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &DIMENSIONAL_BREACH, vec![]);
    assert!(s.permanents().next().is_none());
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let giant = exiled_owned_by(&s, P1)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(HILL_GIANT))
        .unwrap();
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &STORM_CROW).is_none());
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, exiled_owned_by(&s, P0))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Dragon Scales comes back on a creature with mana value 6 or greater.
#[test]
fn dragon_scales_returns_to_a_big_creature() {
    let s = Scenario::new()
        .graveyard(P0, &[DRAGON_SCALES])
        .hand(P0, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = play(&s, P0, &SHIVAN_DRAGON, vec![]);
    let s = option(&resolve_top(&s), P0, 1);
    let dragon = bf(&s, P0, &SHIVAN_DRAGON);
    assert_eq!(pt(&s, dragon), (6, 7));
    let scales = bf(&s, P0, &DRAGON_SCALES);
    assert_eq!(s.object(scales).unwrap().attached_to, Some(dragon));
}

/// Frontline Strategist: only Soldiers deal combat damage this turn.
#[test]
fn frontline_strategist_stops_non_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORY_SEEKER, HILL_GIANT])
        .hand(P0, &[FRONTLINE_STRATEGIST])
        .mana(P0, ManaType::White, 4)
        .build();
    let (seeker, giant) = (bf(&s, P0, &GLORY_SEEKER), bf(&s, P0, &HILL_GIANT));
    let (s, strategist) = play_face_down(&s, P0, &FRONTLINE_STRATEGIST);
    let s = resolve_top(&turn_face_up(&s, P0, strategist, 0));
    let s = attack(&to_declare_attackers(&s), P0, &[seeker, giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
}

/// Karona's Zealot: the damage goes to the target instead.
#[test]
fn karonas_zealot_passes_the_damage_on() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[KARONAS_ZEALOT, SHOCK])
        .mana(P0, ManaType::White, 8)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let (s, zealot) = play_face_down(&s, P0, &KARONAS_ZEALOT);
    let s = turn_face_up(&s, P0, zealot, 0);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = play(&resolve_top(&s), P0, &SHOCK, vec![Target::Object(zealot)]);
    assert_eq!(s.object(zealot).unwrap().damage, 0);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Trap Digger: a trapped land is sacrificed for 3 damage to an attacker.
#[test]
fn trap_digger_springs_a_trap() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TRAP_DIGGER, PLAINS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let (plains, forest) = (bf(&s, P0, &PLAINS), bf(&s, P0, &FOREST));
    let (giant, digger) = (bf(&s, P1, &HILL_GIANT), bf(&s, P0, &TRAP_DIGGER));
    let s = act(&s, GameAction::pass(P1));
    let target = vec![Target::Object(plains)];
    let s = resolve_top(&use_ability(&s, P0, &TRAP_DIGGER, "Put a trap", target).unwrap());
    let s = attack(&to_declare_attackers(&s), P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, digger, "Sacrifice a land");
    let spring = |land| {
        let target = vec![Target::Object(giant)];
        activate(&s, P0, digger, i, target, sacrificing(land))
    };
    assert!(spring(forest).is_err());
    let s = resolve_top(&spring(plains).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Wing Shards, with storm: the player sacrifices attackers of their choice,
/// one for each copy.
#[test]
fn wing_shards_storms_the_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT, STORM_CROW, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, WING_SHARDS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let (giant, crow) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &STORM_CROW));
    let s = attack(&to_declare_attackers(&s), P1, &[giant, crow], P0);
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let s = act(&s, GameAction::pass(P1));
    let shards = cast(
        &s,
        P0,
        &WING_SHARDS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut s = shards;
    for _ in 0..12 {
        s = match (&s.pending, s.find_on_battlefield(P1, &STORM_CROW)) {
            // The copy's target may be changed.
            (Some(_), _) if s.stack.len() == 2 => choose_targets(&s, P0, vec![Target::Player(P1)]),
            (Some(_), Some(crow)) => choose(&s, P1, vec![crow]),
            _ if s.stack.is_empty() => break,
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}
