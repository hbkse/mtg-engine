//! Behaviour tests for the red Apocalypse (APC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pays from the pool, kicked with the kickers at these positions.
fn costs_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn costs_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    let c = s.characteristics(id).unwrap();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// Rakavolver: {1}{W} two counters and the life gain, {U} one and flying.
#[test]
fn costs_rakavolver_kickers() {
    let run = |kickers: &[usize]| {
        let s = Scenario::new()
            .hand(P0, &[RAKAVOLVER])
            .mana(P0, ManaType::Red, 4)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &RAKAVOLVER, vec![], costs_kick(kickers)));
        let id = s.find_on_battlefield(P0, &RAKAVOLVER).unwrap();
        let gains = s
            .characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .filter(|a| matches!(a, Ability::Triggered(_)))
            .count();
        (
            costs_pt(&s, id).0,
            gains,
            s.has_keyword(id, Keyword::Flying),
        )
    };
    assert_eq!(run(&[]), (2, 0, false));
    assert_eq!(run(&[0]), (4, 1, false));
    assert_eq!(run(&[1]), (3, 0, true));
    assert_eq!(run(&[0, 1]), (5, 1, true));
}

/// Illuminate: X damage to the creature; with {2}{R}, X to its controller;
/// with {3}{U}, X cards.
#[test]
fn costs_illuminate_kickers() {
    let run = |kickers: &[usize]| {
        let s = Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[ILLUMINATE])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Red, 10)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = cast_x(
            &s,
            P0,
            &ILLUMINATE,
            vec![Target::Object(bear)],
            2,
            costs_kick(kickers),
        );
        let s = resolve_top(&s);
        assert!(s.object(bear).is_none_or(|o| !o.is_on_battlefield()));
        (s.player(P1).life, s.player(P0).hand.len())
    };
    assert_eq!(run(&[]), (20, 0));
    assert_eq!(run(&[0]), (18, 0));
    assert_eq!(run(&[1]), (20, 2));
    assert_eq!(run(&[0, 1]), (18, 2));
}

fn cards_16_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_16_red_use(
    s: &GameState,
    card: &OracleId,
    text: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let source = cards_16_on(s, P0, card);
    activate(
        s,
        P0,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

fn cards_16_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

#[test]
fn bloodfire_dwarf_damages_only_creatures_without_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODFIRE_DWARF])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = cards_16_on(&s, P1, &GRIZZLY_BEARS);
    let s = cards_16_red_use(
        &s,
        &BLOODFIRE_DWARF,
        "without flying",
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &BLOODFIRE_DWARF).is_none());
    assert_eq!(s.object(bears).unwrap().damage, 1);
    let thopter = cards_16_on(&s, P1, &ORNITHOPTER);
    assert_eq!(s.object(thopter).unwrap().damage, 0);
}

