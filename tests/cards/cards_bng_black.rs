//! Behaviour tests for the black Born of the Gods (BNG) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Herald of Torment -----

#[test]
fn herald_of_torment_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&HERALD_OF_TORMENT, "{3}{B}{B}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 3));
    assert_eq!(s.toughness(bear), Some(2 + 3));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn herald_of_torment_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&HERALD_OF_TORMENT, "{1}{B}{B}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(3));
    assert!(s.has_keyword(id, Keyword::Flying));
}

// ----- Nyxborn Eidolon -----

#[test]
fn nyxborn_eidolon_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&NYXBORN_EIDOLON, "{4}{B}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn nyxborn_eidolon_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&NYXBORN_EIDOLON, "{1}{B}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(1));
}

// ----- Spiteful Returned -----

#[test]
fn spiteful_returned_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&SPITEFUL_RETURNED, "{3}{B}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn spiteful_returned_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&SPITEFUL_RETURNED, "{1}{B}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
}

// Spiteful Returned: whenever this creature or enchanted creature attacks,
// defending player loses 2 life.
#[test]
fn spiteful_returned_bestowed_creature_attack_drains_two() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[SPITEFUL_RETURNED]),
        P0,
        "{3}{B}",
    )
    .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &SPITEFUL_RETURNED, bear);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn spiteful_returned_as_a_creature_drains_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITEFUL_RETURNED])
        .build();
    let r = s.find_on_battlefield(P0, &SPITEFUL_RETURNED).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[r], P1);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn spiteful_returned_ignores_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITEFUL_RETURNED, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

// Herald of Torment: at the beginning of your upkeep, you lose 1 life.
#[test]
fn herald_of_torment_costs_its_controller_life_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_TORMENT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 20);
}

// ===== Mono-black creatures, instants, sorceries and Auras =====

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
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map(|o| {
            o.counters
                .get(&CounterKind::PlusOnePlusOne)
                .copied()
                .unwrap_or(0)
        })
        .unwrap_or(0)
}

fn sacs(ids: Vec<ObjectId>) -> Vec<AdditionalCost> {
    ids.into_iter().map(AdditionalCost::Sacrifice).collect()
}

fn named_count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// P1's end step with P0's `creatures` tapped: the game runs to P0's untap
/// step, where an inspired ability triggers.
fn untap_scenario(creatures: &[OracleId]) -> Scenario {
    Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield_tapped(P0, creatures)
        .unknown_library(P1, 5)
}

fn run_untap(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

fn heroic_scenario(card: &OracleId) -> GameState {
    Scenario::new()
        .battlefield(P0, &[card.clone(), BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .hand(P1, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 1)
        .build()
}

// ----- Ashiok's Adept -----

#[test]
fn ashioks_adept_makes_each_opponent_discard_on_heroic() {
    let s = heroic_scenario(&ASHIOKS_ADEPT);
    let a = bf(&s, P0, &ASHIOKS_ADEPT);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(a)]);
    let s = resolve_top(&s);
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn ashioks_adept_ignores_spells_that_target_other_creatures() {
    let s = heroic_scenario(&ASHIOKS_ADEPT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(bear)]);
    assert_eq!(s.stack.len(), 1);
}

// ----- Asphyxiate -----

#[test]
fn asphyxiate_destroys_an_untapped_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ASPHYXIATE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &ASPHYXIATE, vec![obj(bear)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn asphyxiate_cant_target_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[ASPHYXIATE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(try_cast(&s, P0, &ASPHYXIATE, vec![obj(bear)], Payment::from_pool()).is_err());
}

// ----- Bile Blight -----

#[test]
fn bile_blight_shrinks_every_creature_with_the_targets_name() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BILE_BLIGHT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &BILE_BLIGHT, vec![obj(theirs)]));
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 0);
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 0);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(s.power(giant), Some(3));
    assert_eq!(s.toughness(giant), Some(3));
}

// Ruling: a hexproof creature with the same name still gets -3/-3.
#[test]
fn bile_blight_hits_same_named_creatures_that_cant_be_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[BENTHIC_GIANT])
        .battlefield(P1, &[BENTHIC_GIANT])
        .hand(P0, &[BILE_BLIGHT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let theirs = bf(&s, P1, &BENTHIC_GIANT);
    let mine = bf(&s, P0, &BENTHIC_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &BILE_BLIGHT,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(&s, &BILE_BLIGHT, vec![obj(mine)]));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(1), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(2)));
}

