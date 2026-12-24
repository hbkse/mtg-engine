//! Behaviour tests for the colorless Prophecy (PCY) cards, against their oracle text and
//! rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// `p` activates `source`'s ability whose text contains `fragment`.
fn pcy_use(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    activate(
        s,
        p,
        source,
        ability_index(s, source, fragment),
        targets,
        payment,
    )
}

/// Keldon Battlewagon: grows by the power of each creature tapped for it, and
/// is sacrificed at the end of a combat it attacked in; it can't block.
#[test]
fn keldon_battlewagon_is_pushed_once() {
    let s = Scenario::new()
        .battlefield(P0, &[KELDON_BATTLEWAGON, HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let wagon = s.find_on_battlefield(P0, &KELDON_BATTLEWAGON).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[wagon], P1);
    let push = |s: &GameState, card: &OracleId| {
        let creature = s.find_on_battlefield(P0, card).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![creature])],
            ..Payment::default()
        };
        pcy_use(s, P0, wagon, "Tap an untapped", vec![], payment)
    };
    let s = resolve_top(&push(&s, &HILL_GIANT).unwrap());
    assert!(push(&s, &HILL_GIANT).is_err(), "already tapped");
    let s = resolve_stack(&push(&s, &GRIZZLY_BEARS).unwrap());
    assert_eq!((s.power(wagon), s.toughness(wagon)), (Some(5), Some(3)));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15);
    assert!(s.object(wagon).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &KELDON_BATTLEWAGON).is_some());
}

/// Keldon Battlewagon can't block.
#[test]
fn keldon_battlewagon_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KELDON_BATTLEWAGON, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P1, &[bears], P0));
    let blocks = |card: &OracleId| {
        let blocker = s.find_on_battlefield(P0, card).unwrap();
        try_declare_blocks(&s, P0, &[(blocker, bears)]).is_ok()
    };
    assert!(blocks(&HILL_GIANT) && !blocks(&KELDON_BATTLEWAGON));
}

/// Copper-Leaf Angel: tap and sacrifice X lands for X +1/+1 counters.
#[test]
fn copper_leaf_angel_eats_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[COPPER_LEAF_ANGEL, FOREST, MOUNTAIN, GRIZZLY_BEARS])
        .build();
    let angel = s.find_on_battlefield(P0, &COPPER_LEAF_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let id = |card: &OracleId| s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(&s, angel, "Sacrifice X lands");
    let eat = |x: u32, what: Vec<ObjectId>| {
        let payment = Payment {
            additional: what.into_iter().map(AdditionalCost::Sacrifice).collect(),
            ..Payment::default()
        };
        activate_x(&s, P0, angel, i, vec![], payment, x)
    };
    assert!(eat(1, vec![id(&GRIZZLY_BEARS)]).is_err());
    let t = resolve_top(&eat(2, vec![id(&FOREST), id(&MOUNTAIN)]).unwrap());
    assert_eq!((t.power(angel), t.toughness(angel)), (Some(4), Some(4)));
    assert!(t.object(angel).unwrap().tapped);
    assert_eq!(t.player(P0).graveyard.len(), 2);
    let none = resolve_top(&eat(0, vec![]).unwrap());
    assert_eq!(none.power(angel), Some(2));
}

