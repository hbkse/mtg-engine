//! Behaviour tests for the black Journey into Nyx (JOU) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Gnarled Scarhide -----

#[test]
fn gnarled_scarhide_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&GNARLED_SCARHIDE, "{3}{B}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn gnarled_scarhide_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&GNARLED_SCARHIDE, "{B}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(1));
}

// Gnarled Scarhide: neither it nor the creature it enchants can block.
#[test]
fn gnarled_scarhide_bestowed_creature_cant_block() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[GNARLED_SCARHIDE]),
        P0,
        "{3}{B}",
    )
    .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &GNARLED_SCARHIDE, theirs);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, mine)]).is_err());
}

#[test]
fn gnarled_scarhide_as_a_creature_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GNARLED_SCARHIDE, BEAR_CUB])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let scar = s.find_on_battlefield(P1, &GNARLED_SCARHIDE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(scar, mine)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bear, mine)]).is_ok());
}

// ===== Helpers for the non-bestow black cards =====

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

/// Resolves the stack, stopping at the first decision.
fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

/// Answers a trigger's target prompt.
fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn p1p1(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// P0 casts Font of Return ({1}{B}), an enchantment, from `scenario`
/// (which needs it in P0's hand), so constellation triggers.
fn enter_font(scenario: Scenario) -> GameState {
    let s = pool_for(scenario, P0, "{1}{B}").build();
    resolve_top(&cast_pool(&s, &FONT_OF_RETURN, vec![]))
}

/// P0's untap step with `creatures` tapped: an inspired ability is on the
/// stack or asking for targets.
fn untap_scenario(creatures: &[OracleId]) -> Scenario {
    Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield_tapped(P0, creatures)
        .unknown_library(P1, 5)
        .unknown_library(P0, 5)
}

fn run_untap(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

// ----- Agent of Erebos -----

#[test]
fn agent_of_erebos_exiles_a_graveyard_as_it_enters() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[AGENT_OF_EREBOS])
            .graveyard(P1, &[BEAR_CUB, HILL_GIANT]),
        P0,
        "{3}{B}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &AGENT_OF_EREBOS, vec![]));
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
}

#[test]
fn agent_of_erebos_triggers_for_another_enchantment_and_may_target_you() {
    let s = enter_font(
        Scenario::new()
            .battlefield(P0, &[AGENT_OF_EREBOS])
            .hand(P0, &[FONT_OF_RETURN])
            .graveyard(P0, &[BEAR_CUB])
            .graveyard(P1, &[HILL_GIANT]),
    );
    let s = targets(&s, vec![Target::Player(P0)]);
    let s = settle(&s);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

#[test]
fn agent_of_erebos_ignores_a_nonenchantment_entering() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[AGENT_OF_EREBOS])
            .hand(P0, &[BEAR_CUB])
            .graveyard(P1, &[HILL_GIANT]),
        P0,
        "{1}{G}",
    )
    .build();
    let s = settle(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

// ----- Aspect of Gorgon -----

#[test]
fn aspect_of_gorgon_gives_plus_one_plus_three_and_deathtouch() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[ASPECT_OF_GORGON]),
        P0,
        "{2}{B}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &ASPECT_OF_GORGON, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
}

#[test]
fn aspect_of_gorgon_can_only_enchant_a_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FONT_OF_RETURN])
            .hand(P0, &[ASPECT_OF_GORGON]),
        P0,
        "{2}{B}",
    )
    .build();
    let font = bf(&s, P0, &FONT_OF_RETURN);
    assert!(
        try_cast(
            &s,
            P0,
            &ASPECT_OF_GORGON,
            vec![obj(font)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Bloodcrazed Hoplite -----

fn hoplite_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[BLOODCRAZED_HOPLITE])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build()
}

#[test]
fn bloodcrazed_hoplite_heroic_puts_a_counter_and_removes_one_from_an_opponents_creature() {
    let s = hoplite_scenario();
    let h = bf(&s, P0, &BLOODCRAZED_HOPLITE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(h)]);
    // The heroic trigger resolves first and puts the counter; that trigger
    // then asks for its target.
    let s = resolve_top(&s);
    let s = targets(&s, vec![obj(giant)]);
    let s = settle(&s);
    assert_eq!(p1p1(&s, h), 1);
    assert_eq!(p1p1(&s, giant), 1);
    // Giant Growth (+3/+3) resolved too.
    assert_eq!(
        (s.power(h), s.toughness(h)),
        (Some(2 + 1 + 3), Some(1 + 1 + 3))
    );
}

