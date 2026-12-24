//! Behaviour tests for the red Mercadian Masques (MMQ) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn controller(s: &GameState, id: ObjectId) -> PlayerId {
    s.object(id).unwrap().controller
}

/// Crag Saurian goes to whoever controls what damages it, a spell included,
/// and back the same way; it stays there.
#[test]
fn crag_saurian_goes_to_its_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAG_SAURIAN, MOUNTAIN])
        .battlefield(P1, &[PRODIGAL_SORCERER, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let saurian = bf(&s, P0, &CRAG_SAURIAN);
    let shock = |s: &GameState, p: PlayerId| {
        let mountain = s.find_all_on_battlefield(p, &MOUNTAIN);
        let s = resolve_top(&cast(
            s,
            p,
            &SHOCK,
            vec![Target::Object(saurian)],
            Payment::tap(&mountain),
        ));
        assert_eq!(s.stack.len(), 1);
        resolve_top(&s)
    };
    // Its own controller's Shock changes nothing.
    let s = shock(&s, P0);
    assert_eq!(controller(&s, saurian), P0);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = shock(&s, P1);
    assert_eq!(controller(&s, saurian), P1);
    assert!(s.object(saurian).unwrap().summoning_sick);
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(controller(&s, saurian), P1);
}

/// Crag Saurian blocked by the opponent's creature: it leaves combat with
/// the damage dealt and joins them; killed by the damage, it goes nowhere.
#[test]
fn crag_saurian_in_combat() {
    let fight = |blocker: &OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CRAG_SAURIAN])
            .battlefield(P1, std::slice::from_ref(blocker))
            .unknown_library(P1, 5)
            .build();
        let (saurian, other) = (bf(&s, P0, &CRAG_SAURIAN), bf(&s, P1, blocker));
        let s = to_declare_blockers(&attack(&s, P0, &[saurian], P1));
        let s = block(&s, P1, other, saurian);
        (
            advance_until(&s, |s| s.turn.step == Step::PostcombatMain),
            saurian,
        )
    };
    let (s, saurian) = fight(&GRIZZLY_BEARS);
    assert_eq!(controller(&s, saurian), P1);
    let (s, saurian) = fight(&CRAW_WURM);
    assert!(s.object(saurian).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn battle_squadron_counts_your_creatures_in_every_zone() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_SQUADRON, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BATTLE_SQUADRON])
        .graveyard(P0, &[BATTLE_SQUADRON])
        .build();
    let squadron = on(&s, P0, &BATTLE_SQUADRON);
    assert_eq!(s.power(squadron), Some(2));
    assert_eq!(s.toughness(squadron), Some(2));
    let in_hand = s.find_in_hand(P0, &BATTLE_SQUADRON).unwrap();
    let dead = s.find_in_graveyard(P0, &BATTLE_SQUADRON).unwrap();
    assert_eq!(s.power(in_hand), Some(2));
    assert_eq!(s.toughness(dead), Some(2));
}

#[test]
fn blaster_mage_destroys_a_wall() {
    let s = Scenario::new()
        .battlefield(P0, &[BLASTER_MAGE])
        .battlefield(P1, &[WALL_OF_WOOD, GRIZZLY_BEARS])
        .hand(P0, &[SWAMP])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = on(&s, P0, &BLASTER_MAGE);
    let card = s.find_in_hand(P0, &SWAMP).unwrap();
    let discarding = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let i = ability_index(&s, mage, "Destroy");
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    assert!(
        activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(bears)],
            discarding.clone()
        )
        .is_err()
    );
    let wall = on(&s, P1, &WALL_OF_WOOD);
    let s = activate(&s, P0, mage, i, vec![Target::Object(wall)], discarding).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &WALL_OF_WOOD).is_none());
}

#[test]
fn blood_hound_grows_with_damage_and_shrinks_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_HOUND])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hound = on(&s, P0, &BLOOD_HOUND);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.power(hound), Some(1));
    let s = option(&s, P0, 1);
    assert_eq!(s.power(hound), Some(4));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.power(hound), Some(1));
}

#[test]
fn blood_hound_ignores_damage_to_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_HOUND])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
}

fn red_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn red_all(s: &GameState, p: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == p && o.card.oracle_id.as_ref() == Some(card)
        })
        .collect()
}

fn red_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn red_alt(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional,
        ..Payment::default()
    }
}

