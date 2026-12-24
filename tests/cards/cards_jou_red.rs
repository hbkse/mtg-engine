//! Behaviour tests for the red Journey into Nyx (JOU) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Mogis's Warhound -----

#[test]
fn mogiss_warhound_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&MOGISS_WARHOUND, "{2}{R}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 2));
}

#[test]
fn mogiss_warhound_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&MOGISS_WARHOUND, "{1}{R}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(2));
}

// Mogis's Warhound: it and the enchanted creature attack each combat if able.
#[test]
fn mogiss_warhound_bestowed_creature_must_attack() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[MOGISS_WARHOUND]),
        P0,
        "{2}{R}",
    )
    .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &MOGISS_WARHOUND, bear);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[bear], P1).is_ok());
}

#[test]
fn mogiss_warhound_as_a_creature_must_attack() {
    let s = Scenario::new().battlefield(P0, &[MOGISS_WARHOUND]).build();
    let dog = s.find_on_battlefield(P0, &MOGISS_WARHOUND).unwrap();
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[dog], P1).is_ok());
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

fn p1p1(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// P0 casts Font of Ire ({1}{R}), an enchantment, from `scenario` (which
/// needs it in P0's hand), so constellation triggers.
fn enter_font(scenario: Scenario) -> GameState {
    let s = pool_for(scenario, P0, "{1}{R}").build();
    resolve_top(&cast_pool(&s, &FONT_OF_IRE, vec![]))
}

/// P0 attacks P1 with `attacker` from its declare-attackers step, and the
/// game runs until a decision or a trigger is waiting.
fn attack_until_trigger(s: &GameState, attacker: ObjectId) -> GameState {
    let s = to_declare_attackers(s);
    let s = attack(&s, P0, &[attacker], P1);
    advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty())
}

// ----- Akroan Line Breaker -----

#[test]
fn akroan_line_breaker_heroic_gets_plus_two_and_intimidate() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_LINE_BREAKER])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &AKROAN_LINE_BREAKER);
    let s = settle(&cast_pool(&s, &COORDINATED_ASSAULT, vec![obj(c)]));
    assert!(s.has_keyword(c, Keyword::Intimidate));
    assert_eq!(
        s.power(c),
        Some(2 + 2 + 1),
        "+2 from heroic, +1 from the spell"
    );
}

#[test]
fn akroan_line_breaker_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_LINE_BREAKER, BEAR_CUB])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &AKROAN_LINE_BREAKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &COORDINATED_ASSAULT, vec![obj(bear)]));
    assert!(!s.has_keyword(c, Keyword::Intimidate));
    assert_eq!(s.power(c), Some(2));
}

// ----- Bearer of the Heavens -----

#[test]
fn bearer_of_the_heavens_destroys_all_permanents_at_the_next_end_step() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEARER_OF_THE_HEAVENS, MOUNTAIN, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .hand(P0, &[DOOM_BLADE]),
        P0,
        "{1}{B}",
    )
    .build();
    let bearer = bf(&s, P0, &BEARER_OF_THE_HEAVENS);
    let s = settle(&cast_pool(&s, &DOOM_BLADE, vec![obj(bearer)]));
    assert!(s.find_in_graveyard(P0, &BEARER_OF_THE_HEAVENS).is_some());
    // Nothing is destroyed yet.
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

#[test]
fn bearer_of_the_heavens_does_nothing_while_it_lives() {
    let s = Scenario::new()
        .battlefield(P0, &[BEARER_OF_THE_HEAVENS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &BEARER_OF_THE_HEAVENS).is_some());
}

// ----- Blinding Flare -----

#[test]
fn blinding_flare_stops_the_targets_blocking() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, HILL_GIANT, BEAR_CUB])
            .hand(P0, &[BLINDING_FLARE]),
        P0,
        "{R}{R}",
    )
    .build();
    let giants = s.find_all_on_battlefield(P1, &HILL_GIANT);
    let their_bear = bf(&s, P1, &BEAR_CUB);
    let mine = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &BLINDING_FLARE,
        vec![obj(giants[0]), obj(giants[1])],
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giants[0], mine)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giants[1], mine)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(their_bear, mine)]).is_ok());
}