#[test]
fn bloodcrazed_hoplite_ignores_spells_that_target_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODCRAZED_HOPLITE, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let h = bf(&s, P0, &BLOODCRAZED_HOPLITE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GIANT_GROWTH, vec![obj(bear)]));
    assert_eq!(p1p1(&s, h), 0);
    assert_eq!(p1p1(&s, bf(&s, P1, &HILL_GIANT)), 2);
}

#[test]
fn bloodcrazed_hoplite_second_ability_triggers_for_each_counter() {
    // Its heroic ability puts a counter on it twice: each is a separate
    // trigger.
    let s = Scenario::new()
        .battlefield(P0, &[BLOODCRAZED_HOPLITE])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let h = bf(&s, P0, &BLOODCRAZED_HOPLITE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(h)]);
    let s = resolve_top(&s);
    let s = targets(&s, vec![obj(giant)]);
    let s = settle(&s);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(h)]);
    let s = resolve_top(&s);
    let s = targets(&s, vec![obj(giant)]);
    let s = settle(&s);
    assert_eq!(p1p1(&s, h), 2);
    assert_eq!(p1p1(&s, giant), 0);
}

// ----- Brain Maggot -----

#[test]
fn brain_maggot_exiles_a_nonland_card_until_it_leaves() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[BRAIN_MAGGOT])
            .hand(P1, &[BEAR_CUB, HILL_GIANT, FOREST]),
        P0,
        "{1}{B}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &BRAIN_MAGGOT, vec![]));
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = settle(&s);
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert!(
        s.find_in_hand(P1, &FOREST).is_some(),
        "lands can't be chosen"
    );
}

#[test]
fn brain_maggot_returns_the_card_when_it_leaves() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[BRAIN_MAGGOT, LIGHTNING_BOLT])
            .hand(P1, &[BEAR_CUB]),
        P0,
        "{1}{B}{R}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &BRAIN_MAGGOT, vec![]));
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
        settle(&choose(&s, P0, vec![bear]))
    } else {
        s
    };
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_none());
    let maggot = bf(&s, P0, &BRAIN_MAGGOT);
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(maggot)]));
    assert!(s.find_on_battlefield(P0, &BRAIN_MAGGOT).is_none());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

// Ruling: if it leaves before its ability resolves, the hand is revealed but
// no card is exiled.
#[test]
fn brain_maggot_leaving_in_response_exiles_nothing() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[BRAIN_MAGGOT, LIGHTNING_BOLT])
            .hand(P1, &[BEAR_CUB]),
        P0,
        "{1}{B}{R}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &BRAIN_MAGGOT, vec![]));
    let s = targets(&s, vec![Target::Player(P1)]);
    let maggot = bf(&s, P0, &BRAIN_MAGGOT);
    let s = cast_pool(&s, &LIGHTNING_BOLT, vec![obj(maggot)]);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
        settle(&choose(&s, P0, vec![bear]))
    } else {
        s
    };
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(exiled_owned_by(&s, P1).is_empty());
}

// ----- Cast into Darkness -----

#[test]
fn cast_into_darkness_shrinks_power_and_stops_blocking() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, HILL_GIANT])
            .hand(P0, &[CAST_INTO_DARKNESS]),
        P0,
        "{1}{B}",
    )
    .build();
    let giants = s.find_all_on_battlefield(P1, &HILL_GIANT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &CAST_INTO_DARKNESS, vec![obj(giants[0])]));
    assert_eq!(
        (s.power(giants[0]), s.toughness(giants[0])),
        (Some(1), Some(3))
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giants[0], bear)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giants[1], bear)]).is_ok());
}

// ----- Cruel Feeding -----

#[test]
fn cruel_feeding_one_target_costs_only_b() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CRUEL_FEEDING])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &CRUEL_FEEDING, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

