//! Awaken (rule 702.113): "Awaken N—[cost]" is an alternative cost
//! (118.9), and, if it was paid, a target land you control that becomes a
//! 0/0 Elemental creature with haste with N +1/+1 counters as the spell
//! resolves (`CardDefinition::awaken`, `Effect::awaken_land`).

use crate::common::*;

use mtg_engine::*;

/// "Zap deals 2 damage to target creature. Awaken 2—{3}{R}".
fn zap() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-zap"), "Zap", "{1}{R}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .awaken(2, "{3}{R}")
}

fn position() -> (GameState, ObjectId, ObjectId, ObjectId) {
    let land = CardDefinition::land(OracleId::new("test-land"), "Land");
    let s = Scenario::new()
        .card_in_hand(P0, zap())
        .permanent(P0, land)
        .battlefield(P1, &[crate::cards::ids::GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Zap").unwrap();
    let land = s.find_on_battlefield_named(P0, "Land").unwrap();
    let bears = s
        .find_on_battlefield(P1, &crate::cards::ids::GRIZZLY_BEARS)
        .unwrap();
    (s, card, land, bears)
}

fn awakened() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// Rules 702.113a / 601.2c: cast for its mana cost, the spell has only its
/// own targets; the land target is chosen only when the awaken cost is
/// paid (702.113b).
#[test]
fn rule_702_113a_without_awaken_there_is_no_land_target() {
    let (s, card, land, bears) = position();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears), Target::Object(land)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P1, &crate::cards::ids::GRIZZLY_BEARS)
            .is_none()
    );
    assert!(!s.characteristics(land).unwrap().is_creature());
}

/// Rules 702.113a / 118.9: paying the awaken cost instead of the mana cost,
/// the spell also targets a land you control, which gets N +1/+1 counters
/// and becomes a 0/0 Elemental creature with haste that's still a land
/// (permanently, 611.2a).
#[test]
fn rule_702_113a_awaken_animates_the_target_land() {
    let (s, card, land, bears) = position();
    assert!(
        cast_from(&s, P0, card, vec![Target::Object(bears)], awakened()).is_err(),
        "the land target is required"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears), Target::Object(land)],
            awakened(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P1, &crate::cards::ids::GRIZZLY_BEARS)
            .is_none()
    );
    let c = s.characteristics(land).unwrap();
    assert!(c.is_creature() && c.is_land());
    assert!(c.subtypes.iter().any(|t| t == "Elemental"));
    assert_eq!((s.power(land), s.toughness(land)), (Some(2), Some(2)));
    assert!(s.has_keyword(land, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(
        s.characteristics(land).unwrap().is_creature(),
        "no duration"
    );
}

/// Rule 702.113a: a land target that's illegal as the spell resolves gets
/// nothing; the spell's other targets are still affected (608.2b).
#[test]
fn rule_702_113a_an_illegal_land_target_gets_nothing() {
    let (s, card, land, bears) = position();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bears), Target::Object(land)],
        awakened(),
    )
    .unwrap();
    // The land is no longer one P0 controls.
    let mut s = s;
    s.object_mut(land).unwrap().controller = P1;
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &crate::cards::ids::GRIZZLY_BEARS)
            .is_none()
    );
    assert!(!s.characteristics(land).unwrap().is_creature());
}
