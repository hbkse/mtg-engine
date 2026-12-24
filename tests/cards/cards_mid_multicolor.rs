//! Behaviour tests for the multicolored Innistrad: Midnight Hunt (MID) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Casts `card` from P0's hand paying from the pool, then settles.
fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Casts the graveyard card `card` with its flashback cost from the pool.
fn cast_flashback(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).unwrap();
    settle(
        &cast_from(
            s,
            P0,
            id,
            targets,
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
        .unwrap(),
    )
}

/// Answers a pending trigger-target decision with `targets`.
fn answer_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    settle(&choose_targets(s, P0, targets))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn in_exile(s: &GameState, player: PlayerId, name: &str) -> bool {
    s.exile.iter().any(|id| {
        let o = s.object(*id).unwrap();
        o.owner == player && o.card.name == name
    })
}

/// Advances to P0's beginning of combat and resolves what triggered there.
fn to_combat(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    settle(&s)
}

// ---------------------------------------------------------------------------
// Cards

/// Angelfire Ignition: two +1/+1 counters and five keywords; flashback.
#[test]
fn angelfire_ignition_buffs_a_creature_and_has_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ANGELFIRE_IGNITION])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &ANGELFIRE_IGNITION, vec![Target::Object(bears)]);
    assert_eq!(counters(&s, bears), 2);
    for k in [
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Lifelink,
        Keyword::Indestructible,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(bears, k), "{k:?}");
    }
    let s = cast_flashback(&s, &ANGELFIRE_IGNITION, vec![Target::Object(bears)]);
    assert_eq!(counters(&s, bears), 4);
    assert!(s.find_in_graveyard(P0, &ANGELFIRE_IGNITION).is_none());
}

/// Arcane Infusion: look at four, may take an instant or sorcery, the rest
/// to the bottom.
#[test]
fn arcane_infusion_takes_an_instant_or_sorcery_from_the_top_four() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ARCANE_INFUSION])
            .library(
                P0,
                &[GRIZZLY_BEARS, LIGHTNING_BOLT, FOREST, SHOCK, SAVANNAH_LIONS],
            )
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = cast_and_settle(&build(), &ARCANE_INFUSION, vec![]);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    // A creature isn't an option.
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
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    // The fifth card stays on top; the other three go to the bottom.
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Savannah Lions");
    assert_eq!(s.player(P0).library.len(), 4);

    // Declining takes nothing.
    let s = cast_and_settle(&build(), &ARCANE_INFUSION, vec![]);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Bladestitched Skaab: "Other Zombies you control get +1/+0."
#[test]
fn bladestitched_skaab_pumps_your_other_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADESTITCHED_SKAAB, SCRAPSKIN_DRAKE, GRIZZLY_BEARS])
        .battlefield(P1, &[SCRAPSKIN_DRAKE])
        .build();
    let skaab = s.find_on_battlefield(P0, &BLADESTITCHED_SKAAB).unwrap();
    let drake = s.find_on_battlefield(P0, &SCRAPSKIN_DRAKE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SCRAPSKIN_DRAKE).unwrap();
    assert_eq!(s.power(drake), Some(3));
    assert_eq!(s.power(skaab), Some(2), "not itself");
    assert_eq!(s.power(bears), Some(2), "not a Zombie");
    assert_eq!(s.power(theirs), Some(2), "not yours");
}

/// Can't Stay Away: returns a cheap creature that's exiled if it would die.
#[test]
fn cant_stay_away_returns_a_creature_that_exiles_when_it_dies() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[CANT_STAY_AWAY, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CANT_STAY_AWAY,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 4"
    );
    let s = cast_and_settle(&s, &CANT_STAY_AWAY, vec![Target::Object(bears)]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(in_exile(&s, P0, "Grizzly Bears"));
}

/// Corpse Cobble: sacrifice any number of creatures; an X/X menace Zombie
/// where X is their total power.
#[test]
fn corpse_cobble_makes_a_zombie_as_big_as_the_sacrificed_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[CORPSE_COBBLE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CORPSE_COBBLE,
        vec![],
        Payment {
            additional: vec![
                AdditionalCost::Sacrifice(bears),
                AdditionalCost::Sacrifice(giant),
            ],
            ..Payment::default()
        },
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(5), Some(5)));
    assert!(s.has_keyword(zombie, Keyword::Menace));
    let _ = lions;
}

/// Croaking Counterpart: a token copy that's a 1/1 green Frog.
#[test]
fn croaking_counterpart_copies_as_a_green_frog() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CROAKING_COUNTERPART])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_and_settle(&s, &CROAKING_COUNTERPART, vec![Target::Object(giant)]);
    let copy = s.find_on_battlefield_named(P0, "Hill Giant").unwrap();
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(1), Some(1)));
    let ch = s.characteristics(copy).unwrap();
    assert_eq!(ch.colors, vec![Color::Green]);
    assert!(ch.has_subtype("Frog"));
    assert!(!ch.has_subtype("Giant"));
}

