//! Teenage Mutant Ninja Turtles Eternal (TMC) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn growth(name: &str, n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(n),
        },
    )
}

/// Casts the runtime card with this name from the player's hand.
fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand_named(p, name).unwrap();
    cast_from(s, p, id, targets, Payment::from_pool()).unwrap()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// High Score: one more +1/+1 counter each time, a creature entering with
/// them included, for creatures you control only.
#[test]
fn high_score_adds_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MICHELANGELO_ON_THE_SCENE])
        .battlefield(P0, &[HIGH_SCORE, GRIZZLY_BEARS, FOREST, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, growth("One", 3))
        .card_in_hand(P0, growth("Two", 3))
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_named(&s, P0, "One", vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 4);
    let s = resolve_top(&cast_named(&s, P0, "Two", vec![Target::Object(giant)]));
    assert_eq!(plus_counters(&s, giant), 3);
    let s = play(&s, P0, &MICHELANGELO_ON_THE_SCENE, vec![]);
    let mikey = bf(&s, P0, &MICHELANGELO_ON_THE_SCENE);
    assert_eq!(plus_counters(&s, mikey), 3);
}

/// High Score: a card at your end step if none has more power than your
/// strongest creature (a tie counts); with no creature, nothing.
#[test]
fn high_score_draws_for_the_greatest_power() {
    let drawn = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[HIGH_SCORE])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .unknown_library(P0, 3)
            .build();
        through_end_step(&s).player(P0).hand.len()
    };
    assert_eq!(drawn(&[HILL_GIANT], &[GRIZZLY_BEARS]), 1);
    assert_eq!(drawn(&[GRIZZLY_BEARS], &[GRIZZLY_BEARS]), 1);
    assert_eq!(drawn(&[GRIZZLY_BEARS], &[HILL_GIANT]), 0);
    assert_eq!(drawn(&[], &[]), 0);
}

/// Leatherhead, Iron Gator: two +1/+1 counters on each creature you control
/// when it attacks, itself and those at home included.
#[test]
fn leatherhead_attacks_and_grows_everyone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LEATHERHEAD_IRON_GATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let gator = bf(&s, P0, &LEATHERHEAD_IRON_GATOR);
    let s = resolve_top(&attack(&s, P0, &[gator], P1));
    assert_eq!(pt(&s, gator), (7, 7));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    assert!(s.has_keyword(gator, Keyword::Trample) && s.has_keyword(gator, Keyword::Haste));
}

/// Level Up: a +1/+1 counter as it enters, then the creature doubles its
/// counters when it attacks, and its controller draws at power 10.
#[test]
fn level_up_doubles_counters_and_draws_at_ten_power() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LEVEL_UP])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&play(&s, P0, &LEVEL_UP, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));

    // The Aura is P1's: the ability is the creature's, so P0 draws.
    let hit = |counters: u32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P1, &LEVEL_UP, P0, &GRIZZLY_BEARS)
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, counters)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = resolve_top(&attack(&s, P0, &[bears], P1));
        assert!(s.player(P1).hand.is_empty());
        (plus_counters(&s, bears), s.player(P0).hand.len())
    };
    assert_eq!(hit(0), (0, 0));
    assert_eq!(hit(3), (6, 0), "8 power");
    assert_eq!(hit(4), (8, 1), "10 power");
}

