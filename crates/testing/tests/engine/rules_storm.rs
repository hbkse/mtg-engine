//! Storm (rule 702.40a) and "for each [spell] cast before it this turn":
//! the spells cast before a given spell was cast (rule 601.2i: a spell
//! becomes cast at one moment), however many are cast after it, in
//! response, before the count is taken.

use crate::common::*;
use mtg_engine::*;

/// An instant: "You gain 1 life."
fn gain(name: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(vec![], Effect::gain_life(1))
}

/// A sorcery with storm: "You gain 1 life. Storm".
fn storm_gain() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-storm-gain"), "Storm Gain", "{0}")
        .spell(vec![], Effect::gain_life(1))
        .with_ability(Ability::storm())
}

/// "Whenever you cast an instant or sorcery spell, copy it for each other
/// instant and sorcery spell you've cast before it this turn."
fn thousand_storms() -> CardDefinition {
    let instant_or_sorcery =
        || ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]);
    CardDefinition::enchantment(OracleId::new("test-storms"), "Test Storms", "{0}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery()),
            vec![],
            Effect::copy_spell(Objects::Triggering).times(Amount::spells_cast_this_turn_before(
                EventFilter::cast(Who::You, instant_or_sorcery()),
                Objects::Triggering,
            )),
        )
        .with_text("Whenever you cast an instant or sorcery spell, copy it for each other instant and sorcery spell you've cast before it this turn."),
    )
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn cast_named(s: &GameState, player: PlayerId, name: &str) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, vec![], Payment::default()).unwrap()
}

/// Rule 702.40a: storm counts the spells cast before it, by any player,
/// and not one cast in response to its trigger.
#[test]
fn storm_counts_only_spells_cast_before_it() {
    let s = Scenario::new()
        .card_in_hand(P0, gain("First"))
        .card_in_hand(P0, storm_gain())
        .card_in_hand(P0, gain("Response"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_all(&cast_named(&s, P0, "First"));
    let s = cast_named(&s, P0, "Storm Gain");
    // In response to the storm trigger.
    let s = cast_named(&s, P0, "Response");
    let s = resolve_all(&s);
    // First 1, Response 1, Storm Gain and one copy 2.
    assert_eq!(s.player(P0).life, 24);
}

/// Rules 601.2i / 702.40a: "copy it for each other instant and sorcery
/// spell you've cast before it this turn" counts only your instant and
/// sorcery spells, and only those cast before the triggering one: one
/// cast in response, before the first trigger resolves, doesn't count for
/// it.
#[test]
fn copies_for_each_matching_spell_cast_before_it() {
    let s = Scenario::new()
        .permanent(P0, thousand_storms())
        .card_in_hand(P0, gain("First"))
        .card_in_hand(P0, gain("Second"))
        .card_in_hand(P0, gain("Third"))
        .card_in_hand(
            P0,
            CardDefinition::creature(OracleId::new("test-bear"), "Bear", "{0}", &["Bear"], 2, 2),
        )
        .card_in_hand(P1, gain("Theirs"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // A creature spell and an opponent's instant don't count.
    let s = resolve_all(&cast_named(&s, P0, "Bear"));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_all(&cast_named(&s, P1, "Theirs"));
    assert_eq!(s.player(P1).life, 21);
    // No copy of the first; the second, cast in response to the first's
    // trigger, is copied once and doesn't make the first's trigger copy.
    let s = cast_named(&s, P0, "First");
    let s = cast_named(&s, P0, "Second");
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23, "First once, Second twice");
    // The third: two before it.
    let s = resolve_all(&cast_named(&s, P0, "Third"));
    assert_eq!(s.player(P0).life, 26);
}