/// Dawnhart Wardens: coven pumps your creatures at the beginning of combat.
#[test]
fn dawnhart_wardens_pump_the_team_with_coven() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNHART_WARDENS, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = to_combat(&s);
    assert_eq!(s.power(elves), Some(2));
    assert_eq!(s.power(lions), Some(2), "only yours");

    let s = Scenario::new()
        .battlefield(P0, &[DAWNHART_WARDENS, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = to_combat(&s);
    assert_eq!(s.power(bears), Some(2));
}

/// Dire-Strain Rampage: destroying a land lets its controller fetch two
/// basics tapped; anything else, one.
#[test]
fn dire_strain_rampage_fetches_two_for_a_land_and_one_otherwise() {
    let build = |p1: &[OracleId], p1_hand_target: bool| {
        let _ = p1_hand_target;
        Scenario::new()
            .battlefield(P1, p1)
            .hand(P0, &[DIRE_STRAIN_RAMPAGE])
            .library(P1, &[FOREST, FOREST, PLAINS])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    // A land: up to two basics.
    let s = build(&[SWAMP], false);
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let s = cast_and_settle(&s, &DIRE_STRAIN_RAMPAGE, vec![Target::Object(swamp)]);
    let s = option(&s, P1, 1);
    let f1 = find_in_library(&s, P1, &FOREST).unwrap();
    let p = find_in_library(&s, P1, &PLAINS).unwrap();
    let s = choose(&s, P1, vec![f1, p]);
    assert_eq!(s.find_all_on_battlefield(P1, &FOREST).len(), 1);
    assert_eq!(s.find_all_on_battlefield(P1, &PLAINS).len(), 1);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);

    // An artifact: only one.
    let s = build(&[MIND_STONE], false);
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let s = cast_and_settle(&s, &DIRE_STRAIN_RAMPAGE, vec![Target::Object(stone)]);
    let s = option(&s, P1, 1);
    let f1 = find_in_library(&s, P1, &FOREST).unwrap();
    let p = find_in_library(&s, P1, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![f1, p]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "at most one"
    );
    let s = choose(&s, P1, vec![f1]);
    assert_eq!(s.find_all_on_battlefield(P1, &FOREST).len(), 1);
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_none());
}

/// Diregraf Rebirth: costs {1} less for each creature that died this turn.
#[test]
fn diregraf_rebirth_costs_less_and_reanimates() {
    let build = |died: u32, mana: u32| {
        Scenario::new()
            .graveyard(P0, &[HILL_GIANT])
            .hand(P0, &[DIREGRAF_REBIRTH])
            .creatures_died_this_turn(died)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    let s = build(2, 1);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    // {3}{B}{G} less two: {1}{B}{G}.
    let s = cast_and_settle(&s, &DIREGRAF_REBIRTH, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = build(2, 0);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DIREGRAF_REBIRTH,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Faithful Mending: gain 2, draw two, discard two.
#[test]
fn faithful_mending_loots_two() {
    let s = Scenario::new()
        .hand(P0, &[FAITHFUL_MENDING])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast_and_settle(&s, &FAITHFUL_MENDING, vec![]);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 0, "drew two, discarded two");
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Fleshtaker: sacrificing another creature gains 1 life and scries 1; its
/// ability pumps it.
#[test]
fn fleshtaker_pumps_and_rewards_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[FLESHTAKER, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let fleshtaker = s.find_on_battlefield(P0, &FLESHTAKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, fleshtaker, "Sacrifice another creature");
    // Another creature only.
    assert!(
        activate(
            &s,
            P0,
            fleshtaker,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(fleshtaker)],
                ..Payment::default()
            }
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        fleshtaker,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = settle(&s);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(
        (s.power(fleshtaker), s.toughness(fleshtaker)),
        (Some(4), Some(4))
    );
}

/// Florian: at your postcombat main phase, look at as many cards as life your
/// opponents lost, exile one and play it this turn.
#[test]
fn florian_exiles_one_of_the_top_cards_and_lets_you_play_it() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[FLORIAN_VOLDAREN_SCION])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = cast_and_settle(&build(), &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        )
    });
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    // The unlooked card stays on top.
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant");
    let id = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, id).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());

    // No life lost: nothing to look at.
    let s = advance_until(&build(), |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let s = settle(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.exile.is_empty());
}

