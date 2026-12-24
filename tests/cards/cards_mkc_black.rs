//! Behaviour tests for the black cards whose first printing in scope is in
//! Murders at Karlov Manor Commander (MKC): each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn clues(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.has_subtype("Clue"))
        .count()
}

fn counter(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).unwrap().counter(&kind)
}

fn is_asked_for_objects(s: &GameState, player: PlayerId) -> bool {
    matches!(
        &s.pending,
        Some(Decision::EffectChoice { player: p, choice: EffectChoice::ChooseObjects { .. }, .. })
            if *p == player
    )
}

// ----- Charnel Serenade -----------------------------------------------------------------------

/// "Surveil 3, then return a creature card from your graveyard to the
/// battlefield with a finality counter on it. Exile Charnel Serenade with
/// three time counters on it."
#[test]
fn charnel_serenade_surveils_then_returns_a_creature() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[CHARNEL_SERENADE])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .library(P0, &[SERRA_ANGEL, FOREST, ISLAND, SWAMP]),
        P0,
        "{4}{B}{B}",
    )
    .build();
    let s = play(&s, P0, &CHARNEL_SERENADE, vec![]);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    // A card surveilled away may be the one returned.
    let s = choose(&s, P0, vec![angel]);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { .. },
            ..
        })
    ) {
        let rest = vec![
            find_in_library(&s, P0, &FOREST).unwrap(),
            find_in_library(&s, P0, &ISLAND).unwrap(),
        ];
        choose(&s, P0, rest)
    } else {
        s
    };
    assert!(is_asked_for_objects(&s, P0), "{:?}", s.pending);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!(counter(&s, angel, CounterKind::finality()), 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let card = exiled(&s, &CHARNEL_SERENADE);
    assert_eq!(counter(&s, card, CounterKind::time()), 3);
}

/// With no creature card in the graveyard nothing returns; it's still exiled
/// with its time counters.
#[test]
fn charnel_serenade_with_no_creature_card() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[CHARNEL_SERENADE])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, ISLAND, SWAMP]),
        P0,
        "{4}{B}{B}",
    )
    .build();
    let s = keep_all(&play(&s, P0, &CHARNEL_SERENADE, vec![]));
    let s = resolve_stack(&s);
    assert_eq!(s.permanents().count(), 0);
    let card = exiled(&s, &CHARNEL_SERENADE);
    assert_eq!(counter(&s, card, CounterKind::time()), 3);
}

/// "Suspend 3—{2}{B}".
#[test]
fn charnel_serenade_is_suspended() {
    let s = pool_for(Scenario::new().hand(P0, &[CHARNEL_SERENADE]), P0, "{2}{B}").build();
    let card = s.find_in_hand(P0, &CHARNEL_SERENADE).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let card = exiled(&s, &CHARNEL_SERENADE);
    assert_eq!(counter(&s, card, CounterKind::time()), 3);
}

// ----- Foreboding Steamboat -------------------------------------------------------------------

/// The Steamboat has entered, and its trigger is resolving.
fn steamboat(scenario: Scenario) -> GameState {
    let s = plenty(scenario.hand(P0, &[FOREBODING_STEAMBOAT]), P0).build();
    resolve_top(&play(&s, P0, &FOREBODING_STEAMBOAT, vec![]))
}

/// "Each player chooses two nontoken, non-Vehicle creatures they control.
/// Exile them until this Vehicle leaves the battlefield": the active player
/// first, then all are exiled at once; they return under their owners'
/// control.
#[test]
fn foreboding_steamboat_exiles_two_of_each_players_creatures_until_it_leaves() {
    let s = steamboat(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
            .battlefield(P1, &[SAVANNAH_LIONS, LLANOWAR_ELVES, BIRDS_OF_PARADISE])
            .hand(P0, &[SHATTER]),
    );
    assert!(is_asked_for_objects(&s, P0), "{:?}", s.pending);
    let mine = vec![bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![mine[0]],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "two, not one"
    );
    let s = choose(&s, P0, mine);
    assert!(
        s.exile.is_empty(),
        "nothing is exiled until all have chosen"
    );
    assert!(is_asked_for_objects(&s, P1), "{:?}", s.pending);
    let theirs = vec![bf(&s, P1, &SAVANNAH_LIONS), bf(&s, P1, &LLANOWAR_ELVES)];
    let s = choose(&s, P1, theirs);
    assert_eq!(s.exile.len(), 4);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BIRDS_OF_PARADISE).is_some());
    let boat = bf(&s, P0, &FOREBODING_STEAMBOAT);
    let s = resolve_stack(&play(&s, P0, &SHATTER, vec![Target::Object(boat)]));
    assert!(s.exile.is_empty());
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P0, &HILL_GIANT);
    bf(&s, P1, &SAVANNAH_LIONS);
    bf(&s, P1, &LLANOWAR_ELVES);
}

