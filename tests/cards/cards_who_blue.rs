//! Behaviour tests for the blue Doctor Who (WHO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Helpers -----

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Casts `card` from `p`'s hand with the pool, and settles the stack.
fn cast_it(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, p, card, targets, Payment::from_pool()))
}

/// Resolves the stack until it's empty or something is to decide.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn all_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    let token = format!("{name} Token");
    s.permanents()
        .filter(|o| o.controller == p)
        .filter(|o| [name, &token].contains(&&*s.characteristics(o.id).unwrap().name))
        .map(|o| o.id)
        .collect()
}

fn time_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::time())
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

/// "Put a +1/+1 counter on target creature." for {0}.
fn grow(id: &'static str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}

/// "Destroy target creature." for {0}.
fn kill() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-kill"), "kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand_named(p, name).unwrap();
    settle(&cast_from(s, p, id, targets, Payment::from_pool()).unwrap())
}

/// A Clue as a permanent.
fn clue_permanent() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-clue"), "Test Clue", "{0}")
        .with_subtypes(&["Clue"])
        .with_ability(
            Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::draw(1))
                .with_text("Sacrifice this: Draw a card."),
        )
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

// ----- Cards -----

#[test]
fn adric_copies_an_ability_you_control() {
    let s = game()
        .battlefield(P0, &[ADRIC_MATHEMATICAL_GENIUS, PRODIGAL_SORCERER])
        .build();
    let pinger = bf(&s, P0, &PRODIGAL_SORCERER);
    let i = ability_index(&s, pinger, "1 damage");
    let s = activate(
        &s,
        P0,
        pinger,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let ping = s.stack[0].ability_id.unwrap();
    let s = use_ability(
        &s,
        P0,
        &ADRIC_MATHEMATICAL_GENIUS,
        "Copy target",
        vec![obj(ping)],
    )
    .unwrap();
    let s = resolve_top(&s);
    // New targets for the copy: P0 this time.
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_top(&s);
    assert_eq!(
        (s.player(P0).life, s.player(P1).life),
        (19, 20),
        "the copy resolves first"
    );
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}

#[test]
fn adric_copies_only_your_abilities_but_counters_any() {
    let s = game()
        .active_player(P1)
        .battlefield(P0, &[ADRIC_MATHEMATICAL_GENIUS])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .build();
    let pinger = bf(&s, P1, &PRODIGAL_SORCERER);
    let i = ability_index(&s, pinger, "1 damage");
    let s = activate(
        &s,
        P1,
        pinger,
        i,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P1));
    let ping = s.stack[0].ability_id.unwrap();
    assert!(
        use_ability(
            &s,
            P0,
            &ADRIC_MATHEMATICAL_GENIUS,
            "Copy target",
            vec![obj(ping)]
        )
        .is_err()
    );
    let s = use_ability(
        &s,
        P0,
        &ADRIC_MATHEMATICAL_GENIUS,
        "Ultimate Sacrifice",
        vec![obj(ping)],
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, &ADRIC_MATHEMATICAL_GENIUS)
            .is_some(),
        "sacrificed as a cost"
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn all_of_history_all_at_once_time_travels_once_per_spell() {
    let s = game()
        .hand(P0, &[SHOCK, ALL_OF_HISTORY_ALL_AT_ONCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::time(), 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_it(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let s = cast(
        &s,
        P0,
        &ALL_OF_HISTORY_ALL_AT_ONCE,
        vec![],
        Payment::from_pool(),
    );
    // Storm: one copy, for the Shock.
    let s = settle(&s);
    let s = settle(&choose(&s, P0, vec![bears]));
    assert_eq!(time_on(&s, bears), 2);
    // The original: neither added nor removed ("may").
    let s = choose(&s, P0, vec![]);
    let s = settle(&choose(&s, P0, vec![]));
    assert_eq!(time_on(&s, bears), 2);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

#[test]
fn an_unearthly_child_finds_a_doctor_a_companion_or_a_vehicle() {
    for found in [THE_NINTH_DOCTOR, MARTHA_JONES, SMUGGLERS_COPTER] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[AN_UNEARTHLY_CHILD])
            .library(
                P0,
                &[
                    FOREST,
                    GRIZZLY_BEARS,
                    found.clone(),
                    THE_EIGHTH_DOCTOR,
                    SHOCK,
                ],
            )
            .build();
        let s = cast_it(&s, P0, &AN_UNEARTHLY_CHILD, vec![]);
        assert_eq!(hand_size(&s, P0), 1);
        assert!(s.find_in_hand(P0, &found).is_some());
        let library = &s.player(P0).library;
        assert_eq!(library.len(), 4);
        assert_eq!(
            find_in_library(&s, P0, &THE_EIGHTH_DOCTOR),
            Some(library[0])
        );
        assert_eq!(find_in_library(&s, P0, &SHOCK), Some(library[1]));
    }
}

#[test]
fn become_the_pilot_unblockable_against_anyone_but_its_owner() {
    // Yours, enchanted: it can't be blocked when it attacks the opponent.
    let s = game()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &BECOME_THE_PILOT, P0, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert_eq!(pt(&s, bears), (4, 4));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

#[test]
fn become_the_pilot_can_be_blocked_attacking_its_owner() {
    let walker =
        CardDefinition::planeswalker(OracleId::new("test-w"), "Walker", "{3}", "Walker", 3);
    let s = game()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P1, walker)
        .attached(P0, &BECOME_THE_PILOT, P1, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let walker = s.find_on_battlefield_named(P1, "Walker").unwrap();
    // Two turns on, it's no longer summoning sick.
    let s = advance_until(&s, |s| {
        s.turn.number >= 4 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let hit = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert!(try_declare_blocks(&hit, P1, &[(giant, bears)]).is_ok());
    let at_walker = AttackDeclaration {
        attacker: bears,
        target: AttackTarget::Planeswalker(walker),
    };
    let hit = act(
        &s,
        GameAction::declare_attackers(P0, vec![at_walker]).build(),
    );
    let hit = to_declare_blockers(&hit);
    assert!(try_declare_blocks(&hit, P1, &[(giant, bears)]).is_ok());
}

#[test]
fn become_the_pilot_cast_takes_the_creature() {
    let s = game()
        .hand(P0, &[BECOME_THE_PILOT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast_it(&s, P0, &BECOME_THE_PILOT, vec![obj(bears)]);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert_eq!(pt(&s, bears), (4, 4));
}

#[test]
fn danny_pink_draws_for_the_first_counters_each_turn() {
    let s = game()
        .battlefield(P0, &[DANNY_PINK, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, grow("g1"))
        .card_in_hand(P0, grow("g2"))
        .card_in_hand(P0, grow("g3"))
        .build();
    let (danny, bears, giant) = (
        bf(&s, P0, &DANNY_PINK),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
    );
    let s = cast_named(&s, P0, "g1", vec![obj(bears)]);
    assert_eq!(hand_size(&s, P0), 3, "g2, g3 and a card");
    let again = cast_named(&s, P0, "g2", vec![obj(bears)]);
    assert_eq!(hand_size(&again, P0), 2, "not the first time this turn");
    let other = cast_named(&s, P0, "g2", vec![obj(danny)]);
    assert_eq!(hand_size(&other, P0), 3, "each creature has its own");
    let theirs = cast_named(&s, P0, "g2", vec![obj(giant)]);
    assert_eq!((hand_size(&theirs, P0), hand_size(&theirs, P1)), (2, 0));
}

#[test]
fn danny_pink_mentors_a_smaller_attacker() {
    let s = game().battlefield(P0, &[DANNY_PINK, GRIZZLY_BEARS]).build();
    let (danny, bears) = (bf(&s, P0, &DANNY_PINK), bf(&s, P0, &GRIZZLY_BEARS));
    let s = attack(&to_declare_attackers(&s), P0, &[danny, bears], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn the_eleventh_hour_finds_a_doctor() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_ELEVENTH_HOUR])
        .library(P0, &[FOREST, THE_NINTH_DOCTOR, SHOCK])
        .build();
    let s = cast_it(&s, P0, &THE_ELEVENTH_HOUR, vec![]);
    let doctor = find_in_library(&s, P0, &THE_NINTH_DOCTOR).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![forest],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![doctor]);
    assert!(s.find_in_hand(P0, &THE_NINTH_DOCTOR).is_some());
}

/// The Eleventh Hour as its chapter after `lore` counters resolves (its
/// targets, if any, still to choose).
fn eleventh_hour_after(lore: u32, scenario: Scenario) -> GameState {
    let mut scenario = scenario
        .turn(2)
        .step(Step::Upkeep)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .battlefield(P0, &[THE_ELEVENTH_HOUR]);
    if lore > 1 {
        scenario = scenario.counters(P0, &THE_ELEVENTH_HOUR, CounterKind::lore(), lore - 1);
    }
    advance_until(&scenario.build(), |s| {
        s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
    })
}

#[test]
fn the_eleventh_hour_makes_a_human_that_helps_doctors() {
    let s = eleventh_hour_after(
        1,
        Scenario::new()
            .hand(P0, &[THE_NINTH_DOCTOR, HILL_GIANT])
            .battlefield(P0, &[ISLAND, MOUNTAIN]),
    );
    let s = settle(&s);
    let human = all_named(&s, P0, "Human");
    assert_eq!((human.len(), all_named(&s, P0, "Food").len()), (1, 1));
    assert_eq!(pt(&s, human[0]), (1, 1));
    // {1}{U}{R} for {U}{R}.
    let lands = [bf(&s, P0, &ISLAND), bf(&s, P0, &MOUNTAIN)];
    let s = cast(&s, P0, &THE_NINTH_DOCTOR, vec![], Payment::tap(&lands));
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn the_eleventh_hour_makes_prisoner_zero() {
    for copied in [ISAMARU_HOUND_OF_KONDA, ORNITHOPTER] {
        let s = eleventh_hour_after(
            2,
            Scenario::new().battlefield(P1, &[copied.clone(), GRIZZLY_BEARS]),
        );
        let target = bf(&s, P1, &copied);
        let s = settle(&choose_targets(&s, P0, vec![obj(target)]));
        let zero = all_named(&s, P0, "Prisoner Zero")[0];
        let c = s.characteristics(zero).unwrap();
        assert!(c.supertypes.contains(&Supertype::Legendary));
        assert_eq!(c.subtypes, ["Alien"]);
        assert_eq!(c.types.contains(&CardType::Artifact), copied == ORNITHOPTER);
        assert!(c.types.contains(&CardType::Creature));
        assert!(
            s.find_on_battlefield(P0, &THE_ELEVENTH_HOUR).is_none(),
            "sacrificed after III"
        );
    }
}

#[test]
fn five_hundred_year_diary_counts_clues() {
    let s = game()
        .hand(P0, &[FIVE_HUNDRED_YEAR_DIARY])
        .permanent(P1, clue_permanent())
        .build();
    let s = cast_it(&s, P0, &FIVE_HUNDRED_YEAR_DIARY, vec![]);
    assert!(
        s.object(bf(&s, P0, &FIVE_HUNDRED_YEAR_DIARY))
            .unwrap()
            .tapped
    );

    let s = Scenario::new()
        .unknown_library(P0, 3)
        .battlefield(P0, &[FIVE_HUNDRED_YEAR_DIARY, FOREST, FOREST])
        .permanent(P0, clue_permanent())
        .permanent(P1, clue_permanent())
        .build();
    let diary = bf(&s, P0, &FIVE_HUNDRED_YEAR_DIARY);
    let i = s
        .abilities_of(diary)
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let made = activate(&s, P0, diary, i, vec![], Payment::default()).unwrap();
    assert_eq!(
        made.player(P0).mana_pool.total(),
        2,
        "itself and the other Clue"
    );
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let i = ability_index(&s, diary, "Draw a card");
    let s = settle(&activate(&s, P0, diary, i, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.find_in_graveyard(P0, &FIVE_HUNDRED_YEAR_DIARY).is_some());
}

#[test]
fn flatline_shrinks_the_opponents_creatures_there_now() {
    let latecomer =
        CardDefinition::creature(OracleId::new("late"), "Latecomer", "{0}", &["Bear"], 2, 2)
            .with_keywords(&[Keyword::Flash]);
    let s = game()
        .hand(P0, &[FLATLINE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(P1, latecomer)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = cast_it(&s, P0, &FLATLINE, vec![]);
    assert_eq!(pt(&s, giant), (1, 2));
    assert_eq!(pt(&s, bears), (2, 2));
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Latecomer", vec![]);
    let late = s.find_on_battlefield_named(P1, "Latecomer").unwrap();
    assert_eq!(pt(&s, late), (2, 2));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert_eq!(pt(&s, giant), (4, 4));
}

/// The Flood of Mars attacks and its trigger resolves on `target` of P1's.
fn flooded(target: &OracleId) -> (GameState, ObjectId) {
    let s = game()
        .battlefield(P0, &[THE_FLOOD_OF_MARS])
        .battlefield(P1, &[HILL_GIANT, FOREST, SOL_RING, DRYAD_ARBOR])
        .build();
    let (flood, target) = (bf(&s, P0, &THE_FLOOD_OF_MARS), bf(&s, P1, target));
    let s = attack(&to_declare_attackers(&s), P0, &[flood], P1);
    for no in [flood, bf(&s, P1, &SOL_RING)] {
        let bad = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(no)],
        };
        assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    }
    let s = settle(&choose_targets(&s, P0, vec![obj(target)]));
    let flood = CounterKind::Named("flood".into());
    assert_eq!(s.object(target).unwrap().counter(&flood), 1);
    (s, target)
}

#[test]
fn the_flood_of_mars_turns_a_creature_into_a_copy() {
    let (s, giant) = flooded(&HILL_GIANT);
    let c = s.characteristics(giant).unwrap();
    assert_eq!(c.name, "The Flood of Mars");
    assert!(c.subtypes.contains(&"Zombie".to_string()));
    assert!(!c.subtypes.contains(&"Island".to_string()));
    // For good.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert_eq!(s.characteristics(giant).unwrap().name, "The Flood of Mars");
}

#[test]
fn the_flood_of_mars_turns_a_land_into_an_island_too() {
    let (s, forest) = flooded(&FOREST);
    let c = s.characteristics(forest).unwrap();
    assert_eq!(c.name, "Forest");
    assert!(
        ["Forest", "Island"]
            .iter()
            .all(|t| c.subtypes.contains(&t.to_string()))
    );
}

#[test]
fn the_flood_of_mars_makes_a_creature_land_a_copy_only() {
    let (s, arbor) = flooded(&DRYAD_ARBOR);
    let c = s.characteristics(arbor).unwrap();
    assert_eq!(c.name, "The Flood of Mars");
    assert_eq!(c.types, [CardType::Creature]);
    assert!(!c.subtypes.contains(&"Island".to_string()));
}

#[test]
fn the_flood_of_mars_islandwalks_past_the_island_it_made() {
    let (s, _) = flooded(&FOREST);
    let giant = bf(&s, P1, &HILL_GIANT);
    let flood = bf(&s, P0, &THE_FLOOD_OF_MARS);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, flood)]).is_err());
}

#[test]
fn hunted_by_the_family_asks_for_each_creature() {
    let s = game()
        .hand(P0, &[HUNTED_BY_THE_FAMILY])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL, ORNITHOPTER, HILL_GIANT])
        .build();
    let (elves, angel, thopter, giant) = (
        bf(&s, P0, &LLANOWAR_ELVES),
        bf(&s, P1, &SERRA_ANGEL),
        bf(&s, P1, &ORNITHOPTER),
        bf(&s, P1, &HILL_GIANT),
    );
    assert!(
        try_cast(
            &s,
            P0,
            &HUNTED_BY_THE_FAMILY,
            vec![obj(elves)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_it(
        &s,
        P0,
        &HUNTED_BY_THE_FAMILY,
        vec![obj(angel), obj(thopter)],
    );
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    let s = option(&s, P1, 1);
    assert_eq!(
        all_named(&s, P0, "Serra Angel").len(),
        1,
        "before the next choice"
    );
    let s = option(&s, P1, 0);
    let c = s.characteristics(thopter).unwrap();
    assert_eq!(c.types, [CardType::Creature]);
    assert_eq!(c.subtypes, ["Human"]);
    assert_eq!(c.colors, [Color::White]);
    assert_eq!(pt(&s, thopter), (1, 1));
    assert!(!s.has_keyword(thopter, Keyword::Flying));
    assert_eq!(pt(&s, angel), (4, 4));
    assert_eq!(pt(&s, giant), (3, 3));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert_eq!(pt(&s, thopter), (1, 1), "no duration");
}

#[test]
fn hunted_by_the_family_may_have_no_targets() {
    let s = game().hand(P0, &[HUNTED_BY_THE_FAMILY]).build();
    let s = cast_it(&s, P0, &HUNTED_BY_THE_FAMILY, vec![]);
    assert!(s.pending.is_none());
}

/// P1's Shock aimed at P0's `target`, with K-9 as `scenario` has it: whether
/// a ward payment was asked for.
fn shocked_into_ward(scenario: Scenario, target: &OracleId) -> bool {
    let s = scenario
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let target = bf(&s, P0, target);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![obj(target)],
        Payment::from_pool(),
    ));
    matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::PayCost { .. },
            ..
        })
    )
}

#[test]
fn k_9_mark_i_wards_other_legends_while_untapped() {
    let others = [ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS];
    let up = || {
        Scenario::new()
            .battlefield(P0, &others)
            .battlefield(P0, &[K_9_MARK_I])
    };
    assert!(shocked_into_ward(up(), &ISAMARU_HOUND_OF_KONDA));
    assert!(!shocked_into_ward(up(), &GRIZZLY_BEARS));
    assert!(!shocked_into_ward(up(), &K_9_MARK_I));
    let down = Scenario::new()
        .battlefield(P0, &others)
        .battlefield_tapped(P0, &[K_9_MARK_I]);
    assert!(!shocked_into_ward(down, &ISAMARU_HOUND_OF_KONDA));
}

#[test]
fn k_9_mark_i_gets_a_legend_through() {
    let s = game()
        .battlefield(P0, &[K_9_MARK_I, ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (dog, bears, giant) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
    );
    assert!(use_ability(&s, P0, &K_9_MARK_I, "Affirmative", vec![obj(bears)]).is_err());
    let s = settle(&use_ability(&s, P0, &K_9_MARK_I, "Affirmative", vec![obj(dog)]).unwrap());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[dog, bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, dog)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
}

#[test]
fn martha_jones_investigates_and_slips_past() {
    let s = game().hand(P0, &[MARTHA_JONES]).build();
    let s = cast_it(&s, P0, &MARTHA_JONES, vec![]);
    assert_eq!(all_named(&s, P0, "Clue").len(), 1);

    let s = game()
        .battlefield(P0, &[MARTHA_JONES, GRIZZLY_BEARS])
        .permanent(P0, clue_permanent())
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (martha, bears, giant) = (
        bf(&s, P0, &MARTHA_JONES),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
    );
    let clue = s.find_on_battlefield_named(P0, "Test Clue").unwrap();
    let s = activate(&s, P0, clue, 0, vec![], Payment::default()).unwrap();
    let bad = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(martha)],
    };
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err(), "other target");
    for with in [true, false] {
        let targets = if with { vec![obj(bears)] } else { vec![] };
        let s = settle(&choose_targets(&s, P0, targets));
        let s = attack(&to_declare_attackers(&s), P0, &[martha, bears], P1);
        let s = to_declare_blockers(&s);
        assert!(try_declare_blocks(&s, P1, &[(giant, martha)]).is_err());
        assert_eq!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err(), with);
    }
}