#[test]
fn bloodfire_kavu_deals_two_to_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODFIRE_KAVU])
        .battlefield(P1, &[GRIZZLY_BEARS, AIR_ELEMENTAL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cards_16_red_use(
        &s,
        &BLOODFIRE_KAVU,
        "2 damage",
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let elemental = cards_16_on(&s, P1, &AIR_ELEMENTAL);
    assert_eq!(s.object(elemental).unwrap().damage, 2);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn bloodfire_infusion_deals_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHWOLF, GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .attached(P0, &BLOODFIRE_INFUSION, P0, &WATCHWOLF)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wolf = cards_16_on(&s, P0, &WATCHWOLF);
    let bears = cards_16_on(&s, P0, &GRIZZLY_BEARS);
    let elemental = cards_16_on(&s, P1, &AIR_ELEMENTAL);
    let sacrifice = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let activate_it = |id| {
        cards_16_red_use(
            &s,
            &BLOODFIRE_INFUSION,
            "Sacrifice enchanted",
            vec![],
            sacrifice(id),
        )
    };
    // Only the enchanted creature will do.
    assert!(activate_it(bears).is_err());
    let s = resolve_stack(&activate_it(wolf).unwrap());
    assert!(s.find_on_battlefield(P0, &BLOODFIRE_INFUSION).is_none());
    assert!(s.object(bears).is_none());
    assert_eq!(s.object(elemental).unwrap().damage, 3);
}

#[test]
fn dwarven_landslide_destroys_one_land_or_two_when_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[FOREST, ISLAND])
        .hand(P0, &[DWARVEN_LANDSLIDE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let forest = Target::Object(cards_16_on(&s, P1, &FOREST));
    let island = Target::Object(cards_16_on(&s, P1, &ISLAND));
    let mountain = cards_16_on(&s, P0, &MOUNTAIN);
    let plain = cards_16_cast(&s, &DWARVEN_LANDSLIDE, vec![forest]);
    assert!(plain.find_on_battlefield(P1, &FOREST).is_none());
    assert!(plain.find_on_battlefield(P1, &ISLAND).is_some());
    let kicked = |targets| {
        let payment = Payment {
            additional: vec![
                AdditionalCost::Kicker { times: 1 },
                AdditionalCost::Sacrifice(mountain),
            ],
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &DWARVEN_LANDSLIDE, targets, payment)
    };
    // "Another target land".
    assert!(kicked(vec![forest, forest]).is_err());
    let after = resolve_stack(&kicked(vec![forest, island]).unwrap());
    assert!(after.object(mountain).is_none());
    assert!(after.find_on_battlefield(P1, &FOREST).is_none());
    assert!(after.find_on_battlefield(P1, &ISLAND).is_none());
}

#[test]
fn dwarven_patrol_stays_tapped_until_a_nonred_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DWARVEN_PATROL, MOUNTAIN, FOREST])
        .hand(P0, &[SHOCK, GIANT_GROWTH])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .turn(2)
        .step(Step::DeclareAttackers)
        .build();
    let patrol = cards_16_on(&s, P0, &DWARVEN_PATROL);
    let s = attack(&s, P0, &[patrol], P1);
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(patrol).unwrap().tapped);
    for (card, land, target, untaps) in [
        (SHOCK, MOUNTAIN, Target::Player(P1), false),
        (GIANT_GROWTH, FOREST, Target::Object(patrol), true),
    ] {
        let land = cards_16_on(&s, P0, &land);
        let after = cast(&s, P0, &card, vec![target], Payment::tap(&[land]));
        let after = resolve_stack(&after);
        assert_eq!(!after.object(patrol).unwrap().tapped, untaps);
    }
}

#[test]
fn kavu_glider_gains_toughness_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[KAVU_GLIDER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let glider = cards_16_on(&s, P0, &KAVU_GLIDER);
    let mut g = s;
    for text in ["+0/+1", "flying"] {
        g = resolve_stack(
            &cards_16_red_use(&g, &KAVU_GLIDER, text, vec![], Payment::from_pool()).unwrap(),
        );
    }
    assert_eq!((g.power(glider), g.toughness(glider)), (Some(2), Some(2)));
    assert!(g.has_keyword(glider, Keyword::Flying));
}

#[test]
fn minotaur_tactician_counts_each_colour_of_your_creatures() {
    let size = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MINOTAUR_TACTICIAN])
            .battlefield(P0, mine)
            .battlefield(P1, &[SAVANNAH_LIONS, AIR_ELEMENTAL])
            .build();
        s.power(cards_16_on(&s, P0, &MINOTAUR_TACTICIAN))
    };
    assert_eq!(size(&[]), Some(1));
    assert_eq!(size(&[SAVANNAH_LIONS]), Some(2));
    assert_eq!(size(&[AIR_ELEMENTAL]), Some(2));
    assert_eq!(size(&[SAVANNAH_LIONS, AIR_ELEMENTAL]), Some(3));
}

