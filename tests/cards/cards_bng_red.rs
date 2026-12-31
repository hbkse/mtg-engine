//! Behaviour tests for the red Born of the Gods (BNG) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

// ----- Whims of the Fates -----

/// Casts Whims of the Fates from P0's hand with the game's random numbers
/// seeded by `seed`, then has each player make their piles: `piles[p]` are
/// player p's first two piles, by card (the third is the rest).
fn whims(scenario: Scenario, seed: u64, piles: [[&[OracleId]; 2]; 2]) -> GameState {
    let mut s = scenario
        .hand(P0, &[WHIMS_OF_THE_FATES])
        .mana(P0, ManaType::Red, 6)
        .build();
    s.rng = mtg_engine::rng::Rng::new(seed);
    let mut s = resolve_top(&cast_pool(&s, &WHIMS_OF_THE_FATES, vec![]));
    for (who, theirs) in [(P0, piles[0]), (P1, piles[1])] {
        for pile in theirs {
            let ids: Vec<ObjectId> = pile
                .iter()
                .map(|c| s.find_on_battlefield(who, c).unwrap())
                .collect();
            match &s.pending {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::SeparatePiles { piles: 3, .. },
                    ..
                }) => assert_eq!(*player, who, "starting with the caster"),
                other => panic!("expected {who:?} to separate, got {other:?}"),
            }
            s = choose(&s, who, ids);
        }
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    s
}

/// Whims of the Fates: each player, starting with you, separates their
/// permanents into three piles; one pile of each is chosen at random and
/// sacrificed. Putting everything in one pile (ruling) loses all or none.
#[test]
fn whims_of_the_fates_sacrifices_one_random_pile_each() {
    let mut outcomes = std::collections::BTreeSet::new();
    for seed in 0..30 {
        let s = whims(
            Scenario::new()
                .battlefield(P0, &[FOREST, BEAR_CUB])
                .battlefield(P1, &[SAVANNAH_LIONS, ISLAND, ORNITHOPTER]),
            seed,
            [[&[FOREST, BEAR_CUB], &[]], [&[SAVANNAH_LIONS], &[ISLAND]]],
        );
        let p0_kept = s.find_on_battlefield(P0, &FOREST).is_some();
        assert_eq!(
            p0_kept,
            s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
            "one pile: all or none"
        );
        let p1_lost = [SAVANNAH_LIONS, ISLAND, ORNITHOPTER]
            .iter()
            .filter(|c| s.find_on_battlefield(P1, c).is_none())
            .count();
        assert_eq!(p1_lost, 1, "one pile of one permanent each");
        assert!(s.find_in_graveyard(P0, &WHIMS_OF_THE_FATES).is_some());
        outcomes.insert(p0_kept);
    }
    assert_eq!(
        outcomes.len(),
        2,
        "P0 sometimes keeps all, sometimes loses all"
    );
}

/// Whims of the Fates (ruling): an Aura may go in a different pile from the
/// creature it enchants; when only the Aura's pile is chosen, only the Aura
/// is sacrificed.
#[test]
fn whims_of_the_fates_an_aura_and_its_creature_in_different_piles() {
    let mut aura_only = false;
    for seed in 0..30 {
        let s = whims(
            Scenario::new()
                .battlefield(P0, &[FOREST])
                .battlefield(P1, &[BEAR_CUB])
                .attached(P1, &PACIFISM, P1, &BEAR_CUB),
            seed,
            [[&[], &[]], [&[PACIFISM], &[BEAR_CUB]]],
        );
        let aura = s.find_on_battlefield(P1, &PACIFISM).is_some();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).is_some();
        if !bear {
            assert!(!aura, "the Aura goes with its creature (rule 704.5m)");
        }
        if !aura && bear {
            aura_only = true;
        }
    }
    assert!(aura_only);
}

// ----- Everflame Eidolon -----

#[test]
fn everflame_eidolon_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&EVERFLAME_EIDOLON, "{2}{R}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn everflame_eidolon_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&EVERFLAME_EIDOLON, "{1}{R}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
}

// ----- Nyxborn Rollicker -----

#[test]
fn nyxborn_rollicker_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&NYXBORN_ROLLICKER, "{1}{R}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn nyxborn_rollicker_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&NYXBORN_ROLLICKER, "{R}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
}

// Everflame Eidolon: {R}: +1/+0, or the enchanted creature's if it's an Aura.
#[test]
fn everflame_eidolon_bestowed_pumps_the_enchanted_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[EVERFLAME_EIDOLON]),
        P0,
        "{2}{R}{R}",
    )
    .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &EVERFLAME_EIDOLON, bear);
    let aura = s.find_on_battlefield(P0, &EVERFLAME_EIDOLON).unwrap();
    let i = ability_index(&s, aura, "{R}");
    let s = resolve_stack(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(3));
}

#[test]
fn everflame_eidolon_pumps_itself_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EVERFLAME_EIDOLON])
        .mana(P0, ManaType::Red, 1)
        .build();
    let e = s.find_on_battlefield(P0, &EVERFLAME_EIDOLON).unwrap();
    let i = ability_index(&s, e, "{R}");
    let s = resolve_stack(&activate(&s, P0, e, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(e), Some(2));
    assert_eq!(s.toughness(e), Some(1));
}

