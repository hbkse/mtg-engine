//! Assassin's Creed (ACR) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn libraries(s: Scenario) -> Scenario {
    s.unknown_library(P0, 10).unknown_library(P1, 10)
}

fn killer() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-killer"),
        "Killer",
        "{1}",
        &["Assassin"],
        2,
        2,
    )
}

fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// The trigger that just went on the stack, its targets chosen if asked.
fn targeting(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

fn freerunning() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Freerunning),
        ..Payment::from_pool()
    }
}

fn with_mana(s: &GameState, mana: &[(ManaType, u32)]) -> GameState {
    let mut s = s.clone();
    for (kind, n) in mana {
        s.players[0].mana_pool.add(*kind, *n);
    }
    s
}

/// Alexios goes to whoever's upkeep it is, and can't attack his owner.
#[test]
fn alexios_changes_sides_each_upkeep() {
    let s = libraries(Scenario::new())
        .battlefield_tapped(P0, &[ALEXIOS_DEIMOS_OF_KOSMOS])
        .build();
    let alexios = bf(&s, P0, &ALEXIOS_DEIMOS_OF_KOSMOS);
    let upkeep = |s: &GameState, p: PlayerId| {
        let s = advance_until(s, |s| {
            s.turn.active_player == p && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        resolve_top(&s)
    };
    let s = upkeep(&s, P1);
    assert_eq!(s.object(alexios).unwrap().controller, P1);
    assert!(!s.object(alexios).unwrap().tapped);
    assert_eq!(pt(&s, alexios), (5, 5));
    assert!(s.has_keyword(alexios, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. })) || s.turn.step == Step::End
    });
    if matches!(s.pending, Some(Decision::DeclareAttackers { .. })) {
        assert!(
            try_declare_attack(&s, P1, &[alexios], P0).is_err(),
            "his owner"
        );
        assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
    }
    let s = upkeep(&s, P0);
    assert_eq!(s.object(alexios).unwrap().controller, P0);
    assert_eq!(pt(&s, alexios), (6, 6));
    let s = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&s, P0, &[], P1).is_err(),
        "attacks if able"
    );
    assert!(try_declare_attack(&s, P0, &[alexios], P1).is_ok());
}

/// Ruling: Alexios can attack a planeswalker his owner controls.
#[test]
fn alexios_attacks_his_owners_planeswalkers() {
    let scenario = Scenario::new()
        .battlefield(P0, &[ALEXIOS_DEIMOS_OF_KOSMOS])
        .permanent(P0, test_jace());
    let s = at_upkeep_of(scenario, P1);
    let alexios = bf(&s, P0, &ALEXIOS_DEIMOS_OF_KOSMOS);
    let jace = s
        .permanents()
        .find(|o| o.id != alexios)
        .map(|o| o.id)
        .unwrap();
    let s = to_declare_attackers(&resolve_top(&s));
    let declare = |target| {
        let attackers = vec![AttackDeclaration {
            attacker: alexios,
            target,
        }];
        apply(
            &s,
            GameAction::declare_attackers(P1, attackers).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(AttackTarget::Player(P0)).is_err());
    assert!(declare(AttackTarget::Planeswalker(jace)).is_ok());
}

#[test]
fn alexios_cant_be_sacrificed() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[ALEXIOS_DEIMOS_OF_KOSMOS, BEAR_CUB])
        .hand(P0, &[VILLAGE_RITES])
        .build();
    let rites = |id| try_cast(&s, P0, &VILLAGE_RITES, vec![], sacrificing(id));
    assert!(rites(bf(&s, P0, &ALEXIOS_DEIMOS_OF_KOSMOS)).is_err());
    assert!(rites(bf(&s, P0, &BEAR_CUB)).is_ok());
}