#[test]
fn raka_disciple_prevents_damage_or_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKA_DISCIPLE, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = cards_16_on(&s, P0, &GRIZZLY_BEARS);
    let fly = cards_16_red_use(
        &s,
        &RAKA_DISCIPLE,
        "flying",
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let fly = resolve_stack(&fly);
    assert!(fly.has_keyword(bears, Keyword::Flying));
    let prevent = cards_16_red_use(
        &s,
        &RAKA_DISCIPLE,
        "Prevent",
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let shocked = cards_16_cast(&resolve_stack(&prevent), &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(shocked.player(P1).life, 19);
}

#[test]
fn raka_sanctuary_deals_one_or_three_damage() {
    let damage = |permanents: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[RAKA_SANCTUARY])
            .battlefield(P0, permanents)
            .battlefield(P1, &[COLOSSAL_DREADMAW])
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .unknown_library(P0, 2)
            .build();
        let victim = cards_16_on(&s, P1, &COLOSSAL_DREADMAW);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
                || (s.turn.number == 3 && s.turn.step == Step::PrecombatMain)
        });
        if s.pending.is_none() {
            return 0;
        }
        let s = choose_targets(&s, P0, vec![Target::Object(victim)]);
        resolve_stack(&s).object(victim).unwrap().damage
    };
    assert_eq!(damage(&[GRIZZLY_BEARS]), 0);
    assert_eq!(damage(&[SAVANNAH_LIONS]), 1);
    assert_eq!(damage(&[AIR_ELEMENTAL]), 1);
    assert_eq!(damage(&[SAVANNAH_LIONS, AIR_ELEMENTAL]), 3);
}

#[test]
fn tahngarths_glare_lets_each_player_order_the_others_top_three() {
    let s = Scenario::new()
        .hand(P0, &[TAHNGARTHS_GLARE])
        .library(P0, &[PLAINS, ISLAND, SWAMP, MOUNTAIN])
        .library(P1, &[FOREST, SHOCK, GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &TAHNGARTHS_GLARE,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let mut s = cards_16_cast(&s, &TAHNGARTHS_GLARE, vec![Target::Player(P1)]);
    let names = |s: &GameState, p| -> Vec<String> {
        s.player(p)
            .library
            .iter()
            .map(|c| s.object(*c).unwrap().card.name.clone())
            .collect()
    };
    for who in [P0, P1] {
        let Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { mut cards, .. },
            ..
        }) = s.pending.clone()
        else {
            panic!("expected an ordering, got {:?}", s.pending)
        };
        assert_eq!(player, who);
        cards.reverse();
        s = resolve_stack(&choose(&s, who, cards));
    }
    assert_eq!(
        names(&s, P1),
        ["Grizzly Bears", "Shock", "Forest", "Sol Ring"]
    );
    assert_eq!(names(&s, P0), ["Swamp", "Island", "Plains", "Mountain"]);
}

#[test]
fn tundra_kavu_turns_a_land_into_a_plains_or_an_island() {
    for (choice, land_type) in [(0, "Plains"), (1, "Island")] {
        let s = Scenario::new()
            .battlefield(P0, &[TUNDRA_KAVU])
            .battlefield(P1, &[FOREST])
            .build();
        let forest = cards_16_on(&s, P1, &FOREST);
        let s = cards_16_red_use(
            &s,
            &TUNDRA_KAVU,
            "becomes",
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = option(&resolve_stack(&s), P0, choice);
        assert!(s.characteristics(forest).unwrap().has_subtype(land_type));
        assert!(!s.characteristics(forest).unwrap().has_subtype("Forest"));
    }
}

#[test]
fn wild_research_finds_a_card_and_discards_at_random() {
    for (card, mana) in [
        (GLORIOUS_ANTHEM, ManaType::White),
        (GIANT_GROWTH, ManaType::Blue),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[WILD_RESEARCH])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, card.clone(), FOREST])
            .mana(P0, mana, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let text = if mana == ManaType::White {
            "enchantment card"
        } else {
            "instant card"
        };
        let s = cards_16_red_use(&s, &WILD_RESEARCH, text, vec![], Payment::from_pool()).unwrap();
        let s = resolve_stack(&s);
        let found = find_in_library(&s, P0, &card).unwrap();
        let s = resolve_stack(&choose(&s, P0, vec![found]));
        assert_eq!(s.player(P0).library.len(), 2);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P0).graveyard.len(), 1);
    }
}

#[test]
fn bloodfire_infusion_falls_off_a_creature_you_dont_control() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &BLOODFIRE_INFUSION, P1, &GRIZZLY_BEARS)
        .build();
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P0, &BLOODFIRE_INFUSION).is_some());
}

#[test]
fn wild_research_may_find_nothing_and_still_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_RESEARCH])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, GIANT_GROWTH])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cards_16_red_use(
        &s,
        &WILD_RESEARCH,
        "instant card",
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = choose(&resolve_stack(&s), P0, vec![]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}
