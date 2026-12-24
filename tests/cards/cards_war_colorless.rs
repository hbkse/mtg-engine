//! War of the Spark (WAR): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Ugin's Conjurant ------------------------------------------------------------------

/// Ugin's Conjurant: enters with X counters; damage is prevented and removes that many counters.
#[test]
fn ugins_conjurant_prevents_damage_by_removing_counters() {
    let s = Scenario::new()
        .hand(P0, &[UGINS_CONJURANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &UGINS_CONJURANT,
        vec![],
        4,
        Payment::from_pool(),
    ));
    let conjurant = s.find_on_battlefield(P0, &UGINS_CONJURANT).unwrap();
    assert_eq!(counters(&s, conjurant), 4);
    assert_eq!(
        (s.power(conjurant), s.toughness(conjurant)),
        (Some(4), Some(4))
    );
    // 3 damage is prevented and removes 3 counters.
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(conjurant)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, conjurant), 1);
    assert_eq!(s.object(conjurant).unwrap().damage, 0);
}

/// Ugin's Conjurant with no counters left takes damage as usual (here it is a 0/0 that dies).
#[test]
fn ugins_conjurant_with_x_zero_dies() {
    let s = Scenario::new().hand(P0, &[UGINS_CONJURANT]).build();
    let s = settle(&cast_x(
        &s,
        P0,
        &UGINS_CONJURANT,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &UGINS_CONJURANT).is_none());
}

// ----- God-Pharaoh's Statue --------------------------------------------------------------

/// God-Pharaoh's Statue: opponents' spells cost {2} more; each end step of yours they lose 1.
#[test]
fn god_pharaohs_statue_taxes_opponents_and_drains_them() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GOD_PHARAOHS_STATUE])
        .mana(P1, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GOD_PHARAOHS_STATUE])
        .mana(P1, ManaType::Red, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );

    let s = Scenario::new()
        .battlefield(P0, &[GOD_PHARAOHS_STATUE])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Iron Bully ------------------------------------------------------------------------

/// Iron Bully: a menace 1/1 Golem that puts a +1/+1 counter on target creature when it enters.
#[test]
fn iron_bully_counters_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[IRON_BULLY])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &IRON_BULLY, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = settle(&s);
    assert_eq!(counters(&s, bear), 1);
    let bully = s.find_on_battlefield(P0, &IRON_BULLY).unwrap();
    assert!(s.has_keyword(bully, Keyword::Menace));
    assert!(
        s.characteristics(bully)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
}

// ----- Mana Geode ------------------------------------------------------------------------

/// Mana Geode: scry 1 when it enters; taps for one mana of any color.
#[test]
fn mana_geode_scries_and_taps_for_any_color() {
    let s = Scenario::new()
        .hand(P0, &[MANA_GEODE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MANA_GEODE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = keep_all(&s);
    let geode = s.find_on_battlefield(P0, &MANA_GEODE).unwrap();
    let t = (0..8)
        .find_map(|i| activate_for_mana(&s, P0, geode, i, Payment::default(), ManaType::Black).ok())
        .unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Black), 1);
}

// ----- Saheeli's Silverwing --------------------------------------------------------------