fn red_discarding(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

fn red_pool() -> Payment {
    Payment::from_pool()
}

fn red_obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Attacks with `attackers` and runs to P1's block decision.
fn red_attack(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = to_declare_attackers(s);
    let s = attack(&s, P0, attackers, P1);
    to_declare_blockers(&resolve_stack(&s))
}

#[test]
fn cave_sense_grows_and_grants_mountainwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, MOUNTAIN])
        .hand(P0, &[CAVE_SENSE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = red_bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &CAVE_SENSE, vec![red_obj(bears)], red_pool());
    let s = resolve_top(&s);
    assert_eq!(red_pt(&s, bears), (3, 3));
    let giant = red_bf(&s, P1, &HILL_GIANT);
    let s = red_attack(&s, &[bears]);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

#[test]
fn cave_in_exiles_a_red_card_and_damages_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CAVE_IN, SHOCK, GIANT_GROWTH])
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let exiling = |c| red_alt(vec![AdditionalCost::Exile(c)]);
    assert!(try_cast(&s, P0, &CAVE_IN, vec![], exiling(growth)).is_err());
    let s = cast(&s, P0, &CAVE_IN, vec![], exiling(shock));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(red_bf(&s, P1, &HILL_GIANT)).unwrap().damage, 2);
    assert_eq!((s.players[0].life, s.players[1].life), (18, 18));
}

#[test]
fn cavern_crawler_pumps_and_walks_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVERN_CRAWLER])
        .battlefield(P1, &[HILL_GIANT, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let crawler = red_bf(&s, P0, &CAVERN_CRAWLER);
    let i = ability_index(&s, crawler, "+1/-1");
    let s = resolve_stack(&activate(&s, P0, crawler, i, vec![], red_pool()).unwrap());
    let s = resolve_stack(&activate(&s, P0, crawler, i, vec![], red_pool()).unwrap());
    assert_eq!(red_pt(&s, crawler), (2, 1));
    let giant = red_bf(&s, P1, &HILL_GIANT);
    let s = red_attack(&s, &[crawler]);
    assert!(try_declare_blocks(&s, P1, &[(giant, crawler)]).is_err());
}

#[test]
fn ceremonial_guard_dies_at_end_of_combat_after_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[CEREMONIAL_GUARD])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let guard = red_bf(&s, P0, &CEREMONIAL_GUARD);
    let s = red_attack(&s, &[guard]);
    assert!(s.find_on_battlefield(P0, &CEREMONIAL_GUARD).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P0, &CEREMONIAL_GUARD).is_none());
    assert_eq!(s.players[1].life, 17);
}

#[test]
fn ceremonial_guard_dies_at_end_of_combat_after_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[CEREMONIAL_GUARD])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let bears = red_bf(&s, P0, &GRIZZLY_BEARS);
    let guard = red_bf(&s, P1, &CEREMONIAL_GUARD);
    let s = red_attack(&s, &[bears]);
    let s = block(&s, P1, guard, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P1, &CEREMONIAL_GUARD).is_none());
}

#[test]
fn close_quarters_pings_once_per_blocked_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CLOSE_QUARTERS, GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (a, b, free) = (
        red_bf(&s, P0, &GRIZZLY_BEARS),
        red_bf(&s, P0, &HILL_GIANT),
        red_bf(&s, P0, &ORNITHOPTER),
    );
    let (x, y) = (red_bf(&s, P1, &GRIZZLY_BEARS), red_bf(&s, P1, &HILL_GIANT));
    let s = red_attack(&s, &[a, b, free]);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: x,
                    attacker: a,
                },
                BlockDeclaration {
                    blocker: y,
                    attacker: b,
                },
            ],
        )
        .build(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_stack(&s);
    assert_eq!(s.players[1].life, 18);
}

#[test]
fn crash_sacrifices_a_mountain_to_destroy_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .hand(P0, &[CRASH])
        .build();
    let mountain = red_bf(&s, P0, &MOUNTAIN);
    let forest = red_bf(&s, P0, &FOREST);
    let thopter = red_bf(&s, P1, &ORNITHOPTER);
    let bears = red_bf(&s, P1, &GRIZZLY_BEARS);
    let pay = |c| red_alt(vec![AdditionalCost::Sacrifice(c)]);
    assert!(try_cast(&s, P0, &CRASH, vec![red_obj(thopter)], pay(forest)).is_err());
    assert!(try_cast(&s, P0, &CRASH, vec![red_obj(bears)], pay(mountain)).is_err());
    let s = cast(&s, P0, &CRASH, vec![red_obj(thopter)], pay(mountain));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

#[test]
fn flailing_manticore_can_be_pumped_or_shrunk_by_either_player() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAILING_MANTICORE])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let m = red_bf(&s, P0, &FLAILING_MANTICORE);
    assert!(s.has_keyword(m, Keyword::Flying));
    assert!(s.has_keyword(m, Keyword::FirstStrike));
    let up = ability_index(&s, m, "+1/+1");
    let down = ability_index(&s, m, "-1/-1");
    let s = resolve_stack(&activate(&s, P0, m, up, vec![], red_pool()).unwrap());
    assert_eq!(red_pt(&s, m), (4, 4));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&activate(&s, P1, m, down, vec![], red_pool()).unwrap());
    assert_eq!(red_pt(&s, m), (3, 3));
}

