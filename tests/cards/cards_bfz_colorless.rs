//! Behaviour tests for the colorless Battle for Zendikar (BFZ) cards.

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

fn scion() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("bfz-c-scion"),
        "Test Scion",
        "{0}",
        &["Eldrazi", "Scion"],
        1,
        1,
    )
}

fn declare(attacker: ObjectId) -> GameAction {
    GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker,
            target: AttackTarget::Player(P1),
        }],
    )
    .build()
}

// ----- Bane of Bala Ged -----

#[test]
fn bane_of_bala_ged_makes_the_defender_exile_two_permanents() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BANE_OF_BALA_GED])
        .battlefield(P1, &[BEAR_CUB, FOREST, ISLAND])
        .build();
    let b = bf(&s, P0, &BANE_OF_BALA_GED);
    let forest = bf(&s, P1, &FOREST);
    let island = bf(&s, P1, &ISLAND);
    let s = act(&s, declare(b));
    let s = resolve_top(&s);
    // The defending player chooses.
    let s = choose(&s, P1, vec![forest, island]);
    assert!(s.object(forest).is_none() && s.object(island).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Breaker of Armies -----

#[test]
fn breaker_of_armies_forces_every_able_creature_to_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BREAKER_OF_ARMIES])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let b = bf(&s, P0, &BREAKER_OF_ARMIES);
    let s = advance_until(&act(&s, declare(b)), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let cubs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let refuse = |blocks: Vec<BlockDeclaration>| {
        apply(
            &s,
            GameAction::declare_blockers(P1, blocks).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(refuse(vec![]).is_err(), "no block at all");
    assert!(
        refuse(vec![BlockDeclaration {
            blocker: cubs[0],
            attacker: b
        }])
        .is_err(),
        "only one blocks"
    );
    assert!(
        refuse(
            cubs.iter()
                .map(|c| BlockDeclaration {
                    blocker: *c,
                    attacker: b
                })
                .collect()
        )
        .is_ok()
    );
}

// ----- Conduit of Ruin -----

#[test]
fn conduit_of_ruin_finds_a_big_colorless_creature_and_discounts_the_first_creature() {
    let s = Scenario::new()
        .hand(P0, &[CONDUIT_OF_RUIN])
        .library(P0, &[BEAR_CUB, ELDRAZI_DEVASTATOR, FOREST])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let dev = find_in_library(&s, P0, &ELDRAZI_DEVASTATOR).unwrap();
    let s = cast_pool(&s, &CONDUIT_OF_RUIN, vec![]);
    let s = resolve_top(&s); // its cast trigger
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![dev]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Eldrazi Devastator");
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &CONDUIT_OF_RUIN).is_some());
    // The first creature spell each turn costs {2} less: not the second.
    let s = Scenario::new()
        .battlefield(P0, &[CONDUIT_OF_RUIN])
        .hand(P0, &[ELDRAZI_DEVASTATOR, ELDRAZI_DEVASTATOR])
        .mana(P0, ManaType::Colorless, 12)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ELDRAZI_DEVASTATOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).mana_pool.total(),
        6,
        "paid {{6}} for the first"
    );
    assert!(try_cast(&s, P0, &ELDRAZI_DEVASTATOR, vec![], Payment::from_pool()).is_err());
}

// ----- Deathless Behemoth -----

#[test]
fn deathless_behemoth_returns_for_two_scions() {
    let s = Scenario::new()
        .graveyard(P0, &[DEATHLESS_BEHEMOTH])
        .permanent(P0, scion())
        .permanent(P0, scion())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let g = s.find_in_graveyard(P0, &DEATHLESS_BEHEMOTH).unwrap();
    let scions: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Test Scion")
        .map(|o| o.id)
        .collect();
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, g, "Sacrifice two");
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::default()
    };
    // Two Eldrazi Scions, not a Bear.
    assert!(activate(&s, P0, g, i, vec![], pay(&[scions[0], cub])).is_err());
    let s = settle(&activate(&s, P0, g, i, vec![], pay(&scions)).unwrap());
    assert!(s.find_in_hand(P0, &DEATHLESS_BEHEMOTH).is_some());
}

// ----- Desolation Twin -----

#[test]
fn desolation_twin_makes_a_ten_ten_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[DESOLATION_TWIN])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let s = cast_pool(&s, &DESOLATION_TWIN, vec![]);
    // The trigger resolves before the spell does.
    let s = resolve_top(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Eldrazi Token")
            .count(),
        1
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &DESOLATION_TWIN).is_some());
}

// ----- Endless One, Eldrazi Devastator -----

#[test]
fn endless_one_enters_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[ENDLESS_ONE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &ENDLESS_ONE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let e = bf(&s, P0, &ENDLESS_ONE);
    assert_eq!((s.power(e), s.toughness(e)), (Some(3), Some(3)));
}

#[test]
fn eldrazi_devastator_tramples() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_DEVASTATOR])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &ELDRAZI_DEVASTATOR), Keyword::Trample));
}

// ----- Gruesome Slaughter -----

#[test]
fn gruesome_slaughter_lets_colorless_creatures_tap_to_deal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_DEVASTATOR, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GRUESOME_SLAUGHTER])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let dev = bf(&s, P0, &ELDRAZI_DEVASTATOR);
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GRUESOME_SLAUGHTER, vec![]));
    let has_ability = |id: ObjectId| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    };
    assert!(has_ability(dev));
    assert!(!has_ability(mine), "a green creature doesn't get it");
    let i = ability_index(&s, dev, "deals damage equal to its power");
    let s = settle(&activate(&s, P0, dev, i, vec![obj(theirs)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

// ----- Kozilek's Channeler -----

#[test]
fn kozileks_channeler_adds_two_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[KOZILEKS_CHANNELER])
        .build();
    let k = bf(&s, P0, &KOZILEKS_CHANNELER);
    let i = s
        .abilities_of(k)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = act(&s, GameAction::activate(P0, k, i).build());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

// ----- Oblivion Sower -----

#[test]
fn oblivion_sower_takes_lands_the_opponent_exiled() {
    let s = Scenario::new()
        .hand(P0, &[OBLIVION_SOWER])
        .library(
            P1,
            &[FOREST, BEAR_CUB, ISLAND, FOREST, MOUNTAIN, GIANT_GROWTH],
        )
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = cast_pool(&s, &OBLIVION_SOWER, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // Four cards exiled: Forest, Bear Cub, Island, Forest. Take the lands.
    let lands: Vec<ObjectId> = s
        .exile
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .map(|o| o.card.is_land() && o.owner == P1)
                .unwrap_or(false)
        })
        .collect();
    assert_eq!(lands.len(), 3);
    let s = choose(&s, P0, lands);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_land())
            .count(),
        3
    );
    assert_eq!(s.player(P1).library.len(), 2);
}

// ----- Scour from Existence -----

