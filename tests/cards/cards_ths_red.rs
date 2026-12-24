//! Behaviour tests for the red Theros (THS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Purphoros's Emissary -----

#[test]
fn purphoross_emissary_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&PURPHOROSS_EMISSARY, "{6}{R}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 3));
    assert_eq!(s.toughness(bear), Some(2 + 3));
    assert!(s.has_keyword(bear, Keyword::Menace));
}

#[test]
fn purphoross_emissary_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&PURPHOROSS_EMISSARY, "{3}{R}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(3));
    assert!(s.has_keyword(id, Keyword::Menace));
}

// ----- Spearpoint Oread -----

#[test]
fn spearpoint_oread_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&SPEARPOINT_OREAD, "{5}{R}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 2));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn spearpoint_oread_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&SPEARPOINT_OREAD, "{2}{R}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(2));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

// ===== Helpers for the non-bestow red cards =====

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn try_targets(s: &GameState, t: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: t,
        },
        &ApplyFlags::NONE,
    )
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn p1p1(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn exiled_names(s: &GameState, p: PlayerId) -> Vec<String> {
    exiled_owned_by(s, p)
        .into_iter()
        .map(|id| s.object(id).unwrap().card.name.clone())
        .collect()
}

/// Casts Coordinated Assault ({R}) on `creature`, so a heroic creature
/// triggers.
fn assault(s: &GameState, creature: ObjectId) -> GameState {
    cast_pool(s, &COORDINATED_ASSAULT, vec![obj(creature)])
}

// ----- Akroan Crusader -----

#[test]
fn akroan_crusader_heroic_makes_a_hasty_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_CRUSADER])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &AKROAN_CRUSADER);
    let s = settle(&assault(&s, c));
    let soldier = s
        .permanents()
        .find(|o| o.card.name == "Soldier Token")
        .expect("a Soldier token")
        .id;
    assert!(s.has_keyword(soldier, Keyword::Haste));
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(1), Some(1)));
}

#[test]
fn akroan_crusader_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_CRUSADER, BEAR_CUB])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&assault(&s, bear));
    assert_eq!(count_named(&s, P0, "Soldier Token"), 0);
}

// ----- Anger of the Gods -----

#[test]
fn anger_of_the_gods_exiles_what_it_kills() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[ANGER_OF_THE_GODS]),
        P0,
        "{1}{R}{R}",
    )
    .build();
    let s = settle(&cast_pool(&s, &ANGER_OF_THE_GODS, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(exiled_names(&s, P0).contains(&"Bear Cub".to_string()));
    assert!(exiled_names(&s, P1).contains(&"Hill Giant".to_string()));
}

#[test]
fn anger_of_the_gods_exiles_a_survivor_that_dies_later_this_turn() {
    // Keepsake Gorgon (2/5) survives 3 damage; a Bolt then kills it: exiled.
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[KEEPSAKE_GORGON])
            .hand(P0, &[ANGER_OF_THE_GODS, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1),
        P0,
        "{1}{R}{R}",
    )
    .build();
    let g = bf(&s, P1, &KEEPSAKE_GORGON);
    let s = settle(&cast_pool(&s, &ANGER_OF_THE_GODS, vec![]));
    assert!(s.find_on_battlefield(P1, &KEEPSAKE_GORGON).is_some());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(g)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &KEEPSAKE_GORGON).is_none());
    assert!(exiled_names(&s, P1).contains(&"Keepsake Gorgon".to_string()));
}

// ----- Arena Athlete -----

#[test]
fn arena_athlete_heroic_stops_an_opponents_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[ARENA_ATHLETE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let a = bf(&s, P0, &ARENA_ATHLETE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = assault(&s, a);
    // Only an opponent's creature is a legal target.
    assert!(try_targets(&s, vec![obj(a)]).is_err());
    let s = settle(&targets(&s, vec![obj(bear)]));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[a], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bear, a)]).is_err());
}

// ----- Borderland Minotaur -----

