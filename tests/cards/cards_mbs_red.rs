//! Behaviour tests for the red Mirrodin Besieged (MBS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Blisterstick Shaman: "When this creature enters, it deals 1 damage to any
/// target."
#[test]
fn blisterstick_shaman_pings_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[BLISTERSTICK_SHAMAN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &BLISTERSTICK_SHAMAN,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = resolve_top(&c);
    assert_eq!(c.player(P1).life, 19);
}

/// Burn the Impure: "deals 3 damage to target creature. If that creature has
/// infect, Burn the Impure deals 3 damage to that creature's controller."
/// Looks back if the creature died.
#[test]
fn burn_the_impure_hurts_the_controller_of_an_infect_creature() {
    let s = Scenario::new()
        .hand(P0, &[BURN_THE_IMPURE, BURN_THE_IMPURE])
        .battlefield(P1, &[CONTAGIOUS_NIM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let nim = s.find_on_battlefield(P1, &CONTAGIOUS_NIM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &BURN_THE_IMPURE,
        vec![Target::Object(nim)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &CONTAGIOUS_NIM).is_none());
    assert_eq!(c.player(P1).life, 17);
    let c = resolve_top(&cast(
        &c,
        P0,
        &BURN_THE_IMPURE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).life, 17, "no infect: no damage to the player");
}

/// Concussive Bolt: "deals 4 damage to target player or planeswalker.
/// Metalcraft - If you control three or more artifacts, creatures controlled
/// by that player can't block this turn."
#[test]
fn concussive_bolt_stops_blocking_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .hand(P0, &[CONCUSSIVE_BOLT])
            .battlefield(P0, &mine)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let go = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &CONCUSSIVE_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    let with = go(&build(3));
    let bears = with.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(with.player(P1).life, 16);
    assert!(with.cant_block(bears));
    let without = go(&build(2));
    let bears = without.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(without.player(P1).life, 16);
    assert!(!without.cant_block(bears));
}

/// Crush: "Destroy target noncreature artifact."
#[test]
fn crush_destroys_noncreature_artifacts_only() {
    let s = Scenario::new()
        .hand(P0, &[CRUSH])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CRUSH,
            vec![Target::Object(thopter)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &CRUSH,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Galvanoth: "At the beginning of your upkeep, you may look at the top card
/// of your library. You may cast it without paying its mana cost if it's an
/// instant or sorcery spell." A creature on top stays there.
#[test]
fn galvanoth_casts_an_instant_from_the_top_of_the_library() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GALVANOTH])
        .library(P0, &[LIGHTNING_BOLT, ISLAND, FOREST, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => {
            // Rule 701.20e: the top card is shown to its controller only
            // while the offer is pending.
            assert!(s.visible_to(card, P0), "P0 looked at it");
            assert!(!s.visible_to(card, P1), "P1 may not see it");
            cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap()
        }
        other => panic!("expected a cast offer, got {other:?}"),
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn galvanoth_leaves_a_nonspell_on_top() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GALVANOTH])
        .library(P0, &[GRIZZLY_BEARS, ISLAND, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none(), "nothing to cast");
    assert_eq!(s.player(P0).library.len(), 3, "still on top");
}

/// Gnathosaur: "Sacrifice an artifact: This creature gains trample until end
/// of turn."
#[test]
fn gnathosaur_gains_trample_by_sacrificing_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GNATHOSAUR, SOL_RING])
        .build();
    let g = s.find_on_battlefield(P0, &GNATHOSAUR).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, g, "gains trample");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(ring)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(c.has_keyword(g, Keyword::Trample));
}

/// Goblin Wardriver and Kuldotha Ringleader: battle cry; the Ringleader also
/// "attacks each combat if able".
#[test]
fn battle_cry_goblins_pump_attackers_and_the_ringleader_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_WARDRIVER, KULDOTHA_RINGLEADER, GRIZZLY_BEARS])
        .build();
    let wardriver = s.find_on_battlefield(P0, &GOBLIN_WARDRIVER).unwrap();
    let ringleader = s.find_on_battlefield(P0, &KULDOTHA_RINGLEADER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let a = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&a, P0, &[wardriver], P1).is_err(),
        "must attack"
    );
    let c = settle(&attack(&a, P0, &[wardriver, ringleader, bears], P1));
    assert_eq!(c.power(bears), Some(4), "two battle cries");
    assert_eq!(c.power(wardriver), Some(3), "the Ringleader's");
}

/// Hellkite Igniter: "Flying, haste. {1}{R}: This creature gets +X/+0 until
/// end of turn, where X is the number of artifacts you control."
#[test]
fn hellkite_igniter_pumps_by_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLKITE_IGNITER, SOL_RING, SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield(P0, &HELLKITE_IGNITER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Haste));
    let i = ability_index(&s, id, "gets +X/+0");
    let c = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.power(id), Some(7));
}