#[test]
fn blinding_flare_costs_r_more_per_extra_target() {
    let build = |cost: &str| {
        pool_for(
            Scenario::new()
                .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
                .hand(P0, &[BLINDING_FLARE]),
            P0,
            cost,
        )
        .build()
    };
    let two = |s: &GameState| -> Vec<Target> {
        s.find_all_on_battlefield(P1, &BEAR_CUB)
            .iter()
            .map(|b| obj(*b))
            .collect()
    };
    let one_mana = build("{R}");
    assert!(
        try_cast(
            &one_mana,
            P0,
            &BLINDING_FLARE,
            two(&one_mana),
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &one_mana,
            P0,
            &BLINDING_FLARE,
            two(&one_mana)[..1].to_vec(),
            Payment::from_pool()
        )
        .is_ok()
    );
    assert!(try_cast(&one_mana, P0, &BLINDING_FLARE, vec![], Payment::from_pool()).is_ok());
    let two_mana = build("{R}{R}");
    assert!(
        try_cast(
            &two_mana,
            P0,
            &BLINDING_FLARE,
            two(&two_mana),
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Cyclops of Eternal Fury -----

#[test]
fn cyclops_of_eternal_fury_gives_creatures_you_control_haste_itself_included() {
    let s = Scenario::new()
        .battlefield(P0, &[CYCLOPS_OF_ETERNAL_FURY, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &CYCLOPS_OF_ETERNAL_FURY), Keyword::Haste));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &BEAR_CUB), Keyword::Haste));
}

// ----- Dictate of the Twin Gods -----

#[test]
fn dictate_of_the_twin_gods_doubles_damage_to_players_and_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DICTATE_OF_THE_TWIN_GODS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 14);
    // Shock's 2 damage becomes 4: it kills the 3/3.
    let s = settle(&cast_pool(&s, &SHOCK, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn dictate_of_the_twin_gods_doubles_damage_to_its_controller_too() {
    let s = Scenario::new()
        .battlefield(P1, &[DICTATE_OF_THE_TWIN_GODS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
    assert_eq!(life(&s, P0), 14);
}

// ----- Eidolon of the Great Revel -----

#[test]
fn eidolon_of_the_great_revel_punishes_cheap_spells_of_either_player() {
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_THE_GREAT_REVEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(bear)]));
    assert_eq!(life(&s, P0), 18, "the caster takes 2");
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn eidolon_of_the_great_revel_hits_the_opponent_casting_a_cheap_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_THE_GREAT_REVEL, BEAR_CUB])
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
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn eidolon_of_the_great_revel_ignores_expensive_spells_and_its_own_casting() {
    let s = pool_for(
        Scenario::new().hand(P0, &[EIDOLON_OF_THE_GREAT_REVEL, HILL_GIANT]),
        P0,
        "{R}{R}{3}{R}",
    )
    .build();
    // Casting the Eidolon itself: it isn't on the battlefield yet.
    let s = settle(&cast_pool(&s, &EIDOLON_OF_THE_GREAT_REVEL, vec![]));
    assert_eq!(life(&s, P0), 20);
    // Hill Giant has mana value 4.
    let s = settle(&cast_pool(&s, &HILL_GIANT, vec![]));
    assert_eq!(life(&s, P0), 20);
}

// ----- Flamespeaker's Will -----

#[test]
fn flamespeakers_will_gives_plus_one_plus_one_and_only_to_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FLAMESPEAKERS_WILL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &FLAMESPEAKERS_WILL,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let mine = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &FLAMESPEAKERS_WILL, vec![obj(mine)]));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
}

fn flamespeakers_will_connects() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FLAMESPEAKERS_WILL, P0, &BEAR_CUB)
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let art = bf(&s, P1, &ORNITHOPTER);
    choose_targets(&s, P0, vec![obj(art)])
}

#[test]
fn flamespeakers_will_sacrifices_to_destroy_an_artifact() {
    let s = flamespeakers_will_connects();
    let s = resolve_top(&s);
    let aura = s.find_on_battlefield(P0, &FLAMESPEAKERS_WILL).unwrap();
    let s = choose(&s, P0, vec![aura]);
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &FLAMESPEAKERS_WILL).is_none());
}

