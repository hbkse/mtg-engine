//! Rule 707.13: a copy of a card defined by name, created outside the game
//! from the card's Oracle text and cast as the ability resolves.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "{0}: Choose a card name that hasn't been chosen from among Lightning
/// Bolt, Grizzly Bears, and Giant Growth. Create a copy of the card with the
/// chosen name. You may cast the copy."
fn copier() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-copier"),
        "Test Copier",
        "{0}",
        &["Wizard"],
        5,
        5,
    )
    .with_ability(Ability::activated(
        vec![],
        vec![],
        Effect::CastCopyOfCardNotYetChosen {
            among: vec![LIGHTNING_BOLT, GRIZZLY_BEARS, GIANT_GROWTH],
        },
    ))
}

/// The labels of the names on offer.
fn offered(s: &GameState) -> Vec<String> {
    queries::choice_labels(s)
}

/// `player` activates the copier's ability, which resolves up to the choice
/// of a name.
fn activated(s: &GameState, player: PlayerId) -> GameState {
    let copier = s
        .permanents()
        .find(|o| o.card.name == "Test Copier")
        .unwrap()
        .id;
    resolve_top(&activate(s, player, copier, 0, vec![], Payment::default()).unwrap())
}

fn copy_offered(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, free: false },
            ..
        }) => *copy,
        other => panic!("not offered a copy: {other:?}"),
    }
}

/// Outside the game, the copy is castable for its costs as the ability
/// resolves, whatever its type; both players know which card it is, and a
/// permanent spell's copy becomes a token that wasn't created (111.13).
#[test]
fn a_copy_of_a_named_card_is_cast_for_its_costs() {
    let doubler = CardDefinition::enchantment(OracleId::new("test-doubler"), "Doubler", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::You,
                what: None,
            },
            instead: Instead::Double,
        }));
    let s = Scenario::new()
        .permanent(P0, copier())
        .permanent(P0, doubler)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = activated(&s, P0);
    assert_eq!(
        offered(&s),
        [
            "Copy Lightning Bolt",
            "Copy Grizzly Bears",
            "Copy Giant Growth"
        ]
    );
    let s = option(&s, P0, 1);
    let copy = copy_offered(&s);
    assert_eq!(s.object(copy).unwrap().zone, Zone::Outside(P0));
    assert!(s.visible_to(copy, P1));
    // 601.2h: it isn't free.
    let s = cast_from(&s, P0, copy, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_stack(&s);
    let bears: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears")
        .collect();
    assert_eq!(bears.len(), 1, "becoming a token isn't being created");
    assert!(bears[0].card.is_token);
}

/// A name chosen is never offered again by the same object, cast or not,
/// whoever controls it; a copy not cast ceases to exist; with every name
/// chosen, nothing happens.
#[test]
fn a_name_is_chosen_once_for_each_object() {
    let s = Scenario::new()
        .permanent(P0, copier())
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = option(&activated(&s, P0), P0, 0);
    let copy = copy_offered(&s);
    // Declined.
    let s = option(&s, P0, 0);
    assert!(s.object(copy).is_none());
    assert!(s.player(P0).sideboard.is_empty());
    let source = s
        .permanents()
        .find(|o| o.card.name == "Test Copier")
        .unwrap()
        .id;
    let s = give_away(&s, P0, source);
    let s = act(&s, GameAction::pass(P0));
    let s = activated(&s, P1);
    assert_eq!(offered(&s), ["Copy Grizzly Bears", "Copy Giant Growth"]);
    let s = option(&option(&s, P1, 0), P1, 0);
    // One left: nothing to choose.
    let s = act(&s, GameAction::pass(P0));
    let s = activated(&s, P1);
    copy_offered(&s);
    let s = option(&s, P1, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = activated(&s, P1);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

/// Rules 400.7 / 608.2h: two activations of one that has left the
/// battlefield still don't choose the same name twice; the new object it
/// becomes starts afresh.
#[test]
fn names_chosen_are_remembered_after_it_leaves() {
    let s = Scenario::new()
        .permanent(P0, copier())
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let source = s
        .permanents()
        .find(|o| o.card.name == "Test Copier")
        .unwrap()
        .id;
    let twice = |s: &GameState| activate(s, P0, source, 0, vec![], Payment::default()).unwrap();
    let s = twice(&twice(&s));
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(source)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(offered(&s).len(), 3);
    let s = option(&option(&s, P0, 1), P0, 0);
    let s = resolve_top(&s);
    assert_eq!(offered(&s), ["Copy Lightning Bolt", "Copy Giant Growth"]);
    let s = option(&option(&s, P0, 0), P0, 0);
    let card = s.find_in_hand_named(P0, "Test Copier").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(offered(&activated(&s, P0)).len(), 3);
}