#[test]
fn flailing_ogre_can_be_shrunk_to_death_by_an_opponent() {
    let s = Scenario::new()
        .battlefield(P1, &[FLAILING_OGRE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ogre = red_bf(&s, P1, &FLAILING_OGRE);
    let down = ability_index(&s, ogre, "-1/-1");
    let mut s = s;
    for _ in 0..3 {
        s = resolve_stack(&activate(&s, P0, ogre, down, vec![], red_pool()).unwrap());
    }
    assert!(s.find_on_battlefield(P1, &FLAILING_OGRE).is_none());
}

#[test]
fn flailing_soldier_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAILING_SOLDIER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let soldier = red_bf(&s, P0, &FLAILING_SOLDIER);
    let up = ability_index(&s, soldier, "+1/+1");
    let s = resolve_stack(&activate(&s, P0, soldier, up, vec![], red_pool()).unwrap());
    assert_eq!(red_pt(&s, soldier), (3, 3));
}

#[test]
fn flaming_sword_flashes_in_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FLAMING_SWORD])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = red_bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &FLAMING_SWORD, vec![red_obj(bears)], red_pool());
    let s = resolve_top(&s);
    assert_eq!(red_pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

#[test]
fn furious_assault_triggers_on_creature_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[FURIOUS_ASSAULT])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = red_bf(&s, P1, &HILL_GIANT);
    let shocked = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], red_pool());
    assert_eq!(shocked.stack.len(), 1);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], red_pool());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![red_obj(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.players[1].life, 19);
}

#[test]
fn gerrards_irregulars_attack_at_once_with_trample() {
    let s = Scenario::new()
        .hand(P0, &[GERRARDS_IRREGULARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &GERRARDS_IRREGULARS, vec![], red_pool()));
    let g = red_bf(&s, P0, &GERRARDS_IRREGULARS);
    assert!(s.has_keyword(g, Keyword::Trample));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[g], P1).is_ok());
}

#[test]
fn hammer_mage_destroys_artifacts_up_to_x() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMMER_MAGE, ORNITHOPTER])
        .battlefield(P1, &[SOL_RING, MIND_STONE, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mage = red_bf(&s, P0, &HAMMER_MAGE);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, mage, "mana value X or less");
    assert!(
        activate_x(&s, P0, mage, i, vec![], red_pool(), 1).is_err(),
        "no discard"
    );
    let s = activate_x(&s, P0, mage, i, vec![], red_discarding(shock), 1).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn hired_giant_lets_the_opponent_fetch_a_land() {
    let go = |accept: bool| {
        let s = Scenario::new()
            .hand(P0, &[HIRED_GIANT])
            .library(P0, &[FOREST])
            .library(P1, &[FOREST, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = resolve_top(&cast(&s, P0, &HIRED_GIANT, vec![], red_pool()));
        let s = resolve_top(&s);
        let s = if accept {
            let s = option(&s, P1, 1);
            let forest = find_in_library(&s, P1, &FOREST).unwrap();
            let bears = find_in_library(&s, P1, &GRIZZLY_BEARS).unwrap();
            assert!(
                apply(
                    &s,
                    GameAction::ChooseObjects {
                        player: P1,
                        objects: vec![bears]
                    },
                    &ApplyFlags::NONE
                )
                .is_err()
            );
            choose(&s, P1, vec![forest])
        } else {
            option(&s, P1, 0)
        };
        assert!(s.find_on_battlefield(P0, &FOREST).is_none());
        s.find_on_battlefield(P1, &FOREST).is_some()
    };
    assert!(go(true));
    assert!(!go(false));
}

#[test]
fn kris_mage_discards_to_deal_one() {
    let s = Scenario::new()
        .battlefield(P0, &[KRIS_MAGE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = red_bf(&s, P0, &KRIS_MAGE);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, mage, "1 damage");
    let face = vec![Target::Player(P1)];
    assert!(activate(&s, P0, mage, i, face.clone(), red_pool()).is_err());
    let s = activate(&s, P0, mage, i, face, red_discarding(shock)).unwrap();
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.object(mage).unwrap().tapped);
    assert_eq!(resolve_stack(&s).players[1].life, 19);
}

#[test]
fn kyren_glider_flies_and_cannot_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[KYREN_GLIDER])
        .build();
    let bears = red_bf(&s, P0, &GRIZZLY_BEARS);
    let glider = red_bf(&s, P1, &KYREN_GLIDER);
    assert!(s.has_keyword(glider, Keyword::Flying));
    let s = red_attack(&s, &[bears]);
    assert!(try_declare_blocks(&s, P1, &[(glider, bears)]).is_err());
}

#[test]
fn kyren_legate_is_free_with_their_plains_and_your_mountain() {
    let go = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .hand(P0, &[KYREN_LEGATE])
            .build();
        try_cast(&s, P0, &KYREN_LEGATE, vec![], red_alt(vec![]))
    };
    assert!(go(&[MOUNTAIN], &[PLAINS]).is_ok());
    assert!(go(&[MOUNTAIN], &[]).is_err());
    assert!(go(&[], &[PLAINS]).is_err());
    assert!(go(&[PLAINS], &[MOUNTAIN]).is_err());
}

