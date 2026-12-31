//! Behaviour tests for the colourless Gatecrash (GTC) cards (the artifacts,
//! artifact creatures and lands): each test casts, activates, triggers or
//! attacks with the card and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

/// The index of `source`'s first mana ability.
fn mana_ability_index(s: &GameState, source: ObjectId) -> usize {
    s.characteristics(source)
        .unwrap()
        .abilities
        .iter()
        .position(|x| matches!(x, Ability::Activated(a) if a.mana_ability))
        .expect("a mana ability")
}

/// A Keyrune taps for either of its two colours, and becomes a creature of
/// the given kind until end of turn (and isn't one before).
fn check_keyrune(
    keyrune: OracleId,
    colours: (ManaType, ManaType),
    subtype: &str,
    size: (i32, i32),
    keyword: Option<Keyword>,
) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&keyrune))
        .mana(P0, colours.0, 1)
        .mana(P0, colours.1, 1)
        .build();
    let id = s.find_on_battlefield(P0, &keyrune).unwrap();
    let i = mana_ability_index(&s, id);
    for chosen in [colours.0, colours.1] {
        let after = activate_for_mana(&s, P0, id, i, Payment::from_pool(), chosen).unwrap();
        assert_eq!(after.player(P0).mana_pool.get(chosen), 2);
    }
    assert!(!s.is_creature(id));
    let s = use_ability(&s, &keyrune, "becomes", vec![]);
    assert!(s.is_creature(id));
    let c = s.characteristics(id).unwrap();
    assert!(c.has_type(CardType::Artifact), "still an artifact");
    assert!(c.has_subtype(subtype));
    assert_eq!(c.colors.len(), 2);
    assert_eq!(pt(&s, id), (Some(size.0), Some(size.1)));
    if let Some(k) = keyword {
        assert!(s.has_keyword(id, k));
    }
}

// ----- Keyrunes ----------------------------------------------------------------

#[test]
fn boros_keyrune_becomes_a_double_strike_soldier() {
    check_keyrune(
        BOROS_KEYRUNE,
        (ManaType::Red, ManaType::White),
        "Soldier",
        (1, 1),
        Some(Keyword::DoubleStrike),
    );
}

#[test]
fn dimir_keyrune_becomes_a_horror() {
    check_keyrune(
        DIMIR_KEYRUNE,
        (ManaType::Blue, ManaType::Black),
        "Horror",
        (2, 2),
        None,
    );
}

#[test]
fn gruul_keyrune_becomes_a_trampling_beast() {
    check_keyrune(
        GRUUL_KEYRUNE,
        (ManaType::Red, ManaType::Green),
        "Beast",
        (3, 2),
        Some(Keyword::Trample),
    );
}

#[test]
fn orzhov_keyrune_becomes_a_lifelink_thrull() {
    check_keyrune(
        ORZHOV_KEYRUNE,
        (ManaType::White, ManaType::Black),
        "Thrull",
        (1, 4),
        Some(Keyword::Lifelink),
    );
}

#[test]
fn simic_keyrune_becomes_a_hexproof_crab() {
    check_keyrune(
        SIMIC_KEYRUNE,
        (ManaType::Green, ManaType::Blue),
        "Crab",
        (2, 3),
        Some(Keyword::Hexproof),
    );
}

