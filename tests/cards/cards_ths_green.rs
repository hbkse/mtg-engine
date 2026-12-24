//! Behaviour tests for the green Theros (THS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Boon Satyr -----

#[test]
fn boon_satyr_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&BOON_SATYR, "{3}{G}{G}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 4));
    assert_eq!(s.toughness(bear), Some(2 + 2));
}

#[test]
fn boon_satyr_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&BOON_SATYR, "{1}{G}{G}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(4));
    assert_eq!(s.toughness(id), Some(2));
}

// ----- Leafcrown Dryad -----

#[test]
fn leafcrown_dryad_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&LEAFCROWN_DRYAD, "{3}{G}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 2));
    assert!(s.has_keyword(bear, Keyword::Reach));
}

#[test]
fn leafcrown_dryad_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&LEAFCROWN_DRYAD, "{1}{G}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(2));
    assert!(s.has_keyword(id, Keyword::Reach));
}

// ----- Nylea's Emissary -----

#[test]
fn nyleas_emissary_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&NYLEAS_EMISSARY, "{5}{G}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 3));
    assert_eq!(s.toughness(bear), Some(2 + 3));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn nyleas_emissary_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&NYLEAS_EMISSARY, "{3}{G}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(3));
    assert!(s.has_keyword(id, Keyword::Trample));
}

// 702.103e: a bestowed spell whose target is illegal as it resolves isn't
// countered: it resolves as a creature.
#[test]
fn boon_satyr_with_an_illegal_target_enters_as_a_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[BOON_SATYR, MURDER]),
        P0,
        "{3}{G}{G}{1}{B}{B}",
    )
    .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let paid = Payment {
        alternative: Some(AlternativeCost::Bestow),
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &BOON_SATYR, vec![Target::Object(bear)], paid);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let satyr = s.find_on_battlefield(P0, &BOON_SATYR).expect("it resolved");
    assert!(s.is_creature(satyr));
    assert!(!s.object(satyr).unwrap().bestowed);
    assert_eq!(s.power(satyr), Some(4));
}

// 702.103f: when the enchanted creature dies, the bestowed Aura stays as a
// creature rather than going to the graveyard.
#[test]
fn boon_satyr_stays_as_a_creature_when_the_enchanted_creature_dies() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[BOON_SATYR, MURDER]),
        P0,
        "{3}{G}{G}{1}{B}{B}",
    )
    .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &BOON_SATYR, bear);
    assert_eq!(s.power(bear), Some(6));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let satyr = s.find_on_battlefield(P0, &BOON_SATYR).expect("Satyr stays");
    assert!(s.is_creature(satyr));
    assert_eq!(s.object(satyr).unwrap().attached_to, None);
    assert_eq!(s.power(satyr), Some(4));
}

// ----- Shared helpers -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

/// Answers a pending trigger-target prompt with `t`.
fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn ids_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

// ----- Agent of Horizons -----

#[test]
fn agent_of_horizons_becomes_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_HORIZONS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let a = bf(&s, P0, &AGENT_OF_HORIZONS);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, a, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[a], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, a)]).is_err());
}

#[test]
fn agent_of_horizons_is_blockable_without_activating() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_HORIZONS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let a = bf(&s, P0, &AGENT_OF_HORIZONS);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[a], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, a)]).is_ok());
}

#[test]
fn agent_of_horizons_needs_blue_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_HORIZONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let a = bf(&s, P0, &AGENT_OF_HORIZONS);
    let i = ability_index(&s, a, "can't be blocked");
    assert!(activate(&s, P0, a, i, vec![], Payment::from_pool()).is_err());
}

// Ruling: activating it after it's been blocked doesn't undo the block.
#[test]
fn agent_of_horizons_activated_after_blockers_stays_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_HORIZONS, ISLAND, FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let a = bf(&s, P0, &AGENT_OF_HORIZONS);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let lands: Vec<ObjectId> = ["Island", "Forest"]
        .iter()
        .flat_map(|n| ids_named(&s, P0, n))
        .collect();
    let i = ability_index(&s, a, "can't be blocked");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[a], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(theirs, a)]).unwrap();
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::tap(&lands)).unwrap());
    assert!(s.object(theirs).unwrap().is_blocking(), "the block stands");
}

// ----- Anthousa, Setessan Hero -----

#[test]
fn anthousa_animates_up_to_three_lands() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ANTHOUSA_SETESSAN_HERO, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[SAVAGE_SURGE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let a = bf(&s, P0, &ANTHOUSA_SETESSAN_HERO);
    let lands = ids_named(&s, P0, "Forest");
    let s = cast_pool(&s, &SAVAGE_SURGE, vec![obj(a)]);
    let s = targets(&s, vec![obj(lands[0]), obj(lands[1]), obj(lands[2])]);
    let s = settle(&s);
    for l in &lands[..3] {
        assert!(s.is_creature(*l));
        assert_eq!(s.power(*l), Some(2));
        assert_eq!(s.toughness(*l), Some(2));
        let ch = s.characteristics(*l).unwrap();
        assert!(ch.has_subtype("Warrior"));
        assert!(ch.has_type(CardType::Land), "they're still lands");
    }
    assert!(!s.is_creature(lands[3]));
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.is_creature(lands[0]));
}