#[test]
fn scour_from_existence_exiles_any_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[SCOUR_FROM_EXISTENCE])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let f = bf(&s, P1, &FOREST);
    let s = settle(&cast_pool(&s, &SCOUR_FROM_EXISTENCE, vec![obj(f)]));
    assert!(s.object(f).is_none());
    assert!(s.find_in_graveyard(P1, &FOREST).is_none());
}

// ----- Titan's Presence -----

#[test]
fn titans_presence_exiles_if_power_is_at_most_the_revealed_cards() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[TITANS_PRESENCE, ELDRAZI_DEVASTATOR, ENDLESS_ONE])
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let reveal = |s: &GameState, card: &OracleId| {
        let c = s.find_in_hand(P0, card).unwrap();
        Payment {
            additional: vec![AdditionalCost::Reveal(c)],
            ..Payment::from_pool()
        }
    };
    // Revealing the 8-power Devastator: the Bear (power 2) is exiled.
    let s = build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let pay = reveal(&s, &ELDRAZI_DEVASTATOR);
    let s = settle(&cast(&s, P0, &TITANS_PRESENCE, vec![obj(cub)], pay));
    assert!(s.object(cub).is_none());
    // Revealing the 0-power Endless One: not.
    let s = build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let pay = reveal(&s, &ENDLESS_ONE);
    let s = settle(&cast(&s, P0, &TITANS_PRESENCE, vec![obj(cub)], pay));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    // A card that isn't colorless can't be revealed.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TITANS_PRESENCE, GIANT_GROWTH])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let pay = reveal(&s, &GIANT_GROWTH);
    assert!(try_cast(&s, P0, &TITANS_PRESENCE, vec![obj(cub)], pay).is_err());
}

// ----- Ulamog, the Ceaseless Hunger -----

#[test]
fn ulamog_exiles_two_permanents_when_cast_and_mills_when_attacking() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, ISLAND])
        .hand(P0, &[ULAMOG_THE_CEASELESS_HUNGER])
        .mana(P0, ManaType::Colorless, 10)
        .unknown_library(P1, 30)
        .build();
    let f = bf(&s, P1, &FOREST);
    let i = bf(&s, P1, &ISLAND);
    let s = cast_pool(&s, &ULAMOG_THE_CEASELESS_HUNGER, vec![]);
    let s = choose_targets(&s, P0, vec![obj(f), obj(i)]);
    let s = settle(&s);
    assert!(s.object(f).is_none() && s.object(i).is_none());
    let u = bf(&s, P0, &ULAMOG_THE_CEASELESS_HUNGER);
    assert!(s.has_keyword(u, Keyword::Indestructible));
    // Attacking: the defender exiles the top twenty cards.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ULAMOG_THE_CEASELESS_HUNGER])
        .unknown_library(P1, 30)
        .build();
    let u = bf(&s, P0, &ULAMOG_THE_CEASELESS_HUNGER);
    let s = settle(&act(&s, declare(u)));
    assert_eq!(s.player(P1).library.len(), 10);
}

// ----- Aligned Hedron Network -----

#[test]
fn aligned_hedron_network_exiles_big_creatures_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_DEVASTATOR, BEAR_CUB])
        .battlefield(P1, &[PLATED_CRUSHER])
        .hand(P0, &[ALIGNED_HEDRON_NETWORK, SHATTER])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast_pool(&s, &ALIGNED_HEDRON_NETWORK, vec![]));
    assert!(s.find_on_battlefield(P0, &ELDRAZI_DEVASTATOR).is_none());
    assert!(s.find_on_battlefield(P1, &PLATED_CRUSHER).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let net = bf(&s, P0, &ALIGNED_HEDRON_NETWORK);
    let s = settle(&cast_pool(&s, &SHATTER, vec![obj(net)]));
    assert!(s.find_on_battlefield(P0, &ELDRAZI_DEVASTATOR).is_some());
    assert!(s.find_on_battlefield(P1, &PLATED_CRUSHER).is_some());
}

// ----- Equipment -----

#[test]
fn hedron_blade_gives_deathtouch_when_blocked_by_a_colorless_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HEDRON_BLADE, P0, &BEAR_CUB)
        .battlefield(P1, &[ELDRAZI_DEVASTATOR])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(cub), Some(3));
    let s = advance_until(&act(&s, declare(cub)), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let dev = bf(&s, P1, &ELDRAZI_DEVASTATOR);
    let s = block(&s, P1, dev, cub);
    let s = settle(&s);
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
}

#[test]
fn pathway_arrows_ping_and_tap_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &PATHWAY_ARROWS, P0, &BEAR_CUB)
        .battlefield(P1, &[ELDRAZI_DEVASTATOR, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let dev = bf(&s, P1, &ELDRAZI_DEVASTATOR);
    let theirs = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let i = ability_index(&s, cub, "1 damage");
    let t = settle(&activate(&s, P0, cub, i, vec![obj(dev)], Payment::from_pool()).unwrap());
    assert!(t.object(dev).unwrap().tapped);
    assert_eq!(t.object(dev).unwrap().damage, 1);
    let mut u = s.clone();
    u.player_mut(P0).mana_pool.add(ManaType::Colorless, 0);
    let u = settle(&activate(&u, P0, cub, i, vec![obj(theirs)], Payment::from_pool()).unwrap());
    assert!(
        !u.object(theirs).unwrap().tapped,
        "a green creature isn't tapped"
    );
}

#[test]
fn pilgrims_eye_fetches_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[PILGRIMS_EYE])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let f = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast_pool(&s, &PILGRIMS_EYE, vec![]));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![f]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let eye = bf(&s, P0, &PILGRIMS_EYE);
    assert!(s.has_keyword(eye, Keyword::Flying));
    assert!(
        s.characteristics(eye)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
}

#[test]
fn slab_hammer_returns_a_land_for_plus_two_plus_two() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .attached(P0, &SLAB_HAMMER, P0, &BEAR_CUB)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = act(&s, declare(cub));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![s.find_on_battlefield(P0, &FOREST).unwrap()])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.power(cub), Some(4));
}

/// Blight Herder: casting it may put two cards an opponent owns from exile
/// into the graveyard for three Eldrazi Scions; with one, nothing is
/// asked.
#[test]
fn blight_herder_processes_two_for_scions() {
    let cast_with = |exiled: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[BLIGHT_HERDER])
            .exile(P1, exiled)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        resolve_top(&cast(&s, P0, &BLIGHT_HERDER, vec![], Payment::from_pool()))
    };
    let s = cast_with(&[FOREST]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let s = cast_with(&[FOREST, LIGHTNING_BOLT]);
    let picks = exiled_owned_by(&s, P1);
    let s = accept_and_choose(&s, P0, picks);
    assert_eq!(
        s.find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::ELDRAZI_SCION)
            .len(),
        3
    );
    assert!(exiled_owned_by(&s, P1).is_empty());
}

