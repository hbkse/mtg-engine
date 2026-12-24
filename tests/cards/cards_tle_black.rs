//! Avatar: The Last Airbender Eternal (TLE) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == format!("{name} Token"))
        .count()
}

fn red(s: &GameState, player: PlayerId) -> u32 {
    s.player(player).mana_pool.get(ManaType::Red)
}

/// Dai Li Censor: {1} and another creature for +2/+2, once each turn; it
/// can't sacrifice itself.
#[test]
fn dai_li_censor_eats_another_creature_once_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DAI_LI_CENSOR, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let censor = bf(&s, P0, &DAI_LI_CENSOR);
    let i = ability_index(&s, censor, "+2/+2");
    assert!(activate(&s, P0, censor, i, vec![], sacrificing(censor)).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&activate(&s, P0, censor, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!(pt(&s, censor), (4, 3));
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(activate(&s, P0, censor, i, vec![], sacrificing(giant)).is_err());
}

fn plea(
    s: &GameState,
    fodder: ObjectId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &DESPERATE_PLEA).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(sacrificing(fodder))
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Desperate Plea: the card comes back if its power is at most the
/// sacrificed creature's; both modes together; the sacrificed creature
/// isn't in the graveyard to be targeted.
#[test]
fn desperate_plea_compares_powers_and_destroys() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[DESPERATE_PLEA])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let card = Target::Object(s.find_in_graveyard(P0, &HILL_GIANT).unwrap());

    // Power 3 for power 3, and the Angel destroyed.
    let both = resolve_top(&plea(&s, giant, vec![0, 1], vec![card, angel]).unwrap());
    assert!(both.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(both.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    // Power 2 isn't enough for power 3; the other mode still happens.
    let small = resolve_top(&plea(&s, bears, vec![0, 1], vec![card, angel]).unwrap());
    assert_eq!(small.find_all_on_battlefield(P0, &HILL_GIANT).len(), 1);
    assert!(small.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(small.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    // One mode alone.
    let one = resolve_top(&plea(&s, bears, vec![1], vec![angel]).unwrap());
    assert!(one.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let one = resolve_top(&plea(&s, giant, vec![0], vec![card]).unwrap());
    assert!(one.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(one.find_on_battlefield(P1, &SERRA_ANGEL).is_some());

    // A creature still on the battlefield can't be the first mode's target.
    assert!(plea(&s, giant, vec![0], vec![Target::Object(giant)]).is_err());
}

/// Desperate Plea uses the sacrificed creature's power as it last existed
/// on the battlefield (608.2h).
#[test]
fn desperate_plea_uses_the_last_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[DESPERATE_PLEA])
        .build();
    let card = Target::Object(s.find_in_graveyard(P0, &HILL_GIANT).unwrap());
    let s = resolve_top(&plea(&s, bf(&s, P0, &GRIZZLY_BEARS), vec![0], vec![card]).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Fire Lord Ozai: sacrificing another creature as he attacks adds {R} equal
/// to its power, kept until the end of combat; it may be declined.
#[test]
fn fire_lord_ozai_burns_a_creature_into_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_LORD_OZAI, HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .build();
    let ozai = bf(&s, P0, &FIRE_LORD_OZAI);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[ozai], P1));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { .. },
            ..
        })
    ));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(red(&declined, P0), 0);
    assert!(declined.find_on_battlefield(P0, &HILL_GIANT).is_some());

    let s = choose(&s, P0, vec![giant]);
    assert_eq!(red(&s, P0), 5);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(red(&s, P0), 5, "kept through combat");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(red(&s, P0), 0);
}