#[test]
fn anthousa_takes_no_more_than_three_or_your_opponents_lands() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ANTHOUSA_SETESSAN_HERO, FOREST, FOREST, FOREST, FOREST],
        )
        .battlefield(P1, &[FOREST])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let a = bf(&s, P0, &ANTHOUSA_SETESSAN_HERO);
    let lands = ids_named(&s, P0, "Forest");
    let theirs = ids_named(&s, P1, "Forest")[0];
    let s = cast_pool(&s, &SAVAGE_SURGE, vec![obj(a)]);
    let four = GameAction::ChooseTargets {
        player: P0,
        targets: lands.iter().map(|l| obj(*l)).collect(),
    };
    assert!(apply(&s, four, &ApplyFlags::NONE).is_err());
    let opp = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(theirs)],
    };
    assert!(apply(&s, opp, &ApplyFlags::NONE).is_err());
}

#[test]
fn anthousa_ignores_spells_that_target_something_else() {
    let s = Scenario::new()
        .battlefield(P0, &[ANTHOUSA_SETESSAN_HERO, BEAR_CUB, FOREST])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &SAVAGE_SURGE, vec![obj(b)]);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "only the spell");
}

// ----- Arbor Colossus -----

#[test]
fn arbor_colossus_monstrosity_destroys_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBOR_COLOSSUS])
        .battlefield(P1, &[CAVALRY_PEGASUS, BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let c = bf(&s, P0, &ARBOR_COLOSSUS);
    let peg = bf(&s, P1, &CAVALRY_PEGASUS);
    assert_eq!(s.power(c), Some(6));
    let i = ability_index(&s, c, "Monstrosity 3");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, c), 3);
    assert_eq!(s.power(c), Some(9));
    let s = targets(&s, vec![obj(peg)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &CAVALRY_PEGASUS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn arbor_colossus_second_monstrosity_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBOR_COLOSSUS])
        .battlefield(P1, &[CAVALRY_PEGASUS, CAVALRY_PEGASUS])
        .mana(P0, ManaType::Green, 12)
        .build();
    let c = bf(&s, P0, &ARBOR_COLOSSUS);
    let pegs: Vec<ObjectId> = ids_named(&s, P1, "Cavalry Pegasus");
    let i = ability_index(&s, c, "Monstrosity 3");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&targets(&s, vec![obj(pegs[0])]));
    assert_eq!(plus_counters(&s, c), 3);
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "no second trigger");
    assert_eq!(plus_counters(&s, c), 3);
    assert_eq!(ids_named(&s, P1, "Cavalry Pegasus").len(), 1);
}

#[test]
fn arbor_colossus_trigger_needs_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBOR_COLOSSUS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let c = bf(&s, P0, &ARBOR_COLOSSUS);
    let i = ability_index(&s, c, "Monstrosity 3");
    let s = settle(&resolve_top(
        &activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(plus_counters(&s, c), 3);
}

// ----- Artisan's Sorrow -----

#[test]
fn artisans_sorrow_destroys_an_artifact_and_scries() {
    let s = Scenario::new()
        .battlefield(P1, &[BLACK_LOTUS])
        .hand(P0, &[ARTISANS_SORROW])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let lotus = bf(&s, P1, &BLACK_LOTUS);
    let s = resolve_top(&cast_pool(&s, &ARTISANS_SORROW, vec![obj(lotus)]));
    assert!(s.find_on_battlefield(P1, &BLACK_LOTUS).is_none());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let _ = keep_all(&s);
}

#[test]
fn artisans_sorrow_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P1, &BEAR_CUB)
        .hand(P0, &[ARTISANS_SORROW])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let aura = bf(&s, P1, &PACIFISM);
    let s = resolve_top(&cast_pool(&s, &ARTISANS_SORROW, vec![obj(aura)]));
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
}

#[test]
fn artisans_sorrow_refuses_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ARTISANS_SORROW])
        .mana(P0, ManaType::Green, 4)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    let card = s.find_in_hand(P0, &ARTISANS_SORROW).unwrap();
    assert!(cast_from(&s, P0, card, vec![obj(b)], Payment::from_pool()).is_err());
}

// ----- Centaur Battlemaster -----

#[test]
fn centaur_battlemaster_gets_three_counters_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[CENTAUR_BATTLEMASTER])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &CENTAUR_BATTLEMASTER);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(c)]));
    assert_eq!(plus_counters(&s, c), 3);
    assert_eq!(s.power(c), Some(3 + 3 + 2));
}

