//! Forgotten Realms Commander (AFC): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

use mtg_engine::rng::Rng;

/// A creature with this name, mana cost and size, and no abilities.
fn vanilla(name: &str, cost: &str, power: i32, toughness: i32) -> CardDefinition {
    let id = format!("test-{}", name.to_lowercase().replace(' ', "-"));
    CardDefinition::creature(OracleId::new(&id), name, cost, &["Test"], power, toughness)
}

/// The next die roll, of a die with this many sides, comes up `natural`.
fn rigged(s: &GameState, sides: u64, natural: u64) -> GameState {
    let seed = (0..100_000u64)
        .find(|seed| Rng::new(*seed).below(sides) + 1 == natural)
        .expect("a seed");
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

fn named_on(s: &GameState, player: PlayerId, name: &str) -> Option<ObjectId> {
    s.permanents()
        .find(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
}

fn damage_choice(s: &GameState) -> (PlayerId, u32, Target) {
    match s.pending.clone() {
        Some(Decision::AssignCombatDamage {
            player,
            amount,
            as_though_unblocked: Some(to),
            ..
        }) => (player, amount, to),
        other => panic!("expected the as-though-unblocked choice, got {other:?}"),
    }
}

/// Bag of Tricks: the first creature card with mana value equal to the
/// result enters, and the other revealed cards go to the bottom.
#[test]
fn bag_of_tricks_finds_a_creature_with_mana_value_equal_to_the_roll() {
    let s = Scenario::new()
        .battlefield(P0, &[BAG_OF_TRICKS])
        .library(P0, &[HILL_GIANT, SOL_RING, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Green, 5)
        .build();
    let use_it = |s: &GameState, roll: u64| {
        let t = use_ability(s, P0, &BAG_OF_TRICKS, "Roll a d8", vec![]).unwrap();
        resolve_top(&rigged(&t, 8, roll))
    };
    let t = use_it(&s, 2);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let library = &t.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(t.object(library[0]).unwrap().card.name, "Island");
    let t = use_it(&s, 4);
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let library = &t.player(P0).library;
    assert_eq!(t.object(library[0]).unwrap().card.name, "Sol Ring");
}

/// Bag of Tricks: with no such creature card, the whole library is revealed
/// and put back (a noncreature card with that mana value doesn't stop it).
#[test]
fn bag_of_tricks_finds_nothing_with_another_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[BAG_OF_TRICKS])
        .library(P0, &[SOL_RING, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Green, 5)
        .build();
    let t = use_ability(&s, P0, &BAG_OF_TRICKS, "Roll a d8", vec![]).unwrap();
    let t = resolve_top(&rigged(&t, 8, 1));
    assert_eq!(t.player(P0).library.len(), 3);
    assert_eq!(t.permanents().count(), 1);
}

/// Belt of Giant Strength: a base 10/10; bonuses and counters still apply.
#[test]
fn belt_of_giant_strength_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GLORIOUS_ANTHEM])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .attached(P0, &BELT_OF_GIANT_STRENGTH, P0, &GRIZZLY_BEARS)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (12, 12));
}

/// Belt of Giant Strength: equip {10}, less the target's power.
#[test]
fn belt_of_giant_strength_costs_less_by_the_targets_power() {
    let equip = |creature: CardDefinition, mana: u32| {
        let name = creature.name.clone();
        let s = Scenario::new()
            .battlefield(P0, &[BELT_OF_GIANT_STRENGTH])
            .permanent(P0, creature)
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let belt = bf(&s, P0, &BELT_OF_GIANT_STRENGTH);
        let to = named_on(&s, P0, &name).unwrap();
        let i = s
            .abilities_of(belt)
            .iter()
            .position(|a| matches!(a, Ability::EquipCostsLess { .. }))
            .unwrap();
        activate(
            &s,
            P0,
            belt,
            i,
            vec![Target::Object(to)],
            Payment::from_pool(),
        )
        .map(|s| pt(&resolve_top(&s), to))
    };
    let four = || vanilla("Four", "{4}", 4, 4);
    assert!(equip(four(), 5).is_err());
    assert_eq!(equip(four(), 6).unwrap(), (10, 10));
    assert_eq!(
        equip(vanilla("Twelve", "{9}", 12, 12), 0).unwrap(),
        (10, 10)
    );
    // A negative power reduces nothing.
    let weak = || vanilla("Weak", "{1}", -2, 4);
    assert!(equip(weak(), 9).is_err());
    assert_eq!(equip(weak(), 10).unwrap(), (10, 10));
}

