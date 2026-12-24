//! Modern Horizons 3 (MH3) black cards.

use crate::common::*;
use mtg_engine::cards::{ids::*, token_ids};
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn life(s: &GameState) -> (i32, i32) {
    (s.player(P0).life, s.player(P1).life)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Passes to `step` of the turn `turn`, resolving what's on the stack and
/// stopping at a decision or trigger there.
fn to(s: &GameState, turn: u32, step: Step) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn
            && s.turn.step == step
            && (s.pending.is_some() || s.priority.is_some())
    })
}

fn swamps(n: usize) -> Vec<OracleId> {
    vec![SWAMP; n]
}

/// Accursed Marauder: each player sacrifices a nontoken creature of their
/// choice; the Marauder itself may be it, and must if it's alone.
#[test]
fn accursed_marauder_edicts_each_player() {
    let base = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
            .hand(P0, &[ACCURSED_MARAUDER])
            .mana(P0, ManaType::Black, 2)
            .build();
        resolve_top(&play(&s, P0, &ACCURSED_MARAUDER, vec![]))
    };
    let s = base(&[GRIZZLY_BEARS]);
    let marauder = bf(&s, P0, &ACCURSED_MARAUDER);
    let s = choose(&s, P0, vec![marauder]);
    assert!(
        s.find_on_battlefield(P0, &ACCURSED_MARAUDER).is_some(),
        "all are sacrificed at once"
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_on_battlefield(P0, &ACCURSED_MARAUDER).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());

    let s = base(&[]);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = choose(&s, P1, vec![lions]);
    assert!(s.find_in_graveyard(P0, &ACCURSED_MARAUDER).is_some());
}

/// A creature token isn't a nontoken creature.
#[test]
fn accursed_marauder_spares_tokens() {
    let s = Scenario::new()
        .hand(P0, &[DRAGON_FODDER, ACCURSED_MARAUDER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play(&s, P0, &DRAGON_FODDER, vec![]);
    let s = resolve_top(&play(&s, P0, &ACCURSED_MARAUDER, vec![]));
    assert!(s.pending.is_none(), "only the Marauder can be sacrificed");
    assert!(s.find_in_graveyard(P0, &ACCURSED_MARAUDER).is_some());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}

/// Arcbound Condor enters with three counters; another artifact of yours
/// entering shrinks an opponent's creature; as it dies, the counters move.
#[test]
fn arcbound_condor_shrinks_and_moves_its_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ARCBOUND_CONDOR, ORNITHOPTER, MURDER])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = play(&s, P0, &ARCBOUND_CONDOR, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none(), "not for itself");
    let condor = bf(&s, P0, &ARCBOUND_CONDOR);
    assert_eq!(pt(&s, condor), (3, 3));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (1, 1));
    let s = play(&s, P0, &MURDER, vec![Target::Object(condor)]);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(thopter)]));
    let s = option(&s, P0, 1);
    assert_eq!(plus(&s, thopter), 3);
}

/// Breathe Your Last: 1 life for each color of what was destroyed, none for
/// a colorless one.
#[test]
fn breathe_your_last_gains_a_life_per_color() {
    for (card, life) in [(HILL_GIANT, 21), (ORNITHOPTER, 20), (JACE_BELEREN, 21)] {
        let s = Scenario::new()
            .battlefield(P1, std::slice::from_ref(&card))
            .hand(P0, &[BREATHE_YOUR_LAST])
            .mana(P0, ManaType::Black, 3)
            .build();
        let id = bf(&s, P1, &card);
        let s = play(&s, P0, &BREATHE_YOUR_LAST, vec![Target::Object(id)]);
        assert!(s.find_in_graveyard(P1, &card).is_some());
        assert_eq!(s.player(P0).life, life);
    }
}

/// Consuming Corruption counts your Swamps, not the opponent's.
#[test]
fn consuming_corruption_counts_your_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &swamps(3))
        .battlefield(P1, &[SERRA_ANGEL, SWAMP])
        .hand(P0, &[CONSUMING_CORRUPTION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &CONSUMING_CORRUPTION, vec![Target::Object(angel)]);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(life(&s), (23, 20));
}

/// Crabomination emerges from an artifact only, and lets you cast one spell
/// among the three cards exiled.
#[test]
fn crabomination_emerges_and_steals_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_STONE, HILL_GIANT])
        .hand(P0, &[CRABOMINATION])
        .library(P1, &[SHOCK, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let emerging = |id| Payment {
        alternative: Some(AlternativeCost::Emerge),
        additional: vec![AdditionalCost::Emerge(id)],
        ..Payment::from_pool()
    };
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(try_cast(&s, P0, &CRABOMINATION, vec![], emerging(giant)).is_err());
    // {5}{B}{B} less Mind Stone's 2.
    let stone = bf(&s, P0, &MIND_STONE);
    let s = resolve_top(&cast(&s, P0, &CRABOMINATION, vec![], emerging(stone)));
    assert!(s.find_in_graveyard(P0, &MIND_STONE).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
    let left = &s.player(P1).library;
    assert_eq!(left.len(), 1, "only the top card");
    assert_eq!(Some(left[0]), find_in_library(&s, P1, &FOREST));
    // The Swamp isn't a spell; one spell only.
    let swamp = exiled(&s, &SWAMP);
    assert!(cast_from(&s, P0, swamp, vec![], free()).is_err());
    let shock = exiled(&s, &SHOCK);
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    assert!(s.pending.is_none());
    let s = resolve_stack(&s);
    assert_eq!(life(&s), (20, 18));
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], free()).is_err());
}

/// With an empty hand and graveyard, Crabomination takes the library's card.
#[test]
fn crabomination_with_nothing_else_to_exile() {
    let s = Scenario::new()
        .hand(P0, &[CRABOMINATION])
        .library(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = play(&s, P0, &CRABOMINATION, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// The Creation of Avacyn, its first chapter resolved for `card`.
fn creation_of_avacyn(card: OracleId) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[THE_CREATION_OF_AVACYN])
        .library(P0, std::slice::from_ref(&card))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &THE_CREATION_OF_AVACYN, vec![]));
    let found = find_in_library(&s, P0, &card).unwrap();
    let s = choose(&s, P0, vec![found]);
    let there = exiled_owned_by(&s, P0);
    assert_eq!(there.len(), 1);
    assert!(s.object(there[0]).unwrap().face_down);
    assert_eq!(s.player(P0).library.len(), 5);
    s
}

