//! Behaviour tests for the red Nemesis (NEM) cards: each test puts the card
//! in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn printed(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional,
        ..Payment::default()
    }
}

fn paying(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn all_on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|&id| {
            let o = s.object(id).unwrap();
            o.controller == p && o.card.oracle_id.as_ref() == Some(card)
        })
        .collect()
}

/// Arc Mage divides 2 damage among one or two targets, never none (ruling).
#[test]
fn arc_mage_divides_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ARC_MAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let m = bf(&s, P0, &ARC_MAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, m, "divided");
    let cost = paying(vec![AdditionalCost::Discard(
        s.find_in_hand(P0, &FOREST).unwrap(),
    )]);
    assert!(activate(&s, P0, m, i, vec![], cost.clone()).is_err());
    let split = vec![obj(bears), Target::Player(P1)];
    let split = resolve_top(&activate(&s, P0, m, i, split, cost.clone()).unwrap());
    assert_eq!(split.player(P1).life, 19);
    assert!(split.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let one = vec![obj(bears); 2];
    let one = resolve_top(&activate(&s, P0, m, i, one, cost).unwrap());
    assert!(one.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// With one of the two targets gone, the other still takes only its share.
#[test]
fn arc_mage_keeps_its_division_when_a_target_becomes_illegal() {
    let s = Scenario::new()
        .battlefield(P0, &[ARC_MAGE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let m = bf(&s, P0, &ARC_MAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, m, "divided");
    let cost = paying(vec![AdditionalCost::Discard(
        s.find_in_hand(P0, &FOREST).unwrap(),
    )]);
    let s = activate(&s, P0, m, i, vec![obj(bears), obj(giant)], cost).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

#[test]
fn bola_warrior_stops_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLA_WARRIOR, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let w = bf(&s, P0, &BOLA_WARRIOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, w, "can't block");
    let cost = paying(vec![AdditionalCost::Discard(
        s.find_in_hand(P0, &FOREST).unwrap(),
    )]);
    let s = resolve_top(&activate(&s, P0, w, i, vec![obj(bears)], cost).unwrap());
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
}

/// Downhill Charge: X is counted as it resolves, after a Mountain sacrificed
/// to pay for it.
#[test]
fn downhill_charge_counts_the_mountains_left() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[DOWNHILL_CHARGE])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let cost = printed(vec![AdditionalCost::Sacrifice(mountain)]);
    let s = resolve_top(&cast(&s, P0, &DOWNHILL_CHARGE, vec![obj(bears)], cost));
    assert_eq!(pt(&s, bears), (4, 2));
}

/// Ancient Hydra: {1} and a fade counter ping any target.
#[test]
fn ancient_hydra_pings_any_target() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_HYDRA])
        .counters(P0, &ANCIENT_HYDRA, CounterKind::fade(), 3)
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hydra = bf(&s, P0, &ANCIENT_HYDRA);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let i = ability_index(&s, hydra, "It deals 1 damage");
    let ping = |s: &GameState, t: Target| activate(s, P0, hydra, i, vec![t], Payment::from_pool());
    let s = resolve_top(&ping(&s, obj(elves)).unwrap());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    let s = resolve_top(&ping(&s, Target::Player(P1)).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(ping(&s, Target::Player(P1)).is_err(), "no mana for {{1}}");
}

#[test]
fn flame_rift_hits_each_player() {
    let s = Scenario::new()
        .hand(P0, &[FLAME_RIFT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &FLAME_RIFT, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
}

#[test]
fn flowstone_overseer_and_wall_trade_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWSTONE_OVERSEER, FLOWSTONE_WALL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let o = bf(&s, P0, &FLOWSTONE_OVERSEER);
    let w = bf(&s, P0, &FLOWSTONE_WALL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, o, "+1/-1");
    let j = ability_index(&s, w, "+1/-1");
    let s = resolve_top(&activate(&s, P0, o, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bears), (3, 1));
    let s = resolve_top(&activate(&s, P0, o, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&activate(&s, P0, w, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, w), (1, 5));
    assert!(s.has_keyword(w, Keyword::Defender));
}

#[test]
fn flowstone_strike_gives_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FLOWSTONE_STRIKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLOWSTONE_STRIKE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 1));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn flowstone_surge_changes_only_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWSTONE_SURGE, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 1));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

