//! Behaviour tests for the Nemesis (NEM) artifacts.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn power_toughness(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Belbe's Armor: -X/+X for the X paid.
#[test]
fn belbes_armor_trades_power_for_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[BELBES_ARMOR, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let armor = s.find_on_battlefield(P0, &BELBES_ARMOR).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let target = vec![Target::Object(giant)];
    assert!(activate_x(&s, P0, armor, 0, target.clone(), Payment::default(), 3).is_err());
    let s = activate_x(&s, P0, armor, 0, target, Payment::default(), 2).unwrap();
    let s = resolve_top(&s);
    assert_eq!(power_toughness(&s, giant), (1, 5));
    assert!(s.object(armor).unwrap().tapped);
}

/// Belbe's Portal: only a creature card of the chosen type, and putting it
/// there is optional (ruling).
#[test]
fn belbes_portal_puts_the_chosen_type_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[BELBES_PORTAL, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let s = resolve_top(&cast(&s, P0, &BELBES_PORTAL, vec![], Payment::default()));
    let s = name(&s, P0, "Elf");
    let portal = s.find_on_battlefield(P0, &BELBES_PORTAL).unwrap();
    let i = ability_index(&s, portal, "creature card of the chosen type");
    let s = activate(&s, P0, portal, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let elf = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 2);
    let s = choose(&s, P0, vec![elf]);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

fn fade(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::fade())
}

/// Complex Automaton: bounces itself in its controller's upkeep with seven
/// permanents, not with six.
#[test]
fn complex_automaton_returns_with_seven_permanents() {
    for (forests, returns) in [(5, false), (6, true)] {
        let mut mine = vec![FOREST; forests];
        mine.push(COMPLEX_AUTOMATON);
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &mine)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Draw
        });
        assert_eq!(
            s.find_in_hand(P0, &COMPLEX_AUTOMATON).is_some(),
            returns,
            "{forests} forests"
        );
    }
}

/// Eye of Yawgmoth: reveal as many cards as the sacrificed creature's power,
/// keep one, exile the rest.
#[test]
fn eye_of_yawgmoth_digs_as_deep_as_the_sacrificed_power() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_YAWGMOTH, HILL_GIANT])
        .library(P0, &[SWAMP, GRIZZLY_BEARS, FOREST, LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let eye = s.find_on_battlefield(P0, &EYE_OF_YAWGMOTH).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(giant)],
        ..Payment::default()
    };
    let s = activate(&s, P0, eye, 0, vec![], payment).unwrap();
    let s = resolve_top(&s);
    let fourth = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![fourth]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Flint Golem: the defending player mills three when it's blocked, once
/// however many block; unblocked, nobody does.
#[test]
fn flint_golem_mills_the_defender_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FLINT_GOLEM])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .unknown_library(P1, 5)
        .build();
    let golem = s.find_on_battlefield(P0, &FLINT_GOLEM).unwrap();
    let blockers = [
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap(),
        s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap(),
    ];
    let s = to_declare_blockers(&attack(&s, P0, &[golem], P1));
    let unblocked = try_declare_blocks(&s, P1, &[]).unwrap();
    assert!(unblocked.stack.is_empty());
    let s = try_declare_blocks(&s, P1, &[(blockers[0], golem), (blockers[1], golem)]).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Flowstone Armor: +1/-1 lasts while the Armor stays tapped, and it may
/// stay tapped through its controller's untap step.
#[test]
fn flowstone_armor_lasts_while_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWSTONE_ARMOR, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let armor = s.find_on_battlefield(P0, &FLOWSTONE_ARMOR).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, armor, "remains tapped");
    let s = activate(
        &s,
        P0,
        armor,
        i,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(power_toughness(&s, giant), (4, 2));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let kept = choose(&s, P0, vec![]);
    let untapped = choose(&s, P0, vec![armor]);
    let (tapped, loose) = if kept.object(armor).unwrap().tapped {
        (kept, untapped)
    } else {
        (untapped, kept)
    };
    assert_eq!(power_toughness(&tapped, giant), (4, 2));
    assert!(!loose.object(armor).unwrap().tapped);
    assert_eq!(power_toughness(&loose, giant), (3, 3));
}

