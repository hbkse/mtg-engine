//! Behaviour tests for the Zendikar (ZEN) lands: each test plays or activates
//! the land and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}
/// The five Refuges and Kabira Crossroads: enter tapped, gain life, tap for
/// their colors.
#[test]
fn refuges_enter_tapped_gain_life_and_make_two_colors() {
    for (land, a, b) in [
        (AKOUM_REFUGE, ManaType::Black, ManaType::Red),
        (GRAYPELT_REFUGE, ManaType::Green, ManaType::White),
        (JWAR_ISLE_REFUGE, ManaType::Blue, ManaType::Black),
        (KAZANDU_REFUGE, ManaType::Red, ManaType::Green),
        (SEJIRI_REFUGE, ManaType::White, ManaType::Blue),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let s = resolve_top(&s);
        let id = bf(&s, P0, &land);
        assert!(s.object(id).unwrap().tapped, "enters tapped");
        assert_eq!(s.player(P0).life, 21);
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .build();
        let id = bf(&s, P0, &land);
        let i = s
            .abilities_of(id)
            .iter()
            .position(|x| matches!(x, Ability::Activated(_)))
            .unwrap();
        for colour in [a, b] {
            let t = activate_for_mana(&s, P0, id, i, Payment::default(), colour).unwrap();
            assert_eq!(t.player(P0).mana_pool.get(colour), 1);
        }
    }
    let s = Scenario::new().hand(P0, &[KABIRA_CROSSROADS]).build();
    let s = play_land(&s, P0, &KABIRA_CROSSROADS);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(s.object(bf(&s, P0, &KABIRA_CROSSROADS)).unwrap().tapped);
}

