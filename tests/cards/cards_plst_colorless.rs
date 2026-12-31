//! The List (PLST): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents called `name` the player controls.
fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// The game's next die roll, of a die with `sides` sides, will be `natural`.
fn rigged(s: &GameState, sides: u64, natural: u64) -> GameState {
    let seed = (0..100_000u64)
        .find(|seed| mtg_engine::rng::Rng::new(*seed).below(sides) + 1 == natural)
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

// ----- Bucknard's Everfull Purse -----------------------------------------------------------

#[test]
fn bucknards_everfull_purse_pays_and_moves_on() {
    let s = Scenario::new()
        .battlefield(P0, &[BUCKNARDS_EVERFULL_PURSE])
        .mana(P0, ManaType::White, 1)
        .build();
    for natural in 1..=4 {
        let s = rigged(&s, 4, natural);
        let s = use_ability(&s, P0, &BUCKNARDS_EVERFULL_PURSE, "Roll a d4", vec![]).unwrap();
        let s = resolve_top(&s);
        assert_eq!(count_named(&s, P0, "Treasure Token"), natural as usize);
        assert_eq!(count_named(&s, P1, "Treasure Token"), 0);
        // It's the opponent's from now on, and still tapped.
        let purse = bf(&s, P1, &BUCKNARDS_EVERFULL_PURSE);
        assert!(s.object(purse).unwrap().tapped);
    }
}

// ----- Component Pouch ---------------------------------------------------------------------

#[test]
fn component_pouch_fills_and_empties() {
    let component = CounterKind::Named("component".into());
    let s = Scenario::new().battlefield(P0, &[COMPONENT_POUCH]).build();
    let pouch = bf(&s, P0, &COMPONENT_POUCH);
    for (natural, counters) in [(1, 1), (9, 1), (10, 2), (20, 2)] {
        let s = rigged(&s, 20, natural);
        let s = resolve_top(&use_ability(&s, P0, &COMPONENT_POUCH, "Roll a d20", vec![]).unwrap());
        assert_eq!(
            s.object(pouch).unwrap().counter(&component),
            counters,
            "rolling {natural}"
        );
    }
}

/// Two mana of different colors for a counter.
#[test]
fn component_pouch_taps_for_two_colors() {
    let component = CounterKind::Named("component".into());
    let mana = |s: &GameState| {
        let pouch = bf(s, P0, &COMPONENT_POUCH);
        let i = s
            .abilities_of(pouch)
            .iter()
            .position(|a| a.is_mana_ability())
            .unwrap();
        activate(s, P0, pouch, i, vec![], Payment::default())
    };
    let empty = Scenario::new().battlefield(P0, &[COMPONENT_POUCH]).build();
    assert!(mana(&empty).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[COMPONENT_POUCH])
        .counters(P0, &COMPONENT_POUCH, component.clone(), 1)
        .build();
    let s = option(&option(&mana(&s).unwrap(), P0, 0), P0, 0);
    assert_eq!(
        s.object(bf(&s, P0, &COMPONENT_POUCH))
            .unwrap()
            .counter(&component),
        0
    );
    let pool = &s.player(P0).mana_pool;
    let colors = Color::ALL.map(|c| pool.get(ManaType::from_color(c)));
    assert_eq!(pool.total(), 2);
    assert!(
        colors.iter().all(|n| *n <= 1),
        "different colors: {colors:?}"
    );
}

// ----- Ebony Fly ---------------------------------------------------------------------------

/// You see the roll before choosing; it stays an artifact, and it's over at
/// end of turn.
#[test]
fn ebony_fly_wakes_as_big_as_the_roll() {
    let s = Scenario::new()
        .battlefield(P0, &[EBONY_FLY])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P1, 3)
        .build();
    let fly = bf(&s, P0, &EBONY_FLY);
    let s = rigged(&s, 6, 5);
    let s = resolve_top(&use_ability(&s, P0, &EBONY_FLY, "Roll a d6", vec![]).unwrap());
    let still = option(&s, P0, 0);
    assert!(
        !still
            .characteristics(fly)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, fly), (5, 5));
    let c = s.characteristics(fly).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.has_subtype("Insect"));
    assert!(s.has_keyword(fly, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(
        !s.characteristics(fly)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

#[test]
fn ebony_fly_enters_tapped_and_lifts_another_attacker() {
    let s = Scenario::new()
        .hand(P0, &[EBONY_FLY])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = play(&s, P0, &EBONY_FLY, vec![]);
    assert!(s.object(bf(&s, P0, &EBONY_FLY)).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[EBONY_FLY, HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let fly = bf(&s, P0, &EBONY_FLY);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&use_ability(&s, P0, &EBONY_FLY, "Roll a d6", vec![]).unwrap());
    let s = to_declare_attackers(&option(&s, P0, 1));
    let s = attack(&s, P0, &[fly, giant], P1);
    for wrong in [fly, bf(&s, P0, &GRIZZLY_BEARS)] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(wrong)],
        };
        if s.pending.is_some() {
            assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
        }
    }
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![obj(giant)]),
        None => s,
    };
    let s = resolve_top(&s);
    assert!(s.has_keyword(giant, Keyword::Flying));
}

