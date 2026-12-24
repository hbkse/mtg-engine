//! Behaviour tests for the green Zendikar Rising (ZNR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn member(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", subtypes, 1, 1)
}

/// Veteran Adventurer: "This spell costs {1} less to cast for each
/// creature in your party." (rule 700.8; the spell itself isn't one)
/// "Veteran Adventurer is also a Cleric, Rogue, Warrior, and Wizard."
#[test]
fn veteran_adventurer_costs_less_for_each_creature_in_your_party() {
    let s = Scenario::new()
        .hand(P0, &[VETERAN_ADVENTURER])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .permanent(P0, member("Test Cleric 2", &["Cleric"]))
        .permanent(P0, member("Test Wizard", &["Wizard"]))
        .mana(P0, ManaType::Green, 4)
        .build();
    // {5}{G} less {2}.
    let s = cast(&s, P0, &VETERAN_ADVENTURER, vec![], Payment::from_pool());
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    let vet = s.find_on_battlefield(P0, &VETERAN_ADVENTURER).unwrap();
    let c = s.characteristics(vet).unwrap();
    assert!(c.has_subtype("Rogue") && c.has_subtype("Human"));
    assert!(s.has_keyword(vet, Keyword::Vigilance));
}

/// Veteran Adventurer on the battlefield fills a free party slot.
#[test]
fn veteran_adventurer_fills_a_free_party_slot() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_ADVENTURER, VETERAN_ADVENTURER])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .hand(P0, &[VETERAN_ADVENTURER])
        .mana(P0, ManaType::Green, 3)
        .build();
    // A party of three: {5}{G} less {3}.
    let s = cast(&s, P0, &VETERAN_ADVENTURER, vec![], Payment::from_pool());
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Murasa Sproutling: "Kicker {1}{G}" and "When this creature enters, if
/// it was kicked, return target card with a kicker ability from your
/// graveyard to your hand." (rule 702.33a: a card with kicker)
#[test]
fn murasa_sproutling_returns_a_card_with_kicker() {
    let s = Scenario::new()
        .hand(P0, &[MURASA_SPROUTLING])
        .graveyard(P0, &[DIVINE_RESILIENCE, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let resilience = s.find_in_graveyard(P0, &DIVINE_RESILIENCE).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &MURASA_SPROUTLING, vec![], kicked(&[])));
    assert!(choose_targets_result(&s, bear).is_err(), "no kicker");
    let s = choose_targets(&s, P0, vec![Target::Object(resilience)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &DIVINE_RESILIENCE).is_some());
}

fn choose_targets_result(s: &GameState, target: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn settle(mut s: GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, p, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked_payment() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Plays `land` and resolves the landfall triggers.
fn play(s: &GameState, land: &OracleId) -> GameState {
    settle(play_land(s, P0, land), P0, vec![])
}

fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

// ----- Adventure Awaits ------------------------------------------------------------------

#[test]
fn adventure_awaits_takes_a_creature_or_draws() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ADVENTURE_AWAITS])
            .library(
                P0,
                &[FOREST, GRIZZLY_BEARS, ISLAND, SWAMP, MOUNTAIN, PLAINS],
            )
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADVENTURE_AWAITS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 5);

    // Taking nothing draws a card instead.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADVENTURE_AWAITS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn adventure_awaits_without_a_creature_in_the_top_five_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[ADVENTURE_AWAITS])
        .library(
            P0,
            &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADVENTURE_AWAITS,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Ancient Greenwarden ---------------------------------------------------------------

#[test]
fn ancient_greenwarden_plays_lands_from_the_graveyard_and_doubles_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_GREENWARDEN, KAZANDU_NECTARPOT])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    // Only lands.
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    let s = act(&s, GameAction::play_land(P0, forest).build());
    let s = settle(s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Nectarpot's landfall triggered twice.
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn landfall_triggers_once_without_the_greenwarden() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[KAZANDU_NECTARPOT])
        .build();
    let s = play(&s, &FOREST);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Ashaya, Soul of the Wild ----------------------------------------------------------

