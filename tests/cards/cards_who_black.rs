//! Behaviour tests for the black Doctor Who (WHO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Helpers -----

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_it(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, p, card, targets, Payment::from_pool()))
}

fn all_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    let token = format!("{name} Token");
    s.permanents()
        .filter(|o| o.controller == p)
        .filter(|o| [name, &token].contains(&&*s.characteristics(o.id).unwrap().name))
        .map(|o| o.id)
        .collect()
}

fn game() -> Scenario {
    plenty(
        Scenario::new()
            .turn(2)
            .unknown_library(P0, 12)
            .unknown_library(P1, 12),
        P0,
    )
}

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    let bad = GameAction::ChooseTargets {
        player: P0,
        targets,
    };
    apply(s, bad, &ApplyFlags::NONE).is_err()
}

/// "Gain control of target creature." for {0}.
fn steal() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-steal"), "Steal", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}

// ----- Cards -----

#[test]
fn dalek_drone_exterminates() {
    let s = game()
        .hand(P0, &[DALEK_DRONE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, DARKSTEEL_MYR])
        .build();
    let (bears, giant, myr) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P1, &DARKSTEEL_MYR),
    );
    let s = cast_it(&s, P0, &DALEK_DRONE, vec![]);
    assert!(refused_targets(&s, vec![obj(bears)]));
    let dead = settle(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(dead.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!((dead.player(P0).life, dead.player(P1).life), (20, 17));
    let indestructible = settle(&choose_targets(&s, P0, vec![obj(myr)]));
    assert_eq!(
        indestructible.player(P1).life,
        17,
        "whether or not it was destroyed"
    );
}

/// Genesis of the Daleks as the chapter after `lore` counters triggers.
fn genesis_after(lore: u32, scenario: Scenario) -> GameState {
    let mut scenario = scenario
        .turn(2)
        .step(Step::Upkeep)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .battlefield(P0, &[GENESIS_OF_THE_DALEKS]);
    if lore > 1 {
        scenario = scenario.counters(P0, &GENESIS_OF_THE_DALEKS, CounterKind::lore(), lore - 1);
    }
    advance_until(&scenario.build(), |s| {
        s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
    })
}

#[test]
fn genesis_of_the_daleks_makes_a_dalek_per_lore_counter() {
    let s = game().hand(P0, &[GENESIS_OF_THE_DALEKS]).build();
    let s = cast_it(&s, P0, &GENESIS_OF_THE_DALEKS, vec![]);
    let daleks = all_named(&s, P0, "Dalek");
    assert_eq!(daleks.len(), 1);
    assert_eq!(pt(&s, daleks[0]), (3, 3));
    assert!(s.has_keyword(daleks[0], Keyword::Menace));
    let c = s.characteristics(daleks[0]).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.colors == [Color::Black]);
    assert_eq!(
        all_named(&settle(&genesis_after(1, Scenario::new())), P0, "Dalek").len(),
        2
    );
    assert_eq!(
        all_named(&settle(&genesis_after(2, Scenario::new())), P0, "Dalek").len(),
        3
    );
}

/// Chapter IV, P1 to choose; P0 has a Dalek Drone (3/3, with a +1/+1 counter)
/// and a Grizzly Bears, P1 a Dalek Drone and a Hill Giant.
fn last_chapter() -> GameState {
    let s = genesis_after(
        3,
        Scenario::new()
            .battlefield(P0, &[DALEK_DRONE, GRIZZLY_BEARS])
            .counters(P0, &DALEK_DRONE, CounterKind::PlusOnePlusOne, 1)
            .battlefield(P1, &[DALEK_DRONE, HILL_GIANT]),
    );
    let s = settle(&match &s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    });
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    s
}

#[test]
fn genesis_of_the_daleks_costs_the_daleks_power() {
    let s = settle(&option(&last_chapter(), P1, 0));
    assert!(all_named(&s, P0, "Dalek Drone").is_empty());
    assert!(all_named(&s, P1, "Dalek Drone").is_empty());
    assert_eq!(all_named(&s, P0, "Grizzly Bears").len(), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 13), "4 and 3");
}

#[test]
fn genesis_of_the_daleks_destroys_everything_else() {
    let s = settle(&option(&last_chapter(), P1, 1));
    assert_eq!(all_named(&s, P0, "Dalek Drone").len(), 1);
    assert_eq!(all_named(&s, P1, "Dalek Drone").len(), 1);
    assert!(all_named(&s, P0, "Grizzly Bears").is_empty());
    assert!(all_named(&s, P1, "Hill Giant").is_empty());
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P0, &GENESIS_OF_THE_DALEKS).is_some());
}