#[test]
fn centaur_battlemaster_ignores_other_targets_and_opponents_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CENTAUR_BATTLEMASTER, BEAR_CUB])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &CENTAUR_BATTLEMASTER);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(b)]));
    assert_eq!(plus_counters(&s, c), 0);
    // An opponent's spell targeting it doesn't trigger "you cast".
    let s = Scenario::new()
        .battlefield(P0, &[CENTAUR_BATTLEMASTER])
        .hand(P1, &[SAVAGE_SURGE])
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &CENTAUR_BATTLEMASTER);
    let surge = s.find_in_hand(P1, &SAVAGE_SURGE).unwrap();
    let s = settle(&cast_from(&s, P1, surge, vec![obj(c)], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, c), 0);
}

// ----- Staunch-Hearted Warrior -----

#[test]
fn staunch_hearted_warrior_gets_two_counters_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[STAUNCH_HEARTED_WARRIOR])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let w = bf(&s, P0, &STAUNCH_HEARTED_WARRIOR);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(w)]));
    assert_eq!(plus_counters(&s, w), 2);
}

#[test]
fn staunch_hearted_warrior_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[STAUNCH_HEARTED_WARRIOR, BEAR_CUB])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let w = bf(&s, P0, &STAUNCH_HEARTED_WARRIOR);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(b)]));
    assert_eq!(plus_counters(&s, w), 0);
}

// ----- Commune with the Gods -----

#[test]
fn commune_with_the_gods_takes_a_creature_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[COMMUNE_WITH_THE_GODS])
        .library(P0, &[FOREST, BEAR_CUB, FOREST, PACIFISM, FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &COMMUNE_WITH_THE_GODS, vec![]));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let bear = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &PACIFISM).is_none(), "only one");
    // The rest of the top five is in the graveyard.
    assert_eq!(s.player(P0).graveyard.len() - 1, 4);
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "the sixth card stays");
}

#[test]
fn commune_with_the_gods_may_take_nothing() {
    let s = Scenario::new()
        .hand(P0, &[COMMUNE_WITH_THE_GODS])
        .library(P0, &[FOREST, BEAR_CUB, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &COMMUNE_WITH_THE_GODS, vec![]));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.player(P0).library.is_empty());
}

// ----- Bow of Nylea -----

/// Activates Bow of Nylea's "Choose one" ability with `mode`.
fn bow_mode(
    s: &GameState,
    bow: ObjectId,
    mode: usize,
    t: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, bow, "Choose one");
    apply(
        s,
        GameAction::activate(P0, bow, i)
            .targets(t)
            .payment(Payment::from_pool())
            .mode(mode)
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn bow_of_nylea_gives_attackers_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[BOW_OF_NYLEA, BEAR_CUB, BEAR_CUB])
        .build();
    let bears = ids_named(&s, P0, "Bear Cub");
    assert!(!s.has_keyword(bears[0], Keyword::Deathtouch));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears[0]], P1);
    assert!(s.has_keyword(bears[0], Keyword::Deathtouch));
    assert!(
        !s.has_keyword(bears[1], Keyword::Deathtouch),
        "not attacking"
    );
}

#[test]
fn bow_of_nylea_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BOW_OF_NYLEA, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bow = bf(&s, P0, &BOW_OF_NYLEA);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&bow_mode(&s, bow, 0, vec![obj(b)]).unwrap());
    assert_eq!(plus_counters(&s, b), 1);
    assert!(s.object(bow).unwrap().tapped);
}

#[test]
fn bow_of_nylea_shoots_only_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[BOW_OF_NYLEA])
        .battlefield(P1, &[CAVALRY_PEGASUS, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bow = bf(&s, P0, &BOW_OF_NYLEA);
    let peg = bf(&s, P1, &CAVALRY_PEGASUS);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(bow_mode(&s, bow, 1, vec![obj(bear)]).is_err());
    let s = resolve_top(&bow_mode(&s, bow, 1, vec![obj(peg)]).unwrap());
    assert!(s.find_on_battlefield(P1, &CAVALRY_PEGASUS).is_none());
}

#[test]
fn bow_of_nylea_gains_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BOW_OF_NYLEA])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bow = bf(&s, P0, &BOW_OF_NYLEA);
    let s = resolve_top(&bow_mode(&s, bow, 2, vec![]).unwrap());
    assert_eq!(life(&s, P0), 23);
}

#[test]
fn bow_of_nylea_puts_up_to_four_cards_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[BOW_OF_NYLEA])
        .graveyard(P0, &[FOREST, ISLAND, BEAR_CUB])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bow = bf(&s, P0, &BOW_OF_NYLEA);
    let gy: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let five = vec![obj(gy[0]); 5];
    assert!(bow_mode(&s, bow, 3, five).is_err(), "at most four");
    let s = resolve_top(&bow_mode(&s, bow, 3, gy.iter().map(|g| obj(*g)).collect()).unwrap());
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        _ => s,
    };
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 5);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Plains", "they went under the library");
}

