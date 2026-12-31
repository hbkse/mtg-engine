//! Behaviour tests for the black cards of Conspiracy: Take the Crown (CN2): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn plot() -> CounterKind {
    CounterKind::Named("plot".into())
}

/// Deadly Designs with four plot counters, its fifth added by `activator`:
/// the state trigger's targets are asked for.
fn fifth_plot_counter(activator: PlayerId) -> GameState {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[DEADLY_DESIGNS])
        .counters(P0, &DEADLY_DESIGNS, plot(), 4)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[DISENCHANT, HARMLESS_OFFERING])
        .build();
    let s = if activator == P1 {
        act(&s, GameAction::pass(P0))
    } else {
        s
    };
    let designs = bf(&s, P0, &DEADLY_DESIGNS);
    let i = ability_index(&s, designs, "Put a plot counter");
    resolve_top(&activate(&s, activator, designs, i, vec![], Payment::from_pool()).unwrap())
}

/// Any player may add a plot counter; at five, its controller sacrifices it
/// and destroys up to two target creatures.
#[test]
fn deadly_designs_destroys_two_creatures_at_five_counters() {
    for activator in [P0, P1] {
        let s = fifth_plot_counter(activator);
        assert!(matches!(
            s.pending,
            Some(Decision::TriggerTargets { player: P0, .. })
        ));
        let [giant, bears] = [&HILL_GIANT, &GRIZZLY_BEARS].map(|c| bf(&s, P1, c));
        let two = resolve_top(&choose_targets(&s, P0, vec![obj(giant), obj(bears)]));
        assert!(two.find_in_graveyard(P0, &DEADLY_DESIGNS).is_some());
        assert!(two.find_in_graveyard(P1, &HILL_GIANT).is_some());
        assert!(two.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
        assert!(two.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
        // Ruling: with no targets it's still sacrificed.
        let none = resolve_top(&choose_targets(&s, P0, vec![]));
        assert!(none.find_in_graveyard(P0, &DEADLY_DESIGNS).is_some());
        assert!(none.find_on_battlefield(P1, &HILL_GIANT).is_some());
    }
}

/// "If you do": gone before the trigger resolves, it isn't sacrificed and
/// nothing is destroyed.
#[test]
fn deadly_designs_gone_destroys_nothing() {
    let s = fifth_plot_counter(P0);
    let giant = bf(&s, P1, &HILL_GIANT);
    let designs = bf(&s, P0, &DEADLY_DESIGNS);
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    let s = play(&s, P0, &DISENCHANT, vec![obj(designs)]);
    assert!(s.find_in_graveyard(P0, &DEADLY_DESIGNS).is_some());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Regicide: ruling: with no color chosen as it was drafted, no creature is
/// a legal target and it can't be cast.
#[test]
fn regicide_has_no_legal_target() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REGICIDE])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, ORNITHOPTER])
        .build();
    let regicide = s.find_in_hand(P0, &REGICIDE).unwrap();
    for creature in [GRIZZLY_BEARS, SAVANNAH_LIONS, ORNITHOPTER] {
        let target = vec![obj(bf(&s, P1, &creature))];
        assert!(cast_from(&s, P0, regicide, target, Payment::from_pool()).is_err());
    }
}

/// Sinuous Vermin: three counters and menace once monstrous.
#[test]
fn sinuous_vermin_gains_menace_once_monstrous() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SINUOUS_VERMIN])
        .build();
    let vermin = bf(&s, P0, &SINUOUS_VERMIN);
    assert!(!s.has_keyword(vermin, Keyword::Menace));
    let s = use_ability(&s, P0, &SINUOUS_VERMIN, "Monstrosity 3", vec![]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(plus(&s, vermin), 3);
    assert!(s.has_keyword(vermin, Keyword::Menace));
}

