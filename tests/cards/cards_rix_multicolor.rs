//! Rivals of Ixalan (RIX): multicolored cards and the planeswalker deck's
//! mono-black cards, the transforming enchantments included.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Passes until the stack is empty (or a decision is pending).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn loyalty_of(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn bolt(s: &GameState, target: Target) -> GameState {
    cast(s, P0, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
}

fn alive(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

/// Activates the loyalty ability of P0's `card` whose text contains `text`.
fn loyalty(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    activate(s, P0, id, i, targets, Payment::default()).unwrap()
}

/// The index of `source`'s `n`th mana ability.
fn mana_index(s: &GameState, source: ObjectId, n: usize) -> usize {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .nth(n)
        .map(|(i, _)| i)
        .unwrap()
}

/// Whether the permanent shows its back face.
fn transformed(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id)
        .unwrap()
        .types
        .contains(&CardType::Land)
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn to_declare_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

// ----- Angrath, the Flame-Chained -----------------------------------------

#[test]
fn angrath_the_flame_chained_plus_one_makes_them_discard_and_lose_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_THE_FLAME_CHAINED])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = resolve_top(&loyalty(&s, &ANGRATH_THE_FLAME_CHAINED, "+1:", vec![]));
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).life, 18);
    let id = s
        .find_on_battlefield(P0, &ANGRATH_THE_FLAME_CHAINED)
        .unwrap();
    assert_eq!(loyalty_of(&s, id), 5);
}

#[test]
fn angrath_the_flame_chained_minus_three_steals_a_creature_for_the_turn() {
    for (card, sacrificed) in [(GRIZZLY_BEARS, true), (HILL_GIANT, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ANGRATH_THE_FLAME_CHAINED])
            .battlefield_tapped(P1, std::slice::from_ref(&card))
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let target = s.find_on_battlefield(P1, &card).unwrap();
        let s = resolve_top(&loyalty(
            &s,
            &ANGRATH_THE_FLAME_CHAINED,
            "−3:",
            vec![Target::Object(target)],
        ));
        let stolen = s.find_on_battlefield(P0, &card).unwrap();
        assert!(!s.object(stolen).unwrap().tapped);
        assert!(s.has_keyword(stolen, Keyword::Haste));
        // At the next end step it is sacrificed if its mana value is 3 or
        // less; otherwise it goes home with the turn.
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = settle(&s);
        assert_eq!(s.find_on_battlefield(P0, &card).is_none(), sacrificed);
        assert_eq!(s.find_in_graveyard(P1, &card).is_some(), sacrificed);
    }
}

#[test]
fn angrath_the_flame_chained_minus_eight_counts_their_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_THE_FLAME_CHAINED])
        .counters(P0, &ANGRATH_THE_FLAME_CHAINED, CounterKind::Loyalty, 4)
        .graveyard(P1, &[FOREST, ISLAND, MOUNTAIN])
        .graveyard(P0, &[PLAINS])
        .build();
    let s = resolve_top(&loyalty(&s, &ANGRATH_THE_FLAME_CHAINED, "−8:", vec![]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Atzocan Seer -------------------------------------------------------

#[test]
fn atzocan_seer_taps_for_any_color_and_returns_a_dinosaur() {
    let s = Scenario::new()
        .battlefield(P0, &[ATZOCAN_SEER])
        .graveyard(P0, &[RAPTOR_COMPANION, GRIZZLY_BEARS])
        .build();
    let seer = s.find_on_battlefield(P0, &ATZOCAN_SEER).unwrap();
    let mana = activate_for_mana(
        &s,
        P0,
        seer,
        mana_index(&s, seer, 0),
        Payment::default(),
        ManaType::Red,
    )
    .unwrap();
    assert_eq!(mana.player(P0).mana_pool.total(), 1);
    let raptor = s.find_in_graveyard(P0, &RAPTOR_COMPANION).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, seer, "Return target Dinosaur");
    assert!(
        activate(
            &s,
            P0,
            seer,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "Dinosaur cards only"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            seer,
            i,
            vec![Target::Object(raptor)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &RAPTOR_COMPANION).is_some());
    assert!(
        s.find_on_battlefield(P0, &ATZOCAN_SEER).is_none(),
        "sacrificed"
    );
}

// ----- Azor, the Lawbringer -----------------------------------------------

#[test]
fn azor_stops_their_instants_and_pays_x_to_gain_and_draw() {
    let s = Scenario::new()
        .hand(P0, &[AZOR_THE_LAWBRINGER])
        .hand(P1, &[LIGHTNING_BOLT, HILL_GIANT])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &AZOR_THE_LAWBRINGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&mountains[..1])
        )
        .is_err()
    );
    assert!(try_cast(&s, P1, &HILL_GIANT, vec![], Payment::tap(&mountains[..4])).is_ok());
}

