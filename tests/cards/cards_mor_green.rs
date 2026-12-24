//! Behaviour tests for the green Morningtide (MOR) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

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

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Ambassador Oak: when it enters, create a 1/1 green Elf Warrior.
#[test]
fn ambassador_oak_makes_an_elf_warrior() {
    let s = Scenario::new()
        .hand(P0, &[AMBASSADOR_OAK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(&s, P0, &AMBASSADOR_OAK, vec![], Payment::from_pool()));
    let token = s
        .permanents()
        .find(|o| o.card.name == "Elf Warrior Token")
        .expect("a token")
        .id;
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
}

/// Bosk Banneret: Treefolk and Shaman spells you cast cost {1} less (once
/// for a spell that's both).
#[test]
fn bosk_banneret_discounts_treefolk_and_shaman_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BOSK_BANNERET])
        .hand(P0, &[AMBASSADOR_OAK, SUNFLARE_SHAMAN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    // Ambassador Oak {3}{G} costs {2}{G} (a Treefolk).
    assert!(try_cast(&s, P0, &AMBASSADOR_OAK, vec![], Payment::from_pool()).is_ok());
    let s2 = Scenario::new()
        .battlefield(P0, &[BOSK_BANNERET])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s2, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    // Bosk Banneret itself ({1}{G}, Treefolk Shaman) costs {G} with another on the field.
    let s3 = Scenario::new()
        .battlefield(P0, &[BOSK_BANNERET])
        .hand(P0, &[BOSK_BANNERET])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s3, P0, &BOSK_BANNERET, vec![], Payment::from_pool()).is_ok());
}

/// Bramblewood Paragon: other Warriors you control enter with an additional
/// +1/+1 counter; creatures with a +1/+1 counter have trample.
#[test]
fn bramblewood_paragon_gives_warriors_counters_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEWOOD_PARAGON])
        .hand(P0, &[AMBASSADOR_OAK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = settle(&cast(&s, P0, &AMBASSADOR_OAK, vec![], Payment::from_pool()));
    let oak = bf(&s, P0, &AMBASSADOR_OAK);
    let counters = |id| {
        s.object(id)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(counters(oak), 1, "a Warrior");
    assert!(s.has_keyword(oak, Keyword::Trample));
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        !s.has_keyword(bear, Keyword::Trample),
        "no counter, no trample"
    );
    let paragon = bf(&s, P0, &BRAMBLEWOOD_PARAGON);
    assert!(!s.has_keyword(paragon, Keyword::Trample));
}

/// Chameleon Colossus: changeling, protection from black, {2}{G}{G}: +X/+X
/// where X is its power.
#[test]
fn chameleon_colossus_doubles_and_resists_black() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CHAMELEON_COLOSSUS])
        .hand(P1, &[UNMAKE, LIGHTNING_BOLT])
        .mana(P1, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &CHAMELEON_COLOSSUS);
    assert!(s.characteristics(c).unwrap().has_subtype("Goblin"));
    assert!(
        try_cast(
            &s,
            P1,
            &UNMAKE,
            vec![Target::Object(c)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from black"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(c)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = Scenario::new()
        .battlefield(P0, &[CHAMELEON_COLOSSUS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let c = bf(&s, P0, &CHAMELEON_COLOSSUS);
    let i = ability_index(&s, c, "+X/+X");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(c), s.toughness(c)), (Some(8), Some(8)));
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(c), Some(16), "X is its power as it resolves");
}

/// Answers whatever is pending or on the stack: a trigger's targets with
/// `targets`, a yes/no with `yes` (1 is yes), a choice of cards with `picks`.
fn drive(s: &GameState, targets: Vec<Target>, yes: usize, picks: Vec<ObjectId>) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, targets.clone());
        } else if s.pending.is_some() {
            s = match apply(
                &s,
                GameAction::ChooseOption {
                    player: P0,
                    option: yes,
                },
                &ApplyFlags::NONE,
            ) {
                Ok(next) => next,
                Err(_) => choose(&s, P0, picks.clone()),
            };
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    s
}

/// P0's second upkeep (turn 3) with its trigger on the stack: resolve it,
/// answer its prompts in order with `answers` (1 is yes), then resolve what it
/// left on the stack.
fn kinship(s: &GameState, answers: &[usize]) -> GameState {
    let s = advance_until(s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let mut s = resolve_top(&s);
    for &a in answers {
        s = match s.pending.clone() {
            // Playing the card: cast it for free (option 0 declines).
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) => cast_from(&s, P0, card, vec![], free()).unwrap(),
            Some(_) => act(
                &s,
                GameAction::ChooseOption {
                    player: P0,
                    option: a,
                },
            ),
            None => s,
        };
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).map(|o| o.counter(&kind)).unwrap_or(0)
}