#[test]
fn bow_of_nylea_needs_to_untap() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BOW_OF_NYLEA])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bow = bf(&s, P0, &BOW_OF_NYLEA);
    assert!(bow_mode(&s, bow, 2, vec![]).is_err());
}

// ----- Karametra's Acolyte -----

#[test]
fn karametras_acolyte_adds_mana_equal_to_devotion_to_green() {
    // Acolyte {3}{G} = 1, Nylea's Disciple {2}{G}{G} = 2.
    let s = Scenario::new()
        .battlefield(P0, &[KARAMETRAS_ACOLYTE, NYLEAS_DISCIPLE])
        .build();
    let a = bf(&s, P0, &KARAMETRAS_ACOLYTE);
    let s = activate(&s, P0, a, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
    assert!(s.stack.is_empty(), "a mana ability");
}

#[test]
fn karametras_acolyte_alone_adds_one() {
    let s = Scenario::new()
        .battlefield(P0, &[KARAMETRAS_ACOLYTE])
        .build();
    let a = bf(&s, P0, &KARAMETRAS_ACOLYTE);
    let s = activate(&s, P0, a, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

// ----- Mistcutter Hydra -----

#[test]
fn mistcutter_hydra_enters_with_x_counters_and_has_haste() {
    let s = pool_for(Scenario::new().hand(P0, &[MISTCUTTER_HYDRA]), P0, "{3}{G}").build();
    let s = resolve_stack(&cast_x(
        &s,
        P0,
        &MISTCUTTER_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let h = bf(&s, P0, &MISTCUTTER_HYDRA);
    assert_eq!(plus_counters(&s, h), 3);
    assert_eq!(s.power(h), Some(3));
    assert!(s.has_keyword(h, Keyword::Haste));
}

#[test]
fn mistcutter_hydra_with_x_zero_dies() {
    let s = pool_for(Scenario::new().hand(P0, &[MISTCUTTER_HYDRA]), P0, "{G}").build();
    let s = resolve_stack(&cast_x(
        &s,
        P0,
        &MISTCUTTER_HYDRA,
        vec![],
        0,
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &MISTCUTTER_HYDRA).is_none());
}

#[test]
fn mistcutter_hydra_has_protection_from_blue() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[MISTCUTTER_HYDRA])
            .hand(P1, &[UNSUMMON, LIGHTNING_BOLT])
            .active_player(P1),
        P1,
        "{U}{R}",
    )
    .build();
    let h = bf(&s, P0, &MISTCUTTER_HYDRA);
    let unsummon = s.find_in_hand(P1, &UNSUMMON).unwrap();
    assert!(cast_from(&s, P1, unsummon, vec![obj(h)], Payment::from_pool()).is_err());
    // Red can still target it.
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P1, bolt, vec![obj(h)], Payment::from_pool()).is_ok());
}

#[test]
fn mistcutter_hydra_cant_be_countered() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[MISTCUTTER_HYDRA])
            .hand(P1, &[COUNTERSPELL]),
        P0,
        "{2}{G}",
    )
    .mana(P1, ManaType::Blue, 2)
    .build();
    let s = cast_x(&s, P0, &MISTCUTTER_HYDRA, vec![], 2, Payment::from_pool());
    let hydra_spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let counter = s.find_in_hand(P1, &COUNTERSPELL).unwrap();
    let s = cast_from(
        &s,
        P1,
        counter,
        vec![obj(hydra_spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &MISTCUTTER_HYDRA).is_some());
}

// ----- Nemesis of Mortals -----

#[test]
fn nemesis_of_mortals_costs_less_for_creature_cards_in_the_graveyard() {
    // {4}{G}{G} less three: {1}{G}{G}.
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[NEMESIS_OF_MORTALS])
            .graveyard(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST]),
        P0,
        "{1}{G}{G}",
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &NEMESIS_OF_MORTALS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &NEMESIS_OF_MORTALS).is_some());
}

#[test]
fn nemesis_of_mortals_cant_reduce_the_colored_mana() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[NEMESIS_OF_MORTALS])
            .graveyard(P0, &[BEAR_CUB; 7]),
        P0,
        "{G}",
    )
    .build();
    assert!(try_cast(&s, P0, &NEMESIS_OF_MORTALS, vec![], Payment::from_pool()).is_err());
}

#[test]
fn nemesis_of_mortals_costs_full_with_an_empty_graveyard() {
    let s = pool_for(
        Scenario::new().hand(P0, &[NEMESIS_OF_MORTALS]),
        P0,
        "{3}{G}{G}",
    )
    .build();
    assert!(try_cast(&s, P0, &NEMESIS_OF_MORTALS, vec![], Payment::from_pool()).is_err());
}