#[test]
fn kyren_negotiations_taps_a_creature_to_ping_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[KYREN_NEGOTIATIONS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let n = red_bf(&s, P0, &KYREN_NEGOTIATIONS);
    let bears = red_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = red_bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, n, "Tap an untapped creature");
    let tapping = |c| Payment {
        additional: vec![AdditionalCost::Tap(vec![c])],
        ..Payment::default()
    };
    let face = vec![Target::Player(P1)];
    assert!(activate(&s, P0, n, i, vec![red_obj(giant)], tapping(bears)).is_err());
    assert!(activate(&s, P0, n, i, face.clone(), tapping(giant)).is_err());
    let s = activate(&s, P0, n, i, face.clone(), tapping(bears)).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.players[1].life, 19);
    assert!(activate(&s, P0, n, i, face, tapping(bears)).is_err());
}

#[test]
fn kyren_sniper_may_ping_on_your_upkeep() {
    let go = |yes: usize| {
        let s = Scenario::new()
            .active_player(P1)
            .turn(2)
            .battlefield(P0, &[KYREN_SNIPER])
            .library(P0, &[FOREST; 3])
            .library(P1, &[FOREST; 3])
            .build();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve_top(&s);
        option(&s, P0, yes).players[1].life
    };
    assert_eq!(go(1), 19);
    assert_eq!(go(0), 20);
}

#[test]
fn lava_runner_makes_the_targeting_player_sacrifice_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[LAVA_RUNNER, MOUNTAIN])
        .battlefield(P1, &[FOREST, PLAINS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let runner = red_bf(&s, P0, &LAVA_RUNNER);
    assert!(s.has_keyword(runner, Keyword::Haste));
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &SHOCK, vec![red_obj(runner)], red_pool());
    let s = resolve_top(&s);
    let forest = red_bf(&s, P1, &FOREST);
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn lava_runner_makes_its_own_controller_sacrifice_too() {
    let s = Scenario::new()
        .battlefield(P0, &[LAVA_RUNNER, MOUNTAIN])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let runner = red_bf(&s, P0, &LAVA_RUNNER);
    let s = cast(&s, P0, &GIANT_GROWTH, vec![red_obj(runner)], red_pool());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

#[test]
fn lightning_hounds_strike_first() {
    let s = Scenario::new().battlefield(P0, &[LIGHTNING_HOUNDS]).build();
    let hounds = red_bf(&s, P0, &LIGHTNING_HOUNDS);
    assert!(s.has_keyword(hounds, Keyword::FirstStrike));
}

#[test]
fn lithophage_eats_a_mountain_or_dies() {
    let go = |pay_it: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .turn(2)
            .battlefield(P0, &[LITHOPHAGE, MOUNTAIN, FOREST])
            .library(P0, &[FOREST; 3])
            .library(P1, &[FOREST; 3])
            .build();
        let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
        let s = resolve_top(&s);
        let mountain = red_bf(&s, P0, &MOUNTAIN);
        let s = choose(&s, P0, if pay_it { vec![mountain] } else { vec![] });
        (
            s.find_on_battlefield(P0, &LITHOPHAGE).is_some(),
            s.find_on_battlefield(P0, &MOUNTAIN).is_some(),
        )
    };
    assert_eq!(go(true), (true, false));
    assert_eq!(go(false), (false, true));
}

#[test]
fn lunge_damages_a_creature_and_a_player() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LUNGE])
        .hand(P1, &[UNSUMMON])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let bears = red_bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &LUNGE,
        vec![red_obj(bears), Target::Player(P1)],
        red_pool(),
    );
    let done = resolve_top(&s);
    assert!(done.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(done.players[1].life, 18);
    // Rule 608.2b: the legal target is still dealt damage.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &UNSUMMON, vec![red_obj(bears)], red_pool());
    assert_eq!(resolve_stack(&s).players[1].life, 18);
}