/// P0's `attacker` attacks into P1's Llanowar Elves, which blocks it; the
/// Laccolith trigger targets P1's Hill Giant. `extra` is in P0's hand.
fn laccolith(attacker: OracleId, extra: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(&attacker))
        .battlefield(P1, &[LLANOWAR_ELVES, HILL_GIANT])
        .hand(P0, extra)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let me = bf(&s, P0, &attacker);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[me], P1));
    let s = try_declare_blocks(&s, P1, &[(elves, me)]).unwrap();
    (choose_targets(&s, P0, vec![obj(giant)]), me)
}

fn after_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::PostcombatMain)
}

/// The four Laccolith creatures: dealing their power to the target instead of
/// combat damage, or declining and dealing combat damage.
#[test]
fn laccoliths_deal_damage_to_a_creature_or_combat_damage() {
    for (card, power) in [
        (LACCOLITH_WHELP, 1),
        (LACCOLITH_GRUNT, 2),
        (LACCOLITH_WARRIOR, 3),
        (LACCOLITH_TITAN, 6),
    ] {
        let (s, _) = laccolith(card.clone(), &[]);
        let giant = bf(&s, P1, &HILL_GIANT);
        let used = option(&resolve_top(&s), P0, 1);
        let used = act(&used, GameAction::pass(P0));
        match used.object(giant) {
            Some(g) if power < 3 => assert_eq!(g.damage, power, "{card}"),
            other => assert!(other.is_none() && power >= 3, "{card}"),
        }
        assert!(
            after_combat(&used)
                .find_on_battlefield(P1, &LLANOWAR_ELVES)
                .is_some(),
            "{card}: no combat damage"
        );
        let declined = after_combat(&option(&resolve_top(&s), P0, 0));
        assert!(declined.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
        assert_eq!(declined.object(giant).unwrap().damage, 0);
    }
}

/// With the target gone the ability does nothing, so combat damage is dealt
/// (rule 608.2b); with the Laccolith itself gone it still deals damage equal
/// to the power it last had (rule 608.2h).
#[test]
fn laccolith_grunt_loses_its_target_or_itself() {
    let (s, _) = laccolith(LACCOLITH_GRUNT, &[LIGHTNING_BOLT]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    let s2 = resolve_top(&s2);
    assert!(s2.pending.is_none());
    assert!(
        after_combat(&s2)
            .find_on_battlefield(P1, &LLANOWAR_ELVES)
            .is_none()
    );

    let (s, me) = laccolith(LACCOLITH_GRUNT, &[LIGHTNING_BOLT]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(me)],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Laccolith Rig: the Rig's controller decides even on an opponent's
/// attacker; "it" stays that creature if the Rig leaves after the trigger.
#[test]
fn laccolith_rig_uses_the_creature_that_became_blocked() {
    for accept in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[HILL_GIANT])
            .battlefield(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
            .attached(P0, &LACCOLITH_RIG, P1, &HILL_GIANT)
            .hand(P0, &[NATURALIZE])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let elves = bf(&s, P0, &LLANOWAR_ELVES);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let rig = bf(&s, P0, &LACCOLITH_RIG);
        let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
        let s = try_declare_blocks(&s, P0, &[(elves, giant)]).unwrap();
        let s = choose_targets(&s, P0, vec![obj(bears)]);
        let mut s = act(&s, GameAction::pass(P1));
        s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
        let s = resolve_top(&cast(
            &s,
            P0,
            &NATURALIZE,
            vec![obj(rig)],
            Payment::from_pool(),
        ));
        assert!(s.object(rig).is_none());
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(accept));
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.object(bears).is_none(), accept, "3 damage to the Bears");
        assert_eq!(
            s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some(),
            accept,
            "accept {accept}"
        );
    }
}

