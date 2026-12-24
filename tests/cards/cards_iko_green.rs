//! Behaviour tests for the green Ikoria: Lair of Behemoths (IKO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cycle(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(s, id, "cycling");
    let s = activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    settle(&s)
}

fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Puts cards headed for the bottom in the order offered.
fn order(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, *player, cards.clone()),
        _ => s.clone(),
    }
}

fn named_counter(s: &GameState, id: ObjectId, kind: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(kind.into()))
}

/// Adventurous Impulse: take a creature or land from the top three; the rest go to the bottom.
#[test]
fn adventurous_impulse_takes_a_creature_or_land() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[ADVENTUROUS_IMPULSE])
            .library(P0, &[SHOCK, LLANOWAR_ELVES, SHOCK, FOREST, PLAINS])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = setup();
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let s = cast(&s, P0, &ADVENTUROUS_IMPULSE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![elves]);
    let s = order(&s);
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    // The two Shocks went to the bottom; the fourth and fifth cards are now on top.
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Forest");

    // A card that's neither is refused, and none may be taken.
    let s = setup();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADVENTUROUS_IMPULSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Almighty Brushwagg: trample; {3}{G}: +3/+3.
#[test]
fn almighty_brushwagg_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[ALMIGHTY_BRUSHWAGG])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let b = s.find_on_battlefield(P0, &ALMIGHTY_BRUSHWAGG).unwrap();
    assert!(s.has_keyword(b, Keyword::Trample));
    let i = ability_index(&s, b, "+3/+3");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(b), s.toughness(b)), (Some(4), Some(4)));
}

/// Barrier Breach: exile up to three enchantments; cycling {2}.
#[test]
fn barrier_breach_exiles_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[PACIFISM, GRIZZLY_BEARS])
        .battlefield(P1, &[PACIFISM])
        .hand(P0, &[BARRIER_BREACH])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let theirs = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BARRIER_BREACH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARRIER_BREACH,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn barrier_breach_cycles() {
    let s = Scenario::new()
        .hand(P0, &[BARRIER_BREACH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cycle(&s, &BARRIER_BREACH);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Charge of the Forever-Beast: reveal a creature card; damage equal to its power.
#[test]
fn charge_of_the_forever_beast_uses_the_revealed_power() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CHARGE_OF_THE_FOREVER_BEAST, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let revealed = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let card = s.find_in_hand(P0, &CHARGE_OF_THE_FOREVER_BEAST).unwrap();
    let pay = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Reveal(c)],
        ..Payment::from_pool()
    };
    let try_with = |c: Option<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(giant)])
                .payment(c.map(pay).unwrap_or_else(Payment::from_pool))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_with(None).is_err(), "the reveal is required");
    assert!(try_with(Some(shock)).is_err(), "only a creature card");
    let s = resolve_top(&try_with(Some(revealed)).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Excavation Mole: trample; mills three when it enters.
#[test]
fn excavation_mole_mills_three() {
    let s = Scenario::new()
        .hand(P0, &[EXCAVATION_MOLE])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &EXCAVATION_MOLE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
    let m = s.find_on_battlefield(P0, &EXCAVATION_MOLE).unwrap();
    assert!(s.has_keyword(m, Keyword::Trample));
}

/// Exuberant Wolfbear: when it attacks, a Human's base P/T become its own.
#[test]
fn exuberant_wolfbear_copies_its_size_onto_a_human() {
    let s = Scenario::new()
        .battlefield(P0, &[EXUBERANT_WOLFBEAR, CHECKPOINT_OFFICER, GRIZZLY_BEARS])
        .build();
    let w = s.find_on_battlefield(P0, &EXUBERANT_WOLFBEAR).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[w], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(human)]);
    let s = settle(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.power(human), Some(1), "declined");
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!((s.power(human), s.toughness(human)), (Some(4), Some(4)));
}

/// Fertilid: enters with two counters; removes one to fetch a basic land for a player.
#[test]
fn fertilid_fetches_basic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FERTILID])
        .counters(P0, &FERTILID, CounterKind::PlusOnePlusOne, 2)
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let f = s.find_on_battlefield(P0, &FERTILID).unwrap();
    assert_eq!(s.power(f), Some(2));
    let i = ability_index(&s, f, "Remove a +1/+1 counter");
    let s = activate(&s, P0, f, i, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    assert_eq!(s.power(f), Some(1));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn fertilid_enters_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[FERTILID])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &FERTILID, vec![], Payment::from_pool()));
    let f = s.find_on_battlefield(P0, &FERTILID).unwrap();
    assert_eq!((s.power(f), s.toughness(f)), (Some(2), Some(2)));
}

