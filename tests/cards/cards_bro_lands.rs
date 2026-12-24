//! Behaviour tests for The Brothers' War (BRO) lands, each checked against
//! its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

// ----- Argoth, Sanctum of Nature -------------------------------------------

#[test]
fn argoth_enters_tapped_without_a_legendary_green_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ARGOTH_SANCTUM_OF_NATURE])
        .build();
    let s = play_land(&s, P0, &ARGOTH_SANCTUM_OF_NATURE);
    let argoth = s
        .find_on_battlefield(P0, &ARGOTH_SANCTUM_OF_NATURE)
        .unwrap();
    assert!(s.object(argoth).unwrap().tapped);
}

#[test]
fn argoth_enters_untapped_with_a_legendary_green_creature_and_taps_for_green() {
    let s = Scenario::new()
        .battlefield(P0, &[TITANIA_VOICE_OF_GAEA])
        .hand(P0, &[ARGOTH_SANCTUM_OF_NATURE])
        .build();
    let s = play_land(&s, P0, &ARGOTH_SANCTUM_OF_NATURE);
    let argoth = s
        .find_on_battlefield(P0, &ARGOTH_SANCTUM_OF_NATURE)
        .unwrap();
    assert!(!s.object(argoth).unwrap().tapped);
    let s = activate_for_mana(&s, P0, argoth, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn argoth_makes_a_bear_then_mills_three_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[ARGOTH_SANCTUM_OF_NATURE])
        .library(P0, &[BEAR_CUB, GIANT_GROWTH, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let argoth = s
        .find_on_battlefield(P0, &ARGOTH_SANCTUM_OF_NATURE)
        .unwrap();
    let index = ability_index(&s, argoth, "Create a 2/2");
    let s = activate(&s, P0, argoth, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let bears = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&token_ids::BEAR_2_2_GREEN))
        .count();
    assert_eq!(bears, 1);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn argoth_cannot_make_a_bear_at_instant_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[ARGOTH_SANCTUM_OF_NATURE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let argoth = s
        .find_on_battlefield(P0, &ARGOTH_SANCTUM_OF_NATURE)
        .unwrap();
    let index = ability_index(&s, argoth, "Create a 2/2");
    assert!(activate(&s, P0, argoth, index, vec![], Payment::from_pool()).is_err());
}

// ----- Blast Zone ------------------------------------------------------------

fn charge() -> CounterKind {
    CounterKind::Named("charge".into())
}

#[test]
fn blast_zone_enters_with_a_charge_counter_and_taps_for_colorless() {
    let s = Scenario::new().hand(P0, &[BLAST_ZONE]).build();
    let s = play_land(&s, P0, &BLAST_ZONE);
    let zone = s.find_on_battlefield(P0, &BLAST_ZONE).unwrap();
    assert_eq!(s.object(zone).unwrap().counter(&charge()), 1);
    let s = activate(&s, P0, zone, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

#[test]
fn blast_zone_puts_x_charge_counters_for_x_x() {
    let s = Scenario::new()
        .battlefield(P0, &[BLAST_ZONE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let zone = s.find_on_battlefield(P0, &BLAST_ZONE).unwrap();
    let index = ability_index(&s, zone, "Put X charge counters");
    let s = resolve_top(&activate_x(&s, P0, zone, index, vec![], Payment::from_pool(), 2).unwrap());
    assert_eq!(s.object(zone).unwrap().counter(&charge()), 2);
    assert!(s.object(zone).unwrap().tapped);
}

/// Destroys each nonland permanent with mana value equal to the counters
/// (both players'), and no land.
#[test]
fn blast_zone_destroys_nonland_permanents_with_mana_value_equal_to_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BLAST_ZONE, BEAR_CUB, FOREST])
        .battlefield(P1, &[RATCHET_BOMB, SERRA_ANGEL, BEAR_CUB])
        .counters(P0, &BLAST_ZONE, charge(), 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let zone = s.find_on_battlefield(P0, &BLAST_ZONE).unwrap();
    assert_eq!(s.object(zone).unwrap().counter(&charge()), 2);
    let index = ability_index(&s, zone, "Destroy each nonland");
    let s = resolve_top(&activate(&s, P0, zone, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &RATCHET_BOMB).is_none());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "mana value 5"
    );
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "lands stay");
    assert!(s.find_in_graveyard(P0, &BLAST_ZONE).is_some(), "sacrificed");
}

// ----- Fortified Beachhead ---------------------------------------------------

#[test]
fn fortified_beachhead_enters_tapped_without_a_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FORTIFIED_BEACHHEAD])
        .build();
    let s = play_land(&s, P0, &FORTIFIED_BEACHHEAD);
    let land = s.find_on_battlefield(P0, &FORTIFIED_BEACHHEAD).unwrap();
    assert!(s.object(land).unwrap().tapped);
}