/// Galvanic Iteration: copies the next instant or sorcery you cast this turn.
#[test]
fn galvanic_iteration_copies_the_next_spell() {
    let s = Scenario::new()
        .hand(P0, &[GALVANIC_ITERATION, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_and_settle(&s, &GALVANIC_ITERATION, vec![]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The trigger copies the Bolt when it's cast; resolve what's above.
    let mut s = s;
    for _ in 0..6 {
        if s.stack.is_empty() {
            break;
        }
        if s.pending.is_some() {
            // Choose a new target for the copy.
            s = choose_targets(&s, P0, vec![Target::Player(P0)]);
            continue;
        }
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 17, "the spell");
    assert_eq!(s.player(P0).life, 17, "the copy, with a new target");
}

/// Ghoulcaller's Harvest: half the creature cards in your graveyard, rounded
/// up, as decayed Zombies.
#[test]
fn ghoulcallers_harvest_makes_decayed_zombies() {
    let build = |gy: &[OracleId]| {
        Scenario::new()
            .graveyard(P0, gy)
            .hand(P0, &[GHOULCALLERS_HARVEST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = cast_and_settle(
        &build(&[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS, FOREST]),
        &GHOULCALLERS_HARVEST,
        vec![],
    );
    assert_eq!(
        named(&s, P0, "Zombie Token"),
        2,
        "three creature cards, rounded up"
    );
    let z = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert!(s.has_keyword(z, Keyword::Decayed));
    let s = cast_and_settle(&build(&[FOREST]), &GHOULCALLERS_HARVEST, vec![]);
    assert_eq!(named(&s, P0, "Zombie Token"), 0);
}

/// Grizzly Ghoul: enters with a +1/+1 counter for each creature that died
/// this turn.
#[test]
fn grizzly_ghoul_enters_with_counters_for_deaths() {
    let build = |died: u32| {
        Scenario::new()
            .hand(P0, &[GRIZZLY_GHOUL])
            .creatures_died_this_turn(died)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = cast_and_settle(&build(2), &GRIZZLY_GHOUL, vec![]);
    let ghoul = s.find_on_battlefield(P0, &GRIZZLY_GHOUL).unwrap();
    assert_eq!(counters(&s, ghoul), 2);
    assert_eq!((s.power(ghoul), s.toughness(ghoul)), (Some(6), Some(5)));
    let s = cast_and_settle(&build(0), &GRIZZLY_GHOUL, vec![]);
    let ghoul = s.find_on_battlefield(P0, &GRIZZLY_GHOUL).unwrap();
    assert_eq!(counters(&s, ghoul), 0);
}

/// Hallowed Respite: blink a nonlegendary creature; a counter if it came back
/// under your control, tapped otherwise.
#[test]
fn hallowed_respite_blinks_with_a_counter_or_taps_theirs() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, FLORIAN_VOLDAREN_SCION])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[HALLOWED_RESPITE])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let florian = s.find_on_battlefield(P0, &FLORIAN_VOLDAREN_SCION).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HALLOWED_RESPITE,
            vec![Target::Object(florian)],
            Payment::from_pool()
        )
        .is_err(),
        "legendary"
    );
    let a = cast_and_settle(&s, &HALLOWED_RESPITE, vec![Target::Object(bears)]);
    let new_bears = a.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters(&a, new_bears), 1);
    assert!(!a.object(new_bears).unwrap().tapped);
    let b = cast_and_settle(&s, &HALLOWED_RESPITE, vec![Target::Object(giant)]);
    let new_giant = b.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(b.object(new_giant).unwrap().tapped);
    assert_eq!(counters(&b, new_giant), 0);
}

/// Hungry for More: a hasty Vampire that's sacrificed at the next end step.
#[test]
fn hungry_for_more_makes_a_vampire_that_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[HUNGRY_FOR_MORE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_and_settle(&s, &HUNGRY_FOR_MORE, vec![]);
    let vampire = s.find_on_battlefield_named(P0, "Vampire Token").unwrap();
    assert_eq!((s.power(vampire), s.toughness(vampire)), (Some(3), Some(1)));
    assert!(s.has_keyword(vampire, Keyword::Haste));
    let s = through_end_step(&s);
    assert_eq!(named(&s, P0, "Vampire Token"), 0);
}