#[test]
fn genesis_of_the_daleks_counts_daleks_dead_before() {
    // The Drone dies in response: it died this turn too, and isn't there to
    // be destroyed.
    let s = genesis_after(
        3,
        Scenario::new()
            .hand(P0, &[MURDER])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[DALEK_DRONE]),
    );
    let s = match &s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    };
    let drone = bf(&s, P1, &DALEK_DRONE);
    let lands = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![obj(drone)],
        Payment::tap(&lands),
    ));
    let s = settle(&option(&settle(&s), P1, 0));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn this_is_how_it_ends_the_owner_loses_life() {
    let s = game()
        .hand(P0, &[THIS_IS_HOW_IT_ENDS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_it(&s, P0, &THIS_IS_HOW_IT_ENDS, vec![obj(giant)]);
    assert_eq!(s.player(P1).library.len(), 13, "already shuffled in");
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    let lost = option(&s, P1, 0);
    assert_eq!(lost.player(P1).life, 15);
    // They may choose the other with no creature to shuffle in.
    let nothing = option(&s, P1, 1);
    assert!(nothing.pending.is_none());
    assert_eq!(
        (nothing.player(P1).life, nothing.player(P1).library.len()),
        (20, 13)
    );
}

#[test]
fn this_is_how_it_ends_another_creature_they_own() {
    // P0 controls P1's Hill Giant and targets it: its owner chooses among the
    // creatures they own, wherever they are controlled.
    let s = game()
        .hand(P0, &[THIS_IS_HOW_IT_ENDS])
        .card_in_hand(P0, steal())
        .card_in_hand(P0, steal())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, LLANOWAR_ELVES])
        .build();
    let mut s = s;
    for taken in [HILL_GIANT, SERRA_ANGEL] {
        let id = bf(&s, P1, &taken);
        let steal = s.find_in_hand_named(P0, "Steal").unwrap();
        s = settle(&cast_from(&s, P0, steal, vec![obj(id)], Payment::default()).unwrap());
    }
    let (giant, angel, bears) = (
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &SERRA_ANGEL),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = cast_it(&s, P0, &THIS_IS_HOW_IT_ENDS, vec![obj(giant)]);
    let s = option(&s, P1, 1);
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    let bad = GameAction::ChooseObjects {
        player: P1,
        objects: vec![bears],
    };
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    let s = settle(&choose(&s, P1, vec![angel]));
    assert_eq!(s.player(P1).library.len(), 14);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn time_reaper_consumes_a_face_up_exiled_card() {
    let s = game()
        .battlefield(P0, &[TIME_REAPER])
        .exile(P0, &[GRIZZLY_BEARS])
        .exile(P1, &[HILL_GIANT, SHOCK])
        .build();
    let mut s = s;
    let (mine, giant, shock) = (
        exiled(&s, &GRIZZLY_BEARS),
        exiled(&s, &HILL_GIANT),
        exiled(&s, &SHOCK),
    );
    s.object_mut(shock).unwrap().face_down = true;
    let reaper = bf(&s, P0, &TIME_REAPER);
    let s = attack(&to_declare_attackers(&s), P0, &[reaper], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(refused_targets(&s, vec![obj(mine)]));
    assert!(refused_targets(&s, vec![obj(shock)]), "face down");
    let before = s.player(P1).library.len();
    let s = settle(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(s.player(P1).library.len(), before + 1);
    assert_eq!(
        find_in_library(&s, P1, &HILL_GIANT),
        s.player(P1).library.last().copied()
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 16));
}

#[test]
fn time_reaper_with_nothing_to_consume() {
    let s = game().battlefield(P0, &[TIME_REAPER]).build();
    let s = settle(&hit_unblocked(&s, bf(&s, P0, &TIME_REAPER)));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 16));
}

