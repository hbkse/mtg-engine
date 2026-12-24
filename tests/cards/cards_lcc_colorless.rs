//! Behaviour tests for The Lost Caverns of Ixalan Commander (LCC)
//! colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Arm-Mounted Anchor: "Equipped creature gets +2/+2 and has menace.
/// Whenever equipped creature deals combat damage to a player, draw two
/// cards. Then discard two cards unless you discard a Pirate card."
#[test]
fn arm_mounted_anchor_loots_for_pirates() {
    let hit = |hand: &[OracleId]| {
        let s = Scenario::new()
            .turn(2)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &ARM_MOUNTED_ANCHOR, P0, &GRIZZLY_BEARS)
            .hand(P0, hand)
            .library(P0, &[FOREST, SHOCK])
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(pt(&s, bears), (4, 4));
        assert!(s.has_keyword(bears, Keyword::Menace));
        let s = hit_unblocked(&s, bears);
        assert_eq!(s.player(P1).life, 16);
        resolve_top(&s)
    };
    // One Pirate card is enough.
    let s = hit(&[PROSPEROUS_PIRATES]);
    let pirate = s.find_in_hand(P0, &PROSPEROUS_PIRATES).unwrap();
    let kept = choose(&s, P0, vec![pirate]);
    assert!(kept.pending.is_none());
    assert_eq!(kept.player(P0).hand.len(), 2);
    // Or any two cards.
    let (shock, forest) = (
        s.find_in_hand(P0, &SHOCK).unwrap(),
        s.find_in_hand(P0, &FOREST).unwrap(),
    );
    let two = choose(&choose(&s, P0, vec![]), P0, vec![shock, forest]);
    assert_eq!(two.player(P0).hand.len(), 1);
    assert!(two.find_in_hand(P0, &PROSPEROUS_PIRATES).is_some());
    // No Pirate card: two cards, no question about one.
    let s = hit(&[MIND_STONE]);
    let (shock, stone) = (
        s.find_in_hand(P0, &SHOCK).unwrap(),
        s.find_in_hand(P0, &MIND_STONE).unwrap(),
    );
    let s = choose(&s, P0, vec![shock, stone]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "Equip {2}. This ability costs {2} less to activate if you have one or
/// fewer cards in hand."
#[test]
fn arm_mounted_anchor_equips_for_free_with_an_empty_hand() {
    let equip = |hand: usize, mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[ARM_MOUNTED_ANCHOR, GRIZZLY_BEARS])
            .unknown_hand(P0, hand)
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let anchor = bf(&s, P0, &ARM_MOUNTED_ANCHOR);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let i = s
            .abilities_of(anchor)
            .iter()
            .position(|a| matches!(a, Ability::EquipCostsLess { .. }))
            .unwrap();
        activate(
            &s,
            P0,
            anchor,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .map(|s| {
            let s = resolve_top(&s);
            assert_eq!(s.object(anchor).unwrap().attached_to, Some(bears));
            s
        })
    };
    assert!(equip(0, 0).is_ok());
    assert!(equip(1, 0).is_ok());
    assert!(equip(2, 0).is_err());
    assert!(equip(2, 2).is_ok());
}

/// Progenitor's Icon: "The next spell of the chosen type you cast this turn
/// can be cast as though it had flash."
#[test]
fn progenitors_icon_gives_the_chosen_type_flash_once() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                PROGENITORS_ICON,
                VAMPIRE_INTERLOPER,
                VAMPIRE_INTERLOPER,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROGENITORS_ICON,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Vampire");
    let icon = bf(&s, P0, &PROGENITORS_ICON);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority == Some(P0));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let forest = bf(&s, P0, &FOREST);
    let vampire = |s: &GameState, lands: &[ObjectId]| {
        try_cast(s, P0, &VAMPIRE_INTERLOPER, vec![], Payment::tap(lands))
    };
    assert!(vampire(&s, &swamps[..2]).is_err(), "no flash yet");
    let i = ability_index(&s, icon, "chosen type");
    let s = resolve_top(&activate(&s, P0, icon, i, vec![], Payment::default()).unwrap());
    assert!(
        try_cast(
            &s,
            P0,
            &GRIZZLY_BEARS,
            vec![],
            Payment::tap(&[forest, swamps[0]])
        )
        .is_err(),
        "not a Vampire spell"
    );
    let s = resolve_top(&vampire(&s, &swamps[..2]).unwrap());
    assert_eq!(count(&s, P0, "Vampire Interloper"), 1);
    assert!(vampire(&s, &swamps[2..]).is_err(), "only the next one");
}

