//! `queries::stack_view`: each spell and ability on the stack (rule 405)
//! as a client shows it — its card, name, text and targets in words.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries::{self, StackItemKind};
use mtg_engine::*;

/// Rules 112.1 / 601.2c: a spell on the stack is shown by its card's name,
/// with its card for an image and its targets in words; its text is its
/// card's (none given).
#[test]
fn stack_view_shows_a_spell_and_its_targets() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(queries::stack_view(&s, Some(P0)).is_empty());
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let stack = queries::stack_view(&s, Some(P0));
    assert_eq!(stack.len(), 1, "{stack:?}");
    let item = &stack[0];
    assert_eq!(item.index, 0);
    assert_eq!(item.kind, StackItemKind::Spell);
    assert_eq!(item.controller, P0);
    assert_eq!(item.card.as_ref(), Some(&LIGHTNING_BOLT));
    assert_eq!(item.label, "Lightning Bolt");
    assert_eq!(item.source_name.as_deref(), Some("Lightning Bolt"));
    assert_eq!(item.object, Some(s.stack[0].source_object()));
    assert_eq!(item.text, None);
    assert!(!item.copy);
    assert_eq!(item.targets.len(), 1);
    assert_eq!(item.targets[0].target, Target::Object(bear));
    assert_eq!(item.targets[0].label, "Bear Cub");
}

/// Rules 603.3 / 115.1: a triggered ability on the stack is shown by its
/// source, with its printed text and its target player in words for the
/// viewer; still once its source has left the battlefield (113.7a).
#[test]
fn stack_view_shows_a_triggered_ability_with_its_text() {
    let s = Scenario::new()
        .battlefield(P0, &[SCREAMING_NEMESIS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let nemesis = s.find_on_battlefield(P0, &SCREAMING_NEMESIS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(nemesis)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let stack = queries::stack_view(&s, Some(P0));
    assert_eq!(stack.len(), 1, "{stack:?}");
    let item = &stack[0];
    assert_eq!(item.kind, StackItemKind::TriggeredAbility);
    assert_eq!(item.label, "Triggered ability of Screaming Nemesis");
    assert_eq!(item.source_name.as_deref(), Some("Screaming Nemesis"));
    assert_eq!(item.card.as_ref(), Some(&SCREAMING_NEMESIS));
    assert_eq!(item.source, Some(nemesis));
    assert_eq!(item.text.as_deref(), s.stack[0].text.as_deref());
    assert!(item.text.as_deref().unwrap().starts_with("Whenever"));
    assert_eq!(item.targets[0].target, Target::Player(P1));
    assert_eq!(item.targets[0].label, "your opponent");
    let theirs = queries::stack_view(&s, Some(P1));
    assert_eq!(theirs[0].targets[0].label, "you");
    assert_readable("stack item", &item.label);
}

/// Rule 602.2: an activated ability on the stack is shown as its source's
/// ability, with its own object id (what "counter target activated
/// ability" targets).
#[test]
fn stack_view_shows_an_activated_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CRACKLING_WIT])
        .counters(P0, &RAL_CRACKLING_WIT, CounterKind::Loyalty, 6)
        .unknown_library(P0, 5)
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_CRACKLING_WIT).unwrap();
    let index = ability_index(&s, ral, "Draw three cards. You get an emblem");
    let s = activate(&s, P0, ral, index, vec![], Payment::default()).unwrap();
    let stack = queries::stack_view(&s, None);
    assert_eq!(stack.len(), 1, "{stack:?}");
    let item = &stack[0];
    assert_eq!(item.kind, StackItemKind::ActivatedAbility);
    assert_eq!(item.label, "Ability of Ral, Crackling Wit");
    assert_eq!(item.object, s.stack[0].ability_id);
    assert!(item.object.is_some());
    assert!(item.text.as_deref().unwrap().contains("You get an emblem"));
    assert!(item.targets.is_empty());
}

/// Rules 603.2 / 603.3b: abilities of one permanent that trigger at the same
/// time read alike, so each says which object its "it" is; one about its own
/// source says nothing more.
#[test]
fn stack_view_says_what_a_triggered_ability_is_about() {
    let captain = CardDefinition::creature(
        OracleId::new("test-captain"),
        "Captain",
        "{B}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().you_control()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature you control attacks, you gain 1 life."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .permanent(P0, captain)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let captain = s
        .battlefield
        .iter()
        .copied()
        .find(|id| *id != cub && *id != grizzly)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub, captain, grizzly], P1);
    let about: Vec<Vec<(Target, String)>> = queries::stack_view(&s, Some(P0))
        .into_iter()
        .map(|item| {
            let about = item.about.into_iter();
            about.map(|a| (a.target, a.label)).collect()
        })
        .collect();
    assert_eq!(
        about,
        [
            vec![(Target::Object(cub), "Bear Cub".to_string())],
            vec![],
            vec![(Target::Object(grizzly), "Grizzly Bears".to_string())],
        ]
    );
}