#[test]
fn cruel_feeding_each_extra_target_costs_2b_more() {
    let build = |cost: &str| {
        pool_for(
            Scenario::new()
                .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
                .hand(P0, &[CRUEL_FEEDING]),
            P0,
            cost,
        )
        .build()
    };
    let three_of = |s: &GameState| -> Vec<Target> {
        s.find_all_on_battlefield(P0, &BEAR_CUB)
            .iter()
            .map(|b| obj(*b))
            .collect()
    };
    // Two targets cost {2}{B}{B}; three need {4}{B}{B}{B}.
    let short = build("{2}{B}{B}");
    assert!(
        try_cast(
            &short,
            P0,
            &CRUEL_FEEDING,
            three_of(&short),
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &short,
            P0,
            &CRUEL_FEEDING,
            three_of(&short)[..2].to_vec(),
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = build("{4}{B}{B}{B}");
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let t = three_of(&s);
    let s = settle(&cast_pool(&s, &CRUEL_FEEDING, t));
    for b in bears {
        assert_eq!(s.power(b), Some(3));
        assert!(s.has_keyword(b, Keyword::Lifelink));
    }
}

#[test]
fn cruel_feeding_can_be_cast_with_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[CRUEL_FEEDING])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast_pool(&s, &CRUEL_FEEDING, vec![]));
    assert!(s.stack.is_empty());
}

// ----- Dictate of Erebos -----

#[test]
fn dictate_of_erebos_makes_each_opponent_sacrifice_when_your_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DICTATE_OF_EREBOS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&act(
        &s,
        GameAction::cast(P1, s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap())
            .targets(vec![obj(bear)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "the opponent sacrificed a creature"
    );
}

#[test]
fn dictate_of_erebos_ignores_an_opponents_creature_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[DICTATE_OF_EREBOS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giants = s.find_all_on_battlefield(P1, &HILL_GIANT);
    // 3 damage kills a Hill Giant (3/3): P1's creature dies, P0 keeps all.
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(giants[0])]));
    assert_eq!(count_named(&s, P1, "Hill Giant"), 1);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Doomwake Giant -----

#[test]
fn doomwake_giant_shrinks_opponents_creatures_when_an_enchantment_enters() {
    let s = enter_font(
        Scenario::new()
            .battlefield(P0, &[DOOMWAKE_GIANT, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
            .hand(P0, &[FONT_OF_RETURN]),
    );
    let s = settle(&s);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(1)));
    assert!(
        s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none(),
        "a 1/1 dies"
    );
}

#[test]
fn doomwake_giant_triggers_as_it_enters() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[DOOMWAKE_GIANT])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
        "{4}{B}",
    )
    .build();
    let s = settle(&resolve_top(&cast_pool(&s, &DOOMWAKE_GIANT, vec![])));
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert_eq!(s.power(theirs), Some(1));
}

// ----- Dreadbringer Lampads -----

#[test]
fn dreadbringer_lampads_gives_a_creature_intimidate() {
    let s = enter_font(
        Scenario::new()
            .battlefield(P0, &[DREADBRINGER_LAMPADS, BEAR_CUB])
            .hand(P0, &[FONT_OF_RETURN]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&targets(&s, vec![obj(bear)]));
    assert!(s.has_keyword(bear, Keyword::Intimidate));
    assert!(!s.has_keyword(bf(&s, P0, &DREADBRINGER_LAMPADS), Keyword::Intimidate));
}

#[test]
fn dreadbringer_lampads_can_target_an_opponents_creature() {
    let s = enter_font(
        Scenario::new()
            .battlefield(P0, &[DREADBRINGER_LAMPADS])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[FONT_OF_RETURN]),
    );
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&targets(&s, vec![obj(theirs)]));
    assert!(s.has_keyword(theirs, Keyword::Intimidate));
}

// ----- Extinguish All Hope -----