/// Hungry for More with Doubling Season: both Vampires are sacrificed, the
/// delayed trigger covers every token the spell made (603.7c).
#[test]
fn hungry_for_more_sacrifices_every_token_a_doubler_made() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON])
        .hand(P0, &[HUNGRY_FOR_MORE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_and_settle(&s, &HUNGRY_FOR_MORE, vec![]);
    assert_eq!(named(&s, P0, "Vampire Token"), 2);
    let s = through_end_step(&s);
    assert_eq!(named(&s, P0, "Vampire Token"), 0);
}

/// Join the Dance: two Humans.
#[test]
fn join_the_dance_makes_two_humans() {
    let s = Scenario::new()
        .hand(P0, &[JOIN_THE_DANCE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_and_settle(&s, &JOIN_THE_DANCE, vec![]);
    assert_eq!(named(&s, P0, "Human Token"), 2);
}

/// Katilda: Humans you control tap for mana of Katilda's... their own colors;
/// {4}{G}{W}, {T}: a counter on each creature you control.
#[test]
fn katilda_gives_humans_mana_and_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[KATILDA_DAWNHART_PRIME, UNRULY_MOB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let katilda = s.find_on_battlefield(P0, &KATILDA_DAWNHART_PRIME).unwrap();
    let mob = s.find_on_battlefield(P0, &UNRULY_MOB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // The white Human taps for white only.
    let mana_index = s
        .abilities_of(mob)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("the granted mana ability");
    let before = s.player(P0).mana_pool.units.len();
    let combo = |mana: ManaType| Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source: mob,
            ability: mana_index,
            mana: vec![mana],
        }],
        ..Payment::default()
    };
    let t = activate(&s, P0, mob, mana_index, vec![], combo(ManaType::White)).unwrap();
    assert_eq!(t.player(P0).mana_pool.units.len(), before + 1);
    assert!(
        t.player(P0)
            .mana_pool
            .units
            .iter()
            .any(|u| u.kind == ManaType::White)
    );
    assert!(
        activate(&s, P0, mob, mana_index, vec![], combo(ManaType::Green)).is_err(),
        "white only"
    );
    // The Bear isn't a Human.
    assert!(
        !s.abilities_of(bears)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    );
    // Katilda is green and white.
    let ki = ability_index(&s, katilda, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, katilda, ki, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, katilda), 1);
    assert_eq!(counters(&s, mob), 1);
    assert_eq!(counters(&s, bears), 1);
}

/// Liesa: your nontoken creatures return to hand at the next end step; an
/// opponent's creature that would die is exiled instead.
#[test]
fn liesa_returns_your_creatures_and_exiles_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[LIESA_FORGOTTEN_ARCHANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert!(in_exile(&s, P1, "Savannah Lions"));
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none(), "not yet");
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Old Stickfingers: when cast, reveal until X creature cards and put them in
/// your graveyard; its size is the creature cards there.
#[test]
fn old_stickfingers_mills_creatures_and_counts_them() {
    let s = Scenario::new()
        .hand(P0, &[OLD_STICKFINGERS])
        .library(
            P0,
            &[FOREST, GRIZZLY_BEARS, ISLAND, SAVANNAH_LIONS, HILL_GIANT],
        )
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &OLD_STICKFINGERS,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P0, &FOREST).is_none());
    let stick = s.find_on_battlefield(P0, &OLD_STICKFINGERS).unwrap();
    assert_eq!((s.power(stick), s.toughness(stick)), (Some(2), Some(2)));
}

/// Rem Karolus: spells' damage to you and your other permanents is prevented;
/// to opponents and theirs it's increased by 1.
#[test]
fn rem_karolus_prevents_and_boosts_spell_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[REM_KAROLUS_STALWART_SLAYER, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let rem = s
        .find_on_battlefield(P0, &REM_KAROLUS_STALWART_SLAYER)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // To the opponent: 3 + 1.
    let a = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(a.player(P1).life, 16);
    // To you and another permanent you control: prevented.
    let b = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert_eq!(b.player(P0).life, 20);
    let c = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    assert_eq!(c.object(giant).unwrap().damage, 0);
    // An opponent's 4-toughness creature dies to 3 + 1.
    let d = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(angel)]);
    assert!(d.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    // Rem himself is not "another permanent": he takes the damage.
    let e = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(rem)]);
    assert!(
        e.find_on_battlefield(P0, &REM_KAROLUS_STALWART_SLAYER)
            .is_none()
    );
}

/// Rite of Harmony: whenever a creature or enchantment you control enters
/// this turn, draw a card.
#[test]
fn rite_of_harmony_draws_for_creatures_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[RITE_OF_HARMONY, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_and_settle(&s, &RITE_OF_HARMONY, vec![]);
    let hand = s.player(P0).hand.len();
    // A noncreature spell isn't a permanent entering.
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).hand.len(), hand - 1);
    let s = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(s.player(P0).hand.len(), hand - 1 - 1 + 1);
}