/// Chapter II turns the creature card up for its mana value; chapter III
/// puts it onto the battlefield or, declined, into its owner's hand.
#[test]
fn the_creation_of_avacyn_makes_a_creature() {
    let s = creation_of_avacyn(SERRA_ANGEL);
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    assert_eq!(life(&s), (15, 20));
    let angel = exiled_owned_by(&s, P0)[0];
    assert!(!s.object(angel).unwrap().face_down);
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 5 && !s.stack.is_empty()
    }));
    let kept = option(&s, P0, 1);
    assert!(kept.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(kept.find_in_hand(P0, &SERRA_ANGEL).is_none());
    assert!(
        kept.find_in_graveyard(P0, &THE_CREATION_OF_AVACYN)
            .is_some()
    );
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(declined.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// A noncreature card costs no life and goes to hand.
#[test]
fn the_creation_of_avacyn_with_another_card() {
    let s = creation_of_avacyn(MIND_STONE);
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    assert_eq!(life(&s), (20, 20));
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 5 && !s.stack.is_empty()
    }));
    assert!(s.pending.is_none(), "nothing to choose");
    assert!(s.find_in_hand(P0, &MIND_STONE).is_some());
}

/// Dreadmobile: sacrificing another artifact or creature grows it, and it's
/// a creature once crewed.
#[test]
fn dreadmobile_eats_and_is_crewed() {
    let s = Scenario::new()
        .battlefield(P0, &[DREADMOBILE, ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let car = bf(&s, P0, &DREADMOBILE);
    let i = ability_index(&s, car, "Sacrifice another");
    assert!(activate(&s, P0, car, i, vec![], sacrificing(car)).is_err());
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&activate(&s, P0, car, i, vec![], sacrificing(thopter)).unwrap());
    assert_eq!(plus(&s, car), 1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let crew = ability_index(&s, car, "Crew 1");
    let s = resolve_top(&activate(&s, P0, car, crew, vec![], tapping(&[bears])).unwrap());
    assert_eq!(pt(&s, car), (4, 4));
    assert!(s.has_keyword(car, Keyword::Menace));
}

/// Dreamdrinker Vampire gains menace as it adapts, and doesn't adapt twice.
#[test]
fn dreamdrinker_vampire_adapts_into_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAMDRINKER_VAMPIRE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let vampire = bf(&s, P0, &DREAMDRINKER_VAMPIRE);
    let adapt = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &DREAMDRINKER_VAMPIRE, "Adapt", vec![]).unwrap())
    };
    let s = adapt(&s);
    assert_eq!(plus(&s, vampire), 1);
    assert!(!s.has_keyword(vampire, Keyword::Menace));
    let s = resolve_top(&s);
    assert!(s.has_keyword(vampire, Keyword::Menace));
    let s = adapt(&s);
    assert_eq!(plus(&s, vampire), 1);
    assert!(s.stack.is_empty());
}

/// Drossclaw brings its Germ; the equipped creature attacking drains 1.
#[test]
fn drossclaw_germ_attacks() {
    let s = Scenario::new()
        .hand(P0, &[DROSSCLAW])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&play(&s, P0, &DROSSCLAW, vec![]));
    let germ = bf(&s, P0, &token_ids::GERM);
    assert_eq!(pt(&s, germ), (1, 1));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &DROSSCLAW, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&attack(&s, P0, &[bears, giant], P1));
    assert_eq!(life(&s), (20, 19));
    assert!(s.stack.is_empty());
}

/// Emperor of Bones exiles a card from either graveyard, then a counter on
/// it reanimates a creature card it exiled, with haste and a finality
/// counter, until the next end step.
#[test]
fn emperor_of_bones_borrows_the_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[EMPEROR_OF_BONES, SWAMP, SWAMP])
        .graveyard(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let emperor = bf(&s, P0, &EMPEROR_OF_BONES);
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let lands = s.find_all_on_battlefield(P0, &SWAMP);
    let i = ability_index(&s, emperor, "Adapt");
    let s = resolve_top(&activate(&s, P0, emperor, i, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!(plus(&s, emperor), 2);
    let s = settle(&s);
    assert!(s.pending.is_none(), "one creature card: nothing to choose");
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Haste));
    assert_eq!(
        s.object(angel).unwrap().counter(&CounterKind::finality()),
        1
    );
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1, "exiled by finality");
}