/// Flowstone Thopter: each activation is +1/-1 and flying until end of turn.
#[test]
fn flowstone_thopter_takes_off() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWSTONE_THOPTER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let thopter = s.find_on_battlefield(P0, &FLOWSTONE_THOPTER).unwrap();
    assert!(!s.has_keyword(thopter, Keyword::Flying));
    let once = |s: &GameState| {
        resolve_top(&activate(s, P0, thopter, 0, vec![], Payment::default()).unwrap())
    };
    let s = once(&once(&s));
    assert_eq!(power_toughness(&s, thopter), (6, 2));
    assert!(s.has_keyword(thopter, Keyword::Flying));
}

/// Parallax Inhibitor: a fade counter on each of your permanents with fading,
/// and on nothing else.
#[test]
fn parallax_inhibitor_refills_your_fading_permanents() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PARALLAX_INHIBITOR,
                REJUVENATION_CHAMBER,
                CLOUDSKATE,
                GRIZZLY_BEARS,
            ],
        )
        .counters(P0, &REJUVENATION_CHAMBER, CounterKind::fade(), 2)
        .battlefield(P1, &[TANGLE_WIRE])
        .counters(P1, &TANGLE_WIRE, CounterKind::fade(), 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let on = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let inhibitor = on(P0, &PARALLAX_INHIBITOR);
    let chamber = on(P0, &REJUVENATION_CHAMBER);
    let skate = on(P0, &CLOUDSKATE);
    let bears = on(P0, &GRIZZLY_BEARS);
    let wire = on(P1, &TANGLE_WIRE);
    let i = ability_index(&s, inhibitor, "Put a fade counter");
    let s = activate(&s, P0, inhibitor, i, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_on_battlefield(P0, &PARALLAX_INHIBITOR).is_none(),
        "sacrificed as a cost"
    );
    let s = resolve_top(&s);
    assert_eq!(fade(&s, chamber), 3);
    assert_eq!(fade(&s, skate), 1);
    assert_eq!(fade(&s, bears), 0);
    assert_eq!(fade(&s, wire), 2);
}

/// Rejuvenation Chamber: tapping gains 2 life, and uses no fade counter.
#[test]
fn rejuvenation_chamber_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[REJUVENATION_CHAMBER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REJUVENATION_CHAMBER,
        vec![],
        Payment::from_pool(),
    ));
    let chamber = s.find_on_battlefield(P0, &REJUVENATION_CHAMBER).unwrap();
    let i = ability_index(&s, chamber, "You gain 2 life");
    let gain = |s: &GameState| activate(s, P0, chamber, i, vec![], Payment::default());
    let s = resolve_top(&gain(&s).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(fade(&s, chamber), 2);
    assert!(gain(&s).is_err(), "tapped");
}

/// Rusting Golem: as big as its fade counters, and dead with none.
#[test]
fn rusting_golem_shrinks_with_its_counters() {
    let s = Scenario::new()
        .hand(P0, &[RUSTING_GOLEM])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &RUSTING_GOLEM, vec![], Payment::from_pool()));
    let golem = s.find_on_battlefield(P0, &RUSTING_GOLEM).unwrap();
    assert_eq!(power_toughness(&s, golem), (5, 5));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert_eq!(power_toughness(&s, golem), (4, 4));

    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[RUSTING_GOLEM])
        .counters(P0, &RUSTING_GOLEM, CounterKind::fade(), 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &RUSTING_GOLEM).is_none());
}

/// P1's upkeep with a Tangle Wire of P0's on the battlefield, its trigger
/// resolving.
fn in_their_upkeep(counters: u32) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .battlefield(P0, &[TANGLE_WIRE, FOREST])
        .counters(P0, &TANGLE_WIRE, CounterKind::fade(), counters)
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS, SOL_RING, PARALLAX_WAVE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    resolve_top(&s)
}

fn tapped_of(s: &GameState, p: PlayerId) -> usize {
    s.battlefield
        .iter()
        .filter_map(|id| s.object(*id))
        .filter(|o| o.controller == p && o.tapped)
        .count()
}