#[test]
fn extinguish_all_hope_destroys_every_nonenchantment_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, GRIM_GUARDIAN])
            .battlefield(P1, &[HILL_GIANT, MASTER_OF_THE_FEAST, FONT_OF_RETURN])
            .hand(P0, &[EXTINGUISH_ALL_HOPE]),
        P0,
        "{4}{B}{B}",
    )
    .build();
    let s = settle(&cast_pool(&s, &EXTINGUISH_ALL_HOPE, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIM_GUARDIAN).is_some());
    assert!(s.find_on_battlefield(P1, &MASTER_OF_THE_FEAST).is_some());
    assert!(s.find_on_battlefield(P1, &FONT_OF_RETURN).is_some());
}

// ----- Feast of Dreams -----

#[test]
fn feast_of_dreams_destroys_an_enchanted_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .attached(P0, &PACIFISM, P1, &BEAR_CUB)
            .hand(P0, &[FEAST_OF_DREAMS]),
        P0,
        "{1}{B}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &FEAST_OF_DREAMS, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn feast_of_dreams_destroys_an_enchantment_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[GRIM_GUARDIAN])
            .hand(P0, &[FEAST_OF_DREAMS]),
        P0,
        "{1}{B}",
    )
    .build();
    let g = bf(&s, P1, &GRIM_GUARDIAN);
    let s = settle(&cast_pool(&s, &FEAST_OF_DREAMS, vec![obj(g)]));
    assert!(s.find_on_battlefield(P1, &GRIM_GUARDIAN).is_none());
}

#[test]
fn feast_of_dreams_refuses_a_plain_creature_and_a_plain_enchantment() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB, FONT_OF_RETURN])
            .hand(P0, &[FEAST_OF_DREAMS]),
        P0,
        "{1}{B}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let font = bf(&s, P1, &FONT_OF_RETURN);
    assert!(
        try_cast(
            &s,
            P0,
            &FEAST_OF_DREAMS,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &FEAST_OF_DREAMS,
            vec![obj(font)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Felhide Petrifier -----

#[test]
fn felhide_petrifier_gives_other_minotaurs_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[FELHIDE_PETRIFIER, PENSIVE_MINOTAUR, BEAR_CUB])
        .battlefield(P1, &[PENSIVE_MINOTAUR])
        .build();
    let petrifier = bf(&s, P0, &FELHIDE_PETRIFIER);
    assert!(s.has_keyword(petrifier, Keyword::Deathtouch));
    assert!(s.has_keyword(bf(&s, P0, &PENSIVE_MINOTAUR), Keyword::Deathtouch));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Deathtouch));
    assert!(
        !s.has_keyword(bf(&s, P1, &PENSIVE_MINOTAUR), Keyword::Deathtouch),
        "only Minotaurs you control"
    );
}

// ----- Font of Return -----

#[test]
fn font_of_return_returns_up_to_three_creature_cards() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FONT_OF_RETURN])
            .graveyard(
                P0,
                &[
                    BEAR_CUB,
                    HILL_GIANT,
                    LLANOWAR_ELVES,
                    GRIM_GUARDIAN,
                    FONT_OF_RETURN,
                ],
            ),
        P0,
        "{3}{B}",
    )
    .build();
    let font = bf(&s, P0, &FONT_OF_RETURN);
    let i = ability_index(&s, font, "Sacrifice this enchantment");
    let pick: Vec<Target> = [BEAR_CUB, HILL_GIANT, LLANOWAR_ELVES]
        .iter()
        .map(|c| obj(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    let s = settle(&activate(&s, P0, font, i, pick, Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FONT_OF_RETURN).is_none());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(in_graveyard(&s, P0, &GRIM_GUARDIAN));
}

#[test]
fn font_of_return_takes_no_fourth_target_and_no_noncreature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FONT_OF_RETURN])
            .graveyard(
                P0,
                &[
                    BEAR_CUB,
                    HILL_GIANT,
                    LLANOWAR_ELVES,
                    GRIM_GUARDIAN,
                    PACIFISM,
                ],
            ),
        P0,
        "{3}{B}",
    )
    .build();
    let font = bf(&s, P0, &FONT_OF_RETURN);
    let i = ability_index(&s, font, "Sacrifice this enchantment");
    let of = |cs: &[&OracleId]| -> Vec<Target> {
        cs.iter()
            .map(|c| obj(s.find_in_graveyard(P0, c).unwrap()))
            .collect()
    };
    let four = of(&[&BEAR_CUB, &HILL_GIANT, &LLANOWAR_ELVES, &GRIM_GUARDIAN]);
    assert!(activate(&s, P0, font, i, four, Payment::from_pool()).is_err());
    let aura = of(&[&PACIFISM]);
    assert!(activate(&s, P0, font, i, aura, Payment::from_pool()).is_err());
    // No targets at all is fine.
    let s = settle(&activate(&s, P0, font, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FONT_OF_RETURN).is_none());
}