#[test]
fn azor_attack_trigger_pays_x_for_life_and_cards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[AZOR_THE_LAWBRINGER, PLAINS, PLAINS, PLAINS, ISLAND, ISLAND],
        )
        .unknown_library(P0, 8)
        .build();
    let azor = s.find_on_battlefield(P0, &AZOR_THE_LAWBRINGER).unwrap();
    let mut lands = s.find_all_on_battlefield(P0, &PLAINS);
    lands.extend(s.find_all_on_battlefield(P0, &ISLAND));
    let s = resolve_top(&attack(&s, P0, &[azor], P1));
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    let paid = pay(&s, P0, Some(Payment::tap(&lands)));
    // Five lands: {X}{W}{U}{U} with X = 2.
    assert_eq!(paid.player(P0).life, 22);
    assert_eq!(paid.player(P0).hand.len(), 2);
}

// ----- Deadeye Brawler ----------------------------------------------------

#[test]
fn deadeye_brawler_draws_on_combat_damage_with_the_citys_blessing() {
    for (lands, drawn) in [(9, 1), (3, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[DEADEYE_BRAWLER])
            .battlefield(P0, &vec![ISLAND; lands])
            .unknown_library(P0, 5)
            .build();
        let me = s.find_on_battlefield(P0, &DEADEYE_BRAWLER).unwrap();
        assert!(s.has_keyword(me, Keyword::Deathtouch));
        let s = hit_unblocked(&s, me);
        let s = settle(&s);
        assert_eq!(s.player(P0).hand.len(), drawn, "{lands} lands");
    }
}

// ----- Dire Fleet Neckbreaker ---------------------------------------------

#[test]
fn dire_fleet_neckbreaker_pumps_attacking_pirates_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[DIRE_FLEET_NECKBREAKER, GRIZZLY_BEARS])
        .battlefield(P1, &[GOBLIN_TRAILBLAZER])
        .build();
    let neck = s.find_on_battlefield(P0, &DIRE_FLEET_NECKBREAKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GOBLIN_TRAILBLAZER).unwrap();
    assert_eq!(s.power(neck), Some(3), "not attacking");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[neck, bears], P1);
    assert_eq!(s.power(neck), Some(5));
    assert_eq!(s.power(bears), Some(2), "not a Pirate");
    assert_eq!(s.power(theirs), Some(2), "not yours");
}

// ----- Elenda, the Dusk Rose ----------------------------------------------

#[test]
fn elenda_grows_when_another_creature_dies_and_leaves_vampires_for_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ELENDA_THE_DUSK_ROSE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let elenda = s.find_on_battlefield(P0, &ELENDA_THE_DUSK_ROSE).unwrap();
    assert!(s.has_keyword(elenda, Keyword::Lifelink));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&bolt(&s, Target::Object(bears)));
    assert_eq!(counters_on(&s, elenda), 1);
    // Another bolt kills the 2/2 Elenda: two 1/1 Vampire tokens.
    let s = settle(&bolt(&s, Target::Object(elenda)));
    assert!(s.find_on_battlefield(P0, &ELENDA_THE_DUSK_ROSE).is_none());
    let vampires: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Vampire Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(vampires.len(), 2);
    assert!(s.has_keyword(vampires[0], Keyword::Lifelink));
}

// ----- Huatli, Radiant Champion -------------------------------------------

#[test]
fn huatli_radiant_champion_plus_one_and_minus_one_count_your_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HUATLI_RADIANT_CHAMPION, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let huatli = s.find_on_battlefield(P0, &HUATLI_RADIANT_CHAMPION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let up = resolve_top(&loyalty(&s, &HUATLI_RADIANT_CHAMPION, "+1:", vec![]));
    // 3 + 1 (the cost) + 2 (one per creature you control).
    assert_eq!(loyalty_of(&up, huatli), 3 + 1 + 2);
    let down = resolve_top(&loyalty(
        &s,
        &HUATLI_RADIANT_CHAMPION,
        "−1:",
        vec![Target::Object(giant)],
    ));
    assert_eq!(down.power(giant), Some(5), "+2/+2 for two creatures");
    let down = resolve_top(&loyalty(
        &s,
        &HUATLI_RADIANT_CHAMPION,
        "−1:",
        vec![Target::Object(bears)],
    ));
    assert_eq!(down.power(bears), Some(4));
}