/// Tangle Wire: the player whose upkeep it is chooses that many of their
/// untapped artifacts, creatures and lands.
#[test]
fn tangle_wire_makes_that_player_tap_one_per_counter() {
    let s = in_their_upkeep(2);
    let on = |c: &OracleId| s.find_on_battlefield(P1, c).unwrap();
    let pick = |objects| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![on(&FOREST)]).is_err(), "two of them");
    assert!(pick(vec![on(&FOREST), on(&PARALLAX_WAVE)]).is_err());
    let s = choose(&s, P1, vec![on(&FOREST), on(&SOL_RING)]);
    assert_eq!(tapped_of(&s, P1), 2);
    assert_eq!(tapped_of(&s, P0), 0);
}

/// Tangle Wire with more counters than they have permanents, and with none.
#[test]
fn tangle_wire_taps_what_there_is() {
    assert_eq!(tapped_of(&in_their_upkeep(4), P1), 3);
    let none = in_their_upkeep(0);
    assert_eq!(tapped_of(&none, P1), 0);
    assert!(none.pending.is_none(), "nothing to choose");
}

/// Predator, Flagship: grants flying, and destroys only what flies.
#[test]
fn predator_flagship_lifts_then_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[PREDATOR_FLAGSHIP])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let ship = s.find_on_battlefield(P0, &PREDATOR_FLAGSHIP).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let target = || vec![Target::Object(giant)];
    let destroy = ability_index(&s, ship, "Destroy target");
    let lift = ability_index(&s, ship, "gains flying");
    assert!(activate(&s, P0, ship, destroy, target(), Payment::default()).is_err());
    let s = resolve_top(&activate(&s, P0, ship, lift, target(), Payment::default()).unwrap());
    assert!(s.has_keyword(giant, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, ship, destroy, target(), Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Runs from P0's end step into P1's draw step with `hand` cards in P1's
/// hand, and returns (P0's life, P1's life).
fn after_their_upkeep(card: OracleId, hand: usize) -> (i32, i32) {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[card])
        .unknown_hand(P1, hand)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    (s.player(P0).life, s.player(P1).life)
}

/// Rackling: 3 minus the opponent's hand, never less than nothing.
#[test]
fn rackling_punishes_a_small_hand() {
    assert_eq!(after_their_upkeep(RACKLING, 0), (20, 17));
    assert_eq!(after_their_upkeep(RACKLING, 2), (20, 19));
    assert_eq!(after_their_upkeep(RACKLING, 5), (20, 20));
}

/// Viseling: the opponent's hand minus 4.
#[test]
fn viseling_punishes_a_big_hand() {
    assert_eq!(after_their_upkeep(VISELING, 6), (20, 18));
    assert_eq!(after_their_upkeep(VISELING, 4), (20, 20));
    assert_eq!(after_their_upkeep(VISELING, 1), (20, 20));
}

/// The chosen type is still used if the Portal leaves before its ability
/// resolves.
#[test]
fn belbes_portal_gone_before_resolving_still_uses_its_type() {
    let s = Scenario::new()
        .hand(
            P0,
            &[BELBES_PORTAL, LLANOWAR_ELVES, GRIZZLY_BEARS, NATURALIZE],
        )
        .mana(P0, ManaType::Colorless, 8)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BELBES_PORTAL, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Elf");
    let portal = s.find_on_battlefield(P0, &BELBES_PORTAL).unwrap();
    let i = ability_index(&s, portal, "creature card of the chosen type");
    let s = activate(&s, P0, portal, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(portal)],
        Payment::from_pool(),
    ));
    assert!(s.object(portal).is_none());
    let s = resolve_top(&s);
    let elf = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    let s = choose(&s, P0, vec![elf]);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

/// The "if" is checked again as the trigger resolves (rule 603.4).
#[test]
fn complex_automaton_stays_if_the_seventh_permanent_leaves_in_response() {
    let mut mine = vec![FOREST; 5];
    mine.extend([COMPLEX_AUTOMATON, GRIZZLY_BEARS]);
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &mine)
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &COMPLEX_AUTOMATON).is_some());
}

