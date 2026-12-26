//! The game's card table (`GameState::card_table`, `mtg_engine::card_table`):
//! a game carries every definition it may need — its cards and what they
//! can bring in, found by `CardDefinition::references` — and `apply` reads
//! definitions only from there. A definition the rules need that the table
//! lacks refuses the action with the missing oracle ids, before anything
//! changes, until it's added (`GameState::add_card_definitions`,
//! `card_table::apply_with_cards`).
//!
//! The cards these tests make with oracle ids of their own ("test-...")
//! are in no registry: only the state's table has them, so an `apply` that
//! finds them shows it reads the table, never a process-wide card source.

use crate::cards;
use crate::cards::ids::*;
use crate::cards::token_ids::CLUE;
use crate::common::*;
use mtg_engine::mechanics::dungeon::DUNGEONS;
use mtg_engine::*;
use std::collections::BTreeSet;

fn venture_card() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-venture"), "Test Venture", "{0}")
        .spell(vec![], Effect::venture())
}

/// A sorcery that creates a token that's a copy of the card `named`
/// (rule 111.11).
fn token_maker(named: &OracleId) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-maker"), "Test Maker", "{0}").spell(
        vec![],
        Effect::CreateNamedToken {
            player: PlayerRef::Controller,
            card: named.clone(),
            count: Amount::Fixed(1),
        },
    )
}

/// A card only this module defines: no registry has it.
fn private_card() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-private-card"),
        "Test Private Card",
        "{2}{G}",
        &["Beast"],
        3,
        3,
    )
}

fn ids(list: &[&OracleId]) -> BTreeSet<OracleId> {
    list.iter().map(|id| (*id).clone()).collect()
}

/// P0 casts the card named `name` from their hand for free.
fn cast_free(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap()
}

/// `CardDefinition::references`: the tokens a card creates (investigate's
/// Clue, 701.16a), the card a token copies by name (111.11), a meld card's
/// partner and combined back face and a back face's two cards (713.1,
/// 701.42), and what the rules bring in for an instruction (venture's
/// dungeons, 309.2a / 701.49a; endure's Spirit, 701.63a); nothing for a card that brings nothing in.
#[test]
fn references_name_what_a_card_can_bring_into_the_game() {
    let card = |id: &OracleId| cards::card(id).unwrap();
    assert!(card(&THRABEN_INSPECTOR).references().contains(&CLUE));
    assert!(card(&TARMOGOYF_NEST).references().contains(&TARMOGOYF));
    assert_eq!(
        card(&VANILLE_CHEERFUL_LCIE).references(),
        ids(&[&FANG_FEARLESS_LCIE, &RAGNAROK_DIVINE_DELIVERANCE])
    );
    assert_eq!(
        card(&RAGNAROK_DIVINE_DELIVERANCE).references(),
        ids(&[&VANILLE_CHEERFUL_LCIE, &FANG_FEARLESS_LCIE])
    );
    assert_eq!(
        venture_card().references(),
        DUNGEONS.iter().cloned().collect::<BTreeSet<_>>()
    );
    assert!(card(&LIGHTNING_BOLT).references().is_empty());
    let enduring = CardDefinition::sorcery(OracleId::new("test-endure"), "Test Endurer", "{W}")
        .spell(vec![], Effect::endure(Objects::This, Amount::Fixed(1)));
    assert_eq!(
        enduring.references(),
        BTreeSet::from([mtg_engine::mechanics::endure::SPIRIT])
    );
}

/// Setting up a game builds its table as the closure of its cards over
/// their references, from the registry: a scenario's and a new game's.
#[test]
fn setup_builds_the_table_from_the_games_cards_and_their_references() {
    let s = Scenario::new()
        .hand(P0, &[VANILLE_CHEERFUL_LCIE, TARMOGOYF_NEST])
        .library(P1, &[THRABEN_INSPECTOR])
        .card_in_hand(P0, venture_card())
        .build();
    let table: BTreeSet<OracleId> = s.card_table.iter().map(|(id, _)| id.clone()).collect();
    let mut expected = ids(&[
        &VANILLE_CHEERFUL_LCIE,
        &TARMOGOYF_NEST,
        &THRABEN_INSPECTOR,
        // What they bring in, and what that brings in.
        &FANG_FEARLESS_LCIE,
        &RAGNAROK_DIVINE_DELIVERANCE,
        &TARMOGOYF,
        &CLUE,
    ]);
    expected.extend(DUNGEONS.iter().cloned());
    assert!(
        expected.is_subset(&table),
        "missing {:?}",
        expected.difference(&table).collect::<Vec<_>>()
    );
    assert!(!table.contains(&LIGHTNING_BOLT));
    // The test card has an oracle id no registry has: kept as the game
    // holds it.
    assert!(table.contains(&OracleId::new("test-venture")));

    let game = GameState::new(GameConfig::two_player(
        cards::deck(&[FOREST, THRABEN_INSPECTOR]).unwrap(),
        cards::deck(&[FOREST, VANILLE_CHEERFUL_LCIE]).unwrap(),
    ))
    .unwrap();
    for id in [
        &FOREST,
        &THRABEN_INSPECTOR,
        &CLUE,
        &RAGNAROK_DIVINE_DELIVERANCE,
    ] {
        assert!(game.card_table.contains(id), "{id}");
    }
}