#[test]
fn ashaya_makes_nontoken_creatures_forest_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHAYA_SOUL_OF_THE_WILD, GRIZZLY_BEARS, FOREST])
        .permanent(
            P0,
            cards::token(&cards::token_ids::INSECT_1_1_GREEN).unwrap(),
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let ashaya = s.find_on_battlefield(P0, &ASHAYA_SOUL_OF_THE_WILD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let insect = s.find_on_battlefield_named(P0, "Insect Token").unwrap();
    // Lands: Ashaya, the Bears and the Forest.
    assert_eq!(pt(&s, ashaya), (Some(3), Some(3)));
    let c = s.characteristics(bears).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Forest"));
    let is_land = |id| {
        s.characteristics(id)
            .unwrap()
            .types
            .contains(&CardType::Land)
    };
    assert!(!is_land(giant));
    assert!(!is_land(insect));
}

#[test]
fn ashaya_s_forests_tap_for_green() {
    let s = Scenario::new()
        .hand(P0, &[RECLAIM_THE_WASTES])
        .library(P0, &[FOREST])
        .battlefield(P0, &[ASHAYA_SOUL_OF_THE_WILD, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // The Bears are a Forest now: tapping them pays {G}.
    let s = cast(&s, P0, &RECLAIM_THE_WASTES, vec![], Payment::tap(&[bears]));
    assert!(s.object(bears).unwrap().tapped);
}

// ----- Landfall creatures ----------------------------------------------------------------

#[test]
fn landfall_creatures_of_the_green_group() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(
            P0,
            &[CANOPY_BALOTH, TERRITORIAL_SCYTHECAT, KAZANDU_NECTARPOT],
        )
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let baloth = s.find_on_battlefield(P0, &CANOPY_BALOTH).unwrap();
    let cat = s.find_on_battlefield(P0, &TERRITORIAL_SCYTHECAT).unwrap();
    let s = play(&s, &FOREST);
    assert_eq!(pt(&s, baloth), (Some(6), Some(5)));
    assert_eq!(plus(&s, cat), 1);
    assert_eq!(pt(&s, cat), (Some(3), Some(2)));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn landfall_ignores_an_opponent_s_land() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[FOREST])
        .battlefield(P0, &[KAZANDU_NECTARPOT])
        .build();
    let s = settle(play_land(&s, P1, &FOREST), P1, vec![]);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn lotus_cobra_adds_a_mana_of_any_color_on_landfall() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[LOTUS_COBRA])
        .build();
    let s = play(&s, &FOREST);
    let s = option(&s, P0, GREEN);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

// ----- Cragplate Baloth ------------------------------------------------------------------

#[test]
fn cragplate_baloth_enters_with_four_counters_when_kicked() {
    for kicked in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[CRAGPLATE_BALOTH])
            .mana(P0, ManaType::Green, 10)
            .build();
        let payment = if kicked {
            kicked_payment()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &CRAGPLATE_BALOTH, vec![], payment));
        let b = s.find_on_battlefield(P0, &CRAGPLATE_BALOTH).unwrap();
        assert_eq!(plus(&s, b), if kicked { 4 } else { 0 });
        assert!(s.has_keyword(b, Keyword::Hexproof));
        assert!(s.has_keyword(b, Keyword::Haste));
    }
}

#[test]
fn cragplate_baloth_can_t_be_countered() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[CRAGPLATE_BALOTH])
        .hand(P0, &[COUNTERSPELL])
        .mana(P1, ManaType::Green, 7)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P1, &CRAGPLATE_BALOTH, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &CRAGPLATE_BALOTH).is_some());
}

// ----- Enters-the-battlefield creatures --------------------------------------------------

#[test]
fn dauntless_survivor_and_oran_rief_ooze_put_counters_on_enter() {
    let s = Scenario::new()
        .hand(P0, &[DAUNTLESS_SURVIVOR, ORAN_RIEF_OOZE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Survivor: any creature.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAUNTLESS_SURVIVOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(s, P0, vec![Target::Object(giant)]);
    assert_eq!(plus(&s, giant), 1);
    // Ooze: a creature you control only.
    let s = resolve_top(&cast(&s, P0, &ORAN_RIEF_OOZE, vec![], Payment::from_pool()));
    assert!(refused(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(giant)]
        }
    ));
    let s = settle(s, P0, vec![Target::Object(bears)]);
    assert_eq!(plus(&s, bears), 1);
}