#[test]
fn huatli_radiant_champion_emblem_draws_for_entering_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HUATLI_RADIANT_CHAMPION])
        .counters(P0, &HUATLI_RADIANT_CHAMPION, CounterKind::Loyalty, 5)
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&loyalty(&s, &HUATLI_RADIANT_CHAMPION, "−8:", vec![]));
    assert!(
        s.find_on_battlefield(P0, &HUATLI_RADIANT_CHAMPION)
            .is_none()
    );
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Jungle Creeper -----------------------------------------------------

#[test]
fn jungle_creeper_returns_from_the_graveyard_for_five_mana() {
    let s = Scenario::new()
        .graveyard(P0, &[JUNGLE_CREEPER])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let id = s.find_in_graveyard(P0, &JUNGLE_CREEPER).unwrap();
    let i = ability_index(&s, id, "Return this card");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &JUNGLE_CREEPER).is_some());
}

// ----- Kumena, Tyrant of Orazca -------------------------------------------

#[test]
fn kumena_taps_merfolk_for_its_three_abilities() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KUMENA_TYRANT_OF_ORAZCA,
                SWORN_GUARDIAN,
                SWORN_GUARDIAN,
                SWORN_GUARDIAN,
                SWORN_GUARDIAN,
                GRIZZLY_BEARS,
            ],
        )
        .unknown_library(P0, 5)
        .build();
    let kumena = s.find_on_battlefield(P0, &KUMENA_TYRANT_OF_ORAZCA).unwrap();
    let merfolk = s.find_all_on_battlefield(P0, &SWORN_GUARDIAN);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let tap = |ids: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::default()
    };
    // Draw a card: three untapped Merfolk (Kumena is one).
    let i = ability_index(&s, kumena, "Draw a card");
    assert!(
        activate(
            &s,
            P0,
            kumena,
            i,
            vec![],
            tap(&[merfolk[0], merfolk[1], bears])
        )
        .is_err()
    );
    let drawn = resolve_top(
        &activate(
            &s,
            P0,
            kumena,
            i,
            vec![],
            tap(&[kumena, merfolk[0], merfolk[1]]),
        )
        .unwrap(),
    );
    assert_eq!(drawn.player(P0).hand.len(), 1);
    // Counters: five untapped Merfolk, one on each Merfolk.
    let i = ability_index(&s, kumena, "+1/+1 counter");
    let grown = resolve_top(
        &activate(
            &s,
            P0,
            kumena,
            i,
            vec![],
            tap(&[kumena, merfolk[0], merfolk[1], merfolk[2], merfolk[3]]),
        )
        .unwrap(),
    );
    for id in merfolk.iter().chain([&kumena]) {
        assert_eq!(counters_on(&grown, *id), 1);
    }
    assert_eq!(counters_on(&grown, bears), 0);
    // Unblockable: tap another untapped Merfolk (not Kumena itself).
    let i = ability_index(&s, kumena, "can't be blocked");
    assert!(activate(&s, P0, kumena, i, vec![], tap(&[kumena])).is_err());
    assert!(activate(&s, P0, kumena, i, vec![], tap(&[merfolk[0]])).is_ok());
}

// ----- Legion Lieutenant / Merfolk Mistbinder -----------------------------

#[test]
fn legion_lieutenant_and_merfolk_mistbinder_pump_only_other_tribe_members() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LEGION_LIEUTENANT,
                VAMPIRE_CHAMPION,
                MERFOLK_MISTBINDER,
                SWORN_GUARDIAN,
            ],
        )
        .battlefield(P1, &[VAMPIRE_REVENANT, SWORN_GUARDIAN])
        .build();
    let stat = |s: &GameState, p: PlayerId, c: &OracleId| {
        let id = s.find_on_battlefield(p, c).unwrap();
        (s.power(id), s.toughness(id))
    };
    assert_eq!(stat(&s, P0, &LEGION_LIEUTENANT), (Some(2), Some(2)));
    assert_eq!(stat(&s, P0, &VAMPIRE_CHAMPION), (Some(4), Some(4)));
    assert_eq!(stat(&s, P1, &VAMPIRE_REVENANT), (Some(3), Some(1)));
    assert_eq!(stat(&s, P0, &MERFOLK_MISTBINDER), (Some(2), Some(2)));
    let guardians: Vec<_> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&SWORN_GUARDIAN))
        .map(|o| (o.controller, s.power(o.id)))
        .collect();
    assert!(guardians.contains(&(P0, Some(2))));
    assert!(guardians.contains(&(P1, Some(1))));
}

