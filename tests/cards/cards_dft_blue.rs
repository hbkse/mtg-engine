//! Behaviour tests for the blue Aetherdrift (DFT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The oracle id of the card at the bottom of `p`'s library.
fn bottom_of_library(s: &GameState, p: PlayerId) -> Option<OracleId> {
    s.player(p)
        .library
        .last()
        .and_then(|id| s.object(*id))
        .and_then(|o| o.card.oracle_id.clone())
}

/// Bounce Off: "Return target creature or Vehicle to its owner's hand."
/// Both a creature and a Vehicle that isn't a creature are legal targets;
/// a noncreature, non-Vehicle artifact is not.
#[test]
fn bounce_off_returns_a_creature_or_a_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[BOUNCE_OFF])
        .battlefield(P1, &[BEAR_CUB, GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BOUNCE_OFF,
            vec![Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err()
    );
    let b = resolve_top(&cast(
        &s,
        P0,
        &BOUNCE_OFF,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(b.find_in_hand(P1, &BEAR_CUB).is_some());
    let v = resolve_top(&cast(
        &s,
        P0,
        &BOUNCE_OFF,
        vec![Target::Object(boat)],
        Payment::from_pool(),
    ));
    assert!(v.find_in_hand(P1, &GREAT_GILDED_BOAT).is_some());
}

/// Aether Syphon draws; at max speed each draw also mills each opponent
/// two cards (rule 702.178a), and not below max speed.
#[test]
fn aether_syphon_mills_on_draws_only_at_max_speed() {
    for (speed, milled) in [(3, 0), (4, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[AETHER_SYPHON])
            .library(P0, &[FOREST])
            .library(P1, &[ISLAND, ISLAND, ISLAND])
            .mana(P0, ManaType::Colorless, 2)
            .speed(P0, speed)
            .build();
        let syphon = s.find_on_battlefield(P0, &AETHER_SYPHON).unwrap();
        let index = ability_index(&s, syphon, "Draw a card");
        let s =
            resolve_top(&activate(&s, P0, syphon, index, vec![], Payment::from_pool()).unwrap());
        assert!(s.find_in_hand(P0, &FOREST).is_some());
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P1).graveyard.len(), milled, "speed {speed}");
        assert_eq!(s.player(P1).library.len(), 3 - milled);
    }
}

/// Casts Spikeshell Harrier and resolves its enters ability on P1's Bear
/// Cub, with the two players' speeds.
fn harrier(p0: Option<u32>, p1: Option<u32>) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, &[SPIKESHELL_HARRIER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 5);
    if let Some(n) = p0 {
        sc = sc.speed(P0, n);
    }
    if let Some(n) = p1 {
        sc = sc.speed(P1, n);
    }
    let s = sc.build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIKESHELL_HARRIER,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Object(bear)]),
        _ => s,
    };
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some(), "bounced");
    s
}

/// Spikeshell Harrier reduces the opponent's speed by 1 only if it's
/// greater than yours, and never below 1.
#[test]
fn spikeshell_harrier_slows_a_faster_opponent() {
    assert_eq!(harrier(Some(2), Some(3)).player(P1).speed, Some(2));
    assert_eq!(
        harrier(Some(3), Some(3)).player(P1).speed,
        Some(3),
        "not greater"
    );
    assert_eq!(
        harrier(None, Some(1)).player(P1).speed,
        Some(1),
        "not below 1"
    );
    assert_eq!(harrier(None, None).player(P1).speed, None);
}

/// Caelorna, Coral Tyrant: a legendary 0/8 with no abilities.
#[test]
fn caelorna_is_a_zero_eight() {
    let s = Scenario::new()
        .hand(P0, &[CAELORNA_CORAL_TYRANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAELORNA_CORAL_TYRANT,
        vec![],
        Payment::from_pool(),
    ));
    let c = s.find_on_battlefield(P0, &CAELORNA_CORAL_TYRANT).unwrap();
    assert_eq!((s.power(c), s.toughness(c)), (Some(0), Some(8)));
}

/// Diversion Unit: "Flying. {U}, Sacrifice this creature: Counter target
/// instant or sorcery spell unless its controller pays {3}." Both branches
/// of the payment; a creature spell is not a legal target.
#[test]
fn diversion_unit_counters_an_instant_unless_three_is_paid() {
    for paid in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[DIVERSION_UNIT])
            .hand(P1, &[SHOCK, BEAR_CUB])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Red, 4)
            .build();
        let unit = s.find_on_battlefield(P0, &DIVERSION_UNIT).unwrap();
        assert!(s.has_keyword(unit, Keyword::Flying));
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let i = ability_index(&s, unit, "Counter target instant or sorcery");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                unit,
                i,
                vec![Target::Object(shock)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        let s = pay(&s, P1, paid.then(Payment::from_pool));
        assert!(s.find_on_battlefield(P0, &DIVERSION_UNIT).is_none());
        // Countered (to the graveyard) or still on the stack.
        assert_eq!(s.find_in_graveyard(P1, &SHOCK).is_some(), !paid);
        assert_eq!(s.stack.len(), usize::from(paid));
    }
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DIVERSION_UNIT])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let unit = s.find_on_battlefield(P0, &DIVERSION_UNIT).unwrap();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, unit, "Counter target instant or sorcery");
    assert!(
        activate(
            &s,
            P0,
            unit,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Flood the Engine: "Enchant creature or Vehicle. When this Aura enters,
/// tap enchanted permanent. Enchanted permanent loses all abilities and
/// doesn't untap during its controller's untap step." On a creature (loses
/// flying, stays tapped through its controller's untap step) and on a
/// Vehicle.
#[test]
fn flood_the_engine_taps_and_holds_a_creature_or_a_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[FLOOD_THE_ENGINE, FLOOD_THE_ENGINE])
        .battlefield(P1, &[SERRA_ANGEL, GREAT_GILDED_BOAT])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &FLOOD_THE_ENGINE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    let s = cast(
        &s,
        P0,
        &FLOOD_THE_ENGINE,
        vec![Target::Object(boat)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(boat).unwrap().tapped);
    assert!(
        !s.abilities_of(boat)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_))),
        "the Vehicle lost its crew ability"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(angel).unwrap().tapped, "doesn't untap");
    assert!(s.object(boat).unwrap().tapped, "doesn't untap");
}