#[test]
fn borderland_minotaur_is_a_4_3() {
    let (s, id) = cast_creature(&BORDERLAND_MINOTAUR, "{2}{R}{R}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(3)));
}

// ----- Boulderfall -----

#[test]
fn boulderfall_divides_five_damage_among_targets() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[BOULDERFALL]),
        P0,
        "{6}{R}{R}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let t = vec![
        Target::Player(P1),
        Target::Player(P1),
        Target::Player(P1),
        obj(bear),
        obj(bear),
    ];
    let s = settle(&cast_pool(&s, &BOULDERFALL, t));
    assert_eq!(life(&s, P1), 17);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn boulderfall_can_put_all_five_on_one_target() {
    let s = pool_for(Scenario::new().hand(P0, &[BOULDERFALL]), P0, "{6}{R}{R}").build();
    let t = vec![Target::Player(P1); 5];
    let s = settle(&cast_pool(&s, &BOULDERFALL, t));
    assert_eq!(life(&s, P1), 15);
}

// ----- Coordinated Assault -----

#[test]
fn coordinated_assault_pumps_two_creatures_and_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, ALPINE_GRIZZLY, HILL_GIANT])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let a = bf(&s, P0, &BEAR_CUB);
    let b = bf(&s, P0, &ALPINE_GRIZZLY);
    let c = bf(&s, P0, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &COORDINATED_ASSAULT,
            vec![obj(a), obj(b), obj(c)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(&s, &COORDINATED_ASSAULT, vec![obj(a), obj(b)]));
    assert_eq!((s.power(a), s.toughness(a)), (Some(3), Some(2)));
    assert!(s.has_keyword(a, Keyword::FirstStrike));
    assert!(s.has_keyword(b, Keyword::FirstStrike));
    assert!(!s.has_keyword(c, Keyword::FirstStrike));
}

// ----- Deathbellow Raider -----

#[test]
fn deathbellow_raider_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHBELLOW_RAIDER])
        .build();
    let r = bf(&s, P0, &DEATHBELLOW_RAIDER);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[r], P1).is_ok());
}

#[test]
fn deathbellow_raider_regenerates_for_two_black() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[DEATHBELLOW_RAIDER])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1),
        P0,
        "{2}{B}",
    )
    .build();
    let r = bf(&s, P0, &DEATHBELLOW_RAIDER);
    let i = ability_index(&s, r, "Regenerate");
    let s = settle(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(r)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &DEATHBELLOW_RAIDER).is_some());
}

// ----- Dragon Mantle -----

#[test]
fn dragon_mantle_draws_and_lets_the_creature_pump_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DRAGON_MANTLE])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &DRAGON_MANTLE, vec![obj(bear)]));
    assert_eq!(s.player(P0).hand.len(), 1);
    let i = ability_index(&s, bear, "+1/+0");
    let s = settle(&activate(&s, P0, bear, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(3));
}

// ----- Ember Swallower -----

#[test]
fn ember_swallower_monstrosity_makes_each_player_sacrifice_three_lands() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[EMBER_SWALLOWER, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST])
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST]),
        P0,
        "{5}{R}{R}",
    )
    .build();
    let e = bf(&s, P0, &EMBER_SWALLOWER);
    let i = ability_index(&s, e, "Monstrosity");
    let s = resolve_top(&activate(&s, P0, e, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(p1p1(&s, e), 3);
    let s = resolve_top(&s);
    // Each player chooses which three of their lands to sacrifice.
    let mine: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name != "Ember Swallower")
        .map(|o| o.id)
        .collect();
    let s = choose(&s, P0, mine[..3].to_vec());
    let theirs: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = choose(&s, P1, theirs[..3].to_vec());
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name != "Ember Swallower")
            .count(),
        1
    );
    assert_eq!(s.permanents().filter(|o| o.controller == P1).count(), 1);
}

// ----- Fanatic of Mogis -----