/// Smuggler Captain: ruling: with no name noted, the library may be
/// searched and shuffled, but no card can be found.
#[test]
fn smuggler_captain_searches_and_finds_nothing() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SMUGGLER_CAPTAIN])
        .library(P0, &[HILL_GIANT, SHOCK, FOREST])
        .build();
    let s = resolve_top(&play(&s, P0, &SMUGGLER_CAPTAIN, vec![]));
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    let mut s = option(&s, P0, 1);
    if s.pending.is_some() {
        let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
        let find = GameAction::ChooseObjects {
            player: P0,
            objects: vec![giant],
        };
        assert!(apply(&s, find, &ApplyFlags::NONE).is_err());
        s = choose(&s, P0, vec![]);
    }
    assert!(s.pending.is_none() && s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Custodi Lich: becoming the monarch, its own way or another, makes a
/// target player sacrifice a creature; ruling: not while already the monarch.
#[test]
fn custodi_lich_takes_a_creature_with_the_crown() {
    let position = || {
        plenty(Scenario::new(), P0)
            .hand(P0, &[CUSTODI_LICH])
            .battlefield(P1, &[HILL_GIANT])
    };
    let s = position().build();
    let s = resolve_top(&play(&s, P0, &CUSTODI_LICH, vec![]));
    assert_eq!(s.monarch, Some(P0));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());

    let s = position().monarch(P0).build();
    let s = resolve_top(&play(&s, P0, &CUSTODI_LICH, vec![]));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Garrulous Sycophant: 1 life from each opponent to you at the monarch's
/// end step, lost and not dealt as damage.
#[test]
fn garrulous_sycophant_drains_for_the_monarch() {
    for (monarch, lives) in [(P0, (21, 19)), (P1, (20, 20))] {
        let s = Scenario::new()
            .monarch(monarch)
            .battlefield(P0, &[GARRULOUS_SYCOPHANT, FURNACE_OF_RATH])
            .unknown_library(P0, 3)
            .build();
        let s = through_end_step(&s);
        assert_eq!((s.player(P0).life, s.player(P1).life), lives);
    }
}

/// Marchesa's Decree: you become the monarch, and each creature attacking
/// you costs its controller 1 life.
#[test]
fn marchesas_decree_taxes_attackers() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MARCHESAS_DECREE])
        .build();
    let s = resolve_top(&play(&s, P0, &MARCHESAS_DECREE, vec![]));
    assert_eq!(s.monarch, Some(P0));

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MARCHESAS_DECREE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let attackers = [bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS)];
    let s = attack(&s, P1, &attackers, P0);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// Thorn of the Black Rose: deathtouch, and you become the monarch.
#[test]
fn thorn_of_the_black_rose_crowns_you() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THORN_OF_THE_BLACK_ROSE])
        .build();
    let s = resolve_top(&play(&s, P0, &THORN_OF_THE_BLACK_ROSE, vec![]));
    assert_eq!(s.monarch, Some(P0));
    let thorn = bf(&s, P0, &THORN_OF_THE_BLACK_ROSE);
    assert!(s.has_keyword(thorn, Keyword::Deathtouch));
}

/// Capital Punishment: a creature sacrificed for each death vote, a card
/// discarded for each taxes vote.
#[test]
fn capital_punishment_costs_creatures_and_cards() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CAPITAL_PUNISHMENT])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, &[SOL_RING, FOREST])
        .build();
    let s = play(&s, P0, &CAPITAL_PUNISHMENT, vec![]);
    let deaths = option(&option(&s, P0, 0), P1, 0);
    assert_eq!(deaths.permanents_controlled_by(P1).len(), 0);
    assert_eq!(deaths.player(P1).hand.len(), 2);
    let each = option(&option(&s, P0, 0), P1, 1);
    let each = choose(&each, P1, vec![bf(&each, P1, &GRIZZLY_BEARS)]);
    let ring = each.find_in_hand(P1, &SOL_RING).unwrap();
    let each = choose(&each, P1, vec![ring]);
    assert_eq!(each.permanents_controlled_by(P1).len(), 1);
    assert_eq!(each.player(P1).hand.len(), 1);
    assert_eq!(each.permanents_controlled_by(P0).len(), 1);
}