/// Gearseeker Serpent: "Affinity for artifacts. {5}{U}: This creature can't
/// be blocked this turn."
#[test]
fn gearseeker_serpent_has_affinity_and_can_become_unblockable() {
    let s = Scenario::new()
        .hand(P0, &[GEARSEEKER_SERPENT])
        .battlefield(P0, &[CHROMATIC_SPHERE, GREAT_GILDED_BOAT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    assert!(
        try_cast(&s, P0, &GEARSEEKER_SERPENT, vec![], Payment::from_pool()).is_err(),
        "{{5}}{{U}}{{U}} less two is five"
    );
    let s = Scenario::new()
        .hand(P0, &[GEARSEEKER_SERPENT])
        .battlefield(P0, &[CHROMATIC_SPHERE, GREAT_GILDED_BOAT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GEARSEEKER_SERPENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GEARSEEKER_SERPENT).is_some());

    for unblockable in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[GEARSEEKER_SERPENT])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 6)
            .build();
        let serpent = s.find_on_battlefield(P0, &GEARSEEKER_SERPENT).unwrap();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = if unblockable {
            let i = ability_index(&s, serpent, "can't be blocked");
            resolve_top(&activate(&s, P0, serpent, i, vec![], Payment::from_pool()).unwrap())
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[serpent], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let blocked = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: serpent,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(blocked.is_ok(), !unblockable);
    }
}

/// Guidelight Optimizer: "{T}: Add {U}. Spend this mana only to cast an
/// artifact spell or activate an ability."
#[test]
fn guidelight_optimizer_mana_is_restricted() {
    let s = Scenario::new()
        .battlefield(P0, &[GUIDELIGHT_OPTIMIZER])
        .hand(P0, &[CHROMATIC_SPHERE, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let optimizer = s.find_on_battlefield(P0, &GUIDELIGHT_OPTIMIZER).unwrap();
    let i = s
        .abilities_of(optimizer)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = activate(&s, P0, optimizer, i, vec![], Payment::from_pool()).unwrap();
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "not for a nonartifact spell"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_some());
}

/// Guidelight Optimizer's mana can pay for an activated ability.
#[test]
fn guidelight_optimizer_mana_can_activate_an_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GUIDELIGHT_OPTIMIZER, KEEN_BUCCANEER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let optimizer = s.find_on_battlefield(P0, &GUIDELIGHT_OPTIMIZER).unwrap();
    let buccaneer = s.find_on_battlefield(P0, &KEEN_BUCCANEER).unwrap();
    let i = s
        .abilities_of(optimizer)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = activate(&s, P0, optimizer, i, vec![], Payment::from_pool()).unwrap();
    let e = ability_index(&s, buccaneer, "Exhaust");
    assert!(activate(&s, P0, buccaneer, e, vec![], Payment::from_pool()).is_ok());
}

/// Howler's Heavy: "Cycling {1}{U}. When you cycle this card, target creature
/// or Vehicle an opponent controls gets -3/-0 until end of turn."
#[test]
fn howlers_heavy_cycling_shrinks_a_creature_or_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[HOWLERS_HEAVY])
        .library(P0, &[FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SIEGE_WURM, GREAT_GILDED_BOAT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let heavy = s.find_in_hand(P0, &HOWLERS_HEAVY).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, heavy, "Cycling");
    let s = activate(&s, P0, heavy, i, vec![], Payment::from_pool()).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an opponent's"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(boat)]);
    let s = resolve_top(&s);
    assert_eq!(
        s.characteristics(boat).unwrap().power,
        Some(1),
        "a Vehicle that isn't a creature: 4 - 3"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.power(wurm), Some(5));
}