#[test]
fn nanogene_conversion_copies_onto_everyone_until_end_of_turn() {
    let s = game()
        .hand(P0, &[NANOGENE_CONVERSION])
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let (dog, angel, giant) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P0, &SERRA_ANGEL),
        bf(&s, P1, &HILL_GIANT),
    );
    assert!(
        try_cast(
            &s,
            P0,
            &NANOGENE_CONVERSION,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_it(&s, P0, &NANOGENE_CONVERSION, vec![obj(dog)]);
    for (id, size) in [(angel, (2, 2)), (giant, (3, 3))] {
        let c = s.characteristics(id).unwrap();
        assert_eq!(c.name, "Isamaru, Hound of Konda");
        assert!(!c.supertypes.contains(&Supertype::Legendary));
        assert_eq!(pt(&s, id), size);
    }
    assert!(
        s.characteristics(dog)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert_eq!(s.characteristics(giant).unwrap().name, "Hill Giant");
}

#[test]
fn nardole_makes_mana_for_noncreature_spells() {
    let s = Scenario::new()
        .hand(P0, &[COUNSEL_OF_THE_SORATAMI, ORNITHOPTER, LOOTER_IL_KOR])
        .unknown_library(P0, 5)
        .battlefield(P0, &[NARDOLE_RESOURCEFUL_CYBORG])
        .counters(
            P0,
            &NARDOLE_RESOURCEFUL_CYBORG,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .counters(P0, &NARDOLE_RESOURCEFUL_CYBORG, CounterKind::time(), 1)
        .build();
    let nardole = bf(&s, P0, &NARDOLE_RESOURCEFUL_CYBORG);
    let s = activate(&s, P0, nardole, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    assert!(try_cast(&s, P0, &LOOTER_IL_KOR, vec![], Payment::from_pool()).is_err());
    let s = cast_it(&s, P0, &COUNSEL_OF_THE_SORATAMI, vec![]);
    assert_eq!(hand_size(&s, P0), 4);
}

#[test]
fn nardole_undying() {
    let s = game()
        .hand(P0, &[MURDER, MURDER])
        .battlefield(P0, &[NARDOLE_RESOURCEFUL_CYBORG])
        .build();
    let nardole = bf(&s, P0, &NARDOLE_RESOURCEFUL_CYBORG);
    let s = cast_it(&s, P0, &MURDER, vec![obj(nardole)]);
    let nardole = bf(&s, P0, &NARDOLE_RESOURCEFUL_CYBORG);
    assert_eq!(pt(&s, nardole), (2, 3));
    let s = cast_it(&s, P0, &MURDER, vec![obj(nardole)]);
    assert!(
        s.find_in_graveyard(P0, &NARDOLE_RESOURCEFUL_CYBORG)
            .is_some()
    );
}

/// Nyssa attacks, with two artifacts to sacrifice.
fn nyssa_attacks() -> (GameState, Vec<ObjectId>, Vec<ObjectId>) {
    let s = game()
        .battlefield(P0, &[NYSSA_OF_TRAKEN, SOL_RING, MIND_STONE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .card_in_hand(P1, kill())
        .build();
    let artifacts = vec![bf(&s, P0, &SOL_RING), bf(&s, P0, &MIND_STONE)];
    let theirs = [HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL]
        .iter()
        .map(|c| bf(&s, P1, c))
        .collect();
    let nyssa = bf(&s, P0, &NYSSA_OF_TRAKEN);
    let s = attack(&to_declare_attackers(&s), P0, &[nyssa], P1);
    (resolve_top(&s), artifacts, theirs)
}

#[test]
fn nyssa_of_traken_sacrifices_artifacts_to_tap_and_draw() {
    let (s, artifacts, theirs) = nyssa_attacks();
    let s = choose(&s, P0, artifacts);
    let three = GameAction::ChooseTargets {
        player: P0,
        targets: theirs.iter().map(|c| obj(*c)).collect(),
    };
    assert!(apply(&s, three, &ApplyFlags::NONE).is_err(), "up to two");
    // Fewer targets draw as many cards (ruling).
    let s = settle(&choose_targets(&s, P0, vec![obj(theirs[0])]));
    assert!(s.object(theirs[0]).unwrap().tapped);
    assert!(!s.object(theirs[1]).unwrap().tapped);
    assert_eq!(hand_size(&s, P0), 2);
}

#[test]
fn nyssa_of_traken_draws_with_no_target_but_not_with_an_illegal_one() {
    let (s, artifacts, theirs) = nyssa_attacks();
    let one = choose(&s, P0, vec![artifacts[0]]);
    let none = settle(&choose_targets(&one, P0, vec![]));
    assert_eq!(hand_size(&none, P0), 1);
    let s = choose_targets(&one, P0, vec![obj(theirs[0])]);
    let s = cast_named(
        &act(&s, GameAction::pass(P0)),
        P1,
        "kill",
        vec![obj(theirs[0])],
    );
    assert_eq!(hand_size(&s, P0), 0, "all its targets are illegal");
}

#[test]
fn nyssa_of_traken_may_sacrifice_nothing() {
    let (s, _, _) = nyssa_attacks();
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(hand_size(&s, P0), 0);
}

#[test]
fn quantum_misalignment_copies_and_rebounds() {
    let s = game()
        .hand(P0, &[QUANTUM_MISALIGNMENT])
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (dog, theirs) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P1, &GRIZZLY_BEARS),
    );
    assert!(
        try_cast(
            &s,
            P0,
            &QUANTUM_MISALIGNMENT,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_it(&s, P0, &QUANTUM_MISALIGNMENT, vec![obj(dog)]);
    let dogs = all_named(&s, P0, "Isamaru, Hound of Konda");
    assert_eq!(dogs.len(), 2, "one isn't legendary");
    let token = *dogs.iter().find(|d| **d != dog).unwrap();
    assert!(
        !s.characteristics(token)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    // Rebound: in exile, to cast at the next upkeep.
    let card = exiled(&s, &QUANTUM_MISALIGNMENT);
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let s = settle(&cast_from(&s, P0, card, vec![obj(dog)], free()).unwrap());
    assert_eq!(all_named(&s, P0, "Isamaru, Hound of Konda").len(), 3);
}

#[test]
fn renegade_silent_goads_grows_and_phases_out() {
    let s = game()
        .battlefield(P0, &[RENEGADE_SILENT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (silent, bears, giant) = (
        bf(&s, P0, &RENEGADE_SILENT),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::End);
    let bad = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bears)],
    };
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    let s = settle(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(s.goaders(giant), [P0]);
    assert!(
        s.find_on_battlefield(P0, &RENEGADE_SILENT).is_none(),
        "phased out"
    );
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.active_player, P1);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "goaded");
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(bf(&s, P0, &RENEGADE_SILENT), silent);
    assert_eq!(pt(&s, silent), (4, 4));
}

#[test]
fn renegade_silent_without_a_target_still_phases_out() {
    let s = game().battlefield(P0, &[RENEGADE_SILENT]).build();
    let silent = bf(&s, P0, &RENEGADE_SILENT);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &RENEGADE_SILENT).is_none());
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(pt(&s, silent), (4, 4));
}

#[test]
fn reverse_the_polarity_counters_all_other_spells() {
    let s = game()
        .hand(P0, &[SHOCK, SHOCK, REVERSE_THE_POLARITY])
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = cast_mode(
        &s,
        P0,
        &REVERSE_THE_POLARITY,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

#[test]
fn reverse_the_polarity_switches_until_end_of_turn() {
    let s = game()
        .hand(P0, &[REVERSE_THE_POLARITY])
        .battlefield(P0, &[ORNITHOPTER, DANNY_PINK])
        .battlefield(P1, &[DANNY_PINK])
        .build();
    let (thopter, mine, theirs) = (
        bf(&s, P0, &ORNITHOPTER),
        bf(&s, P0, &DANNY_PINK),
        bf(&s, P1, &DANNY_PINK),
    );
    let s = settle(&cast_mode(
        &s,
        P0,
        &REVERSE_THE_POLARITY,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some() || pt(&s, thopter) == (2, 0));
    assert_eq!((pt(&s, mine), pt(&s, theirs)), ((3, 4), (3, 4)));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert_eq!(pt(&s, mine), (4, 3));
}

#[test]
fn reverse_the_polarity_makes_creatures_unblockable() {
    let s = game()
        .hand(P0, &[REVERSE_THE_POLARITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = settle(&cast_mode(
        &s,
        P0,
        &REVERSE_THE_POLARITY,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

#[test]
fn star_whale_wards_your_other_creatures() {
    let board = || Scenario::new().battlefield(P0, &[STAR_WHALE, GRIZZLY_BEARS]);
    assert!(shocked_into_ward(board(), &GRIZZLY_BEARS));
    assert!(!shocked_into_ward(board(), &STAR_WHALE));
}

#[test]
fn star_whale_suspends() {
    let s = game().hand(P0, &[STAR_WHALE]).build();
    let whale = s.find_in_hand(P0, &STAR_WHALE).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, whale)
            .payment(Payment::from_pool())
            .build(),
    );
    let whale = exiled(&s, &STAR_WHALE);
    assert_eq!(time_on(&s, whale), 6);
    let s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
    assert_eq!(time_on(&s, whale), 5);
}

#[test]
fn start_the_tardis_surveils_then_draws() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[START_THE_TARDIS, FOREST, SOL_RING])
        .library(P0, &[SHOCK, OPT, ORNITHOPTER, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = cast_it(&s, P0, &START_THE_TARDIS, vec![]);
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &OPT).is_some());
    // Jump-start, discarding the Forest.
    let card = s.find_in_graveyard(P0, &START_THE_TARDIS).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let jump = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &FOREST).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = settle(&cast_from(&s, P0, card, vec![], jump).unwrap());
    let s = keep_all(&s);
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
    exiled(&s, &START_THE_TARDIS);
}

#[test]
fn surge_of_brilliance_counts_spells_from_elsewhere() {
    let s = game()
        .hand(P0, &[SURGE_OF_BRILLIANCE, SHOCK])
        .graveyard(P0, &[THINK_TWICE])
        .build();
    let none = cast_it(&s, P0, &SURGE_OF_BRILLIANCE, vec![]);
    assert_eq!(hand_size(&none, P0), 1, "cast from your hand itself");
    let s = cast_it(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let twice = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = settle(&cast_from(&s, P0, twice, vec![], flashback).unwrap());
    let s = cast_it(&s, P0, &SURGE_OF_BRILLIANCE, vec![]);
    assert_eq!(
        hand_size(&s, P0),
        2,
        "one for Think Twice's draw, one for Think Twice"
    );
}

#[test]
fn surge_of_brilliance_counts_itself_from_exile() {
    let s = game()
        .hand(P0, &[SURGE_OF_BRILLIANCE])
        .battlefield(P0, &[ISLAND, ISLAND])
        .build();
    let card = s.find_in_hand(P0, &SURGE_OF_BRILLIANCE).unwrap();
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::from_pool(),
        },
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority == Some(P0));
    let card = exiled(&s, &SURGE_OF_BRILLIANCE);
    let lands = s.find_all_on_battlefield(P0, &ISLAND);
    let foretold = Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(&lands)
    };
    let s = settle(&cast_from(&s, P0, card, vec![], foretold).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn time_beetle_time_travels_when_it_connects() {
    let s = game()
        .battlefield(P0, &[TIME_BEETLE, ORNITHOPTER])
        .counters(P0, &ORNITHOPTER, CounterKind::time(), 2)
        .battlefield(P1, &[GRIZZLY_BEARS, MEMNITE])
        .build();
    let (beetle, thopter) = (bf(&s, P0, &TIME_BEETLE), bf(&s, P0, &ORNITHOPTER));
    let hit = settle(&hit_unblocked(&s, beetle));
    let hit = choose(&hit, P0, vec![]);
    let hit = settle(&choose(&hit, P0, vec![thopter]));
    assert_eq!(time_on(&hit, thopter), 1);
    // Skulk.
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[beetle], P1));
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &GRIZZLY_BEARS), beetle)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &MEMNITE), beetle)]).is_ok());
}