#[test]
fn headsplitter_arms_its_assassin() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HEADSPLITTER])
        .build();
    let s = resolve_top(&play(&s, P0, &HEADSPLITTER, vec![]));
    let token = named(&s, "Assassin Token")[0];
    assert_eq!(pt(&s, token), (2, 1));
    assert!(s.has_keyword(token, Keyword::Menace));
    let axe = bf(&s, P0, &HEADSPLITTER);
    assert_eq!(s.object(axe).unwrap().attached_to, Some(token));
}

#[test]
fn hidden_footblade_grants_haste_and_first_strike() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HIDDEN_FOOTBLADE])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&targeting(
        &play(&s, P0, &HIDDEN_FOOTBLADE, vec![]),
        vec![obj(bear)],
    ));
    assert_eq!(pt(&s, bear), (3, 2));
    assert!(s.has_keyword(bear, Keyword::FirstStrike) && s.has_keyword(bear, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bear, Keyword::FirstStrike) && s.has_keyword(bear, Keyword::Haste));
}

/// Labyrinth Adversary: any attack of yours; the target comes after paying.
#[test]
fn labyrinth_adversary_stops_a_blocker() {
    let s = libraries(Scenario::new())
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LABYRINTH_ADVERSARY, BEAR_CUB, FOREST])
        .battlefield(P0, &[MOUNTAIN; 2])
        .battlefield(P1, &[AIR_ELEMENTAL, SHIVAN_DRAGON])
        .build();
    let (bear, air) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &AIR_ELEMENTAL));
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let lands = Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
    let s = targeting(&pay(&s, P0, Some(lands)), vec![obj(air)]);
    let s = to_declare_blockers(&resolve_top(&s));
    assert!(try_declare_blocks(&s, P1, &[(air, bear)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &SHIVAN_DRAGON), bear)]).is_ok());
}

#[test]
fn misthioss_fury_burns_the_controller_with_an_equipment() {
    let life = |board: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, board)
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[MISTHIOSS_FURY])
            .build();
        let bear = bf(&s, P1, &BEAR_CUB);
        let s = play(&s, P0, &MISTHIOSS_FURY, vec![obj(bear)]);
        assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
        s.player(P1).life
    };
    assert_eq!(life(&[BONESPLITTER]), 18);
    assert_eq!(life(&[SOL_RING]), 20);
}

/// Monastery Raid: two cards, or X for its freerunning cost; until the end
/// of your next turn.
#[test]
fn monastery_raid_exiles_two_or_x() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MONASTERY_RAID])
        .library(P0, &[FOREST, SOL_RING, ISLAND, OPT])
        .build();
    let s = play(&s, P0, &MONASTERY_RAID, vec![]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    let s = act(&s, GameAction::play_land(P0, exiled(&s, &FOREST)).build());
    bf(&s, P0, &FOREST);

    let s = Scenario::new()
        .permanent(P0, killer())
        .hand(P0, &[MONASTERY_RAID])
        .library(P0, &[FOREST, SOL_RING, ISLAND, OPT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = hit_unblocked(&s, named(&s, "Killer")[0]);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let raid = |x| {
        let s = with_mana(&s, &[(ManaType::Red, 1 + x)]);
        resolve_top(&cast_x(&s, P0, &MONASTERY_RAID, vec![], x, freerunning()))
    };
    assert_eq!(exiled_owned_by(&raid(0), P0).len(), 0);
    let s = raid(3);
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);
    let ring = exiled(&s, &SOL_RING);
    let casts = |s: &GameState| {
        let s = with_mana(s, &[(ManaType::Red, 1)]);
        cast_from(&s, P0, ring, vec![], Payment::from_pool()).is_ok()
    };
    let main = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        })
    };
    let next = main(&s, 3);
    assert!(casts(&next), "your next turn");
    assert!(!casts(&main(&next, 5)));
}