/// With two creature cards exiled, the Emperor's controller picks one; a
/// noncreature card can't be.
#[test]
fn emperor_of_bones_chooses_among_its_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[EMPEROR_OF_BONES])
        .hand(P0, &[GIANT_GROWTH])
        .graveyard(P1, &[SERRA_ANGEL, HILL_GIANT, SHOCK])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let mut s = s;
    for (turn, card) in [(1, SERRA_ANGEL), (3, HILL_GIANT), (5, SHOCK)] {
        s = advance_until(&s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        let card = s.find_in_graveyard(P1, &card).unwrap();
        s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    }
    // "One or more +1/+1 counters", from anything.
    let s = Scenario::new()
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-counter"), "Test Counter", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .add_to(&s);
    let emperor = bf(&s, P0, &EMPEROR_OF_BONES);
    let counter = s.find_in_hand_named(P0, "Test Counter").unwrap();
    let s = settle(
        &cast_from(
            &s,
            P0,
            counter,
            vec![Target::Object(emperor)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.pending.is_some());
    let giant = exiled(&s, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// Etched Slith connects with `extra` on P0's side, P1 having a loyal Jace
/// and three energy: its reflexive trigger asks for a target.
fn etched_slith_connects(extra: &[OracleId]) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[ETCHED_SLITH])
        .battlefield(P0, extra)
        .battlefield(P1, &[JACE_BELEREN])
        .unknown_library(P1, 3)
        .build();
    s.players[1].set_energy(3);
    let slith = bf(&s, P0, &ETCHED_SLITH);
    resolve_top(&hit_unblocked(&s, slith))
}

/// Etched Slith takes a counter, then may remove one from another permanent
/// or an opponent.
#[test]
fn etched_slith_removes_a_counter() {
    let s = etched_slith_connects(&[]);
    let slith = bf(&s, P0, &ETCHED_SLITH);
    let jace = bf(&s, P1, &JACE_BELEREN);
    assert_eq!(plus(&s, slith), 1);
    let try_targets = |t| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![t],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_targets(Target::Object(slith)).is_err(), "another");
    assert!(try_targets(Target::Player(P0)).is_err(), "an opponent");
    let s1 = resolve_top(&choose_targets(&s, P0, vec![Target::Object(jace)]));
    assert_eq!(
        option(&s1, P0, 1)
            .object(jace)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        2
    );
    assert_eq!(
        option(&s1, P0, 0)
            .object(jace)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        3
    );
    let s2 = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(option(&s2, P0, 1).player(P1).energy(), 2);
}

/// Doubling Season: two counters, so the reflexive ability triggers twice
/// (the card's ruling).
#[test]
fn etched_slith_triggers_for_each_counter() {
    let s = etched_slith_connects(&[DOUBLING_SEASON]);
    let slith = bf(&s, P0, &ETCHED_SLITH);
    assert_eq!(plus(&s, slith), 2);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
    let s = option(&resolve_top(&s), P0, 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P1).energy(), 1);
}

/// Etherium Pteramander's adapt costs {1} less for each other artifact, and
/// it blocks only creatures with flying.
#[test]
fn etherium_pteramander_adapts_for_less() {
    let with = |mana| {
        Scenario::new()
            .battlefield(P0, &[ETHERIUM_PTERAMANDER, ORNITHOPTER, MIND_STONE])
            .mana(P0, ManaType::Black, mana)
            .build()
    };
    assert!(use_ability(&with(4), P0, &ETHERIUM_PTERAMANDER, "Adapt", vec![]).is_err());
    let s =
        resolve_top(&use_ability(&with(5), P0, &ETHERIUM_PTERAMANDER, "Adapt", vec![]).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &ETHERIUM_PTERAMANDER)), (5, 5));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, AIR_ELEMENTAL])
        .battlefield(P1, &[ETHERIUM_PTERAMANDER])
        .build();
    let (bears, air) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &AIR_ELEMENTAL));
    let s = to_declare_blockers(&attack(&s, P0, &[bears, air], P1));
    let drake = bf(&s, P1, &ETHERIUM_PTERAMANDER);
    assert!(try_declare_blocks(&s, P1, &[(drake, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(drake, air)]).is_ok());
}

/// Eviscerator's Insight needs its sacrifice both from hand and with
/// flashback, and is then exiled.
#[test]
fn eviscerators_insight_sacrifices_each_time() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .hand(P0, &[EVISCERATORS_INSIGHT])
        .library(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 7)
        .build();
    assert!(try_cast(&s, P0, &EVISCERATORS_INSIGHT, vec![], Payment::from_pool()).is_err());
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EVISCERATORS_INSIGHT,
        vec![],
        sacrificing(thopter),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    let again = s.find_in_graveyard(P0, &EVISCERATORS_INSIGHT).unwrap();
    let flashback = |additional| Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional,
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, again, vec![], flashback(vec![])).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let paid = flashback(vec![AdditionalCost::Sacrifice(bears)]);
    let s = resolve_top(&cast_from(&s, P0, again, vec![], paid).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Fetid Gargantua: two cards for 2 life, or neither.
#[test]
fn fetid_gargantua_may_draw_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FETID_GARGANTUA])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &FETID_GARGANTUA, "Adapt", vec![]).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &FETID_GARGANTUA)), (6, 6));
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert_eq!((yes.player(P0).hand.len(), yes.player(P0).life), (2, 18));
    let no = option(&s, P0, 0);
    assert_eq!((no.player(P0).hand.len(), no.player(P0).life), (0, 20));
}

