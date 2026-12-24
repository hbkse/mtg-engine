//! Behaviour tests for the red March of the Machine Commander (MOC)
//! cards, each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// `player`'s permanents with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

/// Dance with Calamity cast with these cards as the library, exiling cards
/// `times` times (0: none).
fn dance(library: &[OracleId], times: usize) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DANCE_WITH_CALAMITY])
        .library(P0, library)
        .build();
    let mut s = play(&s, P0, &DANCE_WITH_CALAMITY, vec![]);
    for _ in 0..times {
        s = option(&s, P0, 1);
    }
    option(&s, P0, 0)
}

/// Dance with Calamity: total mana value 13 or less, and any number of the
/// exiled spells may be cast for free (never a land); the rest stay exiled.
#[test]
fn dance_with_calamity_casts_the_cards_up_to_thirteen() {
    // Seismic Assault (3) twice and a Forest: 6 in all.
    let s = dance(&[SEISMIC_ASSAULT, SEISMIC_ASSAULT, FOREST], 3);
    assert_eq!(s.exile.len(), 3);
    let first = exiled(&s, &SEISMIC_ASSAULT);
    let forest = exiled(&s, &FOREST);
    assert!(cast_from(&s, P0, forest, vec![], free()).is_err());
    let s = cast_from(&s, P0, first, vec![], free()).unwrap();
    let s = option(&s, P0, 0);
    let s = resolve_stack(&s);
    bf(&s, P0, &SEISMIC_ASSAULT);
    assert_eq!(s.exile.len(), 2);
    // None at all: nothing is exiled, and nothing is offered.
    let s = dance(&[SEISMIC_ASSAULT, SEISMIC_ASSAULT], 0);
    assert!(s.exile.is_empty() && s.pending.is_none());
}

/// Dance with Calamity: exactly 13 is safe, 14 is not.
#[test]
fn dance_with_calamity_stops_past_thirteen() {
    // Colossal Dreadmaw is 6, Lightning Bolt 1, Grizzly Bears 2.
    let thirteen = [COLOSSAL_DREADMAW, COLOSSAL_DREADMAW, LIGHTNING_BOLT];
    let s = dance(&thirteen, 3);
    assert!(s.pending.is_some());
    let fourteen = [COLOSSAL_DREADMAW, COLOSSAL_DREADMAW, GRIZZLY_BEARS];
    let s = dance(&fourteen, 3);
    assert!(s.pending.is_none());
    assert_eq!(s.exile.len(), 3);
}

/// Death-Greeter's Champion: backup gives double strike, not dash's haste;
/// dashed, it has haste and goes back to hand.
#[test]
fn death_greeters_champion_backs_up_double_strike_and_dashes() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DEATH_GREETERS_CHAMPION])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let id = s.find_in_hand(P0, &DEATH_GREETERS_CHAMPION).unwrap();
    let dash = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], dash).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bears, Keyword::Haste));
    let champion = bf(&s, P0, &DEATH_GREETERS_CHAMPION);
    assert!(s.has_keyword(champion, Keyword::Haste));
    assert!(s.has_keyword(champion, Keyword::DoubleStrike));
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &DEATH_GREETERS_CHAMPION).is_some());
}

/// Hedron Detonator: 1 damage to target opponent for each artifact, and
/// two artifacts for the top card, playable this turn.
#[test]
fn hedron_detonator_pings_and_plays_the_top_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HEDRON_DETONATOR, LEONIN_SCIMITAR])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 19);
    let detonator = bf(&s, P0, &HEDRON_DETONATOR);
    let i = ability_index(&s, detonator, "Sacrifice two artifacts");
    let scimitar = bf(&s, P0, &LEONIN_SCIMITAR);
    let paid = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, detonator, i, vec![], paid(&[scimitar])).is_err());
    let both = paid(&[scimitar, bf(&s, P0, &ORNITHOPTER)]);
    let s = resolve_top(&activate(&s, P0, detonator, i, vec![], both).unwrap());
    let card = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    bf(&s, P0, &GRIZZLY_BEARS);
}

