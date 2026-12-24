//! Behaviour tests for the red Commander 2011 (CMD) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Avatar of Slaughter: every creature has double strike and must attack.
#[test]
fn avatar_of_slaughter_sends_everyone_in() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AVATAR_OF_SLAUGHTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(s.has_keyword(bf(&s, P0, &AVATAR_OF_SLAUGHTER), Keyword::DoubleStrike));
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

/// Mana-Charged Dragon attacking: both players' mana makes it bigger.
#[test]
fn mana_charged_dragon_attacks_with_everyones_mana() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MANA_CHARGED_DRAGON, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST])
        .build();
    let dragon = bf(&s, P0, &MANA_CHARGED_DRAGON);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&attack(&s, P0, &[dragon], P1));
    let s = pay(&s, P0, Some(Payment::tap(&mountains).times(3)));
    let both = pay(&s, P1, Some(Payment::tap(&forests[..1]).times(1)));
    assert_eq!(pt(&both, dragon), (9, 5));
    assert_eq!(pt(&pay(&s, P1, None), dragon), (8, 5));
}

/// Mana-Charged Dragon blocking: you pay first even on their turn.
#[test]
fn mana_charged_dragon_blocks_and_you_pay_first() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MANA_CHARGED_DRAGON, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (dragon, giant) = (bf(&s, P0, &MANA_CHARGED_DRAGON), bf(&s, P1, &HILL_GIANT));
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = advance_until(&attack(&s, P1, &[giant], P0), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P0, dragon, giant));
    let s = pay(&s, P0, Some(Payment::tap(&[mountain]).times(1)));
    let s = pay(&s, P1, None);
    assert_eq!(pt(&s, dragon), (6, 5));
}

/// Magmatic Force: 3 damage each upkeep, its controller choosing the target.
#[test]
fn magmatic_force_burns_each_upkeep() {
    for player in [P0, P1] {
        let s = Scenario::new()
            .turn(2)
            .active_player(if player == P0 { P1 } else { P0 })
            .step(Step::End)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .battlefield(P0, &[MAGMATIC_FORCE])
            .build();
        let s = to_upkeep_trigger(&s);
        assert_eq!(s.turn.active_player, player);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
        assert_eq!(s.player(P1).life, 17);
    }
}

/// Stranglehold: an opponent can't search, but still shuffles; its
/// controller searches as usual.
#[test]
fn stranglehold_stops_opponents_searches() {
    let tutor = |caster: PlayerId| {
        let s = plenty(Scenario::new(), caster)
            .active_player(caster)
            .battlefield(P0, &[STRANGLEHOLD])
            .hand(caster, &[DEMONIC_TUTOR])
            .library(caster, &[FOREST, GRIZZLY_BEARS])
            .build();
        play(&s, caster, &DEMONIC_TUTOR, vec![])
    };
    let s = tutor(P1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 2);
    let s = tutor(P0);
    assert!(s.pending.is_some());
}

/// Stranglehold: an opponent skips an extra turn, and its controller doesn't;
/// gone before the turn would begin, it stops nothing.
#[test]
fn stranglehold_skips_opponents_extra_turns() {
    let warp = |caster: PlayerId, disenchanted: bool| {
        let other = if caster == P0 { P1 } else { P0 };
        let s = plenty(Scenario::new(), caster)
            .active_player(caster)
            .battlefield(P0, &[STRANGLEHOLD])
            .hand(caster, &[TIME_WARP, DISENCHANT])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .build();
        let mut s = play(&s, caster, &TIME_WARP, vec![Target::Player(caster)]);
        if disenchanted {
            let it = bf(&s, P0, &STRANGLEHOLD);
            s = play(&s, caster, &DISENCHANT, vec![Target::Object(it)]);
        }
        let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
        (s.turn.active_player == caster, other)
    };
    assert!(!warp(P1, false).0, "the opponent's extra turn is skipped");
    assert!(warp(P1, true).0);
    assert!(warp(P0, false).0);
}

/// Vow of Lightning: +2/+2, first strike, and no attack on the Aura's
/// controller.
#[test]
fn vow_of_lightning_gives_first_strike() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &VOW_OF_LIGHTNING, P1, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
}

/// Chaos Warp: the revealed card enters under its owner's control if it's a
/// permanent card, and stays on top otherwise.
#[test]
fn chaos_warp_replaces_a_permanent() {
    let (mut permanent, mut nonpermanent) = (false, false);
    for seed in 0..12 {
        let s = plenty(Scenario::new(), P0)
            .seed(seed)
            .hand(P0, &[CHAOS_WARP])
            .battlefield(P1, &[HILL_GIANT])
            .library(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .build();
        let it = bf(&s, P1, &HILL_GIANT);
        let s = play(&s, P0, &CHAOS_WARP, vec![Target::Object(it)]);
        let returned = s.find_on_battlefield(P1, &HILL_GIANT).is_some();
        assert_eq!(s.player(P1).library.len(), if returned { 3 } else { 4 });
        permanent |= returned;
        nonpermanent |= !returned;
    }
    assert!(permanent && nonpermanent);
}

/// Chaos Warp's ruling: an Aura with nothing to enchant stays on top.
#[test]
fn chaos_warp_leaves_an_aura_with_nothing_to_enchant() {
    let mut seen = false;
    for seed in 0..12 {
        let s = plenty(Scenario::new(), P0)
            .seed(seed)
            .hand(P0, &[CHAOS_WARP])
            .battlefield(P1, &[SOL_RING])
            .library(P1, &[PACIFISM])
            .build();
        let it = bf(&s, P1, &SOL_RING);
        let s = play(&s, P0, &CHAOS_WARP, vec![Target::Object(it)]);
        assert!(s.pending.is_none());
        if s.find_on_battlefield(P1, &SOL_RING).is_none() {
            seen = true;
            assert!(s.permanents_controlled_by(P1).is_empty());
            assert_eq!(s.player(P1).library.len(), 2);
            assert!(s.player(P1).graveyard.is_empty());
        }
    }
    assert!(seen);
}

/// Chaos Warp's ruling: a token's owner is the player it was created under;
/// that player shuffles and reveals, whoever controls it now. The token
/// isn't a card (111.6), so what's revealed is their library's top card.
#[test]
fn chaos_warp_on_a_token_reveals_its_owners_top_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DEATH_BY_DRAGONS, HARMLESS_OFFERING, CHAOS_WARP])
        .library(P0, &[SOL_RING])
        .library(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &DEATH_BY_DRAGONS, vec![Target::Player(P1)]);
    let dragon = s.permanents_controlled_by(P0)[0];
    let s = give_away(&s, P0, dragon);
    let s = play(&s, P0, &CHAOS_WARP, vec![Target::Object(dragon)]);
    assert!(s.permanents_controlled_by(P1).is_empty());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert!(s.player(P0).library.is_empty());
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Death by Dragons: a Dragon for each player but the target.
#[test]
fn death_by_dragons_skips_the_target() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DEATH_BY_DRAGONS])
        .build();
    for (target, other) in [(P1, P0), (P0, P1)] {
        let s = play(&s, P0, &DEATH_BY_DRAGONS, vec![Target::Player(target)]);
        assert!(s.permanents_controlled_by(target).is_empty());
        let dragons = s.permanents_controlled_by(other);
        assert_eq!(dragons.len(), 1);
        assert_eq!(pt(&s, dragons[0]), (5, 5));
        assert!(s.has_keyword(dragons[0], Keyword::Flying));
    }
}