fn top_card(s: &GameState) -> Option<OracleId> {
    let top = *s.player(P0).library.first()?;
    s.object(top).and_then(|o| o.card.oracle_id.clone())
}

/// Cream of the Crop: when a creature enters, look at the top X cards (X its
/// power), put one on top and the rest on the bottom.
#[test]
fn cream_of_the_crop_rearranges_the_top_cards() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[CREAM_OF_THE_CROP])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = drive(&s, vec![], 1, vec![island]);
    assert_eq!(top_card(&s), Some(ISLAND), "chosen from the top two");
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.oracle_id, Some(FOREST));
    // Declining leaves the library alone.
    let s = build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = drive(&s, vec![], 0, vec![]);
    assert_eq!(top_card(&s), Some(FOREST));
}

#[test]
fn cream_of_the_crop_does_nothing_for_a_creature_with_no_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CREAM_OF_THE_CROP])
        .hand(P0, &[WALL_OF_STONE])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast(&s, P0, &WALL_OF_STONE, vec![], Payment::from_pool());
    let s = drive(&s, vec![], 1, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(top_card(&s), Some(FOREST));
}

/// Deglamer: its owner shuffles the artifact or enchantment into their library.
#[test]
fn deglamer_shuffles_an_artifact_into_its_owners_library() {
    let s = Scenario::new()
        .hand(P0, &[DEGLAMER])
        .battlefield(P1, &[SHORT_SWORD, HILL_GIANT])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let sword = s.find_on_battlefield(P1, &SHORT_SWORD).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEGLAMER,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not an artifact or enchantment"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEGLAMER,
        vec![Target::Object(sword)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SHORT_SWORD).is_none());
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Everbark Shaman: {T}, exile a Treefolk card from your graveyard: search for
/// up to two Forest cards onto the battlefield tapped.
#[test]
fn everbark_shaman_fetches_two_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[EVERBARK_SHAMAN])
        .graveyard(P0, &[INDOMITABLE_ANCIENTS, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST, ISLAND])
        .build();
    let e = s.find_on_battlefield(P0, &EVERBARK_SHAMAN).unwrap();
    let treefolk = s.find_in_graveyard(P0, &INDOMITABLE_ANCIENTS).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|o| s.object(*o).unwrap().card.oracle_id == Some(FOREST))
        .take(2)
        .collect();
    let i = ability_index(&s, e, "Search your library for up to two Forest");
    let pay = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(c)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, e, i, vec![], pay(bears)).is_err(),
        "not a Treefolk"
    );
    let s = resolve_top(&activate(&s, P0, e, i, vec![], pay(treefolk)).unwrap());
    let s = drive(&s, vec![], 1, forests);
    let on_bf = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(on_bf.len(), 2);
    assert!(on_bf.iter().all(|f| s.object(*f).unwrap().tapped));
    assert!(
        s.find_in_graveyard(P0, &INDOMITABLE_ANCIENTS).is_none(),
        "exiled"
    );
}

/// Game-Trail Changeling: changeling and trample.
#[test]
fn game_trail_changeling_is_every_creature_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GAME_TRAIL_CHANGELING])
        .build();
    let g = s.find_on_battlefield(P0, &GAME_TRAIL_CHANGELING).unwrap();
    assert!(s.has_keyword(g, Keyword::Trample));
    let c = s.characteristics(g).unwrap();
    assert!(c.has_subtype("Elf") && c.has_subtype("Goblin") && c.has_subtype("Treefolk"));
}