/// Flare of Malice for a nontoken black creature; the opponent sacrifices
/// among their greatest mana values.
#[test]
fn flare_of_malice_takes_the_greatest() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_KNIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS, GARRUK_WILDSPEAKER])
        .hand(P0, &[FLARE_OF_MALICE])
        .build();
    let with = |id| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_cast(&s, P0, &FLARE_OF_MALICE, vec![], with(bears)).is_err());
    let knight = bf(&s, P0, &BLACK_KNIGHT);
    let s = resolve_top(&cast(&s, P0, &FLARE_OF_MALICE, vec![], with(knight)));
    let options = [
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P1, &SAVANNAH_LIONS),
        bf(&s, P1, &GARRUK_WILDSPEAKER),
    ];
    // Both have mana value 4: a tie the opponent breaks.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![options[1]]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P1, vec![options[2]]);
    assert!(s.find_in_graveyard(P1, &GARRUK_WILDSPEAKER).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Gravedig: either mode, or both entwined.
#[test]
fn gravedig_modes_and_entwine() {
    let with = |mana| {
        Scenario::new()
            .hand(P0, &[GRAVEDIG])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, mana)
            .build()
    };
    let s = with(2);
    let bears = Target::Object(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let p1 = Target::Player(P1);
    let zombie = resolve_top(&cast_mode(
        &s,
        P0,
        &GRAVEDIG,
        vec![p1],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(
        zombie
            .find_on_battlefield(P1, &token_ids::ZOMBIE_2_2_BLACK)
            .is_some()
    );
    let back = resolve_top(&cast_mode(
        &s,
        P0,
        &GRAVEDIG,
        vec![bears],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(back.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let entwined = |s: &GameState, targets| {
        apply(
            s,
            GameAction::cast(P0, s.find_in_hand(P0, &GRAVEDIG).unwrap())
                .modes(vec![0, 1])
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(entwined(&s, vec![p1, bears]).is_err(), "{{2}} more");
    let s = with(4);
    let bears = Target::Object(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let s = resolve_top(&entwined(&s, vec![p1, bears]).unwrap());
    assert!(
        s.find_on_battlefield(P1, &token_ids::ZOMBIE_2_2_BLACK)
            .is_some()
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Grim Servant finds a card up to your devotion to black (itself 1, Black
/// Knight 2), for 3 life.
#[test]
fn grim_servant_searches_by_devotion() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_KNIGHT])
        .hand(P0, &[GRIM_SERVANT])
        .library(P0, &[HILL_GIANT, MURDER, SHOCK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &GRIM_SERVANT, vec![]));
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let murder = find_in_library(&s, P0, &MURDER).unwrap();
    let s = choose(&s, P0, vec![murder]);
    assert!(s.find_in_hand(P0, &MURDER).is_some());
    assert_eq!(life(&s), (17, 20));
}

/// Marionette Apprentice: your other creatures and artifacts, tokens too,
/// going to the graveyard cost each opponent 1 life.
#[test]
fn marionette_apprentice_watches_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_STONE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MARIONETTE_APPRENTICE, SHOCK, SHOCK, SHOCK])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &MARIONETTE_APPRENTICE, vec![]));
    let one = option(&s, P0, 0);
    let two = option(&s, P0, 1);
    // One option is the counter, the other the Servo.
    let s = if one.find_on_battlefield(P0, &token_ids::SERVO).is_some() {
        assert_eq!(plus(&two, bf(&two, P0, &MARIONETTE_APPRENTICE)), 1);
        one
    } else {
        assert_eq!(plus(&one, bf(&one, P0, &MARIONETTE_APPRENTICE)), 1);
        two
    };
    let servo = bf(&s, P0, &token_ids::SERVO);
    let red = |s: &GameState, target| {
        let shock = s.find_in_hand(P0, &SHOCK).unwrap();
        resolve_stack(&cast_from(s, P0, shock, vec![target], Payment::from_pool()).unwrap())
    };
    let s = red(&s, Target::Object(servo));
    assert_eq!(life(&s), (20, 19));
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = red(&s, bears);
    assert_eq!(life(&s), (20, 19), "not the opponent's");
    let apprentice = Target::Object(bf(&s, P0, &MARIONETTE_APPRENTICE));
    let s = red(&s, apprentice);
    assert_eq!(life(&s), (20, 19), "not itself");
}

/// Mindless Conscription amasses as it enters and on the third card drawn.
#[test]
fn mindless_conscription_amasses_twice() {
    let s = Scenario::new()
        .hand(P0, &[MINDLESS_CONSCRIPTION, DIVINATION, DIVINATION])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let black_first = Payment::from_pool();
    let s = resolve_top(&play(&s, P0, &MINDLESS_CONSCRIPTION, vec![]));
    let army = bf(&s, P0, &token_ids::ZOMBIE_ARMY);
    assert_eq!(pt(&s, army), (3, 3));
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], black_first));
    assert!(s.stack.is_empty(), "two cards drawn");
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, army), (6, 6));
}

/// Necrodominance: no draw step; at your end step, life for cards; a hand
/// of five; cards and tokens bound for your graveyard are exiled.
#[test]
fn necrodominance_pays_life_for_cards() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[NECRODOMINANCE, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = to(&s, 2, Step::PrecombatMain);
    assert_eq!(s.player(P0).hand.len(), 1, "no draw");
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 6);
    assert_eq!(s.player(P0).life, 13);
    assert_eq!(s.player(P0).hand.len(), 8);
    let s = advance_until_discard(&s);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let mut away = vec![shock];
    away.extend(s.player(P0).hand.iter().filter(|id| **id != shock).take(2));
    let s = choose(&s, P0, away);
    assert_eq!(s.player(P0).hand.len(), 5);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);
}

fn advance_until_discard(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !matches!(s.pending, Some(Decision::Discard { .. })) {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

/// Declining Necrodominance's payment draws nothing.
#[test]
fn necrodominance_declined() {
    let s = Scenario::new()
        .battlefield(P0, &[NECRODOMINANCE])
        .unknown_library(P0, 20)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    // The last option pays nothing (20 life: 1 to 20, then declining).
    let s = option(&s, P0, 20);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.player(P0).hand.is_empty());
}

/// A destroyed Necrodominance is exiled; the spell you own that destroyed
/// it goes to the graveyard (its ruling).
#[test]
fn necrodominance_exiles_itself() {
    let destroy = CardDefinition::instant(OracleId::new("test-destroy"), "Test Destroy", "{0}")
        .spell(
            vec![TargetSpec::permanent()],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[NECRODOMINANCE])
        .card_in_hand(P0, destroy)
        .build();
    let necro = bf(&s, P0, &NECRODOMINANCE);
    let id = s.find_in_hand_named(P0, "Test Destroy").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, id, vec![Target::Object(necro)], Payment::default()).unwrap(),
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(s.find_in_graveyard(P0, &NECRODOMINANCE).is_none());
}

/// Quest for the Necropolis: a counter per land, {1} less for each, and any
/// graveyard's creature under your control.
#[test]
fn quest_for_the_necropolis_digs_up_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_THE_NECROPOLIS])
        .hand(P0, &[SWAMP])
        .graveyard(P1, &[SERRA_ANGEL])
        .counters(
            P0,
            &QUEST_FOR_THE_NECROPOLIS,
            CounterKind::Named("quest".into()),
            2,
        )
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = Target::Object(s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap());
    let dig =
        |s: &GameState| use_ability(s, P0, &QUEST_FOR_THE_NECROPOLIS, "Sacrifice", vec![angel]);
    assert!(dig(&s).is_err(), "two counters: {{3}}{{B}}");
    let s = play_land(&s, P0, &SWAMP);
    assert!(dig(&s).is_err(), "only as a sorcery");
    let s = resolve_top(&s);
    let s = resolve_top(&dig(&s).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &QUEST_FOR_THE_NECROPOLIS).is_some());
}