// ===== Helpers for the other red cards =====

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

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn ids_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn is_scry(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    )
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

/// A position in P1's end step, so that P0's creatures untap in P0's next
/// untap step (inspired triggers), with libraries to draw from.
fn about_to_untap(scenario: Scenario) -> Scenario {
    scenario
        .step(Step::End)
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
}

/// Runs to the first thing P0's untap step puts on the stack (or asks).
fn untap_and_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

// ----- Akroan Conscriptor -----

fn conscriptor_position() -> GameState {
    pool_for(
        Scenario::new()
            .battlefield(P0, &[AKROAN_CONSCRIPTOR])
            .battlefield_tapped(P1, &[BEAR_CUB])
            .hand(P0, &[RISE_TO_THE_CHALLENGE]),
        P0,
        "{1}{R}",
    )
    .build()
}

#[test]
fn akroan_conscriptor_steals_untaps_and_hastes_another_creature() {
    let s = conscriptor_position();
    let c = bf(&s, P0, &AKROAN_CONSCRIPTOR);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(s.object(bear).unwrap().tapped);
    let s = cast_pool(&s, &RISE_TO_THE_CHALLENGE, vec![obj(c)]);
    // "Another target creature": not itself.
    assert!(try_targets(&s, vec![obj(c)]).is_err());
    let s = settle(&targets(&s, vec![obj(bear)]));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
    // The spell resolved too.
    assert_eq!(s.power(c), Some(3 + 2));
}

#[test]
fn akroan_conscriptor_can_take_a_creature_you_already_control() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[AKROAN_CONSCRIPTOR, BEAR_CUB])
            .hand(P0, &[RISE_TO_THE_CHALLENGE]),
        P0,
        "{1}{R}",
    )
    .build();
    let c = bf(&s, P0, &AKROAN_CONSCRIPTOR);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &RISE_TO_THE_CHALLENGE, vec![obj(c)]);
    let s = settle(&targets(&s, vec![obj(bear)]));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn akroan_conscriptor_ignores_spells_that_target_others() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[AKROAN_CONSCRIPTOR, BEAR_CUB])
            .hand(P0, &[RISE_TO_THE_CHALLENGE]),
        P0,
        "{1}{R}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &RISE_TO_THE_CHALLENGE, vec![obj(bear)]);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "only the spell");
}

#[test]
fn akroan_conscriptor_control_ends_at_end_of_turn() {
    let s = conscriptor_position();
    let c = bf(&s, P0, &AKROAN_CONSCRIPTOR);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &RISE_TO_THE_CHALLENGE, vec![obj(c)]);
    let s = settle(&targets(&s, vec![obj(bear)]));
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

// ----- Archetype of Aggression -----

#[test]
fn archetype_of_aggression_gives_trample_to_yours_and_takes_it_from_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_AGGRESSION, BEAR_CUB])
        .battlefield(P1, &[ANGRY_RABBLE, BEAR_CUB])
        .build();
    let a = bf(&s, P0, &ARCHETYPE_OF_AGGRESSION);
    assert_eq!((s.power(a), s.toughness(a)), (Some(3), Some(2)));
    assert!(s.is_creature(a));
    assert!(
        s.has_keyword(a, Keyword::Trample),
        "it's a creature you control"
    );
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Trample));
    assert!(
        !s.has_keyword(bf(&s, P1, &ANGRY_RABBLE), Keyword::Trample),
        "an opponent's Angry Rabble loses trample"
    );
}

#[test]
fn archetype_of_aggression_without_it_the_opponent_keeps_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[ANGRY_RABBLE])
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Trample));
    assert!(s.has_keyword(bf(&s, P1, &ANGRY_RABBLE), Keyword::Trample));
}

// Ruling: an effect that would give an opponent's creature trample isn't
// created while you control the Archetype, even if it leaves later.
#[test]
fn archetype_of_aggression_stops_opponents_gaining_trample() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARCHETYPE_OF_AGGRESSION])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[BRUTE_STRENGTH, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let archetype = bf(&s, P0, &ARCHETYPE_OF_AGGRESSION);
    let s = settle(&cast(
        &s,
        P1,
        &BRUTE_STRENGTH,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(5), "the rest of the spell applies");
    assert!(!s.has_keyword(bear, Keyword::Trample));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(archetype)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &ARCHETYPE_OF_AGGRESSION)
            .is_none()
    );
    assert!(
        !s.has_keyword(bear, Keyword::Trample),
        "the effect was never created"
    );
}

#[test]
fn archetype_of_aggression_each_controlling_one_leaves_nobody_trampling() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_AGGRESSION, BEAR_CUB])
        .battlefield(P1, &[ARCHETYPE_OF_AGGRESSION, BEAR_CUB])
        .build();
    for p in [P0, P1] {
        assert!(!s.has_keyword(bf(&s, p, &BEAR_CUB), Keyword::Trample));
        assert!(!s.has_keyword(bf(&s, p, &ARCHETYPE_OF_AGGRESSION), Keyword::Trample));
    }
}

// ----- Bolt of Keranos -----

