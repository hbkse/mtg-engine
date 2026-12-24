//! Class cards (rule 717): the level designation, level-up abilities and
//! the abilities each level adds.

use crate::common::*;

use mtg_engine::*;

/// A Class with "{1}: Level 2 — Creatures you control get +1/+1" and
/// "{1}: Level 3 — When this Class becomes level 3, you gain 5 life."
/// Its abilities: 0 is the level 2 bar, 1 its static, 2 the level 3 bar, 3
/// the level 3 ability.
fn test_class() -> CardDefinition {
    CardDefinition::class(OracleId::new("test-class"), "Test Class", "{0}")
        .class_level(
            2,
            "{1}",
            vec![Ability::anthem(
                ObjectFilter::creature().you_control(),
                1,
                1,
            )],
        )
        .class_level(
            3,
            "{1}",
            vec![Ability::triggered(
                Trigger::this_class_becomes_level(3),
                vec![],
                Effect::gain_life(5),
            )],
        )
}

fn level_up(s: &GameState, class: ObjectId, bar: usize) -> Result<GameState, InvalidAction> {
    activate(s, P0, class, bar, vec![], Payment::from_pool())
}

fn level(s: &GameState, id: ObjectId) -> Option<u32> {
    s.object(id).unwrap().class_level
}

/// Rules 717.2 / 717.2a / 717.2d / 107.16 / 107.16a: a class level bar is an activated ability
/// (and a static one): a Class without a level is level 1; its level 2
/// bar raises it to 2 (the level 3 bar can't be activated yet: it needs
/// level 2), only as a sorcery, and can't be activated again at level 2.
#[test]
fn a_class_gains_levels_one_at_a_time_as_a_sorcery() {
    let s = Scenario::new()
        .permanent(P0, test_class())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let class = s.permanents().next().unwrap().id;
    assert_eq!(level(&s, class), None);
    assert!(
        level_up(&s, class, 2).is_err(),
        "level 3 needs the Class to be level 2"
    );
    let s = resolve_top(&level_up(&s, class, 0).unwrap());
    assert_eq!(level(&s, class), Some(2));
    assert!(
        level_up(&s, class, 0).is_err(),
        "level 2 needs the Class to be level 1"
    );

    // Rule 602.5d: only as a sorcery (not in the upkeep).
    let upkeep = Scenario::new()
        .permanent(P0, test_class())
        .mana(P0, ManaType::Colorless, 1)
        .step(Step::Upkeep)
        .build();
    let class = upkeep.permanents().next().unwrap().id;
    assert_eq!(
        level_up(&upkeep, class, 0).unwrap_err(),
        InvalidAction::SorceryTiming
    );
}

/// Rule 717.2a: "as long as this Class is level N or greater, it has
/// [abilities]": a level 2 ability works at level 2 and 3, not at 1.
#[test]
fn a_levels_abilities_apply_at_that_level_or_greater() {
    let power = |level: Option<u32>| {
        let mut sc = Scenario::new()
            .permanent(P0, test_class())
            .battlefield(P0, &[crate::cards::ids::BEAR_CUB]);
        if let Some(level) = level {
            sc = sc.class_level(P0, &OracleId::new("test-class"), level);
        }
        let s = sc.build();
        let bears = s
            .find_on_battlefield(P0, &crate::cards::ids::BEAR_CUB)
            .unwrap();
        s.power(bears).unwrap()
    };
    assert_eq!(power(None), 2);
    assert_eq!(power(Some(2)), 3);
    assert_eq!(power(Some(3)), 3);
}

/// "When this Class becomes level N" triggers as its level becomes N (the
/// ability it has from that level on sees the change).
#[test]
fn when_this_class_becomes_level_n_triggers() {
    let s = Scenario::new()
        .permanent(P0, test_class())
        .class_level(P0, &OracleId::new("test-class"), 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let class = s.permanents().next().unwrap().id;
    let s = resolve_top(&level_up(&s, class, 2).unwrap());
    assert_eq!(level(&s, class), Some(3));
    assert_eq!(s.stack.len(), 1, "the level 3 ability triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
}

/// Rules 717.2b / 400.7: the level is a designation on the permanent, not
/// a copiable characteristic of the card: the card returning to the
/// battlefield is a new object, level 1 again.
#[test]
fn a_class_that_leaves_the_battlefield_loses_its_level() {
    let bounce = CardDefinition::instant(OracleId::new("test-bounce"), "Test Bounce", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, test_class())
        .class_level(P0, &OracleId::new("test-class"), 3)
        .card_in_hand(P0, bounce)
        .build();
    let class = s.permanents().next().unwrap().id;
    let card = s.find_in_hand_named(P0, "Test Bounce").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(class)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let card = s.find_in_hand_named(P0, "Test Class").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let class = s.permanents().next().unwrap().id;
    assert_eq!(level(&s, class), None);
}