/// Gilt-Leaf Archdruid: whenever you cast a Druid spell you may draw; tap seven
/// untapped Druids to gain control of all lands target player controls.
#[test]
fn gilt_leaf_archdruid_draws_for_druid_spells() {
    for yes in [1, 0] {
        let s = Scenario::new()
            .battlefield(P0, &[GILT_LEAF_ARCHDRUID])
            .hand(P0, &[HERITAGE_DRUID, GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Green, 3)
            .build();
        let before = s.player(P0).hand.len();
        let s = cast(&s, P0, &HERITAGE_DRUID, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = drive(&s, vec![], yes, vec![]);
        assert_eq!(s.player(P0).hand.len(), before - 1 + yes);
    }
    let s = Scenario::new()
        .battlefield(P0, &[GILT_LEAF_ARCHDRUID])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "not a Druid");
}

#[test]
fn gilt_leaf_archdruid_steals_every_land_with_seven_druids() {
    let s = Scenario::new()
        .battlefield(P0, &[GILT_LEAF_ARCHDRUID])
        .battlefield(
            P0,
            &[
                HERITAGE_DRUID,
                HERITAGE_DRUID,
                HERITAGE_DRUID,
                HERITAGE_DRUID,
                HERITAGE_DRUID,
                HERITAGE_DRUID,
            ],
        )
        .battlefield(P1, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let a = s.find_on_battlefield(P0, &GILT_LEAF_ARCHDRUID).unwrap();
    let mut druids = s.find_all_on_battlefield(P0, &HERITAGE_DRUID);
    let i = ability_index(&s, a, "Gain control of all lands");
    let pay = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, a, i, vec![Target::Player(P1)], pay(druids.clone())).is_err(),
        "six aren't seven"
    );
    druids.push(a);
    let s = resolve_top(&activate(&s, P0, a, i, vec![Target::Player(P1)], pay(druids)).unwrap());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "only lands"
    );
    // No duration: still ours next turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Greatbow Doyen: other Archers get +1/+1; an Archer you control that damages a
/// creature also deals that much to its controller.
#[test]
fn greatbow_doyen_pumps_other_archers() {
    let s = Scenario::new()
        .battlefield(P0, &[GREATBOW_DOYEN, LYS_ALANA_BOWMASTER, GRIZZLY_BEARS])
        .battlefield(P1, &[LYS_ALANA_BOWMASTER])
        .build();
    let d = s.find_on_battlefield(P0, &GREATBOW_DOYEN).unwrap();
    let b = s.find_on_battlefield(P0, &LYS_ALANA_BOWMASTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &LYS_ALANA_BOWMASTER).unwrap();
    assert_eq!((s.power(d), s.toughness(d)), (Some(2), Some(4)));
    assert_eq!((s.power(b), s.toughness(b)), (Some(3), Some(3)));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn greatbow_doyen_passes_archer_damage_to_the_creatures_controller() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GREATBOW_DOYEN, LYS_ALANA_BOWMASTER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let b = s.find_on_battlefield(P0, &LYS_ALANA_BOWMASTER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[b], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, b);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(
        s.player(P1).life,
        17,
        "3 damage to the giant, 3 to its controller"
    );
}

#[test]
fn greatbow_doyen_ignores_damage_by_other_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GREATBOW_DOYEN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(s.player(P1).life, 20);
}

/// Heritage Druid: "Tap three untapped Elves you control: Add {G}{G}{G}."
#[test]
fn heritage_druid_taps_three_elves_for_mana() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                HERITAGE_DRUID,
                WINNOWER_PATROL,
                WOLF_SKULL_SHAMAN,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let hd = s.find_on_battlefield(P0, &HERITAGE_DRUID).unwrap();
    let e1 = s.find_on_battlefield(P0, &WINNOWER_PATROL).unwrap();
    let e2 = s.find_on_battlefield(P0, &WOLF_SKULL_SHAMAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pay = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, hd, 0, vec![], pay(vec![hd, e1, bears])).is_err(),
        "not an Elf"
    );
    assert!(
        activate(&s, P0, hd, 0, vec![], pay(vec![hd, e1])).is_err(),
        "two"
    );
    let s = activate(&s, P0, hd, 0, vec![], pay(vec![hd, e1, e2])).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
    assert!(s.object(hd).unwrap().tapped && s.object(e1).unwrap().tapped);
}

/// Leaf-Crowned Elder: kinship: play the revealed card without paying its mana
/// cost.
#[test]
fn leaf_crowned_elder_plays_the_revealed_card_for_free() {
    for (top, on_battlefield) in [(ORCHARD_WARDEN, true), (REACH_OF_BRANCHES, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[LEAF_CROWNED_ELDER])
            .library(P0, &[top.clone(), FOREST, FOREST, FOREST])
            .unknown_library(P1, 6)
            .build();
        let s = kinship(&s, &[1, 1, 1, 1]);
        assert_eq!(
            s.find_on_battlefield(P0, &top).is_some(),
            on_battlefield,
            "{top}"
        );
        if !on_battlefield {
            let tokens = s
                .permanents()
                .filter(|o| o.controller == P0 && o.card.name == "Treefolk Shaman Token")
                .count();
            assert_eq!(tokens, 1, "Reach of Branches was cast");
        }
    }
}