// ----- Triplicate Titan --------------------------------------------------------------------

#[test]
fn triplicate_titan_splits_in_three() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIPLICATE_TITAN])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let titan = bf(&s, P0, &TRIPLICATE_TITAN);
    let keywords = [Keyword::Flying, Keyword::Vigilance, Keyword::Trample];
    assert!(keywords.iter().all(|k| s.has_keyword(titan, *k)));
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(titan)]));
    let golems: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Golem Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(golems.len(), 3);
    for (golem, keyword) in golems.iter().zip(keywords) {
        assert_eq!(pt(&s, *golem), (3, 3));
        let c = s.characteristics(*golem).unwrap();
        assert!(c.types.contains(&CardType::Artifact) && c.colors.is_empty());
        let has: Vec<Keyword> = keywords
            .into_iter()
            .filter(|k| s.has_keyword(*golem, *k))
            .collect();
        assert_eq!(has, [keyword]);
    }
}

// ----- Underdark Rift ----------------------------------------------------------------------

fn rift(natural: u64, library: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERDARK_RIFT])
        .battlefield(P1, &[HILL_GIANT, PACIFISM, FOREST])
        .unknown_library(P1, library)
        .mana(P0, ManaType::White, 5)
        .build();
    let with = |id| use_ability(&s, P0, &UNDERDARK_RIFT, "Roll a d10", vec![obj(id)]);
    assert!(with(bf(&s, P1, &FOREST)).is_err());
    let s = with(bf(&s, P1, &HILL_GIANT)).unwrap();
    exiled(&s, &UNDERDARK_RIFT);
    resolve_top(&rigged(&s, 10, natural))
}

/// X cards stay above it, or it's put on the bottom.
#[test]
fn underdark_rift_buries_a_permanent() {
    for (natural, library, above) in [(1, 12, 1), (10, 12, 10), (7, 3, 3)] {
        let s = rift(natural, library);
        let giant = find_in_library(&s, P1, &HILL_GIANT).unwrap();
        let at = s.player(P1).library.iter().position(|id| *id == giant);
        assert_eq!(at, Some(above), "rolling {natural}");
    }
}

/// Ebony Fly: a later roll doesn't change an earlier one, and the latest
/// size stands.
#[test]
fn ebony_fly_rolls_again() {
    let s = Scenario::new()
        .battlefield(P0, &[EBONY_FLY])
        .mana(P0, ManaType::Red, 8)
        .build();
    let fly = bf(&s, P0, &EBONY_FLY);
    let roll = |s: &GameState, n| {
        let s = use_ability(&rigged(s, 6, n), P0, &EBONY_FLY, "Roll a d6", vec![]).unwrap();
        resolve_top(&s)
    };
    let s = option(&roll(&s, 5), P0, 1);
    assert_eq!(pt(&s, fly), (5, 5));
    let again = roll(&s, 2);
    assert_eq!(pt(&option(&again, P0, 0), fly), (5, 5));
    assert_eq!(pt(&option(&again, P0, 1), fly), (2, 2));
}

#[test]
fn phyrexian_triniform_leaves_three_golems() {
    let s = Scenario::new()
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(P1, &[PHYREXIAN_TRINIFORM])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    let golems: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Phyrexian Golem Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(golems.len(), 3);
    assert_eq!(pt(&s, golems[0]), (3, 3));
}

// ----- Commander's Plate -----