#[test]
fn time_lord_regeneration_brings_the_next_time_lord() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TIME_LORD_REGENERATION, MURDER])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                THE_EIGHTH_DOCTOR,
                OPT,
                OPT,
                OPT,
                SHOCK,
            ],
        )
        .battlefield(P0, &[THE_NINTH_DOCTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[THE_NINTH_DOCTOR])
        .build();
    let doctor = bf(&s, P0, &THE_NINTH_DOCTOR);
    for no in [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &THE_NINTH_DOCTOR)] {
        assert!(
            try_cast(
                &s,
                P0,
                &TIME_LORD_REGENERATION,
                vec![obj(no)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = cast_it(&s, P0, &TIME_LORD_REGENERATION, vec![obj(doctor)]);
    let s = cast_it(&s, P0, &MURDER, vec![obj(doctor)]);
    assert!(s.find_on_battlefield(P0, &THE_EIGHTH_DOCTOR).is_some());
    // The Eighth Doctor milled three; the rest went to the bottom.
    let library = &s.player(P0).library;
    assert_eq!(find_in_library(&s, P0, &SHOCK), Some(library[0]));
    assert_eq!(library.len(), 3);
}

#[test]
fn traverse_eternity_counts_historic_permanents_you_control() {
    // Historic: Isamaru (1), Sol Ring (1), The Eleventh Hour (4); not
    // Serra Angel (5) nor the opponent's Prisoner.
    let s = game()
        .hand(P0, &[TRAVERSE_ETERNITY])
        .battlefield(
            P0,
            &[
                ISAMARU_HOUND_OF_KONDA,
                SERRA_ANGEL,
                SOL_RING,
                THE_ELEVENTH_HOUR,
            ],
        )
        .battlefield(P1, &[STAR_WHALE, WURMCOIL_ENGINE])
        .build();
    let s = cast_it(&s, P0, &TRAVERSE_ETERNITY, vec![]);
    assert_eq!(hand_size(&s, P0), 4);
    let s = game()
        .hand(P0, &[TRAVERSE_ETERNITY])
        .battlefield(P0, &[SERRA_ANGEL])
        .build();
    let s = cast_it(&s, P0, &TRAVERSE_ETERNITY, vec![]);
    assert_eq!(hand_size(&s, P0), 0);
}

#[test]
fn twice_upon_a_time_needs_two_doctors() {
    let card = &TWICE_UPON_A_TIME_UNLIKELY_MEETING;
    let one = game()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[THE_NINTH_DOCTOR])
        .battlefield(P1, &[THE_EIGHTH_DOCTOR])
        .build();
    assert!(try_cast(&one, P0, card, vec![], Payment::from_pool()).is_err());
    let two = game()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[THE_NINTH_DOCTOR, THE_EIGHTH_DOCTOR])
        .build();
    let s = cast_it(&two, P0, card, vec![]);
    let spent = exiled(&s, card);
    assert_eq!(s.object(spent).unwrap().on_adventure, None);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0);
}

