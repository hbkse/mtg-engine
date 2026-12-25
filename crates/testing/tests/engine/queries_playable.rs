//! `queries::playable_cards` / `playable_lands` / `land_plays`: what a
//! player can play right now from any zone, lands (rules 305.1-305.3) and
//! spells, and their land plays this turn (305.2, 305.2a).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries::{self, PlayKind, PlayableCards};
use mtg_engine::*;

fn lands(p: &PlayableCards) -> Vec<ObjectId> {
    p.cards
        .iter()
        .filter(|c| c.kind == PlayKind::Land)
        .map(|c| c.object)
        .collect()
}

/// "You may play an additional land on each of your turns."
fn explorer() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-explorer"), "Explorer", "{0}")
        .with_ability(Ability::Static(StaticAbility::AdditionalLand))
}

/// Rules 305.2 / 305.2a: a land in hand is playable until the land play
/// is used, and again with an additional land play.
#[test]
fn a_land_in_hand_until_the_land_play_is_used() {
    let s = Scenario::new().hand(P0, &[FOREST, ISLAND]).build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let p = queries::playable_lands(&s, P0);
    assert_eq!(lands(&p), vec![forest, island]);
    let play = &p.cards[0];
    assert_eq!(play.label, "Play Forest");
    assert_eq!(play.zone, Zone::Hand(P0));
    assert!(apply(&s, play.action.clone(), &ApplyFlags::NONE).is_ok());
    assert_eq!(p.land_plays.played, 0);
    assert_eq!(p.land_plays.allowed, Some(1));
    assert_eq!(p.land_plays.remaining, Some(1));
    assert_eq!(p.land_plays.label, "1 land play left this turn");

    let s = play_land(&s, P0, &FOREST);
    let p = queries::playable_cards(&s, P0);
    assert!(lands(&p).is_empty());
    assert_eq!(p.land_plays.played, 1);
    assert_eq!(p.land_plays.remaining, Some(0));
    assert_eq!(p.land_plays.label, "No land plays left this turn");

    // An additional land play makes the Island playable again.
    let s = Scenario::new()
        .permanent(P0, explorer())
        .hand(P0, &[FOREST, ISLAND])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let p = queries::playable_cards(&s, P0);
    assert_eq!(lands(&p), vec![island]);
    assert_eq!(p.land_plays.allowed, Some(2));
    assert_eq!(p.land_plays.remaining, Some(1));
    let s = play_land(&s, P0, &ISLAND);
    assert!(lands(&queries::playable_lands(&s, P0)).is_empty());
}

/// Rule 305.1: a land in a graveyard only with a permission to play it
/// from there; spells are listed with the action that casts them.
#[test]
fn a_land_in_the_graveyard_with_a_permission() {
    let s = Scenario::new()
        .graveyard(P0, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let p = queries::playable_cards(&s, P0);
    assert!(lands(&p).is_empty());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let spells: Vec<_> = p
        .cards
        .iter()
        .filter(|c| c.kind == PlayKind::Spell)
        .collect();
    assert_eq!(spells.len(), 1);
    assert_eq!(spells[0].object, bolt);
    assert_eq!(spells[0].label, "Cast Lightning Bolt");
    assert!(apply(&s, spells[0].action.clone(), &ApplyFlags::NONE).is_ok());

    let s = Scenario::new()
        .battlefield(P0, &[ICETILL_EXPLORER])
        .graveyard(P0, &[FOREST])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let p = queries::playable_cards(&s, P0);
    assert_eq!(lands(&p), vec![forest]);
    assert_eq!(p.cards[0].zone, Zone::Graveyard(P0));
    assert_eq!(p.land_plays.allowed, Some(2));
    let s = act(&s, p.cards[0].action.clone());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Rule 305.1: the top card of the library with a permission to play
/// lands from there; the card below it isn't.
#[test]
fn a_land_on_top_of_the_library_with_a_permission() {
    let s = Scenario::new()
        .battlefield(P0, &[RADHA_HEART_OF_KELD])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let top = s.player(P0).library[0];
    let p = queries::playable_lands(&s, P0);
    assert_eq!(lands(&p), vec![top]);
    assert_eq!(p.cards[0].zone, Zone::Library(P0));
    // Without it, nothing.
    let s = Scenario::new().library(P0, &[FOREST, ISLAND]).build();
    assert!(lands(&queries::playable_lands(&s, P0)).is_empty());
}

/// Rules 305.3 / 505.6b: not on the opponent's turn, and not with a
/// spell on the stack.
#[test]
fn not_on_the_opponents_turn_or_with_a_nonempty_stack() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[FOREST])
        .build();
    // P1 passes with an empty stack: P0 holds priority in P1's main phase.
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    assert!(lands(&queries::playable_cards(&s, P0)).is_empty());

    let s = Scenario::new()
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(lands(&queries::playable_cards(&s, P0)).is_empty());
}