/// Eye of Yawgmoth with a creature of power 0 reveals nothing; with fewer
/// cards than its power, it takes one of what there is.
#[test]
fn eye_of_yawgmoth_with_no_power_or_a_short_library() {
    for (creature, cards) in [(ORNITHOPTER, 3), (HILL_GIANT, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[EYE_OF_YAWGMOTH, creature.clone()])
            .library(P0, &[SWAMP, GRIZZLY_BEARS, FOREST][..cards])
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let eye = s.find_on_battlefield(P0, &EYE_OF_YAWGMOTH).unwrap();
        let victim = s.find_on_battlefield(P0, &creature).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(victim)],
            ..Payment::from_pool()
        };
        let s = activate(&s, P0, eye, 0, vec![], payment).unwrap();
        let s = resolve_top(&s);
        if creature == ORNITHOPTER {
            assert!(s.pending.is_none());
            assert_eq!(s.player(P0).library.len(), 3);
            assert!(exiled_owned_by(&s, P0).is_empty());
        } else {
            let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
            let s = choose(&s, P0, vec![bears]);
            assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
            assert_eq!(exiled_owned_by(&s, P0).len(), 1);
            assert!(s.player(P0).library.is_empty());
        }
    }
}

/// Flowstone Armor untapped before its ability resolves does nothing; once
/// the Armor leaves, the change ends (rule 611.2b).
#[test]
fn flowstone_armor_untapped_early_or_removed_later() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWSTONE_ARMOR, HILL_GIANT, TRICKSTER_MAGE])
        .hand(P0, &[FOREST, NATURALIZE])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let armor = s.find_on_battlefield(P0, &FLOWSTONE_ARMOR).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let mage = s.find_on_battlefield(P0, &TRICKSTER_MAGE).unwrap();
    let i = ability_index(&s, armor, "remains tapped");
    let s = activate(
        &s,
        P0,
        armor,
        i,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();

    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let j = ability_index(&s, mage, "tap or untap");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let early = activate(&s, P0, mage, j, vec![Target::Object(armor)], payment).unwrap();
    let early = option(&resolve_top(&early), P0, 1);
    let early = option(&early, P0, 1);
    assert!(!early.object(armor).unwrap().tapped);
    let early = resolve_top(&early);
    assert_eq!(power_toughness(&early, giant), (3, 3));

    let s = resolve_top(&s);
    assert_eq!(power_toughness(&s, giant), (4, 2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(armor)],
        Payment::from_pool(),
    ));
    assert_eq!(power_toughness(&s, giant), (3, 3));
}

/// Kill Switch: every other artifact is tapped and stays tapped through its
/// controller's untap step while the Switch stays tapped; artifacts that
/// arrive later aren't affected (ruling).
#[test]
fn kill_switch_locks_the_artifacts_there_were() {
    let s = Scenario::new()
        .battlefield(P0, &[KILL_SWITCH, FLOWSTONE_THOPTER])
        .battlefield(P1, &[BELBES_ARMOR, HILL_GIANT])
        .hand(P1, &[FLOWSTONE_ARMOR])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let switch = s.find_on_battlefield(P0, &KILL_SWITCH).unwrap();
    let thopter = s.find_on_battlefield(P0, &FLOWSTONE_THOPTER).unwrap();
    let theirs = s.find_on_battlefield(P1, &BELBES_ARMOR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, switch, "Tap all other");
    let s = resolve_top(&activate(&s, P0, switch, i, vec![], Payment::default()).unwrap());
    for id in [switch, thopter, theirs] {
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(!s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(theirs).unwrap().tapped);
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::Colorless, 3);
    let s = resolve_top(&cast(
        &s,
        P1,
        &FLOWSTONE_ARMOR,
        vec![],
        Payment::from_pool(),
    ));
    let newcomer = s.find_on_battlefield(P1, &FLOWSTONE_ARMOR).unwrap();
    // P0 untaps the Switch (and, with it gone, stops holding the rest).
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(switch).unwrap().tapped);
    assert!(s.object(thopter).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(theirs).unwrap().tapped);
    assert!(!s.object(newcomer).unwrap().tapped);
}