/// "{T}: Add one mana of any color."
#[test]
fn progenitors_icon_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[PROGENITORS_ICON]).build();
    let icon = bf(&s, P0, &PROGENITORS_ICON);
    let i = s
        .abilities_of(icon)
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let s = activate_for_mana(&s, P0, icon, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Eye of Ojer Taq: the two exiled share a card type.
#[test]
fn eye_of_ojer_taq_crafts_with_two_that_share_a_card_type() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_OJER_TAQ_APEX_OBSERVATORY, SOL_RING])
        .battlefield(P1, &[MOX_PEARL])
        .graveyard(P0, &[GRIZZLY_BEARS, MEMNITE, SHOCK])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let eye = bf(&s, P0, &EYE_OF_OJER_TAQ_APEX_OBSERVATORY);
    let ring = bf(&s, P0, &SOL_RING);
    let [bears, memnite, shock] =
        [&GRIZZLY_BEARS, &MEMNITE, &SHOCK].map(|c| s.find_in_graveyard(P0, c).unwrap());
    let refused = |materials: &[ObjectId]| try_craft(&s, P0, eye, materials).is_err();
    assert!(refused(&[bears, shock]), "no type in common");
    assert!(refused(&[bears, ring]), "no type in common");
    assert!(refused(&[bears]), "two");
    assert!(refused(&[eye, ring]), "other permanents");
    assert!(refused(&[bf(&s, P1, &MOX_PEARL), ring]), "yours");
    // A permanent and a card: only artifact is shared, so it's chosen.
    let after = craft(&s, P0, eye, &[ring, memnite]);
    assert!(after.pending.is_none());
    let observatory = after
        .find_on_battlefield_named(P0, "Apex Observatory")
        .unwrap();
    let observatory = after.object(observatory).unwrap();
    assert!(observatory.tapped);
    assert_eq!(observatory.chosen_card_type, Some(CardType::Artifact));
    assert_eq!(
        exiled_owned_by(&after, P0).len(),
        2,
        "the card itself came back"
    );
}

/// Apex Observatory: the next spell of the chosen type, and only that, is
/// free; it's a choice between the types the two materials share.
#[test]
fn apex_observatory_makes_the_next_spell_of_the_chosen_type_free() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_OJER_TAQ_APEX_OBSERVATORY])
        .graveyard(P0, &[ORNITHOPTER, MEMNITE])
        .mana(P0, ManaType::Colorless, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let eye = bf(&s, P0, &EYE_OF_OJER_TAQ_APEX_OBSERVATORY);
    let materials = s.player(P0).graveyard.to_vec();
    let s = craft(&s, P0, eye, &materials);
    let s = name(&s, P0, "Creature");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL, HILL_GIANT, SOL_RING])
        .add_to(&s);
    let card = |s: &GameState, c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let angel = card(&s, &SERRA_ANGEL);
    assert!(cast_from(&s, P0, angel, vec![], free()).is_err(), "not yet");
    let observatory = s.find_on_battlefield_named(P0, "Apex Observatory").unwrap();
    let i = ability_index(&s, observatory, "The next spell");
    let s = resolve_top(&activate(&s, P0, observatory, i, vec![], Payment::default()).unwrap());
    assert!(
        cast_from(&s, P0, card(&s, &SOL_RING), vec![], free()).is_err(),
        "an artifact"
    );
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert_eq!(count(&s, P0, "Serra Angel"), 1);
    let giant = card(&s, &HILL_GIANT);
    assert!(
        cast_from(&s, P0, giant, vec![], free()).is_err(),
        "the next"
    );
}

/// Paleontologist's Pick-Axe: "Whenever equipped creature attacks, draw a
/// card, then discard a card."
#[test]
fn paleontologists_pick_axe_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(
            P0,
            &PALEONTOLOGISTS_PICK_AXE_DINOSAUR_HEADDRESS,
            P0,
            &GRIZZLY_BEARS,
        )
        .library(P0, &[FOREST, FOREST])
        .hand(P0, &[SHOCK])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &SHOCK).unwrap()]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Dinosaur Headdress: attached as it enters and moved by its equip, a card
/// used to craft it is chosen each time, and the equipped creature is a copy
/// of the last one, without the counters and Auras of what it was.
#[test]
fn dinosaur_headdress_copies_the_last_chosen_card() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PALEONTOLOGISTS_PICK_AXE_DINOSAUR_HEADDRESS,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                MEMNITE,
                SOL_RING,
            ],
        )
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[RIPJAW_RAPTOR, SHOCK])
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let axe = bf(&s, P0, &PALEONTOLOGISTS_PICK_AXE_DINOSAUR_HEADDRESS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let raptor = s.find_in_graveyard(P0, &RIPJAW_RAPTOR).unwrap();
    for wrong in [
        s.find_in_graveyard(P0, &SHOCK).unwrap(),
        bf(&s, P0, &SOL_RING),
        bf(&s, P1, &HILL_GIANT),
    ] {
        assert!(try_craft(&s, P0, axe, &[raptor, wrong]).is_err());
    }
    let s = craft(&s, P0, axe, &[raptor, angel]);
    let [bears, memnite] = [&GRIZZLY_BEARS, &MEMNITE].map(|c| bf(&s, P0, c));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let becomes = |s: &GameState, id: ObjectId, card: &OracleId, size: (i32, i32)| {
        let s = choose(s, P0, vec![exiled(s, card)]);
        assert!(s.pending.is_none());
        assert_eq!(pt(&s, id), size);
        s
    };
    let s = becomes(&s, bears, &SERRA_ANGEL, (4, 4));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.characteristics(bears).unwrap().name, "Serra Angel");
    // Moved: chosen again, the same card or the other.
    let headdress = s
        .find_on_battlefield_named(P0, "Dinosaur Headdress")
        .unwrap();
    let i = ability_index(&s, headdress, "Equip");
    let moved = activate(
        &s,
        P0,
        headdress,
        i,
        vec![Target::Object(memnite)],
        Payment::from_pool(),
    );
    let moved = resolve_top(&moved.unwrap());
    let same = becomes(&moved, memnite, &SERRA_ANGEL, (4, 4));
    assert_eq!(pt(&same, bears), (2, 2));
    let other = becomes(&moved, memnite, &RIPJAW_RAPTOR, (4, 5));
    assert_eq!(pt(&other, bears), (2, 2));
}