/// Fire Lord Ozai's {6}: the opponent's top card is exiled and may be cast
/// free this turn, following normal timing.
#[test]
fn fire_lord_ozai_plays_the_opponents_top_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FIRE_LORD_OZAI])
        .library(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &FIRE_LORD_OZAI, "{6}", vec![]).unwrap());
    let angel = exiled(&s, &SERRA_ANGEL);
    let during_combat = to_declare_attackers(&s);
    assert!(cast_from(&during_combat, P0, angel, vec![], free()).is_err());
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());

    // A land is played, and only this turn.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FIRE_LORD_OZAI])
        .library(P1, &[MOUNTAIN, FOREST, FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &FIRE_LORD_OZAI, "{6}", vec![]).unwrap());
    let mountain = exiled(&s, &MOUNTAIN);
    let played = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let later = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(
        apply(
            &later,
            GameAction::play_land(P0, mountain).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Fire Nation Occupation: a firebending Soldier as it enters, and one for
/// each spell its controller casts on the opponent's turn only.
#[test]
fn fire_nation_occupation_recruits_on_the_opponents_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FIRE_NATION_OCCUPATION, LIGHTNING_BOLT])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &FIRE_NATION_OCCUPATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Soldier"), 1);
    let soldier = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    assert_eq!(pt(&s, soldier), (2, 2));
    ability_index(&s, soldier, "Firebending 1");
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Soldier"), 1, "not on their own turn");

    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .battlefield(P0, &[FIRE_NATION_OCCUPATION])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let bolt = |s: &GameState, p, at| {
        resolve_stack(&cast(
            s,
            p,
            &LIGHTNING_BOLT,
            vec![Target::Player(at)],
            Payment::from_pool(),
        ))
    };
    let theirs = bolt(&s, P1, P0);
    assert_eq!(named(&theirs, P0, "Soldier"), 0, "the opponent's spell");
    let s = bolt(&act(&s, GameAction::pass(P1)), P0, P1);
    assert_eq!(named(&s, P0, "Soldier"), 1);
}

/// Fire Nation Salvagers: the counter goes on a creature or a Vehicle its
/// controller controls.
#[test]
fn fire_nation_salvagers_put_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SMUGGLERS_COPTER, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FIRE_NATION_SALVAGERS])
        .build();
    let s = play(&s, P0, &FIRE_NATION_SALVAGERS, vec![]);
    let target = |id| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(id)],
    };
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(apply(&s, target(bears), &ApplyFlags::NONE).is_err());
    let copter = bf(&s, P0, &SMUGGLERS_COPTER);
    let s = resolve_top(&act(&s, target(copter)));
    assert_eq!(plus_ones(&s, copter), 1);
}

/// Fire Nation Salvagers: creatures with counters dealing combat damage to
/// a player return one creature or Vehicle card from that player's
/// graveyard, once for the whole group; a creature without a counter
/// doesn't trigger it.
#[test]
fn fire_nation_salvagers_raise_the_damaged_players_dead() {
    let board = |counters: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[FIRE_NATION_SALVAGERS, GRIZZLY_BEARS, HILL_GIANT])
            .graveyard(P0, &[SERRA_ANGEL])
            .graveyard(P1, &[SMUGGLERS_COPTER, HILL_GIANT, FOREST]);
        if counters == 0 {
            s.build()
        } else {
            s.counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, counters)
                .counters(P0, &HILL_GIANT, CounterKind::Named("stun".into()), counters)
                .build()
        }
    };
    let hit = |s: &GameState| {
        let attackers = [bf(s, P0, &GRIZZLY_BEARS), bf(s, P0, &HILL_GIANT)];
        let s = attack(&to_declare_attackers(s), P0, &attackers, P1);
        advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && (s.pending.is_some() || s.priority.is_some())
        })
    };
    let s = hit(&board(0));
    assert!(s.stack.is_empty() && s.pending.is_none());

    let s = hit(&board(1));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let try_target = |card| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(card)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_target(s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap()).is_err());
    assert!(try_target(s.find_in_graveyard(P1, &FOREST).unwrap()).is_err());
    let copter = s.find_in_graveyard(P1, &SMUGGLERS_COPTER).unwrap();
    let s = try_target(copter).unwrap();
    assert_eq!(s.stack.len(), 1, "once for both");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SMUGGLERS_COPTER).is_some());
}