fn bolt_position() -> GameState {
    pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[BOLT_OF_KERANOS])
            .hand(P1, &[MURDER])
            .library(P0, &[PLAINS, PLAINS, PLAINS]),
        P0,
        "{1}{R}{R}",
    )
    .mana(P1, ManaType::Black, 3)
    .build()
}

#[test]
fn bolt_of_keranos_hits_a_player_and_scries() {
    let s = bolt_position();
    let s = resolve_top(&cast_pool(&s, &BOLT_OF_KERANOS, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 17);
    assert!(is_scry(&s));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

#[test]
fn bolt_of_keranos_kills_a_creature_and_scries() {
    let s = bolt_position();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &BOLT_OF_KERANOS, vec![obj(bear)]));
    assert!(is_scry(&s));
    let s = keep_all(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

// Ruling: if the target is illegal, the spell doesn't resolve: no scry.
#[test]
fn bolt_of_keranos_with_an_illegal_target_doesnt_scry() {
    let s = bolt_position();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &BOLT_OF_KERANOS, vec![obj(bear)]);
    let s = act(&s, GameAction::pass(P0));
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = cast_from(&s, P1, murder, vec![obj(bear)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.pending.is_none(), "it fizzled: no scry");
}

// ----- Cyclops of One-Eyed Pass -----

#[test]
fn cyclops_of_one_eyed_pass_is_a_five_two() {
    let (s, id) = cast_creature(&CYCLOPS_OF_ONE_EYED_PASS, "{2}{R}{R}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(2)));
}

// ----- Epiphany Storm -----

#[test]
fn epiphany_storm_gives_the_creature_a_rummage_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &EPIPHANY_STORM, P0, &BEAR_CUB)
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, b, "Draw a card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, b, i, vec![], payment).unwrap());
    assert!(s.object(b).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn epiphany_storm_needs_the_mana_and_the_untapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &EPIPHANY_STORM, P0, &BEAR_CUB)
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Green, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, b, "Draw a card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, b, i, vec![], payment).is_err(),
        "no red mana"
    );
}

#[test]
fn epiphany_storm_gives_nothing_to_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .attached(P0, &EPIPHANY_STORM, P0, &BEAR_CUB)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(
        s.abilities_of(giant)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
}

// ----- Fall of the Hammer -----

fn hammer_position() -> GameState {
    pool_for(
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[FALL_OF_THE_HAMMER])
            .hand(P1, &[GIANT_GROWTH, MURDER]),
        P0,
        "{1}{R}",
    )
    .mana(P1, ManaType::Green, 1)
    .mana(P1, ManaType::Black, 3)
    .build()
}

#[test]
fn fall_of_the_hammer_deals_damage_equal_to_power() {
    let s = hammer_position();
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(
        &s,
        &FALL_OF_THE_HAMMER,
        vec![obj(giant), obj(angel)],
    ));
    assert_eq!(damage_on(&s, angel), 3);
    assert_eq!(damage_on(&s, giant), 0, "the giant isn't hurt");
}