/// Rite of Oblivion: sacrifice a nonland permanent as you cast it; exile
/// target nonland permanent.
#[test]
fn rite_of_oblivion_sacrifices_and_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, PLAINS])
        .hand(P0, &[RITE_OF_OBLIVION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &RITE_OF_OBLIVION,
            vec![Target::Object(plains)],
            pay.clone()
        )
        .is_err(),
        "a land"
    );
    let s = settle(&cast(
        &s,
        P0,
        &RITE_OF_OBLIVION,
        vec![Target::Object(angel)],
        pay,
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(in_exile(&s, P1, "Serra Angel"));
}

/// Rootcoil Creeper: any-color mana, graveyard-only double mana, and exiling
/// itself to return a flashback card from exile.
#[test]
fn rootcoil_creeper_makes_mana_and_returns_a_flashback_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTCOIL_CREEPER])
        .exile(P0, &[HOMESTEAD_COURAGE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let creeper = s.find_on_battlefield(P0, &ROOTCOIL_CREEPER).unwrap();
    let pool = |s: &GameState| s.player(P0).mana_pool.units.len();
    let base = pool(&s);
    let t = activate_for_mana(&s, P0, creeper, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(pool(&t), base + 1);
    let t = activate_for_mana(&s, P0, creeper, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(pool(&t), base + 2, "two mana");
    let i = ability_index(&s, creeper, "Return target card with flashback");
    let card = exiled(&s, &HOMESTEAD_COURAGE);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            creeper,
            i,
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &HOMESTEAD_COURAGE).is_some());
    assert!(s.find_on_battlefield(P0, &ROOTCOIL_CREEPER).is_none());
}

/// Sacred Fire: 2 damage to any target and you gain 2 life.
#[test]
fn sacred_fire_damages_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SACRED_FIRE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let a = cast_and_settle(&s, &SACRED_FIRE, vec![Target::Player(P1)]);
    assert_eq!((a.player(P1).life, a.player(P0).life), (18, 22));
    let b = cast_and_settle(&s, &SACRED_FIRE, vec![Target::Object(giant)]);
    assert_eq!(b.object(giant).unwrap().damage, 2);
    assert_eq!(b.player(P0).life, 22);
}

/// Sigarda, Champion of Light: Humans get +1/+1; coven on attack finds a
/// Human.
#[test]
fn sigarda_pumps_humans_and_finds_one_with_coven() {
    let build = |board: &[OracleId]| {
        let mut cards = vec![SIGARDA_CHAMPION_OF_LIGHT, UNRULY_MOB];
        cards.extend_from_slice(board);
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &cards)
            .library(
                P0,
                &[
                    FOREST,
                    GRIZZLY_BEARS,
                    GAVONY_TRAPPER,
                    ISLAND,
                    MOUNTAIN,
                    SWAMP,
                ],
            )
            .build()
    };
    // Powers 4, 2 (Mob +1/+1) and 1.
    let s = build(&[LLANOWAR_ELVES]);
    let sigarda = s
        .find_on_battlefield(P0, &SIGARDA_CHAMPION_OF_LIGHT)
        .unwrap();
    let mob = s.find_on_battlefield(P0, &UNRULY_MOB).unwrap();
    assert_eq!((s.power(mob), s.toughness(mob)), (Some(2), Some(2)));
    let s = attack(&s, P0, &[sigarda], P1);
    let s = settle(&s);
    let trapper = find_in_library(&s, P0, &GAVONY_TRAPPER).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Human only"
    );
    let s = choose(&s, P0, vec![trapper]);
    assert!(s.find_in_hand(P0, &GAVONY_TRAPPER).is_some());

    // Powers 4 and 2 only: no coven.
    let s = build(&[]);
    let sigarda = s
        .find_on_battlefield(P0, &SIGARDA_CHAMPION_OF_LIGHT)
        .unwrap();
    let s = settle(&attack(&s, P0, &[sigarda], P1));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &GAVONY_TRAPPER).is_none());
}