/// Fully Grown: +3/+3 and a trample counter.
#[test]
fn fully_grown_pumps_and_adds_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FULLY_GROWN])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FULLY_GROWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert_eq!(named_counter(&s, bears, "trample"), 1);
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Greater Sandwurm: can't be blocked by creatures with power 2 or less; cycling {2}.
#[test]
fn greater_sandwurm_evades_small_creatures() {
    let setup = |blocker| {
        Scenario::new()
            .battlefield(P0, &[GREATER_SANDWURM])
            .battlefield(P1, &[blocker])
            .build()
    };
    for (blocker, can_block) in [(GRIZZLY_BEARS, false), (HILL_GIANT, true)] {
        let s = setup(blocker.clone());
        let w = s.find_on_battlefield(P0, &GREATER_SANDWURM).unwrap();
        let b = s.find_on_battlefield(P1, &blocker).unwrap();
        let s = advance_until(&s, |n| {
            matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[w], P1);
        let s = advance_until(&s, |n| {
            matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let r = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker: w,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), can_block);
    }
}

#[test]
fn greater_sandwurm_cycles() {
    let s = Scenario::new()
        .hand(P0, &[GREATER_SANDWURM])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cycle(&s, &GREATER_SANDWURM);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Honey Mammoth: gain 4 life.
#[test]
fn honey_mammoth_gains_four() {
    let s = Scenario::new()
        .hand(P0, &[HONEY_MAMMOTH])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &HONEY_MAMMOTH,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 24);
}

/// Hornbash Mentor: a trample counter on a non-Human; pumps creatures with trample.
#[test]
fn hornbash_mentor_grants_and_rewards_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .hand(P0, &[HORNBASH_MENTOR])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HORNBASH_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(human)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!(named_counter(&s, bears, "trample"), 1);

    let s = Scenario::new()
        .battlefield(P0, &[HORNBASH_MENTOR, GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("trample".into()), 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let m = s.find_on_battlefield(P0, &HORNBASH_MENTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let i = ability_index(&s, m, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(human), Some(1), "no trample");
    assert_eq!(s.power(m), Some(3));
}

/// Humble Naturalist: any colour, only for creature spells.
#[test]
fn humble_naturalist_pays_only_for_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMBLE_NATURALIST])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let h = s.find_on_battlefield(P0, &HUMBLE_NATURALIST).unwrap();
    let i = 0;
    let s = activate_for_mana(&s, P0, h, i, Payment::from_pool(), ManaType::Red).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn humble_naturalist_casts_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMBLE_NATURALIST, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let h = s.find_on_battlefield(P0, &HUMBLE_NATURALIST).unwrap();
    let i = 0;
    let s = activate_for_mana(&s, P0, h, i, Payment::from_pool(), ManaType::Red).unwrap();
    let f = s.find_on_battlefield(P0, &FOREST).unwrap();
    let j = 0;
    let s = activate_for_mana(&s, P0, f, j, Payment::from_pool(), ManaType::Green).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Ivy Elemental: enters with X counters.
#[test]
fn ivy_elemental_enters_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[IVY_ELEMENTAL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &IVY_ELEMENTAL,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let e = s.find_on_battlefield(P0, &IVY_ELEMENTAL).unwrap();
    assert_eq!((s.power(e), s.toughness(e)), (Some(3), Some(3)));
}

/// Kogla, the Titan Ape: fights on entering, destroys on attacking, bounces a Human for indestructible.
#[test]
fn kogla_fights_when_it_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[KOGLA_THE_TITAN_APE])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KOGLA_THE_TITAN_APE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let k = s.find_on_battlefield(P0, &KOGLA_THE_TITAN_APE).unwrap();
    assert_eq!(s.object(k).unwrap().damage, 2);
}

#[test]
fn kogla_destroys_an_artifact_or_enchantment_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[KOGLA_THE_TITAN_APE, PACIFISM])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let k = s.find_on_battlefield(P0, &KOGLA_THE_TITAN_APE).unwrap();
    let mine = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[k], P1);
    for bad in [mine, bears] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