/// Tokens and Vehicles can't be chosen, and a player with fewer than two
/// loses what they have.
#[test]
fn foreboding_steamboat_skips_tokens_and_vehicles() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[RAISE_THE_ALARM, FOREBODING_STEAMBOAT])
            .battlefield(P1, &[SAVANNAH_LIONS]),
        P0,
    )
    .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = resolve_stack(&play(&s, P0, &FOREBODING_STEAMBOAT, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.exile.len(), 1);
    exiled(&s, &SAVANNAH_LIONS);
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
}

/// Ruling: if it leaves before its first ability resolves, the creatures
/// won't be exiled at all.
#[test]
fn foreboding_steamboat_gone_first_exiles_nothing() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[FOREBODING_STEAMBOAT, SHATTER]),
        P0,
    )
    .build();
    let s = play(&s, P0, &FOREBODING_STEAMBOAT, vec![]);
    let boat = bf(&s, P0, &FOREBODING_STEAMBOAT);
    let s = resolve_stack(&play(&s, P0, &SHATTER, vec![Target::Object(boat)]));
    assert!(s.exile.is_empty());
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P1, &SAVANNAH_LIONS);
}

/// The Steamboat, crewed by `crew`, attacks, and its trigger resolves.
fn sail(s: &GameState, crew: ObjectId) -> GameState {
    let boat = bf(s, P0, &FOREBODING_STEAMBOAT);
    let i = s
        .abilities_of(boat)
        .iter()
        .position(|a| {
            matches!(a, Ability::Activated(a) if a.costs.iter().any(|c| matches!(c, Cost::Crew(_))))
        })
        .expect("crew");
    let s = resolve_top(&activate(s, P0, boat, i, vec![], tapping(&[crew])).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[boat], P1);
    resolve_top(&s)
}

/// "Whenever this Vehicle attacks, put a card exiled with it into its
/// owner's graveyard. If you do, investigate." The card put there doesn't
/// come back when the Steamboat leaves.
#[test]
fn foreboding_steamboat_drops_a_card_and_investigates() {
    let s = steamboat(
        Scenario::new()
            .turn(2)
            .battlefield(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[SAVANNAH_LIONS, LLANOWAR_ELVES])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
    );
    assert_eq!(s.exile.len(), 3);
    // A later turn, with a new crew.
    let s = Scenario::new().battlefield(P0, &[HILL_GIANT]).add_to(&s);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = sail(&s, bf(&s, P0, &HILL_GIANT));
    assert!(is_asked_for_objects(&s, P0), "{:?}", s.pending);
    let lions = exiled(&s, &SAVANNAH_LIONS);
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(clues(&s, P0), 1);
    assert_eq!(s.exile.len(), 2);
    let s = pool_for(Scenario::new().hand(P0, &[SHATTER]), P0, "{1}{R}").add_to(&s);
    let boat = bf(&s, P0, &FOREBODING_STEAMBOAT);
    let s = play(&s, P0, &SHATTER, vec![Target::Object(boat)]);
    assert!(s.exile.is_empty());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    bf(&s, P1, &LLANOWAR_ELVES);
    bf(&s, P0, &SERRA_ANGEL);
}

/// With nothing exiled with it, no investigating.
#[test]
fn foreboding_steamboat_with_no_exiled_card_does_not_investigate() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREBODING_STEAMBOAT, HILL_GIANT])
        .exile(P1, &[SAVANNAH_LIONS])
        .build();
    let s = sail(&s, bf(&s, P0, &HILL_GIANT));
    assert!(s.pending.is_none());
    assert_eq!(clues(&s, P0), 0);
    exiled(&s, &SAVANNAH_LIONS);
}

// ----- Unshakable Tail ------------------------------------------------------------------------

/// "When this creature enters ..., surveil 1", and a creature card put into
/// the graveyard from the library investigates.
#[test]
fn unshakable_tail_surveils_and_investigates_as_it_enters() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[UNSHAKABLE_TAIL])
            .library(P0, &[GRIZZLY_BEARS, FOREST]),
        P0,
        "{2}{B}",
    )
    .build();
    let s = resolve_top(&play(&s, P0, &UNSHAKABLE_TAIL, vec![]));
    let kept = resolve_stack(&keep_all(&s));
    assert_eq!(clues(&kept, P0), 0);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_stack(&choose(&s, P0, vec![bears]));
    assert_eq!(clues(&s, P0), 1);
}