#[test]
fn joraga_visionary_draws_and_turntimber_ascetic_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[JORAGA_VISIONARY, TURNTIMBER_ASCETIC])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JORAGA_VISIONARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURNTIMBER_ASCETIC,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(s, P0, vec![]);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn vanilla_and_keyword_creatures_have_their_stats() {
    let s = Scenario::new()
        .battlefield(P0, &[MURASA_BRUTE, TAJURU_BLIGHTBLADE, TAJURU_SNARECASTER])
        .build();
    let brute = s.find_on_battlefield(P0, &MURASA_BRUTE).unwrap();
    let blade = s.find_on_battlefield(P0, &TAJURU_BLIGHTBLADE).unwrap();
    let snare = s.find_on_battlefield(P0, &TAJURU_SNARECASTER).unwrap();
    assert_eq!(pt(&s, brute), (Some(3), Some(3)));
    assert!(s.has_keyword(blade, Keyword::Deathtouch));
    assert!(s.has_keyword(snare, Keyword::Reach));
    assert_eq!(pt(&s, snare), (Some(1), Some(4)));
}

// ----- Inscription of Abundance ----------------------------------------------------------

#[test]
fn inscription_of_abundance_modes() {
    let s = Scenario::new()
        .hand(P0, &[INSCRIPTION_OF_ABUNDANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let counters = resolve_top(&cast_mode(
        &s,
        P0,
        &INSCRIPTION_OF_ABUNDANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(plus(&counters, bears), 2);
    // Life equal to the greatest power among the target player's creatures.
    let life = resolve_top(&cast_mode(
        &s,
        P0,
        &INSCRIPTION_OF_ABUNDANCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(life.player(P1).life, 23);
    // Fight: the Bears (2/2) and the Giant (3/3).
    let fight = resolve_top(&cast_mode(
        &s,
        P0,
        &INSCRIPTION_OF_ABUNDANCE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(fight.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(fight.object(giant).unwrap().damage, 2);
}

#[test]
fn inscription_of_abundance_kicked_chooses_any_number() {
    let s = Scenario::new()
        .hand(P0, &[INSCRIPTION_OF_ABUNDANCE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &INSCRIPTION_OF_ABUNDANCE).unwrap();
    let action = |modes: Vec<usize>| {
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Object(giant),
                Target::Player(P0),
                Target::Object(giant),
                Target::Object(bears),
            ])
            .payment(kicked_payment())
            .modes(modes)
            .build()
    };
    let r = resolve_top(&act(&s, action(vec![0, 1, 2])));
    // Counters first (5/5), then life equal to the greatest power, then the fight.
    assert_eq!(plus(&r, giant), 2);
    assert_eq!(r.player(P0).life, 25);
    assert!(r.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // Unkicked, only one mode may be chosen.
    let unkicked = GameAction::cast(P0, card)
        .targets(vec![Target::Object(giant), Target::Player(P0)])
        .payment(Payment::from_pool())
        .modes(vec![0, 1])
        .build();
    assert!(refused(&s, unkicked));
}

// ----- Iridescent Hornbeetle -------------------------------------------------------------

#[test]
fn iridescent_hornbeetle_makes_an_insect_per_counter_you_put_on_your_creatures() {
    for (own, insects) in [(true, 1), (false, 0)] {
        let s = Scenario::new()
            .hand(P0, &[DAUNTLESS_SURVIVOR])
            .battlefield(P0, &[IRIDESCENT_HORNBEETLE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Green, 2)
            .build();
        let beetle = s.find_on_battlefield(P0, &IRIDESCENT_HORNBEETLE).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let target = if own { beetle } else { bears };
        let s = resolve_top(&cast(
            &s,
            P0,
            &DAUNTLESS_SURVIVOR,
            vec![],
            Payment::from_pool(),
        ));
        let s = settle(s, P0, vec![Target::Object(target)]);
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = settle(s, P0, vec![]);
        assert_eq!(count(&s, P0, "Insect Token"), insects);
    }
}

// ----- Kazandu Stomper -------------------------------------------------------------------

#[test]
fn kazandu_stomper_returns_up_to_two_lands() {
    let s = Scenario::new()
        .hand(P0, &[KAZANDU_STOMPER])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAZANDU_STOMPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, lands[..2].to_vec());
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 1);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn kazandu_stomper_may_return_no_lands() {
    let s = Scenario::new()
        .hand(P0, &[KAZANDU_STOMPER])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAZANDU_STOMPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 1);
    assert!(s.player(P0).hand.is_empty());
}

// ----- Might of Murasa -------------------------------------------------------------------

#[test]
fn might_of_murasa_pumps_by_three_or_five_when_kicked() {
    for (kicked, power) in [(false, 5), (true, 7)] {
        let s = Scenario::new()
            .hand(P0, &[MIGHT_OF_MURASA])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 5)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let payment = if kicked {
            kicked_payment()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &MIGHT_OF_MURASA,
            vec![Target::Object(bears)],
            payment,
        ));
        assert_eq!(s.power(bears), Some(power));
        assert_eq!(s.toughness(bears), Some(power));
    }
}

// ----- Nissa's Zendikon ------------------------------------------------------------------

#[test]
fn nissas_zendikon_animates_a_land_and_returns_it_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_ZENDIKON, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[FOREST, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NISSAS_ZENDIKON,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, forest), (Some(4), Some(4)));
    assert!(s.has_keyword(forest, Keyword::Reach));
    assert!(s.has_keyword(forest, Keyword::Haste));
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
    // One Bolt doesn't kill a 4/4; two do, and the land card returns to hand.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(forest)],
        Payment::tap(&mountains[..1]),
    ));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(forest)],
        Payment::tap(&mountains[1..]),
    ));
    let s = settle(s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &NISSAS_ZENDIKON).is_some());
}

