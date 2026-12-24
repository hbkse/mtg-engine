//! Urza's Saga (USG): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

/// Mana for the Islands of the opponent, once a turn: not in the second
/// main phase if it was added in the first, though it may wait for it.
#[test]
fn carpet_of_flowers_adds_mana_once_a_turn() {
    let s = Scenario::new()
        .step(Step::Draw)
        .turn(3)
        .battlefield(P0, &[CARPET_OF_FLOWERS])
        .battlefield(P1, &[ISLAND, ISLAND])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let asked = resolve_top(&s);
    // Declined: it triggers again after combat.
    let later = option(&asked, P0, 0);
    let later = advance_until(&later, |s| s.turn.step == Step::PostcombatMain);
    assert!(later.pending.is_some() || !later.stack.is_empty());
    // Accepted: two mana of one color, and no more this turn.
    let s = option(&asked, P0, 1);
    let s = option(&s, P0, 4);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Playing a land wakes it or puts it back to sleep.
#[test]
fn hidden_stag_follows_the_lands_played() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[FOREST])
        .battlefield(P0, &[HIDDEN_STAG])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .build();
    let stag = on(&s, P0, &HIDDEN_STAG);
    let s = resolve_stack(&play_land(&s, P1, &FOREST));
    assert!(s.is_creature(stag));
    assert_eq!((s.power(stag), s.toughness(stag)), (Some(3), Some(2)));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&play_land(&s, P0, &FOREST));
    let now = s.characteristics(stag).unwrap();
    assert_eq!(now.types, [CardType::Enchantment]);
    assert!(!now.has_subtype("Elk") && !now.has_subtype("Beast"));
}

/// A land put onto the battlefield isn't played, a basic land isn't
/// nonbasic, and flying is looked for on the spell.
#[test]
fn hidden_enchantments_wake_for_what_they_name() {
    let wakes = |hidden: &OracleId, card: &OracleId| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, std::slice::from_ref(card))
            .battlefield(P1, std::slice::from_ref(hidden))
            .build();
        let id = on(&s, P1, hidden);
        let s = if s.object(s.player(P0).hand[0]).unwrap().card.is_land() {
            play_land(&s, P0, card)
        } else {
            cast(&s, P0, card, vec![], Payment::from_pool())
        };
        resolve_stack(&s).is_creature(id)
    };
    assert!(wakes(&HIDDEN_HERD, &ANCIENT_TOMB) && !wakes(&HIDDEN_HERD, &FOREST));
    assert!(wakes(&HIDDEN_SPIDER, &SERRA_ANGEL) && !wakes(&HIDDEN_SPIDER, &HILL_GIANT));
    assert!(wakes(&HIDDEN_GUERRILLAS, &SOL_RING) && !wakes(&HIDDEN_GUERRILLAS, &HILL_GIANT));
    assert!(wakes(&HIDDEN_PREDATORS, &SERRA_ANGEL) && !wakes(&HIDDEN_PREDATORS, &HILL_GIANT));
}

/// A Saproling for each counter the creature died with; the counters go
/// with the enchantment.
#[test]
fn sporogenesis_counts_the_dead_creatures_counters() {
    let fungus = || CounterKind::Named("fungus".into());
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SPOROGENESIS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .counters(P1, &BEAR_CUB, fungus(), 2)
        .counters(P1, &HILL_GIANT, fungus(), 3)
        .hand(P0, &[LIGHTNING_BOLT, TRANQUILITY])
        .build();
    let bear = on(&s, P1, &BEAR_CUB);
    let giant = on(&s, P1, &HILL_GIANT);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
    let s = resolve_stack(&cast(&s, P0, &TRANQUILITY, vec![], Payment::from_pool()));
    assert!(s.object(giant).unwrap().counters.is_empty());
}

/// The player with the most lands at their own upkeep gets the token.
#[test]
fn greener_pastures_rewards_the_most_lands() {
    let s = |mine: usize| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &vec![FOREST; mine])
            .battlefield(P1, &[GREENER_PASTURES, FOREST, FOREST])
            .unknown_library(P0, 3)
            .build()
    };
    let tokens = |s: &GameState| {
        let s = advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
        });
        s.battlefield
            .iter()
            .filter(|id| s.is_creature(**id) && s.object(**id).unwrap().controller == P0)
            .count()
    };
    assert_eq!(tokens(&s(3)), 1);
    assert_eq!(tokens(&s(2)), 0);
}

/// The dog goes to the player with more life.
#[test]
fn wild_dogs_goes_to_the_player_ahead() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[WILD_DOGS])
        .life(P1, 21)
        .unknown_library(P0, 3)
        .build();
    let dogs = on(&s, P0, &WILD_DOGS);
    let s = resolve_stack(&to_upkeep_trigger(&s));
    assert_eq!(s.object(dogs).unwrap().controller, P1);
}

/// The creature it damaged dies, not its own.
#[test]
fn venomous_fangs_kills_what_it_damages() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .attached(P0, &VENOMOUS_FANGS, P0, &PRODIGAL_SORCERER)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let tim = on(&s, P0, &PRODIGAL_SORCERER);
    let angel = vec![Target::Object(on(&s, P1, &SERRA_ANGEL))];
    let s = activate(&s, P0, tim, 0, angel, Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    on(&s, P0, &PRODIGAL_SORCERER);
}