// Ruling: the damage is based on the first target's power as it resolves.
#[test]
fn fall_of_the_hammer_uses_power_as_it_resolves() {
    let s = hammer_position();
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_pool(&s, &FALL_OF_THE_HAMMER, vec![obj(giant), obj(angel)]);
    let s = act(&s, GameAction::pass(P0));
    let growth = s.find_in_hand(P1, &GIANT_GROWTH).unwrap();
    let s = cast_from(&s, P1, growth, vec![obj(giant)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "6 damage"
    );
}

// Ruling: if the first target is illegal, nothing deals damage.
#[test]
fn fall_of_the_hammer_with_the_first_target_gone_does_nothing() {
    let s = hammer_position();
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_pool(&s, &FALL_OF_THE_HAMMER, vec![obj(giant), obj(angel)]);
    let s = act(&s, GameAction::pass(P0));
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = cast_from(&s, P1, murder, vec![obj(giant)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(damage_on(&s, angel), 0);
}

#[test]
fn fall_of_the_hammer_needs_another_creature_you_control_the_first() {
    let s = hammer_position();
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &FALL_OF_THE_HAMMER,
            vec![obj(giant), obj(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "another target creature"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &FALL_OF_THE_HAMMER,
            vec![obj(angel), obj(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "the first is a creature you control"
    );
}

// ----- Fated Conflagration -----

fn conflagration_position(opponents_turn: bool) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FATED_CONFLAGRATION])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 4);
    if opponents_turn {
        sc = sc.active_player(P1);
    }
    let s = sc.build();
    if opponents_turn {
        act(&s, GameAction::pass(P1))
    } else {
        s
    }
}

#[test]
fn fated_conflagration_deals_five_and_scries_on_your_turn() {
    let s = conflagration_position(false);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_pool(&s, &FATED_CONFLAGRATION, vec![obj(giant)]));
    assert!(is_scry(&s));
    let s = keep_all(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn fated_conflagration_doesnt_scry_on_an_opponents_turn() {
    let s = conflagration_position(true);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_pool(&s, &FATED_CONFLAGRATION, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.pending.is_none());
}

#[test]
fn fated_conflagration_refuses_a_player() {
    let s = conflagration_position(false);
    assert!(
        try_cast(
            &s,
            P0,
            &FATED_CONFLAGRATION,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Fearsome Temper -----

#[test]
fn fearsome_temper_gives_plus_two_and_stops_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .attached(P0, &FEARSOME_TEMPER, P0, &BEAR_CUB)
        .battlefield(P1, &[CANYON_MINOTAUR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let blocker = bf(&s, P1, &CANYON_MINOTAUR);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    let i = ability_index(&s, bear, "can't block this creature");
    let s =
        resolve_top(&activate(&s, P0, bear, i, vec![obj(blocker)], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear, giant], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(blocker, bear)]).is_err());
    // The creature can still block other attackers.
    assert!(try_declare_blocks(&s, P1, &[(blocker, giant)]).is_ok());
}

#[test]
fn fearsome_temper_ability_needs_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FEARSOME_TEMPER, P0, &BEAR_CUB)
        .battlefield(P1, &[CANYON_MINOTAUR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let blocker = bf(&s, P1, &CANYON_MINOTAUR);
    let i = ability_index(&s, bear, "can't block this creature");
    assert!(activate(&s, P0, bear, i, vec![obj(blocker)], Payment::from_pool()).is_err());
}

// ----- Felhide Spiritbinder -----

fn felhide_position() -> GameState {
    about_to_untap(
        Scenario::new()
            .battlefield_tapped(P0, &[FELHIDE_SPIRITBINDER])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT]),
    )
    .build()
}

#[test]
fn felhide_spiritbinder_copies_a_creature_as_an_enchantment_with_haste() {
    let s = untap_and_trigger(&felhide_position());
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = targets(&s, vec![obj(giant)]);
    let s = resolve_top(&s);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Hill Giant")
        .expect("a token copy")
        .id;
    let ch = s.characteristics(copy).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert!(ch.types.contains(&CardType::Enchantment));
    assert!(ch.types.contains(&CardType::Creature));
    assert!(s.has_keyword(copy, Keyword::Haste));
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(3), Some(3)));
    // Exiled at the beginning of the next end step.
    let s = through_end_step(&s);
    assert!(
        s.permanents()
            .all(|o| !(o.controller == P0 && o.card.name == "Hill Giant")),
        "the token is exiled"
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

#[test]
fn felhide_spiritbinder_may_decline_to_pay() {
    let s = untap_and_trigger(&felhide_position());
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&targets(&s, vec![obj(giant)]));
    let s = pay(&s, P0, None);
    assert!(
        s.permanents()
            .all(|o| !(o.controller == P0 && o.card.name == "Hill Giant"))
    );
}

#[test]
fn felhide_spiritbinder_targets_another_creature() {
    let s = untap_and_trigger(&felhide_position());
    let felhide = bf(&s, P0, &FELHIDE_SPIRITBINDER);
    assert!(try_targets(&s, vec![obj(felhide)]).is_err());
}

#[test]
fn felhide_spiritbinder_doesnt_trigger_on_entering() {
    let (s, _) = cast_creature(&FELHIDE_SPIRITBINDER, "{3}{R}");
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

// ----- Flame-Wreathed Phoenix -----

fn cast_phoenix() -> GameState {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[FLAME_WREATHED_PHOENIX, LIGHTNING_BOLT])
            .hand(P1, &[MURDER]),
        P0,
        "{2}{R}{R}",
    )
    .mana(P0, ManaType::Red, 2)
    .mana(P1, ManaType::Black, 3)
    .build();
    resolve_top(&cast(
        &s,
        P0,
        &FLAME_WREATHED_PHOENIX,
        vec![],
        Payment::from_pool(),
    ))
}

#[test]
fn flame_wreathed_phoenix_with_tribute_paid_is_a_five_five_with_no_haste() {
    let s = cast_phoenix();
    let s = option(&s, P1, 1);
    let s = settle(&s);
    let p = bf(&s, P0, &FLAME_WREATHED_PHOENIX);
    assert_eq!(plus_counters(&s, p), 2);
    assert_eq!((s.power(p), s.toughness(p)), (Some(5), Some(5)));
    assert!(s.has_keyword(p, Keyword::Flying));
    assert!(!s.has_keyword(p, Keyword::Haste));
    // It dies and stays dead.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(p)], Payment::from_pool()).unwrap());
    assert_eq!(damage_on(&s, p), 3);
}

#[test]
fn flame_wreathed_phoenix_unpaid_has_haste_and_returns_to_hand_when_it_dies() {
    let s = cast_phoenix();
    let s = option(&s, P1, 0);
    let s = settle(&s);
    let p = bf(&s, P0, &FLAME_WREATHED_PHOENIX);
    assert_eq!((s.power(p), s.toughness(p)), (Some(3), Some(3)));
    assert!(s.has_keyword(p, Keyword::Haste));
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(p)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FLAME_WREATHED_PHOENIX).is_none());
    assert!(s.find_in_hand(P0, &FLAME_WREATHED_PHOENIX).is_some());
    assert!(s.find_in_graveyard(P0, &FLAME_WREATHED_PHOENIX).is_none());
}