/// Hero of Oxid Ridge: "Haste. Battle cry. Whenever this creature attacks,
/// creatures with power 1 or less can't block this turn." Ruling: judged when
/// blockers are declared, including creatures that arrive later.
#[test]
fn hero_of_oxid_ridge_stops_small_creatures_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_OXID_RIDGE])
        .battlefield(P1, &[MEMNITE, GRIZZLY_BEARS])
        .build();
    let hero = s.find_on_battlefield(P0, &HERO_OF_OXID_RIDGE).unwrap();
    let memnite = s.find_on_battlefield(P1, &MEMNITE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(hero, Keyword::Haste));
    let a = to_declare_attackers(&s);
    let a = settle(&attack(&a, P0, &[hero], P1));
    let a = to_declare_blockers(&a);
    assert!(try_declare_blocks(&a, P1, &[(memnite, hero)]).is_err());
    assert!(try_declare_blocks(&a, P1, &[(bears, hero)]).is_ok());
}

/// Into the Core: "Exile two target artifacts." Two different ones required.
#[test]
fn into_the_core_exiles_two_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[INTO_THE_CORE])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INTO_THE_CORE,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_CORE,
        vec![Target::Object(ring), Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(c.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert_eq!(c.exile.len(), 2);
}

/// Koth's Courier: forestwalk.
#[test]
fn koths_courier_cant_be_blocked_by_a_forest_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTHS_COURIER])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .build();
    let courier = s.find_on_battlefield(P0, &KOTHS_COURIER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let a = to_declare_attackers(&s);
    let a = attack(&a, P0, &[courier], P1);
    let a = to_declare_blockers(&a);
    assert!(try_declare_blocks(&a, P1, &[(bears, courier)]).is_err());
    let plain = Scenario::new()
        .battlefield(P0, &[KOTHS_COURIER])
        .battlefield(P1, &[ISLAND, GRIZZLY_BEARS])
        .build();
    let courier = plain.find_on_battlefield(P0, &KOTHS_COURIER).unwrap();
    let bears = plain.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let a = to_declare_attackers(&plain);
    let a = attack(&a, P0, &[courier], P1);
    let a = to_declare_blockers(&a);
    assert!(try_declare_blocks(&a, P1, &[(bears, courier)]).is_ok());
}

/// Kuldotha Flamefiend: "When this creature enters, you may sacrifice an
/// artifact. If you do, this creature deals 4 damage divided as you choose
/// among any number of targets."
#[test]
fn kuldotha_flamefiend_divides_four_damage_for_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[KULDOTHA_FLAMEFIEND])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &KULDOTHA_FLAMEFIEND,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(
        &c,
        P0,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Player(P1),
            Target::Player(P1),
        ],
    );
    let c = resolve_top(&c);
    let paid = choose(&c, P0, vec![ring]);
    assert!(
        paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2 damage"
    );
    assert_eq!(paid.player(P1).life, 18);
    assert!(paid.find_on_battlefield(P0, &SOL_RING).is_none());
    let declined = choose(&c, P0, vec![]);
    assert_eq!(declined.player(P1).life, 20);
    assert!(declined.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Metallic Mastery: "Gain control of target artifact until end of turn.
/// Untap that artifact. It gains haste until end of turn."
#[test]
fn metallic_mastery_borrows_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[METALLIC_MASTERY])
        .battlefield_tapped(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &METALLIC_MASTERY,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(c.object(ring).unwrap().controller, P0);
    assert!(!c.object(ring).unwrap().tapped);
    assert!(c.has_keyword(ring, Keyword::Haste));
}

/// Ogre Resister: a vanilla 4/3.
#[test]
fn ogre_resister_is_a_vanilla_four_three() {
    let s = Scenario::new().battlefield(P0, &[OGRE_RESISTER]).build();
    let id = s.find_on_battlefield(P0, &OGRE_RESISTER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(3)));
}

/// Rally the Forces: "Attacking creatures get +1/+0 and gain first strike
/// until end of turn."
#[test]
fn rally_the_forces_pumps_attackers_only() {
    let s = Scenario::new()
        .hand(P0, &[RALLY_THE_FORCES])
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let a = to_declare_attackers(&s);
    let a = attack(&a, P0, &[bears], P1);
    let c = resolve_top(&cast(
        &a,
        P0,
        &RALLY_THE_FORCES,
        vec![],
        Payment::tap(&lands),
    ));
    assert_eq!(c.power(bears), Some(3));
    assert!(c.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(c.power(giant), Some(3), "not attacking");
    assert!(!c.has_keyword(giant, Keyword::FirstStrike));
}

/// Red Sun's Zenith: "deals X damage to any target. If a creature dealt damage
/// this way would die this turn, exile it instead. Shuffle Red Sun's Zenith
/// into its owner's library."
#[test]
fn red_suns_zenith_exiles_the_creature_it_kills() {
    let s = Scenario::new()
        .hand(P0, &[RED_SUNS_ZENITH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast_x(
        &s,
        P0,
        &RED_SUNS_ZENITH,
        vec![Target::Object(bears)],
        2,
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(c.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none(), "exiled");
    assert_eq!(c.player(P0).library.len(), 2, "shuffled in");
}

/// Spiraling Duelist: "Metalcraft - This creature has double strike as long as
/// you control three or more artifacts."
#[test]
fn spiraling_duelist_has_double_strike_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![SPIRALING_DUELIST];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new().battlefield(P0, &mine).build()
    };
    let s = build(3);
    let id = s.find_on_battlefield(P0, &SPIRALING_DUELIST).unwrap();
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
    let s = build(2);
    let id = s.find_on_battlefield(P0, &SPIRALING_DUELIST).unwrap();
    assert!(!s.has_keyword(id, Keyword::DoubleStrike));
}
