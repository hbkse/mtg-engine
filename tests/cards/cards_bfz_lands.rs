//! Behaviour tests for the Battle for Zendikar (BFZ) lands.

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

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn is_tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

/// Activates the first activated ability whose text contains `fragment`,
/// with the land's own cost paid by tapping it.
fn use_land(
    s: &GameState,
    land: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, land, fragment);
    activate(s, P0, land, i, targets, Payment::from_pool())
}

// ----- Battle lands -----

#[test]
fn battle_lands_enter_tapped_unless_you_control_two_basic_lands() {
    for (card, subtypes) in [
        (CANOPY_VISTA, ["Forest", "Plains"]),
        (CINDER_GLADE, ["Mountain", "Forest"]),
        (PRAIRIE_STREAM, ["Plains", "Island"]),
        (SMOLDERING_MARSH, ["Swamp", "Mountain"]),
        (SUNKEN_HOLLOW, ["Island", "Swamp"]),
    ] {
        let none = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let none = play_land(&none, P0, &card);
        assert!(is_tapped(&none, bf(&none, P0, &card)), "no basics");
        let one = Scenario::new()
            .battlefield(P0, &[FOREST])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let one = play_land(&one, P0, &card);
        assert!(is_tapped(&one, bf(&one, P0, &card)), "one basic");
        let two = Scenario::new()
            .battlefield(P0, &[FOREST, ISLAND])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let two = play_land(&two, P0, &card);
        let id = bf(&two, P0, &card);
        assert!(!is_tapped(&two, id), "two basics");
        let c = two.characteristics(id).unwrap();
        for t in subtypes {
            assert!(c.has_subtype(t));
        }
    }
}

// ----- Blighted lands -----

#[test]
fn blighted_cataract_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTED_CATARACT])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 5)
        .build();
    let l = bf(&s, P0, &BLIGHTED_CATARACT);
    let s = settle(&use_land(&s, l, "Draw two", vec![]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &BLIGHTED_CATARACT).is_some());
}

#[test]
fn blighted_fen_makes_the_opponent_sacrifice_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTED_FEN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let l = bf(&s, P0, &BLIGHTED_FEN);
    let s = settle(&use_land(&s, l, "sacrifices a creature", vec![Target::Player(P1)]).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn blighted_gorge_deals_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTED_GORGE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let l = bf(&s, P0, &BLIGHTED_GORGE);
    let s = settle(&use_land(&s, l, "2 damage", vec![Target::Player(P1)]).unwrap());
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn blighted_steppe_gains_two_per_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTED_STEPPE, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let l = bf(&s, P0, &BLIGHTED_STEPPE);
    let s = settle(&use_land(&s, l, "gain 2 life", vec![]).unwrap());
    assert_eq!(life(&s, P0), 24);
}

#[test]
fn blighted_woodland_fetches_two_basics_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTED_WOODLAND])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let f = find_in_library(&s, P0, &FOREST).unwrap();
    let i = find_in_library(&s, P0, &ISLAND).unwrap();
    let l = bf(&s, P0, &BLIGHTED_WOODLAND);
    let s = resolve_top(&use_land(&s, l, "up to two basic", vec![]).unwrap());
    let s = choose(&s, P0, vec![f, i]);
    assert!(is_tapped(&s, bf(&s, P0, &FOREST)) && is_tapped(&s, bf(&s, P0, &ISLAND)));
}

// ----- Ally Encampment -----

#[test]
fn ally_encampment_mana_is_for_ally_spells_and_it_can_bounce_an_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[ALLY_ENCAMPMENT, EXPEDITION_ENVOY])
        .hand(P0, &[EXPEDITION_ENVOY, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = bf(&s, P0, &ALLY_ENCAMPMENT);
    let pay = |color| Payment {
        mana_sources: vec![ManaSource::new(land, 1, Some(color))],
        ..Payment::default()
    };
    // Any color, for an Ally spell.
    let t = settle(&cast(
        &s,
        P0,
        &EXPEDITION_ENVOY,
        vec![],
        pay(ManaType::White),
    ));
    assert_eq!(
        t.permanents()
            .filter(|o| o.card.name == "Expedition Envoy")
            .count(),
        2
    );
    // Not for a Bear.
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], pay(ManaType::Green)).is_err());
    // Bounce an Ally.
    let envoy = bf(&s, P0, &EXPEDITION_ENVOY);
    let t = settle(&use_land(&s, land, "Return target Ally", vec![obj(envoy)]).unwrap());
    assert!(t.find_in_hand(P0, &EXPEDITION_ENVOY).is_some());
    assert!(t.find_in_graveyard(P0, &ALLY_ENCAMPMENT).is_some());
}

// ----- Tapped lands with enters triggers -----

#[test]
fn fertile_thicket_puts_a_basic_land_on_top() {
    let s = Scenario::new()
        .hand(P0, &[FERTILE_THICKET])
        .library(
            P0,
            &[
                BEAR_CUB,
                FOREST,
                GIANT_GROWTH,
                LIGHTNING_BOLT,
                ISLAND,
                MOUNTAIN,
            ],
        )
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = play_land(&s, P0, &FERTILE_THICKET);
    assert!(is_tapped(&s, bf(&s, P0, &FERTILE_THICKET)));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![forest]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        _ => s,
    };
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Forest");
    // It was revealed (701.20a).
    assert!(s.knows(top, P1));
    assert!(!s.knows(s.player(P0).library[2], P1));
}

