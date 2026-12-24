//! Aftermath (rules 702.127, 709.3a): the aftermath half of a split card
//! may be cast from its owner's graveyard, can't be cast from any other
//! zone, and cast from a graveyard is exiled whenever it would leave the
//! stack. A test card is the vehicle: "Test Dusk {U}: Instant. Draw a
//! card." // "Test Dawn {1}{R}: Sorcery, aftermath. Test Dawn deals 2
//! damage to any target."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn split_id() -> OracleId {
    OracleId::new("test-dusk-dawn")
}

fn dusk_dawn() -> CardDefinition {
    let id = split_id();
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Test Dusk", "{U}").spell(vec![], Effect::draw(1)),
        CardDefinition::sorcery(id, "Test Dawn", "{1}{R}")
            .with_ability(Ability::aftermath())
            .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0)),
    )
}

fn cast_half(
    s: &GameState,
    card: ObjectId,
    half: SplitHalf,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card)
            .half(half)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Rules 702.127a / 709.3a: from the hand the first half is cast as usual,
/// but the aftermath half "can't be cast from any zone other than a
/// graveyard"; the first half resolves into the graveyard (608.2n).
#[test]
fn rule_702_127a_the_aftermath_half_cant_be_cast_from_a_hand() {
    let s = Scenario::new()
        .card_in_hand(P0, dusk_dawn())
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 3)
        .build();
    let card = s.find_in_hand(P0, &split_id()).unwrap();
    assert!(cast_half(&s, card, SplitHalf::Right, vec![Target::Player(P1)]).is_err());
    assert!(!queries::can_cast(&s, card, false, Some(SplitHalf::Right)));
    assert!(queries::can_cast(&s, card, false, Some(SplitHalf::Left)));
    let info = queries::cast_info(&s, card, false).unwrap();
    let castable: Vec<bool> = info.halves.iter().map(|h| h.castable).collect();
    assert_eq!(castable, vec![true, false]);
    let done = resolve_top(&cast_half(&s, card, SplitHalf::Left, vec![]).unwrap());
    assert!(done.find_in_graveyard(P0, &split_id()).is_some());
}

/// Rules 702.127a / 601.3: from its owner's graveyard the aftermath half
/// may be cast (and the first half may not, with nothing else allowing
/// it); cast from a graveyard, it's exiled as it leaves the stack, here by
/// resolving (608.2n).
#[test]
fn rule_702_127a_the_aftermath_half_is_cast_from_the_graveyard_then_exiled() {
    let s = Scenario::new()
        .card_in_graveyard(P0, dusk_dawn())
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard(P0, &split_id()).unwrap();
    assert!(cast_half(&s, card, SplitHalf::Left, vec![]).is_err());
    assert!(!queries::can_cast(&s, card, false, Some(SplitHalf::Left)));
    assert!(queries::can_cast(&s, card, false, Some(SplitHalf::Right)));
    let info = queries::cast_info(&s, card, false).unwrap();
    let castable: Vec<bool> = info.halves.iter().map(|h| h.castable).collect();
    assert_eq!(castable, vec![false, true]);
    let on_stack = cast_half(&s, card, SplitHalf::Right, vec![Target::Player(P1)]).unwrap();
    let c = on_stack.characteristics(spell_at(&on_stack, 0)).unwrap();
    assert_eq!(c.name, "Test Dawn");
    let done = resolve_top(&on_stack);
    assert_eq!(done.player(P1).life, 18);
    assert!(done.find_in_graveyard(P0, &split_id()).is_none());
    exiled(&done, &split_id());
}

/// Rule 702.127a: "exile it instead of putting it anywhere else any time
/// it would leave the stack": countered, it's exiled too (701.6a).
#[test]
fn rule_702_127a_a_countered_aftermath_half_is_exiled() {
    let s = Scenario::new()
        .card_in_graveyard(P0, dusk_dawn())
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard(P0, &split_id()).unwrap();
    let s = cast_half(&s, card, SplitHalf::Right, vec![Target::Player(P1)]).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P0, &split_id()).is_none());
    exiled(&s, &split_id());
}