/// "At the beginning of your upkeep, surveil 1": yours only; a noncreature
/// card doesn't investigate.
#[test]
fn unshakable_tail_surveils_in_your_upkeep() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[UNSHAKABLE_TAIL])
            .library(P0, &[FOREST])
    };
    let s = resolve_top(&at_upkeep_of(base(), P0));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_stack(&choose(&s, P0, vec![forest]));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(clues(&s, P0), 0);
    let s = at_upkeep_of(base(), P1);
    assert!(s.stack.is_empty());
}

/// Ruling: several creature cards at the same time are one trigger; cards
/// put into another player's graveyard are none.
#[test]
fn unshakable_tail_investigates_once_for_several_cards() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[UNSHAKABLE_TAIL])
            .hand(P0, &[MIND_SCULPT, TOME_SCOUR])
            .library(
                P0,
                &[GRIZZLY_BEARS, HILL_GIANT, FOREST, SERRA_ANGEL, FOREST],
            )
            .library(P1, &[GRIZZLY_BEARS; 8]),
        P0,
    )
    .build();
    let theirs = resolve_stack(&play(&s, P0, &MIND_SCULPT, vec![Target::Player(P1)]));
    assert_eq!(clues(&theirs, P0), 0);
    let s = resolve_stack(&play(&s, P0, &TOME_SCOUR, vec![Target::Player(P0)]));
    assert_eq!(clues(&s, P0), 1);
}

/// "{2}, Sacrifice a Clue: Return this card from your graveyard to your
/// hand."
#[test]
fn unshakable_tail_returns_for_a_clue() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[UNSHAKABLE_TAIL])
            .hand(P0, &[THRABEN_INSPECTOR])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        P0,
        "{2}{W}",
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &THRABEN_INSPECTOR, vec![]));
    let clue = s
        .permanents()
        .find(|o| o.card.has_subtype("Clue"))
        .map(|o| o.id)
        .unwrap();
    let tail = s.find_in_graveyard(P0, &UNSHAKABLE_TAIL).unwrap();
    let i = ability_index(&s, tail, "Return this card");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(activate(&s, P0, tail, i, vec![], sacrificing(bears)).is_err());
    let s = resolve_top(&activate(&s, P0, tail, i, vec![], sacrificing(clue)).unwrap());
    assert!(s.find_in_hand(P0, &UNSHAKABLE_TAIL).is_some());
    assert_eq!(clues(&s, P0), 0);
}

// ----- Eye of Duskmantle ----------------------------------------------------------------------

/// "You may play lands and cast spells from among cards in your graveyard
/// you've surveilled this turn", paying life equal to a spell's mana value.
/// Cards there before, or milled, don't count, nor do they next turn.
#[test]
fn eye_of_duskmantle_plays_what_you_surveilled_this_turn() {
    let s = pool_for(
        Scenario::new()
            .turn(2)
            .battlefield(P0, &[EYE_OF_DUSKMANTLE])
            .hand(P0, &[OTHERWORLDLY_GAZE, TOME_SCOUR])
            .graveyard(P0, &[SAVANNAH_LIONS])
            .library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    FOREST,
                    HILL_GIANT,
                    LLANOWAR_ELVES,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                ],
            )
            .unknown_library(P1, 5),
        P0,
        "{U}{U}",
    )
    .build();
    let s = play(&s, P0, &OTHERWORLDLY_GAZE, vec![]);
    let away = [GRIZZLY_BEARS, FOREST, HILL_GIANT]
        .map(|card| find_in_library(&s, P0, &card).unwrap())
        .to_vec();
    let s = choose(&s, P0, away);
    let s = play(&s, P0, &TOME_SCOUR, vec![Target::Player(P0)]);
    let by_life = Payment {
        alternative: Some(AlternativeCost::LifeEqualToManaValue),
        ..Payment::default()
    };
    let try_card = |s: &GameState, card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        cast_from(s, P0, id, vec![], by_life.clone())
    };
    assert!(try_card(&s, &SAVANNAH_LIONS).is_err(), "there before");
    assert!(try_card(&s, &LLANOWAR_ELVES).is_err(), "milled");
    let later = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(try_card(&later, &GRIZZLY_BEARS).is_err(), "another turn");
    let s = resolve_top(&try_card(&s, &GRIZZLY_BEARS).unwrap());
    bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&try_card(&s, &HILL_GIANT).unwrap());
    assert_eq!(s.player(P0).life, 14);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    bf(&s, P0, &FOREST);
    assert_eq!(s.player(P0).life, 14);
}

/// Ruling: not by paying its mana cost.
#[test]
fn eye_of_duskmantle_takes_only_life() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[EYE_OF_DUSKMANTLE])
            .hand(P0, &[OTHERWORLDLY_GAZE])
            .library(P0, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = play(&s, P0, &OTHERWORLDLY_GAZE, vec![]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
}