/// Rules 305.2a: "you may play any number of lands" has no limit.
#[test]
fn any_number_of_land_plays() {
    let rule = CardDefinition::enchantment(OracleId::new("test-any-lands"), "Any Lands", "{0}")
        .with_ability(Ability::Static(StaticAbility::AnyNumberOfLands));
    let s = Scenario::new()
        .permanent(P0, rule)
        .hand(P0, &[FOREST])
        .build();
    let p = queries::land_plays(&s, P0);
    assert_eq!(p.allowed, None);
    assert_eq!(p.remaining, None);
    assert_eq!(p.label, "Any number of land plays this turn");
}

/// Rules 118.9 / 702.34a: a card is offered for a cost only an effect gives
/// it: "target instant or sorcery card in your graveyard gains flashback
/// until end of turn. The flashback cost is equal to its mana cost."
#[test]
fn a_card_that_gained_flashback() {
    let recall = CardDefinition::instant(OracleId::new("test-recall"), "Recall", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Instant),
        )],
        Effect::GainFlashbackForManaCost {
            what: Objects::Target(0),
        },
    );
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .card_in_hand(P0, recall)
        .build();
    let bolt = s.player(P0).graveyard[0];
    let offered = |s: &GameState| {
        let p = queries::playable_cards(s, P0);
        p.cards.iter().any(|c| c.object == bolt)
    };
    assert!(!offered(&s));
    let recall = s.find_in_hand_named(P0, "Recall").unwrap();
    let cast = GameAction::cast(P0, recall)
        .targets(vec![Target::Object(bolt)])
        .build();
    let s = resolve_top(&apply(&s, cast, &ApplyFlags::NONE).unwrap());
    assert!(offered(&s));
}

/// Whether the card named `name` is among those `player` can play now, with
/// an action `apply` accepts.
fn offered(s: &GameState, player: PlayerId, name: &str) -> bool {
    queries::playable_cards(s, player).cards.iter().any(|c| {
        s.object(c.object).unwrap().card.name == name
            && apply(s, c.action.clone(), &ApplyFlags::NONE).is_ok()
    })
}

/// Rule 601.3c: "you may cast this spell as though it had flash if you pay
/// {2} more to cast it" is a way to cast it now when nothing else is, for
/// those who can pay the {2}.
#[test]
fn a_card_with_flash_for_more_mana() {
    let tides = CardDefinition::creature(
        OracleId::new("test-tides"),
        "Tides",
        "{U}{U}",
        &["Merfolk"],
        2,
        2,
    )
    .with_ability(Ability::FlashIfPaying("{2}".parse().unwrap()));
    let at = |step: Step, islands: usize| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &vec![ISLAND; islands])
            .card_in_hand(P0, tides.clone())
            .build()
    };
    assert!(offered(&at(Step::PrecombatMain, 2), P0, "Tides"));
    assert!(!offered(&at(Step::Upkeep, 3), P0, "Tides"));
    assert!(offered(&at(Step::Upkeep, 4), P0, "Tides"));
}

/// Rule 601.3: a card another player owns, in exile or on top of their
/// library, that a static ability lets this one play is offered to this
/// one, and what casting it asks for is asked of them.
#[test]
fn another_players_card_a_static_ability_lets_you_play() {
    let may_play = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter,
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::YourTurn),
            additional_costs: vec![],
            life_for_mana_value: false,
        })
    };
    let thief = CardDefinition::enchantment(OracleId::new("test-thief"), "Thief", "{0}")
        .with_ability(may_play(ObjectFilter::card_in_exile().opponent_controls()));
    let s = Scenario::new()
        .permanent(P0, thief)
        .battlefield(P0, &[MOUNTAIN])
        .exile(P1, &[LIGHTNING_BOLT, FOREST])
        .build();
    assert!(offered(&s, P0, "Lightning Bolt"));
    assert!(offered(&s, P0, "Forest"));
    assert!(!offered(&s, P1, "Lightning Bolt"));

    // Not without the ability, nor on another player's turn.
    let without = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .exile(P1, &[LIGHTNING_BOLT])
        .build();
    assert!(!offered(&without, P0, "Lightning Bolt"));
}

/// Rules 601.2c / 601.2f: "this spell costs {3} less to cast if it targets a
/// tapped creature": offered when only such a target makes it affordable,
/// with that target.
#[test]
fn a_spell_that_costs_less_with_the_right_target() {
    let rebuke = CardDefinition::instant(OracleId::new("test-rebuke"), "Rebuke", "{3}{R}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        );
    let at = |mountains: usize, tapped: bool| {
        let s = Scenario::new()
            .battlefield(P0, &vec![MOUNTAIN; mountains])
            .battlefield(P1, &[BEAR_CUB]);
        let s = match tapped {
            true => s.battlefield_tapped(P1, &[SERRA_ANGEL]),
            false => s.battlefield(P1, &[SERRA_ANGEL]),
        };
        s.card_in_hand(P0, rebuke.clone()).build()
    };
    assert!(!offered(&at(1, false), P0, "Rebuke"));
    assert!(offered(&at(4, false), P0, "Rebuke"));
    let s = at(1, true);
    assert!(offered(&s, P0, "Rebuke"));
    let cast = queries::playable_cards(&s, P0).cards[0].action.clone();
    let s = resolve_top(&apply(&s, cast, &ApplyFlags::NONE).unwrap());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}