/// Ninja Pizza: a Food at the beginning of your second main phase, and
/// Foods you control make one mana of any color.
#[test]
fn ninja_pizza_bakes_and_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[NINJA_PIZZA])
        .permanent(P1, cards::token(&cards::token_ids::FOOD).unwrap())
        .build();
    assert!(tokens(&s, P0, "Food Token").is_empty());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let food = tokens(&s, P0, "Food Token")[0];
    let i = s
        .abilities_of(food)
        .iter()
        .position(|a| a.is_mana_ability())
        .expect("the granted mana ability");
    let used = activate_for_mana(&s, P0, food, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(used.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(used.object(food).is_none(), "sacrificed");
    let theirs = tokens(&s, P1, "Food Token")[0];
    assert_eq!(s.abilities_of(theirs).len(), 1, "only Foods you control");
}

/// Super Combo: replicated twice, each copy may have new targets.
#[test]
fn super_combo_replicates() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SUPER_COMBO])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, GIANT_SPIDER])
        .build();
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let pay = Payment {
        additional: vec![AdditionalCost::Replicate {
            instance: 0,
            times: 2,
        }],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &SUPER_COMBO,
            vec![giant, bears],
            Payment::from_pool()
        )
        .is_err(),
        "a creature an opponent controls"
    );
    let mut s = cast(
        &s,
        P0,
        &SUPER_COMBO,
        vec![giant, Target::Object(angel)],
        pay,
    );
    assert_eq!(s.player(P0).mana_pool.total(), 54 - 2 - 4);
    let mut copies = 0;
    while s.pending.is_some() || !s.stack.is_empty() {
        s = if s.pending.is_some() {
            copies += 1;
            choose_targets(&s, P0, vec![bears, Target::Object(spider)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(copies, 2);
    // Two copies with the Bears (2 each), the original with the Giant.
    assert!(s.object(spider).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

/// Foe-liage grows for any player's land, on your turn only; Turtle Tracks
/// gives each target player who wants one a basic land, untapped.
#[test]
fn turtle_tracks_feeds_foe_liage() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TURTLE_TRACKS])
        .hand(P1, &[FOREST])
        .battlefield(P0, &[FOE_LIAGE])
        .library(P0, &[ISLAND, FOREST, GRIZZLY_BEARS])
        .library(P1, &[GRIZZLY_BEARS, SWAMP])
        .build();
    let foe = bf(&s, P0, &FOE_LIAGE);
    let nobody = play(&s, P0, &TURTLE_TRACKS, vec![]);
    assert!(nobody.pending.is_none());
    let start = play(
        &s,
        P0,
        &TURTLE_TRACKS,
        vec![Target::Player(P0), Target::Player(P1)],
    );
    // Both search, each player for their own land.
    let s = option(&start, P0, 1);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = option(&choose(&s, P0, vec![island]), P1, 1);
    let swamp = find_in_library(&s, P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![swamp]);
    assert!(!s.object(bf(&s, P0, &ISLAND)).unwrap().tapped);
    assert_eq!(s.object(bf(&s, P1, &SWAMP)).unwrap().owner, P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(plus_counters(&s, foe), 2);

    // P0 declines, P1 doesn't.
    let s = option(&option(&start, P0, 0), P1, 1);
    let swamp = find_in_library(&s, P1, &SWAMP).unwrap();
    let s = resolve_stack(&choose(&s, P1, vec![swamp]));
    assert!(s.find_on_battlefield(P0, &ISLAND).is_none());
    assert_eq!(plus_counters(&s, foe), 1);

    // On the opponent's turn: nothing.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = play_land(&s, P1, &FOREST);
    assert!(s.stack.is_empty());
}

/// Michelangelo, On the Scene: a +1/+1 counter for each land you control,
/// and back to hand when he dies.
#[test]
fn michelangelo_on_the_scene_counts_lands_and_returns() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MICHELANGELO_ON_THE_SCENE, MURDER])
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let s = play(&s, P0, &MICHELANGELO_ON_THE_SCENE, vec![]);
    let mikey = bf(&s, P0, &MICHELANGELO_ON_THE_SCENE);
    assert_eq!(pt(&s, mikey), (5, 5));
    let s = play(&s, P0, &MURDER, vec![Target::Object(mikey)]);
    assert!(
        s.find_in_graveyard(P0, &MICHELANGELO_ON_THE_SCENE)
            .is_some()
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &MICHELANGELO_ON_THE_SCENE).is_some());
}

fn mikey_and_mona(yard: &[OracleId]) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MIKEY_MONA_MUTANT_SITTERS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, yard)
        .graveyard(P0, &[FOREST])
        .build();
    play(&s, P0, &MIKEY_MONA_MUTANT_SITTERS, vec![])
}