/// Hollow Warrior: attacks or blocks only by tapping another creature that
/// isn't attacking or blocking.
#[test]
fn hollow_warrior_needs_a_creature_left_out_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HOLLOW_WARRIOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HOLLOW_WARRIOR, HILL_GIANT])
        .build();
    let warrior = s.find_on_battlefield(P0, &HOLLOW_WARRIOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let tapping = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::default()
    };
    let attack = |attackers: &[ObjectId], payment| {
        let attackers = attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect();
        apply(
            &s,
            GameAction::declare_attackers(P0, attackers)
                .payment(payment)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attack(&[warrior], Payment::default()).is_err());
    assert!(attack(&[warrior], tapping(warrior)).is_err());
    assert!(attack(&[warrior, bears], tapping(bears)).is_err());
    let s = to_declare_blockers(&attack(&[warrior], tapping(bears)).unwrap());
    assert!(s.object(bears).unwrap().tapped);
    let theirs = s.find_on_battlefield(P1, &HOLLOW_WARRIOR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let block = |payment| {
        let blocks = vec![BlockDeclaration {
            blocker: theirs,
            attacker: warrior,
        }];
        apply(
            &s,
            GameAction::declare_blockers(P1, blocks)
                .payment(payment)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(Payment::default()).is_err());
    assert!(block(tapping(giant)).is_ok());
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn chimeric_idol_taps_your_lands_and_becomes_a_turtle() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIMERIC_IDOL, FOREST])
        .battlefield(P1, &[SWAMP])
        .build();
    let idol = on(&s, P0, &CHIMERIC_IDOL);
    let i = ability_index(&s, idol, "Turtle");
    let activated = activate(&s, P0, idol, i, vec![], Payment::default()).unwrap();
    // The lands are tapped as the ability resolves, not as a cost.
    assert!(!activated.object(on(&s, P0, &FOREST)).unwrap().tapped);
    let s = resolve_stack(&activated);
    assert!(s.object(on(&s, P0, &FOREST)).unwrap().tapped);
    assert!(!s.object(on(&s, P1, &SWAMP)).unwrap().tapped);
    let c = s.characteristics(idol).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));
    assert!(c.has_subtype("Turtle"));
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.types.contains(&CardType::Creature));
}

#[test]
fn wells_work_only_with_no_untapped_lands() {
    for tapped in [false, true] {
        let mut scenario = Scenario::new()
            .battlefield(P0, &[WELL_OF_DISCOVERY, WELL_OF_LIFE])
            .battlefield(P1, &[SWAMP])
            .unknown_library(P0, 3);
        scenario = if tapped {
            scenario.battlefield_tapped(P0, &[FOREST])
        } else {
            scenario.battlefield(P0, &[FOREST])
        };
        let s = through_end_step(&scenario.build());
        assert_eq!(s.player(P0).life, if tapped { 22 } else { 20 });
        assert_eq!(s.player(P0).hand.len(), usize::from(tapped));
    }
}

#[test]
fn wintermoon_mesa_taps_two_different_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[WINTERMOON_MESA])
        .battlefield(P1, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mesa = on(&s, P0, &WINTERMOON_MESA);
    let forest = Target::Object(on(&s, P1, &FOREST));
    let swamp = Target::Object(on(&s, P1, &SWAMP));
    let i = ability_index(&s, mesa, "Tap two target lands");
    let try_with = |targets| activate(&s, P0, mesa, i, targets, Payment::from_pool());
    assert!(try_with(vec![forest]).is_err());
    assert!(try_with(vec![forest, forest]).is_err());
    let s = resolve_stack(&try_with(vec![forest, swamp]).unwrap());
    assert!(s.find_on_battlefield(P0, &WINTERMOON_MESA).is_none());
    assert!(s.object(on(&s, P1, &FOREST)).unwrap().tapped);
    assert!(s.object(on(&s, P1, &SWAMP)).unwrap().tapped);
}

#[test]
fn wintermoon_mesa_enters_tapped() {
    let s = Scenario::new().hand(P0, &[WINTERMOON_MESA]).build();
    let s = play_land(&s, P0, &WINTERMOON_MESA);
    assert!(s.object(on(&s, P0, &WINTERMOON_MESA)).unwrap().tapped);
}