// ----- Grim Guardian -----

#[test]
fn grim_guardian_drains_as_it_enters_and_for_another_enchantment() {
    let s = pool_for(
        Scenario::new().hand(P0, &[GRIM_GUARDIAN, FONT_OF_RETURN]),
        P0,
        "{2}{B}{1}{B}",
    )
    .build();
    let s = settle(&resolve_top(&cast_pool(&s, &GRIM_GUARDIAN, vec![])));
    assert_eq!(life(&s, P1), 19);
    let s = settle(&resolve_top(&cast_pool(&s, &FONT_OF_RETURN, vec![])));
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn grim_guardian_ignores_a_nonenchantment_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GRIM_GUARDIAN])
            .hand(P0, &[BEAR_CUB]),
        P0,
        "{1}{G}",
    )
    .build();
    let s = settle(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert_eq!(life(&s, P1), 20);
}

// ----- King Macar, the Gold-Cursed -----

#[test]
fn king_macar_exiles_a_creature_and_makes_a_gold_token() {
    let s = untap_scenario(&[KING_MACAR_THE_GOLD_CURSED])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = run_untap(&s);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(
        count_named(&s, P0, "Gold Token"),
        1,
        "King Macar's controller makes it"
    );
    assert_eq!(count_named(&s, P1, "Gold Token"), 0);
}

#[test]
fn king_macar_may_decline() {
    let s = untap_scenario(&[KING_MACAR_THE_GOLD_CURSED])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = run_untap(&s);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(count_named(&s, P0, "Gold Token"), 0);
}

// ----- Master of the Feast -----

#[test]
fn master_of_the_feast_makes_each_opponent_draw_in_your_upkeep() {
    let s = untap_scenario(&[MASTER_OF_THE_FEAST]).build();
    assert_eq!(s.player(P1).hand.len(), 0);
    let s = run_untap(&s);
    let s = settle(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn master_of_the_feast_has_flying_and_is_5_5() {
    let (s, id) = cast_creature(&MASTER_OF_THE_FEAST, "{1}{B}{B}");
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
    assert!(
        s.characteristics(id)
            .unwrap()
            .has_type(CardType::Enchantment)
    );
}

// ----- Nightmarish End -----

#[test]
fn nightmarish_end_counts_the_cards_left_in_your_hand() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[NIGHTMARISH_END, BEAR_CUB, BEAR_CUB, BEAR_CUB]),
        P0,
        "{2}{B}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &NIGHTMARISH_END, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "-3/-3");
}

#[test]
fn nightmarish_end_with_fewer_cards_leaves_a_survivor() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[NIGHTMARISH_END, BEAR_CUB, BEAR_CUB]),
        P0,
        "{2}{B}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &NIGHTMARISH_END, vec![obj(giant)]));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
}

// ----- Nyx Infusion -----

#[test]
fn nyx_infusion_pumps_an_enchantment_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GRIM_GUARDIAN])
            .hand(P0, &[NYX_INFUSION]),
        P0,
        "{2}{B}",
    )
    .build();
    let g = bf(&s, P0, &GRIM_GUARDIAN);
    let s = settle(&cast_pool(&s, &NYX_INFUSION, vec![obj(g)]));
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(6)));
}

#[test]
fn nyx_infusion_shrinks_a_creature_that_isnt_an_enchantment() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[ROTTED_HULK])
            .hand(P0, &[NYX_INFUSION]),
        P0,
        "{2}{B}",
    )
    .build();
    let hulk = bf(&s, P0, &ROTTED_HULK);
    let s = settle(&cast_pool(&s, &NYX_INFUSION, vec![obj(hulk)]));
    assert_eq!((s.power(hulk), s.toughness(hulk)), (Some(0), Some(3)));
}

