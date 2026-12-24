//! Commander 2018 (C18): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Bloodtracker grows for {B} and 2 life, and draws a card for each +1/+1
/// counter it had as it left the battlefield, however it left.
#[test]
fn bloodtracker_draws_for_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODTRACKER])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let tracker = bf(&s, P0, &BLOODTRACKER);
    let mut s = s;
    for _ in 0..3 {
        s = resolve_top(&use_ability(&s, P0, &BLOODTRACKER, "counter on this", vec![]).unwrap());
    }
    assert_eq!(pt(&s, tracker), (5, 5));
    assert_eq!(s.player(P0).life, 14);
    let s = resolve_top(&play(&s, P0, &UNSUMMON, vec![Target::Object(tracker)]));
    assert_eq!(s.player(P0).hand.len(), 4, "itself and three cards");
}

/// Entreat the Dead returns exactly X creature cards from your graveyard:
/// {X}{X}{B}{B}{B}, or {X}{B}{B} for its miracle cost.
#[test]
fn entreat_the_dead_returns_x_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ENTREAT_THE_DEAD])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 7)
        .build();
    let card = s.find_in_hand(P0, &ENTREAT_THE_DEAD).unwrap();
    let find = |p, c: OracleId| Target::Object(s.find_in_graveyard(p, &c).unwrap());
    let (bears, giant) = (find(P0, GRIZZLY_BEARS), find(P0, HILL_GIANT));
    let cast = |x, targets: Vec<Target>| {
        let action = GameAction::cast(P0, card)
            .x(x)
            .targets(targets)
            .payment(Payment::from_pool());
        apply(&s, action.build(), &ApplyFlags::NONE)
    };
    assert!(cast(2, vec![bears]).is_err(), "exactly X");
    assert!(cast(2, vec![bears, find(P0, SOL_RING)]).is_err());
    assert!(cast(2, vec![bears, find(P1, SERRA_ANGEL)]).is_err());
    let s = resolve_top(&cast(2, vec![bears, giant]).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());

    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[SWAMP; 4])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[ENTREAT_THE_DEAD])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&option(&s, P0, 1));
    let targets = s
        .player(P0)
        .graveyard
        .iter()
        .map(|c| Target::Object(*c))
        .collect();
    let action = GameAction::cast(P0, s.find_in_hand(P0, &ENTREAT_THE_DEAD).unwrap())
        .x(2)
        .targets(targets)
        .payment(Payment {
            alternative: Some(AlternativeCost::Miracle),
            ..Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP))
        });
    let s = resolve_top(&act(&s, action.build()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Loyal Subordinate: each opponent loses 3 life with your commander.
#[test]
fn loyal_subordinate_drains_with_your_commander() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&LOYAL_SUBORDINATE))
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    let s = Scenario::new()
        .battlefield(P0, &[LOYAL_SUBORDINATE])
        .build();
    let s = to_declare_attackers(&s);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.has_keyword(bf(&s, P0, &LOYAL_SUBORDINATE), Keyword::Menace));
}

/// Night Incarnate leaving gives all creatures -3/-3: evoked, it's
/// sacrificed as it enters.
#[test]
fn night_incarnate_evoked_shrinks_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .hand(P0, &[NIGHT_INCARNATE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let evoke = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &NIGHT_INCARNATE, vec![], evoke));
    assert!(s.has_keyword(bf(&s, P0, &NIGHT_INCARNATE), Keyword::Deathtouch));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &NIGHT_INCARNATE).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(pt(&s, bf(&s, P1, &CRAW_WURM)), (3, 1));
}

/// Sower of Discord: with two players, both are the chosen ones: damage to
/// either makes the other lose that much life, which isn't damage. Damage to
/// both at once triggers for each.
#[test]
fn sower_of_discord_shares_the_damage() {
    let s = Scenario::new()
        .hand(
            P0,
            &[SOWER_OF_DISCORD, LIGHTNING_BOLT, LIGHTNING_BOLT, EARTHQUAKE],
        )
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = play(&s, P0, &SOWER_OF_DISCORD, vec![]);
    assert!(s.pending.is_none(), "nothing to choose");
    let life = |s: &GameState| (s.player(P0).life, s.player(P1).life);
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(life(&s), (17, 17));
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
    assert_eq!(life(&s), (14, 14));
    let quake = cast_x(&s, P0, &EARTHQUAKE, vec![], 2, Payment::from_pool());
    let s = resolve_top(&quake);
    assert_eq!((life(&s), s.stack.len()), ((12, 12), 2));
    assert_eq!(life(&resolve_stack(&s)), (10, 10));
}

/// Sower of Discord: a permanent that became a copy of it after it entered
/// has no chosen players.
#[test]
fn sower_of_discord_without_a_choice_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[SOWER_OF_DISCORD])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mut s = s;
    let sower = bf(&s, P0, &SOWER_OF_DISCORD);
    s.object_mut(sower).unwrap().chosen_player = None;
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(s.stack.is_empty());
}

/// Skull Storm with a copy: the opponent sacrifices a creature of their
/// choice, or loses half their life, rounded up, counted as each resolves.
#[test]
fn skull_storm_takes_creatures_or_half_the_life() {
    let base = |creatures: &[OracleId]| {
        let s = Scenario::new()
            .card_in_command_zone(P0, test_commander())
            .card_in_hand(P0, with_commanders(&SKULL_STORM))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, creatures)
            .life(P1, 15)
            .mana(P0, ManaType::Black, 9)
            .build();
        let s = resolve_top(&cast_from(&s, P0, s.command[0], vec![], Payment::default()).unwrap());
        let storm = s.player(P0).hand[0];
        let s = resolve_top(&cast_from(&s, P0, storm, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.stack.len(), 2);
        resolve_top(&s)
    };
    let s = base(&[]);
    assert_eq!(s.player(P1).life, 7);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 3));
    let s = base(&[HILL_GIANT, CRAW_WURM]);
    let s = resolve_top(&choose(&s, P1, vec![bf(&s, P1, &HILL_GIANT)]));
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_none());
    assert_eq!(s.player(P1).life, 15);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}
