//! Behaviour tests for the black Commander 2015 (C15) cards, each checked
//! against its Oracle text and its rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ----- Thief of Blood --------------------------------------------------------

fn thieving(scenario: Scenario) -> GameState {
    let mut s = plenty(scenario.hand(P0, &[THIEF_OF_BLOOD]), P0).build();
    s.player_mut(P0).set_counter(CounterKind::experience(), 4);
    s.player_mut(P1).set_poison(2);
    s
}

/// All counters, from every permanent, loyalty counters included and
/// players' counters not (a ruling).
#[test]
fn thief_of_blood_takes_every_permanents_counters() {
    let s = thieving(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, JACE_BELEREN])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1),
    );
    let s = play(&s, P0, &THIEF_OF_BLOOD, vec![]);
    let thief = bf(&s, P0, &THIEF_OF_BLOOD);
    // 2 + 1 + Jace Beleren's 3.
    assert_eq!(plus_ones(&s, thief), 6);
    assert_eq!(pt(&s, thief), (7, 7));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    assert!(s.find_in_graveyard(P1, &JACE_BELEREN).is_some());
    assert_eq!(s.player(P0).counter(&CounterKind::experience()), 4);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Rule 614.16a: it enters with the counters, which Hardened Scales adds to.
#[test]
fn thief_of_blood_enters_with_its_counters() {
    let s = thieving(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HARDENED_SCALES])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2),
    );
    let s = play(&s, P0, &THIEF_OF_BLOOD, vec![]);
    assert_eq!(plus_ones(&s, bf(&s, P0, &THIEF_OF_BLOOD)), 3);

    let s = thieving(Scenario::new().battlefield(P0, &[GRIZZLY_BEARS, HARDENED_SCALES]));
    let s = play(&s, P0, &THIEF_OF_BLOOD, vec![]);
    assert_eq!(
        plus_ones(&s, bf(&s, P0, &THIEF_OF_BLOOD)),
        0,
        "no counters, so none more"
    );
}

// ----- Scourge of Nel Toth ---------------------------------------------------

fn rise(creatures: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: creatures
            .iter()
            .map(|c| AdditionalCost::Sacrifice(*c))
            .collect(),
        ..Payment::from_pool()
    }
}

#[test]
fn scourge_of_nel_toth_rises_for_two_creatures() {
    let s = Scenario::new()
        .graveyard(P0, &[SCOURGE_OF_NEL_TOTH])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_graveyard(P0, &SCOURGE_OF_NEL_TOTH).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let ring = bf(&s, P0, &SOL_RING);
    let theirs = bf(&s, P1, &CRAW_WURM);
    for bad in [
        vec![bears],
        vec![bears, bears],
        vec![bears, ring],
        vec![bears, theirs],
    ] {
        assert!(cast_from(&s, P0, card, vec![], rise(&bad)).is_err());
    }
    let s = cast_from(&s, P0, card, vec![], rise(&[bears, giant])).unwrap();
    assert_eq!(s.player(P0).graveyard.len(), 2, "sacrificed as a cost");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bf(&s, P0, &SCOURGE_OF_NEL_TOTH)), (6, 6));
}

/// That cost is only for casting it from the graveyard; its mana cost only
/// for casting it from hand. And (a ruling) only when a creature spell could
/// be cast.
#[test]
fn scourge_of_nel_toth_costs_what_its_zone_says() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[SCOURGE_OF_NEL_TOTH])
            .hand(P0, &[SCOURGE_OF_NEL_TOTH])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT]),
        P0,
    )
    .build();
    let fodder = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let in_hand = s.find_in_hand(P0, &SCOURGE_OF_NEL_TOTH).unwrap();
    let buried = s.find_in_graveyard(P0, &SCOURGE_OF_NEL_TOTH).unwrap();
    assert!(cast_from(&s, P0, in_hand, vec![], rise(&fodder)).is_err());
    assert!(cast_from(&s, P0, buried, vec![], Payment::from_pool()).is_err());
    let s = cast_from(&s, P0, in_hand, vec![], Payment::from_pool()).unwrap();
    // With a spell on the stack, it's too late.
    assert!(cast_from(&s, P0, buried, vec![], rise(&fodder)).is_err());
    let s = resolve_top(&s);
    let buried = s.find_in_graveyard(P0, &SCOURGE_OF_NEL_TOTH).unwrap();
    cast_from(&s, P0, buried, vec![], rise(&fodder)).unwrap();
}

// ----- Corpse Augur ----------------------------------------------------------

/// Corpse Augur bolted, its trigger waiting for a target.
fn augured(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CORPSE_AUGUR])
        .graveyard(P0, mine)
        .graveyard(P1, theirs)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .build();
    let augur = bf(&s, P0, &CORPSE_AUGUR);
    play(&s, P0, &LIGHTNING_BOLT, vec![obj(augur)])
}

/// Ruling: "If you target yourself and Corpse Augur is still in the
/// graveyard, its ability will count itself." You draw, whoever is targeted.
#[test]
fn corpse_augur_counts_the_targets_creature_cards() {
    let s = augured(
        &[GRIZZLY_BEARS],
        &[HILL_GIANT, CRAW_WURM, SERRA_ANGEL, SOL_RING],
    );
    let theirs = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(theirs.player(P0).hand.len(), 3);
    assert_eq!((theirs.player(P0).life, theirs.player(P1).life), (17, 20));
    let mine = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(mine.player(P0).hand.len(), 2);
    assert_eq!(mine.player(P0).life, 18);
}

// ----- Daxos's Torment -------------------------------------------------------