#[test]
fn looming_spires_and_sandstone_bridge_pump_a_creature() {
    for (land, keyword) in [
        (LOOMING_SPIRES, Keyword::FirstStrike),
        (SANDSTONE_BRIDGE, Keyword::Vigilance),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let cub = bf(&s, P0, &BEAR_CUB);
        let s = play_land(&s, P0, &land);
        assert!(is_tapped(&s, bf(&s, P0, &land)));
        let s = choose_targets(&s, P0, vec![obj(cub)]);
        let s = settle(&s);
        assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
        assert!(s.has_keyword(cub, keyword));
    }
}

#[test]
fn skyline_cascade_keeps_an_opposing_creature_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[SKYLINE_CASCADE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = play_land(&s, P0, &SKYLINE_CASCADE);
    let s = settle(&choose_targets(&s, P0, vec![obj(cub)]));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(is_tapped(&s, cub));
}

#[test]
fn mortuary_mire_puts_a_creature_card_on_top_of_the_library() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[MORTUARY_MIRE])
        .unknown_library(P0, 5)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = play_land(&s, P0, &MORTUARY_MIRE);
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Bear Cub");
}

// ----- Manlands -----

#[test]
fn lumbering_falls_becomes_a_hexproof_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMBERING_FALLS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let l = bf(&s, P0, &LUMBERING_FALLS);
    let s = settle(&use_land(&s, l, "becomes a 3/3", vec![]).unwrap());
    assert_eq!((s.power(l), s.toughness(l)), (Some(3), Some(3)));
    assert!(s.has_keyword(l, Keyword::Hexproof));
    assert!(
        s.characteristics(l)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
}

#[test]
fn shambling_vent_becomes_a_lifelink_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAMBLING_VENT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let l = bf(&s, P0, &SHAMBLING_VENT);
    let s = settle(&use_land(&s, l, "becomes a 2/3", vec![]).unwrap());
    assert_eq!((s.power(l), s.toughness(l)), (Some(2), Some(3)));
    assert!(s.has_keyword(l, Keyword::Lifelink));
}

// ----- Sanctum of Ugin, Shrine of the Forsaken Gods, Spawning Bed -----

#[test]
fn sanctum_of_ugin_fetches_a_colorless_creature_after_a_big_colorless_spell() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SANCTUM_OF_UGIN])
            .hand(P0, &[ELDRAZI_DEVASTATOR, BEAR_CUB])
            .library(P0, &[BEAR_CUB, KOZILEKS_CHANNELER])
            .mana(P0, ManaType::Colorless, 8)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let k = find_in_library(&s, P0, &KOZILEKS_CHANNELER).unwrap();
    let land = bf(&s, P0, &SANCTUM_OF_UGIN);
    let s = cast_pool_p0(&s, &ELDRAZI_DEVASTATOR);
    let s = resolve_top(&s); // the trigger
    let s = choose(&s, P0, vec![land]);
    let s = choose(&s, P0, vec![k]);
    assert!(s.find_in_hand(P0, &KOZILEKS_CHANNELER).is_some());
    assert!(s.find_in_graveyard(P0, &SANCTUM_OF_UGIN).is_some());
    // Declining keeps the land.
    let s = build();
    let s = cast_pool_p0(&s, &ELDRAZI_DEVASTATOR);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &SANCTUM_OF_UGIN).is_some());
    // A green spell doesn't trigger it.
    let s = build();
    let s = cast_pool_p0(&s, &BEAR_CUB);
    assert_eq!(s.stack.len(), 1);
}

fn cast_pool_p0(s: &GameState, card: &OracleId) -> GameState {
    cast(s, P0, card, vec![], Payment::from_pool())
}

#[test]
fn shrine_of_the_forsaken_gods_adds_two_only_with_seven_lands_and_only_for_colorless_spells() {
    let six = Scenario::new()
        .battlefield(
            P0,
            &[
                SHRINE_OF_THE_FORSAKEN_GODS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .build();
    let shrine = bf(&six, P0, &SHRINE_OF_THE_FORSAKEN_GODS);
    let tap_second = |s: &GameState| {
        let i = s
            .abilities_of(shrine)
            .iter()
            .enumerate()
            .filter(|(_, a)| matches!(a, Ability::Activated(_)))
            .map(|(i, _)| i)
            .nth(1)
            .unwrap();
        apply(
            s,
            GameAction::activate(P0, shrine, i).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(tap_second(&six).is_err(), "six lands");
    let seven = Scenario::new()
        .battlefield(
            P0,
            &[
                SHRINE_OF_THE_FORSAKEN_GODS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[KOZILEKS_CHANNELER, BEAR_CUB])
        .build();
    let t = tap_second(&seven).unwrap();
    assert_eq!(t.player(P0).mana_pool.total(), 2);
    // Only for colorless spells: a 2-mana green creature can't use it.
    assert!(try_cast(&t, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

#[test]
fn spawning_bed_makes_three_scions() {
    let s = Scenario::new()
        .battlefield(P0, &[SPAWNING_BED])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let l = bf(&s, P0, &SPAWNING_BED);
    let s = settle(&use_land(&s, l, "Eldrazi Scion", vec![]).unwrap());
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0
                && o.card.is_token
                && o.card.name == "Eldrazi Scion Token")
            .count(),
        3
    );
}

/// Corrupted Crossroads: {T}, Pay 1 life: any color, spent only on a spell
/// with devoid.
#[test]
fn corrupted_crossroads_mana_casts_only_devoid_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CORRUPTED_CROSSROADS])
        .hand(P0, &[CULLING_DRONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield(P0, &CORRUPTED_CROSSROADS).unwrap();
    let black = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(black.player(P0).life, 19);
    assert!(try_cast(&black, P0, &CULLING_DRONE, vec![], Payment::from_pool()).is_ok());
    let green = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::Green).unwrap();
    assert!(try_cast(&green, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}