#[test]
fn nissas_zendikon_enchants_only_lands() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_ZENDIKON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &NISSAS_ZENDIKON,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Oran-Rief Ooze --------------------------------------------------------------------

#[test]
fn oran_rief_ooze_spreads_counters_to_attackers_that_have_them() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORAN_RIEF_OOZE, GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &ORAN_RIEF_OOZE, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ooze = s.find_on_battlefield(P0, &ORAN_RIEF_OOZE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[ooze, bears, cub], P1);
    let s = settle(s, P0, vec![]);
    assert_eq!(plus(&s, ooze), 2);
    assert_eq!(plus(&s, bears), 2);
    assert_eq!(plus(&s, cub), 0);
}

#[test]
fn oran_rief_ooze_leaves_a_creature_that_stays_home_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORAN_RIEF_OOZE, GRIZZLY_BEARS])
        .counters(P0, &ORAN_RIEF_OOZE, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ooze = s.find_on_battlefield(P0, &ORAN_RIEF_OOZE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[ooze], P1);
    let s = settle(s, P0, vec![]);
    assert_eq!(plus(&s, ooze), 2);
    assert_eq!(plus(&s, bears), 1);
}

// ----- Reclaim the Wastes, Roiling Regrowth, Vastwood Surge ------------------------------

#[test]
fn reclaim_the_wastes_fetches_one_or_two_lands() {
    for (kicked, lands) in [(false, 1), (true, 2)] {
        let s = Scenario::new()
            .hand(P0, &[RECLAIM_THE_WASTES])
            .library(P0, &[FOREST, ISLAND, SWAMP])
            .mana(P0, ManaType::Green, 4)
            .build();
        let payment = if kicked {
            kicked_payment()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &RECLAIM_THE_WASTES, vec![], payment));
        let picks: Vec<ObjectId> = [FOREST, ISLAND]
            .iter()
            .take(lands)
            .map(|c| find_in_library(&s, P0, c).unwrap())
            .collect();
        let s = choose(&s, P0, picks);
        assert_eq!(s.player(P0).hand.len(), lands);
        assert_eq!(s.player(P0).library.len(), 3 - lands);
    }
}