#[test]
fn unlikely_meeting_finds_a_doctor_then_the_sorcery_may_be_cast() {
    let card = &TWICE_UPON_A_TIME_UNLIKELY_MEETING;
    let s = plenty(Scenario::new(), P0)
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[THE_NINTH_DOCTOR])
        .library(P0, &[FOREST, THE_EIGHTH_DOCTOR, SHOCK])
        .build();
    let id = s.find_in_hand(P0, card).unwrap();
    let s = settle(&cast_adventure(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    let doctor = find_in_library(&s, P0, &THE_EIGHTH_DOCTOR).unwrap();
    let s = settle(&choose(&s, P0, vec![doctor]));
    let waiting = exiled(&s, card);
    assert!(
        cast_from(&s, P0, waiting, vec![], Payment::from_pool()).is_err(),
        "one Doctor"
    );
    let s = cast_it(&s, P0, &THE_EIGHTH_DOCTOR, vec![]);
    let s = if s.pending.is_some() {
        act(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 0,
            },
        )
    } else {
        s
    };
    let s = settle(&s);
    assert!(cast_from(&s, P0, waiting, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn wibbly_wobbly_timey_wimey_travels_then_draws() {
    let s = game()
        .hand(P0, &[WIBBLY_WOBBLY_TIMEY_WIMEY])
        .battlefield(P0, &[ORNITHOPTER])
        .counters(P0, &ORNITHOPTER, CounterKind::time(), 2)
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = cast_it(&s, P0, &WIBBLY_WOBBLY_TIMEY_WIMEY, vec![]);
    assert_eq!(hand_size(&s, P0), 0);
    let s = settle(&choose(&s, P0, vec![thopter]));
    assert_eq!((time_on(&s, thopter), hand_size(&s, P0)), (3, 1));
}

#[test]
fn zygon_infiltrator_copies_while_its_double_is_tapped() {
    let s = game()
        .hand(P0, &[TWIDDLE])
        .battlefield(P0, &[ZYGON_INFILTRATOR])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let (zygon, angel) = (bf(&s, P0, &ZYGON_INFILTRATOR), bf(&s, P1, &SERRA_ANGEL));
    assert!(use_ability(&s, P0, &ZYGON_INFILTRATOR, "Body-print", vec![obj(zygon)]).is_err());
    let s =
        settle(&use_ability(&s, P0, &ZYGON_INFILTRATOR, "Body-print", vec![obj(angel)]).unwrap());
    assert_eq!(s.characteristics(zygon).unwrap().name, "Serra Angel");
    assert!(s.object(angel).unwrap().tapped);
    // P1's next untap step removes the stun counter; the one after untaps it.
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.characteristics(zygon).unwrap().name, "Serra Angel");
    let s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
    assert!(!s.object(angel).unwrap().tapped);
    assert_eq!(s.characteristics(zygon).unwrap().name, "Zygon Infiltrator");
}

#[test]
fn zygon_infiltrator_reverts_when_its_double_leaves() {
    let s = game()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[ZYGON_INFILTRATOR])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .build();
    let (zygon, angel) = (bf(&s, P0, &ZYGON_INFILTRATOR), bf(&s, P1, &SERRA_ANGEL));
    let s =
        settle(&use_ability(&s, P0, &ZYGON_INFILTRATOR, "Body-print", vec![obj(angel)]).unwrap());
    assert_eq!(
        s.characteristics(zygon).unwrap().name,
        "Serra Angel",
        "tapped already"
    );
    let s = cast_it(&s, P0, &MURDER, vec![obj(angel)]);
    assert_eq!(s.characteristics(zygon).unwrap().name, "Zygon Infiltrator");
}

#[test]
fn osgood_brings_a_double() {
    let s = game().hand(P0, &[OSGOOD_OPERATION_DOUBLE]).build();
    let s = cast(
        &s,
        P0,
        &OSGOOD_OPERATION_DOUBLE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let token = all_named(&s, P0, "Osgood, Operation Double");
    assert_eq!(token.len(), 1, "before the spell resolves");
    let c = s.characteristics(token[0]).unwrap();
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert_eq!(pt(&s, token[0]), (2, 2));
    let s = settle(&s);
    assert_eq!(all_named(&s, P0, "Osgood, Operation Double").len(), 2);
}

#[test]
fn osgood_makes_mana_for_artifacts() {
    let s = Scenario::new()
        .unknown_library(P0, 3)
        .hand(P0, &[SOL_RING])
        .battlefield(P0, &[OSGOOD_OPERATION_DOUBLE])
        .permanent(
            P0,
            CardDefinition::artifact(OracleId::new("a"), "Artifact Button", "{0}").with_ability(
                Ability::activated(
                    vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                    vec![],
                    Effect::draw(1),
                )
                .with_text("{1}: Draw a card."),
            ),
        )
        .permanent(
            P0,
            CardDefinition::enchantment(OracleId::new("e"), "Enchanted Button", "{0}")
                .with_ability(
                    Ability::activated(
                        vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                        vec![],
                        Effect::draw(1),
                    )
                    .with_text("{1}: Draw a card."),
                ),
        )
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("x"), "Sorcery", "{1}")
                .spell(vec![], Effect::draw(1)),
        )
        .build();
    let osgood = bf(&s, P0, &OSGOOD_OPERATION_DOUBLE);
    let i = s
        .abilities_of(osgood)
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let s = activate(&s, P0, osgood, i, vec![], Payment::default()).unwrap();
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_ok());
    let sorcery = s.find_in_hand_named(P0, "Sorcery").unwrap();
    assert!(cast_from(&s, P0, sorcery, vec![], Payment::from_pool()).is_err());
    let artifact = s.find_on_battlefield_named(P0, "Artifact Button").unwrap();
    let enchantment = s.find_on_battlefield_named(P0, "Enchanted Button").unwrap();
    assert!(activate(&s, P0, artifact, 0, vec![], Payment::from_pool()).is_ok());
    assert!(activate(&s, P0, enchantment, 0, vec![], Payment::from_pool()).is_err());
}