#[test]
fn flamespeakers_will_may_decline_to_sacrifice() {
    let s = flamespeakers_will_connects();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P0, &FLAMESPEAKERS_WILL).is_some());
}

// ----- Flurry of Horns -----

#[test]
fn flurry_of_horns_makes_two_hasty_minotaurs() {
    let s = pool_for(Scenario::new().hand(P0, &[FLURRY_OF_HORNS]), P0, "{4}{R}").build();
    let s = settle(&cast_pool(&s, &FLURRY_OF_HORNS, vec![]));
    assert_eq!(count_named(&s, P0, "Minotaur Token"), 2);
    for m in s.permanents().filter(|o| o.card.name == "Minotaur Token") {
        assert!(s.has_keyword(m.id, Keyword::Haste));
        assert_eq!((s.power(m.id), s.toughness(m.id)), (Some(2), Some(3)));
        assert!(m.card.is_token);
    }
}

// ----- Font of Ire -----

#[test]
fn font_of_ire_deals_five_to_a_player() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[FONT_OF_IRE]),
        P0,
        "{3}{R}",
    )
    .build();
    let font = bf(&s, P0, &FONT_OF_IRE);
    let i = ability_index(&s, font, "Sacrifice this enchantment");
    let s = settle(
        &activate(
            &s,
            P0,
            font,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(life(&s, P1), 15);
    assert!(s.find_on_battlefield(P0, &FONT_OF_IRE).is_none());
}

#[test]
fn font_of_ire_cant_target_a_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FONT_OF_IRE])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
        "{3}{R}",
    )
    .build();
    let font = bf(&s, P0, &FONT_OF_IRE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, font, "Sacrifice this enchantment");
    assert!(activate(&s, P0, font, i, vec![obj(bear)], Payment::from_pool()).is_err());
}

// ----- Forgeborn Oreads -----

#[test]
fn forgeborn_oreads_pings_any_target_when_another_enchantment_enters() {
    let s = enter_font(
        Scenario::new()
            .battlefield(P0, &[FORGEBORN_OREADS])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .hand(P0, &[FONT_OF_IRE]),
    );
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = settle(&targets(&s, vec![obj(elves)]));
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
}

#[test]
fn forgeborn_oreads_pings_a_player_as_it_enters() {
    let s = pool_for(
        Scenario::new().hand(P0, &[FORGEBORN_OREADS]),
        P0,
        "{2}{R}{R}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &FORGEBORN_OREADS, vec![]));
    let s = settle(&targets(&s, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 19);
}

// ----- Gluttonous Cyclops -----

#[test]
fn gluttonous_cyclops_monstrosity_adds_three_counters_once() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[GLUTTONOUS_CYCLOPS]),
        P0,
        "{5}{R}{R}{5}{R}{R}",
    )
    .build();
    let c = bf(&s, P0, &GLUTTONOUS_CYCLOPS);
    let i = ability_index(&s, c, "Monstrosity");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(is_monstrous(&s, c));
    assert_eq!(p1p1(&s, c), 3);
    assert_eq!((s.power(c), s.toughness(c)), (Some(8), Some(7)));
    // Ruling: already monstrous, so nothing happens the second time.
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(p1p1(&s, c), 3);
}

// ----- Harness by Force -----