/// Mirror-Style Master: a tapped and attacking copy of each attacking
/// modified creature you control, exiled at end of combat; the copies have
/// no counters.
#[test]
fn mirror_style_master_copies_each_attacking_modified_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MIRROR_STYLE_MASTER, GRIZZLY_BEARS, SERRA_ANGEL, HILL_GIANT],
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .attached(P0, &LEONIN_SCIMITAR, P0, &SERRA_ANGEL)
        .step(Step::DeclareAttackers)
        .build();
    // The Hill Giant is modified but stays home; the Master isn't modified.
    let attackers = [&MIRROR_STYLE_MASTER, &GRIZZLY_BEARS, &SERRA_ANGEL].map(|c| bf(&s, P0, c));
    let s = resolve_top(&attack(&s, P0, &attackers, P1));
    let tokens = |s: &GameState| -> Vec<(OracleId, (i32, i32), bool)> {
        s.permanents_controlled_by(P0)
            .into_iter()
            .map(|id| s.object(id).unwrap())
            .filter(|o| o.card.is_token)
            .map(|o| (o.card.oracle_id.clone().unwrap(), pt(s, o.id), o.tapped))
            .collect()
    };
    let mut made = tokens(&s);
    made.sort();
    let mut expected = vec![(GRIZZLY_BEARS, (2, 2), true), (SERRA_ANGEL, (4, 4), true)];
    expected.sort();
    assert_eq!(made, expected);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    // 3 + 3 + 5, and the copies' 2 + 4.
    assert_eq!(s.player(P1).life, 20 - 11 - 6);
    assert!(tokens(&s).is_empty());
}

/// Pain Distributor: the Treasure goes to whoever cast their first spell of
/// the turn, and an opponent's artifact dying costs them 1.
#[test]
fn pain_distributor_pays_each_players_first_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[PAIN_DISTRIBUTOR, SOL_RING])
        .battlefield(P1, &[LEONIN_SCIMITAR])
        .hand(P0, &[DISENCHANT, SHOCK, DISENCHANT])
        .hand(P1, &[SHOCK, SHOCK])
        .build();
    let theirs = bf(&s, P1, &LEONIN_SCIMITAR);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Treasure Token").len(), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    let ring = bf(&s, P0, &SOL_RING);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Treasure Token").len(), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    let s = act(&s, GameAction::pass(P0));
    let shock = |s: &GameState| {
        cast(
            s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
    };
    let s = shock(&s);
    let s = resolve_top(&s);
    assert_eq!(named(&s, P1, "Treasure Token").len(), 1);
}

/// Rowan's Talent: copies the enchanted planeswalker's loyalty ability,
/// with new targets, and gives it a +1 with up to one target.
#[test]
fn rowans_talent_copies_the_loyalty_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS, GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &ROWANS_TALENT, P0, &LILIANA_VESS)
        .build();
    let (liliana, bears, giant) = (
        bf(&s, P0, &LILIANA_VESS),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
    );
    let i = ability_index(&s, liliana, "gets +2/+0");
    let none = activate(&s, P0, liliana, i, vec![], Payment::default()).unwrap();
    assert_eq!(resolve_top(&none).stack.len(), 2);
    let target = vec![Target::Object(bears)];
    let s = activate(&s, P0, liliana, i, target, Payment::default()).unwrap();
    assert_eq!(s.object(liliana).unwrap().counter(&CounterKind::Loyalty), 6);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!((pt(&s, bears), pt(&s, giant)), ((4, 2), (5, 3)));
    assert!(s.has_keyword(giant, Keyword::Trample) && s.has_keyword(giant, Keyword::FirstStrike));
    assert_eq!(s.object(liliana).unwrap().counter(&CounterKind::Loyalty), 6);
}

/// Uncivil Unrest: riot for nontoken creatures; a creature with a +1/+1
/// counter deals double damage, one without the usual.
#[test]
fn uncivil_unrest_gives_riot_and_doubles_with_a_counter() {
    for (choice, dealt) in [(1, 3 * 2), (0, 2)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[UNCIVIL_UNREST])
            .hand(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = option(&play(&s, P0, &GRIZZLY_BEARS, vec![]), P0, choice);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let countered = plus(&s, bears) == 1;
        assert_ne!(countered, s.has_keyword(bears, Keyword::Haste));
        let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
        let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority.is_some());
        let s = hit_unblocked(&s, bears);
        assert_eq!(20 - s.player(P1).life, dealt, "option {choice}");
        assert_eq!(countered, dealt == 6);
    }
}

/// Path of the Pyromancer: {R} for each card discarded, and that many cards
/// plus one, one with an empty hand (ruling); then both vote.
#[test]
fn path_of_the_pyromancer_trades_the_hand() {
    for others in [0, 3] {
        let mut hand = vec![PATH_OF_THE_PYROMANCER];
        hand.extend(vec![HILL_GIANT; others]);
        let s = Scenario::new()
            .mana(P0, ManaType::Red, 5)
            .hand(P0, &hand)
            .unknown_library(P0, 6)
            .build();
        let s = play(&s, P0, &PATH_OF_THE_PYROMANCER, vec![]);
        let you = s.player(P0);
        assert_eq!(
            (you.hand.len(), you.mana_pool.units.len()),
            (others + 1, others)
        );
        assert!(you.mana_pool.units.iter().all(|u| u.kind == ManaType::Red));
        let s = option(&option(&s, P0, 0), P1, 1);
        assert!(s.pending.is_none() && s.stack.is_empty());
    }
}