// ----- Black Oak of Odunos -----

#[test]
fn black_oak_of_odunos_grows_by_tapping_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_OAK_OF_ODUNOS, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let oak = bf(&s, P0, &BLACK_OAK_OF_ODUNOS);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(oak, Keyword::Defender));
    let i = ability_index(&s, oak, "gets +1/+1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oak,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(oak), s.toughness(oak)), (Some(1), Some(6)));
    assert!(s.object(bear).unwrap().tapped);
    assert!(!s.object(oak).unwrap().tapped);
}

#[test]
fn black_oak_of_odunos_cant_tap_itself_or_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_OAK_OF_ODUNOS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let oak = bf(&s, P0, &BLACK_OAK_OF_ODUNOS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, oak, "gets +1/+1");
    let try_with = |t: ObjectId| {
        activate(
            &s,
            P0,
            oak,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![t])],
                ..Payment::from_pool()
            },
        )
    };
    assert!(try_with(oak).is_err());
    assert!(try_with(bear).is_err());
}

// ----- Champion of Stray Souls -----

fn champion_scenario() -> GameState {
    Scenario::new()
        .battlefield(
            P0,
            &[CHAMPION_OF_STRAY_SOULS, BEAR_CUB, BEAR_CUB, HILL_GIANT],
        )
        .graveyard(P0, &[ARCHETYPE_OF_FINALITY, NYXBORN_EIDOLON, GIANT_GROWTH])
        .mana(P0, ManaType::Black, 5)
        .build()
}

#[test]
fn champion_of_stray_souls_sacrifices_x_to_return_x_creatures() {
    let s = champion_scenario();
    let c = bf(&s, P0, &CHAMPION_OF_STRAY_SOULS);
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let a = s.find_in_graveyard(P0, &ARCHETYPE_OF_FINALITY).unwrap();
    let n = s.find_in_graveyard(P0, &NYXBORN_EIDOLON).unwrap();
    let i = ability_index(&s, c, "Sacrifice X other creatures");
    let s = activate_x(
        &s,
        P0,
        c,
        i,
        vec![obj(a), obj(n)],
        Payment {
            additional: sacs(bears.clone()),
            ..Payment::from_pool()
        },
        2,
    )
    .unwrap();
    // The sacrificed creatures are already gone as it goes on the stack.
    assert!(bears.iter().all(|b| s.object(*b).is_none()));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ARCHETYPE_OF_FINALITY).is_some());
    assert!(s.find_on_battlefield(P0, &NYXBORN_EIDOLON).is_some());
    assert!(s.object(c).unwrap().tapped);
}

#[test]
fn champion_of_stray_souls_x_of_zero_returns_nothing() {
    let s = champion_scenario();
    let c = bf(&s, P0, &CHAMPION_OF_STRAY_SOULS);
    let i = ability_index(&s, c, "Sacrifice X other creatures");
    let s = settle(&activate_x(&s, P0, c, i, vec![], Payment::from_pool(), 0).unwrap());
    assert!(s.find_on_battlefield(P0, &ARCHETYPE_OF_FINALITY).is_none());
    assert!(s.object(c).unwrap().tapped);
}

#[test]
fn champion_of_stray_souls_needs_x_targets_and_x_other_creatures() {
    let s = champion_scenario();
    let c = bf(&s, P0, &CHAMPION_OF_STRAY_SOULS);
    let bear = s.find_all_on_battlefield(P0, &BEAR_CUB)[0];
    let a = s.find_in_graveyard(P0, &ARCHETYPE_OF_FINALITY).unwrap();
    let i = ability_index(&s, c, "Sacrifice X other creatures");
    // One sacrifice but two targets.
    assert!(
        activate_x(
            &s,
            P0,
            c,
            i,
            vec![
                obj(a),
                obj(s.find_in_graveyard(P0, &NYXBORN_EIDOLON).unwrap())
            ],
            Payment {
                additional: sacs(vec![bear]),
                ..Payment::from_pool()
            },
            1,
        )
        .is_err()
    );
    // It can't sacrifice itself ("other"), and only creature cards are targets.
    assert!(
        activate_x(
            &s,
            P0,
            c,
            i,
            vec![obj(a)],
            Payment {
                additional: sacs(vec![c]),
                ..Payment::from_pool()
            },
            1,
        )
        .is_err()
    );
    let spell = s.find_in_graveyard(P0, &GIANT_GROWTH).unwrap();
    assert!(
        activate_x(
            &s,
            P0,
            c,
            i,
            vec![obj(spell)],
            Payment {
                additional: sacs(vec![bear]),
                ..Payment::from_pool()
            },
            1,
        )
        .is_err()
    );
}