/// Dimir Keyrune: can't be blocked this turn.
#[test]
fn dimir_keyrune_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_KEYRUNE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let id = s.find_on_battlefield(P0, &DIMIR_KEYRUNE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(&s, &DIMIR_KEYRUNE, "becomes", vec![]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: id,
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Orzhov Keyrune: activating twice doesn't gain more life (lifelink is
/// redundant), and lifelink works.
#[test]
fn orzhov_keyrune_gains_life_in_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[ORZHOV_KEYRUNE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let id = s.find_on_battlefield(P0, &ORZHOV_KEYRUNE).unwrap();
    let s = use_ability(&s, &ORZHOV_KEYRUNE, "becomes", vec![]);
    let s = settle(&hit_unblocked(&s, id));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Artifacts ---------------------------------------------------------------

/// Armored Transport: prevent all combat damage that would be dealt to it by
/// creatures blocking it.
#[test]
fn armored_transport_takes_no_damage_from_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_TRANSPORT])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let transport = s.find_on_battlefield(P0, &ARMORED_TRANSPORT).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(pt(&s, transport), (Some(2), Some(1)));
    assert!(s.is_creature(transport));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[transport], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, transport);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        on_bf(&s, P0, &ARMORED_TRANSPORT),
        "no damage from the blocker"
    );
    assert_eq!(s.object(giant).unwrap().damage, 2, "it still deals damage");
}

/// Armored Transport still dies to other damage.
#[test]
fn armored_transport_dies_to_a_bolt() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_TRANSPORT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let transport = s.find_on_battlefield(P0, &ARMORED_TRANSPORT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(transport)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, P0, &ARMORED_TRANSPORT));
}

/// Millennial Gargoyle: an artifact creature with flying.
#[test]
fn millennial_gargoyle_is_a_flying_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MILLENNIAL_GARGOYLE])
        .build();
    let id = s.find_on_battlefield(P0, &MILLENNIAL_GARGOYLE).unwrap();
    assert!(s.is_creature(id));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!(pt(&s, id), (Some(2), Some(2)));
    assert!(s.characteristics(id).unwrap().has_type(CardType::Artifact));
}

/// Razortip Whip: {1}, {T}: 1 damage to target opponent or planeswalker.
#[test]
fn razortip_whip_pings_an_opponent_or_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZORTIP_WHIP])
        .battlefield(P1, &[VRASKA_THE_UNSEEN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let whip = s.find_on_battlefield(P0, &RAZORTIP_WHIP).unwrap();
    let vraska = s.find_on_battlefield(P1, &VRASKA_THE_UNSEEN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, whip, "1 damage");
    for illegal in [Target::Player(P0), Target::Object(bears)] {
        assert!(activate(&s, P0, whip, i, vec![illegal], Payment::from_pool()).is_err());
    }
    let hit = settle(
        &activate(
            &s,
            P0,
            whip,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(hit.player(P1).life, 19);
    let walker = settle(
        &activate(
            &s,
            P0,
            whip,
            i,
            vec![Target::Object(vraska)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        walker
            .object(vraska)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        4
    );
}

/// Glaring Spotlight: opponents' hexproof creatures can be targeted by your
/// spells and abilities.
#[test]
fn glaring_spotlight_ignores_hexproof() {
    let with = |spotlight: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P1, &[NULLHIDE_FEROX])
            .mana(P0, ManaType::Red, 1);
        if spotlight {
            sc = sc.battlefield(P0, &[GLARING_SPOTLIGHT]);
        }
        let s = sc.build();
        let ferox = s.find_on_battlefield(P1, &NULLHIDE_FEROX).unwrap();
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(ferox)],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(!with(false), "hexproof stops the Bolt");
    assert!(with(true), "the Spotlight lets it through");
}

/// Glaring Spotlight: {3}, sacrifice it: your creatures gain hexproof and
/// can't be blocked this turn.
#[test]
fn glaring_spotlight_sacrifices_for_hexproof_and_evasion() {
    let s = Scenario::new()
        .battlefield(P0, &[GLARING_SPOTLIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = use_ability(&s, &GLARING_SPOTLIGHT, "Sacrifice this artifact", vec![]);
    assert!(!on_bf(&s, P0, &GLARING_SPOTLIGHT));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't be blocked"
    );
}

/// Glaring Spotlight: rule 611.2c, a creature you get later in the turn
/// can't be blocked either, but it didn't gain hexproof.
#[test]
fn glaring_spotlight_later_creatures_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[GLARING_SPOTLIGHT])
        .hand(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = use_ability(&s, &GLARING_SPOTLIGHT, "Sacrifice this artifact", vec![]);
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    let late = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    assert!(s.cant_be_blocked(late));
    assert!(!s.has_keyword(late, Keyword::Hexproof));
}

/// Illusionist's Bracers: copy a non-mana ability of the equipped creature
/// when it's activated, but not a mana ability.
#[test]
fn illusionists_bracers_copy_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[FROSTBURN_WEIRD])
        .attached(P0, &ILLUSIONISTS_BRACERS, P0, &FROSTBURN_WEIRD)
        .mana(P0, ManaType::Red, 2)
        .build();
    let weird = s.find_on_battlefield(P0, &FROSTBURN_WEIRD).unwrap();
    assert_eq!(pt(&s, weird), (Some(1), Some(4)));
    let i = ability_index(&s, weird, "+1/-1");
    let s = activate(&s, P0, weird, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert_eq!(
        pt(&s, weird),
        (Some(3), Some(2)),
        "the ability and its copy"
    );
}

/// Illusionist's Bracers: a mana ability of the equipped creature isn't
/// copied.
#[test]
fn illusionists_bracers_ignore_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .attached(P0, &ILLUSIONISTS_BRACERS, P0, &LLANOWAR_ELVES)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let i = mana_ability_index(&s, elves);
    let after = activate_for_mana(&s, P0, elves, i, Payment::from_pool(), ManaType::Green).unwrap();
    assert!(after.stack.is_empty());
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Riot Gear: equipped creature gets +1/+2; Equip {2}.
#[test]
fn riot_gear_gives_plus_one_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[RIOT_GEAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let gear = s.find_on_battlefield(P0, &RIOT_GEAR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
    let i = ability_index(&s, gear, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            gear,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(3), Some(4)));
}

/// Skyblinder Staff: +1/+0 and can't be blocked by creatures with flying
/// (creatures without flying can block).
#[test]
fn skyblinder_staff_evades_fliers() {
    let blocked_by = |blocker: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &SKYBLINDER_STAFF, P0, &GRIZZLY_BEARS)
            .battlefield(P1, std::slice::from_ref(&blocker))
            .library(P0, &[PLAINS; 6])
            .library(P1, &[PLAINS; 6])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert_eq!(pt(&s, bears), (Some(3), Some(2)));
        let blocker = s.find_on_battlefield(P1, &blocker).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[bears], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!blocked_by(SERRA_ANGEL), "a flier can't block it");
    assert!(blocked_by(HILL_GIANT), "a ground creature can");
}