/// Hulldrifter: "Flying. When this Vehicle enters, draw two cards. Crew 3."
#[test]
fn hulldrifter_draws_two_and_crews_three() {
    let s = Scenario::new()
        .hand(P0, &[HULLDRIFTER])
        .library(P0, &[FOREST, ISLAND, ISLAND])
        .battlefield(P0, &[GRIZZLY_BEARS, SIEGE_WURM])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HULLDRIFTER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 2);
    let drifter = s.find_on_battlefield(P0, &HULLDRIFTER).unwrap();
    assert!(s.has_keyword(drifter, Keyword::Flying));
    let i = ability_index(&s, drifter, "Crew");
    let tap = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Tap(vec![c])],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, drifter, i, vec![], tap(bears)).is_err(),
        "power 2 is not enough"
    );
    let s = resolve_top(&activate(&s, P0, drifter, i, vec![], tap(wurm)).unwrap());
    assert!(s.is_creature(drifter));
}

/// Keen Buccaneer: "Vigilance. Exhaust — {1}{U}: Draw a card, then discard a
/// card. Put a +1/+1 counter on this creature."
#[test]
fn keen_buccaneer_loots_and_grows_once() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEN_BUCCANEER])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bucc = s.find_on_battlefield(P0, &KEEN_BUCCANEER).unwrap();
    assert!(s.has_keyword(bucc, Keyword::Vigilance));
    let i = ability_index(&s, bucc, "Exhaust");
    let s = resolve_top(&activate(&s, P0, bucc, i, vec![], Payment::from_pool()).unwrap());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(
        s.object(bucc)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!((s.power(bucc), s.toughness(bucc)), (Some(3), Some(4)));
    assert!(
        activate(&s, P0, bucc, i, vec![], Payment::from_pool()).is_err(),
        "only once"
    );
}

/// Memory Guardian: "Affinity for artifacts. Flying."
#[test]
fn memory_guardian_has_affinity_and_flying() {
    let build = |mana| {
        Scenario::new()
            .hand(P0, &[MEMORY_GUARDIAN])
            .battlefield(P0, &[CHROMATIC_SPHERE, GREAT_GILDED_BOAT])
            .mana(P0, ManaType::Blue, mana)
            .build()
    };
    assert!(
        try_cast(
            &build(2),
            P0,
            &MEMORY_GUARDIAN,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &build(3),
        P0,
        &MEMORY_GUARDIAN,
        vec![],
        Payment::from_pool(),
    ));
    let guardian = s.find_on_battlefield(P0, &MEMORY_GUARDIAN).unwrap();
    assert!(s.has_keyword(guardian, Keyword::Flying));
    assert_eq!(
        (s.power(guardian), s.toughness(guardian)),
        (Some(3), Some(4))
    );
}

/// Midnight Mangler: "During turns other than yours, this Vehicle is an
/// artifact creature. Crew 2."
#[test]
fn midnight_mangler_is_a_creature_on_other_turns() {
    let on_my_turn = Scenario::new()
        .battlefield(P0, &[MIDNIGHT_MANGLER, GRIZZLY_BEARS])
        .build();
    let mangler = on_my_turn
        .find_on_battlefield(P0, &MIDNIGHT_MANGLER)
        .unwrap();
    let bears = on_my_turn.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!on_my_turn.is_creature(mangler));
    let i = ability_index(&on_my_turn, mangler, "Crew");
    let crewed = resolve_top(
        &activate(
            &on_my_turn,
            P0,
            mangler,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(crewed.is_creature(mangler));
    let on_theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIDNIGHT_MANGLER])
        .build();
    let mangler = on_theirs
        .find_on_battlefield(P0, &MIDNIGHT_MANGLER)
        .unwrap();
    assert!(on_theirs.is_creature(mangler));
    assert_eq!(on_theirs.power(mangler), Some(3));
}

/// Mindspring Merfolk: "Exhaust — {X}{U}{U}, {T}: Draw X cards. Put a +1/+1
/// counter on each Merfolk creature you control." Counters on every Merfolk
/// you control (itself included), none on a non-Merfolk or an opponent's
/// Merfolk.
#[test]
fn mindspring_merfolk_draws_x_and_grows_the_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDSPRING_MERFOLK, CORAL_MERFOLK, GRIZZLY_BEARS])
        .battlefield(P1, &[CORAL_MERFOLK])
        .library(P0, &[FOREST, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let me = s.find_on_battlefield(P0, &MINDSPRING_MERFOLK).unwrap();
    let ally = s.find_on_battlefield(P0, &CORAL_MERFOLK).unwrap();
    let theirs = s.find_on_battlefield(P1, &CORAL_MERFOLK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, me, "Exhaust");
    let s = resolve_top(&activate_x(&s, P0, me, i, vec![], Payment::from_pool(), 2).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    let counters = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(me), 1);
    assert_eq!(counters(ally), 1);
    assert_eq!(counters(bears), 0);
    assert_eq!(counters(theirs), 0);
}

/// Mu Yanling, Wind Rider: "When Mu Yanling enters, create a 3/2 colorless
/// Vehicle artifact token with crew 1. Vehicles you control have flying."
#[test]
fn mu_yanling_makes_a_flying_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[MU_YANLING_WIND_RIDER])
        .battlefield(P0, &[GREAT_GILDED_BOAT])
        .battlefield(P1, &[GREAT_GILDED_BOAT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MU_YANLING_WIND_RIDER,
        vec![],
        Payment::from_pool(),
    )));
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Vehicle Token")
        .map(|o| o.id)
        .expect("the Vehicle token");
    assert_eq!(s.object(token).unwrap().controller, P0);
    let c = s.characteristics(token).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(2)));
    assert!(s.has_keyword(token, Keyword::Flying));
    assert!(s.has_keyword(boat, Keyword::Flying));
    assert!(!s.has_keyword(theirs, Keyword::Flying), "only yours");
}

