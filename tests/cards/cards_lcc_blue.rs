//! Behaviour tests for The Lost Caverns of Ixalan Commander (LCC) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn maps(s: &GameState, player: PlayerId) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Map Token")
        .count()
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Ripples of Potential proliferates, then phases out any number of the
/// permanents you control that got a counter: not the opponent's, nor one
/// with counters you didn't choose.
#[test]
fn ripples_of_potential_phases_out_what_it_gave_counters() {
    let start = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[HEADWATER_SENTRIES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &HEADWATER_SENTRIES, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[RIPPLES_OF_POTENTIAL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&start, P0, &GRIZZLY_BEARS);
    let cub = bf(&start, P0, &BEAR_CUB);
    let giant = bf(&start, P0, &HILL_GIANT);
    let lions = bf(&start, P0, &SAVANNAH_LIONS);
    let sentries = bf(&start, P1, &HEADWATER_SENTRIES);
    let s = play(&start, P0, &RIPPLES_OF_POTENTIAL, vec![]);
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(bears),
            Target::Object(cub),
            Target::Object(sentries),
        ],
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice to phase out, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![bears, cub], "only yours that got one");
    let s = choose(&s, P0, vec![bears]);
    assert!(s.object(bears).unwrap().phased_out.is_some());
    assert!(s.object(cub).unwrap().phased_out.is_none());
    for id in [bears, cub, sentries] {
        assert_eq!(plus_ones(&s, id), 2);
    }
    assert_eq!(plus_ones(&s, giant), 1);
    assert_eq!(plus_ones(&s, lions), 0);

    // Proliferating nothing leaves nothing to phase out.
    let s = play(&start, P0, &RIPPLES_OF_POTENTIAL, vec![]);
    let s = choose_targets(&s, P0, vec![]);
    assert!(s.pending.is_none());
    assert!(s.object(bears).unwrap().phased_out.is_none());
}

/// Storm Fleet Negotiator's parley: a Map for each nonland card revealed,
/// all of them yours, then each player draws the card they revealed.
#[test]
fn storm_fleet_negotiator_parleys() {
    let run = |mine: OracleId, theirs: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[STORM_FLEET_NEGOTIATOR])
            .library(P0, &[mine.clone(), ISLAND])
            .library(P1, &[theirs.clone(), ISLAND])
            .build();
        let negotiator = bf(&s, P0, &STORM_FLEET_NEGOTIATOR);
        let s = attack(&to_declare_attackers(&s), P0, &[negotiator], P1);
        let s = resolve_top(&s);
        assert!(s.find_in_hand(P0, &mine).is_some());
        assert!(s.find_in_hand(P1, &theirs).is_some());
        assert_eq!(maps(&s, P1), 0);
        maps(&s, P0)
    };
    assert_eq!(run(GRIZZLY_BEARS, HILL_GIANT), 2);
    assert_eq!(run(FOREST, HILL_GIANT), 1);
    assert_eq!(run(FOREST, MOUNTAIN), 0);
}

/// The Indomitable draws for any creature you control that deals combat
/// damage to a player, itself included once it's crewed.
#[test]
fn the_indomitable_draws_for_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_INDOMITABLE, HILL_GIANT, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let ship = bf(&s, P0, &THE_INDOMITABLE);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let crew = s
        .abilities_of(ship)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    assert!(
        activate(&s, P0, ship, crew, vec![], tapping(&[bears])).is_err(),
        "crew 3"
    );
    let s = activate(&s, P0, ship, crew, vec![], tapping(&[giant])).unwrap();
    let s = attack(
        &to_declare_attackers(&resolve_top(&s)),
        P0,
        &[ship, bears],
        P1,
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2, "one for each creature");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 12);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// The Indomitable may be cast from the graveyard, for its mana cost, only
/// while three tapped Pirates and/or Vehicles are under your control.
#[test]
fn the_indomitable_sails_from_the_graveyard() {
    let position = |tapped: &[OracleId], untapped: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .graveyard(P0, &[THE_INDOMITABLE])
            .battlefield_tapped(P0, tapped)
            .battlefield(P0, untapped)
            .battlefield_tapped(P1, theirs)
            .mana(P0, ManaType::Blue, 4)
            .build();
        let ship = s.find_in_graveyard(P0, &THE_INDOMITABLE).unwrap();
        cast_from(&s, P0, ship, vec![], Payment::from_pool())
    };
    // Two Pirates and a Vehicle.
    let s = position(&[SWAB_GOBLIN, SWAB_GOBLIN, WAR_BALLOON], &[], &[]).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &THE_INDOMITABLE).is_some());
    assert!(
        position(&[SWAB_GOBLIN, SWAB_GOBLIN], &[WAR_BALLOON], &[]).is_err(),
        "one is untapped"
    );
    assert!(
        position(&[SWAB_GOBLIN, SWAB_GOBLIN, GRIZZLY_BEARS], &[], &[]).is_err(),
        "a Bear is neither"
    );
    assert!(
        position(&[SWAB_GOBLIN, SWAB_GOBLIN], &[], &[SWAB_GOBLIN]).is_err(),
        "one is the opponent's"
    );
}

/// Wave Goodbye returns every creature, of either player, that has no +1/+1
/// counter; another kind of counter doesn't save one.
#[test]
fn wave_goodbye_spares_creatures_with_plus_one_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &HILL_GIANT, CounterKind::finality(), 1)
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[WAVE_GOODBYE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = play(&s, P0, &WAVE_GOODBYE, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

/// Mist Dancer: "Other Merfolk you control get +1/+0 and have flying."
#[test]
fn mist_dancer_lifts_other_merfolk() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MIST_DANCER, MERFOLK_OF_THE_PEARL_TRIDENT, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[MERFOLK_OF_THE_PEARL_TRIDENT])
        .build();
    let of = |player: PlayerId, card: &OracleId| {
        let id = bf(&s, player, card);
        (pt(&s, id), s.has_keyword(id, Keyword::Flying))
    };
    assert_eq!(of(P0, &MIST_DANCER), ((3, 3), true));
    assert_eq!(of(P0, &MERFOLK_OF_THE_PEARL_TRIDENT), ((2, 1), true));
    assert_eq!(of(P0, &GRIZZLY_BEARS), ((2, 2), false));
    assert_eq!(of(P1, &MERFOLK_OF_THE_PEARL_TRIDENT), ((1, 1), false));
}

/// "Encore {5}{U}{U}": the card is exiled, and the token has haste, must
/// attack and is sacrificed at the next end step.
#[test]
fn mist_dancer_has_an_encore() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[MIST_DANCER])
            .battlefield(P0, &[MERFOLK_OF_THE_PEARL_TRIDENT])
            .unknown_library(P1, 3),
        P0,
        "{5}{U}{U}",
    )
    .build();
    let card = s.find_in_graveyard(P0, &MIST_DANCER).unwrap();
    let i = ability_index(&s, card, "Encore");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    exiled(&s, &MIST_DANCER);
    let s = resolve_top(&s);
    let token = bf(&s, P0, &MIST_DANCER);
    assert!(s.object(token).unwrap().card.is_token);
    let merfolk = bf(&s, P0, &MERFOLK_OF_THE_PEARL_TRIDENT);
    assert_eq!(pt(&s, merfolk), (2, 1));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[merfolk], P1).is_err());
    let s = attack(&s, P0, &[token, merfolk], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.player(P1).life, 15);
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &MIST_DANCER)
            .is_none()
    );
}