#[test]
fn harness_by_force_steals_untaps_and_hastes_each_target_until_end_of_turn() {
    let s = pool_for(
        Scenario::new()
            .battlefield_tapped(P1, &[BEAR_CUB, HILL_GIANT])
            .hand(P0, &[HARNESS_BY_FORCE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{1}{R}{R}{2}{R}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(
        &s,
        &HARNESS_BY_FORCE,
        vec![obj(bear), obj(giant)],
    ));
    for c in [bear, giant] {
        let o = s.object(c).unwrap();
        assert_eq!(o.controller, P0);
        assert!(!o.tapped);
        assert!(s.has_keyword(c, Keyword::Haste));
    }
    // It returns at the end of the turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.object(bear).unwrap().controller, P1);
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

#[test]
fn harness_by_force_costs_2r_more_per_extra_target() {
    let build = |cost: &str| {
        pool_for(
            Scenario::new()
                .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
                .hand(P0, &[HARNESS_BY_FORCE]),
            P0,
            cost,
        )
        .build()
    };
    let t = |s: &GameState| vec![obj(bf(s, P1, &BEAR_CUB)), obj(bf(s, P1, &HILL_GIANT))];
    let short = build("{1}{R}{R}");
    assert!(
        try_cast(
            &short,
            P0,
            &HARNESS_BY_FORCE,
            t(&short),
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &short,
            P0,
            &HARNESS_BY_FORCE,
            t(&short)[..1].to_vec(),
            Payment::from_pool()
        )
        .is_ok()
    );
    let ok = build("{1}{R}{R}{2}{R}");
    assert!(try_cast(&ok, P0, &HARNESS_BY_FORCE, t(&ok), Payment::from_pool()).is_ok());
}

// ----- Knowledge and Power -----

fn scry_with_knowledge_and_power() -> GameState {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[KNOWLEDGE_AND_POWER])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[OPT])
            .unknown_library(P0, 5),
        P0,
        "{U}{2}",
    )
    .build();
    let s = cast_pool(&s, &OPT, vec![]);
    let s = resolve_top(&s);
    // Opt's scry 1.
    keep_all(&s)
}

#[test]
fn knowledge_and_power_pays_two_to_deal_two_damage() {
    let s = scry_with_knowledge_and_power();
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn knowledge_and_power_may_decline_to_pay() {
    let s = scry_with_knowledge_and_power();
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 20);
}

// ----- Lightning Diadem -----

#[test]
fn lightning_diadem_deals_two_damage_and_gives_plus_two_plus_two() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_DIADEM]),
        P0,
        "{5}{R}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_DIADEM, vec![obj(bear)]));
    let s = settle(&targets(&s, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 18);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

#[test]
fn lightning_diadem_trigger_can_hit_a_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .hand(P0, &[LIGHTNING_DIADEM]),
        P0,
        "{5}{R}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_DIADEM, vec![obj(bear)]));
    let s = settle(&targets(&s, vec![obj(elves)]));
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
}

// ----- Pensive Minotaur -----

#[test]
fn pensive_minotaur_is_a_2_3() {
    let (s, id) = cast_creature(&PENSIVE_MINOTAUR, "{2}{R}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
}

// ----- Prophetic Flamespeaker -----

#[test]
fn prophetic_flamespeaker_exiles_a_card_for_each_hit_and_lets_you_play_it() {
    let s = Scenario::new()
        .battlefield(P0, &[PROPHETIC_FLAMESPEAKER])
        .library(P0, &[MOUNTAIN, MOUNTAIN, BEAR_CUB])
        .build();
    let f = bf(&s, P0, &PROPHETIC_FLAMESPEAKER);
    let s = attack_until_trigger(&s, f);
    // First-strike damage: one trigger, then the regular damage another.
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18, "double strike deals 1 twice");
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    // The exiled land may be played this turn (after combat).
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let land = exiled_owned_by(&s, P0)[0];
    let s = act(&s, GameAction::play_land(P0, land).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

// ----- Riddle of Lightning -----

#[test]
fn riddle_of_lightning_deals_damage_equal_to_the_top_cards_mana_value() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[RIDDLE_OF_LIGHTNING])
            .library(P0, &[HILL_GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN]),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let s = cast_pool(&s, &RIDDLE_OF_LIGHTNING, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // Scry 3: keep all on top; Hill Giant (mana value 4) is the top card.
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 16);
}

#[test]
fn riddle_of_lightning_uses_the_card_left_on_top_after_scrying() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[RIDDLE_OF_LIGHTNING])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[HILL_GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN]),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_pool(&s, &RIDDLE_OF_LIGHTNING, vec![obj(giant)]);
    let s = resolve_top(&s);
    // Put the Hill Giant on the bottom: a Mountain (mana value 0) is on top.
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "0 damage: {:?}",
        s.pending
    );
}

// ----- Rollick of Abandon -----

