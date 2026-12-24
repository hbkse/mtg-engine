//! Behaviour tests for the black cards of Conspiracy (CNS): each test plays the card and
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

/// The permanents `player` controls with this name, a token's without its
/// "Token" (rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|&id| {
            let its = s.characteristics(id).unwrap().name.clone();
            its.strip_suffix(" Token").unwrap_or(&its) == name
        })
        .collect()
}

/// Drakestown Forgotten: a counter for each creature card in all
/// graveyards; each counter removed gives -1/-1.
#[test]
fn drakestown_forgotten_counts_creature_cards_and_shrinks() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DRAKESTOWN_FORGOTTEN])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P1, &[HILL_GIANT, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &DRAKESTOWN_FORGOTTEN, vec![]);
    let zombie = bf(&s, P0, &DRAKESTOWN_FORGOTTEN);
    assert_eq!(plus(&s, zombie), 2);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = use_ability(&s, P0, &DRAKESTOWN_FORGOTTEN, "-1/-1", vec![obj(giant)]).unwrap();
    assert_eq!(plus(&s, zombie), 1);
    assert_eq!(pt(&resolve_top(&s), giant), (2, 2));
}

/// Ruling: entering from a graveyard, it counts itself.
#[test]
fn drakestown_forgotten_from_a_graveyard_counts_itself() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ZOMBIFY])
        .graveyard(P0, &[DRAKESTOWN_FORGOTTEN, GRIZZLY_BEARS])
        .build();
    let card = s.find_in_graveyard(P0, &DRAKESTOWN_FORGOTTEN).unwrap();
    let s = play(&s, P0, &ZOMBIFY, vec![obj(card)]);
    assert_eq!(plus(&s, bf(&s, P0, &DRAKESTOWN_FORGOTTEN)), 2);
}

/// Reign of the Pit: each player sacrifices a creature of their choice, the
/// caster choosing first; the Demon's X is their total power as they last
/// existed.
#[test]
fn reign_of_the_pit_sizes_the_demon_by_the_sacrificed_power() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REIGN_OF_THE_PIT])
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &REIGN_OF_THE_PIT, vec![]);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.object(bears).is_some(), "sacrificed together");
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let demon = all_named(&s, P0, "Demon")[0];
    assert_eq!(pt(&s, demon), (6, 6));
    assert!(s.has_keyword(demon, Keyword::Flying));
}

/// With no creature sacrificed, X is 0 and the Demon dies (rule 704.5f).
#[test]
fn reign_of_the_pit_with_no_creatures_makes_a_0_0() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REIGN_OF_THE_PIT])
        .build();
    let s = play(&s, P0, &REIGN_OF_THE_PIT, vec![]);
    assert!(all_named(&s, P0, "Demon").is_empty());
}

/// Bite of the Black Rose: -2/-2 to the opponents' creatures if sickness gets
/// more votes, else two cards discarded.
#[test]
fn bite_of_the_black_rose_sickens_or_maddens() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BITE_OF_THE_BLACK_ROSE])
        .hand(P1, &[SOL_RING, FOREST])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = play(&s, P0, &BITE_OF_THE_BLACK_ROSE, vec![]);
    let sick = option(&option(&s, P0, 0), P1, 0);
    assert!(sick.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(pt(&sick, bf(&sick, P1, &HILL_GIANT)), (1, 1));
    assert!(sick.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(sick.player(P1).hand.len(), 2);
    let mad = option(&option(&s, P0, 0), P1, 1);
    assert_eq!(mad.player(P1).hand.len(), 0);
    assert!(mad.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Tyrant's Choice: a sacrifice if death gets more votes, else 4 life; Grudge
/// Keeper: 2 life from an opponent who voted otherwise.
#[test]
fn tyrants_choice_and_grudge_keeper_punish_votes() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TYRANTS_CHOICE])
        .battlefield(P0, &[GRUDGE_KEEPER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &TYRANTS_CHOICE, vec![]);
    let death = option(&option(&s, P0, 0), P1, 0);
    assert!(death.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let death = resolve_stack(&death);
    assert_eq!(death.player(P1).life, 20, "they voted alike");
    let tied = option(&option(&s, P0, 0), P1, 1);
    assert_eq!(tied.player(P1).life, 16);
    assert_eq!(tied.stack.len(), 1);
    assert_eq!(resolve_top(&tied).player(P1).life, 14);
}