/// Giant Fly grows for each other permanent sacrificed, not for its own
/// sacrifice nor the opponent's.
#[test]
fn giant_fly_grows_with_sacrifices() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GIANT_FLY, DAI_LI_CENSOR, GRIZZLY_BEARS])
        .build();
    let censor = bf(&s, P0, &DAI_LI_CENSOR);
    let fly = bf(&s, P0, &GIANT_FLY);
    let i = ability_index(&s, censor, "+2/+2");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let other = resolve_stack(&activate(&s, P0, censor, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!(pt(&other, fly), (3, 2));
    let itself = activate(&s, P0, censor, i, vec![], sacrificing(fly)).unwrap();
    assert_eq!(itself.stack.len(), 1, "only the Censor's ability");
}

/// Nyla enters exiling a creature card: X life and X Clues for its mana
/// value; with no target, nothing.
#[test]
fn nyla_turns_a_creature_card_into_clues() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[NYLA_SHIRSHU_SLEUTH])
        .graveyard(P0, &[SERRA_ANGEL, DIVINATION])
        .build();
    let s = play(&s, P0, &NYLA_SHIRSHU_SLEUTH, vec![]);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let done = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    exiled(&done, &SERRA_ANGEL);
    assert_eq!(done.player(P0).life, 15);
    assert_eq!(named(&done, P0, "Clue"), 5);

    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).life, 20);
    assert_eq!(named(&none, P0, "Clue"), 0);
    assert!(none.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Nyla's end step ability returns the card she exiled to hand only with no
/// Clues, at the trigger and as it resolves, and only what she exiled.
#[test]
fn nyla_returns_the_card_without_clues() {
    // A creature card with mana value 0 makes no Clues.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[NYLA_SHIRSHU_SLEUTH])
        .graveyard(P0, &[ORNITHOPTER])
        .exile(P0, &[SERRA_ANGEL])
        .build();
    let s = play(&s, P0, &NYLA_SHIRSHU_SLEUTH, vec![]);
    let card = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    assert_eq!(s.player(P0).life, 20);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    let angel = exiled(&s, &SERRA_ANGEL);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let card = exiled(&s, &ORNITHOPTER);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());

    // With a Clue it doesn't trigger.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[NYLA_SHIRSHU_SLEUTH])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &NYLA_SHIRSHU_SLEUTH, vec![]);
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    assert_eq!(named(&s, P0, "Clue"), 2);
    let s = through_end_step(&s);
    assert!(s.pending.is_none());
    exiled(&s, &GRIZZLY_BEARS);
}

/// Ruthless Waterbender: waterbend {2} taps an artifact or creature for
/// {1} each, on its controller's turn only.
#[test]
fn ruthless_waterbender_waterbends_on_its_turn() {
    let build = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[RUTHLESS_WATERBENDER, GRIZZLY_BEARS])
            .build()
    };
    let bend = |s: &GameState| {
        let ids = s.permanents_controlled_by(P0);
        let bender = bf(s, P0, &RUTHLESS_WATERBENDER);
        activate(
            s,
            P0,
            bender,
            ability_index(s, bender, "Waterbend"),
            vec![],
            Payment {
                additional: vec![AdditionalCost::Waterbend(ids)],
                ..Payment::from_pool()
            },
        )
    };
    let s = resolve_top(&bend(&build(P0)).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &RUTHLESS_WATERBENDER)), (2, 4));
    assert!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    let s = act(&build(P1), GameAction::pass(P1));
    assert!(bend(&s).is_err());
}

/// Scarring Memories: the opponent chooses what to sacrifice and discard,
/// and loses 3 life; its controller can't be the target.
#[test]
fn scarring_memories_edicts_discards_and_drains() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SCARRING_MEMORIES])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, &[FOREST, SHOCK])
        .build();
    let me = vec![Target::Player(P0)];
    assert!(try_cast(&s, P0, &SCARRING_MEMORIES, me, Payment::from_pool()).is_err());
    let s = play(&s, P0, &SCARRING_MEMORIES, vec![Target::Player(P1)]);
    let s = choose(&s, P1, vec![bf(&s, P1, &GRIZZLY_BEARS)]);
    let s = choose(&s, P1, vec![s.find_in_hand(P1, &SHOCK).unwrap()]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(s.find_in_hand(P1, &SHOCK).is_none());
    assert_eq!(s.player(P1).life, 17);
}

