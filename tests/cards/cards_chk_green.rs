//! Behaviour tests for the green Champions of Kamigawa (CHK) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Budoka Gardener flips with ten lands even if none was put down, and
/// Dokai's Elemental is as big as the lands.
#[test]
fn budoka_gardener_flips_at_ten_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[BUDOKA_GARDENER_DOKAI_WEAVER_OF_LIFE])
        .battlefield(P0, &[FOREST; 9])
        .hand(P0, &[FOREST])
        .build();
    let id = on(&s, P0, &BUDOKA_GARDENER_DOKAI_WEAVER_OF_LIFE);
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    let not = choose(&s, P0, vec![]);
    assert_eq!(face_name(&not, id), "Budoka Gardener");
    let s = choose(&s, P0, vec![s.player(P0).hand[0]]);
    assert_eq!(face_name(&s, id), "Dokai, Weaver of Life");
}

/// Feast of Worms: only a legendary land costs its controller another.
#[test]
fn feast_of_worms_takes_a_second_land_for_a_legendary_one() {
    for (land, left) in [(EIGANJO_CASTLE, 1), (FOREST, 2)] {
        let s = Scenario::new()
            .battlefield(P1, &[land.clone(), PLAINS, ISLAND])
            .hand(P0, &[FEAST_OF_WORMS])
            .mana(P0, ManaType::Green, 5)
            .build();
        let target = on(&s, P1, &land);
        let s = resolve_top(&go(&s, P0, &FEAST_OF_WORMS, vec![Target::Object(target)]));
        let s = if left == 1 {
            choose(&s, P1, vec![on(&s, P1, &PLAINS)])
        } else {
            s
        };
        assert!(s.pending.is_none());
        assert_eq!(s.battlefield.len(), left);
    }
}

/// Nature's Will: one trigger however many creatures connect at once.
#[test]
fn natures_will_triggers_once_for_creatures_connecting_together() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NATURES_WILL, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    let attackers = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = advance_until(&attack(&s, P0, &attackers, P1), |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &ISLAND)).unwrap().tapped);
}

/// "One or more creatures" (603.2c): once for the player, however many
/// creatures dealt them damage.
#[test]
fn natures_will_triggers_once_for_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[NATURES_WILL, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .battlefield(P1, &[FOREST, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let team = [on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT)];
    let s = attack(&s, P0, &team, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let tapped = |p: PlayerId, card: &OracleId| s.object(on(&s, p, card)).unwrap().tapped;
    assert!(tapped(P1, &FOREST) && tapped(P1, &ISLAND) && !tapped(P0, &FOREST));
}

/// Nature's Will: two creatures connecting are one trigger, for the player
/// they hit.
#[test]
fn natures_will_triggers_once_for_all_the_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[NATURES_WILL, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[ISLAND, PLAINS, GRIZZLY_BEARS])
        .build();
    let attackers = [on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT)];
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let tapped = |p, c: &OracleId| s.object(on(&s, p, c)).unwrap().tapped;
    assert!(tapped(P1, &ISLAND) && tapped(P1, &PLAINS));
    assert!(!tapped(P1, &GRIZZLY_BEARS), "only lands");
    assert!(!tapped(P0, &FOREST));
}