#[test]
fn roiling_regrowth_sacrifices_a_land_for_two_tapped_basics() {
    let s = Scenario::new()
        .hand(P0, &[ROILING_REGROWTH])
        .battlefield(P0, &[FOREST, PLAINS])
        .library(P0, &[ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROILING_REGROWTH,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let picks = vec![
        find_in_library(&s, P0, &ISLAND).unwrap(),
        find_in_library(&s, P0, &SWAMP).unwrap(),
    ];
    let s = choose(&s, P0, picks);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    assert!(s.object(island).unwrap().tapped && s.object(swamp).unwrap().tapped);
}

#[test]
fn vastwood_surge_ramps_and_pumps_when_kicked() {
    for kicked in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[VASTWOOD_SURGE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[FOREST, ISLAND, SWAMP])
            .mana(P0, ManaType::Green, 8)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let payment = if kicked {
            kicked_payment()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &VASTWOOD_SURGE, vec![], payment));
        let picks = vec![
            find_in_library(&s, P0, &FOREST).unwrap(),
            find_in_library(&s, P0, &ISLAND).unwrap(),
        ];
        let s = choose(&s, P0, picks);
        assert!(s.find_on_battlefield(P0, &FOREST).is_some());
        assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
        assert_eq!(plus(&s, bears), if kicked { 2 } else { 0 });
        assert_eq!(plus(&s, giant), 0, "only your creatures");
    }
}

// ----- Scale the Heights -----------------------------------------------------------------

#[test]
fn scale_the_heights_does_all_of_it() {
    let s = Scenario::new()
        .hand(P0, &[SCALE_THE_HEIGHTS, FOREST, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCALE_THE_HEIGHTS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bears), 1);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 3, "two Forests and the drawn card");
    // Two land plays this turn.
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 2);
}

#[test]
fn scale_the_heights_works_without_a_target() {
    let s = Scenario::new()
        .hand(P0, &[SCALE_THE_HEIGHTS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCALE_THE_HEIGHTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Scute Swarm -----------------------------------------------------------------------

#[test]
fn scute_swarm_makes_insects_then_copies_itself_with_six_lands() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[SCUTE_SWARM])
        .build();
    let s = play(&s, &FOREST);
    assert_eq!(count(&s, P0, "Insect Token"), 1);
    assert_eq!(count(&s, P0, "Scute Swarm"), 1);

    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[SCUTE_SWARM, FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = play(&s, &FOREST);
    assert_eq!(count(&s, P0, "Scute Swarm"), 2, "a token copy");
    assert_eq!(count(&s, P0, "Insect Token"), 0, "instead of the Insect");
}

// ----- Skyclave Pick-Axe -----------------------------------------------------------------

#[test]
fn skyclave_pick_axe_attaches_and_pumps_on_landfall() {
    let s = Scenario::new()
        .hand(P0, &[SKYCLAVE_PICK_AXE, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKYCLAVE_PICK_AXE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(giant)]
        }
    ));
    let s = settle(s, P0, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
    let s = play(&s, &FOREST);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
}

// ----- Springmantle Cleric ---------------------------------------------------------------

#[test]
fn springmantle_cleric_gets_a_counter_per_color_spent() {
    for (mana, counters) in [
        (vec![(ManaType::Green, 5)], 1),
        (
            vec![
                (ManaType::Green, 1),
                (ManaType::Red, 2),
                (ManaType::White, 2),
            ],
            3,
        ),
    ] {
        let mut sc = Scenario::new().hand(P0, &[SPRINGMANTLE_CLERIC]);
        for (m, n) in mana {
            sc = sc.mana(P0, m, n);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SPRINGMANTLE_CLERIC,
            vec![],
            Payment::from_pool(),
        ));
        let c = s.find_on_battlefield(P0, &SPRINGMANTLE_CLERIC).unwrap();
        assert_eq!(plus(&s, c), counters);
    }
}

// ----- Strength of Solidarity ------------------------------------------------------------