/// Refurbished Familiar: affinity; the opponent discards, or, with no card,
/// you draw.
#[test]
fn refurbished_familiar_discards_or_draws() {
    let with = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[ORNITHOPTER, MIND_STONE])
            .hand(P0, &[REFURBISHED_FAMILIAR])
            .hand(P1, hand)
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Black, 2)
            .build();
        resolve_top(&play(&s, P0, &REFURBISHED_FAMILIAR, vec![]))
    };
    let s = with(&[SHOCK, SWAMP]);
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![swamp]);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert!(s.player(P0).hand.is_empty());
    let s = with(&[]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Retrofitted Transmogrant comes back tapped with two counters.
#[test]
fn retrofitted_transmogrant_returns() {
    let s = Scenario::new()
        .graveyard(P0, &[RETROFITTED_TRANSMOGRANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &RETROFITTED_TRANSMOGRANT,
        "Return",
        Payment::from_pool(),
    );
    let back = bf(&s, P0, &RETROFITTED_TRANSMOGRANT);
    assert!(s.object(back).unwrap().tapped);
    assert_eq!(pt(&s, back), (3, 3));
}

/// Ripples of Undeath mills three; {1} and 3 life takes one of them, land
/// or not.
#[test]
fn ripples_of_undeath_buys_a_card() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[RIPPLES_OF_UNDEATH, SWAMP])
        .graveyard(P0, &[HILL_GIANT])
        .library(P0, &[SHOCK, FOREST, GRIZZLY_BEARS, OPT])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    let no = pay(&s, P0, None);
    assert!(no.player(P0).hand.is_empty() && no.pending.is_none());
    let swamp = bf(&s, P0, &SWAMP);
    let s = pay(&s, P0, Some(Payment::tap(&[swamp])));
    assert_eq!(s.player(P0).life, 17);
    let old = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![old]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only those milled"
    );
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Scurrilous Sentry connives as it enters: a nonland card discarded is a
/// counter.
#[test]
fn scurrilous_sentry_connives() {
    let s = Scenario::new()
        .hand(P0, &[SCURRILOUS_SENTRY, SHOCK])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &SCURRILOUS_SENTRY, vec![]));
    let sentry = bf(&s, P0, &SCURRILOUS_SENTRY);
    let discard = |card: &OracleId| {
        let id = s.find_in_hand(P0, card).unwrap();
        plus(&choose(&s, P0, vec![id]), sentry)
    };
    assert_eq!((discard(&SHOCK), discard(&SWAMP)), (1, 0));
}

fn bloods(s: &GameState) -> Vec<ObjectId> {
    s.find_all_on_battlefield(P0, &token_ids::BLOOD)
}

/// Shilgengar: a Blood token for a creature, an Angel's toughness for an
/// Angel (as it last existed); six of them bring your creatures back as
/// Vampires with finality counters.
#[test]
fn shilgengar_bleeds_angels_and_raises_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[SHILGENGAR_SIRE_OF_FAMINE, SERRA_ANGEL, GRIZZLY_BEARS])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &[HILL_GIANT, SHOCK])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let demon = bf(&s, P0, &SHILGENGAR_SIRE_OF_FAMINE);
    let i = ability_index(&s, demon, "Sacrifice another creature");
    assert!(activate(&s, P0, demon, i, vec![], sacrificing(demon)).is_err());
    let feed = |s: &GameState, card: &OracleId| {
        let paid = Payment {
            additional: vec![AdditionalCost::Sacrifice(bf(s, P0, card))],
            ..Payment::default()
        };
        resolve_top(&activate(s, P0, demon, i, vec![], paid).unwrap())
    };
    let s = feed(&s, &GRIZZLY_BEARS);
    assert_eq!(bloods(&s).len(), 1);
    let s = feed(&s, &SERRA_ANGEL);
    assert_eq!(bloods(&s).len(), 6);
    let raise = ability_index(&s, demon, "Sacrifice six");
    let paying = |n: usize| Payment {
        additional: bloods(&s)[..n]
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, demon, raise, vec![], paying(5)).is_err());
    let s = resolve_top(&activate(&s, P0, demon, raise, vec![], paying(6)).unwrap());
    assert!(bloods(&s).is_empty());
    for card in [&HILL_GIANT, &GRIZZLY_BEARS, &SERRA_ANGEL] {
        let id = bf(&s, P0, card);
        assert_eq!(s.object(id).unwrap().counter(&CounterKind::finality()), 1);
        assert!(s.characteristics(id).unwrap().has_subtype("Vampire"));
    }
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.characteristics(giant).unwrap().has_subtype("Giant"));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
}