/// A creature that an effect makes blocked triggers the ability too (ruling).
#[test]
fn laccolith_whelp_triggers_when_fog_patch_blocks_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LACCOLITH_WHELP])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[FOG_PATCH])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let whelp = bf(&s, P0, &LACCOLITH_WHELP);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[whelp], P1));
    let s = try_declare_blocks(&s, P1, &[]).unwrap();
    let mut s = act(&s, GameAction::pass(P0));
    s.player_mut(P1).mana_pool.add(ManaType::Green, 2);
    let s = resolve_top(&cast(&s, P1, &FOG_PATCH, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

#[test]
fn mogg_alarm_sacrifices_two_mountains_for_two_goblins() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[MOGG_ALARM])
        .build();
    let m = all_on_battlefield(&s, P0, &MOUNTAIN);
    let one = printed(vec![AdditionalCost::Sacrifice(m[0])]);
    assert!(try_cast(&s, P0, &MOGG_ALARM, vec![], one).is_err());
    let both = printed(m.iter().map(|&i| AdditionalCost::Sacrifice(i)).collect());
    let s = resolve_top(&cast(&s, P0, &MOGG_ALARM, vec![], both));
    assert_eq!(s.battlefield.len(), 2);
    for &id in &s.battlefield {
        assert!(s.characteristics(id).unwrap().has_subtype("Goblin"));
        assert_eq!(pt(&s, id), (1, 1));
    }
}

/// Mogg Salvage: free with their Island and your Mountain, as it's cast
/// (ruling).
#[test]
fn mogg_salvage_is_free_against_an_island() {
    let scenario = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .battlefield(P1, &[SOL_RING])
            .hand(P0, &[MOGG_SALVAGE])
            .build()
    };
    for (mine, theirs) in [
        (&[MOUNTAIN][..], &[][..]),
        (&[][..], &[ISLAND][..]),
        (&[MOUNTAIN, ISLAND][..], &[][..]),
    ] {
        let s = scenario(mine, theirs);
        let ring = bf(&s, P1, &SOL_RING);
        assert!(try_cast(&s, P0, &MOGG_SALVAGE, vec![obj(ring)], printed(vec![])).is_err());
    }
    let s = scenario(&[MOUNTAIN], &[ISLAND]);
    let ring = bf(&s, P1, &SOL_RING);
    let s = cast(&s, P0, &MOGG_SALVAGE, vec![obj(ring)], printed(vec![]));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Mogg Toady attacks and blocks only while its controller has strictly more
/// creatures.
#[test]
fn mogg_toady_needs_more_creatures_to_attack_or_block() {
    for (mine, can) in [(1, false), (2, true)] {
        let extra = vec![GRIZZLY_BEARS; mine - 1];
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MOGG_TOADY])
            .battlefield(P0, &extra)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let toady = bf(&s, P0, &MOGG_TOADY);
        assert_eq!(try_declare_attack(&s, P0, &[toady], P1).is_ok(), can);

        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[MOGG_TOADY])
            .battlefield(P1, &extra)
            .build();
        let giant = bf(&s, P0, &HILL_GIANT);
        let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
        let toady = bf(&s, P1, &MOGG_TOADY);
        assert_eq!(try_declare_blocks(&s, P1, &[(toady, giant)]).is_ok(), can);
    }
}

/// Moggcatcher finds a Goblin permanent card, or nothing (ruling).
#[test]
fn moggcatcher_finds_a_goblin() {
    let s = Scenario::new()
        .battlefield(P0, &[MOGGCATCHER])
        .library(P0, &[SHRIEKING_MOGG, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let c = bf(&s, P0, &MOGGCATCHER);
    let i = ability_index(&s, c, "Search your library");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    assert!(
        choose(&s, P0, vec![])
            .find_on_battlefield(P0, &SHRIEKING_MOGG)
            .is_none()
    );
    let mogg = find_in_library(&s, P0, &SHRIEKING_MOGG).unwrap();
    let s = choose(&s, P0, vec![mogg]);
    assert!(s.find_on_battlefield(P0, &SHRIEKING_MOGG).is_some());
}

/// Rupture: the sacrificed creature's power, to each creature without flying
/// and each player; flyers are spared.
#[test]
fn rupture_damages_the_grounded_and_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[RUPTURE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &RUPTURE, vec![], Payment::from_pool()));
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 0);
}

