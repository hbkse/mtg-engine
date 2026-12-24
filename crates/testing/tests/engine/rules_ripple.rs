//! Ripple (rule 702.60): when cast, reveal the top N cards; cast any with
//! the same name for free; the rest go on the bottom.

use crate::common::*;
use mtg_engine::*;

/// "Ripple 4. Surge deals 2 damage to any target." for {1}{R}.
fn surge() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-surge"), "Surge", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
        .with_ability(Ability::ripple(4))
}

fn other() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-other"), "Other", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}

fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => cards.clone(),
        _ => vec![],
    }
}

/// Library, top first: Surge, Other, Surge, Other, Surge (the fifth isn't
/// revealed). Surge in hand, mana for it.
fn position(granted: Option<CardDefinition>) -> GameState {
    let mut sc = Scenario::new()
        .card_in_hand(P0, surge())
        .mana(P0, ManaType::Red, 2);
    for c in [surge(), other(), surge(), other(), surge()] {
        sc = sc.card_in_library(P0, c);
    }
    if let Some(g) = granted {
        sc = sc.permanent(P0, g);
    }
    sc.build()
}

/// Rule 702.60a: the two same-named cards among the top four are offered;
/// both are cast free; the two others go to the bottom (ordered by the
/// controller, 401.4); the fifth card stays on top.
#[test]
fn rule_702_60a_cast_same_named_revealed_cards() {
    let s = position(None);
    let fifth = *s.player(P0).library.last().unwrap();
    let id = s.find_in_hand_named(P0, "Surge").unwrap();
    let s = cast_from(&s, P0, id, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    // The ripple trigger: reveal.
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let cards = offered(&s);
    assert_eq!(cards.len(), 2, "the two Surges among the top four");
    let s = cast_from(&s, P0, cards[0], vec![Target::Player(P1)], free()).unwrap();
    let rest = offered(&s);
    assert_eq!(rest.len(), 1);
    let mut s = cast_from(&s, P0, rest[0], vec![Target::Player(P1)], free()).unwrap();
    for _ in 0..30 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::OrderCards { cards, .. },
                ..
            }) => {
                let order = cards.clone();
                choose(&s, P0, order)
            }
            // The copies' own ripple triggers: decline.
            Some(_) => option(&s, P0, 0),
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 14, "three Surges");
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 3);
    assert_eq!(lib[0], fifth, "the unrevealed card is now on top");
    assert!(
        lib[1..]
            .iter()
            .all(|c| s.object(*c).unwrap().card.name == "Other")
    );
}

/// Rule 702.60a: "you may reveal": declined, nothing happens.
#[test]
fn rule_702_60a_ripple_is_optional() {
    let s = position(None);
    let top = s.player(P0).library.clone();
    let id = s.find_in_hand_named(P0, "Surge").unwrap();
    let s = cast_from(&s, P0, id, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P0).library, top);
}

/// Rules 702.60a-b: granted ripple ("spells you cast have ripple 4") on a
/// spell with its own: two separate triggers.
#[test]
fn rule_702_60b_each_instance_triggers() {
    let stone = CardDefinition::artifact(OracleId::new("test-stone"), "Stone", "{5}").with_ability(
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell(),
            ability: Box::new(Ability::ripple(4)),
        }),
    );
    let s = position(Some(stone));
    let id = s.find_in_hand_named(P0, "Surge").unwrap();
    let s = cast_from(&s, P0, id, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 3, "the spell and two ripple triggers");
}