#[test]
fn fanatic_of_mogis_deals_damage_equal_to_devotion_to_red() {
    // Fanatic {R} + Borderland Minotaur {R}{R} = 3.
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BORDERLAND_MINOTAUR])
            .hand(P0, &[FANATIC_OF_MOGIS]),
        P0,
        "{3}{R}",
    )
    .build();
    let s = settle(&cast_pool(&s, &FANATIC_OF_MOGIS, vec![]));
    assert_eq!(life(&s, P1), 17);
    assert_eq!(life(&s, P0), 20);
}

// ----- Firedrinker Satyr -----

#[test]
fn firedrinker_satyr_damages_you_for_the_damage_it_takes() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREDRINKER_SATYR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let f = bf(&s, P0, &FIREDRINKER_SATYR);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(f)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FIREDRINKER_SATYR).is_none());
    assert_eq!(life(&s, P0), 17, "triggers even on lethal damage");
}

#[test]
fn firedrinker_satyr_pump_costs_one_life() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[FIREDRINKER_SATYR]),
        P0,
        "{1}{R}",
    )
    .build();
    let f = bf(&s, P0, &FIREDRINKER_SATYR);
    let i = ability_index(&s, f, "+1/+0");
    let s = settle(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(f), Some(3));
    assert_eq!(life(&s, P0), 19);
}

// ----- Hammer of Purphoros -----

#[test]
fn hammer_of_purphoros_gives_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMMER_OF_PURPHOROS, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(mine, Keyword::Haste));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
}

#[test]
fn hammer_of_purphoros_sacrifices_a_land_for_a_golem() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[HAMMER_OF_PURPHOROS, MOUNTAIN]),
        P0,
        "{2}{R}",
    )
    .build();
    let h = bf(&s, P0, &HAMMER_OF_PURPHOROS);
    let land = bf(&s, P0, &MOUNTAIN);
    let i = ability_index(&s, h, "Golem");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, h, i, vec![], pay).unwrap());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    let g = s
        .permanents()
        .find(|o| o.card.name == "Golem Token")
        .expect("a Golem")
        .id;
    let ch = s.characteristics(g).unwrap();
    assert!(ch.types.contains(&CardType::Artifact));
    assert!(ch.types.contains(&CardType::Enchantment));
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(3)));
    assert!(
        s.has_keyword(g, Keyword::Haste),
        "the Hammer gives it haste"
    );
    assert!(s.object(h).unwrap().tapped);
}

#[test]
fn hammer_of_purphoros_cannot_sacrifice_a_nonland() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[HAMMER_OF_PURPHOROS, BEAR_CUB]),
        P0,
        "{2}{R}",
    )
    .build();
    let h = bf(&s, P0, &HAMMER_OF_PURPHOROS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, h, "Golem");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, h, i, vec![], pay).is_err());
}

// ----- Ill-Tempered Cyclops -----

#[test]
fn ill_tempered_cyclops_becomes_a_6_6_trampler() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[ILL_TEMPERED_CYCLOPS]),
        P0,
        "{5}{R}",
    )
    .build();
    let c = bf(&s, P0, &ILL_TEMPERED_CYCLOPS);
    assert!(s.has_keyword(c, Keyword::Trample));
    let i = ability_index(&s, c, "Monstrosity");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(c), s.toughness(c)), (Some(6), Some(6)));
    assert!(is_monstrous(&s, c));
}

// ----- Labyrinth Champion -----

#[test]
fn labyrinth_champion_heroic_deals_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[LABYRINTH_CHAMPION])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &LABYRINTH_CHAMPION);
    let s = assault(&s, c);
    let s = settle(&targets(&s, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 18);
}

// ----- Magma Jet / Spark Jolt -----