#[test]
fn rupture_without_a_creature_does_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RUPTURE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &RUPTURE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Rupture with casualty (Silverquill, the Disputant) paid with the only
/// creature: neither the copy nor the spell sacrifices anything, so "that
/// creature's power" is 0 (rules 608.2c, 608.2h).
#[test]
fn rupture_ignores_a_creature_sacrificed_for_casualty() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERQUILL_THE_DISPUTANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RUPTURE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let quill = bf(&s, P0, &SILVERQUILL_THE_DISPUTANT);
    let s = cast(
        &s,
        P0,
        &RUPTURE,
        vec![],
        paying(vec![AdditionalCost::Casualty(quill)]),
    );
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert!(s.object(quill).is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// A creature that can't be sacrificed (a Warrior token in Zurgo's end step)
/// isn't a choice for Rupture: Zurgo is sacrificed (rules 608.2d, 701.21a).
#[test]
fn rupture_must_sacrifice_a_creature_that_can_be() {
    let s = Scenario::new()
        .battlefield(P0, &[ZURGO_THUNDERS_DECREE, LEYLINE_OF_ANTICIPATION])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RUPTURE])
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let zurgo = bf(&s, P0, &ZURGO_THUNDERS_DECREE);
    let s = resolve_stack(&attack(&s, P0, &[zurgo], P1));
    let mut s = resolve_stack(&advance_until(&s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    let (mine, theirs) = (s.player(P0).life, s.player(P1).life);
    let power = s.power(zurgo).unwrap();
    for mountain in all_on_battlefield(&s, P0, &MOUNTAIN) {
        s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    }
    let s = resolve_top(&cast(&s, P0, &RUPTURE, vec![], Payment::from_pool()));
    assert!(
        s.pending.is_none(),
        "no choice: only Zurgo can be sacrificed"
    );
    assert!(s.object(zurgo).is_none());
    assert_eq!(s.player(P0).life, mine - power);
    assert_eq!(s.player(P1).life, theirs - power);
}

#[test]
fn shrieking_mogg_taps_all_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHRIEKING_MOGG])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SHRIEKING_MOGG, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().tapped);
    let mogg = bf(&s, P0, &SHRIEKING_MOGG);
    assert!(!s.object(mogg).unwrap().tapped);
    assert!(s.has_keyword(mogg, Keyword::Haste));
}

fn charge(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("charge".into()))
}

/// Mana Cache: a counter for each untapped land of the player whose end
/// step it is; on their own turn before that step either player may spend
/// them, and the client offers it to them as a mana source.
#[test]
fn mana_cache_stores_unused_lands_for_any_player() {
    let s = Scenario::new()
        .battlefield(P0, &[MANA_CACHE, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST])
        .battlefield_tapped(P1, &[FOREST])
        .hand(P1, &[ORNITHOPTER, MIND_STONE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cache = s.find_on_battlefield(P0, &MANA_CACHE).unwrap();
    let mana = s
        .abilities_of(cache)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert_eq!(charge(&s, cache), 1, "P0's one untapped land");
    assert!(
        activate(&s, P0, cache, mana, vec![], Payment::default()).is_err(),
        "the end step has begun"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let stone = s.find_in_hand(P1, &MIND_STONE).unwrap();
    // One counter and a Forest pay for a two-mana artifact.
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let sources = [(cache, mana), (forests[0], 0)]
        .map(|(source, ability)| ManaSource::new(source, ability, None))
        .to_vec();
    assert!(
        queries::mana_sources(&s, P1)
            .iter()
            .any(|m| m.object == cache)
    );
    let paid = Payment {
        mana_sources: sources,
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P1, stone, vec![], paid).unwrap());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
    assert_eq!(charge(&s, cache), 0);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert_eq!(charge(&s, cache), 2, "P1's untapped lands");
}

/// Stronghold Gambit: the cards are chosen unseen, then revealed; of the
/// creature cards the one with the lowest mana value enters under its
/// owner's control, the others stay in hand (ruling).
#[test]
fn stronghold_gambit_puts_the_cheapest_creature_onto_the_battlefield() {
    let play = |theirs: &OracleId| {
        let s = Scenario::new()
            .hand(P0, &[STRONGHOLD_GAMBIT, HILL_GIANT, LIGHTNING_BOLT])
            .hand(P1, &[theirs.clone(), MOUNTAIN])
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &STRONGHOLD_GAMBIT,
            vec![],
            Payment::from_pool(),
        ));
        let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
        let s = choose(&s, P0, vec![giant]);
        assert!(!s.visible_to(giant, P1));
        let card = s.find_in_hand(P1, theirs).unwrap();
        choose(&s, P1, vec![card])
    };
    let s = play(&GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    // A land, whose mana value is 0, isn't a creature card.
    let s = play(&FOREST);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    // Tied: both.
    let s = play(&HILL_GIANT);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}