#[test]
fn magistrates_veto_stops_white_and_blue_blockers_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGISTRATES_VETO, HILL_GIANT])
        .battlefield(
            P1,
            &[SAVANNAH_LIONS, MERFOLK_OF_THE_PEARL_TRIDENT, GRIZZLY_BEARS],
        )
        .build();
    let giant = red_bf(&s, P0, &HILL_GIANT);
    let lions = red_bf(&s, P1, &SAVANNAH_LIONS);
    let merfolk = red_bf(&s, P1, &MERFOLK_OF_THE_PEARL_TRIDENT);
    let bears = red_bf(&s, P1, &GRIZZLY_BEARS);
    let s = red_attack(&s, &[giant]);
    assert!(try_declare_blocks(&s, P1, &[(lions, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(merfolk, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_ok());
}

#[test]
fn mercadias_downfall_counts_defending_players_nonbasic_lands() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                MUTAVAULT,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[MUTAVAULT, MUTAVAULT, FOREST])
        .hand(P0, &[MERCADIAS_DOWNFALL])
        .build();
    let bears = red_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = red_bf(&s, P0, &HILL_GIANT);
    assert_eq!(red_all(&s, P1, &MUTAVAULT).len(), 2);
    let s = red_attack(&s, &[bears]);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let mut s = s;
    for land in red_all(&s, P0, &MOUNTAIN) {
        s = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Red).unwrap();
    }
    let s = cast(&s, P0, &MERCADIAS_DOWNFALL, vec![], red_pool());
    let s = resolve_top(&s);
    assert_eq!(red_pt(&s, bears), (4, 2));
    assert_eq!(red_pt(&s, giant), (3, 3), "not attacking");
}

#[test]
fn pulverize_sacrifices_two_mountains_and_destroys_all_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, SOL_RING])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .hand(P0, &[PULVERIZE])
        .build();
    let m = red_all(&s, P0, &MOUNTAIN);
    let pay =
        |ids: &[ObjectId]| red_alt(ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect());
    assert!(try_cast(&s, P0, &PULVERIZE, vec![], pay(&m[..1])).is_err());
    let s = cast(&s, P0, &PULVERIZE, vec![], pay(&m));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Ten mana of each colour in `player`'s pool.
fn rich(scenario: Scenario, player: PlayerId) -> Scenario {
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .fold(scenario, |sc, m| sc.mana(player, m, 10))
}

/// P0 casts `card` from the pool and it resolves.
fn play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// `player` activates the ability of `id` its text names, from the pool.
fn use_ability(
    s: &GameState,
    player: PlayerId,
    id: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, id, fragment);
    activate(s, player, id, i, targets, Payment::from_pool())
}

/// Brawl: every creature can tap to deal damage equal to its power.
#[test]
fn brawl_makes_creatures_shoot() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BRAWL])
        .build();
    let s = play(&s, &BRAWL, vec![]);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let shot = use_ability(&s, P0, giant, "deals damage", vec![Target::Object(bears)]).unwrap();
    // The Bears shoot back in response, though not summoning sick.
    let s = act(&shot, GameAction::pass(P0));
    let s = use_ability(&s, P1, bears, "deals damage", vec![Target::Object(giant)]).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Blood Oath: 3 damage for each card of the chosen type in the hand, a card
/// with several types counting for each.
#[test]
fn blood_oath_counts_the_chosen_type() {
    let s = rich(Scenario::new(), P0)
        .hand(P0, &[BLOOD_OATH])
        .hand(P1, &[ORNITHOPTER, GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .build();
    let s = play(&s, &BLOOD_OATH, vec![Target::Player(P1)]);
    for (i, ty) in CardType::ALL.iter().enumerate() {
        let life = option(&s, P0, i).player(P1).life;
        let cards = match ty {
            CardType::Creature => 2,
            CardType::Artifact | CardType::Land | CardType::Instant => 1,
            _ => 0,
        };
        assert_eq!(life, 20 - 3 * cards, "{ty:?}");
    }
}

/// Territorial Dispute: nobody can play lands (one may still be put onto
/// the battlefield), and its controller sacrifices a land each upkeep or it.
#[test]
fn territorial_dispute_stops_land_plays_and_eats_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRITORIAL_DISPUTE, MOUNTAIN])
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let play = |s: &GameState, p| {
        let id = s.find_in_hand(p, &FOREST).unwrap();
        apply(s, GameAction::play_land(p, id).build(), &ApplyFlags::NONE)
    };
    assert!(play(&s, P0).is_err());
    let theirs = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(play(&theirs, P1).is_err());
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && s.stack.len() == 1
    }));
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let kept = choose(&s, P0, vec![mountain]);
    assert!(kept.find_on_battlefield(P0, &TERRITORIAL_DISPUTE).is_some());
    assert!(kept.find_on_battlefield(P0, &MOUNTAIN).is_none());
    let lost = choose(&s, P0, vec![]);
    assert!(lost.find_on_battlefield(P0, &TERRITORIAL_DISPUTE).is_none());
    assert!(lost.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Uphill Battle: creatures an opponent casts, or plays as a land, enter
/// tapped; yours, and one an opponent puts onto the battlefield, don't.
#[test]
fn uphill_battle_taps_creatures_opponents_play() {
    for (owner, tapped) in [(P1, true), (P0, false)] {
        let s = Scenario::new()
            .battlefield(owner, &[UPHILL_BATTLE])
            .hand(P0, &[GRIZZLY_BEARS, DRYAD_ARBOR, FATED_RETURN])
            .graveyard(P0, &[HILL_GIANT])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Black, 7)
            .build();
        let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
        let s = play_land(&s, P0, &DRYAD_ARBOR);
        let green = Payment {
            pool: Some(vec![0, 1]),
            ..Payment::default()
        };
        let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], green));
        let s = cast(
            &s,
            P0,
            &FATED_RETURN,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let is_tapped = |card: &OracleId| {
            s.object(s.find_on_battlefield(P0, card).unwrap())
                .unwrap()
                .tapped
        };
        assert_eq!(is_tapped(&DRYAD_ARBOR), tapped);
        assert_eq!(is_tapped(&GRIZZLY_BEARS), tapped);
        assert!(!is_tapped(&HILL_GIANT));
    }
}

