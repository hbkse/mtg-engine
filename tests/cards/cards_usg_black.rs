//! Urza's Saga (USG): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

fn verse() -> CounterKind {
    CounterKind::Named("verse".into())
}

/// Every land taps for one {B}, whatever it makes and however much.
#[test]
fn contamination_makes_each_land_tap_for_one_black() {
    let s = Scenario::new()
        .battlefield(P0, &[CONTAMINATION, WORN_POWERSTONE])
        .battlefield(P1, &[FOREST, ANCIENT_TOMB])
        .active_player(P1)
        .build();
    let tap = |s: &GameState, p, id| {
        let s = activate(s, p, id, 0, vec![], Payment::default()).unwrap();
        s.player(p).mana_pool.clone()
    };
    for land in [&FOREST, &ANCIENT_TOMB] {
        let pool = tap(&s, P1, on(&s, P1, land));
        assert_eq!(pool.total(), 1);
        assert_eq!(pool.get(ManaType::Black), 1);
    }
}

/// Only what the counters allow, and it's X as the enchantment last was.
#[test]
fn discordant_dirge_discards_up_to_its_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DISCORDANT_DIRGE])
        .counters(P0, &DISCORDANT_DIRGE, verse(), 2)
        .hand(P1, &[FOREST, BEAR_CUB, HILL_GIANT])
        .build();
    let dirge = on(&s, P0, &DISCORDANT_DIRGE);
    let index = ability_index(&s, dirge, "Sacrifice");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dirge,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let hand = s.player(P1).hand.clone();
    let choose_n = |n: usize| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: hand[..n].to_vec(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose_n(3).is_err());
    assert_eq!(choose_n(2).unwrap().player(P1).graveyard.len(), 2);
    assert_eq!(choose_n(0).unwrap().player(P1).graveyard.len(), 0);
}

/// Both creature cards are chosen before either enters; a player with one
/// must return it.
#[test]
fn exhume_returns_one_for_each_player() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EXHUME])
        .graveyard(P0, &[SERRA_ANGEL, BEAR_CUB])
        .graveyard(P1, &[HILL_GIANT, FOREST])
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &EXHUME, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![angel]);
    let s = if s.pending.is_some() {
        let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
        choose(&s, P1, vec![giant])
    } else {
        s
    };
    on(&s, P0, &SERRA_ANGEL);
    on(&s, P1, &HILL_GIANT);
}

/// Damage to a creature or an opponent hurts its controller, that to a
/// creature and to the player each on its own.
#[test]
fn flesh_reaver_hurts_its_controller() {
    let s = Scenario::new().battlefield(P0, &[FLESH_REAVER]).build();
    let reaver = on(&s, P0, &FLESH_REAVER);
    let s = resolve_stack(&hit_unblocked(&s, reaver));
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
}

/// The sacrifice isn't a choice, and both cards return tapped.
#[test]
fn victimize_trades_one_creature_for_two() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VICTIMIZE])
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let targets: Vec<Target> = [&SERRA_ANGEL, &HILL_GIANT]
        .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
        .to_vec();
    let s = resolve_top(&cast(&s, P0, &VICTIMIZE, targets, Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![on(&s, P0, &BEAR_CUB)])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    for card in [&SERRA_ANGEL, &HILL_GIANT] {
        assert!(s.object(on(&s, P0, card)).unwrap().tapped);
    }
}

/// Cards are cast from the graveyard, and whatever would go there is
/// exiled, Yawgmoth's Will too.
#[test]
fn yawgmoths_will_opens_the_graveyard_for_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[YAWGMOTHS_WILL])
        .graveyard(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let s = resolve_top(&cast(&s, P0, &YAWGMOTHS_WILL, vec![], Payment::from_pool()));
    exiled(&s, &YAWGMOTHS_WILL);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &LIGHTNING_BOLT);
    assert!(s.player(P0).graveyard.is_empty());
}

/// Whatever kills a creature it damaged this turn, the counter goes on the
/// enchanted creature.
#[test]
fn vampiric_embrace_grows_when_its_victim_dies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .attached(P0, &VAMPIRIC_EMBRACE, P0, &PRODIGAL_SORCERER)
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let tim = on(&s, P0, &PRODIGAL_SORCERER);
    let giant = on(&s, P1, &HILL_GIANT);
    let bear = on(&s, P1, &BEAR_CUB);
    let bolt = |s: &GameState, at| {
        resolve_stack(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(at)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s, bear);
    assert_eq!(s.power(tim), Some(3));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tim,
            0,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(bolt(&s, giant).power(tim), Some(4));
}

/// Half of 0 or less life is nothing to pay; otherwise it's rounded up.
#[test]
fn lurking_evil_costs_half_your_life() {
    let s = Scenario::new()
        .battlefield(P0, &[LURKING_EVIL])
        .life(P0, 15)
        .build();
    let evil = on(&s, P0, &LURKING_EVIL);
    let s = resolve_top(&activate(&s, P0, evil, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 7);
    assert!(s.is_creature(evil) && s.has_keyword(evil, Keyword::Flying));
    assert_eq!(s.characteristics(evil).unwrap().types, [CardType::Creature]);
}

/// Exiled with the card itself first; each player keeps up to three cards.
#[test]
fn ill_gotten_gains_returns_up_to_three() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ILL_GOTTEN_GAINS, FOREST])
        .hand(P1, &[BEAR_CUB, HILL_GIANT, FOREST, PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ILL_GOTTEN_GAINS,
        vec![],
        Payment::from_pool(),
    ));
    exiled(&s, &ILL_GOTTEN_GAINS);
    let s = choose(&s, P0, s.player(P0).graveyard.clone());
    let s = choose(&s, P1, s.player(P1).graveyard[..3].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// A card put there "from anywhere" is seen once Planar Void has gone with
/// it (603.6c), so nothing that dies with it is exiled.
#[test]
fn planar_void_exiles_what_comes_later() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PLANAR_VOID, GLORIOUS_ANTHEM, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, TRANQUILITY])
        .build();
    let bear = on(&s, P0, &BEAR_CUB);
    let shot = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(shot.exile.len(), 2);
    let swept = resolve_stack(&cast(&s, P0, &TRANQUILITY, vec![], Payment::from_pool()));
    assert!(swept.exile.is_empty());
    assert_eq!(swept.player(P0).graveyard.len(), 3);
}

/// Lands with it tap or not for their sacrifice; later lands don't get it.
#[test]
fn rain_of_filth_sacrifices_lands_for_black() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[RAIN_OF_FILTH, PLAINS])
        .build();
    let s = resolve_top(&cast(&s, P0, &RAIN_OF_FILTH, vec![], Payment::from_pool()));
    let forest = on(&s, P0, &FOREST);
    let before = s.player(P0).mana_pool.get(ManaType::Black);
    let index = ability_index(&s, forest, "Sacrifice this land");
    let s = activate(&s, P0, forest, index, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), before + 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = play_land(&s, P0, &PLAINS);
    let plains = on(&s, P0, &PLAINS);
    assert_eq!(s.characteristics(plains).unwrap().abilities.len(), 1);
}