#[test]
fn osgood_investigates_for_spells_from_elsewhere() {
    let s = game()
        .hand(P0, &[SHOCK])
        .graveyard(P0, &[THINK_TWICE])
        .battlefield(P0, &[OSGOOD_OPERATION_DOUBLE])
        .build();
    let s = cast_it(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(all_named(&s, P0, "Clue").len(), 0);
    let twice = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = settle(&cast_from(&s, P0, twice, vec![], flashback).unwrap());
    assert_eq!(all_named(&s, P0, "Clue").len(), 1);
}

#[test]
fn osgood_countered_still_brings_the_double() {
    let s = game()
        .hand(P0, &[OSGOOD_OPERATION_DOUBLE, COUNTERSPELL])
        .build();
    let s = cast(
        &s,
        P0,
        &OSGOOD_OPERATION_DOUBLE,
        vec![],
        Payment::from_pool(),
    );
    let spell = s.stack[0].source_object();
    let s = cast_it(&s, P0, &COUNTERSPELL, vec![obj(spell)]);
    assert!(s.find_in_graveyard(P0, &OSGOOD_OPERATION_DOUBLE).is_some());
    assert_eq!(all_named(&s, P0, "Osgood, Operation Double").len(), 1);
}

#[test]
fn hunted_by_the_family_skips_a_creature_that_left() {
    let s = game()
        .hand(P0, &[HUNTED_BY_THE_FAMILY])
        .card_in_hand(P0, kill())
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let (angel, giant) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &HILL_GIANT));
    let targets = vec![obj(angel), obj(giant)];
    let s = cast(&s, P0, &HUNTED_BY_THE_FAMILY, targets, Payment::from_pool());
    let s = cast_named(&s, P0, "kill", vec![obj(angel)]);
    let s = settle(&option(&s, P1, 1));
    assert!(s.pending.is_none(), "asked for the Hill Giant only");
    assert_eq!(all_named(&s, P0, "Hill Giant").len(), 1);
    assert!(all_named(&s, P0, "Serra Angel").is_empty());
}