#[test]
fn leaf_crowned_elder_needs_a_shared_type() {
    let s = Scenario::new()
        .battlefield(P0, &[LEAF_CROWNED_ELDER])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .unknown_library(P1, 6)
        .build();
    let s = kinship(&s, &[1, 1]);
    assert!(s.pending.is_none(), "no reveal offered");
    assert_eq!(top_card(&s), Some(GRIZZLY_BEARS));
}

/// Luminescent Rain: gain 2 life for each permanent you control of the chosen
/// type (Kindred permanents too).
#[test]
fn luminescent_rain_counts_permanents_of_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[LUMINESCENT_RAIN, LUMINESCENT_RAIN])
        .battlefield(P0, &[HERITAGE_DRUID, WINNOWER_PATROL, CLOAK_AND_DAGGER])
        .battlefield(P1, &[WOLF_SKULL_SHAMAN])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMINESCENT_RAIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Elf");
    assert_eq!(s.player(P0).life, 24, "two Elves you control");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMINESCENT_RAIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Rogue");
    assert_eq!(s.player(P0).life, 26, "the Kindred Equipment is a Rogue");
}

/// Lys Alana Bowmaster: reach; whenever you cast an Elf spell, you may have it
/// deal 2 damage to target creature with flying.
#[test]
fn lys_alana_bowmaster_shoots_a_flyer_when_you_cast_an_elf() {
    for yes in [1, 0] {
        let s = Scenario::new()
            .battlefield(P0, &[LYS_ALANA_BOWMASTER])
            .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
            .hand(P0, &[HERITAGE_DRUID])
            .mana(P0, ManaType::Green, 1)
            .build();
        let b = s.find_on_battlefield(P0, &LYS_ALANA_BOWMASTER).unwrap();
        let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
        assert!(s.has_keyword(b, Keyword::Reach));
        let s = cast(&s, P0, &HERITAGE_DRUID, vec![], Payment::from_pool());
        let s = drive(&s, vec![Target::Object(air)], yes, vec![]);
        assert_eq!(s.object(air).unwrap().damage, 2 * yes as i32);
    }
}

#[test]
fn lys_alana_bowmaster_can_only_target_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[LYS_ALANA_BOWMASTER])
        .battlefield(P1, &[GRIZZLY_BEARS, AIR_ELEMENTAL])
        .hand(P0, &[HERITAGE_DRUID, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &HERITAGE_DRUID, vec![], Payment::from_pool());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Orchard Warden: whenever another Treefolk creature you control enters, you
/// may gain life equal to its toughness.
#[test]
fn orchard_warden_gains_life_for_another_treefolk() {
    for yes in [1, 0] {
        let s = Scenario::new()
            .battlefield(P0, &[ORCHARD_WARDEN])
            .hand(P0, &[INDOMITABLE_ANCIENTS])
            .mana(P0, ManaType::White, 4)
            .build();
        let s = cast(&s, P0, &INDOMITABLE_ANCIENTS, vec![], Payment::from_pool());
        let s = drive(&s, vec![], yes, vec![]);
        assert_eq!(s.player(P0).life, 20 + 10 * yes as i32);
    }
}

#[test]
fn orchard_warden_ignores_other_creatures_and_itself() {
    let s = Scenario::new()
        .hand(P0, &[ORCHARD_WARDEN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(&s, P0, &ORCHARD_WARDEN, vec![], Payment::from_pool()));
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a Bear, none for itself");
}

/// Reach of Branches: a 2/5 Treefolk Shaman token; it returns from the
/// graveyard to your hand when a Forest enters under your control.
#[test]
fn reach_of_branches_makes_a_treefolk_shaman() {
    let s = Scenario::new()
        .hand(P0, &[REACH_OF_BRANCHES])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REACH_OF_BRANCHES,
        vec![],
        Payment::from_pool(),
    ));
    let t = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Treefolk Shaman Token")
        .unwrap()
        .id;
    assert_eq!((s.power(t), s.toughness(t)), (Some(2), Some(5)));
}

