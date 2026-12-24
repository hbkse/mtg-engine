//! Converting (rule 701.28), living metal (702.161) and More Than Meets the
//! Eye (702.162): a permanent that converts turns over, staying the same
//! object; living metal makes a Vehicle an artifact creature during its
//! controller's turn; More Than Meets the Eye casts the card with its back
//! face up for another cost.

use crate::common::*;
use mtg_engine::*;

const AUTOBOT: OracleId = OracleId::from_static("test-autobot");

/// "Test Autobot" {3}{W} 3/3 legendary Robot, More Than Meets the Eye
/// {1}{W}, "{0}: Convert this. If you do, draw a card." // "Test Truck"
/// 2/4 Vehicle, living metal, "When this enters, you gain 2 life."
fn autobot() -> CardDefinition {
    let mut front = CardDefinition::creature(AUTOBOT, "Test Autobot", "{3}{W}", &["Robot"], 3, 3);
    front.types = vec![CardType::Artifact, CardType::Creature];
    front
        .with_ability(Ability::more_than_meets_the_eye("{1}{W}"))
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::seq(vec![
                Effect::Convert(Objects::This).named("converted"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("converted"),
                        n: 1,
                    },
                    Effect::draw(1),
                ),
            ]),
        ))
        .with_back_face(
            CardDefinition::artifact(AUTOBOT, "Test Truck", "")
                .with_subtypes(&["Vehicle"])
                .with_pt(2, 4)
                .with_color_indicator(&[Color::White])
                .with_ability(Ability::living_metal())
                .with_ability(Ability::when_enters(Effect::gain_life(2))),
        )
}

fn converted() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::MoreThanMeetsTheEye),
        ..Payment::from_pool()
    }
}

/// Rules 702.162a / 712.6b / 712.10: cast converted from the hand, the
/// spell has its back face's characteristics and its front face's mana
/// value, and the permanent enters with its back face up.
#[test]
fn more_than_meets_the_eye_casts_the_card_converted() {
    let s = Scenario::new()
        .card_in_hand(P0, autobot())
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &AUTOBOT).unwrap();
    // {3}{W} can't be paid.
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = cast_from(&s, P0, card, vec![], converted()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{1}}{{W}}");
    let c = s.characteristics(spell_at(&s, 0)).unwrap();
    assert_eq!((c.name.as_str(), c.mana_value()), ("Test Truck", 4));
    // Rule 702.161a works on the battlefield only.
    assert!(!c.has_type(CardType::Creature));
    let s = resolve_top(&resolve_top(&s));
    let id = s.find_on_battlefield(P0, &AUTOBOT).unwrap();
    assert_eq!(face_name(&s, id), "Test Truck");
    assert_eq!(s.player(P0).life, 22, "its back face entered");
}

/// Rule 702.162a: it works in any zone the spell may be cast from, and
/// gives no permission to cast it from anywhere.
#[test]
fn more_than_meets_the_eye_gives_no_permission() {
    let s = Scenario::new()
        .card_in_graveyard(P0, autobot())
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_graveyard(P0, &AUTOBOT).unwrap();
    assert!(cast_from(&s, P0, card, vec![], converted()).is_err());
    // A card without it can't be cast that way.
    let s = Scenario::new()
        .hand(P0, &[crate::cards::ids::BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &crate::cards::ids::BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![], converted()).is_err());
}

/// Both ways of casting it are offered, each with its words.
#[test]
fn the_queries_offer_casting_it_converted() {
    let s = Scenario::new()
        .card_in_hand(P0, autobot())
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_hand(P0, &AUTOBOT).unwrap();
    let labels: Vec<(String, bool)> = queries::playable_cards(&s, P0)
        .cards
        .into_iter()
        .filter(|c| c.object == card)
        .map(|c| {
            apply(&s, c.action.clone(), &ApplyFlags::NONE).unwrap();
            (c.label, c.transformed)
        })
        .collect();
    assert_eq!(
        labels,
        vec![
            ("Cast Test Autobot".to_string(), false),
            (
                "Cast Test Truck (More Than Meets the Eye)".to_string(),
                true
            ),
        ]
    );
    let info = queries::cast_info(&s, card, false).unwrap();
    let option = &info.keyword_costs[0];
    assert_eq!(option.alternative, AlternativeCost::MoreThanMeetsTheEye);
    assert_eq!(option.keyword, "More Than Meets the Eye");
    assert!(!option.required);
    // With only {1}{W}, it can still be cast.
    let s = Scenario::new()
        .card_in_hand(P0, autobot())
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &AUTOBOT).unwrap();
    assert!(queries::can_cast(&s, card, false, None));
}

/// Rule 702.161a: during its controller's turn it's an artifact creature in
/// addition to its other types, with its printed power and toughness; not
/// during another player's.
#[test]
fn living_metal_makes_it_a_creature_during_your_turn() {
    for (active, creature) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .active_player(active)
            .permanent(P0, autobot().turned_over().unwrap())
            .build();
        let id = s.find_on_battlefield(P0, &AUTOBOT).unwrap();
        let c = s.characteristics(id).unwrap();
        assert_eq!(c.has_type(CardType::Creature), creature);
        assert!(c.has_type(CardType::Artifact));
        assert!(c.has_subtype("Vehicle"));
        assert_eq!((c.power, c.toughness), (Some(2), Some(4)));
    }
}

/// Rules 701.28a / 701.28c: a permanent that converts turns over and is
/// the same object; 701.28f: it doesn't by an ability of its own put on the
/// stack before it last converted. "If you do" follows only a conversion.
#[test]
fn a_permanent_converts_once_for_its_own_abilities() {
    let s = Scenario::new()
        .permanent(P0, autobot())
        .unknown_library(P0, 5)
        .build();
    let id = s.find_on_battlefield(P0, &AUTOBOT).unwrap();
    let ability = s
        .characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, id, ability, vec![], Payment::default()).unwrap();
    let s = activate(&s, P0, id, ability, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, id), "Test Truck");
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, id), "Test Truck");
    assert_eq!(s.player(P0).hand.len(), 1, "it didn't convert again");
}

/// Rules 701.27f / 701.28d: a permanent that isn't double-faced doesn't
/// convert; one that is triggers "transforms into" abilities.
#[test]
fn converting_is_transforming() {
    let convert = CardDefinition::instant(OracleId::new("test-convert"), "Test Convert", "{0}")
        .spell(
            vec![TargetSpec::permanent()],
            Effect::Convert(Objects::Target(0)),
        );
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Transformed)),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, autobot())
        .permanent(P0, watcher)
        .battlefield(P0, &[crate::cards::ids::BEAR_CUB])
        .card_in_hand(P0, convert.clone())
        .card_in_hand(P0, convert)
        .build();
    let id = s.find_on_battlefield(P0, &AUTOBOT).unwrap();
    let cub = s
        .find_on_battlefield(P0, &crate::cards::ids::BEAR_CUB)
        .unwrap();
    let mut s = s;
    for target in [cub, id] {
        let card = s.find_in_hand_named(P0, "Test Convert").unwrap();
        s = cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(target)],
            Payment::default(),
        )
        .unwrap();
        s = resolve_top(&s);
        if target == id {
            s = resolve_top(&s);
        }
    }
    assert_eq!(face_name(&s, id), "Test Truck");
    assert_eq!(s.player(P0).life, 21);
}