#[test]
fn rollick_of_abandon_gives_every_creature_plus_two_minus_two() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
            .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
            .hand(P0, &[ROLLICK_OF_ABANDON]),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast_pool(&s, &ROLLICK_OF_ABANDON, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(1)));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(6), Some(2)));
}

// ----- Rouse the Mob -----

#[test]
fn rouse_the_mob_gives_plus_two_and_trample_to_each_target() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
            .hand(P0, &[ROUSE_THE_MOB]),
        P0,
        "{R}{2}{R}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &ROUSE_THE_MOB, vec![obj(bear), obj(giant)]));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.power(giant), Some(5));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(giant, Keyword::Trample));
}

#[test]
fn rouse_the_mob_costs_2r_more_per_extra_target() {
    let build = |cost: &str| {
        pool_for(
            Scenario::new()
                .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
                .hand(P0, &[ROUSE_THE_MOB]),
            P0,
            cost,
        )
        .build()
    };
    let t = |s: &GameState| vec![obj(bf(s, P0, &BEAR_CUB)), obj(bf(s, P0, &HILL_GIANT))];
    let one = build("{R}");
    assert!(try_cast(&one, P0, &ROUSE_THE_MOB, t(&one), Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &one,
            P0,
            &ROUSE_THE_MOB,
            t(&one)[..1].to_vec(),
            Payment::from_pool()
        )
        .is_ok()
    );
    assert!(try_cast(&one, P0, &ROUSE_THE_MOB, vec![], Payment::from_pool()).is_ok());
}

// ----- Satyr Hoplite -----

#[test]
fn satyr_hoplite_heroic_adds_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SATYR_HOPLITE])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &SATYR_HOPLITE);
    let s = settle(&cast_pool(&s, &COORDINATED_ASSAULT, vec![obj(c)]));
    assert_eq!(p1p1(&s, c), 1);
}

#[test]
fn satyr_hoplite_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[SATYR_HOPLITE, BEAR_CUB])
        .hand(P0, &[COORDINATED_ASSAULT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &SATYR_HOPLITE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &COORDINATED_ASSAULT, vec![obj(bear)]));
    assert_eq!(p1p1(&s, c), 0);
}

// ----- Sigiled Skink -----

#[test]
fn sigiled_skink_scries_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGILED_SKINK])
        .unknown_library(P0, 5)
        .build();
    let c = bf(&s, P0, &SIGILED_SKINK);
    let s = attack_until_trigger(&s, c);
    let s = settle(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
}

// ----- Spawn of Thraxes -----

#[test]
fn spawn_of_thraxes_deals_damage_equal_to_the_mountains_you_control() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P0, &[SPAWN_OF_THRAXES]),
        P0,
        "{5}{R}{R}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &SPAWN_OF_THRAXES, vec![]));
    let s = settle(&targets(&s, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 18);
    assert!(s.has_keyword(bf(&s, P0, &SPAWN_OF_THRAXES), Keyword::Flying));
}

#[test]
fn spawn_of_thraxes_can_kill_a_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SPAWN_OF_THRAXES]),
        P0,
        "{5}{R}{R}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_pool(&s, &SPAWN_OF_THRAXES, vec![]));
    let s = settle(&targets(&s, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

// ----- Spite of Mogis -----

#[test]
fn spite_of_mogis_counts_instants_and_sorceries_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SHOCK, LIGHTNING_BOLT, MAGMA_JET, BEAR_CUB])
        .graveyard(P1, &[SHOCK])
        .hand(P0, &[SPITE_OF_MOGIS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_pool(&s, &SPITE_OF_MOGIS, vec![obj(giant)]);
    let s = resolve_top(&s);
    let s = keep_all(&s);
    // Three instants in your graveyard (not Spite itself, not their Shock).
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn spite_of_mogis_does_not_count_itself() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SHOCK, LIGHTNING_BOLT])
        .hand(P0, &[SPITE_OF_MOGIS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_pool(&s, &SPITE_OF_MOGIS, vec![obj(giant)]);
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "2 damage to a 3/3"
    );
}

// ----- Starfall -----

