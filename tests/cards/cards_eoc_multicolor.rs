//! Edge of Eternities Commander (EOC) multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect()
}

/// Sacrifices a land to Zuran Orb; what triggers is above its ability.
fn sacrifice(s: &GameState, land: ObjectId) -> GameState {
    let orb = bf(s, P0, &ZURAN_ORB);
    let i = ability_index(s, orb, "Sacrifice");
    activate(s, P0, orb, i, vec![], sacrificing(land)).unwrap()
}

/// Hearthhull, the Worldseed at 2+: draw two and play another land; at 8+
/// each land sacrificed costs each opponent 2 life.
#[test]
fn hearthhull_the_worldseed_eats_lands() {
    let build = |n| {
        Scenario::new()
            .battlefield(P0, &[HEARTHHULL_THE_WORLDSEED, FOREST])
            .counters(P0, &HEARTHHULL_THE_WORLDSEED, charge(), n)
            .hand(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 5)
            .build()
    };
    let activated = |s: &GameState| {
        let ship = bf(s, P0, &HEARTHHULL_THE_WORLDSEED);
        let i = ability_index(s, ship, "Draw two cards");
        activate(s, P0, ship, i, vec![], sacrificing(bf(s, P0, &FOREST))).unwrap()
    };
    let s = activated(&build(2));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 5);
    let s = play_land(&play_land(&s, P0, &MOUNTAIN), P0, &MOUNTAIN);
    let third = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let third = GameAction::play_land(P0, third).build();
    assert!(apply(&s, third, &ApplyFlags::NONE).is_err());

    let s = build(8);
    let ship = bf(&s, P0, &HEARTHHULL_THE_WORLDSEED);
    assert_eq!(pt(&s, ship), (6, 7));
    for k in [Keyword::Flying, Keyword::Vigilance, Keyword::Haste] {
        assert!(s.has_keyword(ship, k));
    }
    let s = activated(&s);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));

    let none = build(1);
    let ship = bf(&none, P0, &HEARTHHULL_THE_WORLDSEED);
    assert!(
        none.abilities_of(ship)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
}

/// Inspirit, Flagship Vessel: your choice of counters on up to one other
/// target artifact, noncreature or an opponent's included.
#[test]
fn inspirit_flagship_vessel_puts_the_counters_you_choose() {
    let s = Scenario::new()
        .battlefield(P0, &[INSPIRIT_FLAGSHIP_VESSEL, SOL_RING, GRIZZLY_BEARS])
        .counters(P0, &INSPIRIT_FLAGSHIP_VESSEL, charge(), 1)
        .battlefield(P1, &[MIND_STONE])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let ring = bf(&s, P0, &SOL_RING);
    let stone = bf(&s, P1, &MIND_STONE);
    for id in [
        bf(&s, P0, &INSPIRIT_FLAGSHIP_VESSEL),
        bf(&s, P0, &GRIZZLY_BEARS),
    ] {
        let refused = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        );
        assert!(refused.is_err());
    }
    let one = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    let plus = option(&one, P0, 0);
    assert_eq!(plus_counters(&plus, ring), 1);
    let two = option(&one, P0, 1);
    assert_eq!(two.object(ring).unwrap().counter(&charge()), 2);
    assert_eq!(plus_counters(&two, ring), 0);
    let theirs = resolve_top(&choose_targets(&s, P0, vec![Target::Object(stone)]));
    assert_eq!(plus_counters(&option(&theirs, P0, 0), stone), 1);
    let none = choose_targets(&s, P0, vec![]);
    let none = resolve_stack(&none);
    assert!(none.pending.is_none(), "nothing to choose");
}

/// Inspirit, Flagship Vessel at 8+: a flying 5/5 whose other artifacts have
/// hexproof and indestructible.
#[test]
fn inspirit_flagship_vessel_protects_artifacts() {
    let build = |n| {
        Scenario::new()
            .battlefield(P0, &[INSPIRIT_FLAGSHIP_VESSEL, SOL_RING, GRIZZLY_BEARS])
            .counters(P0, &INSPIRIT_FLAGSHIP_VESSEL, charge(), n)
            .battlefield(P1, &[SOL_RING])
            .build()
    };
    let has = |s: &GameState, id| {
        [Keyword::Hexproof, Keyword::Indestructible]
            .into_iter()
            .map(|k| s.has_keyword(id, k))
            .collect::<Vec<_>>()
    };
    let s = build(7);
    assert_eq!(has(&s, bf(&s, P0, &SOL_RING)), [false, false]);
    let s = build(8);
    let ship = bf(&s, P0, &INSPIRIT_FLAGSHIP_VESSEL);
    assert_eq!(pt(&s, ship), (5, 5));
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert_eq!(has(&s, bf(&s, P0, &SOL_RING)), [true, true]);
    assert_eq!(has(&s, ship), [false, false]);
    assert_eq!(has(&s, bf(&s, P0, &GRIZZLY_BEARS)), [false, false]);
    assert_eq!(has(&s, bf(&s, P1, &SOL_RING)), [false, false]);
}