/// A Hill Giant that's a copy of The Flood of Mars attacks and dies with its
/// trigger on the stack: "this creature" is as it last existed (608.2h), not
/// the Hill Giant card.
#[test]
fn the_flood_of_mars_copied_as_it_last_existed() {
    let become_flood = CardDefinition::sorcery(OracleId::new("test-flood"), "Flooding", "{0}")
        .spell(
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: Default::default(),
                keep_this_ability: false,
                until_end_of_turn: false,
            },
        );
    let s = game()
        .card_in_hand(P0, become_flood)
        .card_in_hand(P0, kill())
        .battlefield(P0, &[HILL_GIANT, THE_FLOOD_OF_MARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let (giant, flood, angel) = (
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &THE_FLOOD_OF_MARS),
        bf(&s, P1, &SERRA_ANGEL),
    );
    let s = cast_named(&s, P0, "Flooding", vec![obj(giant), obj(flood)]);
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let s = cast_named(&s, P0, "kill", vec![obj(giant)]);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(s.characteristics(angel).unwrap().name, "The Flood of Mars");
}

/// A copy with vanishing 3, unless the creature copied has vanishing: then
/// it's that creature's.
#[test]
fn flesh_duplicate_copies_with_vanishing() {
    let of = |card: &OracleId| {
        let s = game()
            .hand(P0, &[FLESH_DUPLICATE])
            .battlefield(P1, std::slice::from_ref(card))
            .build();
        let original = bf(&s, P1, card);
        let s = cast_it(&s, P0, &FLESH_DUPLICATE, vec![]);
        settle(&choose(&s, P0, vec![original]))
    };
    let s = of(&HILL_GIANT);
    let copy = all_named(&s, P0, "Hill Giant")[0];
    assert_eq!((pt(&s, copy), time_on(&s, copy)), ((3, 3), 3));
    // Its upkeeps remove the counters, then it's sacrificed.
    let mut s = s;
    for left in [2, 1] {
        s = advance_until(&s, |s| s.turn.active_player == P1);
        s = settle(&to_upkeep_trigger(&s));
        assert_eq!(time_on(&s, copy), left);
    }
    s = advance_until(&s, |s| s.turn.active_player == P1);
    s = settle(&to_upkeep_trigger(&s));
    assert!(s.find_in_graveyard(P0, &FLESH_DUPLICATE).is_some());
    // Aven Riftwatcher has vanishing 3 of its own: only one instance.
    let s = of(&AVEN_RIFTWATCHER);
    let copy = all_named(&s, P0, "Aven Riftwatcher")[0];
    assert_eq!(time_on(&s, copy), 3);
    assert_eq!(s.player(P0).life, 22, "the copy's own enters trigger");
}