#[test]
fn nyx_infusion_kills_a_2_2_that_isnt_an_enchantment() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[NYX_INFUSION]),
        P0,
        "{2}{B}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &NYX_INFUSION, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

// ----- Pharika's Chosen -----

#[test]
fn pharikas_chosen_is_a_deathtouch_1_1() {
    let (s, id) = cast_creature(&PHARIKAS_CHOSEN, "{B}");
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
}

// ----- Returned Reveler -----

#[test]
fn returned_reveler_makes_each_player_mill_three_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[RETURNED_REVELER])
        .active_player(P1)
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let reveler = bf(&s, P0, &RETURNED_REVELER);
    let s = settle(&act(
        &s,
        GameAction::cast(P1, s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap())
            .targets(vec![obj(reveler)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 1 + 3);
    assert_eq!(s.player(P1).graveyard.len(), 1 + 3);
}

// ----- Ritual of the Returned -----

#[test]
fn ritual_of_the_returned_makes_a_zombie_with_the_cards_power_and_toughness() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[HILL_GIANT])
            .hand(P0, &[RITUAL_OF_THE_RETURNED]),
        P0,
        "{3}{B}",
    )
    .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = settle(&cast_pool(&s, &RITUAL_OF_THE_RETURNED, vec![obj(giant)]));
    let zombie = s
        .permanents()
        .find(|o| o.card.name == "Zombie Token")
        .expect("a Zombie token")
        .id;
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(3), Some(3)));
    assert!(s.object(zombie).unwrap().card.is_token);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn ritual_of_the_returned_takes_an_opponents_graveyard_card_only_when_yours() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P1, &[HILL_GIANT])
            .hand(P0, &[RITUAL_OF_THE_RETURNED]),
        P0,
        "{3}{B}",
    )
    .build();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RITUAL_OF_THE_RETURNED,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Rotted Hulk -----

#[test]
fn rotted_hulk_is_a_2_5() {
    let (s, id) = cast_creature(&ROTTED_HULK, "{3}{B}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(5)));
}

// ----- Silence the Believers -----

#[test]
fn silence_the_believers_exiles_creatures_and_their_auras() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT, LLANOWAR_ELVES])
            .attached(P1, &PACIFISM, P1, &BEAR_CUB)
            .attached(P0, &ASPECT_OF_GORGON, P1, &HILL_GIANT)
            .hand(P0, &[SILENCE_THE_BELIEVERS]),
        P0,
        "{2}{B}{B}{2}{B}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(
        &s,
        &SILENCE_THE_BELIEVERS,
        vec![obj(bear), obj(giant)],
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
    // Both Auras were exiled, none went to a graveyard.
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_none());
    assert!(s.find_in_graveyard(P0, &ASPECT_OF_GORGON).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn silence_the_believers_costs_2b_more_per_extra_target() {
    let build = |cost: &str| {
        pool_for(
            Scenario::new()
                .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
                .hand(P0, &[SILENCE_THE_BELIEVERS]),
            P0,
            cost,
        )
        .build()
    };
    let t = |s: &GameState| vec![obj(bf(s, P1, &BEAR_CUB)), obj(bf(s, P1, &HILL_GIANT))];
    let short = build("{2}{B}{B}");
    assert!(
        try_cast(
            &short,
            P0,
            &SILENCE_THE_BELIEVERS,
            t(&short),
            Payment::from_pool()
        )
        .is_err()
    );
    let ok = build("{2}{B}{B}{2}{B}");
    assert!(
        try_cast(
            &ok,
            P0,
            &SILENCE_THE_BELIEVERS,
            t(&ok),
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Spiteful Blow -----

#[test]
fn spiteful_blow_destroys_a_creature_and_a_land() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .hand(P0, &[SPITEFUL_BLOW]),
        P0,
        "{4}{B}{B}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let forest = bf(&s, P1, &FOREST);
    let s = settle(&cast_pool(
        &s,
        &SPITEFUL_BLOW,
        vec![obj(giant), obj(forest)],
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
}

#[test]
fn spiteful_blow_needs_a_creature_and_a_land() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, BEAR_CUB, FOREST])
            .hand(P0, &[SPITEFUL_BLOW]),
        P0,
        "{4}{B}{B}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &SPITEFUL_BLOW,
            vec![obj(giant), obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Squelching Leeches -----

#[test]
fn squelching_leeches_counts_the_swamps_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUELCHING_LEECHES, SWAMP, SWAMP, MOUNTAIN, SWAMP])
        .battlefield(P1, &[SWAMP, SWAMP])
        .build();
    let l = bf(&s, P0, &SQUELCHING_LEECHES);
    assert_eq!((s.power(l), s.toughness(l)), (Some(3), Some(3)));
}

#[test]
fn squelching_leeches_dies_with_no_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUELCHING_LEECHES, MOUNTAIN])
        .build();
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &SQUELCHING_LEECHES).is_none());
}