/// Warren Soultrader: 1 life and another creature for a Treasure.
#[test]
fn warren_soultrader_trades() {
    let s = Scenario::new()
        .battlefield(P0, &[WARREN_SOULTRADER, GRIZZLY_BEARS])
        .build();
    let goblin = bf(&s, P0, &WARREN_SOULTRADER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, goblin, "Treasure");
    assert!(activate(&s, P0, goblin, i, vec![], sacrificing(goblin)).is_err());
    let s = resolve_top(&activate(&s, P0, goblin, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!(life(&s), (19, 20));
    assert!(s.find_on_battlefield(P0, &token_ids::TREASURE).is_some());
}

/// Wither and Bloom from the graveyard: your creature, sorcery timing.
#[test]
fn wither_and_bloom_blooms() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WITHER_AND_BLOOM])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &WITHER_AND_BLOOM, vec![giant]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let card = s.find_in_graveyard(P0, &WITHER_AND_BLOOM).unwrap();
    let i = ability_index(&s, card, "Exile this card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus(&s, bears), 1);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Wurmcoil Larva leaves its two halves.
#[test]
fn wurmcoil_larva_splits() {
    let s = Scenario::new()
        .battlefield(P0, &[WURMCOIL_LARVA])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let larva = Target::Object(bf(&s, P0, &WURMCOIL_LARVA));
    let s = resolve_top(&play(&s, P0, &MURDER, vec![larva]));
    let a = bf(&s, P0, &token_ids::PHYREXIAN_WURM_1_2_BLACK);
    let b = bf(&s, P0, &token_ids::PHYREXIAN_WURM_2_1_BLACK);
    assert_eq!((pt(&s, a), pt(&s, b)), ((1, 2), (2, 1)));
    assert!(s.has_keyword(a, Keyword::Deathtouch));
    assert!(s.has_keyword(b, Keyword::Lifelink));
}

/// Boggart Trawler exiles one graveyard; Boggart Bog pays 3 life or enters
/// tapped.
#[test]
fn boggart_trawler_and_its_bog() {
    let s = Scenario::new()
        .hand(P0, &[BOGGART_TRAWLER_BOGGART_BOG])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[SHOCK, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let land = |pays| {
        let id = s.find_in_hand(P0, &BOGGART_TRAWLER_BOGGART_BOG).unwrap();
        let s = option(
            &act(&s, GameAction::play_land(P0, id).back_face(true).build()),
            P0,
            pays,
        );
        let bog = bf(&s, P0, &BOGGART_TRAWLER_BOGGART_BOG);
        assert_eq!(face_name(&s, bog), "Boggart Bog");
        (s.object(bog).unwrap().tapped, s.player(P0).life)
    };
    assert_eq!(land(1), (false, 17));
    assert_eq!(land(0), (true, 20));
    let t = play(&s, P0, &BOGGART_TRAWLER_BOGGART_BOG, vec![]);
    let t = resolve_top(&choose_targets(&t, P0, vec![Target::Player(P1)]));
    assert!(t.player(P1).graveyard.is_empty());
    assert_eq!(t.player(P0).graveyard.len(), 1);
}

/// Fell the Profane destroys a planeswalker; Fell Mire taps for {B}.
#[test]
fn fell_the_profane_and_its_mire() {
    let s = Scenario::new()
        .battlefield(P1, &[JACE_BELEREN])
        .hand(P0, &[FELL_THE_PROFANE_FELL_MIRE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let jace = Target::Object(bf(&s, P1, &JACE_BELEREN));
    let t = play(&s, P0, &FELL_THE_PROFANE_FELL_MIRE, vec![jace]);
    assert!(t.find_in_graveyard(P1, &JACE_BELEREN).is_some());
    let id = s.find_in_hand(P0, &FELL_THE_PROFANE_FELL_MIRE).unwrap();
    let t = act(&s, GameAction::play_land(P0, id).back_face(true).build());
    let t = option(&t, P0, 1);
    let mire = bf(&t, P0, &FELL_THE_PROFANE_FELL_MIRE);
    let t = activate(&t, P0, mire, 1, vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.units.len(), 5);
}

/// Sorin of House Markov with `card`'s life gained before the postcombat
/// main phase.
fn sorin_after_gaining(card: Option<OracleId>) -> GameState {
    let s = Scenario::new()
        .hand(P0, &card.clone().into_iter().collect::<Vec<_>>())
        .battlefield(P0, &[SORIN_OF_HOUSE_MARKOV_SORIN_RAVENOUS_NEONATE])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = match card {
        Some(card) => {
            let s = cast(&s, P0, &card, vec![], Payment::from_pool());
            // Extort, declined.
            let s = resolve_top(&s);
            let s = if s.pending.is_some() {
                pay(&s, P0, None)
            } else {
                s
            };
            settle(&s)
        }
        None => s,
    };
    advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    })
}

/// Sorin transforms at the postcombat main phase after gaining 3 or more
/// life, then uses the life gained this turn.
#[test]
fn sorin_of_house_markov_transforms() {
    let s = sorin_after_gaining(None);
    assert!(s.stack.is_empty());
    let s = settle(&sorin_after_gaining(Some(SACRED_NECTAR)));
    let sorin = bf(&s, P0, &SORIN_OF_HOUSE_MARKOV_SORIN_RAVENOUS_NEONATE);
    assert_eq!(face_name(&s, sorin), "Sorin, Ravenous Neonate");
    assert_eq!(s.object(sorin).unwrap().counter(&CounterKind::Loyalty), 3);
    let food = ability_index(&s, sorin, "Food");
    let t = resolve_top(&activate(&s, P0, sorin, food, vec![], Payment::default()).unwrap());
    assert!(t.find_on_battlefield(P0, &token_ids::FOOD).is_some());
    let bolt = ability_index(&s, sorin, "deals damage");
    let at = vec![Target::Player(P1)];
    let t = resolve_top(&activate(&s, P0, sorin, bolt, at, Payment::default()).unwrap());
    assert_eq!(t.player(P1).life, 16, "the 4 life of Sacred Nectar");
}

/// Sorin's −6: the creature is yours and a Vampire; the lifelink counter
/// needs another white permanent.
#[test]
fn sorin_ravenous_neonate_steals_a_creature() {
    let steal = |mine: &[OracleId], theirs: OracleId| {
        let s = Scenario::new()
            .battlefield_transformed(P0, &[SORIN_OF_HOUSE_MARKOV_SORIN_RAVENOUS_NEONATE])
            .counters(
                P0,
                &SORIN_OF_HOUSE_MARKOV_SORIN_RAVENOUS_NEONATE,
                CounterKind::Loyalty,
                4,
            )
            .battlefield(P0, mine)
            .battlefield(P1, std::slice::from_ref(&theirs))
            .build();
        let sorin = bf(&s, P0, &SORIN_OF_HOUSE_MARKOV_SORIN_RAVENOUS_NEONATE);
        let target = Target::Object(bf(&s, P1, &theirs));
        let i = ability_index(&s, sorin, "Gain control");
        let s = resolve_top(&activate(&s, P0, sorin, i, vec![target], Payment::default()).unwrap());
        let id = bf(&s, P0, &theirs);
        assert!(s.characteristics(id).unwrap().has_subtype("Vampire"));
        s.has_keyword(id, Keyword::Lifelink)
    };
    assert!(!steal(&[], SAVANNAH_LIONS), "not that creature or Sorin");
    assert!(!steal(&[GRIZZLY_BEARS], HILL_GIANT));
    assert!(steal(&[GLORIOUS_ANTHEM], HILL_GIANT));
}

/// Nadier's Nightblade: a token leaving, not another permanent.
#[test]
fn nadiers_nightblade_drains_for_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[NADIERS_NIGHTBLADE, GRIZZLY_BEARS])
        .hand(P0, &[DRAGON_FODDER, UNSUMMON, UNSUMMON])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let before = s.permanents_controlled_by(P0);
    let s = play(&s, P0, &DRAGON_FODDER, vec![]);
    let goblin = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| !before.contains(id))
        .unwrap();
    let s = play(&s, P0, &UNSUMMON, vec![Target::Object(goblin)]);
    let s = settle(&s);
    assert_eq!(life(&s), (21, 19));
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = settle(&play(&s, P0, &UNSUMMON, vec![bears]));
    assert_eq!(life(&s), (21, 19));
}

