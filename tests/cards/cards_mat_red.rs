//! Behaviour tests for the red March of the Machine: The Aftermath (MAT)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P0 starts combat and declares `attackers` against P1.
fn declare_attack(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    resolve_top(&attack(&s, P0, attackers, P1))
}

/// Arni Metalbrow: "Whenever a creature you control attacks or enters
/// attacking, you may pay {1}{R}. If you do, you may put a creature card
/// with mana value less than that creature's mana value from your hand onto
/// the battlefield tapped and attacking." The creature put in enters
/// attacking, so it triggers Arni again, with its own mana value (ruling).
#[test]
fn arni_metalbrow_puts_smaller_creatures_in_attacking_one_after_another() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARNI_METALBROW, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, SHIVAN_DRAGON])
        .build();
    let arni = s.find_on_battlefield(P0, &ARNI_METALBROW).unwrap();
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let s = declare_attack(&s, &[arni]);
    let s = pay(&s, P0, Some(Payment::tap(&mountains[..2])));
    let dragon = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![dragon]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 6 isn't less than Arni's 3"
    );
    let s = choose(&s, P0, vec![bears]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let o = s.object(bears).unwrap();
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    // The Bears entered attacking: Arni triggers for them, mana value 2.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&mountains[2..])));
    let s = choose(&s, P0, vec![lions]);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(
        s.object(lions).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    // The Lions trigger it too; declining to pay does nothing.
    assert_eq!(s.stack.len(), 1);
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 3 - 2 - 2);
}

/// Kolaghan Warmonger: "Haste" and "Whenever this creature attacks, look at
/// the top six cards of your library. You may reveal a Dragon card from
/// among them and put it into your hand. Put the rest on the bottom of your
/// library in a random order."
#[test]
fn kolaghan_warmonger_finds_a_dragon_among_the_top_six() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[KOLAGHAN_WARMONGER])
            .library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    SHIVAN_DRAGON,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    ISLAND,
                ],
            )
            .build()
    };
    let s = build();
    let warmonger = s.find_on_battlefield(P0, &KOLAGHAN_WARMONGER).unwrap();
    let s = declare_attack(&s, &[warmonger]);
    let dragon = find_in_library(&s, P0, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![dragon]);
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(
        top.card.oracle_id.as_ref(),
        Some(&ISLAND),
        "the seventh card is untouched; the rest went to the bottom"
    );
    // Declining leaves the Dragon on the bottom with the rest.
    let s = build();
    let warmonger = s.find_on_battlefield(P0, &KOLAGHAN_WARMONGER).unwrap();
    let s = declare_attack(&s, &[warmonger]);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_none());
    assert_eq!(s.player(P0).library.len(), 7);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.oracle_id.as_ref(), Some(&ISLAND));
}

/// Plargg and Nassari: "At the beginning of your upkeep, each player exiles
/// cards from the top of their library until they exile a nonland card. An
/// opponent chooses a nonland card exiled this way. You may cast up to two
/// spells from among the other cards exiled this way without paying their
/// mana costs."
#[test]
fn plargg_and_nassari_exiles_a_card_per_player_and_casts_the_other() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[PLARGG_AND_NASSARI])
        .library(P0, &[FOREST, SHOCK, FOREST, FOREST, FOREST])
        .library(P1, &[ISLAND, GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.priority.is_some() && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    // Both players exiled a land and then a nonland card; the opponent
    // chooses which nonland card is set aside.
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = choose(&s, P1, vec![bears]);
    // The land cards can't be cast; Shock (the other card) can, for free.
    let shock = exiled(&s, &SHOCK);
    assert!(
        cast_from(&s, P0, bears, vec![Target::Player(P1)], free()).is_err(),
        "the card the opponent chose can't be cast"
    );
    let s = resolve_top(&cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 18, "Shock was cast without paying");
}

/// Reckless Handling: "Search your library for an artifact card, reveal it,
/// put it into your hand, shuffle, then discard a card at random. If an
/// artifact card was discarded this way, Reckless Handling deals 2 damage to
/// each opponent."
#[test]
fn reckless_handling_deals_damage_when_an_artifact_is_discarded() {
    // The only card in hand after the search is the artifact.
    let s = Scenario::new()
        .hand(P0, &[RECKLESS_HANDLING])
        .library(P0, &[SOL_RING, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECKLESS_HANDLING,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![find_in_library(&s, P0, &SOL_RING).unwrap()]);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P1).life, 18);
    // A nonartifact discard: no damage.
    let s = Scenario::new()
        .hand(P0, &[RECKLESS_HANDLING, GRIZZLY_BEARS])
        .library(P0, &[FOREST, SOL_RING])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECKLESS_HANDLING,
        vec![],
        Payment::from_pool(),
    ));
    let sol_ring = find_in_library(&s, P0, &SOL_RING);
    let s = match sol_ring {
        Some(id) => choose(&s, P0, vec![id]),
        None => s,
    };
    // A random card of {Bears, Sol Ring} was discarded: damage only when
    // it was the artifact.
    let artifact_discarded = s.find_in_graveyard(P0, &SOL_RING).is_some();
    assert_eq!(s.player(P1).life, if artifact_discarded { 18 } else { 20 });
}