#[test]
fn flame_wreathed_phoenix_keeps_haste_and_the_ability_past_end_of_turn() {
    let s = cast_phoenix();
    let s = settle(&option(&s, P1, 0));
    let p = bf(&s, P0, &FLAME_WREATHED_PHOENIX);
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let p = s
        .find_on_battlefield(P0, &FLAME_WREATHED_PHOENIX)
        .unwrap_or(p);
    assert!(s.has_keyword(p, Keyword::Haste), "no duration: it lasts");
}

// Ruling: the trigger resolves even if the creature left the battlefield.
#[test]
fn flame_wreathed_phoenix_trigger_resolves_after_it_left() {
    let s = cast_phoenix();
    let s = option(&s, P1, 0);
    let p = bf(&s, P0, &FLAME_WREATHED_PHOENIX);
    let s = act(&s, GameAction::pass(P0));
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = cast_from(&s, P1, murder, vec![obj(p)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FLAME_WREATHED_PHOENIX).is_none());
    assert!(
        s.find_in_graveyard(P0, &FLAME_WREATHED_PHOENIX).is_some(),
        "it didn't have the ability when it died"
    );
}

// ----- Forgestoker Dragon -----

fn dragon_position() -> GameState {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FORGESTOKER_DRAGON])
        .battlefield(P1, &[WIND_DRAKE, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build()
}

#[test]
fn forgestoker_dragon_pings_and_stops_a_creature_blocking() {
    let s = dragon_position();
    let d = bf(&s, P0, &FORGESTOKER_DRAGON);
    let drake = bf(&s, P1, &WIND_DRAKE);
    assert_eq!((s.power(d), s.toughness(d)), (Some(5), Some(4)));
    let i = ability_index(&s, d, "can't block this combat");
    assert!(
        activate(&s, P0, d, i, vec![obj(drake)], Payment::from_pool()).is_err(),
        "only if it's attacking"
    );
    let s = attack(&s, P0, &[d], P1);
    let s = resolve_top(&activate(&s, P0, d, i, vec![obj(drake)], Payment::from_pool()).unwrap());
    assert_eq!(damage_on(&s, drake), 1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(drake, d)]).is_err());
}

#[test]
fn forgestoker_dragon_target_that_wasnt_pinged_can_still_block() {
    let s = dragon_position();
    let d = bf(&s, P0, &FORGESTOKER_DRAGON);
    let drake = bf(&s, P1, &WIND_DRAKE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, d, "can't block this combat");
    let s = attack(&s, P0, &[d], P1);
    let s = resolve_top(&activate(&s, P0, d, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(drake, d)]).is_ok());
}

// Ruling: it can target any creature, including one of yours.
#[test]
fn forgestoker_dragon_can_target_any_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FORGESTOKER_DRAGON, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let d = bf(&s, P0, &FORGESTOKER_DRAGON);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, d, "can't block this combat");
    let s = attack(&s, P0, &[d], P1);
    let s = resolve_top(&activate(&s, P0, d, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!(damage_on(&s, bear), 1);
}

// ----- Impetuous Sunchaser -----

#[test]
fn impetuous_sunchaser_has_flying_and_haste_and_must_attack() {
    let (s, id) = cast_creature(&IMPETUOUS_SUNCHASER, "{1}{R}");
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Haste));
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[id], P1).is_ok());
}

// ----- Kragma Butcher -----

#[test]
fn kragma_butcher_gets_plus_two_when_it_untaps() {
    let s = about_to_untap(Scenario::new().battlefield_tapped(P0, &[KRAGMA_BUTCHER])).build();
    let k = bf(&s, P0, &KRAGMA_BUTCHER);
    assert_eq!(s.power(k), Some(2));
    let s = untap_and_trigger(&s);
    let s = settle(&s);
    assert_eq!((s.power(k), s.toughness(k)), (Some(4), Some(3)));
}

#[test]
fn kragma_butcher_doesnt_trigger_on_entering() {
    let (s, id) = cast_creature(&KRAGMA_BUTCHER, "{2}{R}");
    assert!(s.stack.is_empty());
    assert_eq!(s.power(id), Some(2));
}

// ----- Lightning Volley -----

#[test]
fn lightning_volley_lets_your_creatures_ping_this_turn() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_VOLLEY]),
        P0,
        "{3}{R}",
    )
    .build();
    let s = settle(&cast_pool(&s, &LIGHTNING_VOLLEY, vec![]));
    let mine = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, mine, "deals 1 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mine,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(life(&s, P1), 19);
    assert!(s.object(mine).unwrap().tapped);
    let j = ability_index(&s, giant, "deals 1 damage to any target");
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s =
        resolve_top(&activate(&s, P0, giant, j, vec![obj(theirs)], Payment::default()).unwrap());
    assert_eq!(damage_on(&s, theirs), 1);
    // An opponent's creature didn't gain it.
    assert!(
        s.abilities_of(theirs)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
}

// Rule 611.2c: it affects only the creatures you control as it resolves.
#[test]
fn lightning_volley_doesnt_reach_creatures_that_arrive_later() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_VOLLEY, HILL_GIANT]),
        P0,
        "{3}{R}{3}{R}{R}",
    )
    .build();
    let s = settle(&cast_pool(&s, &LIGHTNING_VOLLEY, vec![]));
    let s = settle(&cast_pool(&s, &HILL_GIANT, vec![]));
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(
        s.abilities_of(giant)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
}

