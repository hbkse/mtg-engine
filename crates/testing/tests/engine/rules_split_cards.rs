//! Split cards whose halves have their own type lines (rules 709.1-709.4):
//! the half cast is the spell, its type line included (709.3b), so an
//! instant half is cast at instant speed and a sorcery half at sorcery
//! speed (307.1); anywhere else the card has both halves' characteristics
//! (709.4). A test card is the vehicle: "Test Hush {U}: Instant. Draw a
//! card." // "Test Rush {1}{R}: Sorcery. Test Rush deals 2 damage to any
//! target."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn split_id() -> OracleId {
    OracleId::new("test-hush-rush")
}

fn hush_rush() -> CardDefinition {
    let id = split_id();
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Test Hush", "{U}").spell(vec![], Effect::draw(1)),
        CardDefinition::sorcery(id, "Test Rush", "{1}{R}")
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

/// Rules 709.4 / 709.4a-c: in a hand (and a graveyard) the card is both
/// halves combined: both names, the combined mana cost, and each half's
/// card type: an instant and a sorcery card.
#[test]
fn a_split_card_has_both_halves_types() {
    let s = Scenario::new().card_in_hand(P0, hush_rush()).build();
    let card = s.find_in_hand(P0, &split_id()).unwrap();
    let c = s.characteristics(card).unwrap();
    assert_eq!(c.name, "Test Hush // Test Rush");
    assert_eq!(c.mana_value(), 3);
    assert_eq!(c.types, vec![CardType::Instant, CardType::Sorcery]);
    assert!(!c.is_room());
}

/// Rules 709.3b / 307.1: the instant half is cast any time its caster has
/// priority (here in the beginning of combat step); the sorcery half only
/// in a main phase of their turn with an empty stack. On the stack the
/// spell is only the half cast, type line included.
#[test]
fn each_half_is_cast_with_its_own_timing() {
    let s = Scenario::new()
        .card_in_hand(P0, hush_rush())
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 3)
        .step(Step::BeginningOfCombat)
        .build();
    let card = s.find_in_hand(P0, &split_id()).unwrap();
    assert!(
        cast_half(&s, card, SplitHalf::Right, vec![Target::Player(P1)]).is_err(),
        "a sorcery outside a main phase"
    );
    assert!(!queries::can_cast(&s, card, false, Some(SplitHalf::Right)));
    assert!(queries::can_cast(&s, card, false, Some(SplitHalf::Left)));
    let info = queries::cast_info(&s, card, false).unwrap();
    let castable: Vec<bool> = info.halves.iter().map(|h| h.castable).collect();
    assert_eq!(castable, vec![true, false]);
    let on_stack = cast_half(&s, card, SplitHalf::Left, vec![]).unwrap();
    let c = on_stack.characteristics(spell_at(&on_stack, 0)).unwrap();
    assert_eq!(c.name, "Test Hush");
    assert_eq!(c.types, vec![CardType::Instant]);
    let hand = on_stack.player(P0).hand.len();
    let done = resolve_top(&on_stack);
    assert_eq!(done.player(P0).hand.len(), hand + 1);
    // Rule 709.4: in the graveyard it's both again.
    let gone = done.find_in_graveyard(P0, &split_id()).unwrap();
    let c = done.characteristics(gone).unwrap();
    assert_eq!(c.types, vec![CardType::Instant, CardType::Sorcery]);
}

/// Rules 709.3b / 307.1: in a main phase with an empty stack the sorcery
/// half is cast, a sorcery spell; the instant half can't be cast then only
/// for want of its mana.
#[test]
fn the_sorcery_half_is_cast_at_sorcery_speed() {
    let s = Scenario::new()
        .card_in_hand(P0, hush_rush())
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &split_id()).unwrap();
    assert!(queries::can_cast(&s, card, false, Some(SplitHalf::Right)));
    let on_stack = cast_half(&s, card, SplitHalf::Right, vec![Target::Player(P1)]).unwrap();
    let c = on_stack.characteristics(spell_at(&on_stack, 0)).unwrap();
    assert_eq!(c.types, vec![CardType::Sorcery]);
    assert_eq!(resolve_top(&on_stack).player(P1).life, 18);
    // Not while a spell is on the stack.
    let s = Scenario::new()
        .card_in_hand(P0, hush_rush())
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let card = s.find_in_hand(P0, &split_id()).unwrap();
    assert!(cast_half(&s, card, SplitHalf::Right, vec![Target::Player(P1)]).is_err());
}