#[test]
fn vashta_nerada_grows_at_each_end_step_a_creature_died() {
    let s = game()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[VASHTA_NERADA])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (swarm, giant) = (bf(&s, P0, &VASHTA_NERADA), bf(&s, P1, &HILL_GIANT));
    let quiet = through_end_step(&s);
    assert_eq!(pt(&quiet, swarm), (1, 1));
    let s = cast_it(&s, P0, &MURDER, vec![obj(giant)]);
    let s = through_end_step(&s);
    assert_eq!(pt(&s, swarm), (2, 2));

    // The opponent's end step too.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .battlefield(P0, &[VASHTA_NERADA])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (swarm, giant) = (bf(&s, P0, &VASHTA_NERADA), bf(&s, P1, &HILL_GIANT));
    let s = through_end_step(&cast_it(&s, P1, &MURDER, vec![obj(giant)]));
    assert_eq!(pt(&s, swarm), (2, 2));
}

#[test]
fn vashta_nerada_is_in_the_shadows() {
    let s = game()
        .battlefield(P0, &[VASHTA_NERADA])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (swarm, giant) = (bf(&s, P0, &VASHTA_NERADA), bf(&s, P1, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[swarm], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, swarm)]).is_err());
}

#[test]
fn vislor_turlough_given_away_is_goaded() {
    let s = game().hand(P0, &[VISLOR_TURLOUGH, ACT_OF_TREASON]).build();
    let s = cast_it(&s, P0, &VISLOR_TURLOUGH, vec![]);
    let kept = settle(&option(&s, P0, 0));
    let vislor = bf(&kept, P0, &VISLOR_TURLOUGH);
    assert!(kept.goaders(vislor).is_empty());

    let s = settle(&option(&s, P0, 1));
    let vislor = bf(&s, P1, &VISLOR_TURLOUGH);
    assert_eq!(s.goaders(vislor), [P0]);
    let attacks = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&attacks, P1, &[], P0).is_err());
    let attacks = attack(&attacks, P1, &[vislor], P0);
    // Still, once your next turn has begun.
    let later = advance_until(&attacks, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(later.goaders(vislor), [P0]);
    // No longer theirs: over, even once they have it back.
    let taken = cast_it(&s, P0, &ACT_OF_TREASON, vec![obj(vislor)]);
    assert!(taken.goaders(vislor).is_empty());
    let back = advance_until(&taken, |s| s.turn.number == 3 && s.priority.is_some());
    assert_eq!(back.object(vislor).unwrap().controller, P1);
    assert!(back.goaders(vislor).is_empty());
}

#[test]
fn vislor_turlough_draws_and_drains_its_controller() {
    let s = game()
        .hand(P0, &[SHOCK, OPT])
        .battlefield(P0, &[VISLOR_TURLOUGH])
        .build();
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
}

#[test]
fn genesis_of_the_daleks_counts_its_tokens_power() {
    // III makes three Dalek tokens; IV is on P0's next turn.
    let s = settle(&genesis_after(2, Scenario::new()));
    let s = advance_until(&s, |s| {
        s.turn.number == 4
            && s.turn.step == Step::PrecombatMain
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = match &s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    };
    let s = settle(&option(&settle(&s), P1, 0));
    assert!(all_named(&s, P0, "Dalek").is_empty());
    assert_eq!(s.player(P1).life, 11);
}

#[test]
fn genesis_of_the_daleks_gone_counts_its_last_lore_counters() {
    let s = genesis_after(
        2,
        Scenario::new()
            .hand(P0, &[DISENCHANT])
            .battlefield(P0, &[PLAINS, PLAINS]),
    );
    let genesis = bf(&s, P0, &GENESIS_OF_THE_DALEKS);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![obj(genesis)],
        Payment::tap(&plains),
    ));
    assert!(s.find_in_graveyard(P0, &GENESIS_OF_THE_DALEKS).is_some());
    assert_eq!(all_named(&s, P0, "Dalek").len(), 3);
}