#[test]
fn starfall_deals_three_to_a_creature_and_nothing_more_to_a_plain_one() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[STARFALL]),
        P0,
        "{4}{R}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &STARFALL, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn starfall_also_hits_the_controller_of_an_enchantment_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[GRIM_GUARDIAN])
            .hand(P0, &[STARFALL]),
        P0,
        "{4}{R}",
    )
    .build();
    let g = bf(&s, P1, &GRIM_GUARDIAN);
    let s = settle(&cast_pool(&s, &STARFALL, vec![obj(g)]));
    assert!(
        s.find_on_battlefield(P1, &GRIM_GUARDIAN).is_some(),
        "1/4 survives 3"
    );
    assert_eq!(life(&s, P1), 17);
}

// ----- Twinflame -----

#[test]
fn twinflame_copies_each_target_with_haste_and_exiles_them_at_end_step() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
            .hand(P0, &[TWINFLAME]),
        P0,
        "{1}{R}{2}{R}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = settle(&cast_pool(&s, &TWINFLAME, vec![obj(bear), obj(giant)]));
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        assert!(s.has_keyword(*t, Keyword::Haste));
    }
    assert_eq!(count_named(&s, P0, "Bear Cub"), 2);
    assert_eq!(count_named(&s, P0, "Hill Giant"), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Bear Cub"), 1);
    assert_eq!(count_named(&s, P0, "Hill Giant"), 1);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn twinflame_only_targets_creatures_you_control() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[TWINFLAME]),
        P0,
        "{1}{R}",
    )
    .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(try_cast(&s, P0, &TWINFLAME, vec![obj(theirs)], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &TWINFLAME, vec![], Payment::from_pool()).is_ok());
}

// ----- Wildfire Cerberus -----

#[test]
fn wildfire_cerberus_monstrosity_hurts_each_opponent_and_their_creatures() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[WILDFIRE_CERBERUS, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT]),
        P0,
        "{5}{R}{R}{5}{R}{R}",
    )
    .build();
    let c = bf(&s, P0, &WILDFIRE_CERBERUS);
    let mine = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, c, "Monstrosity");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(is_monstrous(&s, c));
    assert_eq!(p1p1(&s, c), 1);
    assert_eq!(life(&s, P1), 18);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(life(&s, P0), 20);
    let _ = mine;
    // Ruling: already monstrous, so it doesn't trigger again.
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 18);
    assert_eq!(p1p1(&s, c), 1);
}

// Ruling: if the target is illegal as Riddle of Lightning resolves, you
// don't scry or reveal anything.
#[test]
fn riddle_of_lightning_with_an_illegal_target_does_nothing() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[LLANOWAR_ELVES])
            .hand(P0, &[RIDDLE_OF_LIGHTNING])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 5),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = cast_pool(&s, &RIDDLE_OF_LIGHTNING, vec![obj(elves)]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(elves)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.pending.is_none(), "no scry: {:?}", s.pending);
    assert_eq!(s.player(P0).library.len(), 5);
}

// Ruling: Lightning Diadem with an illegal target doesn't resolve, so its
// ability never triggers.
#[test]
fn lightning_diadem_with_an_illegal_target_is_countered_without_triggering() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[LLANOWAR_ELVES])
            .hand(P0, &[LIGHTNING_DIADEM])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1),
        P0,
        "{5}{R}",
    )
    .build();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = cast_pool(&s, &LIGHTNING_DIADEM, vec![obj(elves)]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(elves)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &LIGHTNING_DIADEM).is_none());
    assert_eq!(life(&s, P1), 20);
}

// Ruling: Knowledge and Power triggers once per scry, however many cards.
#[test]
fn knowledge_and_power_triggers_once_for_a_scry_of_several_cards() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[KNOWLEDGE_AND_POWER])
            .hand(P0, &[RIDDLE_OF_LIGHTNING])
            .unknown_library(P0, 5),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let s = cast_pool(&s, &RIDDLE_OF_LIGHTNING, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = keep_all(&s);
    let s = targets(&s, vec![Target::Player(P1)]);
    // One trigger only: after it the stack holds Riddle's damage no longer
    // and nothing else asks for a target.
    let s = settle(&s);
    assert!(
        !matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
}
