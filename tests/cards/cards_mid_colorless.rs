//! Behaviour tests for the colorless Innistrad: Midnight Hunt (MID) cards.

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

fn pool(s: &GameState) -> usize {
    s.player(P0).mana_pool.units.len()
}

fn mana_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("a mana ability")
}

fn has_mana(s: &GameState, mana: ManaType) -> bool {
    s.player(P0).mana_pool.units.iter().any(|u| u.kind == mana)
}

// ---------------------------------------------------------------------------
// Cards

/// Crossroads Candleguide: "When this creature enters, exile up to one target
/// card from a graveyard." "{2}: Add one mana of any color."
#[test]
fn crossroads_candleguide_exiles_a_card_and_makes_mana() {
    let s = Scenario::new()
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CROSSROADS_CANDLEGUIDE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CROSSROADS_CANDLEGUIDE,
        vec![],
        Payment::from_pool(),
    ));
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    // {2}: add one mana (net one fewer in the pool).
    let id = s.find_on_battlefield(P0, &CROSSROADS_CANDLEGUIDE).unwrap();
    let i = mana_index(&s, id);
    let t = activate_for_mana(&s, P0, id, i, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(pool(&t), pool(&s) - 1);
    assert!(has_mana(&t, ManaType::Blue));
}

/// Jack-o'-Lantern: sacrifice to exile a graveyard card and draw; from the
/// graveyard, {1} and exile it for one mana of any color.
#[test]
fn jack_o_lantern_exiles_and_draws_or_makes_mana_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[JACK_O_LANTERN])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let jack = s.find_on_battlefield(P0, &JACK_O_LANTERN).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, jack, "Exile up to one target card");
    let t = settle(
        &activate(
            &s,
            P0,
            jack,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(t.player(P0).hand.len(), 1);
    assert!(t.find_on_battlefield(P0, &JACK_O_LANTERN).is_none());

    let s = Scenario::new()
        .graveyard(P0, &[JACK_O_LANTERN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jack = s.find_in_graveyard(P0, &JACK_O_LANTERN).unwrap();
    let i = mana_index(&s, jack);
    let t = activate_for_mana(&s, P0, jack, i, Payment::from_pool(), ManaType::Blue).unwrap();
    assert!(t.find_in_graveyard(P0, &JACK_O_LANTERN).is_none());
    assert!(has_mana(&t, ManaType::Blue));
}

/// Moonsilver Key: search for an artifact with a mana ability or a basic land.
#[test]
fn moonsilver_key_fetches_a_mana_artifact_or_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONSILVER_KEY])
        .library(
            P0,
            &[STUFFED_BEAR, MIND_STONE, FOREST, TUNDRA, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let key = s.find_on_battlefield(P0, &MOONSILVER_KEY).unwrap();
    let i = ability_index(&s, key, "Search your library");
    let s = resolve_top(&activate(&s, P0, key, i, vec![], Payment::from_pool()).unwrap());
    let bear = find_in_library(&s, P0, &STUFFED_BEAR).unwrap();
    let tundra = find_in_library(&s, P0, &TUNDRA).unwrap();
    for bad in [bear, tundra] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let stone = find_in_library(&s, P0, &MIND_STONE).unwrap();
    let s = choose(&s, P0, vec![stone]);
    assert!(s.find_in_hand(P0, &MIND_STONE).is_some());
}

/// Mystic Skull: {1},{T}: any color; {5},{T}: transform into Mystic
/// Monstrosity, whose lands tap for any color.
#[test]
fn mystic_skull_makes_mana_and_transforms_into_monstrosity() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_SKULL_MYSTIC_MONSTROSITY, FOREST])
        .mana(P0, ManaType::Red, 6)
        .build();
    let skull = s
        .find_on_battlefield(P0, &MYSTIC_SKULL_MYSTIC_MONSTROSITY)
        .unwrap();
    let i = mana_index(&s, skull);
    let t = activate_for_mana(&s, P0, skull, i, Payment::from_pool(), ManaType::White).unwrap();
    assert!(has_mana(&t, ManaType::White));
    let j = ability_index(&s, skull, "Transform this artifact");
    let s = resolve_top(&activate(&s, P0, skull, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, skull), "Mystic Monstrosity");
    assert_eq!((s.power(skull), s.toughness(skull)), (Some(5), Some(6)));
    // The Forest can now make any color.
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let k = s
        .abilities_of(forest)
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let t = activate_for_mana(&s, P0, forest, k, Payment::default(), ManaType::Blue).unwrap();
    assert!(has_mana(&t, ManaType::Blue));
}