// ----- Thoughtrender Lamia -----

#[test]
fn thoughtrender_lamia_makes_each_opponent_discard() {
    let s = enter_font(
        Scenario::new()
            .battlefield(P0, &[THOUGHTRENDER_LAMIA])
            .hand(P0, &[FONT_OF_RETURN])
            .hand(P1, &[BEAR_CUB, HILL_GIANT]),
    );
    let s = settle(&s);
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![bear]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn thoughtrender_lamia_does_nothing_to_an_empty_hand() {
    let s = enter_font(
        Scenario::new()
            .battlefield(P0, &[THOUGHTRENDER_LAMIA])
            .hand(P0, &[FONT_OF_RETURN]),
    );
    let s = settle(&s);
    assert!(s.pending.is_none());
}

// Ruling: Dictate of Erebos triggers once for each creature that dies.
#[test]
fn dictate_of_erebos_triggers_for_each_creature_that_dies() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[DICTATE_OF_EREBOS, BEAR_CUB, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, HILL_GIANT, HILL_GIANT])
            .hand(P0, &[ROLLICK_OF_ABANDON]),
        P0,
        "{3}{R}{R}",
    )
    .build();
    // +2/-2 kills both 2/2 Bears and leaves the Giants as 5/1s.
    let mut s = settle(&cast_pool(&s, &ROLLICK_OF_ABANDON, vec![]));
    while let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() {
        assert_eq!(player, P1);
        let pick = s.find_all_on_battlefield(P1, &HILL_GIANT)[0];
        s = settle(&choose(&s, P1, vec![pick]));
    }
    assert_eq!(count_named(&s, P0, "Bear Cub"), 0);
    assert_eq!(count_named(&s, P1, "Hill Giant"), 1, "two sacrifices");
}

/// Worst Fears controls the player's next turn, and is exiled.
#[test]
fn worst_fears_controls_a_turn_and_is_exiled() {
    let s = Scenario::new()
        .hand(P0, &[WORST_FEARS])
        .mana(P0, ManaType::Black, 8)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WORST_FEARS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.decides_for(P1), P1);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == mtg_engine::turn::Step::Upkeep
    });
    assert_eq!(s.decides_for(P1), P0);
}

/// Bloodcrazed Hoplite: "Whenever a +1/+1 counter is put on this creature,
/// remove a +1/+1 counter from target creature an opponent controls.": once
/// for each counter (603.2c), so three times with heroic's and the two of
/// Dragonscale Boon.
#[test]
fn bloodcrazed_hoplite_triggers_for_each_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BLOODCRAZED_HOPLITE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 5)
        .hand(P0, &[DRAGONSCALE_BOON])
        .build();
    let hoplite = Target::Object(bf(&s, P0, &BLOODCRAZED_HOPLITE));
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let boon = Payment::from_pool();
    let mut s = cast(&s, P0, &DRAGONSCALE_BOON, vec![hoplite], boon);
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(_) => choose_targets(&s, P0, vec![Target::Object(bear)]),
            None => resolve_top(&s),
        };
    }
    assert_eq!(pt(&s, bf(&s, P0, &BLOODCRAZED_HOPLITE)), (5, 4));
    assert_eq!(pt(&s, bear), (4, 4));
}