/// Saheeli's Silverwing: a 2/3 flying artifact Drake.
#[test]
fn saheelis_silverwing_is_a_flying_artifact_creature() {
    let s = Scenario::new()
        .hand(P0, &[SAHEELIS_SILVERWING])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAHEELIS_SILVERWING,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    let wing = s.find_on_battlefield(P0, &SAHEELIS_SILVERWING).unwrap();
    assert!(s.has_keyword(wing, Keyword::Flying));
    assert_eq!((s.power(wing), s.toughness(wing)), (Some(2), Some(3)));
    assert!(
        s.characteristics(wing)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert_eq!(s.player(P1).library.len(), 2);
}

// ----- Firemind Vessel, Guild Globe ---------------------------------------------------------

/// Firemind Vessel: enters tapped; "{T}: Add two mana of different colors".
#[test]
fn firemind_vessel_enters_tapped_and_adds_two_colors() {
    let s = Scenario::new()
        .hand(P0, &[FIREMIND_VESSEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIREMIND_VESSEL,
        vec![],
        Payment::from_pool(),
    ));
    let vessel = s.find_on_battlefield(P0, &FIREMIND_VESSEL).unwrap();
    assert!(s.object(vessel).unwrap().tapped);
    let s = Scenario::new().battlefield(P0, &[FIREMIND_VESSEL]).build();
    let vessel = s.find_on_battlefield(P0, &FIREMIND_VESSEL).unwrap();
    let s = activate(&s, P0, vessel, 1, vec![], Payment::default()).unwrap();
    let s = option(&option(&s, P0, 0), P0, 0);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Guild Globe: draws as it enters; "{2}, {T}, Sacrifice this artifact: Add
/// two mana of different colors".
#[test]
fn guild_globe_draws_then_is_sacrificed_for_two_colors() {
    let s = Scenario::new()
        .hand(P0, &[GUILD_GLOBE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast(&s, P0, &GUILD_GLOBE, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let globe = s.find_on_battlefield(P0, &GUILD_GLOBE).unwrap();
    let s = activate(&s, P0, globe, 1, vec![], Payment::from_pool()).unwrap();
    let s = option(&option(&s, P0, 0), P0, 0);
    assert!(s.find_in_graveyard(P0, &GUILD_GLOBE).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Ugin, the Ineffable with a Spirit made by his +1.
fn ugin_and_spirit() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_THE_INEFFABLE])
        .hand(P1, &[])
        .hand(
            P0,
            &[
                UNSUMMON,
                HERALD_OF_KOZILEK,
                MIND_STONE,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
            ],
        )
        .library(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let ugin = s.find_on_battlefield(P0, &UGIN_THE_INEFFABLE).unwrap();
    let i = ability_index(&s, ugin, "Exile the top card");
    let s = settle(&activate(&s, P0, ugin, i, vec![], Payment::default()).unwrap());
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    (s, ugin, spirit)
}

/// Ugin, the Ineffable +1: the exiled card is face down, known only to its
/// exiler, and goes to their hand when the token leaves, whatever way.
#[test]
fn ugin_the_ineffable_returns_the_card_when_the_spirit_leaves() {
    let (s, _, spirit) = ugin_and_spirit();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(2), Some(2)));
    let hidden = exiled(&s, &SHOCK);
    assert!(s.object(hidden).unwrap().face_down);
    assert!(s.visible_to(hidden, P0) && !s.visible_to(hidden, P1));
    // Bounced.
    let s = settle(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(spirit)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Ugin, the Ineffable: the card comes back even after Ugin is gone.
#[test]
fn ugin_the_ineffable_returns_the_card_after_he_left() {
    let (s, ugin, spirit) = ugin_and_spirit();
    let bolt = |s: &GameState, at: ObjectId| {
        settle(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(at)],
            Payment::from_pool(),
        ))
    };
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = bolt(&bolt(&s, ugin), ugin);
    assert!(s.find_on_battlefield(P0, &UGIN_THE_INEFFABLE).is_none());
    assert!(s.find_in_hand(P0, &SHOCK).is_none());
    let s = bolt(&s, spirit);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Ugin, the Ineffable: colorless spells cost {2} less; −3 destroys a
/// permanent with a color, never a colorless one.
#[test]
fn ugin_the_ineffable_discounts_and_destroys_colored() {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_THE_INEFFABLE])
        .battlefield(P1, &[GRIZZLY_BEARS, MIND_STONE, FOREST])
        .hand(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .build();
    let s = settle(&cast(&s, P0, &MIND_STONE, vec![], Payment::default()));
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::default()).is_err());
    let ugin = s.find_on_battlefield(P0, &UGIN_THE_INEFFABLE).unwrap();
    let i = ability_index(&s, ugin, "Destroy target");
    let destroy = |card: &OracleId| {
        let target = Target::Object(s.find_on_battlefield(P1, card).unwrap());
        activate(&s, P0, ugin, i, vec![target], Payment::default())
    };
    assert!(destroy(&MIND_STONE).is_err());
    assert!(destroy(&FOREST).is_err());
    let s = settle(&destroy(&GRIZZLY_BEARS).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}