#[test]
fn chimeric_idol_attacks_only_if_it_was_there_since_your_turn_began() {
    for fresh in [false, true] {
        let mut scenario = Scenario::new().mana(P0, ManaType::Colorless, 3);
        scenario = if fresh {
            scenario.hand(P0, &[CHIMERIC_IDOL])
        } else {
            scenario.battlefield(P0, &[CHIMERIC_IDOL])
        };
        let mut s = scenario.build();
        if fresh {
            s = resolve_stack(&cast(&s, P0, &CHIMERIC_IDOL, vec![], Payment::from_pool()));
        }
        let idol = on(&s, P0, &CHIMERIC_IDOL);
        let i = ability_index(&s, idol, "Turtle");
        let s = resolve_stack(&activate(&s, P0, idol, i, vec![], Payment::default()).unwrap());
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
                || s.turn.step == Step::PostcombatMain
        });
        let attacked = matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
            && try_declare_attack(&s, P0, &[idol], P1).is_ok();
        assert_eq!(attacked, !fresh);
    }
}

/// Chimeric Idol: "a Turtle artifact creature" replaces other creature types
/// (205.1b).
#[test]
fn chimeric_idol_is_only_a_turtle() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIMERIC_IDOL])
        .hand(P0, &[RELICS_ROAR])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let idol = on(&s, P0, &CHIMERIC_IDOL);
    let targets = vec![Target::Object(idol)];
    let s = resolve_stack(&cast(&s, P0, &RELICS_ROAR, targets, Payment::from_pool()));
    let has = |s: &GameState, t| s.characteristics(idol).unwrap().has_subtype(t);
    assert!(has(&s, "Dinosaur"));
    let s = resolve_stack(&pcy_use(&s, P0, idol, "Turtle", vec![], Payment::default()).unwrap());
    assert!(has(&s, "Turtle") && !has(&s, "Dinosaur"));
    assert_eq!((s.power(idol), s.toughness(idol)), (Some(3), Some(3)));
}

/// Keldon Battlewagon: a negative power adds nothing (107.1b); it may be
/// tapped for its own ability.
#[test]
fn keldon_battlewagon_isnt_slowed_by_negative_power() {
    let s = Scenario::new()
        .battlefield(P0, &[KELDON_BATTLEWAGON, CHAR_RUMBLER])
        .build();
    let wagon = on(&s, P0, &KELDON_BATTLEWAGON);
    let rumbler = on(&s, P0, &CHAR_RUMBLER);
    assert_eq!(s.power(rumbler), Some(-1));
    for creature in [rumbler, wagon] {
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![creature])],
            ..Payment::default()
        };
        let s = pcy_use(&s, P0, wagon, "Tap an untapped", vec![], payment).unwrap();
        assert_eq!(resolve_top(&s).power(wagon), Some(0));
    }
}

/// Hollow Warrior: two of them need a creature each, and a creature
/// blocking alongside doesn't count (509.1d).
#[test]
fn hollow_warriors_each_need_their_own_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[HOLLOW_WARRIOR, HOLLOW_WARRIOR, GRIZZLY_BEARS, HILL_GIANT],
        )
        .battlefield(P1, &[HOLLOW_WARRIOR, HILL_GIANT])
        .build();
    let warriors = s.find_all_on_battlefield(P0, &HOLLOW_WARRIOR);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let giant = on(&s, P0, &HILL_GIANT);
    let tapping = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Tap(vec![*id]))
            .collect(),
        ..Payment::default()
    };
    let attack = |payment| {
        let attackers = warriors
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect();
        let action = GameAction::declare_attackers(P0, attackers)
            .payment(payment)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(attack(tapping(&[bears])).is_err());
    assert!(attack(tapping(&[bears, bears])).is_err());
    let s = to_declare_blockers(&attack(tapping(&[bears, giant])).unwrap());
    let blockers = [on(&s, P1, &HOLLOW_WARRIOR), on(&s, P1, &HILL_GIANT)];
    let block = |n: usize| {
        let blocks = blockers[..n]
            .iter()
            .map(|b| BlockDeclaration {
                blocker: *b,
                attacker: warriors[0],
            })
            .collect();
        let action = GameAction::declare_blockers(P1, blocks)
            .payment(tapping(&[blockers[1]]))
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(block(2).is_err());
    assert!(block(1).is_ok());
}
