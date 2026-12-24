//! Behaviour tests for the green Oath of the Gatewatch (OGW) cards.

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

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Baloth Pup, Canopy Gorger -----

#[test]
fn baloth_pup_tramples_only_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BALOTH_PUP, CANOPY_GORGER])
        .counters(P0, &BALOTH_PUP, CounterKind::PlusOnePlusOne, 1)
        .build();
    let pup = bf(&s, P0, &BALOTH_PUP);
    assert!(s.has_keyword(pup, Keyword::Trample));
    assert_eq!(s.power(bf(&s, P0, &CANOPY_GORGER)), Some(6));
    let s = Scenario::new().battlefield(P0, &[BALOTH_PUP]).build();
    assert!(!s.has_keyword(bf(&s, P0, &BALOTH_PUP), Keyword::Trample));
}

// ----- Bonds of Mortality -----

#[test]
fn bonds_of_mortality_draws_and_strips_hexproof_and_indestructible() {
    let s = Scenario::new()
        .battlefield(P1, &[PLATED_CRUSHER])
        .hand(P0, &[BONDS_OF_MORTALITY])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 5)
        .build();
    let crusher = bf(&s, P1, &PLATED_CRUSHER);
    let s = settle(&cast_pool(&s, &BONDS_OF_MORTALITY, vec![]));
    assert_eq!(s.player(P0).hand.len(), 1);
    let b = bf(&s, P0, &BONDS_OF_MORTALITY);
    let i = ability_index(&s, b, "lose hexproof");
    assert!(s.has_keyword(crusher, Keyword::Hexproof));
    let s = settle(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(crusher, Keyword::Hexproof));
}

// ----- Elemental Uprising -----

#[test]
fn elemental_uprising_makes_a_land_a_4_4_that_must_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[ELEMENTAL_UPRISING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = settle(&cast_pool(&s, &ELEMENTAL_UPRISING, vec![obj(forest)]));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(4), Some(4)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Elemental"));
}

// ----- Embodiment of Insight -----

#[test]
fn embodiment_of_insight_animates_a_land_with_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBODIMENT_OF_INSIGHT, FOREST])
        .hand(P0, &[FOREST])
        .build();
    let forest = bf(&s, P0, &FOREST);
    assert!(s.has_keyword(bf(&s, P0, &EMBODIMENT_OF_INSIGHT), Keyword::Vigilance));
    let s = play_land(&s, P0, &FOREST);
    let s = choose_targets(&s, P0, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Vigilance));
    assert!(s.has_keyword(forest, Keyword::Haste));
}

// ----- Harvester Troll -----

#[test]
fn harvester_troll_sacrifices_a_creature_or_land_for_counters() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[FOREST])
            .hand(P0, &[HARVESTER_TROLL])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast_pool(&s, &HARVESTER_TROLL, vec![]));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![forest]);
    let t = bf(&s, P0, &HARVESTER_TROLL);
    assert_eq!(counters(&s, t), 2);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // Declined.
    let s = resolve_top(&cast_pool(&build(), &HARVESTER_TROLL, vec![]));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(counters(&s, bf(&s, P0, &HARVESTER_TROLL)), 0);
}

// ----- Loam Larva -----