#[test]
fn kogla_returns_a_human_for_indestructible() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KOGLA_THE_TITAN_APE, CHECKPOINT_OFFICER, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let k = s.find_on_battlefield(P0, &KOGLA_THE_TITAN_APE).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, k, "Return target Human");
    assert!(
        activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(human)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &CHECKPOINT_OFFICER).is_some());
    assert!(s.has_keyword(k, Keyword::Indestructible));
}

/// Lead the Stampede: any number of creature cards from the top five.
#[test]
fn lead_the_stampede_takes_any_number_of_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LEAD_THE_STAMPEDE])
        .library(
            P0,
            &[
                LLANOWAR_ELVES,
                FOREST,
                GRIZZLY_BEARS,
                SHOCK,
                HILL_GIANT,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEAD_THE_STAMPEDE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![elves, bears, giant]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Migration Path: two basic lands tapped; cycling {2}.
#[test]
fn migration_path_fetches_two_basics() {
    let s = Scenario::new()
        .hand(P0, &[MIGRATION_PATH])
        .library(P0, &[FOREST, PLAINS, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let f = find_in_library(&s, P0, &FOREST).unwrap();
    let p = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = resolve_top(&cast(&s, P0, &MIGRATION_PATH, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![f, p]);
    for card in [FOREST, PLAINS] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
}

#[test]
fn migration_path_cycles() {
    let s = Scenario::new()
        .hand(P0, &[MIGRATION_PATH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cycle(&s, &MIGRATION_PATH);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Monstrous Step: +7/+7 and an optional second creature must block it; cycling {2}.
#[test]
fn monstrous_step_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MONSTROUS_STEP])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONSTROUS_STEP,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(9), Some(9)));
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn monstrous_step_works_without_a_second_target() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MONSTROUS_STEP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONSTROUS_STEP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(9));
}

#[test]
fn monstrous_step_cycles() {
    let s = Scenario::new()
        .hand(P0, &[MONSTROUS_STEP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cycle(&s, &MONSTROUS_STEP);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Mosscoat Goriak: a 2/4 with vigilance.
#[test]
fn mosscoat_goriak_is_a_two_four_vigilance() {
    let s = Scenario::new().battlefield(P0, &[MOSSCOAT_GORIAK]).build();
    let g = s.find_on_battlefield(P0, &MOSSCOAT_GORIAK).unwrap();
    assert!(s.has_keyword(g, Keyword::Vigilance));
    assert_eq!((s.power(g), s.toughness(g)), (Some(2), Some(4)));
}

/// Mythos of Brokkos: with {U}{B}, tutor a card to the graveyard; return up to two permanents.
#[test]
fn mythos_of_brokkos_returns_permanents() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, SHOCK])
        .library(P0, &[HILL_GIANT])
        .hand(P0, &[MYTHOS_OF_BROKKOS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_BROKKOS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears, forest]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "no search without {{U}}{{B}}"
    );
}

#[test]
fn mythos_of_brokkos_with_blue_and_black_searches_first() {
    let s = Scenario::new()
        .library(P0, &[HILL_GIANT, FOREST])
        .hand(P0, &[MYTHOS_OF_BROKKOS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_BROKKOS,
        vec![],
        Payment::from_pool(),
    ));
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    // The searched card is in the graveyard and can be returned right away.
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Ram Through: damage equal to power; excess goes to the controller with trample.
#[test]
fn ram_through_without_trample_deals_only_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RAM_THROUGH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAM_THROUGH,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn ram_through_with_trample_tramples_over() {
    let s = Scenario::new()
        .battlefield(P0, &[EXCAVATION_MOLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RAM_THROUGH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mole = s.find_on_battlefield(P0, &EXCAVATION_MOLE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAM_THROUGH,
        vec![Target::Object(mole), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 19, "3 power, 2 lethal: 1 excess");
}

#[test]
fn ram_through_refuses_your_own_second_target() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[RAM_THROUGH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RAM_THROUGH,
            vec![Target::Object(giant), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Sudden Spinnerets: +1/+3, a reach counter, untap.
#[test]
fn sudden_spinnerets_untaps_and_adds_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SUDDEN_SPINNERETS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    s.object_mut(bears).unwrap().tapped = true;
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUDDEN_SPINNERETS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(5)));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Reach));
}

/// Survivors' Bond: Humans and non-Humans from the graveyard, one or both.
#[test]
fn survivors_bond_returns_either_or_both() {
    let setup = || {
        Scenario::new()
            .graveyard(P0, &[CHECKPOINT_OFFICER, GRIZZLY_BEARS])
            .hand(P0, &[SURVIVORS_BOND])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let cast_modes = |s: &GameState, modes: Vec<usize>, targets: Vec<Target>| {
        let c = s.find_in_hand(P0, &SURVIVORS_BOND).unwrap();
        resolve_top(&act(
            s,
            GameAction::cast(P0, c)
                .payment(Payment::from_pool())
                .modes(modes)
                .targets(targets)
                .build(),
        ))
    };
    let s = setup();
    let human = s.find_in_graveyard(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let both = cast_modes(
        &s,
        vec![0, 1],
        vec![Target::Object(human), Target::Object(bears)],
    );
    assert!(both.find_in_hand(P0, &CHECKPOINT_OFFICER).is_some());
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());

    let s = setup();
    let human = s.find_in_graveyard(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let only = cast_modes(&s, vec![1], vec![Target::Object(bears)]);
    assert!(only.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(only.find_in_graveyard(P0, &CHECKPOINT_OFFICER).is_some());
    // The Human mode refuses a non-Human.
    let c = s.find_in_hand(P0, &SURVIVORS_BOND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, c)
                .payment(Payment::from_pool())
                .modes(vec![0])
                .targets(vec![Target::Object(bears)])
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let _ = human;
}

/// Thwart the Enemy: prevent all damage from opposing creatures this turn, including later arrivals.
#[test]
fn thwart_the_enemy_prevents_opposing_creature_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[THWART_THE_ENEMY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THWART_THE_ENEMY,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[mine], P1));
    let s = block(&s, P1, giant, mine);
    let s = advance_until(&s, |n| n.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.object(mine).unwrap().damage,
        0,
        "their damage is prevented"
    );
    assert_eq!(s.object(giant).unwrap().damage, 2, "yours isn't");
}

/// Titanoth Rex: trample; cycling {1}{G} puts a trample counter on a creature.
#[test]
fn titanoth_rex_cycling_gives_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TITANOTH_REX])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &TITANOTH_REX).unwrap();
    let i = ability_index(&s, id, "ycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!(named_counter(&s, bears, "trample"), 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Wilt: destroy an artifact or enchantment; cycling {2}.
#[test]
fn wilt_destroys_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P1, &[PACIFISM, SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[WILT, WILT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pac = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WILT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILT,
        vec![Target::Object(pac)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

#[test]
fn wilt_cycles() {
    let s = Scenario::new()
        .hand(P0, &[WILT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cycle(&s, &WILT);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Vivien, Monsters' Advocate: +1 makes a Beast with a chosen counter.
#[test]
fn vivien_makes_a_beast_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_MONSTERS_ADVOCATE])
        .build();
    let v = s
        .find_on_battlefield(P0, &VIVIEN_MONSTERS_ADVOCATE)
        .unwrap();
    let i = ability_index(&s, v, "Create a 3/3");
    let s = activate(&s, P0, v, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 2)
    } else {
        s
    };
    let s = settle(&s);
    let beast = s
        .permanents()
        .find(|o| o.card.name == "Beast Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(3), Some(3)));
    assert_eq!(named_counter(&s, beast, "trample"), 1);
}

/// Vivien: cast creature spells from the top of the library.
#[test]
fn vivien_casts_creatures_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_MONSTERS_ADVOCATE])
        .library(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let top = s.player(P0).library[0];
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, top)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Vivien -2: the next creature spell cast this turn searches for a creature with lesser mana value.
#[test]
fn vivien_minus_two_fetches_a_cheaper_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_MONSTERS_ADVOCATE])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[LLANOWAR_ELVES, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let v = s
        .find_on_battlefield(P0, &VIVIEN_MONSTERS_ADVOCATE)
        .unwrap();
    let i = ability_index(&s, v, "When you next cast");
    let s = settle(&activate(&s, P0, v, i, vec![], Payment::from_pool()).unwrap());
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    let s = settle(&s);
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![elves]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// "This creature enters with your choice of ..." (rules 614.1c, 614.12).
#[test]
fn flycatcher_giraffid_enters_with_the_chosen_counter() {
    let s = Scenario::new()
        .hand(P0, &[FLYCATCHER_GIRAFFID])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLYCATCHER_GIRAFFID,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &FLYCATCHER_GIRAFFID).unwrap();
    assert!(s.has_keyword(id, Keyword::Vigilance));
    assert!(!s.has_keyword(id, Keyword::Reach));
}

/// Auspicious Starrix, the second to mutate: exiles down to the second
/// permanent card and puts both onto the battlefield, lands too; the rest
/// stay in exile.
#[test]
fn auspicious_starrix_finds_a_permanent_per_mutation() {
    let sc = Scenario::new()
        .hand(P0, &[AUSPICIOUS_STARRIX])
        .library(P0, &[SHOCK, FOREST, SHOCK, SERRA_ANGEL, LLANOWAR_ELVES]);
    let (s, id) = mutate_onto_bear(sc, &GLOWSTONE_RECLUSE, &GRIZZLY_BEARS, true);
    let s = settle(&s);
    let s = settle(&mutate(&s, P0, &AUSPICIOUS_STARRIX, id, true));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.exile.len(), 2, "the two Shocks");
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(pt(&s, id), (10, 10), "6/6 and Glowstone Recluse's counters");
}