/// War Cadence: this turn creatures can't block unless their controller
/// pays {X} for each.
#[test]
fn war_cadence_charges_each_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_CADENCE, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cadence = s.find_on_battlefield(P0, &WAR_CADENCE).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = activate_x(&s, P0, cadence, 0, vec![], Payment::from_pool(), 2).unwrap();
    let s = to_declare_attackers(&resolve_top(&s));
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let block = |paying: usize| {
        let blocks = vec![BlockDeclaration {
            blocker: bears,
            attacker: giant,
        }];
        apply(
            &s,
            GameAction::declare_blockers(P1, blocks)
                .payment(Payment::tap(&forests[..paying]))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(0).is_err());
    assert!(block(1).is_err());
    assert!(block(2).is_ok());
}

/// Volcanic Wind: as much damage as there are creatures as it's cast,
/// divided; with none, it has no targets and does nothing.
#[test]
fn volcanic_wind_divides_the_number_of_creatures() {
    let s = Scenario::new()
        .hand(P0, &[VOLCANIC_WIND])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let wind =
        |targets: Vec<Target>| try_cast(&s, P0, &VOLCANIC_WIND, targets, Payment::from_pool());
    assert!(wind(vec![bears, bears]).is_err());
    assert!(wind(vec![bears; 4]).is_err());
    let next = resolve_top(&wind(vec![bears, bears, Target::Object(angel)]).unwrap());
    assert!(next.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(next.object(angel).unwrap().damage, 1);
    let s = Scenario::new()
        .hand(P0, &[VOLCANIC_WIND])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast(&s, P0, &VOLCANIC_WIND, vec![], Payment::from_pool());
    assert!(resolve_top(&s).stack.is_empty());
}

fn gone(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_none()
}

#[test]
fn puppets_verdict_destroys_small_or_big_by_the_flip() {
    let (mut small, mut big) = (0, 0);
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[PUPPETS_VERDICT])
            .mana(P0, ManaType::Red, 3)
            .build();
        let s = cast(&s, P0, &PUPPETS_VERDICT, vec![], Payment::from_pool());
        let s = resolve_stack(&s);
        let bears = gone(&s, P0, &GRIZZLY_BEARS);
        let giant = gone(&s, P1, &HILL_GIANT);
        assert!(bears != giant, "exactly one side is destroyed");
        if bears {
            small += 1;
        } else {
            big += 1;
        }
    }
    assert!(small > 0 && big > 0, "{small} / {big}");
}

#[test]
fn robber_fly_makes_the_defending_player_redraw_their_hand_once() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ROBBER_FLY])
        .battlefield(P1, &[CLOUD_SPRITE, CLOUD_SPRITE])
        .hand(P0, &[FOREST])
        .hand(P1, &[SWAMP, SWAMP, SWAMP])
        .library(P1, &[FOREST; 5])
        .build();
    let fly = on(&s, P0, &ROBBER_FLY);
    let blockers: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).is_some_and(|o| o.controller == P1))
        .collect();
    let s = attack(&s, P0, &[fly], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(blockers[0], fly), (blockers[1], fly)]).unwrap();
    assert_eq!(s.stack.len(), 1, "triggers once for two blockers");
    let s = resolve_top(&s);
    let p1 = s.player(P1);
    assert_eq!(p1.hand.len(), 3);
    assert_eq!(p1.library.len(), 2);
    assert_eq!(p1.graveyard.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 1, "only the defending player");
}

