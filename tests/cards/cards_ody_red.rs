//! Behaviour tests for the red Odyssey (ODY) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Impulsive Maneuvers: a flip for each attacking creature; its combat
/// damage is doubled or prevented.
#[test]
fn impulsive_maneuvers_flips_for_each_attacker() {
    let mut seen = vec![];
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[IMPULSIVE_MANEUVERS, GRIZZLY_BEARS, HILL_GIANT])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
        assert_eq!(s.stack.len(), 2);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        seen.push(20 - s.player(P1).life);
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen, [0, 4, 6, 10]);
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Blazing Salvo: the creature's controller takes 5, or the creature takes 3.
#[test]
fn blazing_salvo_gives_the_controller_the_choice() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BLAZING_SALVO])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLAZING_SALVO,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    let hurt = option(&s, P1, 0);
    assert_eq!(hurt.player(P1).life, 15);
    assert!(hurt.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Bomb Squad: the fourth fuse counter goes off for the creature's
/// controller.
#[test]
fn bomb_squad_blows_up_at_four_counters() {
    let fuse = CounterKind::Named("fuse".into());
    let s = Scenario::new()
        .battlefield(P0, &[BOMB_SQUAD])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .counters(P1, &AIR_ELEMENTAL, fuse.clone(), 3)
        .build();
    let squad = s.find_on_battlefield(P0, &BOMB_SQUAD).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = activate(&s, P0, squad, 0, vec![obj(air)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 16));
    assert!(s.stack.is_empty());
}

/// Demoralize: everything has menace, and at threshold nothing blocks.
#[test]
fn demoralize_stops_blocks_at_threshold() {
    for (cards, blocks) in [(6, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS, WIND_DRAKE])
            .graveyard(P0, &vec![FOREST; cards])
            .hand(P0, &[DEMORALIZE])
            .mana(P0, ManaType::Red, 3)
            .build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let a = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let b = s.find_on_battlefield(P1, &WIND_DRAKE).unwrap();
        let s = resolve_top(&cast(&s, P0, &DEMORALIZE, vec![], Payment::from_pool()));
        assert!(s.has_keyword(giant, Keyword::Menace));
        let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PostcombatMain
                || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        if blocks {
            assert!(try_declare_blocks(&s, P1, &[(a, giant)]).is_err());
            assert!(try_declare_blocks(&s, P1, &[(a, giant), (b, giant)]).is_ok());
        } else {
            assert!(try_declare_blocks(&s, P1, &[(a, giant), (b, giant)]).is_err());
        }
    }
}

/// Dwarven Recruiter: the Dwarves go on top in the order chosen.
#[test]
fn dwarven_recruiter_stacks_the_dwarves() {
    let s = Scenario::new()
        .hand(P0, &[DWARVEN_RECRUITER])
        .library(P0, &[FOREST, DWARVEN_GRUNT, FOREST, PARDIC_MINER, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let grunt = find_in_library(&s, P0, &DWARVEN_GRUNT).unwrap();
    let miner = find_in_library(&s, P0, &PARDIC_MINER).unwrap();
    let s = cast(&s, P0, &DWARVEN_RECRUITER, vec![], Payment::from_pool());
    let s = choose(&resolve_stack(&s), P0, vec![grunt, miner]);
    let s = choose(&s, P0, vec![miner, grunt]);
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 5);
    assert_eq!(lib[..2], [miner, grunt]);
}

/// Liquid Fire: X to the creature, 5 minus X to its controller.
#[test]
fn liquid_fire_splits_five() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIQUID_FIRE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &LIQUID_FIRE).unwrap();
    let go = |x| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![obj(giant)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(6).is_err());
    let s = resolve_top(&go(3).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Mad Dog: sacrificed in a turn it stayed home, unless it's new.
#[test]
fn mad_dog_must_attack() {
    let s = Scenario::new().battlefield(P0, &[MAD_DOG]).build();
    let dog = s.find_on_battlefield(P0, &MAD_DOG).unwrap();
    assert!(
        through_end_step(&s)
            .find_in_graveyard(P0, &MAD_DOG)
            .is_some()
    );
    let s = through_end_step(&hit_unblocked(&s, dog));
    assert!(s.find_on_battlefield(P0, &MAD_DOG).is_some());
    let (s, _) = cast_creature(&MAD_DOG, "{1}{R}");
    assert!(
        through_end_step(&s)
            .find_on_battlefield(P0, &MAD_DOG)
            .is_some()
    );
}

/// Mine Layer: a mined land is destroyed as it's tapped; the mines go with
/// the Mine Layer.
#[test]
fn mine_layer_mines_lands() {
    let mine = CounterKind::Named("mine".into());
    let s = Scenario::new()
        .battlefield(P0, &[MINE_LAYER, MOUNTAIN])
        .counters(P0, &MOUNTAIN, mine.clone(), 2)
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let layer = s.find_on_battlefield(P0, &MINE_LAYER).unwrap();
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let shock = cast(&s, P0, &SHOCK, vec![obj(layer)], Payment::from_pool());
    let shock = resolve_stack(&shock);
    assert_eq!(shock.object(land).unwrap().counter(&mine), 0);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[land]),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
}