/// Siphon Insight: exile one of the top two cards of an opponent's library
/// face down; you may play it, with mana of any color.
#[test]
fn siphon_insight_steals_a_card_you_can_cast_with_any_mana() {
    let s = Scenario::new()
        .hand(P0, &[SIPHON_INSIGHT])
        .library(P1, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_and_settle(&s, &SIPHON_INSIGHT, vec![Target::Player(P1)]);
    let bears = find_in_library(&s, P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    let id = exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(s.player(P1).library.len(), 2);
    // {1}{G} paid with the remaining red mana.
    let s = settle(&cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Slogurk: grows from lands entering your graveyard, bounces itself for three
/// counters and returns lands when it leaves.
#[test]
fn slogurk_grows_bounces_and_recovers_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[SLOGURK_THE_OVERSLIME, PLAINS])
        .graveyard(P0, &[FOREST, ISLAND, MOUNTAIN])
        .hand(P0, &[DIRE_STRAIN_RAMPAGE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let slogurk = s.find_on_battlefield(P0, &SLOGURK_THE_OVERSLIME).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    // Destroying your own land puts it in your graveyard.
    let t = cast_and_settle(&s, &DIRE_STRAIN_RAMPAGE, vec![Target::Object(plains)]);
    let t = if t.pending.is_some() {
        option(&t, P0, 0)
    } else {
        t
    };
    let t = settle(&t);
    assert_eq!(counters(&t, slogurk), 1);
    // Three counters: return to hand, then three lands come back.
    let s = Scenario::new()
        .battlefield(P0, &[SLOGURK_THE_OVERSLIME])
        .graveyard(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
        .counters(P0, &SLOGURK_THE_OVERSLIME, CounterKind::PlusOnePlusOne, 3)
        .build();
    let slogurk = s.find_on_battlefield(P0, &SLOGURK_THE_OVERSLIME).unwrap();
    let i = ability_index(&s, slogurk, "Return it to its owner's hand");
    let s = activate(&s, P0, slogurk, i, vec![], Payment::default()).unwrap();
    let s = settle(&s);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let mountain = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let s = answer_targets(
        &s,
        vec![
            Target::Object(forest),
            Target::Object(island),
            Target::Object(mountain),
        ],
    );
    assert!(s.find_in_hand(P0, &SLOGURK_THE_OVERSLIME).is_some());
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

/// Storm Skreelix: instants and sorceries you cast cost {1} less and pump it.
#[test]
fn storm_skreelix_discounts_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_SKREELIX])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let skreelix = s.find_on_battlefield(P0, &STORM_SKREELIX).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // {1}{B} for {B}.
    let s = cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(
        s.power(skreelix),
        Some(2),
        "the trigger is still on the stack"
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(skreelix), Some(4));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Vampire Socialite: counters on other Vampires if an opponent lost life
/// this turn, now and as they enter.
#[test]
fn vampire_socialite_pumps_vampires_after_life_loss() {
    let build = |bolt: bool| {
        let mut hand = vec![VAMPIRE_SOCIALITE, VAMPIRE_INTERLOPER];
        if bolt {
            hand.push(LIGHTNING_BOLT);
        }
        Scenario::new()
            .battlefield(P0, &[VAMPIRE_INTERLOPER])
            .hand(P0, &hand)
            .mana(P0, ManaType::Black, 3)
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let s = build(true);
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let old = s.find_on_battlefield(P0, &VAMPIRE_INTERLOPER).unwrap();
    let s = cast_and_settle(&s, &VAMPIRE_SOCIALITE, vec![]);
    assert_eq!(counters(&s, old), 1);
    // A Vampire cast afterwards enters with a counter.
    let s = cast_and_settle(&s, &VAMPIRE_INTERLOPER, vec![]);
    let new = s
        .find_all_on_battlefield(P0, &VAMPIRE_INTERLOPER)
        .into_iter()
        .find(|id| *id != old)
        .unwrap();
    assert_eq!(counters(&s, new), 1);

    // No life lost: nothing.
    let s = build(false);
    let old = s.find_on_battlefield(P0, &VAMPIRE_INTERLOPER).unwrap();
    let s = cast_and_settle(&s, &VAMPIRE_SOCIALITE, vec![]);
    assert_eq!(counters(&s, old), 0);
    let s = cast_and_settle(&s, &VAMPIRE_INTERLOPER, vec![]);
    let new = s
        .find_all_on_battlefield(P0, &VAMPIRE_INTERLOPER)
        .into_iter()
        .find(|id| *id != old)
        .unwrap();
    assert_eq!(counters(&s, new), 0);
}

/// Wake to Slaughter: an opponent picks which target goes to your hand; the
/// other returns with haste and is exiled at the next end step.
#[test]
fn wake_to_slaughter_splits_two_creatures() {
    let build = || {
        Scenario::new()
            .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[WAKE_TO_SLAUGHTER])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = cast_and_settle(
        &s,
        &WAKE_TO_SLAUGHTER,
        vec![Target::Object(bears), Target::Object(giant)],
    );
    // The opponent chooses the Giant for your hand.
    let s = choose(&s, P1, vec![giant]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    let bears_now = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears_now, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(in_exile(&s, P0, "Grizzly Bears"));

    // One target: it goes to your hand.
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &WAKE_TO_SLAUGHTER, vec![Target::Object(bears)]);
    let s = if s.pending.is_some() {
        settle(&choose(&s, P1, vec![bears]))
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Winterthorn Blessing: a counter on your creature; tap theirs and it
/// doesn't untap next untap step.
#[test]
fn winterthorn_blessing_taps_and_holds_their_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[WINTERTHORN_BLESSING])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WINTERTHORN_BLESSING,
            vec![Target::Object(lions), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "targets in the wrong order"
    );
    let s = cast_and_settle(
        &s,
        &WINTERTHORN_BLESSING,
        vec![Target::Object(bears), Target::Object(lions)],
    );
    assert_eq!(counters(&s, bears), 1);
    assert!(s.object(lions).unwrap().tapped);
    // Their untap step comes and goes: still tapped.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(lions).unwrap().tapped);
}

// ----- Dennick, Pious Apprentice // Dennick, Pious Apparition ----------------------------

/// Dennick, Pious Apprentice: lifelink, and cards in graveyards can't be targeted.
#[test]
fn dennick_pious_apprentice_shields_graveyards_from_targeting() {
    let build = |with_dennick: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[ARDENT_ELEMENTALIST])
            .graveyard(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3);
        if with_dennick {
            sc = sc.battlefield(P1, &[DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION]);
        }
        sc.build()
    };
    let s = build(false);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARDENT_ELEMENTALIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_some(), "a target to choose");
    let s = build(true);
    let dennick = s
        .find_on_battlefield(P1, &DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION)
        .unwrap();
    assert!(s.has_keyword(dennick, Keyword::Lifelink));
    assert_eq!((s.power(dennick), s.toughness(dennick)), (Some(2), Some(3)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARDENT_ELEMENTALIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no legal target");
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
}

/// Dennick, Pious Apparition (disturb {2}{W}{U}): a legendary 3/2 flyer; investigates once each
/// turn when creature cards are put into graveyards; exiled when it dies.
#[test]
fn dennick_pious_apparition_investigates_once_each_turn() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let dennick = s
        .find_on_battlefield(P0, &DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION)
        .unwrap();
    assert_eq!((s.power(dennick), s.toughness(dennick)), (Some(3), Some(2)));
    assert!(s.has_keyword(dennick, Keyword::Flying));
    let kill = |s: &GameState, name: &OracleId| {
        let target = s.find_on_battlefield(P1, name).unwrap();
        let mut s = cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    let clues = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Clue Token")
            .count()
    };
    let s = kill(&s, &BEAR_CUB);
    assert_eq!(clues(&s), 1);
    let s = kill(&s, &GRIZZLY_BEARS);
    assert_eq!(clues(&s), 1, "only once each turn");
}

/// Dennick, Pious Apparition: cast with disturb, then exiled rather than put into a graveyard.
#[test]
fn dennick_pious_apparition_is_exiled_when_it_dies() {
    let s = disturb(
        &DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION,
        &[(ManaType::White, 2), (ManaType::Blue, 2)],
        &[],
    );
    let id = s
        .find_on_battlefield(P0, &DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION)
        .unwrap();
    assert_eq!(face_name(&s, id), "Dennick, Pious Apparition");
    let s = wipe(&s);
    assert_exiled(&s, &DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION);
}

// ----- Devoted Grafkeeper // Departed Soulkeeper -----------------------------------------

/// Devoted Grafkeeper: mills two when it enters; taps a creature you don't control whenever you
/// cast a spell from your graveyard.
#[test]
fn devoted_grafkeeper_taps_a_creature_when_you_cast_from_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER])
        .graveyard(P0, &[ABANDON_THE_POST])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 4)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 3, "milled two");
    let post = s.find_in_graveyard(P0, &ABANDON_THE_POST).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, post, vec![Target::Object(cub)], flashback).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert!(s.object(cub).unwrap().tapped);
}