/// Copying nothing, it's a 0/0.
#[test]
fn flesh_duplicate_may_copy_nothing() {
    let s = game()
        .hand(P0, &[FLESH_DUPLICATE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = cast_it(&s, P0, &FLESH_DUPLICATE, vec![]);
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_in_graveyard(P0, &FLESH_DUPLICATE).is_some());
}

/// Cyber Conversion: a 2/2 Cyberman artifact creature with no name or
/// abilities; a double-faced permanent can't be turned face down (ruling).
#[test]
fn cyber_conversion() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CYBER_CONVERSION, CYBER_CONVERSION])
        .battlefield(P1, &[SERRA_ANGEL, DELVER_OF_SECRETS_INSECTILE_ABERRATION])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let delver = bf(&s, P1, &DELVER_OF_SECRETS_INSECTILE_ABERRATION);
    let s = cast_it(&s, P0, &CYBER_CONVERSION, vec![obj(angel)]);
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.types, [CardType::Artifact, CardType::Creature]);
    assert_eq!(c.subtypes, ["Cyberman"]);
    assert!(c.name.is_empty() && !s.has_keyword(angel, Keyword::Flying));
    assert_eq!(pt(&s, angel), (2, 2));
    assert!(s.visible_to(angel, P1), "its controller may look at it");
    let s = cast_it(&s, P0, &CYBER_CONVERSION, vec![obj(delver)]);
    assert!(!s.object(delver).unwrap().face_down);
}