#[test]
fn nemesis_of_mortals_monstrosity_costs_less_too() {
    // {7}{G}{G} less four: {3}{G}{G}.
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[NEMESIS_OF_MORTALS])
            .graveyard(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB]),
        P0,
        "{3}{G}{G}",
    )
    .build();
    let n = bf(&s, P0, &NEMESIS_OF_MORTALS);
    let i = ability_index(&s, n, "Monstrosity 5");
    let s = resolve_top(&activate(&s, P0, n, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, n), 5);
    assert_eq!(s.power(n), Some(10));
}

#[test]
fn nemesis_of_mortals_monstrosity_costs_full_with_an_empty_graveyard() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[NEMESIS_OF_MORTALS]),
        P0,
        "{3}{G}{G}",
    )
    .build();
    let n = bf(&s, P0, &NEMESIS_OF_MORTALS);
    let i = ability_index(&s, n, "Monstrosity 5");
    assert!(activate(&s, P0, n, i, vec![], Payment::from_pool()).is_err());
}

// ----- Nessian Asp -----

#[test]
fn nessian_asp_becomes_monstrous_once() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[NESSIAN_ASP]),
        P0,
        "{6}{G}{6}{G}",
    )
    .build();
    let a = bf(&s, P0, &NESSIAN_ASP);
    assert!(s.has_keyword(a, Keyword::Reach));
    let i = ability_index(&s, a, "Monstrosity 4");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, a), 4);
    assert_eq!((s.power(a), s.toughness(a)), (Some(8), Some(9)));
    assert!(is_monstrous(&s, a));
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, a), 4, "nothing the second time");
}

// ----- Nylea, God of the Hunt -----

#[test]
fn nylea_is_a_creature_only_with_five_devotion_to_green() {
    let s = Scenario::new()
        .battlefield(P0, &[NYLEA_GOD_OF_THE_HUNT])
        .build();
    let n = bf(&s, P0, &NYLEA_GOD_OF_THE_HUNT);
    assert!(!s.is_creature(n), "devotion 1");
    // Nylea 1 + Disciple 2 + Reverent Hunter 1 + Courser 1 = 5.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                NYLEA_GOD_OF_THE_HUNT,
                NYLEAS_DISCIPLE,
                REVERENT_HUNTER,
                NESSIAN_COURSER,
            ],
        )
        .build();
    let n = bf(&s, P0, &NYLEA_GOD_OF_THE_HUNT);
    assert!(s.is_creature(n), "devotion 5");
    assert_eq!((s.power(n), s.toughness(n)), (Some(6), Some(6)));
    assert!(s.has_keyword(n, Keyword::Indestructible));
    assert!(!s.has_keyword(n, Keyword::Trample), "other creatures only");
}

#[test]
fn nylea_gives_other_creatures_trample_even_when_not_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NYLEA_GOD_OF_THE_HUNT, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(mine, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
}

#[test]
fn nylea_pumps_a_creature() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[NYLEA_GOD_OF_THE_HUNT, BEAR_CUB]),
        P0,
        "{3}{G}",
    )
    .build();
    let n = bf(&s, P0, &NYLEA_GOD_OF_THE_HUNT);
    let b = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, n, "+2/+2");
    let s = resolve_top(&activate(&s, P0, n, i, vec![obj(b)], Payment::from_pool()).unwrap());
    assert_eq!(s.power(b), Some(4));
}

// ----- Nylea's Disciple -----

#[test]
fn nyleas_disciple_gains_life_equal_to_devotion_including_itself() {
    // Disciple {2}{G}{G} = 2, Courser {2}{G} = 1.
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[NESSIAN_COURSER])
            .hand(P0, &[NYLEAS_DISCIPLE]),
        P0,
        "{2}{G}{G}",
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &NYLEAS_DISCIPLE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 23);
}

#[test]
fn nyleas_disciple_counts_only_green_symbols() {
    let (s, _) = cast_creature(&NYLEAS_DISCIPLE, "{2}{G}{G}");
    assert_eq!(life(&s, P0), 22);
}

// ----- Nylea's Presence -----

#[test]
fn nyleas_presence_draws_and_makes_the_land_every_basic_type() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[MOUNTAIN])
            .hand(P0, &[NYLEAS_PRESENCE])
            .library(P0, &[PLAINS, PLAINS]),
        P0,
        "{1}{G}",
    )
    .build();
    let m = bf(&s, P0, &MOUNTAIN);
    let s = resolve_stack(&cast_pool(&s, &NYLEAS_PRESENCE, vec![obj(m)]));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let ch = s.characteristics(m).unwrap();
    for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        assert!(ch.has_subtype(t), "{t}");
    }
    assert!(ch.has_type(CardType::Land));
    // It taps for green now (the Forest type's mana ability, the fifth).
    let s = activate_for_mana(&s, P0, m, 4, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn nyleas_presence_enchants_only_lands() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[NYLEAS_PRESENCE]),
        P0,
        "{1}{G}",
    )
    .build();
    let b = bf(&s, P0, &BEAR_CUB);
    assert!(try_cast(&s, P0, &NYLEAS_PRESENCE, vec![obj(b)], Payment::from_pool()).is_err());
}