/// Origin of the Hidden Ones, chapter III: each attacking Assassin brings
/// another, which never "attacked" itself.
#[test]
fn origin_of_the_hidden_ones_assassins_multiply() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[ORIGIN_OF_THE_HIDDEN_ONES, BEAR_CUB])
            .permanent(P0, killer())
            .permanent(P0, killer())
            .counters(P0, &ORIGIN_OF_THE_HIDDEN_ONES, CounterKind::lore(), 1),
        P0,
    );
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let attackers = [named(&s, "Killer"), vec![bf(&s, P0, &BEAR_CUB)]].concat();
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    assert_eq!(s.stack.len(), 2, "not for the bear");
    let s = resolve_stack(&s);
    let tokens = named(&s, "Assassin Token");
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().all(|t| s.object(*t).unwrap().tapped));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 6 - 2);
}

#[test]
fn origin_of_the_hidden_ones_first_chapters() {
    let s = plenty(libraries(Scenario::new()), P0)
        .hand(P0, &[ORIGIN_OF_THE_HIDDEN_ONES])
        .build();
    let s = play(&s, P0, &ORIGIN_OF_THE_HIDDEN_ONES, vec![]);
    let s = resolve_top(&targeting(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert_eq!(named(&resolve_top(&s), "Assassin Token").len(), 2);
}

/// Overpowering Attack: your attackers untap, and combat comes again.
#[test]
fn overpowering_attack_gives_another_combat() {
    let s = libraries(Scenario::new())
        .permanent(P0, killer())
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[OVERPOWERING_ATTACK])
        .build();
    let k = named(&s, "Killer")[0];
    let s = hit_unblocked(&s, k);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = with_mana(&s, &[(ManaType::Red, 3)]);
    let s = resolve_top(&cast(&s, P0, &OVERPOWERING_ATTACK, vec![], freerunning()));
    assert!(!s.object(k).unwrap().tapped);
    assert!(
        s.object(bf(&s, P0, &BEAR_CUB)).unwrap().tapped,
        "it didn't attack"
    );
    let s = hit_unblocked(&s, k);
    assert_eq!((s.turn.number, s.player(P1).life), (1, 16));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.turn.number, 1);
}

#[test]
fn spartan_veteran_strikes_first_on_your_turn() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[SPARTAN_VETERAN])
        .build();
    let id = bf(&s, P0, &SPARTAN_VETERAN);
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    let s = resolve_top(&use_ability(&s, P0, &SPARTAN_VETERAN, "+1/+0", vec![]).unwrap());
    assert_eq!(pt(&s, id), (2, 1));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
}

/// Surtr: the trigger resolves before the historic spell, which may be
/// countered since.
#[test]
fn surtr_burns_for_historic_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SURTR_FIERY_JOTUN])
        .hand(P0, &[SOL_RING, BEAR_CUB, ABSTERGO_ENTERTAINMENT])
        .build();
    let bear = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(bear.stack.len(), 1);
    let land = play_land(&s, P0, &ABSTERGO_ENTERTAINMENT);
    assert!(land.stack.is_empty() && land.pending.is_none(), "not cast");
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&targeting(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.stack.len(), 1);
}

/// The Spear of Leonidas, each mode.
#[test]
fn the_spear_of_leonidas_modes() {
    let s = libraries(Scenario::new())
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THE_SPEAR_OF_LEONIDAS, P0, &BEAR_CUB)
        .hand(P0, &[FOREST])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let mode = |i| resolve_top(&option(&s, P0, i));
    assert!(mode(0).has_keyword(bear, Keyword::DoubleStrike));
    let summoned = mode(1);
    let horse = named(&summoned, "Phobos")[0];
    assert_eq!(pt(&summoned, horse), (3, 2));
    let is = summoned.characteristics(horse).unwrap();
    assert!(is.has_subtype("Horse") && is.supertypes.contains(&Supertype::Legendary));
    // Ruling: with one card in hand, it's discarded and two are drawn.
    let drawn = mode(2);
    assert_eq!(drawn.player(P0).hand.len(), 2);
    assert!(drawn.find_in_graveyard(P0, &FOREST).is_some());
}