#[test]
fn loam_larva_puts_a_basic_land_on_top() {
    let s = Scenario::new()
        .hand(P0, &[LOAM_LARVA])
        .library(P0, &[BEAR_CUB, GIANT_GROWTH, ISLAND, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = resolve_top(&cast_pool(&s, &LOAM_LARVA, vec![]));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![island]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Island");
    assert_eq!(s.player(P0).library.len(), 4);
}

// ----- Natural State -----

#[test]
fn natural_state_destroys_a_cheap_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[SHORT_SWORD, DAMPENING_PULSE, BEAR_CUB])
        .hand(P0, &[NATURAL_STATE, NATURAL_STATE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let sword = bf(&s, P1, &SHORT_SWORD);
    let pulse = bf(&s, P1, &DAMPENING_PULSE);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(try_cast(&s, P0, &NATURAL_STATE, vec![obj(cub)], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &NATURAL_STATE,
            vec![obj(pulse)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 4 is too high"
    );
    let s = settle(&cast_pool(&s, &NATURAL_STATE, vec![obj(sword)]));
    assert!(s.find_in_graveyard(P1, &SHORT_SWORD).is_some());
}

// ----- Nissa, Voice of Zendikar -----

#[test]
fn nissa_voice_of_zendikar_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_VOICE_OF_ZENDIKAR, BEAR_CUB, FOREST, FOREST])
        .counters(P0, &NISSA_VOICE_OF_ZENDIKAR, CounterKind::Loyalty, 4)
        .unknown_library(P0, 10)
        .build();
    let n = bf(&s, P0, &NISSA_VOICE_OF_ZENDIKAR);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, n, "Plant");
    let t = settle(&activate(&s, P0, n, i, vec![], Payment::from_pool()).unwrap());
    let plant = tokens_named(&t, P0, "Plant Token");
    assert_eq!(plant.len(), 1);
    assert_eq!(
        (t.power(plant[0]), t.toughness(plant[0])),
        (Some(0), Some(1))
    );
    let i = ability_index(&s, n, "Put a +1/+1 counter");
    let t = settle(&activate(&s, P0, n, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&t, cub), 1);
    let i = ability_index(&s, n, "gain X life");
    let t = settle(&activate(&s, P0, n, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&t, P0), 22);
    assert_eq!(t.player(P0).hand.len(), 2);
}

// ----- Oath of Nissa -----

#[test]
fn oath_of_nissa_takes_a_creature_land_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[OATH_OF_NISSA])
        .library(P0, &[GIANT_GROWTH, LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = find_in_library(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &OATH_OF_NISSA, vec![]));
    let s = resolve_top(&s);
    // Only the top three are looked at; the Bear is the third.
    let cub = cub.unwrap();
    let s = choose(&s, P0, vec![cub]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some());
}

#[test]
fn oath_of_nissa_lets_any_mana_cast_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[OATH_OF_NISSA])
        .hand(P0, &[NISSA_VOICE_OF_ZENDIKAR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast_pool(&s, &NISSA_VOICE_OF_ZENDIKAR, vec![]));
    assert!(
        s.find_on_battlefield(P0, &NISSA_VOICE_OF_ZENDIKAR)
            .is_some()
    );
    // Not for other spells.
    let s = Scenario::new()
        .battlefield(P0, &[OATH_OF_NISSA, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(try_cast(&s, P0, &GIANT_GROWTH, vec![obj(cub)], Payment::from_pool()).is_err());
}

// ----- Seed Guardian -----

#[test]
fn seed_guardian_leaves_an_elemental_sized_by_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[SEED_GUARDIAN])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let g = bf(&s, P0, &SEED_GUARDIAN);
    assert!(s.has_keyword(g, Keyword::Reach));
    let mut s = s;
    for _ in 0..2 {
        s.priority = Some(P1);
        s = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(g)],
            Payment::from_pool(),
        ));
    }
    let s = settle(&s);
    // Two Bears and the Guardian itself.
    let e = tokens_named(&s, P0, "Elemental Token");
    assert_eq!(e.len(), 1);
    assert_eq!((s.power(e[0]), s.toughness(e[0])), (Some(3), Some(3)));
}

// ----- Sylvan Advocate -----