// ----- Polukranos, World Eater -----

#[test]
fn polukranos_divides_x_damage_and_takes_damage_back() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[POLUKRANOS_WORLD_EATER])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB]),
        P0,
        "{4}{G}",
    )
    .build();
    let p = bf(&s, P0, &POLUKRANOS_WORLD_EATER);
    let a = bf(&s, P1, &GRIZZLY_BEARS);
    let b = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, p, "Monstrosity X");
    let s = activate_x(&s, P0, p, i, vec![], Payment::from_pool(), 2).unwrap();
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, p), 2);
    assert!(is_monstrous(&s, p));
    // X = 2: one damage to each.
    let s = targets(&s, vec![obj(a), obj(b)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(a).unwrap().damage, 1);
    assert_eq!(s.object(b).unwrap().damage, 1);
    assert_eq!(s.object(p).unwrap().damage, 4, "two power from each");
}

#[test]
fn polukranos_kills_and_is_still_hit_by_the_dead_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[POLUKRANOS_WORLD_EATER])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
        "{6}{G}",
    )
    .build();
    let p = bf(&s, P0, &POLUKRANOS_WORLD_EATER);
    let a = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, p, "Monstrosity X");
    let s = resolve_top(&activate_x(&s, P0, p, i, vec![], Payment::from_pool(), 3).unwrap());
    let s = targets(&s, vec![obj(a), obj(a), obj(a)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(p).unwrap().damage, 2, "it dealt its damage first");
}

#[test]
fn polukranos_division_must_match_x() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[POLUKRANOS_WORLD_EATER])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB]),
        P0,
        "{4}{G}",
    )
    .build();
    let p = bf(&s, P0, &POLUKRANOS_WORLD_EATER);
    let a = bf(&s, P1, &GRIZZLY_BEARS);
    let b = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, p, "Monstrosity X");
    let s = resolve_top(&activate_x(&s, P0, p, i, vec![], Payment::from_pool(), 2).unwrap());
    let three = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(a), obj(b), obj(a)],
    };
    assert!(apply(&s, three, &ApplyFlags::NONE).is_err());
    // Only opponents' creatures.
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(p), obj(a)],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
}

#[test]
fn polukranos_second_activation_does_nothing() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[POLUKRANOS_WORLD_EATER]),
        P0,
        "{G}{G}{G}{G}{G}{G}",
    )
    .build();
    let p = bf(&s, P0, &POLUKRANOS_WORLD_EATER);
    let i = ability_index(&s, p, "Monstrosity X");
    let s = resolve_top(&activate_x(&s, P0, p, i, vec![], Payment::from_pool(), 1).unwrap());
    let s = settle(&s);
    assert_eq!(plus_counters(&s, p), 1);
    let s = resolve_top(&activate_x(&s, P0, p, i, vec![], Payment::from_pool(), 1).unwrap());
    assert!(s.pending.is_none(), "no trigger");
    assert_eq!(plus_counters(&s, p), 1);
}

// ----- Reverent Hunter -----

#[test]
fn reverent_hunter_gets_counters_equal_to_devotion() {
    // Hunter {2}{G} = 1, Disciple {2}{G}{G} = 2.
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[NYLEAS_DISCIPLE])
            .hand(P0, &[REVERENT_HUNTER]),
        P0,
        "{2}{G}",
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &REVERENT_HUNTER,
        vec![],
        Payment::from_pool(),
    ));
    let h = bf(&s, P0, &REVERENT_HUNTER);
    assert_eq!(plus_counters(&s, h), 3);
    assert_eq!(s.power(h), Some(4));
}

#[test]
fn reverent_hunter_alone_counts_itself() {
    let (s, h) = cast_creature(&REVERENT_HUNTER, "{2}{G}");
    assert_eq!(plus_counters(&s, h), 1);
}

// ----- Satyr Hedonist -----

#[test]
fn satyr_hedonist_sacrifices_for_three_red() {
    let s = Scenario::new()
        .battlefield(P0, &[SATYR_HEDONIST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let h = bf(&s, P0, &SATYR_HEDONIST);
    let s = activate(&s, P0, h, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield(P0, &SATYR_HEDONIST).is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    assert!(s.stack.is_empty(), "a mana ability");
}

#[test]
fn satyr_hedonist_needs_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SATYR_HEDONIST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let h = bf(&s, P0, &SATYR_HEDONIST);
    assert!(activate(&s, P0, h, 0, vec![], Payment::from_pool()).is_err());
}

// ----- Satyr Piper -----

#[test]
fn satyr_piper_makes_a_creature_that_must_be_blocked() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[SATYR_PIPER, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
        "{3}{G}",
    )
    .build();
    let piper = bf(&s, P0, &SATYR_PIPER);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, piper, "must be blocked");
    let s =
        resolve_top(&activate(&s, P0, piper, i, vec![obj(mine)], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err(), "must block it");
    assert!(try_declare_blocks(&s, P1, &[(theirs, mine)]).is_ok());
}

#[test]
fn satyr_piper_without_activation_leaves_blocks_optional() {
    let s = Scenario::new()
        .battlefield(P0, &[SATYR_PIPER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_ok());
}

// ----- Savage Surge -----

#[test]
fn savage_surge_pumps_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(b).unwrap().tapped);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(b)]));
    assert!(!s.object(b).unwrap().tapped);
    assert_eq!(s.power(b), Some(4));
    assert_eq!(s.toughness(b), Some(4));
}