/// Rule 111.11: a token that's a copy of a named card has that card's
/// characteristics, from the game's card table. One the table lacks
/// refuses the action that would create it, naming the card, and changes
/// nothing; once its definition is added, the same action creates it.
#[test]
fn a_named_card_missing_from_the_table_refuses_until_its_definition_is_added() {
    let private = private_card();
    let id = private.oracle_id.clone().unwrap();
    let s = Scenario::new().card_in_hand(P0, token_maker(&id)).build();
    assert!(!s.card_table.contains(&id), "no registry has it");
    let s = act(&cast_free(&s, "Test Maker"), GameAction::pass(P0));
    let before = s.clone();
    // P1's pass resolves the spell.
    let refused = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE);
    assert_eq!(
        refused,
        Err(InvalidAction::MissingCards {
            cards: vec![id.clone()]
        })
    );
    assert_eq!(s, before, "apply never changes its input");
    // The refusal reads as words.
    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("test-private-card")
    );

    let mut s = s;
    s.add_card_definitions([private]);
    let s = act(&s, GameAction::pass(P1));
    let token = s
        .find_on_battlefield_named(P0, "Test Private Card")
        .expect("the token");
    let token = s.object(token).unwrap();
    assert!(token.card.is_token);
    assert_eq!((token.card.power, token.card.toughness), (Some(3), Some(3)));
}

/// `card_table::apply_with_cards` adds what an action needs from a card
/// source and sends the action again: what a client with every card at
/// hand does. Without the cards it still refuses.
#[test]
fn apply_with_cards_fetches_what_the_action_needs() {
    let private = private_card();
    let id = private.oracle_id.clone().unwrap();
    let s = Scenario::new().card_in_hand(P0, token_maker(&id)).build();
    let s = act(&cast_free(&s, "Test Maker"), GameAction::pass(P0));
    let source = |wanted: &OracleId| (*wanted == id).then(|| private.clone());
    let done =
        card_table::apply_with_cards(&s, GameAction::pass(P1), &ApplyFlags::NONE, &source).unwrap();
    assert!(done.card_table.contains(&id));
    assert!(
        done.find_on_battlefield_named(P0, "Test Private Card")
            .is_some()
    );
    let none = |_: &OracleId| None;
    assert!(matches!(
        card_table::apply_with_cards(&s, GameAction::pass(P1), &ApplyFlags::NONE, &none),
        Err(InvalidAction::MissingCards { .. })
    ));
}

/// The table without one dungeon: every other definition the game had.
fn without(s: &GameState, gone: &[OracleId]) -> GameState {
    let kept: Vec<CardDefinition> = s
        .card_table
        .iter()
        .filter(|(id, _)| !gone.contains(id))
        .map(|(_, c)| (**c).clone())
        .collect();
    let mut s = s.clone();
    s.card_table = CardTable::default();
    s.add_card_definitions(kept);
    s
}

/// Rules 309.2a / 701.49a: a player venturing with no dungeon chooses one
/// of the dungeons, which the card table carries for a card that ventures.
/// A state whose table lacks them refuses the venture, naming them.
#[test]
fn venturing_needs_the_dungeons_in_the_table() {
    let s = Scenario::new().card_in_hand(P0, venture_card()).build();
    let s = cast_free(&s, "Test Venture");
    let lacking = without(&s, &DUNGEONS[1..]);
    let resolved = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        apply(&s, GameAction::pass(P1), &ApplyFlags::NONE)
    };
    assert_eq!(
        resolved(&lacking),
        Err(InvalidAction::MissingCards {
            cards: DUNGEONS[1..].to_vec()
        })
    );
    let s = resolved(&s).unwrap();
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) if *options == DUNGEONS.to_vec()
    ));
    // The dungeons' names come from the table too.
    let labels = queries::choice_labels(&s);
    assert_eq!(labels.len(), 3);
    assert!(labels.iter().all(|l| !l.is_empty()), "{labels:?}");
}

/// Vanille and Fang on the battlefield with five lands paying {3}{B}{G},
/// at Vanille's first-main-phase meld trigger, asked to pay (as in
/// `rules_meld`).
fn vanille_trigger() -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[VANILLE_CHEERFUL_LCIE, FANG_FEARLESS_LCIE])
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    (resolve_top(&s), lands)
}