/// Rulings: it becomes a creature after entering, so nothing sees a creature
/// enter; "in addition to its other types".
#[test]
fn daxoss_torment_becomes_a_demon_as_enchantments_enter() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[DAXOSS_TORMENT, GLORIOUS_ANTHEM])
            .battlefield(P0, &[SOUL_WARDEN])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let s = play(&s, P0, &DAXOSS_TORMENT, vec![]);
    let torment = bf(&s, P0, &DAXOSS_TORMENT);
    assert!(!s.is_creature(torment));
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20, "no creature entered");
    assert_eq!(pt(&s, torment), (5, 5));
    assert!(s.has_keyword(torment, Keyword::Flying));
    assert!(s.has_keyword(torment, Keyword::Haste));
    let types = s.characteristics(torment).unwrap();
    assert!(types.has_subtype("Demon"));
    assert!(types.types.contains(&CardType::Enchantment));
    // With haste it attacks at once.
    let hit = hit_unblocked(&s, torment);
    assert_eq!(hit.player(P1).life, 15);

    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(torment), "until end of turn");
}

/// Another enchantment you control sets it off; an opponent's doesn't.
#[test]
fn daxoss_torment_wakes_for_your_enchantments_only() {
    let base = || {
        plenty(
            plenty(
                Scenario::new()
                    .hand(P0, &[HARDENED_SCALES])
                    .hand(P1, &[HARDENED_SCALES])
                    .battlefield(P0, &[DAXOSS_TORMENT]),
                P0,
            ),
            P1,
        )
    };
    let s = base().build();
    let s = resolve_stack(&play(&s, P0, &HARDENED_SCALES, vec![]));
    assert!(s.is_creature(bf(&s, P0, &DAXOSS_TORMENT)));
    let s = base().active_player(P1).build();
    let s = resolve_stack(&play(&s, P1, &HARDENED_SCALES, vec![]));
    assert!(!s.is_creature(bf(&s, P0, &DAXOSS_TORMENT)));
}

// ----- Wretched Confluence ---------------------------------------------------

fn wretched(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &WRETCHED_CONFLUENCE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

fn before_wretched() -> GameState {
    plenty(
        Scenario::new()
            .hand(P0, &[WRETCHED_CONFLUENCE])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build()
}

#[test]
fn wretched_confluence_does_all_three() {
    let s = before_wretched();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let with = |card| vec![Target::Player(P1), obj(giant), obj(card)];
    assert!(wretched(&s, vec![0, 1, 2], with(forest)).is_err());
    let s = resolve_top(&wretched(&s, vec![0, 1, 2], with(bears)).unwrap());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(pt(&s, giant), (1, 1));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Ruling: "you can choose a different target, or you can choose the same
/// target."
#[test]
fn wretched_confluence_repeats_a_mode_on_one_target_or_several() {
    let s = before_wretched();
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let one = wretched(&s, vec![1, 1, 1], vec![obj(angel); 3]).unwrap();
    let one = resolve_top(&one);
    assert!(one.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(pt(&one, giant), (3, 3));

    let split = wretched(&s, vec![1, 1, 1], vec![obj(giant), obj(giant), obj(angel)]).unwrap();
    let split = resolve_top(&split);
    assert!(split.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(pt(&split, angel), (2, 2));

    let drawn = wretched(&s, vec![0, 0, 0], vec![Target::Player(P0); 3]).unwrap();
    let drawn = resolve_top(&drawn);
    assert_eq!(drawn.player(P0).hand.len(), 3);
    assert_eq!(drawn.player(P0).life, 17);
}

// ----- Deadly Tempest --------------------------------------------------------

/// Each player loses life for the creatures they controlled that were
/// destroyed; one with indestructible isn't (a ruling), tokens are.
#[test]
fn deadly_tempest_costs_each_player_their_creatures() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[DEADLY_TEMPEST, RAISE_THE_ALARM])
            .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
            .battlefield(P1, &[HILL_GIANT, DARKSTEEL_MYR, SERRA_ANGEL]),
        P0,
    )
    .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = play(&s, P0, &DEADLY_TEMPEST, vec![]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 18));
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

/// Ruling: one that regenerated doesn't count either.
#[test]
fn deadly_tempest_doesnt_count_a_regenerated_creature() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[DEADLY_TEMPEST])
            .battlefield(P0, &[DRUDGE_SKELETONS, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = resolve_top(&use_ability(&s, P0, &DRUDGE_SKELETONS, "Regenerate", vec![]).unwrap());
    let s = play(&s, P0, &DEADLY_TEMPEST, vec![]);
    assert!(s.find_on_battlefield(P0, &DRUDGE_SKELETONS).is_some());
    assert_eq!(s.player(P0).life, 19);
}

/// It's who controlled it, not who owned it.
#[test]
fn deadly_tempest_counts_a_stolen_creature_against_its_controller() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[DEADLY_TEMPEST, HARMLESS_OFFERING])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = give_away(&s, P0, bf(&s, P0, &GRIZZLY_BEARS));
    let s = play(&s, P0, &DEADLY_TEMPEST, vec![]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

// ----- Banshee of the Dread Choir --------------------------------------------

/// Myriad makes no tokens against its only opponent (a ruling); the damaged
/// player discards a card of their choice.
#[test]
fn banshee_of_the_dread_choir_makes_the_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[BANSHEE_OF_THE_DREAD_CHOIR])
        .hand(P1, &[FOREST, SOL_RING])
        .build();
    let banshee = bf(&s, P0, &BANSHEE_OF_THE_DREAD_CHOIR);
    let s = attack(&to_declare_attackers(&s), P0, &[banshee], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    let s = resolve_top(&s);
    assert_eq!(s.battlefield.len(), 1);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
}