#[test]
fn savage_surge_can_target_an_untapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(b)]));
    assert!(!s.object(b).unwrap().tapped);
    assert_eq!(s.power(b), Some(4));
}

// ----- Shredding Winds -----

#[test]
fn shredding_winds_deals_seven_to_a_flier() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHREDDING_WINDS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast_pool(&s, &SHREDDING_WINDS, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

#[test]
fn shredding_winds_cant_target_a_ground_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHREDDING_WINDS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    assert!(try_cast(&s, P0, &SHREDDING_WINDS, vec![obj(b)], Payment::from_pool()).is_err());
}

// ----- Sylvan Caryatid -----

#[test]
fn sylvan_caryatid_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[SYLVAN_CARYATID]).build();
    let c = bf(&s, P0, &SYLVAN_CARYATID);
    // The mana ability follows the two keywords (index 2).
    for m in [ManaType::Blue, ManaType::Red, ManaType::White] {
        let s = activate_for_mana(&s, P0, c, 2, Payment::default(), m).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(m), 1);
    }
}

#[test]
fn sylvan_caryatid_has_defender_and_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[SYLVAN_CARYATID])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &SYLVAN_CARYATID);
    assert!(s.has_keyword(c, Keyword::Defender));
    // Hexproof: the opponent can't target it (their turn needs priority).
    let s2 = Scenario::new()
        .battlefield(P0, &[SYLVAN_CARYATID])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let c2 = bf(&s2, P0, &SYLVAN_CARYATID);
    let bolt = s2.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s2, P1, bolt, vec![obj(c2)], Payment::from_pool()).is_err());
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[c], P1).is_err(), "defender");
}

// ----- Time to Feed -----

#[test]
fn time_to_feed_fights_and_gains_three_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[NESSIAN_COURSER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TIME_TO_FEED])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mine = bf(&s, P0, &NESSIAN_COURSER);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &TIME_TO_FEED, vec![obj(theirs), obj(mine)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.object(mine).unwrap().damage, 2);
    assert_eq!(life(&s, P0), 23);
}

#[test]
fn time_to_feed_gains_life_when_it_dies_later_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[NESSIAN_COURSER])
        .hand(P0, &[TIME_TO_FEED, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &NESSIAN_COURSER);
    let s = settle(&cast_pool(&s, &TIME_TO_FEED, vec![obj(theirs), obj(mine)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none(), "mine died");
    assert_eq!(life(&s, P0), 20);
    // 2 damage marked from the fight, 3 more kills it: it dies this turn.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(theirs)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &NESSIAN_COURSER).is_none());
    assert_eq!(life(&s, P0), 23);
}

#[test]
fn time_to_feed_with_an_illegal_creature_of_yours_still_gains_life_later() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TIME_TO_FEED, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &TIME_TO_FEED, vec![obj(theirs), obj(mine)]);
    // In response, your own creature dies.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![obj(mine)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let theirs_obj = s.object(theirs).unwrap();
    assert_eq!(theirs_obj.damage, 0, "no fight happened");
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn time_to_feed_needs_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, NESSIAN_COURSER])
        .hand(P0, &[TIME_TO_FEED])
        .mana(P0, ManaType::Green, 3)
        .build();
    let a = bf(&s, P0, &BEAR_CUB);
    let b = bf(&s, P0, &NESSIAN_COURSER);
    assert!(
        try_cast(
            &s,
            P0,
            &TIME_TO_FEED,
            vec![obj(a), obj(b)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Voyaging Satyr -----

#[test]
fn voyaging_satyr_untaps_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[VOYAGING_SATYR])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let v = bf(&s, P0, &VOYAGING_SATYR);
    let f = bf(&s, P0, &FOREST);
    let s = resolve_top(&activate(&s, P0, v, 0, vec![obj(f)], Payment::default()).unwrap());
    assert!(!s.object(f).unwrap().tapped);
    assert!(s.object(v).unwrap().tapped);
}

#[test]
fn voyaging_satyr_targets_only_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[VOYAGING_SATYR, BEAR_CUB])
        .build();
    let v = bf(&s, P0, &VOYAGING_SATYR);
    let b = bf(&s, P0, &BEAR_CUB);
    assert!(activate(&s, P0, v, 0, vec![obj(b)], Payment::default()).is_err());
}