/// Replicated by tapping Daleks: a copy for each, each its own kill.
#[test]
fn exterminate_is_replicated_by_daleks() {
    let s = game()
        .hand(P0, &[EXTERMINATE])
        .battlefield(P0, &[DALEK_DRONE, THE_DALEK_EMPEROR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let drone = bf(&s, P0, &DALEK_DRONE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let replicated = |tapped: ObjectId| Payment {
        additional: vec![
            AdditionalCost::Replicate {
                instance: 0,
                times: 1,
            },
            AdditionalCost::Tap(vec![tapped]),
        ],
        ..Payment::from_pool()
    };
    let with = |p| try_cast(&s, P0, &EXTERMINATE, vec![obj(giant)], p);
    assert!(with(replicated(bears)).is_err(), "not a Dalek");
    let s = settle(&with(replicated(drone)).unwrap());
    assert!(s.object(drone).unwrap().tapped);
    let s = settle(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).life, 14, "3 life for each");
}

/// X modes, the same one more than once, in the printed order.
#[test]
fn doomsday_confluence_chooses_x_modes() {
    let s = game()
        .hand(P0, &[DOOMSDAY_CONFLUENCE])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[MEMNITE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let card = s.find_in_hand(P0, &DOOMSDAY_CONFLUENCE).unwrap();
    let with = |x: u32, modes: Vec<usize>| {
        let cast = GameAction::cast(P0, card)
            .x(x)
            .modes(modes)
            .payment(Payment::from_pool())
            .build();
        apply(&s, cast, &ApplyFlags::NONE)
    };
    assert!(with(2, vec![0, 1, 2]).is_err());
    let done = settle(&with(4, vec![0, 1, 1, 2]).unwrap());
    assert!(done.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(done.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(
        done.find_on_battlefield(P0, &MEMNITE).is_some(),
        "an artifact creature"
    );
    let daleks = all_named(&done, P0, "Dalek");
    assert_eq!(daleks.len(), 2);
    assert_eq!(pt(&done, daleks[0]), (3, 3));
    assert!(done.has_keyword(daleks[0], Keyword::Menace));
}

/// Death in Heaven: the graveyard goes to exile with it, and chapter III
/// brings its creature cards back face down as Cybermen of yours.
#[test]
fn death_in_heaven() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DEATH_IN_HEAVEN])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[HILL_GIANT, MURDER])
        .library(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P0, 12)
        .build();
    let s = cast_it(&s, P0, &DEATH_IN_HEAVEN, vec![]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // Chapter II, on themselves; then III.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.pending.is_some());
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = settle(&s);
    let cybermen: Vec<_> = s.permanents().filter(|o| o.face_down).collect();
    assert_eq!(cybermen.len(), 3, "the Bears, the Giant and the Angel");
    for o in cybermen {
        assert_eq!(o.controller, P0);
        let c = s.characteristics(o.id).unwrap();
        assert_eq!(c.subtypes, ["Cyberman"]);
        assert_eq!(c.types, [CardType::Artifact, CardType::Creature]);
    }
    assert!(s.find_on_battlefield(P0, &DEATH_IN_HEAVEN).is_none());
}

/// The Toymaker's Trap: a wrong guess costs its number in life and draws you
/// a card; the number chosen isn't offered again; a right guess and it's
/// sacrificed.
#[test]
fn the_toymakers_trap() {
    let upkeep = |s: &GameState| {
        let turn = s.turn.number;
        let s = advance_until(s, |s| {
            s.turn.number > turn && s.turn.active_player == P0 && !s.stack.is_empty()
        });
        resolve_top(&s)
    };
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[THE_TOYMAKERS_TRAP]), P0);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.pending.as_ref().unwrap().player(), P0);
    // P0 chooses 2; P1 can't see it, and guesses 5.
    let guessing = option(&s, P0, 1);
    assert_eq!(guessing.pending.as_ref().unwrap().player(), P1);
    assert_eq!(guessing.view_for(P1), option(&s, P0, 3).view_for(P1));
    let right = option(&guessing, P1, 1);
    assert!(right.find_in_graveyard(P0, &THE_TOYMAKERS_TRAP).is_some());
    assert_eq!(
        (right.player(P1).life, right.player(P0).hand.len()),
        (20, hand)
    );
    let wrong = option(&guessing, P1, 4);
    assert_eq!(
        (wrong.player(P1).life, wrong.player(P0).hand.len()),
        (15, hand + 1)
    );
    // The next upkeep: 1, 3, 4 or 5.
    let s = upkeep(&wrong);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::NumberAmong { among, .. },
        ..
    }) = &s.pending
    else {
        panic!("a number to choose: {:?}", s.pending);
    };
    assert_eq!(*among, [1, 3, 4, 5]);
}

/// Dalek Squadron: menace, and myriad, which makes nothing with one
/// opponent (ruling).
#[test]
fn dalek_squadron() {
    let s = game().battlefield(P0, &[DALEK_SQUADRON]).build();
    let squadron = bf(&s, P0, &DALEK_SQUADRON);
    assert!(s.has_keyword(squadron, Keyword::Menace));
    let s = attack(&to_declare_attackers(&s), P0, &[squadron], P1);
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield.len(), 1);
}