#[test]
fn lightning_volley_ends_at_end_of_turn() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_VOLLEY]),
        P0,
        "{3}{R}",
    )
    .unknown_library(P0, 5)
    .unknown_library(P1, 5)
    .build();
    let s = settle(&cast_pool(&s, &LIGHTNING_VOLLEY, vec![]));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(
        s.abilities_of(bear)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
}

// ----- Oracle of Bones -----

fn cast_oracle() -> GameState {
    let s = pool_for(
        Scenario::new().hand(P0, &[ORACLE_OF_BONES, LIGHTNING_BOLT, SERRA_ANGEL]),
        P0,
        "{2}{R}{R}",
    )
    .build();
    resolve_top(&cast(
        &s,
        P0,
        &ORACLE_OF_BONES,
        vec![],
        Payment::from_pool(),
    ))
}

#[test]
fn oracle_of_bones_unpaid_casts_an_instant_free() {
    let s = cast_oracle();
    let s = option(&s, P1, 0);
    let s = resolve_top(&s);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => cards.clone(),
        other => panic!("expected a free cast, got {other:?}"),
    };
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert_eq!(cards, vec![bolt], "only instants and sorceries");
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
    let o = bf(&s, P0, &ORACLE_OF_BONES);
    assert!(s.has_keyword(o, Keyword::Haste));
    assert_eq!(s.power(o), Some(3));
}

#[test]
fn oracle_of_bones_may_decline_to_cast() {
    let s = cast_oracle();
    let s = option(&s, P1, 0);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn oracle_of_bones_with_tribute_paid_casts_nothing() {
    let s = cast_oracle();
    let s = option(&s, P1, 1);
    let s = settle(&s);
    let o = bf(&s, P0, &ORACLE_OF_BONES);
    assert_eq!((s.power(o), s.toughness(o)), (Some(5), Some(3)));
    assert_eq!(plus_counters(&s, o), 2);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn oracle_of_bones_with_no_instant_or_sorcery_in_hand_does_nothing() {
    let s = pool_for(
        Scenario::new().hand(P0, &[ORACLE_OF_BONES, SERRA_ANGEL]),
        P0,
        "{2}{R}{R}",
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ORACLE_OF_BONES,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&option(&s, P1, 0));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

// ----- Pharagax Giant -----

fn cast_pharagax() -> GameState {
    let s = pool_for(Scenario::new().hand(P0, &[PHARAGAX_GIANT]), P0, "{4}{R}").build();
    resolve_top(&cast(&s, P0, &PHARAGAX_GIANT, vec![], Payment::from_pool()))
}

#[test]
fn pharagax_giant_unpaid_deals_five_to_each_opponent() {
    let s = settle(&option(&cast_pharagax(), P1, 0));
    assert_eq!(life(&s, P1), 15);
    assert_eq!(life(&s, P0), 20);
    let g = bf(&s, P0, &PHARAGAX_GIANT);
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(3)));
}

#[test]
fn pharagax_giant_with_tribute_paid_is_a_five_five_and_deals_no_damage() {
    let s = settle(&option(&cast_pharagax(), P1, 1));
    assert_eq!(life(&s, P1), 20);
    let g = bf(&s, P0, &PHARAGAX_GIANT);
    assert_eq!(plus_counters(&s, g), 2);
    assert_eq!((s.power(g), s.toughness(g)), (Some(5), Some(5)));
}

// ----- Pinnacle of Rage -----

fn pinnacle_position() -> GameState {
    pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[PINNACLE_OF_RAGE]),
        P0,
        "{4}{R}{R}",
    )
    .build()
}

#[test]
fn pinnacle_of_rage_deals_three_to_each_of_two_targets() {
    let s = pinnacle_position();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &PINNACLE_OF_RAGE,
        vec![obj(bear), Target::Player(P1)],
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn pinnacle_of_rage_can_hit_both_players() {
    let s = pinnacle_position();
    let s = settle(&cast_pool(
        &s,
        &PINNACLE_OF_RAGE,
        vec![Target::Player(P0), Target::Player(P1)],
    ));
    assert_eq!((life(&s, P0), life(&s, P1)), (17, 17));
}

#[test]
fn pinnacle_of_rage_needs_two_different_targets() {
    let s = pinnacle_position();
    let bear = bf(&s, P1, &BEAR_CUB);
    for t in [
        vec![Target::Player(P1)],
        vec![Target::Player(P1), Target::Player(P1)],
        vec![obj(bear), obj(bear)],
    ] {
        assert!(
            try_cast(&s, P0, &PINNACLE_OF_RAGE, t, Payment::from_pool()).is_err(),
            "two legal, distinct targets"
        );
    }
}

// ----- Reckless Reveler -----

#[test]
fn reckless_reveler_sacrifices_itself_to_destroy_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_REVELER])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let r = bf(&s, P0, &RECKLESS_REVELER);
    let ring = bf(&s, P1, &SOL_RING);
    let i = ability_index(&s, r, "Destroy target artifact");
    let s = activate(&s, P0, r, i, vec![obj(ring)], Payment::from_pool()).unwrap();
    assert!(
        s.find_on_battlefield(P0, &RECKLESS_REVELER).is_none(),
        "a cost"
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

#[test]
fn reckless_reveler_refuses_a_non_artifact_and_needs_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_REVELER])
        .battlefield(P1, &[BEAR_CUB, SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let r = bf(&s, P0, &RECKLESS_REVELER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let ring = bf(&s, P1, &SOL_RING);
    let i = ability_index(&s, r, "Destroy target artifact");
    assert!(activate(&s, P0, r, i, vec![obj(bear)], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_REVELER])
        .battlefield(P1, &[SOL_RING])
        .build();
    let r = bf(&s, P0, &RECKLESS_REVELER);
    let ring2 = bf(&s, P1, &SOL_RING);
    let _ = ring;
    assert!(activate(&s, P0, r, i, vec![obj(ring2)], Payment::from_pool()).is_err());
}

// ----- Rise to the Challenge -----

#[test]
fn rise_to_the_challenge_pumps_and_gives_first_strike() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[RISE_TO_THE_CHALLENGE]),
        P0,
        "{1}{R}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &RISE_TO_THE_CHALLENGE, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn rise_to_the_challenge_can_target_an_opponents_creature_and_refuses_a_player() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[RISE_TO_THE_CHALLENGE]),
        P0,
        "{1}{R}",
    )
    .build();
    assert!(
        try_cast(
            &s,
            P0,
            &RISE_TO_THE_CHALLENGE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &RISE_TO_THE_CHALLENGE, vec![obj(bear)]));
    assert_eq!(s.power(bear), Some(4));
}