#[test]
fn champion_of_stray_souls_goes_back_on_top_of_the_library() {
    let s = Scenario::new()
        .graveyard(P0, &[CHAMPION_OF_STRAY_SOULS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 7)
        .build();
    let c = s.find_in_graveyard(P0, &CHAMPION_OF_STRAY_SOULS).unwrap();
    let i = ability_index(&s, c, "Put this card from your graveyard");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &CHAMPION_OF_STRAY_SOULS).is_none());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Champion of Stray Souls");
}

// ----- Claim of Erebos -----

#[test]
fn claim_of_erebos_lets_the_creature_drain_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CLAIM_OF_EREBOS, P0, &BEAR_CUB)
        .mana(P0, ManaType::Black, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, b, "loses 2 life");
    let s = resolve_top(
        &activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(life(&s, P1), 18);
    assert!(s.object(b).unwrap().tapped);
}

#[test]
fn claim_of_erebos_can_target_yourself_and_needs_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CLAIM_OF_EREBOS, P0, &BEAR_CUB)
        .mana(P0, ManaType::Black, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, b, "loses 2 life");
    assert!(activate(&s, P0, b, i, vec![Target::Player(P0)], Payment::from_pool()).is_err());
}

// ----- Drown in Sorrow -----

#[test]
fn drown_in_sorrow_shrinks_every_creature_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DROWN_IN_SORROW])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&cast_pool(&s, &DROWN_IN_SORROW, vec![]));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_all_on_battlefield(P0, &BEAR_CUB).is_empty());
    assert!(s.find_all_on_battlefield(P1, &BEAR_CUB).is_empty());
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
}

// Ruling: only creatures on the battlefield at resolution are affected.
#[test]
fn drown_in_sorrow_doesnt_affect_later_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DROWN_IN_SORROW, BEAR_CUB])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &DROWN_IN_SORROW, vec![]));
    let s = keep_all(&s);
    let s = settle(&cast_pool(&s, &BEAR_CUB, vec![]));
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
}

// ----- Eater of Hope -----

#[test]
fn eater_of_hope_regenerates_by_sacrificing_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EATER_OF_HOPE, BEAR_CUB])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let e = bf(&s, P0, &EATER_OF_HOPE);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(e, Keyword::Flying));
    let i = ability_index(&s, e, "Regenerate");
    let sac = Payment {
        additional: sacs(vec![bear]),
        ..Payment::from_pool()
    };
    // It can't sacrifice itself.
    assert!(
        activate(
            &s,
            P0,
            e,
            i,
            vec![],
            Payment {
                additional: sacs(vec![e]),
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = resolve_top(&activate(&s, P0, e, i, vec![], sac).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = act(&s, GameAction::pass(P0));
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = settle(&cast_from(&s, P1, murder, vec![obj(e)], Payment::tap(&swamps)).unwrap());
    assert!(s.find_on_battlefield(P0, &EATER_OF_HOPE).is_some());
    assert!(s.object(e).unwrap().tapped);
}

#[test]
fn eater_of_hope_destroys_a_creature_by_sacrificing_two_others() {
    let s = Scenario::new()
        .battlefield(P0, &[EATER_OF_HOPE, BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let e = bf(&s, P0, &EATER_OF_HOPE);
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, e, "Destroy target creature");
    // One sacrifice isn't enough.
    assert!(
        activate(
            &s,
            P0,
            e,
            i,
            vec![obj(giant)],
            Payment {
                additional: sacs(vec![bears[0]]),
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![obj(giant)],
            Payment {
                additional: sacs(bears.clone()),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

// ----- Eye Gouge -----

#[test]
fn eye_gouge_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EYE_GOUGE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &EYE_GOUGE, vec![obj(giant)]));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
}

#[test]
fn eye_gouge_destroys_a_cyclops() {
    let s = Scenario::new()
        .battlefield(P1, &[BLOODSHOT_CYCLOPS])
        .hand(P0, &[EYE_GOUGE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let c = bf(&s, P1, &BLOODSHOT_CYCLOPS);
    let s = settle(&cast_pool(&s, &EYE_GOUGE, vec![obj(c)]));
    assert!(s.find_in_graveyard(P1, &BLOODSHOT_CYCLOPS).is_some());
}

// ----- Fate Unraveler -----

#[test]
fn fate_unraveler_pings_an_opponent_for_each_card_they_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[FATE_UNRAVELER])
        .hand(P1, &[DIVINATION])
        .mana(P1, ManaType::Blue, 3)
        .active_player(P1)
        .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS])
        .library(P1, &[ISLAND, SWAMP, FOREST, PLAINS])
        .build();
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    let s = settle(&s);
    // Divination draws two cards: two triggers.
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn fate_unraveler_ignores_your_own_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[FATE_UNRAVELER])
        .hand(P0, &[DIVINATION])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS])
        .build();
    let s = settle(&cast_pool(&s, &DIVINATION, vec![]));
    assert_eq!(life(&s, P1), 20);
    assert_eq!(life(&s, P0), 20);
}

// ----- Fated Return -----

#[test]
fn fated_return_reanimates_from_any_graveyard_indestructible_and_scries() {
    let s = Scenario::new()
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[FATED_RETURN])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 7)
        .build();
    let g = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_pool(&s, &FATED_RETURN, vec![obj(g)]));
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Indestructible));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn fated_return_on_an_opponents_turn_doesnt_scry_and_stays_indestructible() {
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[FATED_RETURN])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let g = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_pool(&s, &FATED_RETURN, vec![obj(g)]));
    assert!(s.pending.is_none());
    let giant = bf(&s, P0, &HILL_GIANT);
    // The indestructible has no duration: it's still there next turn.
    assert!(s.has_keyword(giant, Keyword::Indestructible));
}

