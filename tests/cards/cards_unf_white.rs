//! Behaviour tests for the white cards of Unfinity (UNF): each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn robots(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Clown Robot Token")
        .count()
}

/// The two just made count, and so does any other Robot you control, but not
/// an opponent's.
#[test]
fn clowning_around_makes_a_third_robot_on_a_low_roll() {
    let s = Scenario::new()
        .hand(P0, &[CLOWNING_AROUND])
        .mana(P0, ManaType::White, 2)
        .battlefield(P1, &[ONE_CLOWN_BAND])
        .build();
    for (result, made) in [(1, 3), (2, 3), (3, 2)] {
        let s = play(&next_rolls(&s, 6, &[result]), P0, &CLOWNING_AROUND, vec![]);
        assert_eq!(robots(&s), made, "rolled {result}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[ONE_CLOWN_BAND])
        .add_to(&s);
    let s = play(&next_rolls(&s, 6, &[3]), P0, &CLOWNING_AROUND, vec![]);
    assert_eq!(robots(&s), 3, "three Robots, one of them another card");
}

/// The first in line gets nothing, the next +1/+1, the third +2/+2, in the
/// order you choose; the opponent's creatures aren't in it.
#[test]
fn starlight_spectacular_lines_the_creatures_up() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[STARLIGHT_SPECTACULAR, GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let [bears, giant, cub] = [GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB].map(|c| bf(&s, P0, &c));
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![giant]);
    let s = choose(&s, P0, vec![cub]);
    // With one left there's nothing to choose.
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert_eq!(s.pending, None);
    assert_eq!(pt(&s, giant), (3, 3));
    assert_eq!(pt(&s, cub), (3, 3));
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(pt(&s, theirs), (2, 2));
}

/// Two of them each have their own line, and with no creatures there's none.
#[test]
fn starlight_spectaculars_count_separately() {
    let s = Scenario::new()
        .battlefield(P0, &[STARLIGHT_SPECTACULAR, STARLIGHT_SPECTACULAR])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let line = |s: &GameState, first: ObjectId, second: ObjectId| {
        let s = choose(&resolve_top(s), P0, vec![first]);
        match s.pending {
            Some(_) => choose(&s, P0, vec![second]),
            None => s,
        }
    };
    let same = line(&line(&s, giant, bears), giant, bears);
    assert_eq!((pt(&same, giant), pt(&same, bears)), ((3, 3), (4, 4)));
    let turned = line(&line(&s, giant, bears), bears, giant);
    assert_eq!((pt(&turned, giant), pt(&turned, bears)), ((4, 4), (3, 3)));
    let s = Scenario::new()
        .battlefield(P0, &[STARLIGHT_SPECTACULAR])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.pending, None);
}