// ----- Raging Regisaur ----------------------------------------------------

#[test]
fn raging_regisaur_pings_any_target_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAGING_REGISAUR])
        .build();
    let me = s.find_on_battlefield(P0, &RAGING_REGISAUR).unwrap();
    let s = attack(&s, P0, &[me], P1);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}

// ----- Relentless Raptor --------------------------------------------------

#[test]
fn relentless_raptor_must_attack_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[RELENTLESS_RAPTOR])
        .build();
    let me = s.find_on_battlefield(P0, &RELENTLESS_RAPTOR).unwrap();
    assert!(s.has_keyword(me, Keyword::Vigilance));
    let s = to_declare_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[me], P1);
    assert!(!s.object(me).unwrap().tapped, "vigilance");
}

#[test]
fn relentless_raptor_must_block_if_able() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RELENTLESS_RAPTOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&attack(&s, P1, &[bears], P0), GameAction::pass(P1));
    let s = to_declare_blockers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Resplendent Griffin ------------------------------------------------

#[test]
fn resplendent_griffin_grows_when_attacking_with_the_citys_blessing() {
    for (lands, counters) in [(9, 1), (3, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[RESPLENDENT_GRIFFIN])
            .battlefield(P0, &vec![ISLAND; lands])
            .build();
        let me = s.find_on_battlefield(P0, &RESPLENDENT_GRIFFIN).unwrap();
        assert!(s.has_keyword(me, Keyword::Flying));
        let s = to_declare_attackers(&s);
        let s = settle(&attack(&s, P0, &[me], P1));
        assert_eq!(counters_on(&s, me), counters, "{lands} lands");
    }
}

// ----- Siegehorn Ceratops -------------------------------------------------

#[test]
fn siegehorn_ceratops_gets_two_counters_when_it_survives_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGEHORN_CERATOPS])
        .hand(P0, &[SHAKE_THE_FOUNDATIONS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let me = s.find_on_battlefield(P0, &SIEGEHORN_CERATOPS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHAKE_THE_FOUNDATIONS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, me), 2);
    assert_eq!(s.power(me), Some(4));
}

#[test]
fn siegehorn_ceratops_gets_nothing_if_the_damage_kills_it() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGEHORN_CERATOPS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &SIEGEHORN_CERATOPS).unwrap();
    let s = settle(&bolt(&s, Target::Object(me)));
    assert!(!alive(&s, me));
}

// ----- Storm Fleet Sprinter -----------------------------------------------

#[test]
fn storm_fleet_sprinter_has_haste_and_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_FLEET_SPRINTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield(P0, &STORM_FLEET_SPRINTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(me, Keyword::Haste));
    let s = to_declare_attackers(&s);
    let s = act(&attack(&s, P0, &[me], P1), GameAction::pass(P0));
    let s = to_declare_blockers(&s);
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: me,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

// ----- Zacama, Primal Calamity --------------------------------------------

#[test]
fn zacama_untaps_your_lands_when_cast_and_has_three_abilities() {
    let s = Scenario::new()
        .hand(P0, &[ZACAMA_PRIMAL_CALAMITY])
        .battlefield_tapped(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ZACAMA_PRIMAL_CALAMITY,
        vec![],
        Payment::from_pool(),
    ));
    let zacama = s.find_on_battlefield(P0, &ZACAMA_PRIMAL_CALAMITY).unwrap();
    for land in s.find_all_on_battlefield(P0, &FOREST) {
        assert!(!s.object(land).unwrap().tapped);
    }
    for kw in [Keyword::Reach, Keyword::Vigilance, Keyword::Trample] {
        assert!(s.has_keyword(zacama, kw));
    }
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, zacama, "3 damage");
    let mut s = s;
    s.players[0].mana_pool.add(ManaType::Red, 3);
    let hit = resolve_top(
        &activate(
            &s,
            P0,
            zacama,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!alive(&hit, giant));
}