#[test]
fn strength_of_solidarity_counts_the_party() {
    let s = Scenario::new()
        .hand(P0, &[STRENGTH_OF_SOLIDARITY])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .permanent(P0, member("Test Warrior", &["Warrior"]))
        .permanent(P0, member("Test Warrior 2", &["Warrior"]))
        .permanent(P1, member("Test Wizard", &["Wizard"]))
        .mana(P0, ManaType::Green, 1)
        .build();
    let cleric = s.find_on_battlefield_named(P0, "Test Cleric").unwrap();
    let wizard = s.find_on_battlefield_named(P1, "Test Wizard").unwrap();
    // Only creatures you control.
    assert!(
        try_cast(
            &s,
            P0,
            &STRENGTH_OF_SOLIDARITY,
            vec![Target::Object(wizard)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A Cleric and a Warrior: two.
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRENGTH_OF_SOLIDARITY,
        vec![Target::Object(cleric)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, cleric), 2);
}

// ----- Swarm Shambler --------------------------------------------------------------------

#[test]
fn swarm_shambler_enters_with_a_counter_and_grows() {
    let s = Scenario::new()
        .hand(P0, &[SWARM_SHAMBLER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SWARM_SHAMBLER, vec![], Payment::from_pool()));
    let sh = s.find_on_battlefield(P0, &SWARM_SHAMBLER).unwrap();
    assert_eq!(pt(&s, sh), (Some(1), Some(1)));
}

#[test]
fn swarm_shambler_makes_an_insect_when_an_opponent_targets_a_creature_with_a_counter() {
    for (counter, insects) in [(true, 1), (false, 0)] {
        let mut sc = Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .battlefield(P0, &[SWARM_SHAMBLER, HILL_GIANT])
            .counters(P0, &SWARM_SHAMBLER, CounterKind::PlusOnePlusOne, 1)
            .mana(P1, ManaType::Red, 1);
        if counter {
            sc = sc.counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        );
        let s = settle(s, P0, vec![]);
        assert_eq!(count(&s, P0, "Insect Token"), insects);
    }
}

#[test]
fn swarm_shambler_ignores_its_controller_s_own_spells() {
    let s = Scenario::new()
        .hand(P0, &[MIGHT_OF_MURASA])
        .battlefield(P0, &[SWARM_SHAMBLER])
        .counters(P0, &SWARM_SHAMBLER, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let sh = s.find_on_battlefield(P0, &SWARM_SHAMBLER).unwrap();
    let s = settle(
        cast(
            &s,
            P0,
            &MIGHT_OF_MURASA,
            vec![Target::Object(sh)],
            Payment::from_pool(),
        ),
        P0,
        vec![],
    );
    assert_eq!(count(&s, P0, "Insect Token"), 0);
}

#[test]
fn swarm_shambler_grows_for_one_mana_and_a_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[SWARM_SHAMBLER])
        .counters(P0, &SWARM_SHAMBLER, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let sh = s.find_on_battlefield(P0, &SWARM_SHAMBLER).unwrap();
    let i = ability_index(&s, sh, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, sh, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&s, sh), 2);
}

// ----- Tajuru Paragon --------------------------------------------------------------------

#[test]
fn tajuru_paragon_is_every_party_type_and_digs_when_kicked() {
    let s = Scenario::new().battlefield(P0, &[TAJURU_PARAGON]).build();
    let p = s.find_on_battlefield(P0, &TAJURU_PARAGON).unwrap();
    let c = s.characteristics(p).unwrap();
    for t in ["Elf", "Cleric", "Rogue", "Warrior", "Wizard"] {
        assert!(c.has_subtype(t), "{t}");
    }
    let build = || {
        Scenario::new()
            .hand(P0, &[TAJURU_PARAGON])
            .library(
                P0,
                &[
                    FOREST,
                    ELVISH_MYSTIC,
                    GRIZZLY_BEARS,
                    ISLAND,
                    SWAMP,
                    MOUNTAIN,
                    PLAINS,
                ],
            )
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let s = build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let mystic = find_in_library(&s, P0, &ELVISH_MYSTIC).unwrap();
    let s = resolve_top(&cast(&s, P0, &TAJURU_PARAGON, vec![], kicked_payment()));
    let s = resolve_top(&s);
    // The Bears share no creature type with it.
    assert!(refused(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bears]
        }
    ));
    let s = choose(&s, P0, vec![mystic]);
    assert!(s.find_in_hand(P0, &ELVISH_MYSTIC).is_some());

    // Unkicked: nothing happens.
    let s = build();
    let s = resolve_top(&cast(&s, P0, &TAJURU_PARAGON, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 7);
}

// ----- Taunting Arbormage ----------------------------------------------------------------

#[test]
fn taunting_arbormage_forces_every_blocker_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[TAUNTING_ARBORMAGE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &TAUNTING_ARBORMAGE, vec![], kicked_payment()));
    let s = settle(s, P0, vec![Target::Object(giant)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |blockers: &[ObjectId]| {
        GameAction::declare_blockers(
            P1,
            blockers
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: giant,
                })
                .collect(),
        )
        .build()
    };
    assert!(refused(&s, block(&[])), "no blockers");
    assert!(refused(&s, block(&[bears])), "only one of them");
    assert!(apply(&s, block(&[bears, cub]), &ApplyFlags::NONE).is_ok());
}