/// Departed Soulkeeper (disturb {1}{W}{U}): a 3/1 flyer that can block only creatures with flying.
#[test]
fn departed_soulkeeper_blocks_only_flyers() {
    let s = disturb(
        &DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER,
        &[
            (ManaType::White, 1),
            (ManaType::Blue, 1),
            (ManaType::Colorless, 1),
        ],
        &[],
    );
    let id = s
        .find_on_battlefield(P0, &DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER)
        .unwrap();
    assert_eq!(face_name(&s, id), "Departed Soulkeeper");
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(1)));
    let s = wipe(&s);
    assert_exiled(&s, &DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER);
    // Blocking: only a creature with flying.
    let s = Scenario::new()
        .battlefield_transformed(P1, &[DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let soulkeeper = s
        .find_on_battlefield(P1, &DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, angel], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let can_block = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: soulkeeper,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!can_block(bears));
    assert!(can_block(angel));
}

// ----- Disturb cards ---------------------------------------------------------------------

/// `card` in P0's graveyard (with `extra` beside it and a Burn Down the House in hand), cast
/// with disturb paying `mana`, and the creature spell resolved.
fn disturb(card: &OracleId, mana: &[(ManaType, u32)], extra: &[OracleId]) -> GameState {
    let mut graveyard = vec![card.clone()];
    graveyard.extend_from_slice(extra);
    let mut sc = Scenario::new()
        .graveyard(P0, &graveyard)
        .hand(P0, &[BURN_DOWN_THE_HOUSE])
        .unknown_library(P0, 6);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    let id = s.find_in_graveyard(P0, card).unwrap();
    let disturb = Payment {
        alternative: Some(AlternativeCost::Disturb),
        ..Payment::from_pool()
    };
    resolve_top(&cast_from(&s, P0, id, vec![], disturb).unwrap())
}