/// Rules 701.42a / 713.1a: the melded permanent's combined back face is
/// the definition in the game's card table (here one changed in the
/// table, to show it's the one read); a table without it refuses the
/// meld, naming it.
#[test]
fn meld_takes_the_combined_back_face_from_the_table() {
    let (s, lands) = vanille_trigger();
    let paid = |s: &GameState| {
        apply(
            s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::tap(&lands)),
            },
            &ApplyFlags::NONE,
        )
    };
    let lacking = without(&s, std::slice::from_ref(&RAGNAROK_DIVINE_DELIVERANCE));
    assert_eq!(
        paid(&lacking),
        Err(InvalidAction::MissingCards {
            cards: vec![RAGNAROK_DIVINE_DELIVERANCE]
        })
    );
    let mut changed = s.clone();
    let mut back = (**s.card_table.get(&RAGNAROK_DIVINE_DELIVERANCE).unwrap()).clone();
    back.name = "Test Ragnarok".into();
    changed.add_card_definitions([back]);
    let melded = paid(&changed).unwrap();
    assert!(
        melded
            .find_on_battlefield_named(P0, "Test Ragnarok")
            .is_some()
    );
}

/// Rule 201.4a: "choose a nonland card name" judges the named card by its
/// characteristics, so a card the game doesn't hold needs its definition:
/// refused with its oracle id until it's added. Any card may be named:
/// "choose a card name", with nothing to judge, takes the name of a card
/// the game doesn't hold as it is.
#[test]
fn a_card_named_for_a_choice_is_judged_by_its_definition() {
    let namer = |kind| {
        CardDefinition::sorcery(OracleId::new("test-namer"), "Test Namer", "{0}")
            .spell(vec![], Effect::ChooseCardName(kind))
    };
    let choose = |kind, name: &str| {
        let s = Scenario::new().card_in_hand(P0, namer(kind)).build();
        let s = resolve_top(&cast_free(&s, "Test Namer"));
        let action = GameAction::ChooseName {
            player: P0,
            name: name.into(),
        };
        (s.clone(), apply(&s, action, &ApplyFlags::NONE))
    };
    let (s, refused) = choose(EnterChoiceKind::NonlandCardName, "Lightning Bolt");
    assert!(!s.card_table.contains(&LIGHTNING_BOLT));
    assert_eq!(
        refused,
        Err(InvalidAction::MissingCards {
            cards: vec![LIGHTNING_BOLT]
        })
    );
    let mut s = s;
    s.add_card_definitions([cards::card(&LIGHTNING_BOLT).unwrap()]);
    let action = GameAction::ChooseName {
        player: P0,
        name: "lightning bolt".into(),
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_ok());
    let (_, named) = choose(EnterChoiceKind::CardName, "Lightning Bolt");
    assert!(named.is_ok(), "{named:?}");
}

/// `CardTable::asks_for_any_card`: whether a game can ask about cards it
/// doesn't hold, by having a player name any card (rule 201.4, as a card
/// resolves or enters) or by the names of all nonlegendary creature cards
/// (201.2a).
#[test]
fn a_table_says_whether_its_cards_ask_for_any_card() {
    let asks = |card: CardDefinition| {
        let s = Scenario::new().card_in_hand(P0, card).build();
        s.card_table.asks_for_any_card()
    };
    let spell = |effect| {
        CardDefinition::sorcery(OracleId::new("test-asker"), "Test Asker", "{0}")
            .spell(vec![], effect)
    };
    assert!(!asks(private_card()));
    assert!(!asks(venture_card()));
    assert!(!asks(token_maker(&LIGHTNING_BOLT)));
    assert!(asks(spell(Effect::ChooseCardName(
        EnterChoiceKind::CardName
    ))));
    assert!(asks(spell(Effect::ChooseCardName(
        EnterChoiceKind::NonlandCardName
    ))));
    let entering = |kind| private_card().with_ability(Ability::as_enters_choose(kind));
    assert!(asks(entering(EnterChoiceKind::CreatureCardName)));
    assert!(!asks(entering(EnterChoiceKind::Opponent)));
}

/// A player's view (`GameState::view_for`) doesn't list the cards they
/// can't see in its card table: it keeps what the cards they see can bring
/// in.
#[test]
fn a_players_view_lists_only_what_their_visible_cards_bring_in() {
    let s = Scenario::new()
        .hand(P0, &[TARMOGOYF_NEST])
        .hand(P1, &[THRABEN_INSPECTOR])
        .build();
    assert!(s.card_table.contains(&THRABEN_INSPECTOR));
    let view = s.view_for(P0);
    assert!(view.card_table.contains(&TARMOGOYF_NEST));
    assert!(view.card_table.contains(&TARMOGOYF));
    assert!(!view.card_table.contains(&THRABEN_INSPECTOR));
    assert!(!view.card_table.contains(&CLUE));
}