/// Crafted with a token alone, there's no card to choose: the equipped
/// creature stays itself.
#[test]
fn dinosaur_headdress_crafted_with_a_token() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[PALEONTOLOGISTS_PICK_AXE_DINOSAUR_HEADDRESS, GRIZZLY_BEARS],
        )
        .permanent(P0, cards::token(&cards::token_ids::SQUIRREL).unwrap())
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let axe = bf(&s, P0, &PALEONTOLOGISTS_PICK_AXE_DINOSAUR_HEADDRESS);
    let squirrel = s.find_on_battlefield_named(P0, "Squirrel Token").unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = craft(&s, P0, axe, &[squirrel]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.pending.is_none());
    let headdress = s
        .find_on_battlefield_named(P0, "Dinosaur Headdress")
        .unwrap();
    assert_eq!(s.object(headdress).unwrap().attached_to, Some(bears));
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Rule 701.9c: a Pirate card that a replacement effect puts somewhere else
/// was still discarded.
#[test]
fn arm_mounted_anchor_pirate_discarded_into_exile() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ARM_MOUNTED_ANCHOR, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[LEYLINE_OF_THE_VOID])
        .hand(P0, &[PROSPEROUS_PIRATES])
        .library(P0, &[FOREST, SHOCK])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&hit_unblocked(&s, bears));
    let pirate = s.find_in_hand(P0, &PROSPEROUS_PIRATES).unwrap();
    let s = choose(&s, P0, vec![pirate]);
    exiled(&s, &PROSPEROUS_PIRATES);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// The type stays chosen for the next spell once Apex Observatory is gone.
#[test]
fn apex_observatory_gone_the_next_spell_is_still_free() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_OJER_TAQ_APEX_OBSERVATORY])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let eye = bf(&s, P0, &EYE_OF_OJER_TAQ_APEX_OBSERVATORY);
    let materials = s.player(P0).graveyard.to_vec();
    let s = craft(&s, P0, eye, &materials);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let raze = CardDefinition::instant(OracleId::new("test-raze"), "Raze", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL, SOL_RING])
        .card_in_hand(P0, raze)
        .add_to(&s);
    let observatory = s.find_on_battlefield_named(P0, "Apex Observatory").unwrap();
    let i = ability_index(&s, observatory, "The next spell");
    let s = resolve_top(&activate(&s, P0, observatory, i, vec![], Payment::default()).unwrap());
    let raze = s.find_in_hand_named(P0, "Raze").unwrap();
    let target = vec![Target::Object(observatory)];
    let s = resolve_top(&cast_from(&s, P0, raze, target, Payment::default()).unwrap());
    assert!(s.object(observatory).is_none());
    let card = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    assert!(cast_from(&s, P0, card(&SOL_RING), vec![], free()).is_err());
    assert!(cast_from(&s, P0, card(&SERRA_ANGEL), vec![], free()).is_ok());
}

/// Ruling: a token used to craft it isn't a card, so no two exiled cards
/// share a type: none is chosen, and no spell is of it.
#[test]
fn apex_observatory_crafted_with_a_token_has_no_type() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_OJER_TAQ_APEX_OBSERVATORY])
        .permanent(P0, cards::token(&cards::token_ids::SQUIRREL).unwrap())
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let eye = bf(&s, P0, &EYE_OF_OJER_TAQ_APEX_OBSERVATORY);
    let squirrel = s.find_on_battlefield_named(P0, "Squirrel Token").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = craft(&s, P0, eye, &[squirrel, bears]);
    assert!(s.pending.is_none());
    let observatory = s.find_on_battlefield_named(P0, "Apex Observatory").unwrap();
    assert_eq!(s.object(observatory).unwrap().chosen_card_type, None);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = Scenario::new().hand(P0, &[SERRA_ANGEL]).add_to(&s);
    let i = ability_index(&s, observatory, "The next spell");
    let s = resolve_top(&activate(&s, P0, observatory, i, vec![], Payment::default()).unwrap());
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert!(cast_from(&s, P0, angel, vec![], free()).is_err());
}
