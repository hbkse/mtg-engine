//! Visions (VIS): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// It becomes an Aura on the creature; when it leaves, the creature's
/// controller sacrifices it. Cast on the opponent's turn it's sacrificed in
/// the cleanup step.
#[test]
fn necromancy_reanimates_and_goes_at_cleanup_when_cast_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[NECROMANCY])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let card = s.player(P1).graveyard[0];
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &NECROMANCY, vec![], Payment::from_pool()));
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(card)]));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let aura = s.find_on_battlefield(P0, &NECROMANCY).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert!(
        s.characteristics(aura)
            .unwrap()
            .subtypes
            .contains(&"Aura".to_string())
    );
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &NECROMANCY).is_none());
}

/// Desolation: at each end step, whoever tapped a land for mana that turn
/// sacrifices a land, and is dealt 2 damage if it was a Plains.
#[test]
fn desolation_punishes_whoever_tapped_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[DESOLATION, PLAINS, SOL_RING])
        .battlefield(P1, &[PLAINS, SWAMP])
        .build();
    let end = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        resolve_top(&s)
    };
    let tap = |s: &GameState, p, card: &OracleId| {
        let land = s.find_on_battlefield(p, card).unwrap();
        activate(s, p, land, 0, vec![], Payment::default()).unwrap()
    };
    // An artifact's mana isn't a land's, and nobody tapped one.
    let none = end(&tap(&s, P0, &SOL_RING));
    assert!(none.pending.is_none());
    assert_eq!(none.permanents_controlled_by(P0).len(), 3);
    let one = end(&tap(&s, P0, &PLAINS));
    assert!(one.find_on_battlefield(P0, &PLAINS).is_none());
    assert_eq!((one.player(P0).life, one.player(P1).life), (18, 20));
    assert_eq!(one.permanents_controlled_by(P1).len(), 2);
    // Theirs, choosing which.
    let both = tap(&s, P0, &PLAINS);
    let both = act(&both, GameAction::pass(P0));
    let both = end(&tap(&both, P1, &SWAMP));
    let swamp = both.find_on_battlefield(P1, &SWAMP).unwrap();
    assert!(
        both.find_on_battlefield(P0, &PLAINS).is_some(),
        "sacrificed at the same time"
    );
    let both = choose(&both, P1, vec![swamp]);
    assert!(both.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(both.find_on_battlefield(P1, &SWAMP).is_none());
    assert_eq!((both.player(P0).life, both.player(P1).life), (18, 20));
}

/// Forbidden Ritual: a nontoken permanent for 2 life, a permanent or a card
/// of the opponent's; repeated as often as you like.
#[test]
fn forbidden_ritual_repeats_while_you_sacrifice() {
    let s = pool_for(Scenario::new(), P0, "{2}{B}{B}")
        .hand(P0, &[FORBIDDEN_RITUAL])
        .battlefield(P0, &[SWAMP, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[SHOCK])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORBIDDEN_RITUAL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let paid = choose(&s, P1, vec![shock]);
    assert_eq!((paid.player(P1).life, paid.player(P1).hand.len()), (20, 0));
    let declined = choose(&s, P1, vec![]);
    assert_eq!(declined.player(P1).life, 18);
    // Again: the Swamp, the last one.
    let again = option(&declined, P0, 1);
    assert!(again.find_on_battlefield(P0, &SWAMP).is_none());
    let again = choose(&again, P1, vec![]);
    assert_eq!(again.player(P1).life, 16);
    let done = option(&declined, P0, 0);
    assert!(done.pending.is_none() && done.stack.is_empty());
    assert!(done.find_on_battlefield(P0, &SWAMP).is_some());
}

/// Infernal Harvest: X Swamps returned, X damage divided.
#[test]
fn infernal_harvest_divides_x_damage() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}")
        .hand(P0, &[INFERNAL_HARVEST])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .build();
    let harvest = s.find_in_hand(P0, &INFERNAL_HARVEST).unwrap();
    let swamps = s.permanents_controlled_by(P0);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let go = |x: u32, targets: &[ObjectId]| {
        let payment = Payment {
            additional: swamps
                .iter()
                .take(x as usize)
                .copied()
                .map(AdditionalCost::Return)
                .collect(),
            ..Payment::from_pool()
        };
        let targets = targets.iter().copied().map(Target::Object).collect();
        let action = GameAction::cast(P0, harvest)
            .x(x)
            .targets(targets)
            .payment(payment)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(go(2, &[giant, giant, elves]).is_err());
    assert!(go(0, &[]).is_ok());
    let s = go(3, &[giant, giant, elves]).unwrap();
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(s.object(elves).is_none());
}

/// Pillar Tombs of Aku: a creature each upkeep, or 5 life and the Tombs go.
#[test]
fn pillar_tombs_want_a_creature_or_five_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PILLAR_TOMBS_OF_AKU])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    let fed = choose(&s, P1, vec![bears]);
    assert_eq!(fed.player(P1).life, 20);
    assert!(fed.find_on_battlefield(P0, &PILLAR_TOMBS_OF_AKU).is_some());
    let not = choose(&s, P1, vec![]);
    assert_eq!(not.player(P1).life, 15);
    assert!(not.find_on_battlefield(P0, &PILLAR_TOMBS_OF_AKU).is_none());
}

/// Vampirism: +1/+1 for each other creature you control, which get -1/-1.
#[test]
fn vampirism_feeds_on_your_others() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, AIR_ELEMENTAL])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &VAMPIRISM, P0, &GRIZZLY_BEARS)
        .build();
    let power = |p, c: &OracleId| s.power(s.find_on_battlefield(p, c).unwrap());
    assert_eq!(power(P0, &GRIZZLY_BEARS), Some(4));
    assert_eq!(power(P0, &HILL_GIANT), Some(2));
    assert_eq!(power(P1, &HILL_GIANT), Some(3));
}

/// Kaervek's Spite: everything you control and hold, for 5 life.
#[test]
fn kaerveks_spite_costs_everything() {
    let s = pool_for(Scenario::new(), P0, "{B}{B}{B}")
        .hand(P0, &[KAERVEKS_SPITE, SHOCK])
        .battlefield(P0, &[SWAMP, GRIZZLY_BEARS])
        .build();
    let s = cast(
        &s,
        P0,
        &KAERVEKS_SPITE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.permanents_controlled_by(P0).is_empty() && s.player(P0).hand.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Brood of Cockroaches: back in hand at the next end step, for 1 life.
#[test]
fn brood_of_cockroaches_comes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[BROOD_OF_COCKROACHES])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let it = s.find_on_battlefield(P0, &BROOD_OF_COCKROACHES).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(it)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (20, 0));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_in_hand(P0, &BROOD_OF_COCKROACHES).is_some());
}
