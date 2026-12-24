//! Behaviour tests for the colorless Zendikar (ZEN) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Trailblazer's Boots: the equipped creature has nonbasic landwalk (rule
/// 702.14c): unblockable while the defender controls a nonbasic land, a
/// basic one doesn't count.
#[test]
fn trailblazers_boots_grant_nonbasic_landwalk() {
    for (land, blockable) in [(TROPICAL_ISLAND, false), (FOREST, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &TRAILBLAZERS_BOOTS, P0, &GRIZZLY_BEARS)
            .battlefield(P1, &[GIANT_SPIDER, land.clone()])
            .build();
        let attacker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[attacker], P1));
        assert_eq!(
            try_declare_blocks(&s, P1, &[(spider, attacker)]).is_ok(),
            blockable,
            "{land:?}"
        );
    }
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Equips `equipment` to `creature` by activating its equip ability.
fn equip_to(s: &GameState, equipment: ObjectId, creature: ObjectId) -> GameState {
    let i = ability_index(s, equipment, "Equip");
    settle(
        &activate(
            s,
            P0,
            equipment,
            i,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        )
        .expect("equip is legal"),
    )
}

/// Blade of the Bloodchief: whenever a creature dies a +1/+1 counter on
/// the equipped creature (two for a Vampire); none unequipped.
#[test]
fn blade_of_the_bloodchief_counts_deaths() {
    let run = |wielder: OracleId, equip: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[BLADE_OF_THE_BLOODCHIEF, wielder.clone()])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Colorless, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let blade = bf(&s, P0, &BLADE_OF_THE_BLOODCHIEF);
        let w = bf(&s, P0, &wielder);
        let lions = bf(&s, P1, &SAVANNAH_LIONS);
        let s = if equip { equip_to(&s, blade, w) } else { s };
        assert_eq!(
            s.object(blade).unwrap().attached_to.is_some(),
            equip,
            "equipped"
        );
        let t = settle(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        ));
        assert!(t.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
        t.object(w).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(run(GRIZZLY_BEARS, true), 1);
    assert_eq!(run(GUUL_DRAZ_VAMPIRE, true), 2);
    assert_eq!(run(GRIZZLY_BEARS, false), 0);
}

/// Carnage Altar: {3}, sacrifice a creature: draw a card.
#[test]
fn carnage_altar_trades_a_creature_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CARNAGE_ALTAR, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let altar = bf(&s, P0, &CARNAGE_ALTAR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = settle(
        &activate(
            &s,
            P0,
            altar,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.player(P0).hand.len(), 1);
    // Without a creature to sacrifice it can't be activated.
    let s = Scenario::new()
        .battlefield(P0, &[CARNAGE_ALTAR])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let altar = bf(&s, P0, &CARNAGE_ALTAR);
    assert!(activate(&s, P0, altar, 0, vec![], Payment::from_pool()).is_err());
}

/// Eldrazi Monument: +1/+1, flying and indestructible for your creatures;
/// at your upkeep sacrifice a creature, or the Monument if you have none.
#[test]
fn eldrazi_monument_eats_a_creature_each_upkeep() {
    let upkeep = |s: &GameState| {
        let turn = s.turn.number;
        settle(&advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
        }))
    };
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_MONUMENT, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    // One creature: it's sacrificed (indestructible doesn't help), the
    // Monument stays.
    let t = upkeep(&s);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P0, &ELDRAZI_MONUMENT).is_some());
    // Next upkeep with no creature: the Monument goes.
    let t = upkeep(&t);
    assert!(t.find_on_battlefield(P0, &ELDRAZI_MONUMENT).is_none());
    // Two creatures: you choose, and the Monument stays.
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_MONUMENT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let t = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let t = resolve_top(&t);
    let lions = bf(&t, P0, &SAVANNAH_LIONS);
    let t = settle(&choose(&t, P0, vec![lions]));
    assert!(t.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &ELDRAZI_MONUMENT).is_some());
}

/// Eternity Vessel: enters with charge counters equal to your life total;
/// landfall: you may set your life total to its counters.
#[test]
fn eternity_vessel_stores_your_life_total() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .hand(P0, &[ETERNITY_VESSEL, LIGHTNING_BOLT, FOREST])
        .life(P0, 13)
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &ETERNITY_VESSEL,
        vec![],
        Payment::from_pool(),
    ));
    let v = bf(&t, P0, &ETERNITY_VESSEL);
    assert_eq!(t.object(v).unwrap().counter(&charge), 13);
    // Burn yourself down, then play a land and restore the 13.
    let t = settle(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).life, 10);
    let u = settle(&play_land(&t, P0, &FOREST));
    let u = settle(&option(&u, P0, 1));
    assert_eq!(u.player(P0).life, 13);
    // Declined: unchanged.
    let u = settle(&play_land(&t, P0, &FOREST));
    let u = settle(&option(&u, P0, 0));
    assert_eq!(u.player(P0).life, 10);
}