#[test]
fn zacama_destroys_artifacts_and_enchantments_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ZACAMA_PRIMAL_CALAMITY])
        .battlefield(P1, &[KUMENAS_AWAKENING, STRIDER_HARNESS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let z = s.find_on_battlefield(P0, &ZACAMA_PRIMAL_CALAMITY).unwrap();
    let end = s.find_on_battlefield(P1, &KUMENAS_AWAKENING).unwrap();
    let harness = s.find_on_battlefield(P1, &STRIDER_HARNESS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, z, "Destroy target artifact");
    assert!(
        activate(
            &s,
            P0,
            z,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            z,
            i,
            vec![Target::Object(end)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!alive(&s, end));
    assert!(alive(&s, harness));
    let i = ability_index(&s, z, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, z, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn zacama_doesnt_untap_lands_when_it_enters_without_being_cast() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P0, &[ZACAMA_PRIMAL_CALAMITY])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

// ----- Hadana's Climb -----------------------------------------------------

#[test]
fn hadanas_climb_grows_a_creature_each_combat_and_transforms_at_three_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let climb = s
        .find_on_battlefield(P0, &HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA)
        .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
    });
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(counters_on(&s, bears), 3);
    assert!(transformed(&s, climb), "transformed");
}

#[test]
fn hadanas_climb_stays_an_enchantment_below_three_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let climb = s
        .find_on_battlefield(P0, &HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA)
        .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
    });
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(counters_on(&s, bears), 1);
    assert!(!transformed(&s, climb));
}

#[test]
fn winged_temple_of_orazca_gives_flying_and_plus_power() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let temple = s
        .find_on_battlefield(P0, &HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, temple, "gains flying");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            temple,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

// ----- Journey to Eternity ------------------------------------------------

#[test]
fn journey_to_eternity_returns_the_creature_and_comes_back_as_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(
            P0,
            &JOURNEY_TO_ETERNITY_ATZAL_CAVE_OF_ETERNITY,
            P0,
            &GRIZZLY_BEARS,
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&bolt(&s, Target::Object(bears)));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(back != bears, "a new object");
    let land = s
        .find_on_battlefield(P0, &JOURNEY_TO_ETERNITY_ATZAL_CAVE_OF_ETERNITY)
        .unwrap();
    assert!(transformed(&s, land));
    assert!(
        s.characteristics(land)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
}

// ----- Path of Mettle -----------------------------------------------------

#[test]
fn path_of_mettle_pings_creatures_without_the_four_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, RELENTLESS_RAPTOR, DIRE_FLEET_DAREDEVIL],
        )
        .battlefield(P1, &[SAVANNAH_LIONS, STORM_FLEET_SPRINTER])
        .hand(P0, &[PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH,
        vec![],
        Payment::from_pool(),
    ));
    let damage = |p: PlayerId, c: &OracleId| {
        let id = s.find_on_battlefield(p, c).unwrap();
        s.object(id).unwrap().damage
    };
    assert_eq!(damage(P0, &GRIZZLY_BEARS), 1);
    assert_eq!(damage(P0, &RELENTLESS_RAPTOR), 0, "vigilance");
    assert_eq!(damage(P0, &DIRE_FLEET_DAREDEVIL), 0, "first strike");
    assert_eq!(damage(P1, &STORM_FLEET_SPRINTER), 0, "haste");
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "the 2/1 dies"
    );
}

#[test]
fn path_of_mettle_transforms_when_two_such_creatures_attack() {
    for (attackers, transforms) in [(2, true), (1, false)] {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[
                    PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH,
                    RELENTLESS_RAPTOR,
                    DIRE_FLEET_DAREDEVIL,
                    GRIZZLY_BEARS,
                ],
            )
            .build();
        let path = s
            .find_on_battlefield(P0, &PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH)
            .unwrap();
        let raptor = s.find_on_battlefield(P0, &RELENTLESS_RAPTOR).unwrap();
        let daredevil = s.find_on_battlefield(P0, &DIRE_FLEET_DAREDEVIL).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = to_declare_attackers(&s);
        let mut who = vec![raptor, bears];
        if attackers == 2 {
            who.push(daredevil);
        }
        let s = settle(&attack(&s, P0, &who, P1));
        assert_eq!(transformed(&s, path), transforms, "{attackers}");
    }
}

