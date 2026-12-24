//! Behaviour tests for the red Homelands (HML) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Retribution: the opponent chooses which is sacrificed, the other gets
/// the counter; their creatures only.
#[test]
fn retribution_sacrifices_one_and_shrinks_the_other() {
    let s = Scenario::new()
        .hand(P0, &[RETRIBUTION])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let on = |a, b| {
        let targets = vec![Target::Object(a), Target::Object(b)];
        try_cast(&s, P0, &RETRIBUTION, targets, Payment::from_pool())
    };
    assert!(on(giant, lions).is_err());
    let s = choose(&resolve_top(&on(giant, bears).unwrap()), P1, vec![bears]);
    assert!(s.object(bears).is_none());
    assert_eq!(s.power(giant), Some(2));
}

/// With one creature gone the other is sacrificed;
/// "the other" gets its counter though it stopped being a creature (a God
/// whose devotion drops below five).
#[test]
fn retribution_when_the_creatures_change() {
    let start = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[RETRIBUTION])
            .mana(P0, ManaType::Red, 4)
            .hand(P1, &[UNSUMMON])
            .mana(P1, ManaType::Blue, 1)
            .battlefield(P1, theirs)
            .build();
        let on = |c| s.find_on_battlefield(P1, c).unwrap();
        let (a, b) = (on(&theirs[0]), on(&theirs[1]));
        let both = vec![Target::Object(a), Target::Object(b)];
        let s = cast(&s, P0, &RETRIBUTION, both, Payment::from_pool());
        (s, a, b)
    };
    let (s, god, angel) = start(&[HELIOD_GOD_OF_THE_SUN, SERRA_ANGEL, SERRA_ANGEL]);
    let s = choose(&resolve_top(&s), P1, vec![angel]);
    let god = s.object(god).unwrap();
    assert_eq!(god.counter(&CounterKind::MinusOneMinusOne), 1);
    let (s, giant, bears) = start(&[HILL_GIANT, GRIZZLY_BEARS]);
    let s = act(&s, GameAction::pass(P0));
    let bounce = vec![Target::Object(giant)];
    let s = resolve_top(&cast(&s, P1, &UNSUMMON, bounce, Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.object(bears).is_none());
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// An-Zerrin Ruins: creatures of the chosen type stay tapped.
#[test]
fn an_zerrin_ruins_hold_a_type() {
    let s = Scenario::new()
        .hand(P0, &[AN_ZERRIN_RUINS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AN_ZERRIN_RUINS,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Bear");
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(on(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(!s.object(on(&s, P1, &HILL_GIANT)).unwrap().tapped);
}

/// Chandler destroys artifact creatures and Joven the other artifacts.
#[test]
fn chandler_and_joven_split_the_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDLER, JOVEN])
        .battlefield(P1, &[ORNITHOPTER, SOL_RING, HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let [thopter, ring, giant] = [&ORNITHOPTER, &SOL_RING, &HILL_GIANT].map(|c| on(&s, P1, c));
    for (thief, takes, leaves) in [(CHANDLER, thopter, ring), (JOVEN, ring, thopter)] {
        let thief = on(&s, P0, &thief);
        let at = |id| activated(&s, P0, thief, "Destroy", &[id], vec![]);
        assert!(at(leaves).is_err() && at(giant).is_err());
        assert!(resolve_top(&at(takes).unwrap()).object(takes).is_none());
    }
}

/// Dwarven Sea Clan: 2 damage at end of combat to a fighter whose
/// controller has an Island.
#[test]
fn dwarven_sea_clan_strikes_at_end_of_combat() {
    for (land, can) in [(ISLAND, true), (FOREST, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[DWARVEN_SEA_CLAN])
            .battlefield(P1, &[HILL_GIANT, land])
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .build();
        let (clan, giant) = (on(&s, P0, &DWARVEN_SEA_CLAN), on(&s, P1, &HILL_GIANT));
        let s = act(&attack(&s, P1, &[giant], P0), GameAction::pass(P1));
        let struck = activated(&s, P0, clan, "2 damage", &[giant], vec![]);
        assert_eq!(struck.is_ok(), can);
        if let Ok(s) = struck {
            let s = resolve_top(&s);
            assert_eq!(s.object(giant).unwrap().damage, 0);
            let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
            assert_eq!(s.object(giant).unwrap().damage, 2);
        }
    }
}

/// Heart Wolf goes when the Dwarf it helped leaves this turn.
#[test]
fn heart_wolf_mourns_its_dwarf() {
    let s = Scenario::new()
        .battlefield(P0, &[HEART_WOLF, DWARVEN_TRADER, HILL_GIANT])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let (wolf, dwarf) = (on(&s, P0, &HEART_WOLF), on(&s, P0, &DWARVEN_TRADER));
    let help = |s: &GameState, id| activated(s, P0, wolf, "+2/+0", &[id], vec![]);
    assert!(help(&s, dwarf).is_err(), "not in combat");
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&attack(
        &to_declare_attackers(&s),
        P0,
        &[dwarf],
        P1,
    ));
    assert!(help(&s, on(&s, P0, &HILL_GIANT)).is_err());
    let s = resolve_top(&help(&s, dwarf).unwrap());
    assert_eq!(size(&s, dwarf), (3, 1));
    let at = vec![Target::Object(dwarf)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, at, Payment::from_pool()));
    assert!(s.object(wolf).is_some());
    assert!(resolve_top(&s).object(wolf).is_none());
}

/// Orcish Mine: a counter each upkeep and each tap; with the last, the land
/// is destroyed and its controller takes 2 damage.
#[test]
fn orcish_mine_collapses_after_three_counters() {
    let s = Scenario::new()
        .hand(P0, &[ORCISH_MINE])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let forest = on(&s, P1, &FOREST);
    let at = vec![Target::Object(forest)];
    let s = resolve_top(&cast(&s, P0, &ORCISH_MINE, at, Payment::from_pool()));
    let mine = on(&s, P0, &ORCISH_MINE);
    let ore = CounterKind::Named("ore".into());
    let left = |s: &GameState| s.object(mine).unwrap().counters.get(&ore).copied();
    assert_eq!(left(&s), Some(3));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap());
    assert_eq!(left(&s), Some(2));
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    assert_eq!(left(&s), Some(1));
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap());
    let s = resolve_top(&s);
    assert!(s.object(forest).is_none() && s.player(P1).life == 18);
    assert!(s.find_in_graveyard(P0, &ORCISH_MINE).is_some());
}

/// Winter Sky: 1 damage to everything, or a card for each player.
#[test]
fn winter_sky_has_two_faces() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..8 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[WINTER_SKY])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = resolve_top(&cast(&s, P0, &WINTER_SKY, vec![], Payment::from_pool()));
        let players = [P0, P1].map(|p| (s.player(p).life, s.player(p).hand.len()));
        seen.insert((players, s.battlefield.len()));
    }
    assert_eq!(seen, [([(19, 0); 2], 0), ([(20, 1); 2], 1)].into());
}