#[test]
fn fortified_beachhead_enters_untapped_with_a_soldier_you_control_or_reveal() {
    let controls = Scenario::new()
        .battlefield(P0, &[TOMAKUL_HONOR_GUARD])
        .hand(P0, &[FORTIFIED_BEACHHEAD])
        .build();
    let s = play_land(&controls, P0, &FORTIFIED_BEACHHEAD);
    // Controlling a Soldier is enough: no choice, untapped.
    let land = s.find_on_battlefield(P0, &FORTIFIED_BEACHHEAD).unwrap();
    assert!(!s.object(land).unwrap().tapped);

    let reveals = Scenario::new()
        .hand(P0, &[FORTIFIED_BEACHHEAD, TOMAKUL_HONOR_GUARD])
        .build();
    let s = play_land(&reveals, P0, &FORTIFIED_BEACHHEAD);
    let entering = enter_choice_for(&s, &FORTIFIED_BEACHHEAD);
    let revealed = option(&s, P0, 1);
    assert!(!revealed.object(entering).unwrap().tapped);
    let declined = option(&s, P0, 0);
    assert!(declined.object(entering).unwrap().tapped);
}

#[test]
fn fortified_beachhead_taps_for_white_or_blue_and_pumps_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[FORTIFIED_BEACHHEAD, TOMAKUL_HONOR_GUARD, BEAR_CUB])
        .battlefield(P1, &[TOMAKUL_HONOR_GUARD])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let land = s.find_on_battlefield(P0, &FORTIFIED_BEACHHEAD).unwrap();
    let w = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::White).unwrap();
    assert_eq!(w.player(P0).mana_pool.get(ManaType::White), 1);
    let u = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(u.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::Red).is_err());

    let index = ability_index(&s, land, "Soldiers you control get");
    let s = resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    let guard = s.find_on_battlefield(P0, &TOMAKUL_HONOR_GUARD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &TOMAKUL_HONOR_GUARD).unwrap();
    assert_eq!((s.power(guard), s.toughness(guard)), (Some(4), Some(2)));
    assert_eq!(s.power(bear), Some(2), "not a Soldier");
    assert_eq!(s.power(theirs), Some(3), "not yours");
}

// ----- Hall of Tagsin --------------------------------------------------------

#[test]
fn hall_of_tagsin_makes_colorless_any_color_or_a_powerstone() {
    let s = Scenario::new()
        .battlefield(P0, &[HALL_OF_TAGSIN])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let hall = s.find_on_battlefield(P0, &HALL_OF_TAGSIN).unwrap();
    let c = activate(&s, P0, hall, 0, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 5);
    // {1}, {T}: one mana of any color.
    let u = activate_for_mana(&s, P0, hall, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(u.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(u.player(P0).mana_pool.get(ManaType::Colorless), 3);
    // {4}, {T}: a tapped Powerstone.
    let index = ability_index(&s, hall, "Create a tapped Powerstone");
    let p = resolve_top(&activate(&s, P0, hall, index, vec![], Payment::from_pool()).unwrap());
    let stone = p.find_on_battlefield_named(P0, "Powerstone Token").unwrap();
    assert!(p.object(stone).unwrap().tapped);
}

// ----- Mishra's Foundry ------------------------------------------------------

/// {2}: becomes a 2/2 Assembly-Worker artifact creature; {1}, {T}: target
/// attacking Assembly-Worker gets +2/+2.
#[test]
fn mishras_foundry_animates_and_pumps_an_attacking_assembly_worker() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MISHRAS_FOUNDRY, MISHRAS_FOUNDRY, FOREST, FOREST, FOREST],
        )
        .build();
    let foundries = s.find_all_on_battlefield(P0, &MISHRAS_FOUNDRY);
    let (a, b) = (foundries[0], foundries[1]);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let animate = ability_index(&s, a, "becomes a 2/2");
    let pump = ability_index(&s, b, "Target attacking Assembly-Worker");
    // Not attacking yet: not a legal target.
    assert!(
        activate(
            &s,
            P0,
            b,
            pump,
            vec![Target::Object(a)],
            Payment::tap(&forests[2..3])
        )
        .is_err()
    );
    let s =
        resolve_top(&activate(&s, P0, a, animate, vec![], Payment::tap(&forests[0..2])).unwrap());
    let c = s.characteristics(a).unwrap();
    assert!(c.has_type(CardType::Land) && c.has_type(CardType::Artifact));
    assert!(c.has_type(CardType::Creature) && c.has_subtype("Assembly-Worker"));
    assert_eq!((s.power(a), s.toughness(a)), (Some(2), Some(2)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[a], P1);
    // A non-Assembly-Worker isn't a legal target.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            b,
            pump,
            vec![Target::Object(a)],
            Payment::tap(&forests[2..3]),
        )
        .unwrap(),
    );
    assert_eq!((s.power(a), s.toughness(a)), (Some(4), Some(4)));
}

// ----- Tocasia's Dig Site ----------------------------------------------------

#[test]
fn tocasias_dig_site_taps_for_colorless_and_surveils_one() {
    let s = Scenario::new()
        .battlefield(P0, &[TOCASIAS_DIG_SITE])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let site = s.find_on_battlefield(P0, &TOCASIAS_DIG_SITE).unwrap();
    let c = activate(&s, P0, site, 0, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 4);
    let index = ability_index(&s, site, "Surveil 1");
    let s = resolve_top(&activate(&s, P0, site, index, vec![], Payment::from_pool()).unwrap());
    let top = *s.player(P0).library.first().unwrap();
    // Put it into the graveyard.
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}