/// Silver Bolt: 3 damage to a creature; a Werewolf dealt damage is destroyed.
#[test]
fn silver_bolt_destroys_a_damaged_werewolf() {
    let build = |target: OracleId| {
        Scenario::new()
            .battlefield(P0, &[SILVER_BOLT])
            .battlefield(P1, &[target])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let go = |s: GameState, card: OracleId| {
        let bolt = s.find_on_battlefield(P0, &SILVER_BOLT).unwrap();
        let t = s.find_on_battlefield(P1, &card).unwrap();
        let i = ability_index(&s, bolt, "deals 3 damage");
        settle(
            &activate(
                &s,
                P0,
                bolt,
                i,
                vec![Target::Object(t)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    // A 2/4 Werewolf survives the damage but is destroyed.
    let s = go(build(GREATER_WEREWOLF), GREATER_WEREWOLF);
    assert!(s.find_on_battlefield(P1, &GREATER_WEREWOLF).is_none());
    // Another 4-toughness creature just has damage.
    let s = go(build(SERRA_ANGEL), SERRA_ANGEL);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

/// Stuffed Bear: {2}: becomes a 4/4 green Bear artifact creature until end of
/// turn.
#[test]
fn stuffed_bear_becomes_a_creature_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[STUFFED_BEAR])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &STUFFED_BEAR).unwrap();
    assert_eq!(s.power(bear), None, "not a creature yet");
    let i = ability_index(&s, bear, "becomes a 4/4");
    let s = resolve_top(&activate(&s, P0, bear, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    let ch = s.characteristics(bear).unwrap();
    assert_eq!(ch.colors, vec![Color::Green]);
    assert!(ch.has_subtype("Bear"));
    assert!(ch.has_type(CardType::Artifact));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.power(bear), None);
}

/// Hostile Hostel: sacrifice creatures for soul counters; at three it
/// transforms into Creeping Inn and untaps.
#[test]
fn hostile_hostel_transforms_after_three_souls() {
    let build = |souls: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[HOSTILE_HOSTEL_CREEPING_INN, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1);
        if souls > 0 {
            s.counters(
                P0,
                &HOSTILE_HOSTEL_CREEPING_INN,
                CounterKind::Named("soul".into()),
                souls,
            )
            .build()
        } else {
            s.build()
        }
    };
    for (souls, transforms) in [(0, false), (2, true)] {
        let s = build(souls);
        let hostel = s
            .find_on_battlefield(P0, &HOSTILE_HOSTEL_CREEPING_INN)
            .unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let i = ability_index(&s, hostel, "Put a soul counter");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                hostel,
                i,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Sacrifice(bears)],
                    ..Payment::from_pool()
                },
            )
            .unwrap(),
        );
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
        if transforms {
            assert_eq!(face_name(&s, hostel), "Creeping Inn");
            assert!(!s.object(hostel).unwrap().tapped, "untapped");
            assert!(s.object(hostel).unwrap().counters.is_empty());
            assert_eq!((s.power(hostel), s.toughness(hostel)), (Some(3), Some(7)));
        } else {
            assert_eq!(face_name(&s, hostel), "Hostile Hostel");
            assert_eq!(
                s.object(hostel)
                    .unwrap()
                    .counters
                    .get(&CounterKind::Named("soul".into())),
                Some(&1)
            );
        }
    }
}

/// Creeping Inn: attacks, exile a creature card from your graveyard to drain
/// for the creature cards exiled with it; {4}: phases out.
#[test]
fn creeping_inn_drains_for_exiled_creatures_and_phases_out() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[HOSTILE_HOSTEL_CREEPING_INN])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let inn = s
        .find_on_battlefield(P0, &HOSTILE_HOSTEL_CREEPING_INN)
        .unwrap();
    let s = attack(&s, P0, &[inn], P1);
    let s = settle(&s);
    let s = option(&s, P0, 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&choose(&s, P0, vec![bears]));
    assert_eq!((s.player(P1).life, s.player(P0).life), (19, 21));
    let i = ability_index(&s, inn, "phases out");
    let s = resolve_top(&activate(&s, P0, inn, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(inn).unwrap().phased_out.is_some());
}

/// The Celestus: becomes day on entering if neither; taps for any color.
#[test]
fn the_celestus_makes_day_and_taps_for_mana() {
    let s = Scenario::new()
        .hand(P0, &[THE_CELESTUS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &THE_CELESTUS, vec![], Payment::from_pool()));
    assert_eq!(s.day_night, Some(DayNight::Day));
    let c = s.find_on_battlefield(P0, &THE_CELESTUS).unwrap();
    assert_eq!(s.mana_choices(c, 1).len(), 5);
}

/// The Celestus: {3},{T} toggles day and night (sorcery speed); each change gains 1 life and loots.
#[test]
fn the_celestus_toggles_and_gains_life() {
    for (start, end) in [
        (DayNight::Day, DayNight::Night),
        (DayNight::Night, DayNight::Day),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[THE_CELESTUS])
            .day_night(start)
            .hand(P0, &[FOREST])
            .library(P0, &[MOUNTAIN, MOUNTAIN])
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let c = s.find_on_battlefield(P0, &THE_CELESTUS).unwrap();
        let i = ability_index(&s, c, "it becomes");
        let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.day_night, Some(end));
        let s = settle(&s);
        assert_eq!(s.player(P0).life, 21);
        // "You may draw a card. If you do, discard a card."
        let s = option(&s, P0, 1);
        let hand = s.player(P0).hand.clone();
        let s = choose(&s, P0, vec![hand[0]]);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P0).graveyard.len(), 1);
    }
}

#[test]
fn the_celestus_toggle_is_sorcery_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_CELESTUS])
        .day_night(DayNight::Day)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = s.find_on_battlefield(P0, &THE_CELESTUS).unwrap();
    let i = ability_index(&s, c, "it becomes");
    assert!(activate(&s, P0, c, i, vec![], Payment::from_pool()).is_err());
}

/// Rules 120.3 / 614.9: a Werewolf dealt some of the damage in the target's
/// place is destroyed, and the target isn't.
#[test]
fn silver_bolt_destroys_the_werewolf_the_damage_was_dealt_to() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SILVER_BOLT])
        .battlefield(P1, &[NOMADS_EN_KOR, BALLISTA_WATCHER_BALLISTA_WIELDER])
        .build();
    let bolt = bf(&s, P0, &SILVER_BOLT);
    let nomads = bf(&s, P1, &NOMADS_EN_KOR);
    let wolf = bf(&s, P1, &BALLISTA_WATCHER_BALLISTA_WIELDER);
    let at = vec![Target::Object(nomads)];
    let s = activate(&s, P0, bolt, 0, at, Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let to = vec![Target::Object(wolf)];
    let s = resolve_stack(&activate(&s, P1, nomads, 0, to, Payment::default()).unwrap());
    assert!(s.object(wolf).is_none());
}