/// Scarring Memories has flash only while its controller controls an
/// attacking legendary creature.
#[test]
fn scarring_memories_flashes_with_an_attacking_legend() {
    let castable = |attacker: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[SCARRING_MEMORIES])
            .build();
        let swamps = s.find_all_on_battlefield(P0, &SWAMP);
        let s = attack(&to_declare_attackers(&s), P0, &[bf(&s, P0, attacker)], P1);
        assert_eq!(s.priority, Some(P0));
        let at = vec![Target::Player(P1)];
        try_cast(&s, P0, &SCARRING_MEMORIES, at, Payment::tap(&swamps)).is_ok()
    };
    assert!(castable(&ISAMARU_HOUND_OF_KONDA));
    assert!(!castable(&GRIZZLY_BEARS), "the legend isn't attacking");
}

/// Fire Nation Sentinels: an opponent's nontoken creature dying puts a
/// counter on each of its controller's creatures; a token's or its
/// controller's own creature's death doesn't.
#[test]
fn fire_nation_sentinels_grow_as_opposing_creatures_die() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[FIRE_NATION_SENTINELS, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let sentinels = bf(&s, P0, &FIRE_NATION_SENTINELS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bolt = |s: &GameState, id| {
        resolve_stack(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let theirs = bolt(&s, bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(plus_ones(&theirs, sentinels), 1);
    assert_eq!(plus_ones(&theirs, giant), 1);
    let mine = bolt(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(plus_ones(&mine, sentinels), 0);

    let token = CardDefinition::creature_token("Soldier", &[Color::Red], &["Soldier"], 2, 2);
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FIRE_NATION_SENTINELS])
        .permanent(P1, token)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let id = s.permanents_controlled_by(P1)[0];
    let s = bolt(&s, id);
    assert!(s.permanents_controlled_by(P1).is_empty());
    assert_eq!(plus_ones(&s, bf(&s, P0, &FIRE_NATION_SENTINELS)), 0);
}

/// Lion Vulture: a counter and a card at the end step if the opponent lost
/// life this turn.
#[test]
fn lion_vulture_feeds_on_lost_life() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LION_VULTURE])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .build();
    let vulture = bf(&s, P0, &LION_VULTURE);
    let quiet = through_end_step(&s);
    assert_eq!(plus_ones(&quiet, vulture), 0);
    assert!(quiet.find_in_hand(P0, &FOREST).is_none());
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = through_end_step(&s);
    assert_eq!(plus_ones(&s, vulture), 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Purple Pentapus: {2}{B} and tapping an untapped creature, summoning sick
/// or not, returns it from the graveyard tapped.
#[test]
fn purple_pentapus_returns_tapped() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[PURPLE_PENTAPUS])
        .hand(P0, &[GILACORN])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = play(&s, P0, &GILACORN, vec![]);
    let card = s.find_in_graveyard(P0, &PURPLE_PENTAPUS).unwrap();
    let i = ability_index(&s, card, "Tap an untapped creature");
    let back = |id| activate(&s, P0, card, i, vec![], tapping(&[id]));
    assert!(back(bf(&s, P0, &HILL_GIANT)).is_err(), "already tapped");
    assert!(back(bf(&s, P1, &HILL_GIANT)).is_err(), "not theirs");
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err());
    let gilacorn = bf(&s, P0, &GILACORN);
    let s = resolve_top(&back(gilacorn).unwrap());
    assert!(s.object(gilacorn).unwrap().tapped);
    let pentapus = bf(&s, P0, &PURPLE_PENTAPUS);
    assert!(s.object(pentapus).unwrap().tapped);
    // Its enters trigger surveils 1.
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![s.player(P0).library[0]]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// `s` with P0 having `n` experience counters.
fn experienced(s: &GameState, n: u32) -> GameState {
    let mut s = s.clone();
    let counters = &mut s.player_mut(P0).counters;
    counters.insert(CounterKind::experience(), n);
    s
}

