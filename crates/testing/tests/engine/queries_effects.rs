//! `queries::effects_view`: what a client shows by the players because no
//! permanent or stack entry shows it — emblems (rule 114), effects on a
//! player (rules 113.1b, 611.2) and delayed triggered abilities (603.7).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries::{self, EffectViewKind};
use mtg_engine::state::DelayedAt;
use mtg_engine::*;

/// Screaming Nemesis: "If a player is dealt damage this way, they can't
/// gain life for the rest of the game." Rules 113.1b / 611.2a: the player
/// has the ability for the rest of the game, shown by them with the
/// card's text, its duration and its source, also once the Nemesis has
/// left the battlefield.
#[test]
fn effects_view_shows_a_rest_of_game_player_effect() {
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
    let s = resolve_top(&s);
    assert!(s.cant_gain_life(P1));
    let effects = queries::effects_view(&s, Some(P1));
    assert_eq!(effects.len(), 1, "{effects:?}");
    let e = &effects[0];
    assert_eq!(e.kind, EffectViewKind::Effect);
    assert_eq!(e.player, P1);
    assert_eq!(e.label, "Can't gain life");
    assert_eq!(e.duration.as_deref(), Some("for the rest of the game"));
    assert_eq!(e.source_name.as_deref(), Some("Screaming Nemesis"));
    assert_eq!(e.source_card.as_ref(), Some(&SCREAMING_NEMESIS));
    assert!(e.text.contains("can't gain life for the rest of the game"));
    for words in [&e.label, &e.text] {
        assert_readable("effect", words);
    }
    // The Nemesis is already in the graveyard (3 damage from the Bolt):
    // the effect stays shown with its source.
    assert!(s.find_in_graveyard(P0, &SCREAMING_NEMESIS).is_some());
}

/// Rule 114: an emblem is shown by its owner, with the text of the
/// ability that made it and its source.
#[test]
fn effects_view_shows_an_emblem() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CRACKLING_WIT])
        .counters(P0, &RAL_CRACKLING_WIT, CounterKind::Loyalty, 6)
        .unknown_library(P0, 5)
        .build();
    assert!(queries::effects_view(&s, Some(P0)).is_empty());
    let ral = s.find_on_battlefield(P0, &RAL_CRACKLING_WIT).unwrap();
    let index = ability_index(&s, ral, "Draw three cards. You get an emblem");
    let s = resolve_top(&activate(&s, P0, ral, index, vec![], Payment::default()).unwrap());
    let effects = queries::effects_view(&s, Some(P0));
    assert_eq!(effects.len(), 1, "{effects:?}");
    let e = &effects[0];
    assert_eq!(e.kind, EffectViewKind::Emblem);
    assert_eq!(e.player, P0);
    assert_eq!(e.label, "Emblem (Ral, Crackling Wit)");
    assert_eq!(e.source_card.as_ref(), Some(&RAL_CRACKLING_WIT));
    assert!(e.text.contains("You get an emblem"), "{}", e.text);
    assert_readable("emblem", &e.text);
}

/// Rule 603.7: a delayed triggered ability waiting for the next end step
/// is shown by its controller, with when it triggers, until it has.
#[test]
fn effects_view_shows_a_delayed_trigger_until_it_triggers() {
    let drawer = CardDefinition::creature(
        OracleId::new("test-delayed-drawer"),
        "Test Delayed Drawer",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::delayed(DelayedAt::NextEndStep, Effect::draw(1)),
        )
        .with_text("{T}: Draw a card at the beginning of the next end step."),
    );
    let mut g = Game::from(
        Scenario::new()
            .step(Step::PrecombatMain)
            .permanent(P0, drawer)
            .unknown_library(P0, 3),
    );
    let id =
        g.s.find_on_battlefield_named(P0, "Test Delayed Drawer")
            .unwrap();
    g.s = resolve_top(&activate(&g.s, P0, id, 0, vec![], Payment::default()).unwrap());
    let effects = queries::effects_view(&g.s, Some(P0));
    assert_eq!(effects.len(), 1, "{effects:?}");
    let e = &effects[0];
    assert_eq!(e.kind, EffectViewKind::DelayedTrigger);
    assert_eq!(e.player, P0);
    assert_eq!(
        e.when.as_deref(),
        Some("At the beginning of the next end step")
    );
    assert_eq!(
        e.text,
        "{T}: Draw a card at the beginning of the next end step."
    );
    assert_eq!(e.source_name.as_deref(), Some("Test Delayed Drawer"));
    assert_eq!(e.duration, None);
    g.advance_to(2, Step::Upkeep);
    assert!(queries::effects_view(&g.s, Some(P0)).is_empty());
}

/// Rule 611.2f: an effect waiting for a player's next spell this turn
/// (Overmaster: "The next instant or sorcery spell you cast this turn
/// can't be countered.") is shown by them in words.
#[test]
fn effects_view_shows_an_effect_on_the_next_spell() {
    let s = Scenario::new()
        .hand(P0, &[OVERMASTER])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &OVERMASTER, vec![], Payment::from_pool()));
    let effects = queries::effects_view(&s, Some(P0));
    assert_eq!(effects.len(), 1, "{effects:?}");
    assert_eq!(effects[0].label, "Next spell");
    assert_eq!(effects[0].duration.as_deref(), Some("this turn"));
    assert_readable("effect", &effects[0].text);
    assert_eq!(
        effects[0].text,
        "The next instant or sorcery spell you cast this turn can't be countered."
    );
}