// ----- Satyr Firedancer -----

fn firedancer_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[SATYR_FIREDANCER, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build()
}

#[test]
fn satyr_firedancer_passes_spell_damage_to_an_opponents_creature() {
    let s = firedancer_position();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 17);
    // Only a creature that player controls is a legal target.
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(try_targets(&s, vec![obj(bear)]).is_err());
    let s = settle(&targets(&s, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "3 damage");
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn satyr_firedancer_ignores_spells_that_hit_a_creature_or_yourself() {
    let s = firedancer_position();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s1 = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(giant)]));
    assert!(s1.pending.is_none());
    assert!(s1.stack.is_empty());
    let s2 = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
    assert!(s2.pending.is_none());
    assert!(s2.stack.is_empty());
}

#[test]
fn satyr_firedancer_is_an_enchantment_creature() {
    let (s, id) = cast_creature(&SATYR_FIREDANCER, "{1}{R}");
    let ch = s.characteristics(id).unwrap();
    assert!(ch.types.contains(&CardType::Enchantment));
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
}

// ----- Satyr Nyx-Smith -----

fn nyx_smith_position() -> GameState {
    about_to_untap(
        Scenario::new()
            .battlefield_tapped(P0, &[SATYR_NYX_SMITH])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN]),
    )
    .build()
}

#[test]
fn satyr_nyx_smith_pays_for_a_hasty_enchantment_elemental() {
    let s = untap_and_trigger(&nyx_smith_position());
    let s = resolve_top(&s);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let e = ids_named(&s, P0, "Elemental Token");
    assert_eq!(e.len(), 1);
    let e = e[0];
    let ch = s.characteristics(e).unwrap();
    assert!(ch.types.contains(&CardType::Enchantment));
    assert!(ch.types.contains(&CardType::Creature));
    assert!(s.has_keyword(e, Keyword::Haste));
    assert_eq!((s.power(e), s.toughness(e)), (Some(3), Some(1)));
}

#[test]
fn satyr_nyx_smith_may_decline_to_pay() {
    let s = untap_and_trigger(&nyx_smith_position());
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(ids_named(&s, P0, "Elemental Token").is_empty());
}

#[test]
fn satyr_nyx_smith_doesnt_trigger_on_entering() {
    let (s, id) = cast_creature(&SATYR_NYX_SMITH, "{2}{R}");
    assert!(s.stack.is_empty());
    assert!(s.has_keyword(id, Keyword::Haste));
}

// ----- Scouring Sands -----

#[test]
fn scouring_sands_pings_only_opponents_creatures_and_scries() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
            .hand(P0, &[SCOURING_SANDS])
            .library(P0, &[PLAINS, PLAINS]),
        P0,
        "{1}{R}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &SCOURING_SANDS, vec![]));
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(damage_on(&s, mine), 0);
    assert_eq!(damage_on(&s, theirs), 1);
    assert_eq!(damage_on(&s, angel), 1);
    assert!(is_scry(&s));
}

#[test]
fn scouring_sands_scries_even_with_no_creatures() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SCOURING_SANDS])
            .library(P0, &[PLAINS, PLAINS]),
        P0,
        "{1}{R}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &SCOURING_SANDS, vec![]));
    assert!(is_scry(&s));
}

// ----- Searing Blood -----

fn searing_position(extra: &[OracleId]) -> GameState {
    let mut hand = vec![SEARING_BLOOD];
    hand.extend_from_slice(extra);
    Scenario::new()
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .hand(P0, &hand)
        .mana(P0, ManaType::Red, 8)
        .build()
}