/// Mu Yanling: "Whenever one or more creatures you control with flying deal
/// combat damage to a player, draw a card." Once for several flyers, not for
/// a creature without flying.
#[test]
fn mu_yanling_draws_when_flyers_connect() {
    let run = |attackers: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MU_YANLING_WIND_RIDER])
            .battlefield(P0, attackers)
            .library(P0, &[FOREST, ISLAND, ISLAND])
            .build();
        let ids: Vec<ObjectId> = s
            .permanents()
            .filter(|o| {
                o.controller == P0 && attackers.contains(o.card.oracle_id.as_ref().unwrap())
            })
            .map(|o| o.id)
            .collect();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &ids, P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        let s = resolve_top(&s);
        s.player(P0).hand.len()
    };
    assert_eq!(run(&[SERRA_ANGEL, SERRA_ANGEL]), 1, "one trigger");
    assert_eq!(run(&[GRIZZLY_BEARS]), 0);
    assert_eq!(run(&[SERRA_ANGEL, GRIZZLY_BEARS]), 1);
}

/// Nimble Thopterist: "When this creature enters, create a 1/1 colorless
/// Thopter artifact creature token with flying."
#[test]
fn nimble_thopterist_makes_a_thopter() {
    let s = Scenario::new()
        .hand(P0, &[NIMBLE_THOPTERIST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &NIMBLE_THOPTERIST,
        vec![],
        Payment::from_pool(),
    )));
    let thopter = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Thopter Token")
        .map(|o| o.id)
        .expect("a Thopter");
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(1), Some(1)));
}

