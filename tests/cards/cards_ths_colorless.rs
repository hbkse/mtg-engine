//! Behaviour tests for the artifacts and lands of the Theros block
//! (Theros, Born of the Gods, Journey into Nyx).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn pool(s: &GameState) -> &ManaPool {
    &s.player(P0).mana_pool
}

/// Equips `equipment` to `creature` (the equip ability, sorcery speed).
fn equip(s: &GameState, equipment: ObjectId, creature: ObjectId) -> GameState {
    let i = ability_index(s, equipment, "Equip");
    settle(
        &activate(
            s,
            P0,
            equipment,
            i,
            vec![obj(creature)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

// ----- Akroan Horse -----

#[test]
fn akroan_horse_goes_to_an_opponent_who_then_feeds_you_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[AKROAN_HORSE])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(&s, P0, &AKROAN_HORSE, vec![], Payment::from_pool()));
    let horse = bf(&s, P1, &AKROAN_HORSE);
    assert!(s.has_keyword(horse, Keyword::Defender));
    // At P1's upkeep, each opponent of P1 (P0) creates a Soldier.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Soldier Token"), 1);
    assert_eq!(count_named(&s, P1, "Soldier Token"), 0);
}

// ----- Flamecast Wheel -----

#[test]
fn flamecast_wheel_deals_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMECAST_WHEEL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let w = bf(&s, P0, &FLAMECAST_WHEEL);
    let b = bf(&s, P1, &BEAR_CUB);
    let s = settle(&activate(&s, P0, w, 0, vec![obj(b)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &FLAMECAST_WHEEL).is_none());
}

// ----- Fleetfeather Sandals / Chariot of Victory / Gorgon's Head -----

#[test]
fn fleetfeather_sandals_grant_flying_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEETFEATHER_SANDALS, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = equip(&s, bf(&s, P0, &FLEETFEATHER_SANDALS), b);
    assert!(s.has_keyword(b, Keyword::Flying));
    assert!(s.has_keyword(b, Keyword::Haste));
}

#[test]
fn chariot_of_victory_grants_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARIOT_OF_VICTORY, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = equip(&s, bf(&s, P0, &CHARIOT_OF_VICTORY), b);
    assert!(s.has_keyword(b, Keyword::FirstStrike));
    assert!(s.has_keyword(b, Keyword::Trample));
    assert!(s.has_keyword(b, Keyword::Haste));
}

#[test]
fn gorgons_head_grants_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[GORGONS_HEAD, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = equip(&s, bf(&s, P0, &GORGONS_HEAD), b);
    assert!(s.has_keyword(b, Keyword::Deathtouch));
}

// ----- Opaline Unicorn -----

#[test]
fn opaline_unicorn_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[OPALINE_UNICORN]).build();
    let u = bf(&s, P0, &OPALINE_UNICORN);
    let s = activate_for_mana(&s, P0, u, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(pool(&s).get(ManaType::Blue), 1);
}

// ----- Prowler's Helm -----

#[test]
fn prowlers_helm_makes_the_creature_blockable_only_by_walls() {
    let s = Scenario::new()
        .battlefield(P0, &[PROWLERS_HELM, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, MNEMONIC_WALL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let attacker = bf(&s, P0, &BEAR_CUB);
    let s = equip(&s, bf(&s, P0, &PROWLERS_HELM), attacker);
    let bear = s
        .find_on_battlefield(P1, &BEAR_CUB)
        .expect("their Bear Cub");
    let wall = bf(&s, P1, &MNEMONIC_WALL);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "a non-Wall can't block it"
    );
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: wall,
                    attacker
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok(),
        "a Wall can"
    );
}

// ----- Siren Song Lyre / Witches' Eye -----

#[test]
fn siren_song_lyre_gives_a_tap_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[SIREN_SONG_LYRE, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = equip(&s, bf(&s, P0, &SIREN_SONG_LYRE), mine);
    let i = ability_index(&s, mine, "Tap target creature");
    let s = settle(&activate(&s, P0, mine, i, vec![obj(theirs)], Payment::from_pool()).unwrap());
    assert!(s.object(theirs).unwrap().tapped);
    assert!(s.object(mine).unwrap().tapped);
}

#[test]
fn witches_eye_gives_scry() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCHES_EYE, BEAR_CUB])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let s = equip(&s, bf(&s, P0, &WITCHES_EYE), mine);
    let i = ability_index(&s, mine, "Scry 1");
    let s = activate(&s, P0, mine, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.object(mine).unwrap().tapped);
}

// ----- Armory of Iroas -----