/// Explorer's Scope: whenever the equipped creature attacks, a land on top
/// of your library may be put onto the battlefield tapped (a nonland stays).
#[test]
fn explorers_scope_ramps_on_attack() {
    let run = |top: OracleId, accept: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[EXPLORERS_SCOPE, GRIZZLY_BEARS])
            .library(P0, &[top, FOREST, ISLAND])
            .mana(P0, ManaType::Colorless, 1)
            .unknown_library(P1, 10)
            .build();
        let scope = bf(&s, P0, &EXPLORERS_SCOPE);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let t = equip_to(&s, scope, bears);
        let t = attack(&to_declare_attackers(&t), P0, &[bears], P1);
        let t = resolve_top(&t);
        // Whatever card it is, they looked at it (701.20e).
        assert!(t.knows(t.player(P0).library[0], P0));
        let t = if t.pending.is_some() {
            settle(&option(&t, P0, usize::from(accept)))
        } else {
            t
        };
        (
            t.permanents().filter(|o| o.card.name == "Mountain").count(),
            t.player(P0).library.len(),
        )
    };
    let (lands, library) = run(MOUNTAIN, true);
    assert_eq!((lands, library), (1, 2));
    // Declined: it stays on top.
    assert_eq!(run(MOUNTAIN, false), (0, 3));
    // A nonland card isn't put onto the battlefield.
    assert_eq!(run(HILL_GIANT, true), (0, 3));
}

/// Grappling Hook: the equipped creature has double strike and, when it
/// attacks, you may make a target creature block it if able.
#[test]
fn grappling_hook_forces_a_block() {
    let run = |accept: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[GRAPPLING_HOOK, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 4)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let hook = bf(&s, P0, &GRAPPLING_HOOK);
        let giant = bf(&s, P0, &HILL_GIANT);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let t = equip_to(&s, hook, giant);
        assert!(t.has_keyword(giant, Keyword::DoubleStrike));
        let t = attack(&to_declare_attackers(&t), P0, &[giant], P1);
        let t = choose_targets(&t, P0, vec![Target::Object(bears)]);
        let t = settle(&t);
        let t = settle(&option(&t, P0, usize::from(accept)));
        let t = advance_until(&t, |s| s.turn.step == Step::DeclareBlockers);
        (
            try_declare_blocks(&t, P1, &[]).is_ok(),
            try_declare_blocks(&t, P1, &[(bears, giant)]).is_ok(),
        )
    };
    // Forced: not blocking is refused, blocking is allowed.
    assert_eq!(run(true), (false, true));
    // Declined: no requirement.
    assert_eq!(run(false), (true, true));
}

// ----- Artifacts: Hedron Scrabbler to Trusty Machete ----------------------------

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Hedron Scrabbler: landfall, +1/+1 until end of turn.
#[test]
fn hedron_scrabbler_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_SCRABBLER])
        .hand(P0, &[FOREST])
        .build();
    let id = on_battlefield(&s, P0, &HEDRON_SCRABBLER);
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Khalni Gem: returns two lands you control (all of them, if fewer) when it
/// enters; {T}: two mana of any one color.
#[test]
fn khalni_gem_bounces_lands_and_makes_two_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, ISLAND, MOUNTAIN])
        .hand(P0, &[KHALNI_GEM])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let forest = on_battlefield(&s, P0, &FOREST);
    let island = on_battlefield(&s, P0, &ISLAND);
    let s = resolve_top(&cast(&s, P0, &KHALNI_GEM, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![forest, island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());

    // With one land, that one returns.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[KHALNI_GEM])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &KHALNI_GEM, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let id = on_battlefield(&s, P0, &FOREST);
        choose(&s, P0, vec![id])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &KHALNI_GEM).is_some());

    // Two mana of one color.
    let s = Scenario::new().battlefield(P0, &[KHALNI_GEM]).build();
    let gem = on_battlefield(&s, P0, &KHALNI_GEM);
    let i = s
        .abilities_of(gem)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let t = activate_for_mana(&s, P0, gem, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Stonework Puma: a 2/2 artifact creature Cat Ally.
#[test]
fn stonework_puma_is_an_artifact_ally() {
    let s = Scenario::new().battlefield(P0, &[STONEWORK_PUMA]).build();
    let id = on_battlefield(&s, P0, &STONEWORK_PUMA);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let c = s.characteristics(id).unwrap();
    assert!(c.subtypes.iter().any(|t| t == "Ally"));
    assert!(c.types.contains(&CardType::Artifact));
}

/// Trusty Machete: equip {2} in play gives +2/+1 and can move to another creature.
#[test]
fn trusty_machete_equips_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUSTY_MACHETE, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let machete = on_battlefield(&s, P0, &TRUSTY_MACHETE);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, machete, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            machete,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            machete,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(4)));
}
