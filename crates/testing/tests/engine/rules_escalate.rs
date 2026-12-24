//! Escalate (rule 702.120): "For each mode you choose beyond the first as
//! you cast this spell, you pay an additional [cost]."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A sorcery for {R}: "Choose one or more — • You gain 1 life. • You gain
/// 2 life. • Draw a card." with escalate `costs`.
fn escalating(costs: Vec<Cost>) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-escalate"), "Test Escalate", "{R}")
        .modal_choose(
            3,
            false,
            vec![
                (vec![], Effect::gain_life(1)),
                (vec![], Effect::gain_life(2)),
                (vec![], Effect::draw(1)),
            ],
        )
        .choosing_at_least(1)
        .escalate_with(costs)
}

fn cast_modes(
    s: &GameState,
    modes: Vec<usize>,
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand_named(P0, "Test Escalate").unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional,
                ..Payment::from_pool()
            })
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Rules 702.120a / 601.2f: one mode costs the mana cost alone; each mode
/// beyond the first adds the escalate cost: two modes {1}{R}, three
/// {2}{R}.
#[test]
fn rule_702_120a_escalate_adds_its_cost_for_each_mode_beyond_the_first() {
    let board = |red| {
        Scenario::new()
            .card_in_hand(
                P0,
                escalating(vec![Cost::Mana(ManaCost::parse("{1}").unwrap())]),
            )
            .library(P0, &[FOREST; 3])
            .mana(P0, ManaType::Red, red)
            .build()
    };
    let one = cast_modes(&board(1), vec![2], vec![]).unwrap();
    assert!(one.player(P0).mana_pool.is_empty());
    assert!(cast_modes(&board(1), vec![0, 1], vec![]).is_err());
    let two = cast_modes(&board(2), vec![0, 1], vec![]).unwrap();
    assert!(two.player(P0).mana_pool.is_empty());
    assert!(cast_modes(&board(2), vec![0, 1, 2], vec![]).is_err());
    let three = cast_modes(&board(3), vec![0, 1, 2], vec![]).unwrap();
    assert!(three.player(P0).mana_pool.is_empty());
    let life = three.player(P0).life;
    let done = resolve_top(&three);
    assert_eq!(done.player(P0).life, life + 3);
}

/// Rules 702.120a / 601.2h: "Escalate—Discard a card": one discard for each
/// mode beyond the first.
#[test]
fn rule_702_120a_escalate_discards_a_card_for_each_extra_mode() {
    let s = Scenario::new()
        .card_in_hand(P0, escalating(vec![Cost::DiscardCard]))
        .hand(P0, &[FOREST, ISLAND])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(
        cast_modes(&s, vec![0, 1], vec![]).is_err(),
        "one discard due"
    );
    let two = cast_modes(&s, vec![0, 1], vec![AdditionalCost::Discard(forest)]).unwrap();
    assert!(two.find_in_graveyard(P0, &FOREST).is_some());
    assert!(
        cast_modes(&s, vec![0, 1, 2], vec![AdditionalCost::Discard(forest)]).is_err(),
        "two discards due"
    );
    let three = cast_modes(
        &s,
        vec![0, 1, 2],
        vec![
            AdditionalCost::Discard(forest),
            AdditionalCost::Discard(island),
        ],
    )
    .unwrap();
    assert!(three.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(
        cast_modes(&s, vec![0], vec![AdditionalCost::Discard(forest)]).is_err(),
        "no discard for one mode"
    );
}

/// Rules 702.120a / 601.2h: "Escalate—Tap an untapped creature you
/// control": one creature tapped for each mode beyond the first.
#[test]
fn rule_702_120a_escalate_taps_a_creature_for_each_extra_mode() {
    let tap = Cost::tap_matching(ObjectFilter::creature().you_control(), 1);
    let s = Scenario::new()
        .card_in_hand(P0, escalating(vec![tap]))
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(cast_modes(&s, vec![0, 1], vec![]).is_err());
    let two = cast_modes(&s, vec![0, 1], vec![AdditionalCost::Tap(vec![bears])]).unwrap();
    assert!(two.object(bears).unwrap().tapped);
    let three = cast_modes(
        &s,
        vec![0, 1, 2],
        vec![AdditionalCost::Tap(vec![bears, giant])],
    )
    .unwrap();
    assert!(three.object(giant).unwrap().tapped);
}

/// Rule 702.120a: `cast_info` shows the escalate cost, paid for each mode
/// beyond the first, with the choices it asks for.
#[test]
fn rule_702_120a_cast_info_shows_the_escalate_cost() {
    let s = Scenario::new()
        .card_in_hand(P0, escalating(vec![Cost::DiscardCard]))
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Escalate").unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    let escalate = info.escalate.expect("escalate shown");
    assert_eq!(escalate.costs.len(), 1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(escalate.costs[0].candidates.contains(&forest));
    assert!(!escalate.label.is_empty());
}