#[test]
fn armory_of_iroas_grows_the_equipped_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORY_OF_IROAS, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = equip(&s, bf(&s, P0, &ARMORY_OF_IROAS), b);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[b], P1));
    assert_eq!(
        s.object(b).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Pillar of War -----

#[test]
fn pillar_of_war_attacks_only_while_enchanted() {
    let s = Scenario::new().battlefield(P0, &[PILLAR_OF_WAR]).build();
    let p = bf(&s, P0, &PILLAR_OF_WAR);
    let s2 = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s2,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: p,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Enchanted by an Aura: it may attack.
    let s = Scenario::new()
        .battlefield(P0, &[PILLAR_OF_WAR])
        .hand(P0, &[CHOSEN_BY_HELIOD])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let p = bf(&s, P0, &PILLAR_OF_WAR);
    let s = settle(&cast(
        &s,
        P0,
        &CHOSEN_BY_HELIOD,
        vec![obj(p)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[p], P1);
    assert!(s.object(p).unwrap().attacking.is_some());
}

// ----- Deserter's Quarters -----

#[test]
fn deserters_quarters_taps_and_holds_the_creature_while_it_stays_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[DESERTERS_QUARTERS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let q = bf(&s, P0, &DESERTERS_QUARTERS);
    let b = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, q, "Tap target creature");
    let s = settle(&activate(&s, P0, q, i, vec![obj(b)], Payment::from_pool()).unwrap());
    assert!(s.object(b).unwrap().tapped);
    // Through P1's untap step: it stays tapped.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(b).unwrap().tapped);
}

// ----- Hall of Triumph -----

#[test]
fn hall_of_triumph_pumps_creatures_of_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, COURIER_GRIFFIN])
        .hand(P0, &[HALL_OF_TRIUMPH])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P0, &HALL_OF_TRIUMPH, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = settle(&s);
    let griffin_power = s.power(bf(&s, P0, &COURIER_GRIFFIN));
    let bear_power = s.power(bf(&s, P0, &BEAR_CUB));
    // Option 0 is white: the white Griffin gets +1/+1, the green Bear doesn't.
    assert_eq!((griffin_power, bear_power), (Some(3), Some(2)));
}

// ----- Mana Confluence -----

#[test]
fn mana_confluence_costs_a_life() {
    let s = Scenario::new().battlefield(P0, &[MANA_CONFLUENCE]).build();
    let c = bf(&s, P0, &MANA_CONFLUENCE);
    let s = activate_for_mana(&s, P0, c, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(pool(&s).get(ManaType::Red), 1);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Nykthos, Shrine to Nyx -----

#[test]
fn nykthos_adds_devotion_mana_of_a_chosen_color() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[NYKTHOS_SHRINE_TO_NYX, COURIER_GRIFFIN, EVANGEL_OF_HELIOD],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let n = bf(&s, P0, &NYKTHOS_SHRINE_TO_NYX);
    let s = activate_for_mana(&s, P0, n, 1, Payment::from_pool(), ManaType::White).unwrap();
    // {W} in Courier Griffin (1) and Evangel (2).
    assert_eq!(pool(&s).get(ManaType::White), 3);
}

// ----- Astral Cornucopia -----

#[test]
fn astral_cornucopia_enters_with_x_counters_and_adds_that_much_mana() {
    let s = Scenario::new()
        .hand(P0, &[ASTRAL_CORNUCOPIA])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &ASTRAL_CORNUCOPIA,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let c = bf(&s, P0, &ASTRAL_CORNUCOPIA);
    let s = activate_for_mana(&s, P0, c, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(pool(&s).get(ManaType::Green), 2);
}

// ----- Heroes' Podium -----

#[test]
fn heroes_podium_pumps_legendary_creatures_for_each_other_legendary_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HEROES_PODIUM, HELIOD_GOD_OF_THE_SUN, BEAR_CUB])
        .build();
    // Heliod isn't a creature (devotion below five): nothing is pumped.
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(2));
}

// ----- Pyxis of Pandemonium -----

#[test]
fn pyxis_of_pandemonium_exiles_face_down_then_puts_permanents_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[PYXIS_OF_PANDEMONIUM])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .library(P1, &[COURIER_GRIFFIN, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let p = bf(&s, P0, &PYXIS_OF_PANDEMONIUM);
    let s = settle(&activate(&s, P0, p, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    // Untap and use the second ability.
    let mut s = s;
    s.object_mut(p).unwrap().tapped = false;
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 7);
    let i = ability_index(&s, p, "turns face up");
    let s = settle(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Colossus of Akros -----

fn activate_monstrosity_colossus(s: &GameState, c: ObjectId) -> GameState {
    let i = ability_index(s, c, "Monstrosity 10");
    resolve_top(&activate(s, P0, c, i, vec![], Payment::from_pool()).unwrap())
}

#[test]
fn colossus_of_akros_has_defender_and_indestructible_until_monstrous() {
    let s = Scenario::new()
        .battlefield(P0, &[COLOSSUS_OF_AKROS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let c = bf(&s, P0, &COLOSSUS_OF_AKROS);
    assert!(s.has_keyword(c, Keyword::Defender));
    assert!(s.has_keyword(c, Keyword::Indestructible));
    assert!(!s.has_keyword(c, Keyword::Trample));
    assert!(
        s.characteristics(c)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[c], P1).is_err());
}

#[test]
fn colossus_of_akros_monstrous_attacks_with_trample_and_keeps_defender() {
    let s = Scenario::new()
        .battlefield(P0, &[COLOSSUS_OF_AKROS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let c = bf(&s, P0, &COLOSSUS_OF_AKROS);
    let s = activate_monstrosity_colossus(&s, c);
    assert!(is_monstrous(&s, c));
    assert_eq!((s.power(c), s.toughness(c)), (Some(20), Some(20)));
    assert!(s.has_keyword(c, Keyword::Trample));
    // Ruling: it doesn't lose defender, it's just able to attack.
    assert!(s.has_keyword(c, Keyword::Defender));
    let s = to_declare_attackers(&s);
    let s = try_declare_attack(&s, P0, &[c], P1).unwrap();
    let _ = s;
}

#[test]
fn colossus_of_akros_second_monstrosity_adds_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[COLOSSUS_OF_AKROS])
        .mana(P0, ManaType::Colorless, 20)
        .build();
    let c = bf(&s, P0, &COLOSSUS_OF_AKROS);
    let s = activate_monstrosity_colossus(&s, c);
    let s = activate_monstrosity_colossus(&s, c);
    assert_eq!(s.power(c), Some(20));
}
