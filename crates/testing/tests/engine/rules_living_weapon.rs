//! Living weapon (keyword ability 702.92): "When this Equipment enters,
//! create a 0/0 black Phyrexian Germ creature token, then attach this
//! Equipment to it."

use crate::common::*;
use mtg_engine::*;

fn germ() -> CardDefinition {
    CardDefinition::creature_token(
        "Phyrexian Germ",
        &[Color::Black],
        &["Phyrexian", "Germ"],
        0,
        0,
    )
}

fn weapon() -> CardDefinition {
    CardDefinition::equipment(OracleId::new("test-weapon"), "Weapon", "{0}", "{2}")
        .with_ability(Ability::living_weapon(germ()))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}

fn germs(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Phyrexian Germ Token")
        .collect()
}

/// Rule 702.92a: the Germ is created and the Equipment attached to it; it
/// survives with the Equipment's bonus.
#[test]
fn rule_702_92a_living_weapon_equips_a_germ() {
    let s = Scenario::new().card_in_hand(P0, weapon()).build();
    let id = s.find_in_hand_named(P0, "Weapon").unwrap();
    let s = resolve_stack(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let g = germs(&s);
    assert_eq!(g.len(), 1);
    let weapon = s.find_on_battlefield_named(P0, "Weapon").unwrap();
    assert_eq!(s.object(weapon).unwrap().attached_to, Some(g[0]));
    assert_eq!(s.power(g[0]), Some(2));
}

/// Rules 702.92a / 704.5f: if the Equipment has left the battlefield before
/// the trigger resolves, the Germ is still created, nothing is attached,
/// and the 0/0 dies.
#[test]
fn rule_702_92a_germ_without_its_equipment_dies() {
    let shatter = CardDefinition::instant(OracleId::new("test-shatter"), "Shatter", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, weapon())
        .card_in_hand(P0, shatter)
        .build();
    let id = s.find_in_hand_named(P0, "Weapon").unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    let weapon = s.find_on_battlefield_named(P0, "Weapon").unwrap();
    let sh = s.find_in_hand_named(P0, "Shatter").unwrap();
    let s = cast_from(&s, P0, sh, vec![Target::Object(weapon)], Payment::default()).unwrap();
    let s = resolve_stack(&s);
    let s = act(&s, GameAction::pass(P0));
    assert!(germs(&s).is_empty());
    assert!(s.find_on_battlefield_named(P0, "Weapon").is_none());
}
