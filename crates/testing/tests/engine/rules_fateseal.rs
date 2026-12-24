//! Fateseal (keyword action 701.29).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn fateseal_spell(n: i32) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-fateseal"), "Seal Fate", "{0}")
        .spell(vec![], Effect::fateseal(n))
}

/// A scry watcher: "Whenever you scry, you gain 1 life."
fn scry_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-scry-watcher"), "Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Scried).by(Who::You)),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you scry, you gain 1 life."),
    )
}

/// Rule 701.29a: the controller looks at the top N of the opponent's
/// library and puts the chosen ones on the bottom; the words say whose
/// library. Fatesealing isn't scrying (no "whenever you scry").
#[test]
fn rule_701_29a_fateseal_the_opponents_library() {
    let s = Scenario::new()
        .card_in_hand(P0, fateseal_spell(2))
        .permanent(P0, scry_watcher())
        .library(P1, &[FOREST, ISLAND, MOUNTAIN])
        .build();
    let id = s.find_in_hand_named(P0, "Seal Fate").unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::Fateseal { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the fateseal choice, got {:?}", s.pending);
    };
    assert_eq!(player, P0);
    assert_eq!(looked.len(), 2);
    assert_prompt_readable("fateseal", &s);
    let words = mtg_engine::queries::pending_description(&s).unwrap();
    let detail = words.detail.unwrap_or_default();
    assert!(!detail.contains("your library"), "{detail}");
    // The top card (Forest) goes to the bottom.
    let s = choose(&s, P0, vec![looked[0]]);
    let lib: Vec<String> = s
        .player(P1)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(lib, vec!["Island", "Mountain", "Forest"]);
    assert!(
        s.stack.is_empty(),
        "fatesealing doesn't trigger a scry watcher"
    );
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 701.29a: with an empty library there's nothing to choose.
#[test]
fn rule_701_29a_fateseal_an_empty_library() {
    let s = Scenario::new()
        .card_in_hand(P0, fateseal_spell(2))
        .library(P1, &[])
        .build();
    let id = s.find_in_hand_named(P0, "Seal Fate").unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none());
}