/// Obstinate Familiar: a draw may be skipped, each on its own.
#[test]
fn obstinate_familiar_may_skip_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSTINATE_FAMILIAR])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let s = option(&option(&s, P0, 1), P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Pardic Firecat counts for Flame Burst, in the graveyard only.
#[test]
fn pardic_firecat_counts_as_flame_burst() {
    let s = Scenario::new()
        .hand(P0, &[FLAME_BURST])
        .graveyard(P0, &[PARDIC_FIRECAT, FLAME_BURST])
        .battlefield(P0, &[PARDIC_FIRECAT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLAME_BURST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
}

/// Price of Glory: only on another player's turn.
#[test]
fn price_of_glory_destroys_lands_tapped_out_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PRICE_OF_GLORY, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 2);
    assert!(resolve_stack(&s).find_in_graveyard(P1, &MOUNTAIN).is_some());
}

/// Rites of Initiation: any number, at random.
#[test]
fn rites_of_initiation_pumps_for_each_discarded_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RITES_OF_INITIATION, SHOCK, OPT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITES_OF_INITIATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 2);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
}

/// Savage Firecat shrinks for each land tapped for mana.
#[test]
fn savage_firecat_shrinks_with_your_lands() {
    let s = Scenario::new()
        .hand(P0, &[SAVAGE_FIRECAT])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(&s, P0, &SAVAGE_FIRECAT, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    let cat = s.find_on_battlefield(P0, &SAVAGE_FIRECAT).unwrap();
    assert_eq!(s.power(cat), Some(7));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(resolve_top(&s).power(cat), Some(6));
}

/// Steam Vines: the land's controller is damaged and moves the Aura.
#[test]
fn steam_vines_moves_to_the_land_they_choose() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[MOUNTAIN, ISLAND])
        .attached(P0, &STEAM_VINES, P1, &MOUNTAIN)
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let vines = s.find_on_battlefield(P0, &STEAM_VINES).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    );
    let s = choose(&resolve_top(&s), P1, vec![forest]);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_some());
    let o = s.object(vines).unwrap();
    assert_eq!((o.attached_to, o.controller), (Some(forest), P0));
}

/// Whipkeeper: the damage dealt this turn, counted even once healed.
#[test]
fn whipkeeper_doubles_the_damage_already_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIPKEEPER])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let whip = s.find_on_battlefield(P0, &WHIPKEEPER).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![obj(air)], Payment::from_pool()));
    let s = activate(&s, P0, whip, 0, vec![obj(air)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
}

/// Recoup: a sorcery's flashback cost is its mana cost.
#[test]
fn recoup_gives_flashback() {
    let s = Scenario::new()
        .hand(P0, &[RECOUP])
        .graveyard(P0, &[TREMBLE, SHOCK])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let tremble = s.find_in_graveyard(P0, &TREMBLE).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let pool = Payment::from_pool();
    assert!(try_cast(&s, P0, &RECOUP, vec![obj(shock)], pool.clone()).is_err());
    let s = resolve_top(&cast(&s, P0, &RECOUP, vec![obj(tremble)], pool));
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, tremble, vec![], flashback).unwrap());
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_some());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}