fn experience(s: &GameState) -> u32 {
    s.player(P0).counter(&CounterKind::experience())
}

/// Azula, Ruthless Firebender: an experience counter for each player who
/// discarded this turn, the card she may discard included; {2}{B} pumps her
/// by all of them.
#[test]
fn azula_ruthless_firebender_learns_from_discards() {
    let discard = |name: &str, players| {
        CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}").spell(
            vec![],
            Effect::ForEachPlayer {
                players,
                effect: Box::new(Effect::Discard {
                    player: PlayerRef::ThatPlayer,
                    count: Some(Amount::Fixed(1)),
                }),
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[AZULA_RUTHLESS_FIREBENDER, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[SHOCK, OPT])
        .hand(P1, &[SHOCK])
        .card_in_hand(P0, discard("Mind Rot", PlayerRef::EachOpponent))
        .build();
    let azula = bf(&s, P0, &AZULA_RUTHLESS_FIREBENDER);
    let rot = s.find_in_hand_named(P0, "Mind Rot").unwrap();
    let rotten = resolve_top(&cast_from(&s, P0, rot, vec![], Payment::default()).unwrap());
    assert!(rotten.player(P1).hand.is_empty());
    let learned = |s: &GameState, yes: bool| {
        let s = attack(&to_declare_attackers(s), P0, &[azula], P1);
        let mut s = s;
        while s.pending.is_none() {
            s = resolve_top(&s);
        }
        let s = option(&s, P0, usize::from(yes));
        if yes {
            let shock = s.find_in_hand(P0, &SHOCK).unwrap();
            choose(&s, P0, vec![shock])
        } else {
            s
        }
    };
    for (state, yes, n) in [
        (&s, false, 0),
        (&s, true, 1),
        (&rotten, false, 1),
        (&rotten, true, 2),
    ] {
        let s = resolve_stack(&learned(state, yes));
        assert_eq!(experience(&s), n);
        assert_eq!(red(&s, P0), 1, "firebending 1");
    }
    let s = experienced(&s, 2);
    let i = ability_index(&s, azula, "gains menace");
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Swamp")
        .map(|o| o.id)
        .collect();
    let s = activate(&s, P0, azula, i, vec![], Payment::tap(&swamps)).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, azula), (5, 5));
    assert!(s.has_keyword(azula, Keyword::Menace));
}

/// Lo and Li, Royal Advisors: a counter on each Advisor for each card an
/// opponent discards, and one for all the cards milled together.
#[test]
fn lo_and_li_profit_from_the_opponents_losses() {
    let s = Scenario::new()
        .battlefield(P0, &[LO_AND_LI_ROYAL_ADVISORS, GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let (lo, bears) = (
        bf(&s, P0, &LO_AND_LI_ROYAL_ADVISORS),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let mill = |player| {
        let targets = vec![Target::Player(player)];
        let s = use_ability(&s, P0, &LO_AND_LI_ROYAL_ADVISORS, "mills four", targets);
        let s = resolve_stack(&s.unwrap());
        assert_eq!(s.player(player).graveyard.len(), 4);
        (plus_ones(&s, lo), plus_ones(&s, bears))
    };
    assert_eq!(mill(P1), (1, 0));
    assert_eq!(mill(P0), (0, 0));

    let s = Scenario::new()
        .battlefield(P0, &[LO_AND_LI_ROYAL_ADVISORS])
        .hand(P0, &[MIND_ROT])
        .hand(P1, &[SHOCK, OPT, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = play(&s, P0, &MIND_ROT, vec![Target::Player(P1)]);
    let picks = s.player(P1).hand[..2].to_vec();
    let s = resolve_stack(&choose(&s, P1, picks.into_iter().collect()));
    assert_eq!(plus_ones(&s, bf(&s, P0, &LO_AND_LI_ROYAL_ADVISORS)), 2);
}