/// Its ruling: with too few permanent cards, the whole library is exiled.
#[test]
fn auspicious_starrix_can_exile_the_whole_library() {
    let sc = Scenario::new().library(P0, &[SHOCK, SHOCK]);
    let (s, _) = mutate_onto_bear(sc, &AUSPICIOUS_STARRIX, &GRIZZLY_BEARS, true);
    let s = settle(&s);
    assert_eq!((s.exile.len(), s.player(P0).library.len()), (2, 0));
}

/// Essence Symbiote sees each creature you control mutate, itself included.
#[test]
fn essence_symbiote_sees_creatures_mutate() {
    let sc = Scenario::new()
        .battlefield(P0, &[ESSENCE_SYMBIOTE])
        .hand(P0, &[GLOWSTONE_RECLUSE]);
    let (s, id) = mutate_onto_bear(sc, &GLOWSTONE_RECLUSE, &GRIZZLY_BEARS, true);
    let s = settle(&s);
    assert_eq!(pt(&s, id), (5, 6), "2/3, two counters and one more");
    assert_eq!(s.player(P0).life, 22);
    let symbiote = bf(&s, P0, &ESSENCE_SYMBIOTE);
    let s = settle(&mutate(&s, P0, &GLOWSTONE_RECLUSE, symbiote, false));
    assert_eq!(pt(&s, symbiote), (5, 5));
    assert_eq!(s.player(P0).life, 24);
}

