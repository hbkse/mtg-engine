//! Behaviour tests for the blue Legends (LEG) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn mana_drain_pays_out_in_the_next_main_phase() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[HILL_GIANT])
        .hand(P0, &[MANA_DRAIN])
        .mana(P1, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 3)
        .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let giant = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_top(&cast(&s, P0, &MANA_DRAIN, giant, Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(
        (s.turn.active_player, s.turn.step),
        (P0, Step::PrecombatMain)
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 4);
}

/// "Until its next main phase" within one's own turn is the postcombat one.
#[test]
fn mana_drain_in_your_own_main_phase_pays_out_after_combat() {
    let s = Scenario::new()
        .hand(P0, &[ORNITHOPTER, MANA_DRAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::default());
    let thopter = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_top(&cast(&s, P0, &MANA_DRAIN, thopter, Payment::from_pool()));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PostcombatMain);
}

#[test]
fn brine_hag_shrinks_what_damaged_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRAW_WURM, HILL_GIANT])
        .battlefield(P1, &[BRINE_HAG])
        .build();
    let (wurm, giant) = (bf(&s, P0, &CRAW_WURM), bf(&s, P0, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&s, P0, &[wurm, giant], P1));
    let s = block(&s, P1, bf(&s, P1, &BRINE_HAG), wurm);
    let s = resolve_stack(&advance_until(&s, |s| !s.stack.is_empty()));
    // The Wurm has 2 damage marked, so at 0/2 it dies.
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_none());
    assert_eq!(s.power(giant), Some(3));
}

#[test]
fn enchantment_alteration_keeps_to_the_type() {
    let s = Scenario::new()
        .hand(P0, &[ENCHANTMENT_ALTERATION])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, CRAW_WURM])
        .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let pacifism = bf(&s, P0, &PACIFISM);
    let aura = vec![Target::Object(pacifism)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENCHANTMENT_ALTERATION,
        aura,
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let (giant, wurm) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &CRAW_WURM));
    assert_eq!(*candidates, vec![giant, wurm]);
    let s = choose(&s, P0, vec![wurm]);
    let on = s.object(pacifism).unwrap().attached_to;
    assert_eq!(on, Some(wurm));
}

/// "This turn, prevent damage a spell or ability that targets it causes."
#[test]
fn silhouette_stops_damage_from_what_targets_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[SILHOUETTE, SHOCK, PYROCLASM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let target = vec![Target::Object(bears)];
    let blue = Payment {
        pool: Some(vec![3, 4]),
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &SILHOUETTE, target.clone(), blue));
    let s = resolve_top(&cast(&s, P0, &SHOCK, target, Payment::from_pool()));
    assert_eq!(s.object(bears).unwrap().damage, 0);
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn land_equilibrium_costs_an_opponent_a_land() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[ISLAND])
        .battlefield(P0, &[LAND_EQUILIBRIUM, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let s = play_land(&s, P1, &ISLAND);
    let s = choose(&s, P1, vec![bf(&s, P1, &ISLAND)]);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    // An opponent with fewer lands is left alone.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[ISLAND])
        .battlefield(P0, &[LAND_EQUILIBRIUM, FOREST])
        .build();
    let s = play_land(&s, P1, &ISLAND);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

#[test]
fn puppet_master_returns_the_creature_and_itself() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PUPPET_MASTER, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let black = Payment {
        pool: Some(vec![0, 1, 2]),
        ..Payment::default()
    };
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![bears], black));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &PUPPET_MASTER).is_some());
}

#[test]
fn reverberation_turns_a_sorcery_on_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_AXE])
        .hand(P1, &[REVERBERATION])
        .mana(P0, ManaType::Red, 5)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_AXE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let axe = vec![Target::Object(spell_at(&s, 0))];
    let s = cast(&s, P1, &REVERBERATION, axe, Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (15, 20));
}

#[test]
fn telekinesis_holds_a_creature_for_two_untap_steps() {
    let s = Scenario::new()
        .hand(P0, &[TELEKINESIS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let target = vec![Target::Object(bears)];
    let mut s = resolve_top(&cast(&s, P0, &TELEKINESIS, target, Payment::from_pool()));
    for (turn, tapped) in [(2, true), (4, true), (6, false)] {
        s = advance_until(&s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep);
        assert_eq!(s.object(bears).unwrap().tapped, tapped, "turn {turn}");
    }
}

#[test]
fn venarian_gold_puts_a_creature_to_sleep() {
    let s = Scenario::new()
        .hand(P0, &[VENARIAN_GOLD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let target = vec![Target::Object(bears)];
    let s = cast_x(&s, P0, &VENARIAN_GOLD, target, 1, Payment::from_pool());
    let s = resolve_stack(&s);
    let sleep = CounterKind::Named("sleep".into());
    assert_eq!(s.object(bears).unwrap().counter(&sleep), 1);
    let s = resolve_stack(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.object(bears).unwrap().counter(&sleep), 0);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn psychic_purge_punishes_a_forced_discard() {
    let s = Scenario::new()
        .hand(P0, &[HYMN_TO_TOURACH])
        .hand(P1, &[PSYCHIC_PURGE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let hymn = cast(
        &s,
        P0,
        &HYMN_TO_TOURACH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(resolve_stack(&hymn).player(P0).life, 15);
}