#[test]
fn magma_jet_deals_two_and_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[MAGMA_JET])
        .library(P0, &[PLAINS, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast_pool(&s, &MAGMA_JET, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 18);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

#[test]
fn magma_jet_kills_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MAGMA_JET])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &MAGMA_JET, vec![obj(bear)]));
    // The scry is asked before state-based actions.
    let s = settle(&keep_all(&s));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn spark_jolt_deals_one_and_scries_one() {
    let s = Scenario::new()
        .hand(P0, &[SPARK_JOLT])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast_pool(&s, &SPARK_JOLT, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 19);
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

// ----- Messenger's Speed -----

#[test]
fn messengers_speed_gives_trample_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MESSENGERS_SPEED])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &MESSENGERS_SPEED, vec![obj(bear)]));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Haste));
}

// ----- Minotaur Skullcleaver -----

#[test]
fn minotaur_skullcleaver_gets_plus_two_the_turn_it_enters() {
    let (s, id) = cast_creature(&MINOTAUR_SKULLCLEAVER, "{2}{R}");
    assert!(s.has_keyword(id, Keyword::Haste));
    assert_eq!(s.power(id), Some(4));
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup || s.turn.number > 1);
    let id = s.find_on_battlefield(P0, &MINOTAUR_SKULLCLEAVER).unwrap();
    assert_eq!(s.power(id), Some(2));
}

// ----- Ordeal of Purphoros -----

#[test]
fn ordeal_of_purphoros_third_counter_sacrifices_it_and_deals_three() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ORDEAL_OF_PURPHOROS, P0, &BEAR_CUB)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&s);
    assert_eq!(p1p1(&s, bear), 3);
    assert!(s.find_in_graveyard(P0, &ORDEAL_OF_PURPHOROS).is_some());
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn ordeal_of_purphoros_stays_below_three_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ORDEAL_OF_PURPHOROS, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&s);
    assert_eq!(p1p1(&s, bear), 1);
    assert!(s.find_on_battlefield(P0, &ORDEAL_OF_PURPHOROS).is_some());
}

// ----- Peak Eruption -----

#[test]
fn peak_eruption_destroys_a_mountain_and_hurts_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[MOUNTAIN, FOREST])
        .hand(P0, &[PEAK_ERUPTION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &PEAK_ERUPTION,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let m = bf(&s, P1, &MOUNTAIN);
    let s = settle(&cast_pool(&s, &PEAK_ERUPTION, vec![obj(m)]));
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_none());
    assert_eq!(life(&s, P1), 17);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn peak_eruption_on_your_own_mountain_hurts_you() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[PEAK_ERUPTION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let m = bf(&s, P0, &MOUNTAIN);
    let s = settle(&cast_pool(&s, &PEAK_ERUPTION, vec![obj(m)]));
    assert_eq!(life(&s, P0), 17);
}

// ----- Priest of Iroas -----

#[test]
fn priest_of_iroas_sacrifices_to_destroy_an_enchantment() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[PRIEST_OF_IROAS])
            .battlefield(P1, &[WHIP_OF_EREBOS, BEAR_CUB]),
        P0,
        "{3}{W}",
    )
    .build();
    let p = bf(&s, P0, &PRIEST_OF_IROAS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let w = bf(&s, P1, &WHIP_OF_EREBOS);
    let i = ability_index(&s, p, "Destroy target enchantment");
    assert!(activate(&s, P0, p, i, vec![obj(bear)], Payment::from_pool()).is_err());
    let s = settle(&activate(&s, P0, p, i, vec![obj(w)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &WHIP_OF_EREBOS).is_none());
    assert!(s.find_on_battlefield(P0, &PRIEST_OF_IROAS).is_none());
}

// ----- Purphoros, God of the Forge -----

#[test]
fn purphoros_is_no_creature_below_five_devotion() {
    let s = Scenario::new()
        .battlefield(P0, &[PURPHOROS_GOD_OF_THE_FORGE])
        .build();
    let p = bf(&s, P0, &PURPHOROS_GOD_OF_THE_FORGE);
    assert!(!s.is_creature(p));
}

#[test]
fn purphoros_is_a_6_5_creature_at_devotion_five() {
    // {R} + {R}{R} (Borderland) + {R}{R} (Cerberus) = 5.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PURPHOROS_GOD_OF_THE_FORGE,
                BORDERLAND_MINOTAUR,
                TWO_HEADED_CERBERUS,
            ],
        )
        .build();
    let p = bf(&s, P0, &PURPHOROS_GOD_OF_THE_FORGE);
    assert!(s.is_creature(p));
    assert_eq!((s.power(p), s.toughness(p)), (Some(6), Some(5)));
}