/// Possession Engine: "When this Vehicle enters, gain control of target
/// creature an opponent controls for as long as you control this Vehicle.
/// That creature can't attack or block for as long as you control this
/// Vehicle." Control ends when the Vehicle leaves.
#[test]
fn possession_engine_steals_a_creature_while_you_control_it() {
    let s = Scenario::new()
        .hand(P0, &[POSSESSION_ENGINE, BOUNCE_OFF])
        .battlefield(P1, &[SIEGE_WURM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &POSSESSION_ENGINE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature only"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(wurm)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(wurm).unwrap().controller, P0);
    let engine = s.find_on_battlefield(P0, &POSSESSION_ENGINE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUNCE_OFF,
        vec![Target::Object(engine)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(wurm).unwrap().controller, P1);
}

/// Possession Engine: the stolen creature can't block (nor attack) while its
/// new controller controls the Vehicle; a creature that wasn't stolen can.
#[test]
fn possession_engine_creature_cant_block() {
    let s = Scenario::new()
        .hand(P0, &[POSSESSION_ENGINE])
        .battlefield(P1, &[SIEGE_WURM, BEAR_CUB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &POSSESSION_ENGINE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(wurm)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block_with = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker,
                    attacker: cub,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block_with(wurm).is_err(), "can't block");
    assert!(block_with(bears).is_ok());
}

/// Rangers' Refueler: "Whenever you activate an exhaust ability, draw a
/// card. Exhaust — {4}: This Vehicle becomes an artifact creature. Put a
/// +1/+1 counter on it." Its own exhaust ability counts; a crew ability
/// doesn't.
#[test]
fn rangers_refueler_draws_whenever_you_activate_an_exhaust_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[RANGERS_REFUELER, BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let refueler = s.find_on_battlefield(P0, &RANGERS_REFUELER).unwrap();
    let exhaust = ability_index(&s, refueler, "Exhaust");
    let s = activate(&s, P0, refueler, exhaust, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the draw trigger above the ability");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.players[0].hand.len(), 1);
    assert!(s.is_creature(refueler));
    assert_eq!(
        s.object(refueler)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(activate(&s, P0, refueler, exhaust, vec![], Payment::from_pool()).is_err());
}

/// Repurposing Bay: "{2}, {T}, Sacrifice another artifact: Search your
/// library for an artifact card with mana value equal to 1 plus the
/// sacrificed artifact's mana value, put that card onto the battlefield, then
/// shuffle. Activate only as a sorcery."
#[test]
fn repurposing_bay_fetches_an_artifact_one_mana_value_higher() {
    let s = Scenario::new()
        .battlefield(P0, &[REPURPOSING_BAY, CHROMATIC_SPHERE])
        .library(P0, &[SOL_RING, HEDRON_ARCHIVE, MIND_STONE, ELVISH_MYSTIC])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bay = s.find_on_battlefield(P0, &REPURPOSING_BAY).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let i = ability_index(&s, bay, "Search your library");
    assert!(
        activate(
            &s,
            P0,
            bay,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bay)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "another artifact"
    );
    let s = activate(
        &s,
        P0,
        bay,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(sphere)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    // Mana value 2 only: not the Sol Ring (1), not the Hedron Archive (4).
    let hedron = find_in_library(&s, P0, &HEDRON_ARCHIVE).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![hedron]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let stone = find_in_library(&s, P0, &MIND_STONE).unwrap();
    let s = choose(&s, P0, vec![stone]);
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
    assert!(s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.object(bay).unwrap().tapped);
}

/// Riverchurn Monument: "{1}, {T}: Any number of target players each mill
/// two cards."
#[test]
fn riverchurn_monument_mills_each_target_player_two() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVERCHURN_MONUMENT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let monument = s.find_on_battlefield(P0, &RIVERCHURN_MONUMENT).unwrap();
    let i = ability_index(&s, monument, "mill two cards");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            monument,
            i,
            vec![Target::Player(P0), Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Riverchurn Monument: "Exhaust — {2}{U}{U}, {T}: Any number of target
/// players each mill cards equal to the number of cards in their graveyard."
/// Each player's own graveyard counts; once only.
#[test]
fn riverchurn_monument_exhaust_mills_a_graveyards_worth() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVERCHURN_MONUMENT])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .graveyard(P1, &[BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let monument = s.find_on_battlefield(P0, &RIVERCHURN_MONUMENT).unwrap();
    let i = ability_index(&s, monument, "Exhaust");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            monument,
            i,
            vec![Target::Player(P0), Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).graveyard.len(), 6);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    let s = Scenario::new().mana(P0, ManaType::Blue, 4).add_to(&s);
    assert!(
        activate(
            &s,
            P0,
            monument,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "once only (and it is tapped)"
    );
}

/// Roadside Blowout: "This spell costs {2} less to cast if it targets a
/// permanent with mana value 1. Return target creature or Vehicle an
/// opponent controls to its owner's hand. Draw a card."
#[test]
fn roadside_blowout_is_cheaper_against_mana_value_one() {
    let build = |mana: u32| {
        Scenario::new()
            .hand(P0, &[ROADSIDE_BLOWOUT])
            .battlefield(P1, &[ELVISH_MYSTIC, BEAR_CUB, GREAT_GILDED_BOAT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, mana)
            .build()
    };
    let s = build(1);
    let mystic = s.find_on_battlefield(P1, &ELVISH_MYSTIC).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ROADSIDE_BLOWOUT,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 2: full price"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &ROADSIDE_BLOWOUT,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's creature only"
    );
    let done = resolve_top(&cast(
        &s,
        P0,
        &ROADSIDE_BLOWOUT,
        vec![Target::Object(mystic)],
        Payment::from_pool(),
    ));
    assert!(done.find_in_hand(P1, &ELVISH_MYSTIC).is_some());
    assert!(done.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    // Full price against anything else, a Vehicle included.
    let s = build(3);
    let boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let done = resolve_top(&cast(
        &s,
        P0,
        &ROADSIDE_BLOWOUT,
        vec![Target::Object(boat)],
        Payment::from_pool(),
    ));
    assert!(done.find_in_hand(P1, &GREAT_GILDED_BOAT).is_some());
}

/// Scrounging Skyray: "Flying. Whenever you discard one or more cards, put
/// that many +1/+1 counters on this creature."
#[test]
fn scrounging_skyray_grows_by_the_cards_discarded() {
    let s = Scenario::new()
        .battlefield(P0, &[SCROUNGING_SKYRAY])
        .hand(P0, &[FORGET, FOREST, ISLAND])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let skyray = s.find_on_battlefield(P0, &SCROUNGING_SKYRAY).unwrap();
    assert!(s.has_keyword(skyray, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORGET,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    // The two discards (Forest, Island) are the whole hand: no choice. One
    // trigger for both cards.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(skyray)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Scrounging Skyray: "Cycling {2}" (cycling it is a discard, but the card is
/// not on the battlefield to see it).
#[test]
fn scrounging_skyray_can_be_cycled() {
    let s = Scenario::new()
        .hand(P0, &[SCROUNGING_SKYRAY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let skyray = s.find_in_hand(P0, &SCROUNGING_SKYRAY).unwrap();
    let i = ability_index(&s, skyray, "Cycling");
    let s = resolve_top(&activate(&s, P0, skyray, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SCROUNGING_SKYRAY).is_some());
}

/// Skystreak Engineer: "Flying. Exhaust — {4}{U}: Put two +1/+1 counters on
/// this creature."
#[test]
fn skystreak_engineer_grows_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYSTREAK_ENGINEER])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let engineer = s.find_on_battlefield(P0, &SKYSTREAK_ENGINEER).unwrap();
    assert!(s.has_keyword(engineer, Keyword::Flying));
    let i = ability_index(&s, engineer, "Exhaust");
    let s = resolve_top(&activate(&s, P0, engineer, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(engineer), s.toughness(engineer)),
        (Some(3), Some(5))
    );
    assert!(activate(&s, P0, engineer, i, vec![], Payment::from_pool()).is_err());
}

/// Spectral Interference: "Counter target artifact or creature spell unless
/// its controller pays {4}." Both branches; an instant isn't a legal target.
#[test]
fn spectral_interference_counters_a_creature_unless_four_is_paid() {
    for paid in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[SPECTRAL_INTERFERENCE])
            .hand(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, ManaType::Green, 6)
            .build();
        let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
        let bear = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = resolve_top(&cast(
            &s,
            P0,
            &SPECTRAL_INTERFERENCE,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        let s = pay(&s, P1, paid.then(Payment::from_pool));
        assert_eq!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), !paid);
    }
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SPECTRAL_INTERFERENCE])
        .hand(P1, &[SHOCK, CHROMATIC_SPHERE])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &SPECTRAL_INTERFERENCE,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Spell Pierce: "Counter target noncreature spell unless its controller
/// pays {2}." Both branches; a creature spell isn't a legal target.
#[test]
fn spell_pierce_counters_a_noncreature_spell_unless_two_is_paid() {
    for paid in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[SPELL_PIERCE])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Red, 3)
            .build();
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = resolve_top(&cast(
            &s,
            P0,
            &SPELL_PIERCE,
            vec![Target::Object(shock)],
            Payment::from_pool(),
        ));
        let s = pay(&s, P1, paid.then(Payment::from_pool));
        assert_eq!(s.find_in_graveyard(P1, &SHOCK).is_some(), !paid);
    }
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SPELL_PIERCE])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &SPELL_PIERCE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Stall Out: "Tap target creature or Vehicle, then put three stun counters
/// on it." A Vehicle that isn't a creature is a legal target.
#[test]
fn stall_out_taps_and_stuns_a_creature_or_vehicle() {
    for card in [BEAR_CUB, GREAT_GILDED_BOAT] {
        let s = Scenario::new()
            .hand(P0, &[STALL_OUT])
            .battlefield(P1, std::slice::from_ref(&card))
            .mana(P0, ManaType::Blue, 2)
            .build();
        let target = s.find_on_battlefield(P1, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &STALL_OUT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        let o = s.object(target).unwrap();
        assert!(o.tapped);
        assert_eq!(o.counter(&CounterKind::Named("stun".to_string())), 3);
    }
}

/// Stall Out: "Cycling {2}".
#[test]
fn stall_out_can_be_cycled() {
    let s = Scenario::new()
        .hand(P0, &[STALL_OUT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &STALL_OUT).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Stock Up: "Look at the top five cards of your library. Put two of them
/// into your hand and the rest on the bottom of your library in any order."
#[test]
fn stock_up_takes_two_of_the_top_five() {
    let s = Scenario::new()
        .hand(P0, &[STOCK_UP])
        .library(
            P0,
            &[FOREST, ISLAND, SHOCK, BEAR_CUB, SERRA_ANGEL, SIEGE_WURM],
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &STOCK_UP, vec![], Payment::from_pool()));
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let wurm = find_in_library(&s, P0, &SIEGE_WURM).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![wurm, shock]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the top five"
    );
    let s = choose(&s, P0, vec![shock, angel]);
    // Order the other three on the bottom, if asked.
    let s = if s.pending.is_some() {
        let rest: Vec<ObjectId> = s.player(P0).library.iter().copied().take(3).collect();
        choose(&s, P0, rest)
    } else {
        s
    };
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    // The sixth card is now on top; the other three went under it.
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&SIEGE_WURM)
    );
    assert_ne!(bottom_of_library(&s, P0), Some(SIEGE_WURM));
}

/// Thopter Fabricator: "Flying. Whenever you draw your second card each turn,
/// create a 1/1 colorless Thopter artifact creature token with flying. Crew 2."
#[test]
fn thopter_fabricator_triggers_on_the_second_draw_only() {
    let s = Scenario::new()
        .battlefield(P0, &[THOPTER_FABRICATOR])
        .hand(P0, &[DIVINATION, DIVINATION])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let fabricator = s.find_on_battlefield(P0, &THOPTER_FABRICATOR).unwrap();
    assert!(s.has_keyword(fabricator, Keyword::Flying));
    let thopters = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Thopter Token")
            .count()
    };
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the second card drawn");
    let s = resolve_top(&s);
    assert_eq!(thopters(&s), 1);
    // The third and fourth cards of the turn don't trigger it.
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(thopters(&s), 1);
}

/// Thopter Fabricator: Crew 2.
#[test]
fn thopter_fabricator_crews_two() {
    let s = Scenario::new()
        .battlefield(P0, &[THOPTER_FABRICATOR, GRIZZLY_BEARS])
        .build();
    let fabricator = s.find_on_battlefield(P0, &THOPTER_FABRICATOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, fabricator, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            fabricator,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(
        (s.power(fabricator), s.toughness(fabricator)),
        (Some(4), Some(4))
    );
}

/// Trade the Helm: "Exchange control of target artifact or creature you
/// control and target artifact or creature an opponent controls."
#[test]
fn trade_the_helm_exchanges_control() {
    let s = Scenario::new()
        .hand(P0, &[TRADE_THE_HELM])
        .battlefield(P0, &[GRIZZLY_BEARS, CHROMATIC_SPHERE])
        .battlefield(P1, &[SIEGE_WURM, GILDED_LOTUS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let lotus = s.find_on_battlefield(P1, &GILDED_LOTUS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRADE_THE_HELM,
            vec![Target::Object(bears), Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is an opponent's"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &TRADE_THE_HELM,
            vec![Target::Object(wurm), Target::Object(lotus)],
            Payment::from_pool()
        )
        .is_err(),
        "the first target is yours"
    );
    let done = resolve_top(&cast(
        &s,
        P0,
        &TRADE_THE_HELM,
        vec![Target::Object(sphere), Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert_eq!(done.object(sphere).unwrap().controller, P1);
    assert_eq!(done.object(wurm).unwrap().controller, P0);
    assert_eq!(done.object(bears).unwrap().controller, P0);
    assert_eq!(done.object(lotus).unwrap().controller, P1);
}

/// Trade the Helm: "Cycling {2}".
#[test]
fn trade_the_helm_can_be_cycled() {
    let s = Scenario::new()
        .hand(P0, &[TRADE_THE_HELM])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &TRADE_THE_HELM).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Transit Mage: "When this creature enters, you may search your library for
/// an artifact card with mana value 4 or 5, reveal it, put it into your hand,
/// then shuffle." Mana value 4 or 5 only; may decline.
#[test]
fn transit_mage_searches_for_a_four_or_five_artifact() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TRANSIT_MAGE])
            .library(
                P0,
                &[
                    MIND_STONE,
                    GILDED_LOTUS,
                    SERRA_ANGEL,
                    HEDRON_ARCHIVE,
                    SOL_RING,
                ],
            )
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TRANSIT_MAGE,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    let stone = find_in_library(&s, P0, &MIND_STONE).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    for wrong in [stone, angel] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![wrong]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let lotus = find_in_library(&s, P0, &GILDED_LOTUS).unwrap();
    let s = choose(&s, P0, vec![lotus]);
    assert!(s.find_in_hand(P0, &GILDED_LOTUS).is_some());
    // Declining the search.
    let s = build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TRANSIT_MAGE,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
}

/// Trip Up: "Target nonland permanent's owner puts it on their choice of the
/// top or bottom of their library." Both choices; a land isn't a legal
/// target.
#[test]
fn trip_up_lets_the_owner_choose_top_or_bottom() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TRIP_UP])
            .battlefield(P1, &[SIEGE_WURM, FOREST])
            .library(P1, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let s = build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRIP_UP,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    for choice in [0, 1] {
        let s = build();
        let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TRIP_UP,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        ));
        let s = option(&s, P1, choice);
        let top = s.player(P1).library.first().copied().unwrap();
        let on_top = s.object(top).unwrap().card.oracle_id.as_ref() == Some(&SIEGE_WURM);
        assert_eq!(on_top, choice == 0, "option 0 is the top");
        assert_eq!(bottom_of_library(&s, P1) == Some(SIEGE_WURM), choice == 1);
    }
}

