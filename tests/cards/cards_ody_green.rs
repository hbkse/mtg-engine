//! Behaviour tests for the green Odyssey (ODY) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Druid's Call: that many Squirrels for the creature's controller.
#[test]
fn druids_call_makes_squirrels_for_the_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[AIR_ELEMENTAL])
        .attached(P0, &DRUIDS_CALL, P1, &AIR_ELEMENTAL)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(air)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let squirrels = ObjectFilter::creature().subtype("Squirrel").you_control();
    assert_eq!(s.objects_matching(&squirrels, P1, None).len(), 3);
}

/// Holistic Wisdom: the returned card must share a type with the exiled one.
#[test]
fn holistic_wisdom_returns_a_card_of_the_same_type() {
    let s = Scenario::new()
        .battlefield(P0, &[HOLISTIC_WISDOM])
        .hand(P0, &[SHOCK, FOREST])
        .graveyard(P0, &[OPT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let it = s.find_on_battlefield(P0, &HOLISTIC_WISDOM).unwrap();
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let with = |c: &OracleId| {
        let paid = Payment {
            additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, c).unwrap())],
            ..Payment::from_pool()
        };
        let s = resolve_top(&activate(&s, P0, it, 0, vec![obj(opt)], paid).unwrap());
        s.find_in_hand(P0, &OPT).is_some()
    };
    assert!(with(&SHOCK));
    assert!(!with(&FOREST));
}

/// Moment's Peace: no combat damage this turn, from anything; other damage
/// goes through. It flashes back for {2}{G}.
#[test]
fn moments_peace_stops_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .graveyard(P0, &[MOMENTS_PEACE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let peace = s.find_in_graveyard(P0, &MOMENTS_PEACE).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, peace, vec![], flashback).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
}

/// New Frontiers: each player searches or doesn't.
#[test]
fn new_frontiers_lets_each_player_search() {
    let s = Scenario::new()
        .hand(P0, &[NEW_FRONTIERS])
        .library(P0, &[FOREST, SHOCK, PLAINS])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let lands = [
        find_in_library(&s, P0, &FOREST).unwrap(),
        find_in_library(&s, P0, &PLAINS).unwrap(),
    ];
    let s = cast_x(&s, P0, &NEW_FRONTIERS, vec![], 2, Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 1);
    let s = choose(&s, P0, lands.to_vec());
    let tapped = ObjectFilter::permanent().tapped(true);
    // Rules 101.4, 608.2e.
    assert!(s.objects_matching(&tapped, P0, None).is_empty());
    let s = option(&s, P1, 0);
    assert_eq!(s.objects_matching(&tapped, P0, None).len(), 2);
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Rabid Elephant: +2/+2 for each blocker.
#[test]
fn rabid_elephant_grows_for_each_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[RABID_ELEPHANT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let elephant = s.find_on_battlefield(P0, &RABID_ELEPHANT).unwrap();
    let a = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[elephant], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(a, elephant), (b, elephant)]).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).power(elephant), Some(7));
}