#[test]
fn metzali_pings_opponents_and_destroys_a_random_attacker() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let metzali = s
        .find_on_battlefield(P0, &PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH)
        .unwrap();
    let i = ability_index(&s, metzali, "2 damage to each opponent");
    let s = resolve_top(&activate(&s, P0, metzali, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    // The random-attacker ability needs a creature that attacked.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let metzali = s
        .find_on_battlefield(P0, &PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH)
        .unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let mut s = s;
    s.players[0].mana_pool.add(ManaType::White, 3);
    let i = ability_index(&s, metzali, "at random");
    let s = resolve_top(&activate(&s, P0, metzali, i, vec![], Payment::from_pool()).unwrap());
    assert!(!alive(&s, bears));
}

// ----- Profane Procession -------------------------------------------------

#[test]
fn profane_procession_exiles_creatures_and_transforms_at_three() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let procession = s
        .find_on_battlefield(P0, &PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE)
        .unwrap();
    let i = ability_index(&s, procession, "Exile target creature");
    let mut s = s;
    for (n, card) in [GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT]
        .iter()
        .enumerate()
    {
        let target = s.find_on_battlefield(P1, card).unwrap();
        s = resolve_top(
            &activate(
                &s,
                P0,
                procession,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(transformed(&s, procession), n == 2, "after {}", n + 1);
    }
}

#[test]
fn tomb_of_the_dusk_rose_puts_an_exiled_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let procession = s
        .find_on_battlefield(P0, &PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE)
        .unwrap();
    let i = ability_index(&s, procession, "Exile target creature");
    let mut s = s;
    for card in [GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT] {
        let target = s.find_on_battlefield(P1, &card).unwrap();
        s = resolve_top(
            &activate(
                &s,
                P0,
                procession,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
    }
    // The exiled-with link survives the transformation (712.15).
    s.players[0].mana_pool.add(ManaType::White, 1);
    s.players[0].mana_pool.add(ManaType::Black, 1);
    s.players[0].mana_pool.add(ManaType::Colorless, 2);
    let tomb = s
        .find_on_battlefield(P0, &PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE)
        .unwrap();
    let j = ability_index(&s, tomb, "Put a creature card exiled");
    let s = activate(&s, P0, tomb, j, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let hill = exiled(&s, &HILL_GIANT);
    let s = choose(&s, P0, vec![hill]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

// ----- Storm the Vault ----------------------------------------------------

#[test]
fn storm_the_vault_makes_a_treasure_per_combat_damage_batch() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                STORM_THE_VAULT_VAULT_OF_CATLACAN,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
            ],
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears, lions], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token")
            .count(),
        1,
        "one Treasure for the whole batch"
    );
}

#[test]
fn storm_the_vault_transforms_at_end_step_with_five_artifacts() {
    for (artifacts, transforms) in [(5, true), (4, false)] {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[STORM_THE_VAULT_VAULT_OF_CATLACAN])
            .battlefield(P0, &vec![STRIDER_HARNESS; artifacts])
            .build();
        let vault = s
            .find_on_battlefield(P0, &STORM_THE_VAULT_VAULT_OF_CATLACAN)
            .unwrap();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End && !s.stack.is_empty() || s.turn.step == Step::End
        });
        let s = settle(&s);
        assert_eq!(transformed(&s, vault), transforms, "{artifacts}");
    }
}

// ----- Vraska, Scheming Gorgon --------------------------------------------

#[test]
fn vraska_scheming_gorgon_pumps_destroys_and_ultimates() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_SCHEMING_GORGON, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let up = resolve_top(&loyalty(&s, &VRASKA_SCHEMING_GORGON, "+2:", vec![]));
    assert_eq!(up.power(bears), Some(3));
    assert_eq!(up.power(angel), Some(4), "only yours");
    let kill = resolve_top(&loyalty(
        &s,
        &VRASKA_SCHEMING_GORGON,
        "−3:",
        vec![Target::Object(angel)],
    ));
    assert!(!alive(&kill, angel));
}

