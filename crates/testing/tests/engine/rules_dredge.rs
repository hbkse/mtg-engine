//! Dredge (keyword ability 702.52): "As long as you have at least N cards
//! in your library, if you would draw a card, you may instead mill N cards
//! and return this card from your graveyard to your hand."

use crate::common::*;
use mtg_engine::*;

fn dredger(name: &str, n: u32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}{B}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(Ability::dredge(n))
}

fn draw_spell(n: i32) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-draw"), "Draw", "{0}")
        .spell(vec![], Effect::draw(n))
}

fn library(s: Scenario, n: usize) -> Scenario {
    (0..n).fold(s, |s, i| {
        s.card_in_library(
            P0,
            CardDefinition::sorcery(OracleId::new(format!("test-l{i}")), &format!("L{i}"), "{1}"),
        )
    })
}

fn cast_draw(s: &GameState) -> GameState {
    let id = s.find_in_hand_named(P0, "Draw").unwrap();
    resolve_top(&cast_from(s, P0, id, vec![], Payment::default()).unwrap())
}

fn in_hand(s: &GameState, name: &str) -> bool {
    s.find_in_hand_named(P0, name).is_some()
}

/// Rule 702.52a: the draw is replaced by milling N and returning the card.
#[test]
fn rule_702_52a_dredge_instead_of_drawing() {
    let s = library(
        Scenario::new()
            .card_in_hand(P0, draw_spell(1))
            .card_in_graveyard(P0, dredger("Dredger", 2)),
        3,
    )
    .build();
    let s = cast_draw(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ApplyReplacement { .. },
            ..
        })
    ));
    assert_prompt_readable("dredge", &s);
    assert_eq!(
        queries::pending_description(&s).unwrap().text,
        "Dredger: mill 2 cards, then return this to its owner's hand"
    );
    let s = option(&s, P0, 1);
    assert!(in_hand(&s, "Dredger"));
    assert!(!in_hand(&s, "L0"));
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Rule 702.52a: "you may": declining draws the card.
#[test]
fn rule_702_52a_declining_draws() {
    let s = library(
        Scenario::new()
            .card_in_hand(P0, draw_spell(1))
            .card_in_graveyard(P0, dredger("Dredger", 2)),
        3,
    )
    .build();
    let s = option(&cast_draw(&s), P0, 0);
    assert!(in_hand(&s, "L0"));
    assert!(!in_hand(&s, "Dredger"));
}

/// Rule 702.52b: with fewer than N cards in the library, it can't be used.
#[test]
fn rule_702_52b_not_enough_cards_in_library() {
    let s = library(
        Scenario::new()
            .card_in_hand(P0, draw_spell(1))
            .card_in_graveyard(P0, dredger("Dredger", 3)),
        2,
    )
    .build();
    let s = cast_draw(&s);
    assert!(s.pending.is_none());
    assert!(in_hand(&s, "L0"));
}

/// Rules 702.52a / 616.1: each draw is replaced separately; declining one
/// dredge card offers the other; a card milled by the first dredge may
/// replace the second draw.
#[test]
fn rule_702_52a_each_draw_and_each_dredge_card() {
    let s = library(
        Scenario::new()
            .card_in_hand(P0, draw_spell(2))
            .card_in_graveyard(P0, dredger("First", 1))
            .card_in_graveyard(P0, dredger("Second", 1)),
        4,
    )
    .build();
    let s = cast_draw(&s);
    // The first draw: decline one dredge card, take the other.
    let s = option(&s, P0, 0);
    assert!(s.pending.is_some(), "the other dredge card is offered");
    let s = option(&s, P0, 1);
    assert_eq!(
        usize::from(in_hand(&s, "First")) + usize::from(in_hand(&s, "Second")),
        1
    );
    // The second draw: the other one is still in the graveyard.
    let s = option(&s, P0, 1);
    assert!(in_hand(&s, "First") && in_hand(&s, "Second"));
    assert!(s.pending.is_none());
    assert!(!in_hand(&s, "L0"));
}

/// Rules 702.52a / 504.1: the draw step's draw is a draw too.
#[test]
fn rule_702_52a_dredge_in_the_draw_step() {
    let s = library(
        Scenario::new()
            .turn(2)
            .step(Step::Upkeep)
            .card_in_graveyard(P0, dredger("Dredger", 2)),
        3,
    )
    .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert!(s.pending.is_some());
    let s = option(&s, P0, 1);
    assert!(in_hand(&s, "Dredger"));
    assert_eq!(s.player(P0).library.len(), 1);
}

/// A Golgari Brownscale shape: "When this card is put into your hand from
/// your graveyard, you gain 2 life. Dredge 2".
fn brownscale() -> CardDefinition {
    dredger("Brownscale", 2).with_ability(
        Ability::triggered_from_graveyard(
            Trigger::this_card_moves(FilterZone::Graveyard, FilterZone::Hand),
            None,
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("When this card is put into your hand from your graveyard, you gain 2 life."),
    )
}

/// Rules 603.10a / 113.6b: a card's ability that works in the graveyard and
/// triggers on that card leaving it looks back: it triggers as the card is
/// put into a hand by dredge.
#[test]
fn rule_603_10a_trigger_on_leaving_the_graveyard_by_dredge() {
    let s = library(
        Scenario::new()
            .card_in_hand(P0, draw_spell(1))
            .card_in_graveyard(P0, brownscale()),
        3,
    )
    .build();
    let s = option(&cast_draw(&s), P0, 1);
    assert!(in_hand(&s, "Brownscale"));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 603.10a: likewise returned by an effect, for any reason; not when
/// it goes elsewhere.
#[test]
fn rule_603_10a_trigger_on_leaving_the_graveyard_by_an_effect() {
    let regrowth = CardDefinition::sorcery(OracleId::new("test-regrow"), "Regrow", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let banish = CardDefinition::sorcery(OracleId::new("test-banish"), "Banish", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, regrowth)
        .card_in_hand(P0, banish)
        .card_in_graveyard(P0, brownscale())
        .build();
    let card = s.player(P0).graveyard[0];
    let banish = s.find_in_hand_named(P0, "Banish").unwrap();
    let banished = resolve_stack(
        &cast_from(
            &s,
            P0,
            banish,
            vec![Target::Object(card)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(banished.stack.is_empty());
    assert_eq!(banished.player(P0).life, 20);
    let regrow = s.find_in_hand_named(P0, "Regrow").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            regrow,
            vec![Target::Object(card)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_hand(&s, "Brownscale"));
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 113.6b / 613.1f: dredge an effect grants a card in a graveyard
/// works there like its own ("land cards in your graveyard have dredge 2").
#[test]
fn rule_702_52a_granted_dredge() {
    let granter = CardDefinition::enchantment(OracleId::new("test-bloom"), "Bloom", "{1}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Land),
            ability: Box::new(Ability::dredge(2)),
        }));
    let s = |land: bool| {
        let card = if land {
            CardDefinition::land(OracleId::new("test-land"), "Field")
        } else {
            draw_spell(3)
        };
        library(
            Scenario::new()
                .permanent(P0, granter.clone())
                .card_in_hand(P0, draw_spell(1))
                .card_in_graveyard(P0, card),
            3,
        )
        .build()
    };
    let dredged = option(&cast_draw(&s(true)), P0, 1);
    assert!(in_hand(&dredged, "Field"));
    assert_eq!(dredged.player(P0).library.len(), 1);
    assert!(cast_draw(&s(false)).pending.is_none(), "not a land");
}