/// Its ruling: 2 life even if the creature is gone as it resolves.
#[test]
fn essence_symbiote_gains_life_with_the_creature_gone() {
    let sc = Scenario::new()
        .battlefield(P0, &[ESSENCE_SYMBIOTE])
        .hand(P0, &[MURDER]);
    let (s, id) = mutate_onto_bear(sc, &GLOWSTONE_RECLUSE, &GRIZZLY_BEARS, true);
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let s = cast_from(
        &s,
        P0,
        murder,
        vec![Target::Object(id)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 22);
    // Both cards went to the graveyard (731.3).
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GLOWSTONE_RECLUSE).is_some());
}

/// Gemrazer destroys an artifact or enchantment an opponent controls.
#[test]
fn gemrazer_destroys_an_artifact() {
    let sc = Scenario::new().battlefield(P1, &[SOL_RING]);
    let (s, id) = mutate_onto_bear(sc, &GEMRAZER, &GRIZZLY_BEARS, true);
    let ring = bf(&s, P1, &SOL_RING);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.has_keyword(id, Keyword::Reach) && s.has_keyword(id, Keyword::Trample));
}

/// Glowstone Recluse: two +1/+1 counters.
#[test]
fn glowstone_recluse_gets_two_counters() {
    let (s, id) = mutate_onto_bear(Scenario::new(), &GLOWSTONE_RECLUSE, &GRIZZLY_BEARS, false);
    let s = settle(&s);
    assert_eq!(pt(&s, id), (4, 4));
    assert!(s.has_keyword(id, Keyword::Reach));
}

/// Migratory Greathorn fetches a basic land, tapped.
#[test]
fn migratory_greathorn_fetches_a_basic() {
    let sc = Scenario::new().library(P0, &[SHOCK, FOREST, SERRA_ANGEL]);
    let (s, _) = mutate_onto_bear(sc, &MIGRATORY_GREATHORN, &GRIZZLY_BEARS, true);
    let s = settle(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = settle(&choose(&s, P0, vec![forest]));
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
}