#[test]
fn searing_blood_kills_a_creature_and_hurts_its_controller() {
    let s = searing_position(&[]);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SEARING_BLOOD, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(life(&s, P1), 17);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn searing_blood_waits_for_the_creature_to_die_later_this_turn() {
    let s = searing_position(&[LIGHTNING_BOLT]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &SEARING_BLOOD, vec![obj(giant)]));
    assert_eq!(damage_on(&s, giant), 2);
    assert_eq!(life(&s, P1), 20, "it hasn't died");
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(life(&s, P1), 17, "any cause of death counts");
}

#[test]
fn searing_blood_does_nothing_if_the_creature_survives_the_turn() {
    let s = searing_position(&[]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &SEARING_BLOOD, vec![obj(giant)]));
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(life(&s, P1), 20);
}

// Ruling: it hurts whoever controls the creature when it dies.
#[test]
fn searing_blood_hurts_the_controller_at_the_time_it_dies() {
    let s = searing_position(&[ACT_OF_TREASON, LIGHTNING_BOLT]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &SEARING_BLOOD, vec![obj(giant)]));
    let s = settle(&cast_pool(&s, &ACT_OF_TREASON, vec![obj(giant)]));
    assert_eq!(s.object(giant).unwrap().controller, P0);
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(giant)]));
    assert_eq!(life(&s, P0), 17, "P0 controlled it when it died");
    assert_eq!(life(&s, P1), 20);
}

// ----- Stormcaller of Keranos -----

#[test]
fn stormcaller_of_keranos_has_haste_and_scries_for_one_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMCALLER_OF_KERANOS])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = bf(&s, P0, &STORMCALLER_OF_KERANOS);
    assert!(s.has_keyword(c, Keyword::Haste));
    assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(2)));
    let i = ability_index(&s, c, "Scry 1");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(is_scry(&s));
}

#[test]
fn stormcaller_of_keranos_needs_blue_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMCALLER_OF_KERANOS])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = bf(&s, P0, &STORMCALLER_OF_KERANOS);
    let i = ability_index(&s, c, "Scry 1");
    assert!(activate(&s, P0, c, i, vec![], Payment::from_pool()).is_err());
}

// ----- Thunder Brute -----

fn cast_brute() -> GameState {
    let s = pool_for(Scenario::new().hand(P0, &[THUNDER_BRUTE]), P0, "{4}{R}{R}").build();
    resolve_top(&cast(&s, P0, &THUNDER_BRUTE, vec![], Payment::from_pool()))
}

#[test]
fn thunder_brute_unpaid_gains_haste() {
    let s = settle(&option(&cast_brute(), P1, 0));
    let b = bf(&s, P0, &THUNDER_BRUTE);
    assert_eq!((s.power(b), s.toughness(b)), (Some(5), Some(5)));
    assert!(s.has_keyword(b, Keyword::Haste));
    assert!(s.has_keyword(b, Keyword::Trample));
}

#[test]
fn thunder_brute_with_tribute_paid_is_an_eight_eight_without_haste() {
    let s = settle(&option(&cast_brute(), P1, 1));
    let b = bf(&s, P0, &THUNDER_BRUTE);
    assert_eq!(plus_counters(&s, b), 3);
    assert_eq!((s.power(b), s.toughness(b)), (Some(8), Some(8)));
    assert!(!s.has_keyword(b, Keyword::Haste));
    assert!(s.has_keyword(b, Keyword::Trample));
}

#[test]
fn thunder_brute_haste_ends_at_end_of_turn() {
    let s = settle(&option(&cast_brute(), P1, 0));
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let b = bf(&s, P0, &THUNDER_BRUTE);
    assert!(!s.has_keyword(b, Keyword::Haste));
}

// ----- Thunderous Might -----

#[test]
fn thunderous_might_pumps_by_devotion_to_red_when_it_attacks() {
    // Devotion to red: Thunderous Might {1}{R} and Akroan Crusader {R}.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, AKROAN_CRUSADER])
        .attached(P0, &THUNDEROUS_MIGHT, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(2));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = settle(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
}

#[test]
fn thunderous_might_ignores_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .attached(P0, &THUNDEROUS_MIGHT, P0, &BEAR_CUB)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[giant], P1);
    let s = settle(&s);
    assert_eq!(s.power(giant), Some(3));
}

#[test]
fn thunderous_might_counts_devotion_only_on_the_battlefield() {
    // A red card in hand isn't a permanent: only the Aura's own {R}.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THUNDEROUS_MIGHT, P0, &BEAR_CUB)
        .hand(P0, &[AKROAN_CRUSADER])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = settle(&s);
    assert_eq!(s.power(bear), Some(3));
}

/// Tribute's counters are put by the opponent, and Grumgully's by the
/// Phoenix's controller: Vorinclex halves the first and doubles the second
/// (614.16).
#[test]
fn flame_wreathed_phoenix_enters_with_counters_two_players_put() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER, GRUMGULLY_THE_GENEROUS])
        .hand(P0, &[FLAME_WREATHED_PHOENIX])
        .build();
    let mut s = play(&s, P0, &FLAME_WREATHED_PHOENIX, vec![]);
    while s.pending.is_some() {
        let who = s.pending.as_ref().unwrap().player();
        s = option(&s, who, if who == P1 { 1 } else { 0 });
    }
    assert_eq!(pt(&s, bf(&s, P0, &FLAME_WREATHED_PHOENIX)), (6, 6));
}
