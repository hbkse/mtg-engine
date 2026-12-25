//! Behaviour tests for the colourless cards of Unfinity (UNF): each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mechanics::dice::RollOption;

use mtg_engine::*;

/// Each die gives its own bonus, and doubles double strike.
#[test]
fn celebr_8000_shows_what_it_rolled() {
    let s = Scenario::new().battlefield(P0, &[CELEBR_8000]).build();
    let robot = bf(&s, P0, &CELEBR_8000);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let all = [
        Keyword::Menace,
        Keyword::Vigilance,
        Keyword::Lifelink,
        Keyword::Flying,
        Keyword::Indestructible,
        Keyword::DoubleStrike,
    ];
    let rolled = |s: &GameState, dice: [u64; 2]| resolve_top(&next_rolls(s, 6, &dice));
    let has = |s: &GameState| -> Vec<Keyword> {
        all.into_iter()
            .filter(|k| s.has_keyword(robot, *k))
            .collect()
    };
    for (dice, bonus, keywords) in [
        ([1, 1], 2, vec![Keyword::DoubleStrike]),
        ([1, 2], 1, vec![Keyword::Menace]),
        ([3, 4], 0, vec![Keyword::Vigilance, Keyword::Lifelink]),
        ([6, 5], 0, vec![Keyword::Flying, Keyword::Indestructible]),
        ([5, 5], 0, vec![Keyword::Flying, Keyword::DoubleStrike]),
    ] {
        let s = rolled(&s, dice);
        assert_eq!(pt(&s, robot), (3 + bonus, 3 + bonus), "{dice:?}");
        assert_eq!(has(&s), keywords, "{dice:?}");
        assert_eq!(pt(&to_next_turn(&s), robot), (3, 3));
    }
    // A 7 gives nothing, but two of them are doubles.
    let s = Scenario::new()
        .battlefield(P0, &[XENOSQUIRRELS])
        .counters(P0, &XENOSQUIRRELS, CounterKind::PlusOnePlusOne, 3)
        .add_to(&s);
    let mut s = rolled(&s, [6, 6]);
    for _ in 0..2 {
        s = dice_answer(&s, |o| {
            matches!(
                o,
                RollOption::Change {
                    result: 6,
                    to: 7,
                    ..
                }
            )
        });
    }
    assert_eq!(s.pending, None);
    assert_eq!(has(&s), vec![Keyword::DoubleStrike]);
}

/// The bonus counts before the powers are compared, and a tie is enough.
#[test]
fn strength_testing_hammer_draws_for_the_greatest_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &STRENGTH_TESTING_HAMMER, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[CRAW_WURM])
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    for (result, drawn) in [(3, 0), (4, 1), (5, 1)] {
        let s = resolve_top(&next_rolls(&s, 6, &[result]));
        assert_eq!(pt(&s, bears), (2 + result as i32, 2));
        assert_eq!(s.player(P0).hand.len(), drawn, "rolled {result}");
    }
}