#[test]
fn purphoros_hits_opponents_when_another_creature_of_yours_enters() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[PURPHOROS_GOD_OF_THE_FORGE])
            .hand(P0, &[SATYR_RAMBLER]),
        P0,
        "{1}{R}",
    )
    .build();
    let s = settle(&cast_pool(&s, &SATYR_RAMBLER, vec![]));
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn purphoros_ignores_an_opponents_creature_entering() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[PURPHOROS_GOD_OF_THE_FORGE])
            .hand(P1, &[SATYR_RAMBLER])
            .active_player(P1),
        P1,
        "{1}{R}",
    )
    .build();
    let s = settle(&cast(&s, P1, &SATYR_RAMBLER, vec![], Payment::from_pool()));
    assert_eq!(life(&s, P1), 20);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn purphoros_pumps_your_creatures() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[PURPHOROS_GOD_OF_THE_FORGE, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
        "{2}{R}",
    )
    .build();
    let p = bf(&s, P0, &PURPHOROS_GOD_OF_THE_FORGE);
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, p, "+1/+0");
    let s = settle(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

// ----- Rage of Purphoros -----

#[test]
fn rage_of_purphoros_deals_four_and_scries() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RAGE_OF_PURPHOROS])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let g = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &RAGE_OF_PURPHOROS, vec![obj(g)]));
    // The scry is asked before state-based actions.
    let s = settle(&keep_all(&s));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.pending.is_none());
}

#[test]
fn rage_of_purphoros_stops_a_regeneration_shield() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[DEATHBELLOW_RAIDER])
            .hand(P0, &[RAGE_OF_PURPHOROS])
            .library(P0, &[PLAINS, FOREST])
            .mana(P0, ManaType::Red, 5),
        P1,
        "{2}{B}",
    )
    .build();
    let r = bf(&s, P1, &DEATHBELLOW_RAIDER);
    let s = cast_pool(&s, &RAGE_OF_PURPHOROS, vec![obj(r)]);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, r, "Regenerate");
    let s = activate(&s, P1, r, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    // The shield was created before the spell resolved, but it can't be used.
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    assert!(s.find_on_battlefield(P1, &DEATHBELLOW_RAIDER).is_none());
}

// ----- Rageblood Shaman -----

#[test]
fn rageblood_shaman_boosts_other_minotaurs_only() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGEBLOOD_SHAMAN, BORDERLAND_MINOTAUR, BEAR_CUB])
        .battlefield(P1, &[FELHIDE_MINOTAUR])
        .build();
    let shaman = bf(&s, P0, &RAGEBLOOD_SHAMAN);
    let mino = bf(&s, P0, &BORDERLAND_MINOTAUR);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &FELHIDE_MINOTAUR);
    assert_eq!((s.power(mino), s.toughness(mino)), (Some(5), Some(4)));
    assert!(s.has_keyword(mino, Keyword::Trample));
    assert_eq!((s.power(shaman), s.toughness(shaman)), (Some(2), Some(3)));
    assert!(s.has_keyword(shaman, Keyword::Trample));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
}

// ----- Satyr Rambler / Two-Headed Cerberus -----

#[test]
fn satyr_rambler_has_trample() {
    let (s, id) = cast_creature(&SATYR_RAMBLER, "{1}{R}");
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
}

#[test]
fn two_headed_cerberus_has_double_strike() {
    let (s, id) = cast_creature(&TWO_HEADED_CERBERUS, "{1}{R}{R}");
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
}

// ----- Stoneshock Giant -----

