//! Behaviour tests for the blue cards of Unfinity (UNF): each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mechanics::dice::RollOption;

use mtg_engine::*;

/// Its controller chooses the roll the target ignores, once, this turn.
#[test]
fn bamboozling_beeble_ignores_a_roll_of_your_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[BAMBOOZLING_BEEBLE])
        .battlefield(P1, &[MONOXA_MIDWAY_MANAGER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Black, 12)
        .build();
    let beeble = bf(&s, P0, &BAMBOOZLING_BEEBLE);
    let monoxa = bf(&s, P1, &MONOXA_MIDWAY_MANAGER);
    let i = ability_index(&s, beeble, "The next time");
    let s = activate(
        &s,
        P0,
        beeble,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = act(&resolve_top(&s), GameAction::pass(P0));
    let i = ability_index(&s, monoxa, "{6}");
    let roll = |s: &GameState, naturals: &[u64]| {
        let s = activate(s, P1, monoxa, i, vec![], Payment::from_pool()).unwrap();
        resolve_top(&next_rolls(&s, 6, naturals))
    };
    let s = roll(&s, &[5, 2]);
    let (player, results, options) = dice_options(&s);
    assert_eq!((player, results, options.len()), (P0, vec![5, 2], 2));
    // The 5 never happened: Monoxa sees a 2 alone.
    let s = dice_answer(&s, |o| *o == RollOption::Ignore { result: 5 });
    assert!(s.stack.is_empty());
    let s = roll(&act(&s, GameAction::pass(P0)), &[3]);
    assert_eq!(s.pending, None, "only the next time");
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn bamboozling_beeble_has_protection_from_robots() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BAMBOOZLING_BEEBLE, GRIZZLY_BEARS])
        .battlefield(P1, &[ONE_CLOWN_BAND])
        .build();
    let beeble = bf(&s, P0, &BAMBOOZLING_BEEBLE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let band = bf(&s, P1, &ONE_CLOWN_BAND);
    let s = to_declare_blockers(&attack(&s, P0, &[beeble, bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(band, beeble)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(band, bears)]).is_ok());
}

/// Rolls after the creature is back; scries only for 1 to 3.
#[test]
fn boing_bounces_then_scries_on_a_low_roll() {
    let s = Scenario::new()
        .hand(P0, &[BOING])
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let boing = |n| resolve_top(&play_to_stack(&next_rolls(&s, 6, &[n]), &BOING, bears));
    let low = boing(3);
    assert!(low.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Scry { looked },
        ..
    }) = &low.pending
    else {
        panic!("{:?}", low.pending);
    };
    assert_eq!(looked.len(), 3);
    let high = boing(4);
    assert!(high.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(high.pending, None);
}

fn play_to_stack(s: &GameState, card: &OracleId, target: Target) -> GameState {
    cast(s, P0, card, vec![target], Payment::from_pool())
}

fn whacker(s: &GameState) -> ObjectId {
    bf(s, P0, &VEDALKEN_SQUIRREL_WHACKER)
}

/// The first roll is its power, the second its toughness, for good; another
/// one may exchange the first result before the second is rolled, and its own
/// ability doesn't work until it's there.
#[test]
fn vedalken_squirrel_whacker_rolls_its_power_and_toughness() {
    let s = Scenario::new()
        .hand(P0, &[VEDALKEN_SQUIRREL_WHACKER])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = play(
        &next_rolls(&s, 6, &[2, 5]),
        P0,
        &VEDALKEN_SQUIRREL_WHACKER,
        vec![],
    );
    assert_eq!(s.pending, None);
    let first = whacker(&s);
    assert_eq!(pt(&s, first), (2, 5));
    let s = Scenario::new()
        .hand(P0, &[VEDALKEN_SQUIRREL_WHACKER])
        .add_to(&s);
    let s = Scenario::new().mana(P0, ManaType::Blue, 4).add_to(&s);
    let s = resolve_top(&next_rolls(
        &cast(
            &s,
            P0,
            &VEDALKEN_SQUIRREL_WHACKER,
            vec![],
            Payment::from_pool(),
        ),
        6,
        &[6, 4],
    ));
    let (_, results, _) = dice_options(&s);
    assert_eq!(results, vec![6], "one roll at a time");
    let s = dice_answer(&s, |o| {
        matches!(
            o,
            RollOption::Exchange {
                result: 6,
                to: 2,
                toughness: false,
                ..
            }
        )
    });
    let (_, results, _) = dice_options(&s);
    assert_eq!(results, vec![4]);
    let s = dice_answer(&s, |o| *o == RollOption::Keep);
    assert_eq!(pt(&s, first), (6, 5));
    let second = s
        .find_all_on_battlefield(P0, &VEDALKEN_SQUIRREL_WHACKER)
        .into_iter()
        .find(|id| *id != first)
        .unwrap();
    assert_eq!(pt(&s, second), (2, 4));
}

/// The numbers it entered with are its own (707.2); a d20 isn't exchanged.
#[test]
fn vedalken_squirrel_whacker_leaves_other_dice_alone() {
    let s = Scenario::new()
        .hand(P0, &[VEDALKEN_SQUIRREL_WHACKER])
        .mana(P0, ManaType::Blue, 4)
        .battlefield(P0, &[ARDEN_ANGEL])
        .build();
    let s = play(
        &next_rolls(&s, 6, &[1, 3]),
        P0,
        &VEDALKEN_SQUIRREL_WHACKER,
        vec![],
    );
    let id = whacker(&s);
    let own = &s.object(id).unwrap().card;
    assert_eq!((own.power, own.toughness), (Some(1), Some(3)));
}