#[test]
fn vraska_scheming_gorgon_ultimate_makes_damage_to_an_opponent_win() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_SCHEMING_GORGON, GRIZZLY_BEARS])
        .counters(P0, &VRASKA_SCHEMING_GORGON, CounterKind::Loyalty, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&loyalty(&s, &VRASKA_SCHEMING_GORGON, "−10:", vec![]));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let s = hit_unblocked(&s, bears);
    let s = settle(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

// ----- Vraska's Conquistador / Vraska's Scorn / Vampire Champion ----------

#[test]
fn vraskas_conquistador_drains_when_you_control_a_vraska() {
    for (vraska, life) in [(true, 18), (false, 20)] {
        let mut sc = Scenario::new().battlefield(P0, &[VRASKAS_CONQUISTADOR]);
        if vraska {
            sc = sc.battlefield(P0, &[VRASKA_SCHEMING_GORGON]);
        }
        let s = sc.build();
        let me = s.find_on_battlefield(P0, &VRASKAS_CONQUISTADOR).unwrap();
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[me], P1);
        let s = if vraska {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(s.player(P1).life, life);
        assert_eq!(s.player(P0).life, if vraska { 22 } else { 20 });
    }
}

#[test]
fn vraskas_scorn_drains_four_and_fetches_vraska() {
    let s = Scenario::new()
        .hand(P0, &[VRASKAS_SCORN])
        .library(P0, &[FOREST, VRASKA_SCHEMING_GORGON])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VRASKAS_SCORN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
    // "May search": yes; library only (0), graveyard only (1) or both (2).
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let vraska = find_in_library(&s, P0, &VRASKA_SCHEMING_GORGON).unwrap();
    let s = choose(&s, P0, vec![vraska]);
    assert!(s.find_in_hand(P0, &VRASKA_SCHEMING_GORGON).is_some());
}

#[test]
fn vampire_champion_has_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[VAMPIRE_CHAMPION]).build();
    let id = s.find_on_battlefield(P0, &VAMPIRE_CHAMPION).unwrap();
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

// ----- Angrath, Minotaur Pirate and friends -------------------------------

#[test]
fn angrath_minotaur_pirate_plus_two_pings_the_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_MINOTAUR_PIRATE, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &ANGRATH_MINOTAUR_PIRATE,
        "+2:",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 19);
    assert!(!alive(&s, lions), "1 damage kills the 2/1");
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

#[test]
fn angrath_minotaur_pirate_minus_three_returns_a_pirate() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_MINOTAUR_PIRATE])
        .graveyard(P0, &[GOBLIN_TRAILBLAZER, GRIZZLY_BEARS])
        .build();
    let pirate = s.find_in_graveyard(P0, &GOBLIN_TRAILBLAZER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_on_battlefield(P0, &ANGRATH_MINOTAUR_PIRATE).unwrap();
    let i = ability_index(&s, id, "−3:");
    assert!(
        activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "Pirates only"
    );
    let s = resolve_top(&loyalty(
        &s,
        &ANGRATH_MINOTAUR_PIRATE,
        "−3:",
        vec![Target::Object(pirate)],
    ));
    assert!(s.find_on_battlefield(P0, &GOBLIN_TRAILBLAZER).is_some());
}

#[test]
fn angrath_minotaur_pirate_ultimate_destroys_and_deals_their_total_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_MINOTAUR_PIRATE])
        .counters(P0, &ANGRATH_MINOTAUR_PIRATE, CounterKind::Loyalty, 6)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = resolve_top(&loyalty(
        &s,
        &ANGRATH_MINOTAUR_PIRATE,
        "−11:",
        vec![Target::Player(P1)],
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).life, 15, "2 + 3");
}

#[test]
fn angraths_ambusher_gets_plus_two_with_an_angrath() {
    let with = Scenario::new()
        .battlefield(P0, &[ANGRATHS_AMBUSHER, ANGRATH_MINOTAUR_PIRATE])
        .build();
    let id = with.find_on_battlefield(P0, &ANGRATHS_AMBUSHER).unwrap();
    assert_eq!(with.power(id), Some(4));
    let without = Scenario::new()
        .battlefield(P0, &[ANGRATHS_AMBUSHER, VRASKA_SCHEMING_GORGON])
        .build();
    let id = without.find_on_battlefield(P0, &ANGRATHS_AMBUSHER).unwrap();
    assert_eq!(without.power(id), Some(2));
}

#[test]
fn angraths_fury_destroys_deals_three_and_fetches_angrath() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ANGRATHS_FURY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGRATHS_FURY,
        vec![Target::Object(angel), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(!alive(&s, angel));
    assert_eq!(s.player(P1).life, 17);
}

