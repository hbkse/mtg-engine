//! Behaviour tests for the blue cards of Conspiracy: Take the Crown (CN2): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Arcane Savant: no card was exiled before the game, so its trigger
/// copies nothing and nothing is asked.
#[test]
fn arcane_savant_triggers_and_copies_nothing() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARCANE_SAVANT, SHOCK])
        .build();
    let s = play(&s, P0, &ARCANE_SAVANT, vec![]);
    assert_eq!(s.stack.len(), 1, "its enters trigger");
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Spire Phantasm: no guess was made during a draft, so its trigger's
/// condition is false and it never goes on the stack (rule 603.4).
#[test]
fn spire_phantasm_never_triggers() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPIRE_PHANTASM])
        .unknown_library(P0, 1)
        .build();
    let s = play(&s, P0, &SPIRE_PHANTASM, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Skittering Crustacean: four counters and hexproof once monstrous.
#[test]
fn skittering_crustacean_gains_hexproof_once_monstrous() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SKITTERING_CRUSTACEAN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let crab = bf(&s, P0, &SKITTERING_CRUSTACEAN);
    let bolt = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
        cast_from(&s, P1, bolt, vec![obj(crab)], Payment::from_pool())
    };
    assert!(bolt(&s).is_ok());
    let monstrous = use_ability(&s, P0, &SKITTERING_CRUSTACEAN, "Monstrosity 4", vec![]);
    let s = resolve_top(&monstrous.unwrap());
    assert!(is_monstrous(&s, crab));
    assert_eq!(plus(&s, crab), 4);
    assert!(bolt(&s).is_err(), "hexproof");
}

/// Stunt Double: cast at instant speed, it may enter as a copy of any
/// creature, whose "enters" abilities then trigger; copying nothing, it's a
/// 0/0 and dies.
#[test]
fn stunt_double_copies_any_creature_at_instant_speed() {
    let s = plenty(Scenario::new().active_player(P1), P0)
        .hand(P0, &[STUNT_DOUBLE])
        .battlefield(P1, &[ARCANE_SAVANT])
        .counters(P1, &ARCANE_SAVANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let savant = bf(&s, P1, &ARCANE_SAVANT);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &STUNT_DOUBLE, vec![]);
    let copied = choose(&s, P0, vec![savant]);
    let double = bf(&copied, P0, &ARCANE_SAVANT);
    assert_eq!(pt(&copied, double), (3, 3), "no counters copied");
    assert_eq!(copied.stack.len(), 1, "the copied enters trigger");
    let nothing = choose(&s, P0, vec![]);
    assert!(nothing.find_in_graveyard(P0, &STUNT_DOUBLE).is_some());
}

fn goaded(s: &GameState, id: ObjectId) -> bool {
    let filter = ObjectFilter::creature().goaded(true);
    s.objects_matching(&filter, P0, None).contains(&id)
}

/// Canal Courier: you become the monarch; with one opponent, two creatures
/// never attack different players, so it can be blocked.
#[test]
fn canal_courier_crowns_you_and_can_be_blocked() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CANAL_COURIER])
        .build();
    let s = resolve_top(&play(&s, P0, &CANAL_COURIER, vec![]));
    assert_eq!(s.monarch, Some(P0));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CANAL_COURIER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let courier = bf(&s, P0, &CANAL_COURIER);
    let s = attack(&s, P0, &[courier, bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert!(s.stack.is_empty());
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &HILL_GIANT), courier)]).is_ok());
}

/// Coveted Peacock: attacking, it may goad a creature the defending player
/// controls, which must attack on their turn.
#[test]
fn coveted_peacock_goads_a_defending_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COVETED_PEACOCK, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[bf(&s, P0, &COVETED_PEACOCK)], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bf(&s, P0, &GRIZZLY_BEARS))],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let asked = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(!goaded(&option(&asked, P0, 0), giant), "you may");
    let s = option(&asked, P0, 1);
    assert!(goaded(&s, giant));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
}

/// Jeering Homunculus: as it enters it may goad any creature.
#[test]
fn jeering_homunculus_goads_as_it_enters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[JEERING_HOMUNCULUS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &JEERING_HOMUNCULUS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(goaded(&option(&s, P0, 1), giant));
}

/// Keeper of Keys: at the monarch's upkeep, none of their creatures can be
/// blocked that turn, one that arrives later included (611.2c).
#[test]
fn keeper_of_keys_opens_every_door_for_the_monarch() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[KEEPER_OF_KEYS])
        .build();
    let s = resolve_top(&play(&s, P0, &KEEPER_OF_KEYS, vec![]));
    assert_eq!(s.monarch, Some(P0));

    let position = || {
        Scenario::new()
            .battlefield(P0, &[KEEPER_OF_KEYS])
            .hand(P0, &[RAGING_GOBLIN])
            .battlefield(P0, &[MOUNTAIN])
            .battlefield(P1, &[HILL_GIANT])
    };
    assert!(at_upkeep_of(position(), P0).stack.is_empty());
    let s = resolve_top(&at_upkeep_of(position().monarch(P0), P0));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let goblin = s.find_in_hand(P0, &RAGING_GOBLIN).unwrap();
    let s = cast_from(&s, P0, goblin, vec![], Payment::tap(&[mountain])).unwrap();
    let s = to_declare_attackers(&resolve_top(&s));
    let attackers = [bf(&s, P0, &KEEPER_OF_KEYS), bf(&s, P0, &RAGING_GOBLIN)];
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = advance_until(&attack(&s, P0, &attackers, P1), |s| {
        s.turn.step == Step::CombatDamage || s.pending.is_some()
    });
    for attacker in attackers {
        assert!(try_declare_blocks(&s, P1, &[(giant, attacker)]).is_err());
    }
}

/// Expropriate: an extra turn for each time vote; for each money vote, a
/// permanent the voter owns is yours for good; it exiles itself.
#[test]
fn expropriate_takes_time_or_money() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EXPROPRIATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &EXPROPRIATE, vec![]);
    let s = option(&option(&s, P0, 0), P1, 1);
    let mine = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bf(&s, P0, &GRIZZLY_BEARS)],
    };
    assert!(
        apply(&s, mine, &ApplyFlags::NONE).is_err(),
        "not the voter's"
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.object(giant).unwrap().controller, P0);
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(s.turn.active_player, P1);
}

/// Illusion of Choice: you draw, and choose every player's votes this turn;
/// Messenger Jays: a counter for each feather vote, a card drawn and
/// discarded for each quill vote.
#[test]
fn illusion_of_choice_decides_messenger_jays_votes() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ILLUSION_OF_CHOICE, MESSENGER_JAYS])
        .library(P0, &[FOREST, SOL_RING, GRIZZLY_BEARS])
        .build();
    let honest = resolve_top(&play(&s, P0, &MESSENGER_JAYS, vec![]));
    let honest = option(&honest, P0, 0);
    assert_eq!(honest.pending.as_ref().unwrap().player(), P1);

    let s = play(&s, P0, &ILLUSION_OF_CHOICE, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = resolve_top(&play(&s, P0, &MESSENGER_JAYS, vec![]));
    let s = option(&s, P0, 0);
    assert_eq!(s.pending.as_ref().unwrap().player(), P0, "P1's vote");
    let s = option(&s, P0, 1);
    assert_eq!(plus(&s, bf(&s, P0, &MESSENGER_JAYS)), 1);
    assert_eq!(s.player(P0).hand.len(), 2);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}