/// Kilo, Apogee Mind: becoming tapped proliferates, attacking included, and
/// before the station ability it was tapped for.
#[test]
fn kilo_apogee_mind_proliferates_as_it_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[KILO_APOGEE_MIND, INSPIRIT_FLAGSHIP_VESSEL])
        .counters(P0, &INSPIRIT_FLAGSHIP_VESSEL, charge(), 1)
        .build();
    let kilo = bf(&s, P0, &KILO_APOGEE_MIND);
    let ship = bf(&s, P0, &INSPIRIT_FLAGSHIP_VESSEL);
    assert!(s.has_keyword(kilo, Keyword::Haste));
    let i = s
        .abilities_of(ship)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    let s = activate(&s, P0, ship, i, vec![], tapping(&[kilo])).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Object(ship)]);
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 2);
    let s = resolve_top(&s);
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 5);
}

fn swarm(lands_in_graveyard: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SCOURING_SWARM, ZURAN_ORB, FOREST])
        .graveyard(P0, &vec![FOREST; lands_in_graveyard])
        .graveyard(P0, &[SHOCK, SHOCK])
        .graveyard(P1, &vec![FOREST; 7])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 1)
        .build();
    sacrifice(&s, bf(&s, P0, &FOREST))
}

/// Scouring Swarm: with seven land cards in your graveyard as it resolves
/// (the sacrificed one included), a tapped copy, else a tapped Insect.
#[test]
fn scouring_swarm_copies_itself_with_seven_lands() {
    for (n, name) in [(5, "Insect Token"), (6, "Scouring Swarm")] {
        let s = resolve_top(&swarm(n));
        let tokens = tokens(&s);
        assert_eq!(tokens.len(), 1);
        let o = s.object(tokens[0]).unwrap();
        assert_eq!(o.card.name, name);
        assert!(o.tapped);
        assert_eq!(pt(&s, tokens[0]), (1, 1));
        assert!(s.has_keyword(tokens[0], Keyword::Flying));
    }
}

/// Scouring Swarm's ruling: gone before the ability resolves, the token is
/// still a copy of it.
#[test]
fn scouring_swarm_copies_itself_after_it_left() {
    let s = act(&swarm(6), GameAction::pass(P0));
    let id = bf(&s, P0, &SCOURING_SWARM);
    let s = cast(
        &s,
        P1,
        &UNSUMMON,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_hand(P0, &SCOURING_SWARM).is_some());
    let tokens = tokens(&s);
    assert_eq!(s.object(tokens[0]).unwrap().card.name, "Scouring Swarm");
}

/// Szarel, Genesis Shepherd: play lands from your graveyard.
#[test]
fn szarel_genesis_shepherd_plays_lands_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SZAREL_GENESIS_SHEPHERD])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
        .graveyard(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    let theirs = GameAction::play_land(P0, mountain).build();
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Szarel, Genesis Shepherd: another nontoken permanent sacrificed during
/// your turn puts counters equal to its power on up to one other creature.
#[test]
fn szarel_genesis_shepherd_grows_another_creature() {
    let build = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[SZAREL_GENESIS_SHEPHERD, ZURAN_ORB, FOREST])
            .counters(P0, &SZAREL_GENESIS_SHEPHERD, CounterKind::PlusOnePlusOne, 1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build()
    };
    let s = build(P0);
    let szarel = bf(&s, P0, &SZAREL_GENESIS_SHEPHERD);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = sacrifice(&s, bf(&s, P0, &FOREST));
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(szarel)],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(plus_counters(&none, bears), 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 3);

    let s = act(&build(P1), GameAction::pass(P1));
    let s = sacrifice(&s, bf(&s, P0, &FOREST));
    assert!(s.pending.is_none(), "only during your turn");
    assert_eq!(s.stack.len(), 1);
}

/// Szarel, Genesis Shepherd's rulings: sacrificed together with other
/// nontoken permanents it triggers for each of them, using its power as it
/// last existed.
#[test]
fn szarel_genesis_shepherd_sacrificed_with_others() {
    let s = Scenario::new()
        .battlefield(P0, &[SZAREL_GENESIS_SHEPHERD, FOREST, MOUNTAIN])
        .counters(P0, &SZAREL_GENESIS_SHEPHERD, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P0, &[SOL_RING, MIND_STONE, GRIZZLY_BEARS])
        .hand(P0, &[RAZIAS_PURIFICATION])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let keep = vec![bf(&s, P0, &SOL_RING), bf(&s, P0, &MIND_STONE), bears];
    let mut s = choose(&play(&s, P0, &RAZIAS_PURIFICATION, vec![]), P0, keep);
    let mut triggers = 0;
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        triggers += 1;
    }
    assert_eq!(triggers, 2, "the two lands, not itself");
    assert_eq!(plus_counters(&resolve_stack(&s), bears), 8);
}