/// Rulings: without a commander it still gives +3/+3, but no protection.
#[test]
fn commanders_plate_without_a_commander() {
    let table = |plate: CardDefinition, mana: u32| {
        let s = Scenario::new()
            .permanent(P0, plate)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let plate = s.permanents().find(|o| o.card.name == "Commander's Plate");
        (plate.unwrap().id, bf(&s, P0, &GRIZZLY_BEARS), s)
    };
    let equips = |plate: CardDefinition, mana: u32| {
        let (plate, bears, s) = table(plate, mana);
        (0..s.abilities_of(plate).len()).find_map(|i| {
            let on = vec![Target::Object(bears)];
            let s = activate(&s, P0, plate, i, on, Payment::from_pool()).ok()?;
            Some((resolve_top(&s), bears))
        })
    };
    let plate = || cards::card(&COMMANDERS_PLATE).unwrap();
    assert!(equips(plate(), 4).is_none(), "equip commander {{3}}");
    let (s, bears) = equips(plate(), 5).unwrap();
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(
        !s.abilities_of(bears)
            .iter()
            .any(|a| matches!(a, Ability::ProtectionFrom(_)))
    );
    assert!(equips(with_commanders(&COMMANDERS_PLATE), 3).is_some());
}

/// Rule 701.7a: "create A, B, and C" is one creation (701.7a), so "if you would
/// create one or more artifact tokens" adds one Map to all three.
#[test]
fn triplicate_titan_creates_its_golems_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIPLICATE_TITAN, WORLDWALKER_HELM])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let titan = obj(bf(&s, P0, &TRIPLICATE_TITAN));
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![titan]));
    assert_eq!(count_named(&s, P0, "Golem Token"), 3);
    assert_eq!(count_named(&s, P0, "Map Token"), 1);
}

/// The X it was cast for: a Clown Robot for each odd result, a counter for
/// each even one.
#[test]
fn clown_car_unloads_clowns() {
    let s = Scenario::new()
        .hand(P0, &[CLOWN_CAR])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_x(&s, P0, &CLOWN_CAR, vec![], 4, Payment::from_pool());
    let s = resolve_top(&next_rolls(&resolve_top(&s), 6, &[1, 2, 3, 5]));
    let car = bf(&s, P0, &CLOWN_CAR);
    assert_eq!(
        s.object(car)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne),
        Some(&1)
    );
    assert!(!s.is_creature(car));
    let clowns = s
        .permanents()
        .filter(|o| o.card.name == "Clown Robot Token");
    assert_eq!(clowns.count(), 3);
    assert!(s.ability_list(car).iter().any(|a| *a == Ability::crew(2)));
}

/// Containment Construct: a card discarded into exile for madness and then
/// not cast goes to the graveyard, where the ability its discard triggered
/// finds it (400.7k, 702.35c).
#[test]
fn containment_construct_finds_a_card_not_cast_for_madness() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CONTAINMENT_CONSTRUCT])
        .permanent(P0, discarder())
        .hand(P0, &[FIERY_TEMPER])
        .build();
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &FIERY_TEMPER).unwrap(),
        )],
        ..Payment::default()
    };
    let source = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let discarded = activate(&s, P0, source, 0, vec![], discard).unwrap();
    // The player orders the two triggers (603.3b); every question but the
    // offer to cast it for madness is answered with "yes".
    let playable_after = |madness_first: bool| {
        let mut s = discarded.clone();
        let n = s.stack.len();
        let is_madness = |s: &GameState| {
            let stack = queries::stack::stack_view(s, None);
            stack[n - 1].source_name.as_deref() == Some("Fiery Temper")
        };
        if is_madness(&s) != madness_first {
            s.stack.swap(n - 1, n - 2);
        }
        while !s.stack.is_empty() || s.pending.is_some() {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::CastIfAble { .. },
                    ..
                }) => option(&s, P0, 0),
                Some(_) => option(&s, P0, 1),
                None => resolve_top(&s),
            };
        }
        let temper = s
            .objects
            .values()
            .find(|o| o.card.name == "Fiery Temper")
            .unwrap()
            .id;
        queries::can_cast(&s, temper, false, None)
    };
    assert!(playable_after(true));
    assert!(!playable_after(false), "it was in exile, not the graveyard");
}