/// Rites of Spring: up to as many basic lands as cards discarded.
#[test]
fn rites_of_spring_trades_cards_for_basics() {
    let s = Scenario::new()
        .hand(P0, &[RITES_OF_SPRING, SHOCK, OPT])
        .library(P0, &[FOREST, PLAINS, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let hand = [
        s.find_in_hand(P0, &SHOCK).unwrap(),
        s.find_in_hand(P0, &OPT).unwrap(),
    ];
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITES_OF_SPRING,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&choose(&s, P0, hand.to_vec()), P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Spellbane Centaur: neither blue spells nor abilities of blue sources.
#[test]
fn spellbane_centaur_keeps_blue_away() {
    let s = Scenario::new()
        .battlefield(P1, &[SPELLBANE_CENTAUR, GRIZZLY_BEARS])
        .battlefield(P0, &[ESCAPE_ARTIST])
        .attached(P0, &PSIONIC_GIFT, P0, &ESCAPE_ARTIST)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[UNSUMMON, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let artist = s.find_on_battlefield(P0, &ESCAPE_ARTIST).unwrap();
    let pool = Payment::from_pool();
    assert!(try_cast(&s, P0, &UNSUMMON, vec![obj(bears)], pool.clone()).is_err());
    assert!(try_cast(&s, P0, &SHOCK, vec![obj(bears)], pool.clone()).is_ok());
    let i = ability_index(&s, artist, "any target");
    let ping = |t| activate(&s, P0, artist, i, vec![t], Payment::default());
    assert!(ping(obj(bears)).is_err());
    assert!(ping(Target::Player(P1)).is_ok());
}

/// Stone-Tongue Basilisk: the damaged creature dies at end of combat, not
/// before.
#[test]
fn stone_tongue_basilisk_destroys_at_end_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_TONGUE_BASILISK])
        .battlefield(P1, &[WALL_OF_STONE])
        .build();
    let basilisk = s.find_on_battlefield(P0, &STONE_TONGUE_BASILISK).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_STONE).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[basilisk], P1);
    let s = block(&to_declare_blockers(&s), P1, wall, basilisk);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &WALL_OF_STONE).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_in_graveyard(P1, &WALL_OF_STONE).is_some());
}

/// Verdant Succession: the creature's controller finds another of the same
/// name; a red creature's death does nothing.
#[test]
fn verdant_succession_replaces_a_green_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VERDANT_SUCCESSION])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let next = find_in_library(&s, P1, &GRIZZLY_BEARS).unwrap();
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(giant)],
        Payment::from_pool(),
    );
    assert!(resolve_top(&bolt).stack.is_empty());
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::from_pool());
    let s = option(&resolve_top(&resolve_top(&s)), P1, 1);
    let s = choose(&s, P1, vec![next]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Wild Mongrel becomes the chosen color only.
#[test]
fn wild_mongrel_changes_color() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_MONGREL])
        .hand(P0, &[SHOCK])
        .build();
    let dog = s.find_on_battlefield(P0, &WILD_MONGREL).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, dog, 0, vec![], paid).unwrap());
    let s = option(&s, P0, 2);
    assert_eq!(s.characteristics(dog).unwrap().colors, vec![Color::Black]);
    assert_eq!(s.power(dog), Some(3));
}

/// Zoologist: a creature card comes in, anything else goes to the graveyard.
#[test]
fn zoologist_puts_a_creature_in() {
    for (top, enters) in [(HILL_GIANT, true), (SHOCK, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ZOOLOGIST])
            .library(P0, std::slice::from_ref(&top))
            .mana(P0, ManaType::Green, 4)
            .build();
        let it = s.find_on_battlefield(P0, &ZOOLOGIST).unwrap();
        let s = activate(&s, P0, it, 0, vec![], Payment::from_pool()).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.find_on_battlefield(P0, &top).is_some(), enters);
        assert_eq!(s.find_in_graveyard(P0, &top).is_some(), !enters);
    }
}

/// Seton: any untapped Druid, a new one too.
#[test]
fn seton_taps_druids_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SETON_KROSAN_PROTECTOR, KROSAN_AVENGER, GRIZZLY_BEARS])
        .build();
    let seton = s.find_on_battlefield(P0, &SETON_KROSAN_PROTECTOR).unwrap();
    let with = |c: &OracleId| {
        let tapped = s.find_on_battlefield(P0, c).unwrap();
        let paid = Payment {
            additional: vec![AdditionalCost::Tap(vec![tapped])],
            ..Payment::default()
        };
        activate(&s, P0, seton, 0, vec![], paid)
    };
    assert!(with(&GRIZZLY_BEARS).is_err());
    assert_eq!(
        with(&KROSAN_AVENGER).unwrap().player(P0).mana_pool.total(),
        1
    );
}