/// Trip Up: "Cycling {2}".
#[test]
fn trip_up_can_be_cycled() {
    let s = Scenario::new()
        .hand(P0, &[TRIP_UP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &TRIP_UP).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Unstoppable Plan: "At the beginning of your end step, untap all nonland
/// permanents you control." Lands and the opponent's permanents stay tapped.
#[test]
fn unstoppable_plan_untaps_your_nonland_permanents() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[UNSTOPPABLE_PLAN])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, CHROMATIC_SPHERE, FOREST])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let tapped = |s: &GameState, p, c: &OracleId| {
        s.object(s.find_on_battlefield(p, c).unwrap())
            .unwrap()
            .tapped
    };
    assert!(!tapped(&s, P0, &GRIZZLY_BEARS));
    assert!(!tapped(&s, P0, &CHROMATIC_SPHERE));
    assert!(tapped(&s, P0, &FOREST), "a land");
    assert!(tapped(&s, P1, &BEAR_CUB), "the opponent's");
}

/// Waxen Shapethief: "Flash. You may have this creature enter as a copy of an
/// artifact or creature you control." It can copy a creature or an artifact,
/// not an opponent's permanent; or enter as itself (a 0/0 that dies).
#[test]
fn waxen_shapethief_may_enter_as_a_copy() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[WAXEN_SHAPETHIEF])
            .battlefield(P0, &[GRIZZLY_BEARS, CHROMATIC_SPHERE])
            .battlefield(P1, &[SIEGE_WURM])
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let s = build();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAXEN_SHAPETHIEF,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![wurm]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not an opponent's creature"
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears" && o.id != bears)
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(s.power(copies[0]), Some(2));
    // An artifact is fine too.
    let s = build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAXEN_SHAPETHIEF,
        vec![],
        Payment::from_pool(),
    ));
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let s = choose(&s, P0, vec![sphere]);
    assert_eq!(s.find_all_on_battlefield(P0, &CHROMATIC_SPHERE).len(), 2);
    // Declined: a 0/0 that doesn't survive.
    let s = build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAXEN_SHAPETHIEF,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &WAXEN_SHAPETHIEF).is_none());
    assert!(s.find_in_graveyard(P0, &WAXEN_SHAPETHIEF).is_some());
}