#[test]
fn fated_return_needs_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P1, &[GIANT_GROWTH])
        .hand(P0, &[FATED_RETURN])
        .mana(P0, ManaType::Black, 7)
        .build();
    let g = s.find_in_graveyard(P1, &GIANT_GROWTH).unwrap();
    assert!(try_cast(&s, P0, &FATED_RETURN, vec![obj(g)], Payment::from_pool()).is_err());
}

// ----- Felhide Brawler -----

fn brawler_blocks(mine: &[OracleId]) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, mine)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let brawler = bf(&s, P0, &FELHIDE_BRAWLER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bear], P0);
    (to_declare_blockers(&s), brawler, bear)
}

#[test]
fn felhide_brawler_cant_block_alone() {
    let (s, brawler, bear) = brawler_blocks(&[FELHIDE_BRAWLER]);
    assert!(try_declare_blocks(&s, P0, &[(brawler, bear)]).is_err());
}

#[test]
fn felhide_brawler_can_block_with_another_minotaur() {
    let (s, brawler, bear) = brawler_blocks(&[FELHIDE_BRAWLER, ANABA_SHAMAN]);
    assert!(try_declare_blocks(&s, P0, &[(brawler, bear)]).is_ok());
}

// Ruling: the other Minotaur doesn't have to block.
#[test]
fn felhide_brawler_other_minotaur_doesnt_have_to_block() {
    let (s, brawler, bear) = brawler_blocks(&[FELHIDE_BRAWLER, FELHIDE_BRAWLER]);
    let _ = (brawler, bear);
    // Two Brawlers are Minotaurs for each other.
    let brawlers = s.find_all_on_battlefield(P0, &FELHIDE_BRAWLER);
    assert!(try_declare_blocks(&s, P0, &[(brawlers[0], bear)]).is_ok());
}

// ----- Forlorn Pseudamma -----