/// Ruin Processor: casting it may process for 5 life.
#[test]
fn ruin_processor_processes_for_life() {
    let s = Scenario::new()
        .hand(P0, &[RUIN_PROCESSOR])
        .exile(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &RUIN_PROCESSOR, vec![], Payment::from_pool()));
    let picks = exiled_owned_by(&s, P1);
    let s = accept_and_choose(&s, P0, picks);
    assert_eq!(s.player(P0).life, 25);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

/// Ulamog's Despoiler: as it enters, it may put two cards an opponent owns
/// from exile into the graveyard to enter with four +1/+1 counters.
#[test]
fn ulamogs_despoiler_enters_bigger() {
    let s = Scenario::new()
        .hand(P0, &[ULAMOGS_DESPOILER])
        .exile(P1, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ULAMOGS_DESPOILER,
        vec![],
        Payment::from_pool(),
    ));
    let picks = exiled_owned_by(&s, P1);
    let s = choose(&s, P0, picks);
    let me = s.find_on_battlefield(P0, &ULAMOGS_DESPOILER).unwrap();
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert!(exiled_owned_by(&s, P1).is_empty());
}

// ----- Devoid Eldrazi (colorless by 702.114a, with a colored mana cost) -----

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn scion_count(s: &GameState, p: PlayerId) -> usize {
    s.find_all_on_battlefield(p, &mtg_engine::cards::token_ids::ELDRAZI_SCION)
        .len()
}

/// Rule 702.114a: a devoid card has no color in every zone.
fn assert_colorless_in_hand(s: &GameState, p: PlayerId, card: &OracleId) {
    let id = s.find_in_hand(p, card).unwrap();
    assert!(s.characteristics(id).unwrap().colors.is_empty());
}

/// Casts `card` from P0's hand with the pool and resolves everything.
fn cast_settle(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    settle(&cast_pool(s, card, t))
}

/// P1 (with a Lightning Bolt and a Mountain's worth of mana in the pool)
/// bolts `target`, and the Bolt resolves.
fn bolt(s: &GameState, target: Target) -> GameState {
    let mut s = s.clone();
    s.priority = Some(P1);
    settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

fn sac(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::default()
    }
}

fn scion_ids(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Test Scion")
        .map(|o| o.id)
        .collect()
}