#[test]
fn seismic_mage_destroys_a_land_by_discarding_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SEISMIC_MAGE])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[SWAMP])
        .mana(P0, ManaType::Red, 3)
        .build();
    let mage = on(&s, P0, &SEISMIC_MAGE);
    let forest = on(&s, P1, &FOREST);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &SWAMP).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let i = ability_index(&s, mage, "Destroy target land");
    assert!(
        activate(&s, P0, mage, i, vec![Target::Object(bears)], pay.clone()).is_err(),
        "a creature isn't a land"
    );
    assert!(
        activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a card must be discarded"
    );
    let s = activate(&s, P0, mage, i, vec![Target::Object(forest)], pay).unwrap();
    assert!(s.object(mage).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    let s = resolve_stack(&s);
    assert!(gone(&s, P1, &FOREST));
}

#[test]
fn tectonic_break_makes_each_player_sacrifice_x_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SWAMP, PLAINS])
        .battlefield(P1, &[ISLAND, MOUNTAIN])
        .hand(P0, &[TECTONIC_BREAK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_x(&s, P0, &TECTONIC_BREAK, vec![], 2, Payment::from_pool());
    let s = resolve_top(&s);
    // P1 has exactly two lands: no choice to make for them.
    let mine = [on(&s, P0, &FOREST), on(&s, P0, &SWAMP)];
    let s = choose(&s, P0, mine.to_vec());
    assert!(gone(&s, P0, &FOREST) && gone(&s, P0, &SWAMP));
    assert!(!gone(&s, P0, &PLAINS));
    assert!(gone(&s, P1, &ISLAND) && gone(&s, P1, &MOUNTAIN));
}

#[test]
fn thunderclap_may_sacrifice_a_mountain_instead_of_paying_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[THUNDERCLAP])
        .build();
    let mountain = on(&s, P0, &MOUNTAIN);
    let forest = on(&s, P0, &FOREST);
    let giant = on(&s, P1, &HILL_GIANT);
    let pay = |land| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::from_pool()
    };
    let t = vec![Target::Object(giant)];
    assert!(try_cast(&s, P0, &THUNDERCLAP, t.clone(), pay(forest)).is_err());
    let s = cast(&s, P0, &THUNDERCLAP, t, pay(mountain));
    assert!(gone(&s, P0, &MOUNTAIN));
    let s = resolve_stack(&s);
    assert!(gone(&s, P1, &HILL_GIANT));
}

#[test]
fn warmonger_damages_nonfliers_and_players_and_anyone_may_activate_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WARMONGER, CLOUD_SPRITE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let monger = on(&s, P0, &WARMONGER);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let sprite = on(&s, P0, &CLOUD_SPRITE);
    let i = ability_index(&s, monger, "each creature without flying");
    let s = activate(&s, P1, monger, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.object(monger).unwrap().damage, 1);
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.object(sprite).unwrap().damage, 0);
    assert_eq!((s.players[0].life, s.players[1].life), (19, 19));
}

#[test]
fn warpath_damages_blockers_and_blocked_creatures_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                HILL_GIANT,
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[WARPATH])
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let angel = on(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[giant, bears], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, angel, giant);
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id == Some(MOUNTAIN))
        })
        .collect();
    let s = cast(&s, P0, &WARPATH, vec![], Payment::tap(&lands));
    let s = resolve_top(&s);
    assert!(gone(&s, P0, &HILL_GIANT), "blocked");
    assert_eq!(s.object(angel).unwrap().damage, 3, "blocking");
    assert!(!gone(&s, P0, &GRIZZLY_BEARS), "unblocked");
    assert!(!gone(&s, P1, &BEAR_CUB), "not blocking");
}

/// Lunge says "target" twice (rule 115.3): an animated planeswalker can be
/// both the creature and the planeswalker.
#[test]
fn lunge_may_target_one_permanent_twice() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[GIDEON_OF_THE_TRIALS])
        .hand(P0, &[LUNGE])
        .build();
    let gideon = bf(&s, P0, &GIDEON_OF_THE_TRIALS);
    let i = ability_index(&s, gideon, "4/4");
    let s = resolve_top(&activate(&s, P0, gideon, i, vec![], Payment::default()).unwrap());
    let both = vec![Target::Object(gideon); 2];
    assert!(try_cast(&s, P0, &LUNGE, both, Payment::from_pool()).is_ok());
}