#[test]
fn forlorn_pseudamma_pays_for_a_zombie_enchantment_token() {
    let s = untap_scenario(&[FORLORN_PSEUDAMMA])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .build();
    let p = bf(&s, P0, &FORLORN_PSEUDAMMA);
    assert!(s.has_keyword(p, Keyword::Intimidate));
    let s = run_untap(&s);
    let s = resolve_top(&s);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .map(|o| o.id)
        .collect::<Vec<_>>();
    assert_eq!(zombies.len(), 1);
    assert_eq!(
        (s.power(zombies[0]), s.toughness(zombies[0])),
        (Some(2), Some(2))
    );
    assert!(
        s.characteristics(zombies[0])
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
}

#[test]
fn forlorn_pseudamma_may_decline() {
    let s = untap_scenario(&[FORLORN_PSEUDAMMA])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .build();
    let s = run_untap(&s);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(named_count(&s, P0, "Zombie Token"), 0);
}

#[test]
fn forlorn_pseudamma_cant_be_blocked_by_nonblack_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FORLORN_PSEUDAMMA])
        .battlefield(P1, &[BEAR_CUB, ODUNOS_RIVER_TRAWLER])
        .build();
    let p = bf(&s, P0, &FORLORN_PSEUDAMMA);
    let bear = bf(&s, P1, &BEAR_CUB);
    let zombie = bf(&s, P1, &ODUNOS_RIVER_TRAWLER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[p], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bear, p)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(zombie, p)]).is_ok());
}

// ----- Forsaken Drifters -----

#[test]
fn forsaken_drifters_mills_four_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FORSAKEN_DRIFTERS])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS, MOUNTAIN, ISLAND])
        .build();
    let d = bf(&s, P0, &FORSAKEN_DRIFTERS);
    let s = act(&s, GameAction::pass(P0));
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = settle(&cast_from(&s, P1, murder, vec![obj(d)], Payment::tap(&swamps)).unwrap());
    assert_eq!(s.player(P0).library.len(), 2);
    // Drifters and four milled cards.
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

// ----- Gild -----

#[test]
fn gild_exiles_a_creature_and_gives_you_a_gold_token() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GILD])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GILD, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(named_count(&s, P0, "Gold Token"), 1);
    assert_eq!(named_count(&s, P1, "Gold Token"), 0);
}

#[test]
fn gild_on_your_own_creature_gives_you_gold_too() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GILD])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GILD, vec![obj(bear)]));
    assert_eq!(named_count(&s, P0, "Gold Token"), 1);
}

// ----- Grisly Transformation -----

#[test]
fn grisly_transformation_draws_and_grants_intimidate() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GRISLY_TRANSFORMATION])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GRISLY_TRANSFORMATION, vec![obj(bear)]));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.has_keyword(bear, Keyword::Intimidate));
}

// ----- Marshmist Titan -----

#[test]
fn marshmist_titan_costs_less_by_devotion_to_black() {
    // Archetype of Finality is {4}{B}{B}: devotion 2, so the Titan costs {4}{B}.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_FINALITY])
        .hand(P0, &[MARSHMIST_TITAN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast_pool(&s, &MARSHMIST_TITAN, vec![]));
    assert!(s.find_on_battlefield(P0, &MARSHMIST_TITAN).is_some());
    let s = Scenario::new()
        .hand(P0, &[MARSHMIST_TITAN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    assert!(try_cast(&s, P0, &MARSHMIST_TITAN, vec![], Payment::from_pool()).is_err());
}

// Ruling: the coloured requirement isn't reduced.
#[test]
fn marshmist_titan_still_costs_a_black_mana_at_high_devotion() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ARCHETYPE_OF_FINALITY,
                ARCHETYPE_OF_FINALITY,
                ARCHETYPE_OF_FINALITY,
                ARCHETYPE_OF_FINALITY,
            ],
        )
        .hand(P0, &[MARSHMIST_TITAN])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    assert!(try_cast(&s, P0, &MARSHMIST_TITAN, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ARCHETYPE_OF_FINALITY,
                ARCHETYPE_OF_FINALITY,
                ARCHETYPE_OF_FINALITY,
                ARCHETYPE_OF_FINALITY,
            ],
        )
        .hand(P0, &[MARSHMIST_TITAN])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast_pool(&s, &MARSHMIST_TITAN, vec![]));
    assert!(s.find_on_battlefield(P0, &MARSHMIST_TITAN).is_some());
}

// ----- Odunos River Trawler -----