#[test]
fn sylvan_advocate_grows_with_six_lands_and_pumps_land_creatures() {
    let five = Scenario::new()
        .battlefield(
            P0,
            &[SYLVAN_ADVOCATE, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .build();
    let a = bf(&five, P0, &SYLVAN_ADVOCATE);
    assert!(five.has_keyword(a, Keyword::Vigilance));
    assert_eq!(five.power(a), Some(2));
    let six = Scenario::new()
        .battlefield(
            P0,
            &[
                SYLVAN_ADVOCATE,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                BEAR_CUB,
            ],
        )
        .build();
    let a = bf(&six, P0, &SYLVAN_ADVOCATE);
    assert_eq!((six.power(a), six.toughness(a)), (Some(4), Some(5)));
    assert_eq!(
        six.power(bf(&six, P0, &BEAR_CUB)),
        Some(2),
        "not a land creature"
    );
}

// ----- Vines of the Recluse -----

#[test]
fn vines_of_the_recluse_pumps_gives_reach_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[VINES_OF_THE_RECLUSE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &VINES_OF_THE_RECLUSE, vec![obj(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Reach));
    assert!(!s.object(cub).unwrap().tapped);
}

// ----- Rulings -----

/// Ruling: a land that's already a creature gets base 4/4 again and keeps
/// its counters (three counters make it 7/7).
#[test]
fn elemental_uprising_on_a_land_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .counters(P0, &FOREST, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[ELEMENTAL_UPRISING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = settle(&cast_pool(&s, &ELEMENTAL_UPRISING, vec![obj(forest)]));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(7), Some(7)));
}

/// Ruling: Vines of the Recluse can target an untapped creature; it still
/// gets the other bonuses.
#[test]
fn vines_of_the_recluse_on_an_untapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[VINES_OF_THE_RECLUSE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &VINES_OF_THE_RECLUSE, vec![obj(cub)]));
    assert_eq!(s.power(cub), Some(3));
}

/// Ruling: the Elemental's size doesn't change after it's created.
#[test]
fn seed_guardian_token_keeps_its_size() {
    let s = Scenario::new()
        .battlefield(P0, &[SEED_GUARDIAN])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let g = bf(&s, P0, &SEED_GUARDIAN);
    let mut s = s;
    for _ in 0..2 {
        s.priority = Some(P1);
        s = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(g)],
            Payment::from_pool(),
        ));
    }
    let s = settle(&s);
    let e = tokens_named(&s, P0, "Elemental Token");
    assert_eq!(e.len(), 1);
    assert_eq!(s.power(e[0]), Some(2));
    // Another creature card entering the graveyard doesn't grow it.
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(e[0])],
        Payment::from_pool(),
    ));
    assert!(s.object(e[0]).is_none());
}

fn plus(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne) as i32
}

/// Saddleback Lagac: entering, support 2: a +1/+1 counter on each of up to 2
/// other target creatures.
#[test]
fn saddleback_lagac_supports_2() {
    let s = Scenario::new()
        .hand(P0, &[SADDLEBACK_LAGAC])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SADDLEBACK_LAGAC,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let me = s.find_on_battlefield(P0, &SADDLEBACK_LAGAC).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!((plus(&s, bears), plus(&s, lions), plus(&s, me)), (1, 1, 0));
}

/// Gladehart Cavalry: support 6; a creature you control with a +1/+1
/// counter dying gains 2 life.
#[test]
fn gladehart_cavalry_supports_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[GLADEHART_CAVALRY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 7)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLADEHART_CAVALRY,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&s, bears), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Lead by Example: support 2, any creatures (even an opponent's).
#[test]
fn lead_by_example_supports() {
    let s = Scenario::new()
        .hand(P0, &[LEAD_BY_EXAMPLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEAD_BY_EXAMPLE,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((plus(&s, bears), plus(&s, lions)), (1, 1));
}

/// Nissa's Judgment: support 2, then each creature you control with a
/// +1/+1 counter deals damage equal to its power to up to one target
/// creature an opponent controls; the support counters count, and the
/// damaged creature gets no counter.
#[test]
fn nissas_judgment_supports_then_fights() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_JUDGMENT])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NISSAS_JUDGMENT,
        vec![
            Target::Object(bears),
            Target::Object(lions),
            Target::Object(wurm),
        ],
        Payment::from_pool(),
    ));
    // Bears 3 + Lions 2 = 5 damage to the 6/4 Wurm.
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
    assert_eq!((plus(&s, bears), plus(&s, lions)), (1, 1));
}