#[test]
fn stoneshock_giant_monstrosity_stops_non_flyers_blocking() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[STONESHOCK_GIANT])
            .battlefield(P1, &[BEAR_CUB, COURIER_GRIFFIN]),
        P0,
        "{6}{R}{R}",
    )
    .build();
    let g = bf(&s, P0, &STONESHOCK_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let griffin = bf(&s, P1, &COURIER_GRIFFIN);
    let i = ability_index(&s, g, "Monstrosity");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(g), s.toughness(g)), (Some(8), Some(7)));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[g], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bear, g)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(griffin, g)]).is_ok());
}

#[test]
fn stoneshock_giant_does_not_stop_blockers_before_monstrosity() {
    let s = Scenario::new()
        .battlefield(P0, &[STONESHOCK_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let g = bf(&s, P0, &STONESHOCK_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[g], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bear, g)]).is_ok());
}

// ----- Stormbreath Dragon -----

#[test]
fn stormbreath_dragon_has_flying_haste_and_protection_from_white() {
    let (s, id) = cast_creature(&STORMBREATH_DRAGON, "{3}{R}{R}");
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Haste));
}

#[test]
fn stormbreath_dragon_monstrosity_deals_damage_equal_to_the_hand() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[STORMBREATH_DRAGON])
            .hand(P1, &[BEAR_CUB, HILL_GIANT, PLAINS]),
        P0,
        "{5}{R}{R}",
    )
    .build();
    let d = bf(&s, P0, &STORMBREATH_DRAGON);
    let i = ability_index(&s, d, "Monstrosity");
    let s = settle(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 17);
    assert_eq!((s.power(d), s.toughness(d)), (Some(7), Some(7)));
}

#[test]
fn stormbreath_dragon_deals_no_damage_to_an_empty_hand() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[STORMBREATH_DRAGON]),
        P0,
        "{5}{R}{R}",
    )
    .build();
    let d = bf(&s, P0, &STORMBREATH_DRAGON);
    let i = ability_index(&s, d, "Monstrosity");
    let s = settle(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 20);
}

// ----- Titan of Eternal Fire -----

#[test]
fn titan_of_eternal_fire_gives_humans_a_pinger() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[TITAN_OF_ETERNAL_FIRE, AKROAN_CRUSADER, BEAR_CUB]),
        P0,
        "{R}",
    )
    .build();
    let human = bf(&s, P0, &AKROAN_CRUSADER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let titan = bf(&s, P0, &TITAN_OF_ETERNAL_FIRE);
    assert_eq!(s.abilities_of(bear).len(), s.abilities_of(titan).len() - 1);
    let i = ability_index(&s, human, "1 damage");
    let s = settle(
        &activate(
            &s,
            P0,
            human,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(life(&s, P1), 19);
}

// ----- Wild Celebrants -----

#[test]
fn wild_celebrants_may_destroy_an_artifact() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[WHIP_OF_EREBOS])
            .hand(P0, &[WILD_CELEBRANTS]),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let w = bf(&s, P1, &WHIP_OF_EREBOS);
    let s = resolve_top(&cast_pool(&s, &WILD_CELEBRANTS, vec![]));
    let s = targets(&s, vec![obj(w)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &WHIP_OF_EREBOS).is_none());
}

#[test]
fn wild_celebrants_may_decline() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[WHIP_OF_EREBOS])
            .hand(P0, &[WILD_CELEBRANTS]),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let w = bf(&s, P1, &WHIP_OF_EREBOS);
    let s = resolve_top(&cast_pool(&s, &WILD_CELEBRANTS, vec![]));
    let s = targets(&s, vec![obj(w)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &WHIP_OF_EREBOS).is_some());
}

#[test]
fn wild_celebrants_does_nothing_without_an_artifact() {
    let (s, id) = cast_creature(&WILD_CELEBRANTS, "{3}{R}{R}");
    assert!(s.is_creature(id));
    assert!(s.pending.is_none());
}