#[test]
fn incubator_drone_makes_a_scion() {
    let s = Scenario::new()
        .hand(P0, &[INCUBATOR_DRONE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert_colorless_in_hand(&s, P0, &INCUBATOR_DRONE);
    let s = cast_settle(&s, &INCUBATOR_DRONE, vec![]);
    let d = bf(&s, P0, &INCUBATOR_DRONE);
    assert!(s.characteristics(d).unwrap().colors.is_empty());
    assert_eq!(scion_count(&s, P0), 1);
}

#[test]
fn eyeless_watcher_makes_two_scions() {
    let s = Scenario::new()
        .hand(P0, &[EYELESS_WATCHER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert_colorless_in_hand(&s, P0, &EYELESS_WATCHER);
    let s = cast_settle(&s, &EYELESS_WATCHER, vec![]);
    assert_eq!(scion_count(&s, P0), 2);
}

#[test]
fn brood_monitor_makes_three_scions() {
    let s = Scenario::new()
        .hand(P0, &[BROOD_MONITOR])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_settle(&s, &BROOD_MONITOR, vec![]);
    assert_eq!(scion_count(&s, P0), 3);
}

#[test]
fn call_the_scions_makes_two_scions() {
    let s = Scenario::new()
        .hand(P0, &[CALL_THE_SCIONS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &CALL_THE_SCIONS);
    let s = cast_settle(&s, &CALL_THE_SCIONS, vec![]);
    assert_eq!(scion_count(&s, P0), 2);
    assert!(s.find_in_graveyard(P0, &CALL_THE_SCIONS).is_some());
}

/// A Scion's mana ability: sacrifice it for {C}.
#[test]
fn a_scion_sacrifices_itself_for_colorless_mana() {
    let s = Scenario::new()
        .hand(P0, &[CALL_THE_SCIONS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settle(&s, &CALL_THE_SCIONS, vec![]);
    let id = s.find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::ELDRAZI_SCION)[0];
    let i = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = act(&s, GameAction::activate(P0, id, i).build());
    assert_eq!(scion_count(&s, P0), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

#[test]
fn blisterpod_leaves_a_scion_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BLISTERPOD])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let p = bf(&s, P0, &BLISTERPOD);
    assert!(s.characteristics(p).unwrap().colors.is_empty());
    let s = bolt(&s, obj(p));
    assert!(s.find_in_graveyard(P0, &BLISTERPOD).is_some());
    assert_eq!(scion_count(&s, P0), 1);
}

#[test]
fn vestige_of_emrakul_is_a_colorless_trampler() {
    let s = Scenario::new()
        .hand(P0, &[VESTIGE_OF_EMRAKUL])
        .battlefield(P0, &[VESTIGE_OF_EMRAKUL])
        .build();
    assert_colorless_in_hand(&s, P0, &VESTIGE_OF_EMRAKUL);
    let v = bf(&s, P0, &VESTIGE_OF_EMRAKUL);
    assert!(s.has_keyword(v, Keyword::Trample));
    assert_eq!((s.power(v), s.toughness(v)), (Some(3), Some(4)));
}

/// Tide Drifter: other colorless creatures get +0/+1; not itself, not a
/// colored creature (a devoid creature is colorless).
#[test]
fn tide_drifter_pumps_other_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TIDE_DRIFTER,
                INCUBATOR_DRONE,
                GRIZZLY_BEARS,
                ELDRAZI_DEVASTATOR,
            ],
        )
        .battlefield(P1, &[INCUBATOR_DRONE])
        .build();
    let id = |p, c: &OracleId| bf(&s, p, c);
    let drifter = id(P0, &TIDE_DRIFTER);
    assert_eq!((s.power(drifter), s.toughness(drifter)), (Some(0), Some(5)));
    let drone = id(P0, &INCUBATOR_DRONE);
    assert_eq!((s.power(drone), s.toughness(drone)), (Some(2), Some(4)));
    let bears = id(P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    let dev = id(P0, &ELDRAZI_DEVASTATOR);
    assert_eq!(s.toughness(dev), Some(10));
    // Only creatures you control.
    let theirs = id(P1, &INCUBATOR_DRONE);
    assert_eq!(s.toughness(theirs), Some(3));
}

#[test]
fn drowner_of_hope_makes_scions_and_sacrifices_them_to_tap() {
    let s = Scenario::new()
        .hand(P0, &[DROWNER_OF_HOPE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = cast_settle(&s, &DROWNER_OF_HOPE, vec![]);
    assert_eq!(scion_count(&s, P0), 2);
    let d = bf(&s, P0, &DROWNER_OF_HOPE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, d, "Tap target creature");
    let scion = s.find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::ELDRAZI_SCION)[0];
    // Sacrificing the Scion to the cost doesn't also make mana.
    let t = settle(&activate(&s, P0, d, i, vec![obj(bears)], sac(&[scion])).unwrap());
    assert!(t.object(bears).unwrap().tapped);
    assert_eq!(scion_count(&t, P0), 1);
    assert_eq!(t.player(P0).mana_pool.total(), 0);
    // Only an Eldrazi Scion: not Drowner itself.
    assert!(activate(&s, P0, d, i, vec![obj(bears)], sac(&[d])).is_err());
}

#[test]
fn drowner_of_hope_sacrifices_any_scion_not_a_lone_eldrazi() {
    let s = Scenario::new()
        .battlefield(P0, &[DROWNER_OF_HOPE, ELDRAZI_DEVASTATOR])
        .permanent(P0, scion())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let d = bf(&s, P0, &DROWNER_OF_HOPE);
    let dev = bf(&s, P0, &ELDRAZI_DEVASTATOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, d, "Tap target creature");
    // An Eldrazi that isn't a Scion doesn't pay.
    assert!(activate(&s, P0, d, i, vec![obj(bears)], sac(&[dev])).is_err());
    let scion = scion_ids(&s, P0)[0];
    assert!(activate(&s, P0, d, i, vec![obj(bears)], sac(&[scion])).is_ok());
}

#[test]
fn brood_butcher_makes_a_scion_and_shrinks_for_a_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[BROOD_BUTCHER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_settle(&s, &BROOD_BUTCHER, vec![]);
    assert_eq!(scion_count(&s, P0), 1);
    // {B}{G}, sacrifice a creature: -2/-2.
    let s = Scenario::new()
        .battlefield(P0, &[BROOD_BUTCHER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, ELDRAZI_DEVASTATOR])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let b = bf(&s, P0, &BROOD_BUTCHER);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, b, "-2/-2");
    // Their creature can't be sacrificed.
    assert!(activate(&s, P0, b, i, vec![obj(theirs)], sac(&[theirs])).is_err());
    let t = settle(&activate(&s, P0, b, i, vec![obj(theirs)], sac(&[mine])).unwrap());
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn catacomb_sifter_makes_a_scion_and_scries_for_other_creatures_dying() {
    let s = Scenario::new()
        .hand(P0, &[CATACOMB_SIFTER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settle(&s, &CATACOMB_SIFTER, vec![]);
    assert_eq!(scion_count(&s, P0), 1);
    let s = Scenario::new()
        .battlefield(P0, &[CATACOMB_SIFTER, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .unknown_library(P0, 3)
        .build();
    let sifter = bf(&s, P0, &CATACOMB_SIFTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // Another creature you control dies: scry 1.
    let t = bolt(&s, obj(bears));
    assert!(matches!(
        t.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    // The Sifter itself dying doesn't scry.
    let t = bolt(&s, obj(sifter));
    assert!(t.find_in_graveyard(P0, &CATACOMB_SIFTER).is_some());
    assert!(t.pending.is_none());
}

#[test]
fn from_beyond_makes_a_scion_each_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FROM_BEYOND])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(scion_count(&s, P0), 1);
}

#[test]
fn from_beyond_fetches_an_eldrazi_card() {
    let s = Scenario::new()
        .battlefield(P0, &[FROM_BEYOND])
        .library(P0, &[BEAR_CUB, ELDRAZI_DEVASTATOR])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let f = bf(&s, P0, &FROM_BEYOND);
    let i = ability_index(&s, f, "Search your library");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], sac(&[])).unwrap());
    assert!(s.find_in_graveyard(P0, &FROM_BEYOND).is_some());
    // Only the Eldrazi card is a candidate.
    let eldrazi = find_in_library(&s, P0, &ELDRAZI_DEVASTATOR).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = if s.pending.is_some() {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![cub]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        choose(&s, P0, vec![eldrazi])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ELDRAZI_DEVASTATOR).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

/// P1 (the active player) casts `card` with the pool and passes priority:
/// P0 may respond with the spell still on the stack (the returned id).
fn p1_casts(s: &GameState, card: &OracleId, targets: Vec<Target>) -> (GameState, ObjectId) {
    let s = cast(s, P1, card, targets, Payment::from_pool());
    let spell = spell_at(&s, 0);
    (act(&s, GameAction::pass(P1)), spell)
}

fn test_creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &[],
        power,
        toughness,
    )
}

#[test]
fn horribly_awry_counters_a_cheap_creature_spell_and_exiles_it() {
    let s = Scenario::new()
        .hand(P0, &[HORRIBLY_AWRY])
        .hand(P1, &[BEAR_CUB, MAHAMOTI_DJINN, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Colorless, 8)
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    assert_colorless_in_hand(&s, P0, &HORRIBLY_AWRY);
    // Mana value 2: countered, and exiled instead of going to the graveyard.
    let (t, cub) = p1_casts(&s, &BEAR_CUB, vec![]);
    let t = settle(&cast_pool(&t, &HORRIBLY_AWRY, vec![obj(cub)]));
    assert!(t.find_in_graveyard(P1, &BEAR_CUB).is_none());
    exiled(&t, &BEAR_CUB);
    // Mana value 6 and a noncreature spell are illegal targets.
    let (t, djinn) = p1_casts(&s, &MAHAMOTI_DJINN, vec![]);
    assert!(
        try_cast(
            &t,
            P0,
            &HORRIBLY_AWRY,
            vec![obj(djinn)],
            Payment::from_pool()
        )
        .is_err()
    );
    let (t, bolt) = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert!(
        try_cast(
            &t,
            P0,
            &HORRIBLY_AWRY,
            vec![obj(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn spell_shrivel_counters_unless_its_controller_pays_four() {
    // (P1's mana left after the Bolt, whether that pays)
    for (left, pays) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .hand(P0, &[SPELL_SHRIVEL])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .mana(P1, ManaType::Red, 1 + left)
            .active_player(P1)
            .build();
        let (t, bolt) = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
        let t = resolve_top(&cast_pool(&t, &SPELL_SHRIVEL, vec![obj(bolt)]));
        // Declining always counters, and exiles the spell.
        let c = pay(&t, P1, None);
        exiled(&c, &LIGHTNING_BOLT);
        assert!(c.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
        let paid = apply(
            &t,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool()),
            },
            &ApplyFlags::NONE,
        );
        assert_eq!(paid.is_ok(), pays, "{left} mana left");
        if let Ok(paid) = paid {
            let paid = settle(&paid);
            assert_eq!(life(&paid, P0), 17);
            assert!(paid.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
        }
    }
}

#[test]
fn complete_disregard_exiles_a_creature_with_power_three_or_less() {
    let s = Scenario::new()
        .hand(P0, &[COMPLETE_DISREGARD])
        .battlefield(P1, &[GRIZZLY_BEARS, MAHAMOTI_DJINN])
        .permanent(P1, test_creature("Three", 3, 3))
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &COMPLETE_DISREGARD);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let three = s.permanents().find(|o| o.card.name == "Three").unwrap().id;
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    // Power 5 is illegal.
    assert!(
        try_cast(
            &s,
            P0,
            &COMPLETE_DISREGARD,
            vec![obj(djinn)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(&cast_pool(&s, &COMPLETE_DISREGARD, vec![obj(three)]));
    assert!(t.object(three).is_none_or(|o| o.zone != Zone::Battlefield));
    exiled(&t, &OracleId::new("test-Three"));
    let t = settle(&cast_pool(&s, &COMPLETE_DISREGARD, vec![obj(bears)]));
    exiled(&t, &GRIZZLY_BEARS);
}

#[test]
fn grip_of_desolation_exiles_a_creature_and_a_land() {
    let s = Scenario::new()
        .hand(P0, &[GRIP_OF_DESOLATION])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    // Both targets are required, each of its own kind.
    assert!(
        try_cast(
            &s,
            P0,
            &GRIP_OF_DESOLATION,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &GRIP_OF_DESOLATION,
            vec![obj(bears), obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(&cast_pool(
        &s,
        &GRIP_OF_DESOLATION,
        vec![obj(bears), obj(forest)],
    ));
    exiled(&t, &GRIZZLY_BEARS);
    exiled(&t, &FOREST);
}

#[test]
fn grave_birthing_exiles_a_card_makes_a_scion_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[GRAVE_BIRTHING])
        .graveyard(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .build();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let t = cast_pool(&s, &GRAVE_BIRTHING, vec![Target::Player(P1)]);
    let t = resolve_top(&t);
    // The opponent chooses which card to exile.
    assert!(matches!(
        t.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let t = choose(&t, P1, vec![cub]);
    exiled(&t, &BEAR_CUB);
    assert!(t.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(scion_count(&t, P0), 1);
    assert_eq!(t.player(P0).hand.len(), 1);
}

#[test]
fn grave_birthing_still_pays_off_with_an_empty_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GRAVE_BIRTHING])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .build();
    let t = settle(&cast_pool(&s, &GRAVE_BIRTHING, vec![Target::Player(P1)]));
    assert_eq!(scion_count(&t, P0), 1);
    assert_eq!(t.player(P0).hand.len(), 1);
}

#[test]
fn transgress_the_mind_exiles_a_card_with_mana_value_three_or_more() {
    let s = Scenario::new()
        .hand(P0, &[TRANSGRESS_THE_MIND])
        .hand(P1, &[BEAR_CUB, MAHAMOTI_DJINN, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let djinn = s.find_in_hand(P1, &MAHAMOTI_DJINN).unwrap();
    let t = resolve_top(&cast_pool(
        &s,
        &TRANSGRESS_THE_MIND,
        vec![Target::Player(P1)],
    ));
    // The cheap card isn't a candidate.
    assert!(
        apply(
            &t,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![cub]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = choose(&t, P0, vec![djinn]);
    exiled(&t, &MAHAMOTI_DJINN);
    assert_eq!(t.player(P1).hand.len(), 2);
}

#[test]
fn transgress_the_mind_finds_nothing_in_a_hand_of_cheap_cards() {
    let s = Scenario::new()
        .hand(P0, &[TRANSGRESS_THE_MIND])
        .hand(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = settle(&cast_pool(
        &s,
        &TRANSGRESS_THE_MIND,
        vec![Target::Player(P1)],
    ));
    assert!(t.pending.is_none());
    assert_eq!(t.player(P1).hand.len(), 2);
    assert!(t.exile.is_empty());
}

#[test]
fn touch_of_the_void_exiles_a_creature_that_would_die_this_turn() {
    // Dies to the damage: exiled.
    let s = Scenario::new()
        .hand(P0, &[TOUCH_OF_THE_VOID])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &TOUCH_OF_THE_VOID);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = settle(&cast_pool(&s, &TOUCH_OF_THE_VOID, vec![obj(bears)]));
    exiled(&t, &GRIZZLY_BEARS);
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    // Survives the damage, then dies later in the turn for another reason:
    // still exiled.
    let s = Scenario::new()
        .hand(P0, &[TOUCH_OF_THE_VOID, LIGHTNING_BOLT])
        .battlefield(P1, &[MAHAMOTI_DJINN])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    let t = settle(&cast_pool(&s, &TOUCH_OF_THE_VOID, vec![obj(djinn)]));
    assert!(t.find_on_battlefield(P1, &MAHAMOTI_DJINN).is_some());
    let t = settle(&cast_pool(&t, &LIGHTNING_BOLT, vec![obj(djinn)]));
    exiled(&t, &MAHAMOTI_DJINN);
    // A player takes 3.
    let s = Scenario::new()
        .hand(P0, &[TOUCH_OF_THE_VOID])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = settle(&cast_pool(&s, &TOUCH_OF_THE_VOID, vec![Target::Player(P1)]));
    assert_eq!(life(&t, P1), 17);
}

#[test]
fn turn_against_steals_untaps_and_gives_haste() {
    let s = Scenario::new()
        .hand(P0, &[TURN_AGAINST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let mut s = s;
    s.object_mut(bears).unwrap().tapped = true;
    let t = settle(&cast_pool(&s, &TURN_AGAINST, vec![obj(bears)]));
    assert_eq!(t.object(bears).unwrap().controller, P0);
    assert!(!t.object(bears).unwrap().tapped);
    assert!(t.has_keyword(bears, Keyword::Haste));
    // Control returns at end of turn.
    let t = advance_until(&t, |s| s.turn.step == Step::End);
    let t = advance_until(&t, |s| s.turn.number == 2);
    assert_eq!(t.object(bears).unwrap().controller, P1);
}

#[test]
fn serpentine_spike_deals_two_three_and_four_and_exiles() {
    let s = Scenario::new()
        .hand(P0, &[SERPENTINE_SPIKE])
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, MAHAMOTI_DJINN, ELDRAZI_DEVASTATOR, BEAR_CUB],
        )
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    let dev = bf(&s, P1, &ELDRAZI_DEVASTATOR);
    // Each target must be a different creature.
    assert!(
        try_cast(
            &s,
            P0,
            &SERPENTINE_SPIKE,
            vec![obj(bears), obj(bears), obj(djinn)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &SERPENTINE_SPIKE,
            vec![obj(bears), obj(djinn), obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    // 2 to the Bears (dies, exiled), 3 to the Djinn, 4 to the Devastator.
    let t = settle(&cast_pool(
        &s,
        &SERPENTINE_SPIKE,
        vec![obj(bears), obj(djinn), obj(dev)],
    ));
    exiled(&t, &GRIZZLY_BEARS);
    assert_eq!(t.object(djinn).unwrap().damage, 3);
    assert_eq!(t.object(dev).unwrap().damage, 4);
}

fn cast_modes(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    modes: Vec<usize>,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
    )
}

#[test]
fn brutal_expulsion_modes_alone_and_together() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BRUTAL_EXPULSION])
            .battlefield(P1, &[GRIZZLY_BEARS, MAHAMOTI_DJINN])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    assert_colorless_in_hand(&s, P0, &BRUTAL_EXPULSION);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    // Mode one: return the creature.
    let t = settle(&cast_modes(
        &s,
        &BRUTAL_EXPULSION,
        vec![obj(bears)],
        vec![0],
    ));
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // Mode two: 2 damage, exiled when it dies.
    let t = settle(&cast_modes(
        &s,
        &BRUTAL_EXPULSION,
        vec![obj(bears)],
        vec![1],
    ));
    exiled(&t, &GRIZZLY_BEARS);
    // Both: bounce one creature, damage another; a creature that survives
    // the damage and dies later this turn is exiled too.
    let t = settle(&cast_modes(
        &s,
        &BRUTAL_EXPULSION,
        vec![obj(djinn), obj(bears)],
        vec![0, 1],
    ));
    assert!(t.find_in_hand(P1, &MAHAMOTI_DJINN).is_some());
    exiled(&t, &GRIZZLY_BEARS);
}

#[test]
fn brutal_expulsion_returns_a_spell_to_its_owners_hand() {
    let s = Scenario::new()
        .hand(P0, &[BRUTAL_EXPULSION])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let (t, bolt) = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let t = settle(&cast_modes(&t, &BRUTAL_EXPULSION, vec![obj(bolt)], vec![0]));
    // Not countered: back in its owner's hand, and it didn't resolve.
    assert!(t.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(life(&t, P0), 20);
}

#[test]
fn crumble_to_dust_exiles_a_nonbasic_land_and_its_namesakes() {
    let s = Scenario::new()
        .hand(P0, &[CRUMBLE_TO_DUST])
        .battlefield(P1, &[EVOLVING_WILDS, FOREST])
        .graveyard(P1, &[EVOLVING_WILDS])
        .hand(P1, &[EVOLVING_WILDS, BEAR_CUB])
        .library(P1, &[BEAR_CUB, EVOLVING_WILDS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert_colorless_in_hand(&s, P0, &CRUMBLE_TO_DUST);
    let wilds = bf(&s, P1, &EVOLVING_WILDS);
    let forest = bf(&s, P1, &FOREST);
    // A basic land is illegal.
    assert!(
        try_cast(
            &s,
            P0,
            &CRUMBLE_TO_DUST,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast_pool(&s, &CRUMBLE_TO_DUST, vec![obj(wilds)]));
    // Any number of the copies: take all three.
    let ids: Vec<ObjectId> = t
        .player(P1)
        .graveyard
        .iter()
        .chain(t.player(P1).hand.iter())
        .chain(t.player(P1).library.iter())
        .copied()
        .filter(|id| t.object(*id).unwrap().card.oracle_id.as_ref() == Some(&EVOLVING_WILDS))
        .collect();
    assert_eq!(ids.len(), 3);
    let t = choose(&t, P0, ids);
    assert_eq!(
        t.exile
            .iter()
            .filter(|id| t.object(**id).unwrap().card.oracle_id.as_ref() == Some(&EVOLVING_WILDS))
            .count(),
        4
    );
    assert!(t.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(find_in_library(&t, P1, &BEAR_CUB).is_some());
}

#[test]
fn unnatural_aggression_fights_and_exiles_the_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[UNNATURAL_AGGRESSION])
        .battlefield(P0, &[ELDRAZI_DEVASTATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let dev = bf(&s, P0, &ELDRAZI_DEVASTATOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // The second target must be an opponent's creature.
    assert!(
        try_cast(
            &s,
            P0,
            &UNNATURAL_AGGRESSION,
            vec![obj(dev), obj(dev)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(&cast_pool(
        &s,
        &UNNATURAL_AGGRESSION,
        vec![obj(dev), obj(bears)],
    ));
    exiled(&t, &GRIZZLY_BEARS);
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn unnatural_aggression_exiles_a_survivor_that_dies_later_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[UNNATURAL_AGGRESSION, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[MAHAMOTI_DJINN])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    let t = settle(&cast_pool(
        &s,
        &UNNATURAL_AGGRESSION,
        vec![obj(mine), obj(djinn)],
    ));
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P1, &MAHAMOTI_DJINN).is_some());
    // 2 from the fight, 3 and 3 from the Bolts.
    let t = settle(&cast_pool(&t, &LIGHTNING_BOLT, vec![obj(djinn)]));
    let t = settle(&cast_pool(&t, &LIGHTNING_BOLT, vec![obj(djinn)]));
    exiled(&t, &MAHAMOTI_DJINN);
}

/// P1 casts Lightning Bolt at `creature` and it resolves.
fn bolt_resolved(s: &GameState, creature: ObjectId) -> GameState {
    let mut s = s.clone();
    s.priority = Some(P1);
    settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(creature)],
        Payment::from_pool(),
    ))
}

#[test]
fn swarm_surge_pumps_all_and_gives_colorless_creatures_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[SWARM_SURGE])
        .battlefield(P0, &[GRIZZLY_BEARS, INCUBATOR_DRONE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &SWARM_SURGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let drone = bf(&s, P0, &INCUBATOR_DRONE);
    let cub = bf(&s, P1, &BEAR_CUB);
    let t = settle(&cast_pool(&s, &SWARM_SURGE, vec![]));
    assert_eq!(t.power(bears), Some(4));
    assert_eq!(t.power(drone), Some(4));
    assert_eq!(t.power(cub), Some(s.power(cub).unwrap()));
    assert!(t.has_keyword(drone, Keyword::FirstStrike));
    assert!(!t.has_keyword(bears, Keyword::FirstStrike));
    assert!(!t.has_keyword(cub, Keyword::FirstStrike));
}

#[test]
fn adverse_conditions_taps_two_creatures_keeps_them_tapped_and_makes_a_scion() {
    let s = Scenario::new()
        .hand(P0, &[ADVERSE_CONDITIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, MAHAMOTI_DJINN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    assert_colorless_in_hand(&s, P0, &ADVERSE_CONDITIONS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    // Up to two targets: three is refused.
    assert!(
        try_cast(
            &s,
            P0,
            &ADVERSE_CONDITIONS,
            vec![obj(bears), obj(cub), obj(djinn)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(&cast_pool(
        &s,
        &ADVERSE_CONDITIONS,
        vec![obj(bears), obj(cub)],
    ));
    assert_eq!(scion_count(&t, P0), 1);
    assert!(t.object(bears).unwrap().tapped && t.object(cub).unwrap().tapped);
    assert!(!t.object(djinn).unwrap().tapped);
    // Their controller's next untap step: they stay tapped; the one after,
    // they untap.
    let t = advance_until(&t, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(t.object(bears).unwrap().tapped && t.object(cub).unwrap().tapped);
    let t = advance_until(&t, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert!(!t.object(bears).unwrap().tapped && !t.object(cub).unwrap().tapped);
}

/// Ruling: it can be cast with no targets, and gives its Scion.
#[test]
fn adverse_conditions_with_no_targets_still_makes_a_scion() {
    let s = Scenario::new()
        .hand(P0, &[ADVERSE_CONDITIONS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = settle(&cast_pool(&s, &ADVERSE_CONDITIONS, vec![]));
    assert_eq!(scion_count(&t, P0), 1);
}

/// Ruling: if every target became illegal, the spell doesn't resolve, so no
/// Scion.
#[test]
fn adverse_conditions_fizzles_when_every_target_is_gone() {
    let s = Scenario::new()
        .hand(P0, &[ADVERSE_CONDITIONS])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = cast_pool(&s, &ADVERSE_CONDITIONS, vec![obj(bears)]);
    let t = act(&t, GameAction::pass(P0));
    let t = settle(&cast(
        &t,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(scion_count(&t, P0), 0);
}

/// Ruling: one target going away doesn't change the others' damage.
#[test]
fn serpentine_spike_keeps_the_damage_for_the_remaining_targets() {
    let s = Scenario::new()
        .hand(P0, &[SERPENTINE_SPIKE])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS, MAHAMOTI_DJINN, ELDRAZI_DEVASTATOR])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    let dev = bf(&s, P1, &ELDRAZI_DEVASTATOR);
    let t = cast_pool(
        &s,
        &SERPENTINE_SPIKE,
        vec![obj(bears), obj(djinn), obj(dev)],
    );
    let t = act(&t, GameAction::pass(P0));
    let t = settle(&cast(
        &t,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let t = settle(&t);
    assert_eq!(t.object(djinn).unwrap().damage, 3);
    assert_eq!(t.object(dev).unwrap().damage, 4);
}

/// Ruling: a permanent that's both a land and a creature can be chosen for
/// both targets.
#[test]
fn grip_of_desolation_can_target_a_land_creature_twice() {
    let s = Scenario::new()
        .hand(P0, &[GRIP_OF_DESOLATION])
        .battlefield(P1, &[DRYAD_ARBOR])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let arbor = bf(&s, P1, &DRYAD_ARBOR);
    let t = settle(&cast_pool(
        &s,
        &GRIP_OF_DESOLATION,
        vec![obj(arbor), obj(arbor)],
    ));
    exiled(&t, &DRYAD_ARBOR);
}

#[test]
fn silent_skimmer_drains_two_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_SKIMMER])
        .unknown_library(P1, 3)
        .build();
    let id = bf(&s, P0, &SILENT_SKIMMER);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.characteristics(id).unwrap().colors.is_empty());
    let s = to_declare_attackers(&s);
    let s = settle(&attack(&s, P0, &[id], P1));
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn skitterskin_cant_block_and_regenerates_only_with_another_colorless_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SKITTERSKIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let skin = bf(&s, P0, &SKITTERSKIN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = attack(&s, P1, &[bears], P0);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P0, &[(skin, bears)]).is_err());
    // Regeneration needs another colorless creature.
    let build = |others: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SKITTERSKIN])
            .battlefield(P0, others)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = build(&[GRIZZLY_BEARS]);
    let skin = bf(&s, P0, &SKITTERSKIN);
    let i = ability_index(&s, skin, "Regenerate");
    assert!(activate(&s, P0, skin, i, vec![], Payment::from_pool()).is_err());
    let s = build(&[INCUBATOR_DRONE]);
    let skin = bf(&s, P0, &SKITTERSKIN);
    assert!(activate(&s, P0, skin, i, vec![], Payment::from_pool()).is_ok());
}

/// Ruling: once activated, it resolves even if the other colorless creature
/// is gone.
#[test]
fn skitterskin_regeneration_still_resolves_after_the_other_creature_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[SKITTERSKIN, INCUBATOR_DRONE])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let skin = bf(&s, P0, &SKITTERSKIN);
    let drone = bf(&s, P0, &INCUBATOR_DRONE);
    let i = ability_index(&s, skin, "Regenerate");
    let t = activate(&s, P0, skin, i, vec![], Payment::from_pool()).unwrap();
    let t = act(&t, GameAction::pass(P0));
    // In response they kill the other colorless creature...
    let t = bolt_resolved(&t, drone);
    assert!(t.find_in_graveyard(P0, &INCUBATOR_DRONE).is_some());
    // ...the ability still creates its regeneration shield.
    let t = settle(&t);
    let t = bolt_resolved(&t, skin);
    assert!(t.find_on_battlefield(P0, &SKITTERSKIN).is_some());
}

#[test]
fn smothering_abomination_sacrifices_itself_alone_and_draws() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SMOTHERING_ABOMINATION])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SMOTHERING_ABOMINATION), Keyword::Flying));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let hand = s.player(P0).hand.len();
    let s = settle(&s);
    // The only creature: it must sacrifice itself, and that draws.
    assert!(s.find_in_graveyard(P0, &SMOTHERING_ABOMINATION).is_some());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn smothering_abomination_sacrifices_a_creature_of_your_choice() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SMOTHERING_ABOMINATION, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SMOTHERING_ABOMINATION).is_some());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn barrage_tyrant_sacrifices_another_colorless_creature_for_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BARRAGE_TYRANT, INCUBATOR_DRONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = bf(&s, P0, &BARRAGE_TYRANT);
    let drone = bf(&s, P0, &INCUBATOR_DRONE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, t, "Sacrifice another colorless");
    // Not a colored creature, and not itself.
    let target = vec![Target::Player(P1)];
    assert!(activate(&s, P0, t, i, target.clone(), sac(&[bears])).is_err());
    assert!(activate(&s, P0, t, i, target.clone(), sac(&[t])).is_err());
    let u = settle(&activate(&s, P0, t, i, target, sac(&[drone])).unwrap());
    assert!(u.find_in_graveyard(P0, &INCUBATOR_DRONE).is_some());
    assert_eq!(life(&u, P1), 18);
}

#[test]
fn kozileks_sentinel_pumps_for_colorless_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[KOZILEKS_SENTINEL])
        .hand(P0, &[ELDRAZI_SKYSPAWNER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let k = bf(&s, P0, &KOZILEKS_SENTINEL);
    // Devoid is colorless: a colorless spell pumps it.
    let t = resolve_top(&cast_pool(&s, &ELDRAZI_SKYSPAWNER, vec![]));
    assert_eq!(t.power(k), Some(2));
    // A colored spell doesn't.
    let t = resolve_top(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert_eq!(t.power(k), Some(1));
}

#[test]
fn molten_nursery_pings_for_colorless_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLTEN_NURSERY])
        .hand(P0, &[ELDRAZI_SKYSPAWNER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = cast_pool(&s, &ELDRAZI_SKYSPAWNER, vec![]);
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = settle(&t);
    assert_eq!(life(&t, P1), 19);
    // A colored spell: nothing triggers.
    let t = cast_pool(&s, &BEAR_CUB, vec![]);
    assert!(t.pending.is_none());
    assert_eq!(t.stack.len(), 1);
}

#[test]
fn nettle_drone_pings_and_untaps_on_colorless_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[NETTLE_DRONE])
        .hand(P0, &[ELDRAZI_SKYSPAWNER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let d = bf(&s, P0, &NETTLE_DRONE);
    let i = ability_index(&s, d, "1 damage to each opponent");
    let t = settle(&activate(&s, P0, d, i, vec![], Payment::default()).unwrap());
    assert_eq!(life(&t, P1), 19);
    assert!(t.object(d).unwrap().tapped);
    // A colored spell leaves it tapped; a colorless one untaps it.
    let u = settle(&cast_pool(&t, &BEAR_CUB, vec![]));
    assert!(u.object(d).unwrap().tapped);
    let u = settle(&cast_pool(&t, &ELDRAZI_SKYSPAWNER, vec![]));
    assert!(!u.object(d).unwrap().tapped);
}

#[test]
fn dust_stalker_returns_at_end_step_unless_another_colorless_creature() {
    let to_end = |others: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[DUST_STALKER])
            .battlefield(P0, others)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        assert!(s.has_keyword(bf(&s, P0, &DUST_STALKER), Keyword::Haste));
        advance_until(&s, |s| s.turn.step == Step::End)
    };
    // Alone: the trigger returns it to hand.
    let t = advance_until(&to_end(&[]), |s| !s.stack.is_empty());
    let t = settle(&t);
    assert!(t.find_in_hand(P0, &DUST_STALKER).is_some());
    // With another colorless creature: no trigger.
    let t = to_end(&[INCUBATOR_DRONE]);
    assert!(t.stack.is_empty());
    assert!(t.find_on_battlefield(P0, &DUST_STALKER).is_some());
    // A colored creature doesn't count.
    let t = to_end(&[GRIZZLY_BEARS]);
    assert!(!t.stack.is_empty());
}

#[test]
fn forerunner_of_slaughter_gives_haste_to_a_colorless_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FORERUNNER_OF_SLAUGHTER, INCUBATOR_DRONE, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let f = bf(&s, P0, &FORERUNNER_OF_SLAUGHTER);
    let drone = bf(&s, P0, &INCUBATOR_DRONE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, f, "gains haste");
    assert!(activate(&s, P0, f, i, vec![obj(bears)], Payment::from_pool()).is_err());
    let t = settle(&activate(&s, P0, f, i, vec![obj(drone)], Payment::from_pool()).unwrap());
    assert!(t.has_keyword(drone, Keyword::Haste));
    // Itself is colorless too.
    let t = settle(&activate(&t, P0, f, i, vec![obj(f)], Payment::from_pool()).unwrap());
    assert!(t.has_keyword(f, Keyword::Haste));
}

#[test]
fn herald_of_kozilek_discounts_colorless_spells_by_one() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_KOZILEK])
        .hand(P0, &[ELDRAZI_SKYSPAWNER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    // {2}{U} costs {1}{U}; the colored {1}{G} gets no discount.
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &ELDRAZI_SKYSPAWNER, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn sire_of_stagnation_exiles_and_draws_when_an_opponents_land_enters() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SIRE_OF_STAGNATION])
        .hand(P1, &[FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let hand = s.player(P0).hand.len();
    let t = settle(&play_land(&s, P1, &FOREST));
    assert_eq!(t.player(P1).library.len(), 8);
    assert_eq!(exiled_owned_by(&t, P1).len(), 2);
    assert_eq!(t.player(P0).hand.len(), hand + 2);
}

#[test]
fn sire_of_stagnation_ignores_its_controllers_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[SIRE_OF_STAGNATION])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let t = settle(&play_land(&s, P0, &FOREST));
    assert!(t.exile.is_empty());
    assert_eq!(t.player(P0).hand.len(), 0);
}

/// Rules 120.3 / 615.6: a creature whose damage is all prevented (Cho-Manno)
/// isn't dealt damage this way, so it dies as usual.
#[test]
fn touch_of_the_void_leaves_a_creature_it_dealt_no_damage_alone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TOUCH_OF_THE_VOID, MURDER])
        .battlefield(P1, &[CHO_MANNO_REVOLUTIONARY])
        .build();
    let cho = Target::Object(bf(&s, P1, &CHO_MANNO_REVOLUTIONARY));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &TOUCH_OF_THE_VOID,
        vec![cho],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![cho], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &CHO_MANNO_REVOLUTIONARY).is_some());
}

/// Rules 120.3 / 615.6: a creature whose damage is all prevented (Cho-Manno)
/// isn't dealt damage this way, so it dies as usual.
#[test]
fn serpentine_spike_leaves_a_creature_it_dealt_no_damage_alone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SERPENTINE_SPIKE, MURDER])
        .battlefield(P1, &[CHO_MANNO_REVOLUTIONARY, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let cho = Target::Object(bf(&s, P1, &CHO_MANNO_REVOLUTIONARY));
    let others = [&HILL_GIANT, &GRIZZLY_BEARS].map(|c| Target::Object(bf(&s, P1, c)));
    let targets = vec![cho, others[0], others[1]];
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SERPENTINE_SPIKE,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 2);
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![cho], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &CHO_MANNO_REVOLUTIONARY).is_some());
}

/// Rules 120.3 / 614.9: the creature that's tapped is the one dealt the
/// damage, when that isn't the target.
#[test]
fn pathway_arrows_taps_what_the_damage_was_dealt_to() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, PATHWAY_ARROWS])
        .battlefield(P1, &[NOMADS_EN_KOR, ORNITHOPTER])
        .build();
    let (bears, arrows) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &PATHWAY_ARROWS));
    let (nomads, thopter) = (bf(&s, P1, &NOMADS_EN_KOR), bf(&s, P1, &ORNITHOPTER));
    let equip = ability_index(&s, arrows, "Equip");
    let on = vec![Target::Object(bears)];
    let s = resolve_top(&activate(&s, P0, arrows, equip, on, Payment::from_pool()).unwrap());
    let shoot = queries::abilities_for(&s, bears, P0, None)[0].index;
    let at = vec![Target::Object(nomads)];
    let s = activate(&s, P0, bears, shoot, at, Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let to = vec![Target::Object(thopter)];
    let s = resolve_stack(&activate(&s, P1, nomads, 0, to, Payment::default()).unwrap());
    let is = |id| (s.object(id).unwrap().damage, s.object(id).unwrap().tapped);
    assert_eq!((is(nomads), is(thopter)), ((0, false), (1, true)));
}