/// Ophiomancer: a Snake at each upkeep, the opponent's too, only while you
/// control none.
#[test]
fn ophiomancer_keeps_one_snake() {
    let s = Scenario::new()
        .battlefield(P0, &[OPHIOMANCER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    let s = settle(&s);
    let snake = bf(&s, P0, &token_ids::SNAKE_1_1_BLACK);
    assert!(s.has_keyword(snake, Keyword::Deathtouch));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
}

/// Toxic Deluge pays X life for -X/-X on every creature.
#[test]
fn toxic_deluge_shrinks_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[TOXIC_DELUGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TOXIC_DELUGE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(life(&s), (17, 20));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (1, 1));
}

/// Crabomination's controller may cast nothing: the cards stay exiled.
#[test]
fn crabomination_may_cast_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CRABOMINATION])
        .hand(P1, &[SHOCK])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = play(&s, P0, &CRABOMINATION, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.pending.is_some());
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none() && s.stack.is_empty());
    let shock = exiled(&s, &SHOCK);
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).is_err());
}

/// Under Necrodominance a creature or token is exiled, so nothing triggers
/// on it dying (its ruling); an opponent's goes to their graveyard.
#[test]
fn necrodominance_stops_death_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[NECRODOMINANCE, MARIONETTE_APPRENTICE, ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RAISE_THE_ALARM, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let before = s.permanents_controlled_by(P0);
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldier = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| !before.contains(id))
        .unwrap();
    let mut s = s;
    for target in [
        soldier,
        bf(&s, P0, &ORNITHOPTER),
        bf(&s, P1, &GRIZZLY_BEARS),
    ] {
        s = resolve_stack(&play(&s, P0, &SHOCK, vec![Target::Object(target)]));
        assert!(!s.permanents_controlled_by(P0).contains(&target));
    }
    assert_eq!(life(&s), (20, 20));
    assert!(s.player(P0).graveyard.is_empty());
    // The four spells and Ornithopter; the token has ceased to exist.
    assert_eq!(exiled_owned_by(&s, P0).len(), 5);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Ophiomancer checks again as its ability resolves (rule 603.4).
#[test]
fn ophiomancer_checks_for_a_snake_on_resolution() {
    let snake = CardDefinition::creature(
        OracleId::new("test-snake"),
        "Test Snake",
        "{0}",
        &["Snake"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash]);
    let s = Scenario::new()
        .battlefield(P0, &[OPHIOMANCER])
        .card_in_hand(P0, snake)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand_named(P0, "Test Snake").unwrap();
    let s = settle(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}

/// Flare of Malice's creature can't be a token, black or not.
#[test]
fn flare_of_malice_refuses_a_token() {
    let s = Scenario::new()
        .hand(P0, &[GRAVEDIG, FLARE_OF_MALICE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GRAVEDIG,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    let zombie = bf(&s, P0, &token_ids::ZOMBIE_2_2_BLACK);
    let paid = Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Sacrifice(zombie)],
        ..Payment::default()
    };
    assert!(try_cast(&s, P0, &FLARE_OF_MALICE, vec![], paid).is_err());
}

/// Emperor of Bones with nothing exiled but a noncreature card: only the
/// counters. The exile is "up to one".
#[test]
fn emperor_of_bones_without_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[EMPEROR_OF_BONES])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &EMPEROR_OF_BONES, "Adapt", vec![]).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    let s = advance_until(&s, |s| s.pending.is_some());
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.exile.is_empty());
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shock)]));
    assert_eq!(s.exile.len(), 1);
}

/// Scurrilous Sentry connives as it attacks too.
#[test]
fn scurrilous_sentry_connives_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCURRILOUS_SENTRY])
        .library(P0, &[SHOCK])
        .build();
    let sentry = bf(&s, P0, &SCURRILOUS_SENTRY);
    let s = resolve_top(&attack(&s, P0, &[sentry], P1));
    let s = match s.find_in_hand(P0, &SHOCK) {
        Some(shock) => choose(&s, P0, vec![shock]),
        None => s,
    };
    assert_eq!(pt(&s, sentry), (3, 4));
}

