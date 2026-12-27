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
    // The ability's sentence about it, without the cost of what made it.
    assert_eq!(e.text, "Draw a card at the beginning of the next end step.");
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

/// Rules 726.2, 727.2, 702.131c, 702.179d, 122.1: what a player has is shown
/// by them with the card printed for it, and what it does if it does
/// anything.
#[test]
fn effects_view_shows_what_players_have() {
    let mut s = Scenario::new()
        .monarch(P0)
        .initiative(P1)
        .speed(P0, 2)
        .build();
    s.player_mut(P0).citys_blessing = true;
    s.player_mut(P0).counters.insert(CounterKind::energy(), 3);
    s.player_mut(P1).counters.insert(CounterKind::poison(), 9);
    s.player_mut(P1)
        .counters
        .insert(CounterKind::experience(), 0);
    let effects = queries::effects_view(&s, Some(P0));
    let shown: Vec<_> = effects
        .iter()
        .map(|e| (e.player, e.label.as_str(), e.count))
        .collect();
    assert_eq!(
        shown,
        [
            (P0, "The monarch", None),
            (P0, "City's blessing", None),
            (P0, "Speed 2", None),
            (P0, "energy", Some(3)),
            (P1, "The initiative", None),
            (P1, "poison", Some(9)),
        ]
    );
    for e in &effects {
        let card = e.card.as_ref().expect(&e.label);
        assert_eq!(e.count.is_some(), e.kind == EffectViewKind::Counters);
        assert_eq!(card.as_str().len(), 36, "{}", e.label);
        assert_eq!(e.other_face, e.label == "The initiative", "{}", e.label);
        if !e.text.is_empty() {
            assert_readable("what a player has", &e.text);
        }
    }
    let text = |label: &str| {
        let e = effects.iter().find(|e| e.label == label).unwrap();
        e.text.as_str()
    };
    assert_eq!(
        text("poison"),
        "A player with ten or more poison counters loses the game."
    );
    assert!(text("The monarch").contains("end step, that player draws a card"));
    assert_eq!(text("City's blessing"), "");
}

/// What a permanent is or has that its card doesn't show is said in words,
/// for as long as it lasts.
#[test]
fn board_view_says_what_a_permanent_has_gained() {
    let enchantment = |name: &str, ability| {
        CardDefinition::enchantment(OracleId::new(name), name, "{0}").with_ability(ability)
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HUMILITY])
        .build();
    let gained = |s: &GameState, card: &OracleId| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        queries::board_view(s)[&id.0].gained.clone()
    };
    assert_eq!(gained(&s, &HUMILITY), [] as [&str; 0]);
    // The Bears have no abilities to lose.
    assert_eq!(gained(&s, &GRIZZLY_BEARS), [] as [&str; 0]);

    let s = Scenario::new()
        .battlefield(P0, &[GIANT_SPIDER, GRIZZLY_BEARS])
        .permanent(
            P0,
            enchantment(
                "Test Haste",
                Ability::grant(ObjectFilter::creature().you_control(), Keyword::Haste),
            ),
        )
        .build();
    assert_eq!(gained(&s, &GRIZZLY_BEARS), ["haste"]);
    assert_eq!(gained(&s, &GIANT_SPIDER), ["haste"]);

    let s = Scenario::new()
        .battlefield(P0, &[GIANT_SPIDER, HUMILITY, OPALESCENCE])
        .build();
    assert_eq!(gained(&s, &GIANT_SPIDER), ["no abilities"]);
}

/// Rule 113.1b: an ability a resolving spell gives a player, which only the
/// spell's card has words for, is named after the card and says nothing in
/// place of them.
#[test]
fn effects_view_names_an_effect_without_words_after_its_card() {
    let spell = CardDefinition::instant(OracleId::new("test-stop"), "Test Stop", "{0}").spell(
        vec![],
        Effect::grant_player_abilities(vec![Ability::grant(
            ObjectFilter::creature(),
            Keyword::Haste,
        )]),
    );
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Test Stop").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let effects = queries::effects_view(&s, Some(P0));
    assert_eq!(effects.len(), 1, "{effects:?}");
    assert_eq!(effects[0].label, "Test Stop");
    assert_eq!(effects[0].text, "");
}

/// The same of everything an effect may change: types, colors, and what a
/// card that is printed legendary no longer is.
#[test]
fn board_view_says_every_kind_of_change() {
    use mtg_engine::effect::CharacteristicChanges;
    use mtg_engine::state::{ContinuousEffect, ContinuousEffectKind, Duration};
    let mut s = Scenario::new()
        .battlefield(P0, &[GIANT_SPIDER, ADELBERT_STEINER])
        .build();
    let spider = s.find_on_battlefield(P0, &GIANT_SPIDER).unwrap();
    let steiner = s.find_on_battlefield(P0, &ADELBERT_STEINER).unwrap();
    let change = |id, changes| ContinuousEffect {
        kind: ContinuousEffectKind::Characteristics(changes),
        affected: vec![id],
        duration: Duration::UntilEndOfTurn,
        timestamp: 1000,
        origin: None,
        key: None,
    };
    let of_the_spider = CharacteristicChanges {
        add_supertypes: vec![Supertype::Legendary],
        add_types: vec![CardType::Artifact],
        add_subtypes: vec!["Food".into()],
        set_colors: Some(vec![Color::Blue]),
        all_creature_types: true,
        ..Default::default()
    };
    let of_steiner = CharacteristicChanges {
        lose_supertypes: vec![Supertype::Legendary],
        set_colors: Some(vec![]),
        ..Default::default()
    };
    s.continuous_effects.push(change(spider, of_the_spider));
    s.continuous_effects.push(change(steiner, of_steiner));
    let view = queries::board_view(&s);
    let v = &view[&spider.0];
    assert_eq!(
        v.gained,
        [
            "legendary",
            "artifact",
            "every creature type",
            "Food",
            "blue"
        ]
    );
    assert_eq!(v.temporary, [] as [&str; 0], "what changed is said above");
    let v = &view[&steiner.0];
    assert_eq!(v.gained, ["not legendary", "colorless"]);
}
