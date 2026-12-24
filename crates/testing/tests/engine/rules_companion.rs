//! Companion (rule 702.139): a companion revealed from outside the game
//! before it begins if the starting deck meets its condition (103.2b,
//! 702.139a-b), then put into its owner's hand for {3} as a special action
//! any time they could cast a sorcery, once per game (116.2g).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mechanics::companion::CompanionCondition;
use mtg_engine::*;

const PET: OracleId = OracleId::from_static("test-companion-pet");

/// "Test Pet" {1}{G} 2/2: "Companion—Each creature card in your starting
/// deck has mana value 2 or less."
fn pet() -> CardDefinition {
    CardDefinition::creature(PET, "Test Pet", "{1}{G}", &["Cat"], 2, 2).with_ability(
        Ability::companion(CompanionCondition::EachCard {
            cards: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
            must: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(2),
        }),
    )
}

fn deck(cards: &[OracleId]) -> Vec<CardDefinition> {
    cards
        .iter()
        .map(|c| crate::cards::card(c).unwrap())
        .collect()
}

fn config(p0: Vec<CardDefinition>) -> GameConfig {
    GameConfig {
        shuffle: false,
        mulligans: false,
        starting_player: Some(P0),
        ..GameConfig::two_player(p0, deck(&[FOREST; 10]))
    }
}

/// Rules 103.2b / 702.139 / 702.139a-b: revealed only if the deck (the
/// sideboard set aside) meets the condition.
#[test]
fn a_companion_is_revealed_only_if_the_starting_deck_meets_its_condition() {
    let ok = config(deck(&[FOREST, GRIZZLY_BEARS, LLANOWAR_ELVES]))
        .with_sideboard(P0, vec![pet()])
        .with_companion(P0, 0);
    let s = GameState::new(ok).unwrap();
    assert_eq!(s.player(P0).companion, Some(PET));
    let bad = config(deck(&[FOREST, GRIZZLY_BEARS, SERRA_ANGEL]))
        .with_sideboard(P0, vec![pet()])
        .with_companion(P0, 0);
    assert_eq!(
        GameState::new(bad).unwrap_err(),
        SetupError::CompanionConditionNotMet(0)
    );
    let not = config(deck(&[FOREST]))
        .with_sideboard(P0, vec![crate::cards::card(&GRIZZLY_BEARS).unwrap()])
        .with_companion(P0, 0);
    assert_eq!(
        GameState::new(not).unwrap_err(),
        SetupError::NotACompanion(0)
    );
}

/// "Your starting deck contains at least twenty cards more than the minimum
/// deck size" (rule 100.2a: the format's minimum).
#[test]
fn a_deck_size_condition_counts_against_the_minimum_deck_size() {
    let yorion = || {
        CardDefinition::creature(
            OracleId::new("test-yorion"),
            "Test Nomad",
            "{3}",
            &["Bird"],
            4,
            5,
        )
        .with_ability(Ability::companion(
            CompanionCondition::MoreThanMinimumDeckSize(20),
        ))
    };
    let lands = |n| deck(&vec![FOREST; n]);
    let short = config(lands(79))
        .with_sideboard(P0, vec![yorion()])
        .with_companion(P0, 0);
    assert!(GameState::new(short).is_err());
    let long = config(lands(80))
        .with_sideboard(P0, vec![yorion()])
        .with_companion(P0, 0);
    assert!(GameState::new(long).is_ok());
    let limited = config(lands(60))
        .with_minimum_deck_size(40)
        .with_sideboard(P0, vec![yorion()])
        .with_companion(P0, 0);
    assert!(GameState::new(limited).is_ok());
}

/// Rules 116.2g / 702.139c: pay {3}: it comes into your hand, and stays in
/// the game; only with sorcery timing, once per game.
#[test]
fn a_companion_is_put_into_hand_for_three_once_per_game() {
    let s = Scenario::new()
        .companion(P0, pet())
        .mana(P0, ManaType::Green, 6)
        .build();
    let option = queries::companion_option(&s, P0).expect("offered");
    assert!(option.payable);
    assert_eq!(option.cost, "{3}");
    let s = apply(
        &s,
        GameAction::companion(P0, Payment::from_pool()),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3, "paid {{3}}");
    assert!(s.find_in_hand(P0, &PET).is_some());
    assert!(s.player(P0).sideboard.is_empty());
    assert!(queries::companion_option(&s, P0).is_none());
    assert!(
        apply(
            &s,
            GameAction::companion(P0, Payment::from_pool()),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn a_companion_is_put_into_hand_only_when_you_could_cast_a_sorcery() {
    // An opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .companion(P0, pet())
        .mana(P0, ManaType::Green, 3)
        .build();
    assert!(queries::companion_option(&s, P0).is_none());
    assert!(
        apply(
            &s,
            GameAction::companion(P0, Payment::from_pool()),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // A sideboard card that isn't the revealed companion.
    let s = Scenario::new()
        .sideboard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    assert!(
        apply(
            &s,
            GameAction::companion(P0, Payment::from_pool()),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}