/// Chthonian Nightmare: three energy as it enters; X is the target's mana
/// value and the energy paid, and it goes back to its owner's hand.
#[test]
fn chthonian_nightmare_pays_the_dead_creatures_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[CHTHONIAN_NIGHTMARE])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CHTHONIAN_NIGHTMARE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).energy(), 3);
    let nightmare = bf(&s, P0, &CHTHONIAN_NIGHTMARE);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let i = ability_index(&s, nightmare, "Pay X");
    let raise = |card: &OracleId, x: u32| {
        let target = vec![Target::Object(s.find_in_graveyard(P0, card).unwrap())];
        activate_x(&s, P0, nightmare, i, target, sacrificing(elves), x)
    };
    assert!(raise(&SERRA_ANGEL, 5).is_err(), "three energy isn't five");
    assert!(raise(&SERRA_ANGEL, 2).is_err());
    assert!(raise(&GRIZZLY_BEARS, 3).is_err());
    let raised = raise(&GRIZZLY_BEARS, 2).unwrap();
    assert_eq!(raised.player(P0).energy(), 1);
    assert!(raised.find_in_hand(P0, &CHTHONIAN_NIGHTMARE).is_some());
    let raised = resolve_top(&raised);
    assert!(raised.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Nethergoyf counts card types in its controller's graveyard, and escapes
/// by exiling any number of others with four types among them.
#[test]
fn nethergoyf_grows_and_escapes() {
    let s = Scenario::new()
        .battlefield(P0, &[NETHERGOYF])
        .graveyard(P0, &[ORNITHOPTER, ORNITHOPTER])
        .graveyard(P1, &[SHOCK])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &NETHERGOYF)), (2, 3));

    let s = Scenario::new()
        .graveyard(P0, &[NETHERGOYF, ORNITHOPTER, SHOCK, SWAMP, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let goyf = s.find_in_graveyard(P0, &NETHERGOYF).unwrap();
    let card = |id: &OracleId| s.find_in_graveyard(P0, id).unwrap();
    let escape = |exiled: &[OracleId]| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Escape),
            additional: exiled
                .iter()
                .map(|c| AdditionalCost::Exile(card(c)))
                .collect(),
            ..Payment::from_pool()
        };
        cast_from(&s, P0, goyf, vec![], payment)
    };
    assert!(escape(&[SHOCK, SWAMP, GRIZZLY_BEARS]).is_err());
    let three = resolve_top(&escape(&[ORNITHOPTER, SHOCK, SWAMP]).unwrap());
    // The Bears are left.
    assert_eq!(pt(&three, bf(&three, P0, &NETHERGOYF)), (1, 2));
    let four = escape(&[ORNITHOPTER, SHOCK, SWAMP, GRIZZLY_BEARS]).unwrap();
    assert_eq!(four.exile.len(), 4);
}

/// Kami of Jealous Thirst: {4}{B}, or nothing after three cards drawn, once
/// each turn.
#[test]
fn kami_of_jealous_thirst_is_free_after_three_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMI_OF_JEALOUS_THIRST])
        .hand(P0, &[ANCESTRAL_RECALL])
        .library(P0, &swamps(3))
        .mana(P0, ManaType::Blue, 1)
        .build();
    let kami = bf(&s, P0, &KAMI_OF_JEALOUS_THIRST);
    assert!(s.has_keyword(kami, Keyword::Deathtouch));
    let i = ability_index(&s, kami, "{4}{B}");
    let drink = |s: &GameState| activate(s, P0, kami, i, vec![], Payment::from_pool());
    assert!(drink(&s).is_err());
    let mana = Scenario::new().mana(P0, ManaType::Black, 4).add_to(&s);
    assert_eq!(life(&resolve_top(&drink(&mana).unwrap())), (22, 18));

    let target = vec![Target::Player(P0)];
    let recall = cast(&s, P0, &ANCESTRAL_RECALL, target, Payment::from_pool());
    let drawn = resolve_top(&recall);
    let s = resolve_top(&drink(&drawn).unwrap());
    assert_eq!(life(&s), (22, 18));
    assert!(drink(&s).is_err(), "once each turn");
}

/// Lethal Throwdown draws only when the modified creature is the one named
/// for the second cost.
#[test]
fn lethal_throwdown_draws_for_a_modified_creature() {
    let s = Scenario::new()
        .hand(P0, &[LETHAL_THROWDOWN])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &swamps(2))
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = vec![Target::Object(bf(&s, P1, &SERRA_ANGEL))];
    let throw = |option: usize, creature: &OracleId| {
        let payment = Payment {
            additional: vec![
                AdditionalCost::OneOf(option),
                AdditionalCost::Sacrifice(bf(&s, P0, creature)),
            ],
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &LETHAL_THROWDOWN, angel.clone(), payment).map(|s| resolve_top(&s))
    };
    assert!(throw(1, &LLANOWAR_ELVES).is_err(), "not modified");
    let plain = throw(0, &LLANOWAR_ELVES).unwrap();
    assert!(plain.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(plain.player(P0).hand.len(), 0);
    let modified = throw(1, &GRIZZLY_BEARS).unwrap();
    assert!(modified.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(modified.player(P0).hand.len(), 1);
}

/// K'rrik: his own {B/P}s, then 2 life for each {B} of his controller's
/// costs, and a counter for each black spell; the opponent pays mana.
#[test]
fn krrik_pays_for_black_mana_with_life() {
    let with_life = |n| Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    };
    let s = Scenario::new()
        .hand(P0, &[KRRIK_SON_OF_YAWGMOTH, MURDER, SHOCK])
        .hand(P1, &[MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P0, &KRRIK_SON_OF_YAWGMOTH, vec![], with_life(3));
    let s = settle(&s);
    assert_eq!(life(&s), (14, 20));
    let krrik = bf(&s, P0, &KRRIK_SON_OF_YAWGMOTH);
    assert_eq!(plus(&s, krrik), 0, "not on the battlefield as he was cast");
    let angel = vec![Target::Object(bf(&s, P1, &SERRA_ANGEL))];
    assert!(try_cast(&s, P0, &MURDER, angel.clone(), with_life(3)).is_err());
    let s = cast(&s, P0, &MURDER, angel, with_life(2));
    assert_eq!(life(&s), (10, 20));
    assert_eq!(s.stack.len(), 2, "his counter comes first");
    let s = settle(&s);
    assert_eq!(plus(&s, krrik), 1);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    // A red spell: no life for it, and no counter.
    let face = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &SHOCK, face.clone(), with_life(1)).is_err());
    let shock = settle(&cast(&s, P0, &SHOCK, face, Payment::from_pool()));
    assert_eq!(plus(&shock, krrik), 1);

    let mut theirs = shock;
    theirs.priority = Some(P1);
    let bears = vec![Target::Object(bf(&theirs, P0, &GRIZZLY_BEARS))];
    assert!(try_cast(&theirs, P1, &MURDER, bears, with_life(2)).is_err());
}