#[test]
fn taunting_arbormage_does_nothing_unkicked() {
    let s = Scenario::new()
        .hand(P0, &[TAUNTING_ARBORMAGE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAUNTING_ARBORMAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Modal double-faced green cards ----------------------------------------------------------

fn play_back(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(s, GameAction::play_land(P0, id).back_face(true).build())
}

/// The tapped land faces (rule 712.9): played from hand, they enter tapped.
#[test]
fn green_mdfc_land_faces_enter_tapped() {
    for (card, face) in [
        (BALA_GED_RECOVERY_BALA_GED_SANCTUARY, "Bala Ged Sanctuary"),
        (KAZANDU_MAMMOTH_KAZANDU_VALLEY, "Kazandu Valley"),
        (KHALNI_AMBUSH_KHALNI_TERRITORY, "Khalni Territory"),
        (TANGLED_FLORAHEDRON_TANGLED_VALE, "Tangled Vale"),
        (VASTWOOD_FORTIFICATION_VASTWOOD_THICKET, "Vastwood Thicket"),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play_back(&s, &card);
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(face_name(&s, land), face);
        assert!(s.object(land).unwrap().tapped, "{face}");
    }
}

/// Turntimber, Serpentine Wood: pay 3 life as it enters, or it enters tapped.
#[test]
fn turntimber_serpentine_wood_pays_life_or_enters_tapped() {
    let card = TURNTIMBER_SYMBIOSIS_TURNTIMBER_SERPENTINE_WOOD;
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&card))
        .build();
    let paid = option(&play_back(&s, &card), P0, 1);
    let land = paid.find_on_battlefield(P0, &card).unwrap();
    assert_eq!(face_name(&paid, land), "Turntimber, Serpentine Wood");
    assert!(!paid.object(land).unwrap().tapped);
    assert_eq!(paid.player(P0).life, 17);
    let unpaid = option(&play_back(&s, &card), P0, 0);
    let land = unpaid.find_on_battlefield(P0, &card).unwrap();
    assert!(unpaid.object(land).unwrap().tapped);
    assert_eq!(unpaid.player(P0).life, 20);
}

/// Branchloft Pathway: either face is chosen as it is played (rule 712.9).
#[test]
fn branchloft_pathway_taps_for_green_or_white_by_face() {
    let card = BRANCHLOFT_PATHWAY_BOULDERLOFT_PATHWAY;
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&card))
        .build();
    let front = play_land(&s, P0, &card);
    let land = front.find_on_battlefield(P0, &card).unwrap();
    assert_eq!(face_name(&front, land), "Branchloft Pathway");
    assert!(!front.object(land).unwrap().tapped);
    let front = activate(&front, P0, land, 0, vec![], Payment::default()).unwrap();
    assert_eq!(front.player(P0).mana_pool.get(ManaType::Green), 1);
    let back = play_back(&s, &card);
    let land = back.find_on_battlefield(P0, &card).unwrap();
    assert_eq!(face_name(&back, land), "Boulderloft Pathway");
    let back = activate(&back, P0, land, 0, vec![], Payment::default()).unwrap();
    assert_eq!(back.player(P0).mana_pool.get(ManaType::White), 1);
}

/// Bala Ged Recovery: return target card from your graveyard to your hand.
#[test]
fn bala_ged_recovery_returns_only_your_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK])
        .hand(P0, &[BALA_GED_RECOVERY_BALA_GED_SANCTUARY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BALA_GED_RECOVERY_BALA_GED_SANCTUARY,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let mine = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALA_GED_RECOVERY_BALA_GED_SANCTUARY,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Kazandu Mammoth: landfall gives +2/+2 until end of turn.
#[test]
fn kazandu_mammoth_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[KAZANDU_MAMMOTH_KAZANDU_VALLEY])
        .hand(P0, &[FOREST])
        .build();
    let m = s
        .find_on_battlefield(P0, &KAZANDU_MAMMOTH_KAZANDU_VALLEY)
        .unwrap();
    assert_eq!(s.power(m), Some(3));
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!((s.power(m), s.toughness(m)), (Some(5), Some(5)));
}