#[test]
fn reach_of_branches_returns_when_a_forest_enters() {
    for yes in [1, 0] {
        let s = Scenario::new()
            .graveyard(P0, &[REACH_OF_BRANCHES])
            .hand(P0, &[FOREST])
            .build();
        let s = play_land(&s, P0, &FOREST);
        let s = drive(&s, vec![], yes, vec![]);
        assert_eq!(s.find_in_hand(P0, &REACH_OF_BRANCHES).is_some(), yes == 1);
    }
    let s = Scenario::new()
        .graveyard(P0, &[REACH_OF_BRANCHES])
        .hand(P0, &[MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &MOUNTAIN);
    assert!(s.stack.is_empty(), "only a Forest");
}

/// Rhys the Exiled: attacking gains 1 life per Elf you control; {B}, sacrifice
/// an Elf: regenerate Rhys.
#[test]
fn rhys_the_exiled_gains_life_for_each_elf_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RHYS_THE_EXILED, WINNOWER_PATROL, GRIZZLY_BEARS])
        .build();
    let r = s.find_on_battlefield(P0, &RHYS_THE_EXILED).unwrap();
    let s = attack(&s, P0, &[r], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "Rhys and the Patrol");
}

#[test]
fn rhys_the_exiled_regenerates_by_sacrificing_an_elf() {
    let s = Scenario::new()
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P0, &[RHYS_THE_EXILED, WINNOWER_PATROL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let r = s.find_on_battlefield(P0, &RHYS_THE_EXILED).unwrap();
    let patrol = s.find_on_battlefield(P0, &WINNOWER_PATROL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, r, "Regenerate Rhys");
    let pay = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(c)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, r, i, vec![], pay(bears)).is_err(),
        "not an Elf"
    );
    let s = resolve_top(&activate(&s, P0, r, i, vec![], pay(patrol)).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = drive(
        &cast(
            &s,
            P1,
            &HEROS_DOWNFALL,
            vec![Target::Object(r)],
            Payment::from_pool(),
        ),
        vec![],
        1,
        vec![],
    );
    assert!(
        s.find_on_battlefield(P0, &RHYS_THE_EXILED).is_some(),
        "regenerated"
    );
}

/// Walker of the Grove: when it leaves the battlefield, a 4/4 Elemental token;
/// evoke {4}{G}.
#[test]
fn walker_of_the_grove_evoked_leaves_a_token() {
    let s = Scenario::new()
        .hand(P0, &[WALKER_OF_THE_GROVE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &WALKER_OF_THE_GROVE,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Evoke),
            ..Payment::from_pool()
        },
    );
    let s = drive(&s, vec![], 1, vec![]);
    assert!(s.find_in_graveyard(P0, &WALKER_OF_THE_GROVE).is_some());
    let t = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Elemental Token")
        .unwrap()
        .id;
    assert_eq!((s.power(t), s.toughness(t)), (Some(4), Some(4)));
}

#[test]
fn walker_of_the_grove_hard_cast_makes_a_token_only_when_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[WALKER_OF_THE_GROVE])
        .hand(P1, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Green, 8)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = drive(
        &cast(&s, P0, &WALKER_OF_THE_GROVE, vec![], Payment::from_pool()),
        vec![],
        1,
        vec![],
    );
    let w = s.find_on_battlefield(P0, &WALKER_OF_THE_GROVE).unwrap();
    assert!(s.permanents().all(|o| o.card.name != "Elemental Token"));
    let s = act(&s, GameAction::pass(P0));
    let s = drive(
        &cast(
            &s,
            P1,
            &HEROS_DOWNFALL,
            vec![Target::Object(w)],
            Payment::from_pool(),
        ),
        vec![],
        1,
        vec![],
    );
    assert!(s.permanents().any(|o| o.card.name == "Elemental Token"));
}

/// Winnower Patrol: kinship: a +1/+1 counter.
#[test]
fn winnower_patrol_grows_on_a_kinship_hit() {
    for reveal in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[WINNOWER_PATROL])
            .library(P0, &[RHYS_THE_EXILED, FOREST, FOREST, FOREST])
            .unknown_library(P1, 6)
            .build();
        let w = s.find_on_battlefield(P0, &WINNOWER_PATROL).unwrap();
        let s = kinship(&s, &[1, usize::from(reveal)]);
        assert_eq!(
            counters(&s, w, CounterKind::PlusOnePlusOne),
            u32::from(reveal)
        );
        assert_eq!(top_card(&s), Some(RHYS_THE_EXILED), "stays on top");
    }
}

/// Wolf-Skull Shaman: kinship: a 2/2 green Wolf.
#[test]
fn wolf_skull_shaman_makes_a_wolf_on_a_kinship_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[WOLF_SKULL_SHAMAN])
        .library(P0, &[HERITAGE_DRUID, FOREST, FOREST, FOREST])
        .unknown_library(P1, 6)
        .build();
    let s = kinship(&s, &[1, 1]);
    let wolves = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Wolf Token")
        .count();
    assert_eq!(wolves, 1);
}