/// Waxen Shapethief: "Cycling {2}".
#[test]
fn waxen_shapethief_can_be_cycled() {
    let s = Scenario::new()
        .hand(P0, &[WAXEN_SHAPETHIEF])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &WAXEN_SHAPETHIEF).unwrap();
    assert!(s.has_keyword(card, Keyword::Flash));
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Sabotage Strategist: "Flying, vigilance. Whenever one or more creatures
/// attack you, those creatures get -1/-0 until end of turn." Exactly the
/// creatures that attacked; one trigger for the whole attack.
#[test]
fn sabotage_strategist_shrinks_the_creatures_attacking_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SABOTAGE_STRATEGIST])
        .battlefield(P1, &[BEAR_CUB, SIEGE_WURM, GRIZZLY_BEARS])
        .build();
    let strategist = s.find_on_battlefield(P0, &SABOTAGE_STRATEGIST).unwrap();
    assert!(s.has_keyword(strategist, Keyword::Flying));
    assert!(s.has_keyword(strategist, Keyword::Vigilance));
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let home = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[cub, wurm], P0);
    assert_eq!(s.stack.len(), 1, "one trigger for the group");
    let s = resolve_top(&s);
    assert_eq!(s.power(cub), Some(1));
    assert_eq!(s.power(wurm), Some(4));
    assert_eq!(s.power(home), Some(2), "didn't attack");
}