/// Lunge: with one target gone, the other is still dealt its 2 damage
/// (rule 608.2b).
#[test]
fn lunge_with_its_creature_gone_still_hits_the_player() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LUNGE, LIGHTNING_BOLT])
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = cast(
        &s,
        P0,
        &LUNGE,
        vec![bears, Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![bears], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Brawl: a creature killed in response still deals damage equal to the
/// power it last had (rule 608.2h); one that arrives later has no ability.
#[test]
fn brawl_uses_last_known_power_and_skips_newcomers() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BRAWL, LIGHTNING_BOLT, LLANOWAR_ELVES])
        .build();
    let s = play(&s, &BRAWL, vec![]);
    let s = play(&s, &LLANOWAR_ELVES, vec![]);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let abilities = |id| s.ability_list(id).len();
    assert_eq!(abilities(elves), 1);
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = use_ability(&s, P0, giant, "deals damage", vec![Target::Object(angel)]).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

/// War Cadence with X = 0: the cost of zero isn't paid automatically, so a
/// creature that must block needn't (509.1c); two activations add up.
#[test]
fn war_cadence_costs_add_up_and_zero_frees_a_lured_blocker() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[WAR_CADENCE, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .hand(P0, &[HUNT_DOWN])
        .build();
    let cadence = bf(&s, P0, &WAR_CADENCE);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let lured = play(
        &s,
        &HUNT_DOWN,
        vec![Target::Object(bears), Target::Object(giant)],
    );
    let use_x = |s: &GameState, x| {
        resolve_top(&activate_x(s, P0, cadence, 0, vec![], Payment::from_pool(), x).unwrap())
    };
    let combat =
        |s: &GameState| to_declare_blockers(&attack(&to_declare_attackers(s), P0, &[giant], P1));
    assert!(try_declare_blocks(&combat(&lured), P1, &[]).is_err());
    let free = combat(&use_x(&lured, 0));
    assert!(try_declare_blocks(&free, P1, &[]).is_ok());
    assert!(try_declare_blocks(&free, P1, &[(bears, giant)]).is_ok());
    let twice = combat(&use_x(&use_x(&s, 1), 2));
    let block = |n: usize| {
        let blocks = vec![BlockDeclaration {
            blocker: bears,
            attacker: giant,
        }];
        let action = GameAction::declare_blockers(P1, blocks).payment(Payment::tap(&forests[..n]));
        apply(&twice, action.build(), &ApplyFlags::NONE).is_ok()
    };
    assert!(!block(2) && block(3));
}

/// Robber Fly killed with its ability on the stack: the player it was
/// attacking still redraws (rule 508.5). An empty hand draws nothing.
#[test]
fn robber_fly_works_after_it_dies_and_draws_nothing_for_an_empty_hand() {
    for cards in [0, 2] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ROBBER_FLY])
            .battlefield(P1, &[CLOUD_SPRITE, MOUNTAIN])
            .hand(P1, &vec![SWAMP; cards])
            .hand(P1, &[LIGHTNING_BOLT])
            .library(P1, &[FOREST; 5])
            .build();
        let fly = bf(&s, P0, &ROBBER_FLY);
        let sprite = bf(&s, P1, &CLOUD_SPRITE);
        let s = to_declare_blockers(&attack(&s, P0, &[fly], P1));
        let s = block(&s, P1, sprite, fly);
        let s = act(&s, GameAction::pass(P0));
        let mountain = Payment::tap(&[bf(&s, P1, &MOUNTAIN)]);
        let s = cast(&s, P1, &LIGHTNING_BOLT, vec![Target::Object(fly)], mountain);
        let s = resolve_stack(&s);
        assert!(gone(&s, P0, &ROBBER_FLY));
        assert_eq!(s.player(P1).hand.len(), cards);
        assert_eq!(s.player(P1).library.len(), 5 - cards);
    }
}

/// Mercadia's Downfall cast by the defending player counts their own lands.
#[test]
fn mercadias_downfall_cast_by_the_defending_player() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, TREETOP_VILLAGE])
        .battlefield(
            P1,
            &[
                TREETOP_VILLAGE,
                TREETOP_VILLAGE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P1, &[MERCADIAS_DOWNFALL])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = act(&s, GameAction::pass(P0));
    let lands = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MERCADIAS_DOWNFALL,
        vec![],
        Payment::tap(&lands),
    ));
    assert_eq!(s.power(bears), Some(4));
}

/// Uphill Battle: a copy of a creature spell was never played (707.10), so
/// the token it becomes enters untapped.
#[test]
fn uphill_battle_leaves_a_copied_spell_untapped() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P1, &[UPHILL_BATTLE])
        .hand(P0, &[GRIZZLY_BEARS, DOUBLE_MAJOR])
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &DOUBLE_MAJOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let mut tapped: Vec<bool> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.tapped)
        .collect();
    tapped.sort();
    assert_eq!(tapped, [false, true]);
}