/// Mikey & Mona: each mode's target player does the choosing, for
/// themselves, and the two modes need different players.
#[test]
fn mikey_and_mona_help_two_different_players() {
    let s = mikey_and_mona(&[LIGHTNING_BOLT, FOREST, GRIZZLY_BEARS]);
    let both = option(&option(&s, P0, 0), P0, 1);
    let same = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Player(P1), Target::Player(P1)],
    };
    assert!(apply(&both, same, &ApplyFlags::NONE).is_err());

    // Counters for P1, a card for P0 (their only one, so nobody's asked).
    let t = choose_targets(&both, P0, vec![Target::Player(P1), Target::Player(P0)]);
    let t = resolve_top(&t);
    let giant = bf(&t, P1, &HILL_GIANT);
    let t = choose(&t, P1, vec![giant]);
    assert_eq!(pt(&t, giant), (5, 5));
    let t = match &t.pending {
        Some(_) => {
            let forest = t.find_in_graveyard(P0, &FOREST).unwrap();
            choose(&t, P0, vec![forest])
        }
        None => t,
    };
    assert!(t.find_in_hand(P0, &FOREST).is_some());

    // The other way round: P1 returns a creature or land card, not a Bolt.
    let t = choose_targets(&both, P0, vec![Target::Player(P0), Target::Player(P1)]);
    let t = resolve_top(&t);
    let sitters = bf(&t, P0, &MIKEY_MONA_MUTANT_SITTERS);
    let t = if plus_counters(&t, sitters) == 0 {
        choose(&t, P0, vec![sitters])
    } else {
        t
    };
    assert_eq!(pt(&t, sitters), (4, 4));
    let bolt = t.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    for refused in [vec![bolt], vec![]] {
        let action = GameAction::ChooseObjects {
            player: P1,
            objects: refused,
        };
        assert!(apply(&t, action, &ApplyFlags::NONE).is_err());
    }
    let bears = t.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let t = choose(&t, P1, vec![bears]);
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(t.pending.is_none() && t.stack.is_empty());
}

/// Mikey & Mona: one mode alone, and nothing to return is nothing.
#[test]
fn mikey_and_mona_may_choose_one_mode() {
    let s = mikey_and_mona(&[LIGHTNING_BOLT]);
    let s = option(&s, P0, 1);
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        panic!("expected to be asked for another mode");
    };
    let s = option(&s, P0, choose_none.unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.player(P1).hand.is_empty());
}

/// Mona Lisa, Ever Adaptable: a Mutagen token for you when any player casts
/// a creature spell, before that spell resolves; none for other spells.
#[test]
fn mona_lisa_makes_mutagen_for_every_creature_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .battlefield(P0, &[MONA_LISA_EVER_ADAPTABLE])
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(tokens(&s, P0, "Mutagen Token").len(), 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Prehistoric Turtlesaurus: {1} less while you control a creature with a
/// +1/+1 counter on it.
#[test]
fn prehistoric_turtlesaurus_is_cheaper_with_a_counter() {
    let castable = |who: Option<PlayerId>, mana: u32| {
        let mut s = Scenario::new()
            .hand(P0, &[PREHISTORIC_TURTLESAURUS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, mana);
        if let Some(p) = who {
            s = s.counters(p, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1);
        }
        try_cast(
            &s.build(),
            P0,
            &PREHISTORIC_TURTLESAURUS,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(castable(None, 5) && !castable(None, 4));
    assert!(castable(Some(P0), 4) && !castable(Some(P0), 3));
    assert!(!castable(Some(P1), 4));
}

/// Study the Classics: a counter, doubled, and that much life.
#[test]
fn study_the_classics_doubles_and_gains_life() {
    let study = |counters: u32| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[STUDY_THE_CLASSICS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, counters)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = play(&s, P0, &STUDY_THE_CLASSICS, vec![Target::Object(bears)]);
        (plus_counters(&s, bears), s.player(P0).life)
    };
    assert_eq!(study(0), (2, 22));
    assert_eq!(study(2), (6, 26));
}

/// Michelangelo, the Heart: in your second main phase, only if you attacked:
/// a counter on a creature, and a Food.
#[test]
fn michelangelo_raids_the_fridge() {
    let s = Scenario::new()
        .battlefield(P0, &[MICHELANGELO_THE_HEART])
        .build();
    let mikey = bf(&s, P0, &MICHELANGELO_THE_HEART);
    let idle = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(idle.stack.is_empty() && idle.pending.is_none());
    let s = attack(&to_declare_attackers(&s), P0, &[mikey], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(mikey)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, mikey), 1);
    assert_eq!(tokens(&s, P0, "Food Token").len(), 1);
}

/// Rocksteady, Mutant Marauder: other nontoken creatures of yours entering
/// put a counter on any creature.
#[test]
fn rocksteady_welcomes_creatures() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ROCKSTEADY_MUTANT_MARAUDER])
            .hand(P0, &[GRIZZLY_BEARS, RAISE_THE_ALARM]),
        P0,
    )
    .build();
    let rock = bf(&s, P0, &ROCKSTEADY_MUTANT_MARAUDER);
    let quiet = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    assert!(quiet.stack.is_empty() && quiet.pending.is_none(), "tokens");
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(rock)]));
    assert_eq!(plus_counters(&s, rock), 1);
}
