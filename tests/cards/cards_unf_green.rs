//! Behaviour tests for the green cards of Unfinity (UNF): each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mechanics::dice::RollOption;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn atomwheel_acrobats_grow_by_a_one_or_a_two() {
    let s = Scenario::new()
        .battlefield(P0, &[ATOMWHEEL_ACROBATS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let acrobats = bf(&s, P0, &ATOMWHEEL_ACROBATS);
    let i = ability_index(&s, acrobats, "{2}{G}");
    for (result, plus) in [(1, 1), (2, 2), (3, 0)] {
        let pay = Payment::from_pool();
        let s = activate(&s, P0, acrobats, i, vec![], pay).unwrap();
        let s = resolve_stack(&next_rolls(&s, 6, &[result]));
        assert_eq!(counters(&s, acrobats), plus, "rolled {result}");
    }
}

/// +X/+X for the most stored results alike (706.8), and any of them may be
/// rerolled at the beginning of combat.
#[test]
fn centaur_of_attention_stores_five_results() {
    let s = Scenario::new()
        .hand(P0, &[CENTAUR_OF_ATTENTION])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = play(&s, P0, &CENTAUR_OF_ATTENTION, vec![]);
    let centaur = bf(&s, P0, &CENTAUR_OF_ATTENTION);
    assert_eq!(pt(&s, centaur), (3, 3));
    let s = resolve_stack(&next_rolls(&s, 6, &[1, 1, 3, 3, 4]));
    assert_eq!(pt(&s, centaur), (5, 5));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&next_rolls(&s, 6, &[3, 6]));
    let reroll = |s: &GameState, value: i32| {
        dice_answer(
            s,
            |o| matches!(o, RollOption::Reroll { result } if result.value == value),
        )
    };
    let s = dice_answer(&reroll(&reroll(&s, 4), 1), |o| *o == RollOption::Keep);
    assert_eq!(pt(&s, centaur), (6, 6), "1 3 3 3 6");
}

/// Supertypes, card types and every subtype count.
#[test]
fn embiggen_counts_each_type() {
    let s = Scenario::new()
        .hand(P0, &[EMBIGGEN])
        .mana(P0, ManaType::Green, 1)
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, CELEBR_8000, MONOXA_MIDWAY_MANAGER, BRUSHWAGG],
        )
        .build();
    let after = |card: OracleId| {
        let id = bf(&s, P0, &card);
        pt(&play(&s, P0, &EMBIGGEN, vec![Target::Object(id)]), id)
    };
    assert_eq!(after(GRIZZLY_BEARS), (4, 4), "Creature, Bear");
    assert_eq!(after(CELEBR_8000), (7, 7), "Artifact Creature, Clown Robot");
    assert_eq!(after(MONOXA_MIDWAY_MANAGER), (7, 7), "legendary too");
    let brushwagg = vec![Target::Object(bf(&s, P0, &BRUSHWAGG))];
    assert!(try_cast(&s, P0, &EMBIGGEN, brushwagg, Payment::from_pool()).is_err());
}

/// Any number of cards within the total, lands for nothing, and it's exiled
/// even if none are returned.
#[test]
fn pair_o_dice_lost_returns_cards_within_the_total() {
    let s = Scenario::new()
        .hand(P0, &[PAIR_O_DICE_LOST])
        .mana(P0, ManaType::Green, 5)
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, BEAR_CUB])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let s = play(&next_rolls(&s, 6, &[2, 3]), P0, &PAIR_O_DICE_LOST, vec![]);
    let card = |c: OracleId| s.find_in_graveyard(P0, &c).unwrap();
    let pick = |objects| {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    let too_much = vec![card(GRIZZLY_BEARS), card(HILL_GIANT)];
    assert!(pick(too_much).is_err(), "6 is more than 5");
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(pick(vec![theirs]).is_err());
    let some = pick(vec![card(GRIZZLY_BEARS), card(BEAR_CUB), card(FOREST)]).unwrap();
    assert_eq!(some.player(P0).hand.len(), 3);
    exiled(&some, &PAIR_O_DICE_LOST);
    let none = pick(vec![]).unwrap();
    assert!(none.player(P0).hand.is_empty());
    exiled(&none, &PAIR_O_DICE_LOST);
}

/// Your third die each turn, among several at once or alone.
#[test]
fn resolute_veggiesaur_counts_to_three() {
    let s = Scenario::new()
        .battlefield(P0, &[RESOLUTE_VEGGIESAUR, MONOXA_MIDWAY_MANAGER])
        .hand(P0, &[PAIR_O_DICE_LOST])
        .mana(P0, ManaType::Green, 23)
        .build();
    let dinosaur = bf(&s, P0, &RESOLUTE_VEGGIESAUR);
    let monoxa = bf(&s, P0, &MONOXA_MIDWAY_MANAGER);
    assert!(s.has_keyword(dinosaur, Keyword::Trample));
    let i = ability_index(&s, monoxa, "{6}");
    let roll = |s: &GameState| {
        resolve_stack(&activate(s, P0, monoxa, i, vec![], Payment::from_pool()).unwrap())
    };
    let s = roll(&s);
    assert_eq!(counters(&s, dinosaur), 0);
    let s = resolve_stack(&play(&s, P0, &PAIR_O_DICE_LOST, vec![]));
    assert_eq!(counters(&s, dinosaur), 1, "the second and third at once");
    assert_eq!(counters(&roll(&s), dinosaur), 1, "not the fourth");
}

/// A Food without a Food's ability: its own rolls for the life.
#[test]
fn vegetation_abomination_is_eaten_for_the_result() {
    let s = Scenario::new()
        .battlefield(P0, &[VEGETATION_ABOMINATION])
        .build();
    let plant = bf(&s, P0, &VEGETATION_ABOMINATION);
    assert!(s.has_keyword(plant, Keyword::Deathtouch));
    let i = ability_index(&s, plant, "Roll a six-sided die");
    let s = activate(&s, P0, plant, i, vec![], Payment::default()).unwrap();
    assert!(s.find_in_graveyard(P0, &VEGETATION_ABOMINATION).is_some());
    let s = resolve_top(&next_rolls(&s, 6, &[5]));
    assert_eq!(s.player(P0).life, 25);
}