/// Druid of Purification: you, then the opponent, each may choose one of
/// the opponent's artifacts and enchantments; both are destroyed.
#[test]
fn druid_of_purification_each_player_may_choose_one() {
    let s = Scenario::new()
        .hand(P0, &[DRUID_OF_PURIFICATION])
        .battlefield(P0, &[SHORT_SWORD])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let anthem = bf(&s, P1, &GLORIOUS_ANTHEM);
    let s = play(&s, P0, &DRUID_OF_PURIFICATION, vec![]);
    let s = resolve_top(&s);
    let candidates = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => (*player, candidates.clone()),
        other => panic!("expected a choice, got {other:?}"),
    };
    // Only what you don't control may be chosen, by either player.
    let (who, mut from) = candidates(&s);
    from.sort();
    let mut both = vec![ring, anthem];
    both.sort();
    assert_eq!((who, &from), (P0, &both));
    let mine = choose(&s, P0, vec![ring]);
    assert!(mine.find_on_battlefield(P1, &SOL_RING).is_some());
    let (who, from) = candidates(&mine);
    assert_eq!(who, P1);
    assert_eq!(from.len(), 2, "one already chosen may be chosen again");
    let t = choose(&mine, P1, vec![anthem]);
    assert!(t.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(t.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    let t = choose(&mine, P1, vec![ring]);
    assert!(t.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(t.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_some());
    let t = choose(&choose(&s, P0, vec![]), P1, vec![]);
    assert!(t.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(t.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(t.find_on_battlefield(P0, &SHORT_SWORD).is_some());
}

/// Indomitable Might: +3/+3 with flash, and the enchanted creature's
/// controller, whoever controls the Aura, may assign its damage as though it
/// weren't blocked: all of it or none.
#[test]
fn indomitable_might_lets_the_creatures_controller_choose() {
    // P1's Aura on P0's creature.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P1, &INDOMITABLE_MIGHT, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(pt(&s, bears), (5, 5));
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = advance_until(&block(&s, P1, giant, bears), |s| s.pending.is_some());
    let (player, amount, to) = damage_choice(&s);
    assert_eq!((player, amount), (P0, 5));
    let assign = |assignment: Vec<(Target, u32)>| {
        apply(
            &s,
            GameAction::AssignCombatDamage {
                player: P0,
                assignment: assignment
                    .into_iter()
                    .map(|(target, amount)| DamageAssignment { target, amount })
                    .collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    let t = assign(vec![(to, 5)]).unwrap();
    assert_eq!(t.player(P1).life, 15);
    // The blocker still deals its damage.
    assert_eq!(t.object(bears).unwrap().damage, 3);
    let t = assign(vec![(Target::Object(giant), 5)]).unwrap();
    assert_eq!(t.player(P1).life, 20);
    assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(assign(vec![(Target::Object(giant), 3), (to, 2)]).is_err());
}

/// Indomitable Might has flash.
#[test]
fn indomitable_might_can_be_cast_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[INDOMITABLE_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &INDOMITABLE_MIGHT, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (5, 5));
}

/// Song of Inspiration: the cards return either way; 15 or more with their
/// total mana value added gains that much life.
#[test]
fn song_of_inspiration_adds_the_mana_values_to_the_roll() {
    let s = Scenario::new()
        .hand(P0, &[SONG_OF_INSPIRATION])
        .graveyard(P0, &[HILL_GIANT, SOL_RING, LIGHTNING_BOLT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let sing = |targets: &[ObjectId], roll: u64| {
        let targets = targets.iter().map(|t| Target::Object(*t)).collect();
        let t = cast(&s, P0, &SONG_OF_INSPIRATION, targets, Payment::from_pool());
        resolve_top(&rigged(&t, 20, roll))
    };
    let both = |t: &GameState| {
        t.find_in_hand(P0, &HILL_GIANT).is_some() && t.find_in_hand(P0, &SOL_RING).is_some()
    };
    // 9 + 5 is 14, 10 + 5 is 15, and 20 + 5 is still "15+".
    for (roll, life) in [(9, 20), (10, 25), (20, 25)] {
        let t = sing(&[giant, ring], roll);
        assert!(both(&t), "roll {roll}");
        assert_eq!(t.player(P0).life, life, "roll {roll}");
    }
    let t = sing(&[giant], 11);
    assert_eq!(t.player(P0).life, 24);
    assert!(t.find_in_graveyard(P0, &SOL_RING).is_some());
    // "Up to two": none.
    assert_eq!(sing(&[], 20).player(P0).life, 20);
    // Only your permanent cards.
    for wrong in [
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap(),
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap(),
    ] {
        assert!(
            try_cast(
                &s,
                P0,
                &SONG_OF_INSPIRATION,
                vec![Target::Object(wrong)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

/// The next dice, with this many sides, come up `naturals`.
fn rigged_all(s: &GameState, sides: u64, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = Rng::new(*seed);
            naturals.iter().all(|n| r.below(sides) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

/// Wild Endeavor: Beasts for the chosen result, up to that many basic lands,
/// tapped, for the other.
#[test]
fn wild_endeavor_makes_beasts_and_finds_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WILD_ENDEAVOR])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS, PLAINS])
        .build();
    let s = cast(&s, P0, &WILD_ENDEAVOR, vec![], Payment::from_pool());
    let s = resolve_top(&rigged_all(&s, 4, &[4, 2]));
    let s = option(&s, P0, 0);
    let beasts: Vec<_> = s.permanents().filter(|o| o.card.is_token).collect();
    assert_eq!(beasts.len(), 4);
    assert!(beasts.iter().all(|o| pt(&s, o.id) == (3, 3)));
    let [forest, island, plains, bears] =
        [&FOREST, &ISLAND, &PLAINS, &GRIZZLY_BEARS].map(|c| find_in_library(&s, P0, c).unwrap());
    for wrong in [vec![forest, island, plains], vec![bears]] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: wrong,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let two = choose(&s, P0, vec![forest, plains]);
    for land in [&FOREST, &PLAINS] {
        assert!(two.object(bf(&two, P0, land)).unwrap().tapped);
    }
    assert_eq!(two.player(P0).library.len(), 2);
    assert_eq!(choose(&s, P0, vec![island]).player(P0).library.len(), 3);
}

/// Neverwinter Hydra: X dice as it enters, the total as counters; it's a
/// 0/0 for X = 0, and an extra die is one more for the whole roll.
#[test]
fn neverwinter_hydra_rolls_x_dice_as_it_enters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[NEVERWINTER_HYDRA])
        .build();
    let three = cast_x(&s, P0, &NEVERWINTER_HYDRA, vec![], 3, Payment::from_pool());
    let three = resolve_top(&rigged_all(&three, 6, &[6, 1, 4]));
    let hydra = bf(&three, P0, &NEVERWINTER_HYDRA);
    assert_eq!(pt(&three, hydra), (11, 11));
    assert!(three.has_keyword(hydra, Keyword::Trample));
    let none = cast_x(&s, P0, &NEVERWINTER_HYDRA, vec![], 0, Payment::from_pool());
    let none = resolve_top(&none);
    assert!(none.find_on_battlefield(P0, &NEVERWINTER_HYDRA).is_none());
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PIXIE_GUIDE])
        .hand(P0, &[NEVERWINTER_HYDRA])
        .build();
    let s = cast_x(&s, P0, &NEVERWINTER_HYDRA, vec![], 2, Payment::from_pool());
    let s = resolve_top(&rigged_all(&s, 6, &[2, 5, 3]));
    assert_eq!(pt(&s, bf(&s, P0, &NEVERWINTER_HYDRA)), (8, 8));
}

/// Neverwinter Hydra: ward {4}.
#[test]
fn neverwinter_hydra_has_ward_four() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NEVERWINTER_HYDRA])
        .counters(P0, &NEVERWINTER_HYDRA, CounterKind::PlusOnePlusOne, 3)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 5)
        .build();
    let hydra = Target::Object(bf(&s, P0, &NEVERWINTER_HYDRA));
    let s = resolve_top(&cast(&s, P1, &SHOCK, vec![hydra], Payment::from_pool()));
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice { player: P1, choice: EffectChoice::PayCost { mana, .. } })
            if mana.to_string() == "{4}"
    ));
    assert!(pay(&s, P1, None).stack.is_empty(), "countered");
}
