//! Eventide (EVE) colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Altar Golem: trample; its power and toughness are the number of creatures
/// on the battlefield; it doesn't untap during your untap step; "Tap five
/// untapped creatures you control: Untap this creature."
#[test]
fn altar_golem_counts_every_creature_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAR_GOLEM, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .build();
    let g = s.find_on_battlefield(P0, &ALTAR_GOLEM).unwrap();
    assert!(s.has_keyword(g, Keyword::Trample));
    assert_eq!(pt(&s, g), (Some(4), Some(4)));
}

#[test]
fn altar_golem_does_not_untap_during_your_untap_step() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[ALTAR_GOLEM])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let g = s.find_on_battlefield(P0, &ALTAR_GOLEM).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(g).unwrap().tapped);
}

#[test]
fn altar_golem_untaps_by_tapping_five_creatures() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[ALTAR_GOLEM])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let g = s.find_on_battlefield(P0, &ALTAR_GOLEM).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, g, "Untap this creature");
    assert!(
        activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(bears[..4].to_vec())],
                ..Payment::default()
            }
        )
        .is_err(),
        "four isn't five"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(bears.clone())],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(!s.object(g).unwrap().tapped);
    assert!(bears.iter().all(|b| s.object(*b).unwrap().tapped));
}

/// The Skulkins: each gives a creature of one colour an ability or bonus, and
/// can't target any other colour.
#[test]
fn antler_skulkin_gives_a_white_creature_persist() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[ANTLER_SKULKIN, KITHKIN_ZEPHYRNAUT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let a = s.find_on_battlefield(P0, &ANTLER_SKULKIN).unwrap();
    let ev = s.find_on_battlefield(P0, &KITHKIN_ZEPHYRNAUT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, a, "gains persist");
    assert!(
        activate(
            &s,
            P0,
            a,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(&s, P0, a, i, vec![Target::Object(ev)], Payment::from_pool()).unwrap(),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(ev)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = settle_stack(&s);
    let back = s.find_on_battlefield(P0, &KITHKIN_ZEPHYRNAUT).unwrap();
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
}

#[test]
fn fang_skulkin_gives_a_black_creature_wither() {
    let s = Scenario::new()
        .battlefield(P0, &[FANG_SKULKIN, WALKING_CORPSE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let f = s.find_on_battlefield(P0, &FANG_SKULKIN).unwrap();
    let corpse = s.find_on_battlefield(P0, &WALKING_CORPSE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, f, "gains wither");
    assert!(
        activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(corpse)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(corpse, Keyword::Wither));
}

#[test]
fn hoof_skulkin_pumps_a_green_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HOOF_SKULKIN, GRIZZLY_BEARS, WALKING_CORPSE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let h = s.find_on_battlefield(P0, &HOOF_SKULKIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let corpse = s.find_on_battlefield(P0, &WALKING_CORPSE).unwrap();
    let i = ability_index(&s, h, "gets +1/+1");
    assert!(
        activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(corpse)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
}

#[test]
fn jawbone_skulkin_gives_a_red_creature_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[JAWBONE_SKULKIN, HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let j = s.find_on_battlefield(P0, &JAWBONE_SKULKIN).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, j, "gains haste");
    assert!(
        activate(
            &s,
            P0,
            j,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            j,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(giant, Keyword::Haste));
}

#[test]
fn shell_skulkin_gives_a_blue_creature_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[SHELL_SKULKIN, AIR_ELEMENTAL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sh = s.find_on_battlefield(P0, &SHELL_SKULKIN).unwrap();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sh, "gains shroud");
    assert!(
        activate(
            &s,
            P0,
            sh,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sh,
            i,
            vec![Target::Object(air)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(air, Keyword::Shroud));
}

/// Leering Emblem: "Whenever you cast a spell, equipped creature gets +2/+2
/// until end of turn. Equip {2}"
#[test]
fn leering_emblem_pumps_the_equipped_creature_when_you_cast_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[LEERING_EMBLEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let e = s.find_on_battlefield(P0, &LEERING_EMBLEM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Cast with the Emblem unattached: nothing to pump.
    let i = ability_index(&s, e, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(e).unwrap().attached_to, Some(bears));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
}

#[test]
fn leering_emblem_does_nothing_unattached() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[LEERING_EMBLEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
}

/// Scarecrone: "{1}, Sacrifice a Scarecrow: Draw a card." and "{4}, {T}: Return
/// target artifact creature card from your graveyard to the battlefield."
#[test]
fn scarecrone_sacrifices_a_scarecrow_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SCARECRONE, FANG_SKULKIN, GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let sc = s.find_on_battlefield(P0, &SCARECRONE).unwrap();
    let fang = s.find_on_battlefield(P0, &FANG_SKULKIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sc, "Sacrifice a Scarecrow");
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, sc, i, vec![], pay(bears)).is_err(),
        "not a Scarecrow"
    );
    let s = resolve_top(&activate(&s, P0, sc, i, vec![], pay(fang)).unwrap());
    assert!(s.find_in_graveyard(P0, &FANG_SKULKIN).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn scarecrone_returns_an_artifact_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SCARECRONE])
        .graveyard(P0, &[FANG_SKULKIN, HILL_GIANT, SHORT_SWORD])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let sc = s.find_on_battlefield(P0, &SCARECRONE).unwrap();
    let fang = s.find_in_graveyard(P0, &FANG_SKULKIN).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let sword = s.find_in_graveyard(P0, &SHORT_SWORD).unwrap();
    let i = ability_index(&s, sc, "Return target artifact creature card");
    for illegal in [giant, sword] {
        assert!(
            activate(
                &s,
                P0,
                sc,
                i,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err(),
            "an artifact creature card only"
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sc,
            i,
            vec![Target::Object(fang)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &FANG_SKULKIN).is_some());
}

/// Ward of Bones: an opponent who controls more creatures (artifacts,
/// enchantments) than you can't cast creature (artifact, enchantment) spells;
/// one who controls more lands can't play lands.
#[test]
fn ward_of_bones_stops_an_opponent_with_more_creatures_casting_creatures() {
    for (mine, can) in [
        (vec![GRIZZLY_BEARS], false),
        (vec![GRIZZLY_BEARS, HILL_GIANT], true),
    ] {
        let mut ours = vec![WARD_OF_BONES];
        ours.extend(mine);
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &ours)
            .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
            .hand(P1, &[GRIZZLY_BEARS])
            .mana(P1, ManaType::Green, 2)
            .build();
        assert_eq!(
            try_cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok(),
            can
        );
    }
}

#[test]
fn ward_of_bones_stops_an_opponent_with_more_artifacts_casting_artifacts() {
    for (theirs, can) in [
        (vec![SHORT_SWORD, SHORT_SWORD], false),
        (vec![SHORT_SWORD], true),
    ] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[WARD_OF_BONES])
            .battlefield(P1, &theirs)
            .hand(P1, &[SHORT_SWORD])
            .mana(P1, ManaType::Colorless, 1)
            .build();
        assert_eq!(
            try_cast(&s, P1, &SHORT_SWORD, vec![], Payment::from_pool()).is_ok(),
            can
        );
    }
}

#[test]
fn ward_of_bones_stops_an_opponent_with_more_enchantments_casting_enchantments() {
    for (mine, can) in [(vec![], false), (vec![CRUMBLING_ASHES], true)] {
        let mut ours = vec![WARD_OF_BONES];
        ours.extend(mine);
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &ours)
            .battlefield(P1, &[CRUMBLING_ASHES])
            .hand(P1, &[CRUMBLING_ASHES])
            .mana(P1, ManaType::Black, 2)
            .build();
        assert_eq!(
            try_cast(&s, P1, &CRUMBLING_ASHES, vec![], Payment::from_pool()).is_ok(),
            can
        );
    }
}

#[test]
fn ward_of_bones_stops_an_opponent_with_more_lands_playing_lands() {
    for (mine, can) in [(vec![FOREST], false), (vec![FOREST, FOREST], true)] {
        let mut ours = vec![WARD_OF_BONES];
        ours.extend(mine);
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &ours)
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[FOREST])
            .build();
        let land = s.find_in_hand(P1, &FOREST).unwrap();
        let r = apply(
            &s,
            GameAction::play_land(P1, land).build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), can);
    }
}

#[test]
fn ward_of_bones_does_not_stop_you() {
    let s = Scenario::new()
        .battlefield(P0, &[WARD_OF_BONES])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}