/// Khalni Ambush: your creature fights a creature you don't control.
#[test]
fn khalni_ambush_fights_and_refuses_your_own_second_target() {
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_WARLEADER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[KHALNI_AMBUSH_KHALNI_TERRITORY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let warleader = s.find_on_battlefield(P0, &KARGAN_WARLEADER).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &KHALNI_AMBUSH_KHALNI_TERRITORY,
            vec![Target::Object(warleader), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &KHALNI_AMBUSH_KHALNI_TERRITORY,
        vec![Target::Object(warleader), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &KARGAN_WARLEADER).is_some());
}

/// Tangled Florahedron: {T}: Add {G}.
#[test]
fn tangled_florahedron_taps_for_green() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLED_FLORAHEDRON_TANGLED_VALE])
        .build();
    let f = s
        .find_on_battlefield(P0, &TANGLED_FLORAHEDRON_TANGLED_VALE)
        .unwrap();
    let s = activate(&s, P0, f, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

fn symbiosis(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[TURNTIMBER_SYMBIOSIS_TURNTIMBER_SERPENTINE_WOOD])
        .library(P0, library)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &TURNTIMBER_SYMBIOSIS_TURNTIMBER_SERPENTINE_WOOD,
        vec![],
        Payment::from_pool(),
    ))
}

/// Turntimber Symbiosis: a creature of mana value 3 or less enters with three more counters.
#[test]
fn turntimber_symbiosis_pumps_a_cheap_creature() {
    let s = symbiosis(&[
        FOREST,
        GRIZZLY_BEARS,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
    ]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(b), Some(5));
    assert_eq!(s.player(P0).library.len(), 7);
}

#[test]
fn turntimber_symbiosis_gives_an_expensive_creature_nothing() {
    let s = symbiosis(&[
        AKOUM_WARRIOR_AKOUM_TEETH,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
    ]);
    let warrior = find_in_library(&s, P0, &AKOUM_WARRIOR_AKOUM_TEETH).unwrap();
    let s = choose(&s, P0, vec![warrior]);
    let w = s
        .find_on_battlefield(P0, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    assert_eq!(s.power(w), Some(4));
    // Declining puts nothing onto the battlefield.
    let s = symbiosis(&[
        GRIZZLY_BEARS,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
    ]);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Vastwood Fortification: a +1/+1 counter on target creature.
#[test]
fn vastwood_fortification_adds_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VASTWOOD_FORTIFICATION_VASTWOOD_THICKET])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VASTWOOD_FORTIFICATION_VASTWOOD_THICKET,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
}

/// Vine Gecko: the first kicked spell each turn costs {1} less, and each
/// kicked spell puts a +1/+1 counter on it; the second kicked spell pays
/// in full.
#[test]
fn vine_gecko_discounts_the_first_kicked_spell_and_grows() {
    let kicker_spell = || {
        CardDefinition::sorcery(OracleId::new("test-kick"), "Test Kick", "{1}")
            .with_ability(Ability::Kicker(ManaCost::parse("{1}").unwrap()))
            .spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .battlefield(P0, &[VINE_GECKO])
        .card_in_hand(P0, kicker_spell())
        .card_in_hand(P0, kicker_spell())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let gecko = s.find_on_battlefield(P0, &VINE_GECKO).unwrap();
    let cards = s.player(P0).hand.clone();
    let cast_kicked = |s: &GameState, card: ObjectId| {
        cast_from(
            s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            },
        )
    };
    let s = advance_until(&cast_kicked(&s, cards[0]).unwrap(), |s| s.stack.is_empty());
    assert_eq!(s.power(gecko), Some(3), "a counter");
    let s1 = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    assert!(cast_kicked(&s1, cards[1]).is_err(), "the second pays {{2}}");
    let s2 = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let s2 = advance_until(&cast_kicked(&s2, cards[1]).unwrap(), |s| s.stack.is_empty());
    assert_eq!(s2.power(gecko), Some(4));
}

/// Murasa Sproutling: unkicked, it doesn't trigger.
#[test]
fn murasa_sproutling_unkicked_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[MURASA_SPROUTLING])
        .graveyard(P0, &[DIVINE_RESILIENCE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURASA_SPROUTLING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &DIVINE_RESILIENCE).is_some());
}