/// Crypt of Agadeem: {T}: {B}; {2}, {T}: {B} for each black creature card in
/// your graveyard.
#[test]
fn crypt_of_agadeem_counts_black_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPT_OF_AGADEEM])
        .graveyard(
            P0,
            &[
                VAMPIRE_NIGHTHAWK,
                DOOM_BLADE,
                GRIZZLY_BEARS,
                VAMPIRE_NIGHTHAWK,
            ],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let crypt = bf(&s, P0, &CRYPT_OF_AGADEEM);
    let actives: Vec<usize> = s
        .abilities_of(crypt)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .collect();
    let t = activate_for_mana(
        &s,
        P0,
        crypt,
        actives[1],
        Payment::from_pool(),
        ManaType::Black,
    )
    .unwrap();
    assert_eq!(
        t.player(P0).mana_pool.get(ManaType::Black),
        2,
        "two black creature cards"
    );
    let t = activate_for_mana(
        &s,
        P0,
        crypt,
        actives[0],
        Payment::default(),
        ManaType::Black,
    )
    .unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// Emeria, the Sky Ruin: at your upkeep with seven or more Plains, you may
/// return a creature card from your graveyard to the battlefield.
#[test]
fn emeria_the_sky_ruin_reanimates_with_seven_plains() {
    let setup = |plains: usize| {
        let mut lands = vec![EMERIA_THE_SKY_RUIN];
        lands.extend(vec![PLAINS; plains]);
        Scenario::new()
            .step(Step::Untap)
            .battlefield(P0, &lands)
            .graveyard(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 6])
            .library(P1, &[FOREST; 6])
            .build()
    };
    // Emeria isn't a Plains: six Plains aren't enough.
    let s = setup(6);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let s = setup(7);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Magosi, the Waterveil: {U}, {T}: an eon counter and skip your next turn;
/// {T}, remove an eon counter, return it to hand: an extra turn.
#[test]
fn magosi_the_waterveil_skips_and_takes_extra_turns() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGOSI_THE_WATERVEIL])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 10])
        .library(P1, &[FOREST; 10])
        .build();
    let magosi = bf(&s, P0, &MAGOSI_THE_WATERVEIL);
    let i = ability_index(&s, magosi, "Skip your next turn");
    let s = resolve_top(&activate(&s, P0, magosi, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(magosi)
            .unwrap()
            .counters
            .get(&CounterKind::Named("eon".into()))
            .copied(),
        Some(1)
    );
    let s = advance_until(&s, |s| s.turn.number >= 3);
    assert_eq!(s.turn.active_player, P1, "P0's next turn was skipped");

    let s = Scenario::new()
        .battlefield(P0, &[MAGOSI_THE_WATERVEIL])
        .counters(
            P0,
            &MAGOSI_THE_WATERVEIL,
            CounterKind::Named("eon".into()),
            1,
        )
        .library(P0, &[FOREST; 10])
        .library(P1, &[FOREST; 10])
        .build();
    let magosi = bf(&s, P0, &MAGOSI_THE_WATERVEIL);
    let i = ability_index(&s, magosi, "extra turn");
    let s = resolve_top(&activate(&s, P0, magosi, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand(P0, &MAGOSI_THE_WATERVEIL).is_some());
    let s = advance_until(&s, |s| s.turn.number >= 2);
    assert_eq!(s.turn.active_player, P0, "an extra turn");

    // No eon counter: the extra-turn ability can't be activated.
    let s = Scenario::new()
        .battlefield(P0, &[MAGOSI_THE_WATERVEIL])
        .build();
    let magosi = bf(&s, P0, &MAGOSI_THE_WATERVEIL);
    let i = ability_index(&s, magosi, "extra turn");
    assert!(activate(&s, P0, magosi, i, vec![], Payment::default()).is_err());
}

/// The fetchlands: pay 1 life and sacrifice to find a land with one of two
/// subtypes (dual lands count, other types don't).
#[test]
fn fetchlands_find_the_right_land_types() {
    for (fetch, right, wrong, dual) in [
        (MARSH_FLATS, SWAMP, ISLAND, SCRUBLAND),
        (MISTY_RAINFOREST, FOREST, SWAMP, TROPICAL_ISLAND),
        (SCALDING_TARN, MOUNTAIN, FOREST, VOLCANIC_ISLAND),
        (VERDANT_CATACOMBS, SWAMP, ISLAND, BAYOU),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&fetch))
            .library(P0, &[right.clone(), wrong.clone(), dual.clone(), FOREST])
            .build();
        let id = bf(&s, P0, &fetch);
        let right_id = find_in_library(&s, P0, &right).unwrap();
        let wrong_id = find_in_library(&s, P0, &wrong).unwrap();
        let dual_id = find_in_library(&s, P0, &dual).unwrap();
        let i = ability_index(&s, id, "Search");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
        assert_eq!(s.player(P0).life, 19);
        assert!(s.find_in_graveyard(P0, &fetch).is_some());
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = s.pending.clone()
        else {
            panic!("expected the search, got {:?}", s.pending);
        };
        assert!(candidates.contains(&right_id));
        assert!(
            candidates.contains(&dual_id),
            "{fetch}: dual land types count"
        );
        assert!(!candidates.contains(&wrong_id));
        let s = choose(&s, P0, vec![right_id]);
        assert!(s.find_on_battlefield(P0, &right).is_some());
    }
}

/// Oran-Rief, the Vastwood: {T}: a +1/+1 counter on each green creature that
/// entered this turn (any controller's).
#[test]
fn oran_rief_boosts_green_creatures_that_just_entered() {
    let s = Scenario::new()
        .battlefield(P0, &[ORAN_RIEF_THE_VASTWOOD, LLANOWAR_ELVES])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let oran = bf(&s, P0, &ORAN_RIEF_THE_VASTWOOD);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, oran, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, oran, i, vec![], Payment::default()).unwrap());
    let counters = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(bears), 1);
    assert_eq!(counters(giant), 0, "not green");
    assert_eq!(counters(elves), 0, "didn't enter this turn");
}

/// Piranha Marsh: enters tapped; target player loses 1 life.
#[test]
fn piranha_marsh_drains_a_player() {
    let s = Scenario::new().hand(P0, &[PIRANHA_MARSH]).build();
    let s = play_land(&s, P0, &PIRANHA_MARSH);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(bf(&s, P0, &PIRANHA_MARSH)).unwrap().tapped);
}