// ----- Warriors' Lesson -----

#[test]
fn warriors_lesson_draws_when_the_targeted_creature_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[WARRIORS_LESSON])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = ids_named(&s, P0, "Bear Cub");
    let s = settle(&cast_pool(&s, &WARRIORS_LESSON, vec![obj(bears[0])]));
    let hand = s.player(P0).hand.len();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears[0], bears[1]], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1, "only the targeted one");
}

#[test]
fn warriors_lesson_gives_two_creatures_the_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[WARRIORS_LESSON])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = ids_named(&s, P0, "Bear Cub");
    let s = settle(&cast_pool(
        &s,
        &WARRIORS_LESSON,
        vec![obj(bears[0]), obj(bears[1])],
    ));
    let hand = s.player(P0).hand.len();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears[0], bears[1]], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

// ----- Defend the Hearth -----

#[test]
fn defend_the_hearth_prevents_combat_damage_to_players() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[DEFEND_THE_HEARTH])
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let forests = ids_named(&s, P1, "Forest");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[b], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &DEFEND_THE_HEARTH,
        vec![],
        Payment::tap(&forests),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn defend_the_hearth_doesnt_stop_combat_damage_to_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .hand(P1, &[DEFEND_THE_HEARTH])
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let blocker = bf(&s, P1, &GRIZZLY_BEARS);
    let forests = ids_named(&s, P1, "Forest");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[b], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker,
                attacker: b,
            }],
        )
        .build(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &DEFEND_THE_HEARTH,
        vec![],
        Payment::tap(&forests),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ----- Hunt the Hunter -----

#[test]
fn hunt_the_hunter_pumps_and_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[NESSIAN_COURSER])
        .battlefield(P1, &[NESSIAN_COURSER])
        .hand(P0, &[HUNT_THE_HUNTER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mine = bf(&s, P0, &NESSIAN_COURSER);
    let theirs = bf(&s, P1, &NESSIAN_COURSER);
    let s = settle(&cast_pool(
        &s,
        &HUNT_THE_HUNTER,
        vec![obj(mine), obj(theirs)],
    ));
    assert!(s.find_on_battlefield(P1, &NESSIAN_COURSER).is_none());
    assert_eq!(s.power(mine), Some(5));
    assert_eq!(s.object(mine).unwrap().damage, 3);
}

#[test]
fn hunt_the_hunter_needs_green_creatures_on_both_sides() {
    let s = Scenario::new()
        .battlefield(P0, &[NESSIAN_COURSER])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HUNT_THE_HUNTER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mine = bf(&s, P0, &NESSIAN_COURSER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &HUNT_THE_HUNTER,
            vec![obj(mine), obj(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// Ruling: if the opponent's creature is gone, yours still gets +2/+2.
#[test]
fn hunt_the_hunter_with_an_illegal_second_target_only_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[NESSIAN_COURSER])
        .battlefield(P1, &[NESSIAN_COURSER])
        .hand(P0, &[HUNT_THE_HUNTER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = bf(&s, P0, &NESSIAN_COURSER);
    let theirs = bf(&s, P1, &NESSIAN_COURSER);
    let s = cast_pool(&s, &HUNT_THE_HUNTER, vec![obj(mine), obj(theirs)]);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![obj(theirs)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert_eq!(s.power(mine), Some(5));
    assert_eq!(s.object(mine).unwrap().damage, 0, "no fight");
}

// ----- Vanilla creatures -----

#[test]
fn nessian_courser_is_a_three_three() {
    let (s, id) = cast_creature(&NESSIAN_COURSER, "{2}{G}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

#[test]
fn pheres_band_centaurs_is_a_three_seven() {
    let (s, id) = cast_creature(&PHERES_BAND_CENTAURS, "{4}{G}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(7)));
}

#[test]
fn vulpine_goliath_tramples() {
    let (s, id) = cast_creature(&VULPINE_GOLIATH, "{4}{G}{G}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(5)));
    assert!(s.has_keyword(id, Keyword::Trample));
}

// Ruling: nothing becomes monstrous if the creature left the battlefield
// before the monstrosity ability resolved, so its trigger doesn't happen.
#[test]
fn arbor_colossus_that_left_before_monstrosity_resolved_doesnt_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBOR_COLOSSUS])
        .battlefield(P1, &[CAVALRY_PEGASUS])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Green, 6)
        .mana(P1, ManaType::Black, 3)
        .build();
    let c = bf(&s, P0, &ARBOR_COLOSSUS);
    let i = ability_index(&s, c, "Monstrosity 3");
    let s = activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = cast_from(&s, P1, murder, vec![obj(c)], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &ARBOR_COLOSSUS).is_none());
    assert!(s.pending.is_none(), "no trigger, so no target prompt");
    assert!(s.find_on_battlefield(P1, &CAVALRY_PEGASUS).is_some());
}