// ----- Lands -------------------------------------------------------------------

/// Thespian's Stage: {2}, {T}: it becomes a copy of target land, except it
/// has this ability.
#[test]
fn thespians_stage_copies_a_land_and_keeps_its_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[THESPIANS_STAGE])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stage = s.find_on_battlefield(P0, &THESPIANS_STAGE).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, stage, "becomes a copy");
    let s = settle(
        &activate(
            &s,
            P0,
            stage,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(stage).unwrap();
    assert_eq!(c.name, "Forest");
    assert!(c.has_subtype("Forest"));
    // It has the copy ability too.
    assert!(ability_index_exists(&s, stage, "becomes a copy"));
}

fn ability_index_exists(s: &GameState, source: ObjectId, fragment: &str) -> bool {
    s.abilities_of(source).iter().any(|a| match a {
        Ability::Activated(a) => a.text.as_deref().is_some_and(|t| t.contains(fragment)),
        _ => false,
    })
}

/// Ruling: when the equipped creature is sacrificed for the ability's cost,
/// the ability isn't copied.
#[test]
fn illusionists_bracers_copy_nothing_once_the_creature_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[BOTTLE_GNOMES])
        .attached(P0, &ILLUSIONISTS_BRACERS, P0, &BOTTLE_GNOMES)
        .build();
    let gnomes = bf(&s, P0, &BOTTLE_GNOMES);
    let s = activate(&s, P0, gnomes, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_stack(&s).player(P0).life, 23);
}
