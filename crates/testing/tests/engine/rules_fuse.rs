//! Fuse (rule 702.102): a split card with fuse cast from its owner's hand
//! may be cast as both halves at once, a fused split spell (702.102a) with
//! both halves' characteristics (702.102b, 709.4d), costing both halves'
//! mana costs (702.102c), following the left half's instructions and then
//! the right half's (702.102d). The test card: "Test Stab {R}: Instant.
//! Test Stab deals 2 damage to any target." // "Test Mend {1}{G}: Instant.
//! Target creature gets +3/+3 until end of turn. You gain 1 life. Fuse".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn fuse_id() -> OracleId {
    OracleId::new("test-stab-mend")
}

fn stab_mend() -> CardDefinition {
    let id = fuse_id();
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Test Stab", "{R}")
            .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0)),
        CardDefinition::instant(id, "Test Mend", "{1}{G}")
            .spell(
                vec![TargetSpec::creature()],
                Effect::seq(vec![Effect::pump(0, 3, 3), Effect::gain_life(1)]),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}

fn cast_fused(
    s: &GameState,
    card: ObjectId,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card)
            .fused()
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

fn position() -> GameState {
    Scenario::new()
        .card_in_hand(P0, stab_mend())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build()
}

/// Rules 702.102a-d: fused, the spell is both halves: its targets are the
/// left half's then the right half's, it costs both mana costs, and it
/// does the left half and then the right half.
#[test]
fn rule_702_102d_a_fused_spell_follows_both_halves_in_order() {
    let s = position();
    let card = s.find_in_hand(P0, &fuse_id()).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cast = cast_fused(&s, card, vec![Target::Object(elves), Target::Object(bears)])
        .expect("castable fused");
    assert!(cast.player(P0).mana_pool.is_empty(), "both costs paid");
    let spell = cast.stack.last().unwrap().source_object();
    let c = cast.characteristics(spell).unwrap();
    // Rules 702.102b / 709.4d: both halves' characteristics.
    assert_eq!(c.name, "Test Stab // Test Mend");
    assert_eq!(c.mana_value(), 3);
    assert_eq!(c.colors, vec![Color::Red, Color::Green]);
    let s = resolve_top(&cast);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.characteristics(bears).unwrap().power, Some(5));
    assert_eq!(s.player(P0).life, 21);
    assert!(
        s.find_in_graveyard(P0, &fuse_id()).is_some(),
        "the card goes to its owner's graveyard"
    );
}

/// Rule 702.102c: the total cost includes each half's mana cost, so the
/// mana for one half isn't enough.
#[test]
fn rule_702_102c_a_fused_spell_costs_both_halves() {
    let s = Scenario::new()
        .card_in_hand(P0, stab_mend())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &fuse_id()).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_fused(&s, card, vec![Target::Player(P1), Target::Object(bears)]).is_err());
}

/// Rule 702.102a: fuse applies only while the card is in a hand: cast from
/// a graveyard (a half that may be), it's one half only.
#[test]
fn rule_702_102a_fuse_only_from_hand() {
    let id = fuse_id();
    let card = CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Test Stab", "{R}")
            .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
            .with_ability(Ability::may_cast_this_from(FilterZone::Graveyard)),
        CardDefinition::instant(id.clone(), "Test Mend", "{1}{G}")
            .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, 3))
            .with_keywords(&[Keyword::Fuse]),
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, card)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_graveyard(P0, &id).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_fused(&s, card, vec![Target::Player(P1), Target::Object(bears)]).is_err());
    let one_half = GameAction::cast(P0, card)
        .half(SplitHalf::Left)
        .targets(vec![Target::Player(P1)])
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&s, one_half, &ApplyFlags::NONE).is_ok());
}

/// Rule 702.102a: a split card without fuse can't be cast fused.
#[test]
fn rule_702_102a_no_fuse_without_the_keyword() {
    let id = OracleId::new("test-plain-split");
    let card = CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Test Left", "{R}").spell(vec![], Effect::gain_life(1)),
        CardDefinition::instant(id.clone(), "Test Right", "{R}")
            .spell(vec![], Effect::gain_life(1)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &id).unwrap();
    assert!(cast_fused(&s, card, vec![]).is_err());
}

/// Rule 608.2b (fuse's ruling): with one half's target illegal on
/// resolution, the other half still resolves; the fused spell is
/// countered only when every target is illegal.
#[test]
fn rule_608_2b_one_halfs_illegal_target_the_other_half_resolves() {
    let s = Scenario::new()
        .card_in_hand(P0, stab_mend())
        .hand(P0, &[UNSUMMON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &fuse_id()).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cast = cast_fused(&s, card, vec![Target::Object(elves), Target::Object(bears)]).unwrap();
    // The elves leave before the spell resolves.
    let unsummon = cast.find_in_hand(P0, &UNSUMMON).unwrap();
    let cast = cast_from(
        &cast,
        P0,
        unsummon,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&cast));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.characteristics(bears).unwrap().power, Some(5));
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 702.102a: the query offers the fused cast, and each half alone.
#[test]
fn rule_702_102a_cast_info_offers_the_fused_spell() {
    let s = position();
    let card = s.find_in_hand(P0, &fuse_id()).unwrap();
    let info = queries::cast_info(&s, card, false).expect("cast info");
    assert_eq!(info.halves.len(), 2);
    let fused = info.fused.expect("a fused option");
    assert!(fused.castable);
    let options =
        queries::target_options(&s, P0, &queries::TargetQuery::spell(card).fused(true)).unwrap();
    assert_eq!(options.len(), 2, "both halves' targets");
    let action = queries::fused_action(&s, card).expect("castable fused");
    assert!(apply(&s, action, &ApplyFlags::NONE).is_ok());
}