/// Resolves what's on the stack, then Burn Down the House (5 damage to each creature).
fn wipe(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(ManaType::Red, 2);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 3);
    let mut s = cast_mode(
        &s,
        P0,
        &BURN_DOWN_THE_HOUSE,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The back face was exiled, not put into the graveyard.
fn assert_exiled(s: &GameState, card: &OracleId) {
    assert!(
        s.find_in_graveyard(P0, card).is_none(),
        "not in the graveyard"
    );
    exiled(s, card);
}

/// Teferi, Who Slows the Sunset: +1 untaps the chosen permanents you
/// control, taps the others, you gain 2; −7's emblem draws you a card in
/// each opponent's draw step (rule 504.1).
#[test]
fn teferi_who_slows_the_sunset_taps_untaps_and_its_emblem_draws() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P0, &[TEFERI_WHO_SLOWS_THE_SUNSET])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &TEFERI_WHO_SLOWS_THE_SUNSET, CounterKind::Loyalty, 10)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let teferi = s
        .find_on_battlefield(P0, &TEFERI_WHO_SLOWS_THE_SUNSET)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let plus = ability_index(&s, teferi, "+1");
    let up = resolve_top(
        &activate(
            &s,
            P0,
            teferi,
            plus,
            vec![
                Target::Unchosen,
                Target::Object(giant),
                Target::Object(forest),
            ],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!up.object(forest).unwrap().tapped);
    assert!(up.object(giant).unwrap().tapped);
    assert_eq!(up.player(P0).life, 22);
    let minus7 = ability_index(&s, teferi, "emblem");
    let s = resolve_top(&activate(&s, P0, teferi, minus7, vec![], Payment::default()).unwrap());
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |n| n.turn.number == 2 && n.turn.step == Step::Draw);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Ludevic, Necrogenius: the creature cards exiled by its cost are exiled
/// with it (607.2a); as it transforms, Olag becomes a copy of the one its
/// controller chooses, with the exceptions, and gets a counter for each.
#[test]
fn ludevic_transforms_into_a_copy_of_a_creature_card_it_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[LUDEVIC_NECROGENIUS_OLAG_LUDEVICS_HUBRIS])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ludevic = s
        .find_on_battlefield(P0, &LUDEVIC_NECROGENIUS_OLAG_LUDEVICS_HUBRIS)
        .unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let exile = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    assert!(
        activate_x(&s, P0, ludevic, 1, vec![], exile(&[angel]), 2).is_err(),
        "exactly X cards"
    );
    assert!(
        activate_x(&s, P0, ludevic, 1, vec![], exile(&[]), 0).is_err(),
        "X can't be 0"
    );
    let s =
        resolve_top(&activate_x(&s, P0, ludevic, 1, vec![], exile(&[angel, bears]), 2).unwrap());
    assert!(s.pending.is_some(), "{:?}", s.pending);
    let angel = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Exile && o.card.name == "Serra Angel")
        .unwrap()
        .id;
    let s = choose(&s, P0, vec![angel]);
    let olag = ludevic;
    assert!(s.object(olag).is_some(), "the same object, transformed");
    let ch = s.characteristics(olag).unwrap();
    assert_eq!(ch.name, "Olag, Ludevic's Hubris");
    assert!(ch.is_legendary());
    assert!(ch.has_subtype("Angel") && ch.has_subtype("Zombie"));
    for c in [Color::White, Color::Blue, Color::Black] {
        assert!(ch.colors.contains(&c), "{c:?}");
    }
    assert!(s.has_keyword(olag, Keyword::Flying));
    assert_eq!((s.power(olag), s.toughness(olag)), (Some(6), Some(6)));
}

/// Slogurk: a land token isn't a card (rule 108.2b).
#[test]
fn slogurk_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SLOGURK_THE_OVERSLIME])
        .permanent(P0, token)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Dennick, Pious Apparition: a token isn't a card (rule 108.2b).
#[test]
fn dennick_pious_apparition_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION])
        .permanent(P0, token)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
}