/// Sabotage Strategist: "Exhaust — {5}{U}{U}: Put three +1/+1 counters on
/// this creature."
#[test]
fn sabotage_strategist_exhaust_adds_three_counters_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SABOTAGE_STRATEGIST])
        .mana(P0, ManaType::Blue, 14)
        .build();
    let strategist = s.find_on_battlefield(P0, &SABOTAGE_STRATEGIST).unwrap();
    let i = ability_index(&s, strategist, "Exhaust");
    let s = resolve_top(&activate(&s, P0, strategist, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(strategist), s.toughness(strategist)),
        (Some(5), Some(5))
    );
    assert!(activate(&s, P0, strategist, i, vec![], Payment::from_pool()).is_err());
}

/// Glitch Ghost Surveyor: "Flying. Start your engines! Max speed — {3},
/// Exile this card from your graveyard: Draw a card."
#[test]
fn glitch_ghost_surveyor_starts_engines_and_draws_from_the_graveyard_at_max_speed() {
    let s = Scenario::new()
        .hand(P0, &[GLITCH_GHOST_SURVEYOR])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLITCH_GHOST_SURVEYOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    let ghost = s.find_on_battlefield(P0, &GLITCH_GHOST_SURVEYOR).unwrap();
    assert!(s.has_keyword(ghost, Keyword::Flying));

    let build = |speed: u32| {
        Scenario::new()
            .graveyard(P0, &[GLITCH_GHOST_SURVEYOR])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 3)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let id = s.find_in_graveyard(P0, &GLITCH_GHOST_SURVEYOR).unwrap();
    let index = ability_index(&s, id, "Exile this card");
    assert!(activate(&s, P0, id, index, vec![], Payment::from_pool()).is_err());
    let s = build(4);
    let id = s.find_in_graveyard(P0, &GLITCH_GHOST_SURVEYOR).unwrap();
    let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &GLITCH_GHOST_SURVEYOR).is_none());
}

/// Slick Imitator: "Max speed — {1}, Sacrifice this creature: Copy target
/// spell you control. You may choose new targets for the copy." Not below
/// max speed; a copy of an instant resolves, a copy of a permanent spell
/// becomes a token.
#[test]
fn slick_imitator_copies_a_spell_you_control_at_max_speed() {
    let build = |speed: u32| {
        Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &[SLICK_IMITATOR])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .speed(P0, speed)
            .build()
    };
    let bolted = |speed: u32| {
        let s = build(speed);
        cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolted(3);
    let imitator = s.find_on_battlefield(P0, &SLICK_IMITATOR).unwrap();
    let bolt = spell_at(&s, 0);
    let i = ability_index(&s, imitator, "Copy target spell");
    assert!(
        activate(
            &s,
            P0,
            imitator,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "below max speed"
    );

    let s = bolted(4);
    let bolt = spell_at(&s, 0);
    let mut s = activate(
        &s,
        P0,
        imitator,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        s.find_on_battlefield(P0, &SLICK_IMITATOR).is_none(),
        "sacrificed"
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P1).life, 14, "the bolt and its copy");

    // A permanent spell's copy becomes a token.
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[SLICK_IMITATOR])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .speed(P0, 4)
        .build();
    let imitator = s.find_on_battlefield(P0, &SLICK_IMITATOR).unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let cub = spell_at(&s, 0);
    let mut s = activate(
        &s,
        P0,
        imitator,
        i,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            panic!("a creature spell has no targets: {:?}", s.pending)
        } else {
            resolve_top(&s)
        };
    }
    let cubs = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.oracle_id == Some(BEAR_CUB))
        .count();
    assert_eq!(cubs, 2);
}

/// Vnwxt, Verbose Host (0/4): "Start your engines! You have no maximum
/// hand size. Max speed — If you would draw a card, draw two cards
/// instead."
#[test]
fn vnwxt_draws_two_only_at_max_speed() {
    let s = Scenario::new()
        .hand(P0, &[VNWXT_VERBOSE_HOST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VNWXT_VERBOSE_HOST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    assert_eq!(s.max_hand_size(P0), None);

    for (speed, drawn) in [(3, 1), (4, 2)] {
        let s = Scenario::new()
            .hand(P0, &[OPT])
            .battlefield(P0, &[VNWXT_VERBOSE_HOST])
            .library(P0, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .speed(P0, speed)
            .build();
        let mut s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
        if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ) {
            s = keep_all(&s);
        }
        assert_eq!(s.player(P0).hand.len(), drawn, "speed {speed}");
    }
}
