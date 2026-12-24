//! Aetherdrift Commander (DRC) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn drcw_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn drcw_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// On Wings of Gold: Zombies and tokens you control get +1/+1 and fly (a
/// Zombie token once), and cards leaving your graveyard together make one
/// Zombie.
#[test]
fn on_wings_of_gold_lifts_zombies_and_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ON_WINGS_OF_GOLD, WALKING_CORPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[WALKING_CORPSE])
        .graveyard(P0, &[SHOCK, FOREST])
        .graveyard(P1, &[SHOCK])
        .hand(P0, &[TORMODS_CRYPT, TORMODS_CRYPT, RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .build();
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    assert_eq!(pt(&s, corpse), (3, 3));
    assert!(s.has_keyword(corpse, Keyword::Flying));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (2, 2), "neither a Zombie nor a token");
    assert!(!s.has_keyword(bears, Keyword::Flying));
    assert_eq!(pt(&s, bf(&s, P1, &WALKING_CORPSE)), (2, 2));

    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    for soldier in drcw_named(&s, P0, "Soldier Token") {
        assert_eq!(pt(&s, soldier), (2, 2));
        assert!(s.has_keyword(soldier, Keyword::Flying));
    }
    // An opponent's graveyard: nothing.
    let s = play(&s, P0, &TORMODS_CRYPT, vec![]);
    let theirs = use_ability(&s, P0, &TORMODS_CRYPT, "Exile", vec![Target::Player(P1)]).unwrap();
    assert!(resolve_top(&theirs).stack.is_empty());
    let s = use_ability(&s, P0, &TORMODS_CRYPT, "Exile", vec![Target::Player(P0)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "one trigger for the cards together");
    let s = resolve_top(&s);
    let zombies = drcw_named(&s, P0, "Zombie Token");
    assert_eq!(zombies.len(), 1);
    assert_eq!(pt(&s, zombies[0]), (2, 2), "once for a Zombie token");
}

/// Priest of the Crossing: at each end step, X counters on each creature
/// you control, X the creatures that died under your control this turn.
#[test]
fn priest_of_the_crossing_counts_your_dead() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PRIEST_OF_THE_CROSSING,
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                FOREST,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, WALKING_CORPSE])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let priest = bf(&s, P0, &PRIEST_OF_THE_CROSSING);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let one = play(&s, P0, &SHOCK, vec![Target::Object(mine)]);
    let one = play(&one, P0, &SHOCK, vec![Target::Object(theirs)]);
    let end = through_end_step(&one);
    assert_eq!(drcw_plus(&end, priest), 1, "theirs doesn't count");
    assert_eq!(drcw_plus(&end, corpse), 1);
    assert_eq!(drcw_plus(&end, bf(&end, P1, &WALKING_CORPSE)), 0);

    let two = play(&one, P0, &SHOCK, vec![Target::Object(corpse)]);
    let two = through_end_step(&two);
    assert_eq!(drcw_plus(&two, priest), 2);
    // The opponent's end step too: nothing died that turn.
    let next = advance_until(&two, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert_eq!(next.stack.len(), 1);
    assert_eq!(drcw_plus(&resolve_top(&next), priest), 2);
}

/// Renewed Solidarity: +1/+0 for the chosen type, and copies of the tokens
/// of that type that entered this turn.
#[test]
fn renewed_solidarity_copies_this_turns_tokens_of_the_type() {
    let s = Scenario::new()
        .hand(P0, &[RENEWED_SOLIDARITY, RAISE_THE_ALARM, SERVO_EXHIBITION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 7)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &RENEWED_SOLIDARITY, vec![]);
    let s = name(&s, P0, "Soldier");
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = play(&s, P0, &SERVO_EXHIBITION, vec![]);
    let soldiers = drcw_named(&s, P0, "Soldier Token");
    assert_eq!(pt(&s, soldiers[0]), (2, 1));
    assert_eq!(pt(&s, drcw_named(&s, P0, "Servo Token")[0]), (1, 1));
    let s = through_end_step(&s);
    assert_eq!(drcw_named(&s, P0, "Soldier Token").len(), 4);
    assert_eq!(drcw_named(&s, P0, "Servo Token").len(), 2, "another type");
    // On your next turn none of them entered this turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = through_end_step(&s);
    assert_eq!(drcw_named(&s, P0, "Soldier Token").len(), 4);
}

/// Wizened Mentor: an opponent's nonmana ability of a permanent, once each
/// turn.
#[test]
fn wizened_mentor_makes_one_zombie_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZENED_MENTOR, PRODIGAL_SORCERER])
        .battlefield(P1, &[PRODIGAL_SORCERER, ROD_OF_RUIN, FOREST])
        .active_player(P1)
        .mana(P1, ManaType::Red, 3)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let mana = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert!(mana.stack.is_empty(), "a mana ability");
    let tim = bf(&s, P1, &PRODIGAL_SORCERER);
    let i = ability_index(&s, tim, "damage");
    let s = activate(&s, P1, tim, i, vec![Target::Player(P0)], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "the trigger above the ability");
    let s = resolve_stack(&s);
    assert_eq!(drcw_named(&s, P0, "Zombie Token").len(), 1);
    let z = drcw_named(&s, P0, "Zombie Token")[0];
    assert_eq!(pt(&s, z), (1, 1));
    let s = use_ability(&s, P1, &ROD_OF_RUIN, "damage", vec![Target::Player(P0)]).unwrap();
    assert_eq!(s.stack.len(), 1, "only once each turn");
}

/// Wizened Mentor: your own abilities, and an ability of a card that isn't
/// a permanent, do nothing.
#[test]
fn wizened_mentor_ignores_your_abilities_and_cards_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZENED_MENTOR, PRODIGAL_SORCERER])
        .hand(P1, &[GLITTERING_MASSIF])
        .active_player(P1)
        .mana(P1, ManaType::Colorless, 2)
        .unknown_library(P1, 3)
        .build();
    let s = cycle(&s, P1, &GLITTERING_MASSIF);
    assert_eq!(s.stack.len(), 1, "cycling isn't a permanent's ability");
    let s = act(&resolve_top(&s), GameAction::pass(P1));
    let tim = bf(&s, P0, &PRODIGAL_SORCERER);
    let i = ability_index(&s, tim, "damage");
    let s = activate(&s, P0, tim, i, vec![Target::Player(P1)], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Wizened Mentor: a permanent that sacrificed itself to pay for the ability
/// was still a permanent.
#[test]
fn wizened_mentor_counts_a_sacrificed_permanents_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZENED_MENTOR])
        .battlefield(P1, &[EVOLVING_WILDS])
        .active_player(P1)
        .build();
    let wilds = bf(&s, P1, &EVOLVING_WILDS);
    let i = ability_index(&s, wilds, "Search");
    let s = activate(&s, P1, wilds, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
}