#[test]
fn odunos_river_trawler_returns_an_enchantment_creature_card_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[ODUNOS_RIVER_TRAWLER])
        .graveyard(P0, &[NYXBORN_EIDOLON, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &ODUNOS_RIVER_TRAWLER, vec![]));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let eidolon = s.find_in_graveyard(P0, &NYXBORN_EIDOLON).unwrap();
    // A plain creature card isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![obj(eidolon)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &NYXBORN_EIDOLON).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn odunos_river_trawler_sacrifices_for_white_to_return_one_too() {
    let s = Scenario::new()
        .battlefield(P0, &[ODUNOS_RIVER_TRAWLER])
        .graveyard(P0, &[NYXBORN_EIDOLON])
        .mana(P0, ManaType::White, 1)
        .build();
    let t = bf(&s, P0, &ODUNOS_RIVER_TRAWLER);
    let eidolon = s.find_in_graveyard(P0, &NYXBORN_EIDOLON).unwrap();
    let i = ability_index(&s, t, "Sacrifice this creature");
    let s = settle(&activate(&s, P0, t, i, vec![obj(eidolon)], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &NYXBORN_EIDOLON).is_some());
    assert!(s.find_in_graveyard(P0, &ODUNOS_RIVER_TRAWLER).is_some());
}

// ----- Pain Seer -----

#[test]
fn pain_seer_loses_life_equal_to_the_revealed_cards_mana_value() {
    let s = untap_scenario(&[PAIN_SEER])
        .library(P0, &[ARCHETYPE_OF_FINALITY, ISLAND, ISLAND])
        .build();
    let s = run_untap(&s);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &ARCHETYPE_OF_FINALITY).is_some());
    assert_eq!(life(&s, P0), 14);
}

// Ruling: a land has mana value 0.
#[test]
fn pain_seer_loses_nothing_for_a_land() {
    let s = untap_scenario(&[PAIN_SEER])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = run_untap(&s);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(life(&s, P0), 20);
}

// ----- Sanguimancy -----

#[test]
fn sanguimancy_draws_and_loses_life_equal_to_devotion() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_FINALITY])
        .hand(P0, &[SANGUIMANCY])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast_pool(&s, &SANGUIMANCY, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(life(&s, P0), 18);
}

#[test]
fn sanguimancy_with_no_devotion_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SANGUIMANCY])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast_pool(&s, &SANGUIMANCY, vec![]));
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(life(&s, P0), 20);
}

// ----- Servant of Tymaret -----

#[test]
fn servant_of_tymaret_drains_one_when_it_untaps() {
    let s = untap_scenario(&[SERVANT_OF_TYMARET]).build();
    let s = run_untap(&s);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 19);
    assert_eq!(life(&s, P0), 21);
}

#[test]
fn servant_of_tymaret_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[SERVANT_OF_TYMARET])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let t = bf(&s, P0, &SERVANT_OF_TYMARET);
    let i = ability_index(&s, t, "Regenerate");
    let s = resolve_top(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = settle(&cast_from(&s, P1, murder, vec![obj(t)], Payment::tap(&swamps)).unwrap());
    assert!(s.find_on_battlefield(P0, &SERVANT_OF_TYMARET).is_some());
}

// ----- Shrike Harpy -----

fn cast_harpy() -> GameState {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SHRIKE_HARPY])
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT]),
        P0,
        "{3}{B}{B}",
    )
    .build();
    resolve_top(&cast(&s, P0, &SHRIKE_HARPY, vec![], Payment::from_pool()))
}

#[test]
fn shrike_harpy_without_tribute_makes_the_opponent_sacrifice() {
    let s = cast_harpy();
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            player: P1,
            kind: EnterChoiceKind::Tribute(2),
            ..
        })
    ));
    let s = option(&s, P1, 0);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    // P1 chooses which creature to sacrifice.
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = choose(&s, P1, vec![bear]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let harpy = bf(&s, P0, &SHRIKE_HARPY);
    assert_eq!((s.power(harpy), s.toughness(harpy)), (Some(2), Some(2)));
}

#[test]
fn shrike_harpy_with_tribute_is_a_four_four_and_nothing_is_sacrificed() {
    let s = cast_harpy();
    let s = option(&s, P1, 1);
    let s = settle(&s);
    let harpy = bf(&s, P0, &SHRIKE_HARPY);
    assert_eq!(plus_counters(&s, harpy), 2);
    assert_eq!((s.power(harpy), s.toughness(harpy)), (Some(4), Some(4)));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Warchanter of Mogis -----

#[test]
fn warchanter_of_mogis_gives_a_creature_intimidate_until_end_of_turn() {
    let s = untap_scenario(&[WARCHANTER_OF_MOGIS])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = run_untap(&s);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    assert!(s.has_keyword(bear, Keyword::Intimidate));
}

#[test]
fn warchanter_of_mogis_can_only_target_your_creatures() {
    let s = untap_scenario(&[WARCHANTER_OF_MOGIS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = run_untap(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}