/// Don't Blink: until end of turn, creatures entering from exile, or cast
/// from there, are shuffled into their owners' libraries instead.
#[test]
fn dont_blink() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DONT_BLINK, CLOUDSHIFT, GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast_it(&s, P0, &DONT_BLINK, vec![]);
    let s = cast_it(&s, P0, &CLOUDSHIFT, vec![obj(giant)]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(find_in_library(&s, P0, &HILL_GIANT).is_some());
    let s = cast_it(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Auton Soldier: a copy that isn't legendary, is an artifact too, and has
/// myriad, which triggers and makes nothing with one opponent (ruling).
#[test]
fn auton_soldier() {
    let s = game()
        .hand(P0, &[AUTON_SOLDIER])
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA])
        .build();
    let hound = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let s = cast_it(&s, P0, &AUTON_SOLDIER, vec![]);
    let s = settle(&choose(&s, P0, vec![hound]));
    assert!(s.pending.is_none(), "no legend rule");
    let copy = *s.battlefield.last().unwrap();
    let c = s.characteristics(copy).unwrap();
    assert_eq!(c.name, "Isamaru, Hound of Konda");
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert_eq!(c.types, [CardType::Creature, CardType::Artifact]);
    assert_eq!(pt(&s, copy), (2, 2));
    let s = advance_until(&s, |s| {
        s.turn.number > 2 && s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = attack(&to_declare_attackers(&s), P0, &[copy], P1);
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    assert_eq!(s.battlefield.len(), 2);
}