/// Heritage Druid: summoning-sick Elves may be tapped for its cost (302.6
/// restricts only {T} and {Q} costs, and this one has neither).
#[test]
fn heritage_druid_can_tap_summoning_sick_elves() {
    let s = Scenario::new()
        .hand(P0, &[HERITAGE_DRUID, WINNOWER_PATROL, WOLF_SKULL_SHAMAN])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &HERITAGE_DRUID, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINNOWER_PATROL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOLF_SKULL_SHAMAN,
        vec![],
        Payment::from_pool(),
    ));
    let hd = s.find_on_battlefield(P0, &HERITAGE_DRUID).unwrap();
    let e1 = s.find_on_battlefield(P0, &WINNOWER_PATROL).unwrap();
    let e2 = s.find_on_battlefield(P0, &WOLF_SKULL_SHAMAN).unwrap();
    let s = activate(
        &s,
        P0,
        hd,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![hd, e1, e2])],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

/// Reins of the Vinesteed: "Enchanted creature gets +2/+2. When enchanted
/// creature dies, you may return this card from your graveyard to the
/// battlefield attached to a creature that shares a creature type with that
/// creature." The Bears die; the Bear Cubs (Bears) are offered, Hill Giant
/// isn't, and the Reins come back on one.
#[test]
fn reins_of_the_vinesteed_returns_to_a_creature_sharing_a_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &REINS_OF_THE_VINESTEED, P0, &GRIZZLY_BEARS)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the Reins trigger");
    let s = resolve_top(&s);
    assert_prompt_readable("Reins of the Vinesteed", &s);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { mut candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    candidates.sort();
    let mut want = vec![cub, theirs];
    want.sort();
    assert_eq!(candidates, want, "the Bear Cubs, not Hill Giant");
    let s = choose(&s, P0, vec![cub]);
    let reins = s
        .find_on_battlefield(P0, &REINS_OF_THE_VINESTEED)
        .expect("returned");
    assert_eq!(s.object(reins).unwrap().attached_to, Some(cub));
    assert_eq!(s.power(cub), Some(4));
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Earthbrawn: +3/+3, or reinforce 1 from hand.
#[test]
fn earthbrawn_pumps_or_reinforces() {
    let s = Scenario::new()
        .hand(P0, &[EARTHBRAWN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pumped = resolve_top(&cast(
        &s,
        P0,
        &EARTHBRAWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pumped.power(bears), Some(5));
    let card = s.find_in_hand(P0, &EARTHBRAWN).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
}

/// Hunting Triad: three Elf Warriors, or reinforce 3.
#[test]
fn hunting_triad_makes_three_elves() {
    let s = Scenario::new()
        .hand(P0, &[HUNTING_TRIAD])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &HUNTING_TRIAD, vec![], Payment::from_pool()));
    let elves = s
        .permanents()
        .filter(|o| o.card.name == "Elf Warrior Token")
        .count();
    assert_eq!(elves, 3);
}

/// Recross the Paths: reveals until a land and puts it onto the battlefield,
/// the rest on the bottom, then clashes; a won clash returns the spell.
#[test]
fn recross_the_paths_finds_a_land_and_returns_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[RECROSS_THE_PATHS])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SERRA_ANGEL])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECROSS_THE_PATHS,
        vec![],
        Payment::from_pool(),
    ));
    // The Bears alone go on the bottom: no order to choose.
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { .. },
            ..
        })
    ) {
        let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    let s = keep_tops(&s);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &RECROSS_THE_PATHS).is_some());
    assert_eq!(
        *s.player(P0).library.last().unwrap(),
        find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap()
    );
}

/// Unstoppable Ash: champions a Treefolk or Warrior; a creature you control
/// that becomes blocked gets +0/+5.
#[test]
fn unstoppable_ash_toughens_blocked_creatures() {
    let s = Scenario::new()
        .hand(P0, &[UNSTOPPABLE_ASH])
        .battlefield(P0, &[OAKGNARL_WARRIOR, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let oak = s.find_on_battlefield(P0, &OAKGNARL_WARRIOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSTOPPABLE_ASH,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![oak]);
    assert!(s.find_on_battlefield(P0, &OAKGNARL_WARRIOR).is_none());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, angel, bears);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.toughness(bears), Some(7));
}