/// Soaring Seacliff, Teetering Peaks and Turntimber Grove: enter tapped and
/// give a target creature a boost until end of turn.
#[test]
fn the_boost_lands_help_a_creature() {
    for (land, expected_power, expected_toughness, flying) in [
        (SOARING_SEACLIFF, 2, 2, true),
        (TEETERING_PEAKS, 4, 2, false),
        (TURNTIMBER_GROVE, 3, 3, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = play_land(&s, P0, &land);
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = resolve_top(&s);
        assert_eq!(
            (s.power(bears), s.toughness(bears)),
            (Some(expected_power), Some(expected_toughness)),
            "{land}"
        );
        assert_eq!(s.has_keyword(bears, Keyword::Flying), flying);
        assert!(s.object(bf(&s, P0, &land)).unwrap().tapped);
    }
}

/// Valakut, the Molten Pinnacle: when a Mountain enters and you control at least
/// five other Mountains, you may deal 3 damage to any target.
#[test]
fn valakut_needs_five_other_mountains() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VALAKUT_THE_MOLTEN_PINNACLE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P1).life, 17);

    // Only four other Mountains: no trigger.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VALAKUT_THE_MOLTEN_PINNACLE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &MOUNTAIN);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Rulings -----------------------------------------------------------------

/// Magosi, the Waterveil (ruling): activating both abilities in one turn
/// cancels out: the turn skipped is the next one P0 would take, the extra
/// turn.
#[test]
fn zla_magosi_skip_and_extra_turn_cancel_out() {
    let eon = CounterKind::Named("eon".into());
    let s = Scenario::new()
        .battlefield(P0, &[MAGOSI_THE_WATERVEIL, MAGOSI_THE_WATERVEIL])
        .counters(P0, &MAGOSI_THE_WATERVEIL, eon.clone(), 1)
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 10])
        .library(P1, &[FOREST; 10])
        .build();
    let magosis: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Magosi, the Waterveil")
        .map(|o| o.id)
        .collect();
    let with = *magosis
        .iter()
        .find(|m| s.object(**m).unwrap().counter(&eon) == 1)
        .unwrap();
    let without = *magosis.iter().find(|m| **m != with).unwrap();
    let extra = ability_index(&s, with, "extra turn");
    let s = resolve_top(&activate(&s, P0, with, extra, vec![], Payment::default()).unwrap());
    let skip = ability_index(&s, without, "Skip your next turn");
    let s = resolve_top(&activate(&s, P0, without, skip, vec![], Payment::from_pool()).unwrap());
    let t = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(t.turn.active_player, P1, "the extra turn was skipped");
    let t = advance_until(&t, |s| s.turn.number == 3);
    assert_eq!(t.turn.active_player, P0, "P0's own turn still comes");
}

/// Valakut, the Molten Pinnacle (ruling): six Mountains entering at once each
/// see the other five, so it triggers six times.
#[test]
fn zla_valakut_sees_mountains_entering_together() {
    let drop_all = CardDefinition::sorcery(OracleId::new("test-drop-all"), "Drop All", "{0}")
        .spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_hand().you_own().subtype("Mountain"),
            )),
        );
    let s = Scenario::new()
        .battlefield(P0, &[VALAKUT_THE_MOLTEN_PINNACLE])
        .hand(P0, &[MOUNTAIN; 6])
        .card_in_hand(P0, drop_all)
        .build();
    let card = s.find_in_hand_named(P0, "Drop All").unwrap();
    let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let mut triggers = 0;
    for _ in 0..12 {
        match s.pending.clone() {
            Some(Decision::TriggerTargets { player, .. }) => {
                triggers += 1;
                s = choose_targets(&s, player, vec![Target::Player(P1)]);
            }
            _ => break,
        }
    }
    assert_eq!(triggers, 6);
}