/// Protean Raider: after attacking it may enter as a copy of a creature;
/// without having attacked it's just itself.
#[test]
fn protean_raider_copies_only_after_a_raid() {
    let build = |attacked: bool| {
        Scenario::new()
            .hand(P0, &[PROTEAN_RAIDER])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 2)
            .attacked_this_turn(attacked)
            .build()
    };
    let s = resolve_top(&cast(
        &build(false),
        P0,
        &PROTEAN_RAIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &PROTEAN_RAIDER).is_some());

    let s = resolve_top(&cast(
        &build(true),
        P0,
        &PROTEAN_RAIDER,
        vec![],
        Payment::from_pool(),
    ));
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(
        s.find_on_battlefield(P0, &HILL_GIANT).is_some(),
        "a Hill Giant copy"
    );
}

#[test]
fn profane_procession_does_not_count_an_exiled_token() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Colorless, 14)
        .build();
    let procession = s
        .find_on_battlefield(P0, &PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE)
        .unwrap();
    let i = ability_index(&s, procession, "Exile target creature");
    let exile_it = |s: &GameState, target: ObjectId| {
        resolve_top(
            &activate(
                s,
                P0,
                procession,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let mut s = s;
    for card in [GRIZZLY_BEARS, SAVANNAH_LIONS] {
        let target = s.find_on_battlefield(P1, &card).unwrap();
        s = exile_it(&s, target);
    }
    assert!(!transformed(&s, procession));
    s = settle(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    // The token is the third creature exiled, but only two nontoken cards.
    s = exile_it(&s, token);
    assert!(!transformed(&s, procession), "a token isn't a card");
    let hill = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    s = exile_it(&s, hill);
    assert!(transformed(&s, procession), "three nontoken cards");
}

// ----- Angrath, Minotaur Pirate -------------------------------------------

#[test]
fn angrath_minotaur_pirate_plus_two_hits_the_opponent_and_their_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_MINOTAUR_PIRATE, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &ANGRATH_MINOTAUR_PIRATE,
        "+2:",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 19);
    for card in [GRIZZLY_BEARS, HILL_GIANT] {
        let id = s.find_on_battlefield(P1, &card).unwrap();
        assert_eq!(s.object(id).unwrap().damage, 1);
    }
    assert_eq!(s.object(mine).unwrap().damage, 0);
}

#[test]
fn angrath_minotaur_pirate_plus_two_at_a_planeswalker_hits_its_controllers_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_MINOTAUR_PIRATE])
        .battlefield(P1, &[ANGRATH_THE_FLAME_CHAINED, GRIZZLY_BEARS])
        .build();
    let walker = s
        .find_on_battlefield(P1, &ANGRATH_THE_FLAME_CHAINED)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &ANGRATH_MINOTAUR_PIRATE,
        "+2:",
        vec![Target::Object(walker)],
    ));
    assert_eq!(loyalty_of(&s, walker), 3);
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn angrath_minotaur_pirate_minus_eleven_counts_an_indestructible_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_MINOTAUR_PIRATE])
        .counters(P0, &ANGRATH_MINOTAUR_PIRATE, CounterKind::Loyalty, 6)
        .battlefield(P1, &[GRIZZLY_BEARS, DARKSTEEL_COLOSSUS])
        .build();
    let colossus = s.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &ANGRATH_MINOTAUR_PIRATE,
        "−11:",
        vec![Target::Player(P1)],
    ));
    assert!(alive(&s, colossus), "indestructible");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // 2 + 11 power before the destruction.
    assert_eq!(s.player(P1).life, 20 - 13);
}

/// Ruling: a creature put onto the battlefield attacking never attacked, so
/// Metzali can't choose it.
#[test]
fn metzali_cannot_choose_a_creature_put_onto_the_battlefield_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH])
        .battlefield(P0, &[TILONALLIS_SUMMONER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let summoner = s.find_on_battlefield(P0, &TILONALLIS_SUMMONER).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let metzali = s
        .find_on_battlefield(P0, &PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH)
        .unwrap();
    let s = attack(&s, P0, &[summoner], P1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Elemental Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    let mut s = s;
    s.players[0].mana_pool.add(ManaType::White, 3);
    let i = ability_index(&s, metzali, "at random");
    let s = resolve_top(&activate(&s, P0, metzali, i, vec![], Payment::from_pool()).unwrap());
    assert!(!alive(&s, summoner), "the only creature that attacked");
    for t in tokens {
        assert!(alive(&s, t));
    }
}
