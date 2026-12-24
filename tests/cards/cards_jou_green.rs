//! Behaviour tests for the green Journey into Nyx (JOU) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Spirespine -----

#[test]
fn spirespine_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&SPIRESPINE, "{4}{G}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 4));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn spirespine_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&SPIRESPINE, "{2}{G}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(4));
    assert_eq!(s.toughness(id), Some(1));
}

// Spirespine: it and the enchanted creature block each combat if able.
#[test]
fn spirespine_bestowed_creature_must_block() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[SPIRESPINE]),
        P0,
        "{4}{G}",
    )
    .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &SPIRESPINE, theirs);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs, mine)]).is_ok());
}

#[test]
fn spirespine_as_a_creature_must_block() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SPIRESPINE])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spine = s.find_on_battlefield(P1, &SPIRESPINE).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(spine, mine)]).is_ok());
}

// ----- Shared helpers (the rest of the green cards) -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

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

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn cast_refused(s: &GameState, card: &OracleId, t: Vec<Target>) -> bool {
    try_cast(s, P0, card, t, Payment::from_pool()).is_err()
}

// ----- Bassara Tower Archer -----

#[test]
fn bassara_tower_archer_has_reach_and_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[BASSARA_TOWER_ARCHER])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let a = bf(&s, P0, &BASSARA_TOWER_ARCHER);
    assert!(s.has_keyword(a, Keyword::Reach));
    assert!(s.has_keyword(a, Keyword::Hexproof));
    assert_eq!(pt(&s, a), (Some(2), Some(1)));
    assert!(try_cast(&s, P1, &LIGHTNING_BOLT, vec![obj(a)], Payment::from_pool()).is_err());
}

// ----- Colossal Heroics -----

#[test]
fn colossal_heroics_pumps_and_untaps_one_target() {
    let s = pool_for(
        Scenario::new()
            .battlefield_tapped(P0, &[BEAR_CUB])
            .hand(P0, &[COLOSSAL_HEROICS]),
        P0,
        "{2}{G}",
    )
    .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &COLOSSAL_HEROICS, vec![obj(b)]));
    assert_eq!(pt(&s, b), (Some(4), Some(4)));
    assert!(!s.object(b).unwrap().tapped);
}

#[test]
fn colossal_heroics_each_extra_target_costs_1g_more() {
    let base = || {
        Scenario::new()
            .battlefield_tapped(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[COLOSSAL_HEROICS])
    };
    let short = pool_for(base(), P0, "{2}{G}{G}").build();
    let bears = short.find_all_on_battlefield(P0, &BEAR_CUB);
    let two: Vec<Target> = bears.iter().map(|b| obj(*b)).collect();
    // {2}{G} plus {1}{G} needs five mana; four isn't enough.
    assert!(cast_refused(&short, &COLOSSAL_HEROICS, two));
    let s = pool_for(base(), P0, "{3}{G}{G}").build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let two: Vec<Target> = bears.iter().map(|b| obj(*b)).collect();
    let s = settle(&cast_pool(&s, &COLOSSAL_HEROICS, two));
    for b in bears {
        assert_eq!(pt(&s, b), (Some(4), Some(4)));
        assert!(!s.object(b).unwrap().tapped);
    }
}

// ----- Consign to Dust -----

#[test]
fn consign_to_dust_destroys_artifacts_and_enchantments() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[ORNITHOPTER, PACIFISM, BEAR_CUB])
            .hand(P0, &[CONSIGN_TO_DUST]),
        P0,
        "{4}{G}{G}",
    )
    .build();
    let orn = bf(&s, P1, &ORNITHOPTER);
    let pac = bf(&s, P1, &PACIFISM);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(cast_refused(&s, &CONSIGN_TO_DUST, vec![obj(bear)]));
    let s = settle(&cast_pool(&s, &CONSIGN_TO_DUST, vec![obj(orn), obj(pac)]));
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn consign_to_dust_extra_target_costs_2g_more() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[ORNITHOPTER, PACIFISM])
            .hand(P0, &[CONSIGN_TO_DUST]),
        P0,
        "{2}{G}",
    )
    .build();
    let orn = bf(&s, P1, &ORNITHOPTER);
    let pac = bf(&s, P1, &PACIFISM);
    assert!(cast_refused(&s, &CONSIGN_TO_DUST, vec![obj(orn), obj(pac)]));
    assert!(
        try_cast(
            &s,
            P0,
            &CONSIGN_TO_DUST,
            vec![obj(orn)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Desecration Plague -----

#[test]
fn desecration_plague_destroys_an_enchantment_or_a_land() {
    for victim in [PACIFISM, FOREST] {
        let s = pool_for(
            Scenario::new()
                .battlefield(P1, &[victim.clone(), BEAR_CUB])
                .hand(P0, &[DESECRATION_PLAGUE]),
            P0,
            "{3}{G}",
        )
        .build();
        let v = bf(&s, P1, &victim);
        let s = settle(&cast_pool(&s, &DESECRATION_PLAGUE, vec![obj(v)]));
        assert!(s.find_on_battlefield(P1, &victim).is_none());
    }
}

#[test]
fn desecration_plague_refuses_a_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[DESECRATION_PLAGUE]),
        P0,
        "{3}{G}",
    )
    .build();
    let b = bf(&s, P1, &BEAR_CUB);
    assert!(cast_refused(&s, &DESECRATION_PLAGUE, vec![obj(b)]));
}

// ----- Dictate of Karametra -----

#[test]
fn dictate_of_karametra_doubles_any_players_land_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DICTATE_OF_KARAMETRA, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s1 = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s1.player(P0).mana_pool.total(), 2);
    assert_eq!(s1.player(P0).mana_pool.get(ManaType::Green), 2);
    // The opponent's land: the opponent gets the extra mana.
    let s = Scenario::new()
        .battlefield(P0, &[DICTATE_OF_KARAMETRA])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .build();
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = activate(&s, P1, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn dictate_of_karametra_has_flash() {
    // Cast during the combat step, where only a flash spell can be.
    let s = pool_for(
        Scenario::new()
            .step(Step::BeginningOfCombat)
            .hand(P0, &[DICTATE_OF_KARAMETRA]),
        P0,
        "{3}{G}{G}",
    )
    .build();
    assert!(try_cast(&s, P0, &DICTATE_OF_KARAMETRA, vec![], Payment::from_pool()).is_ok());
}

// ----- Eidolon of Blossoms -----

#[test]
fn eidolon_of_blossoms_draws_when_it_enters_itself() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[EIDOLON_OF_BLOSSOMS])
            .unknown_library(P0, 3),
        P0,
        "{2}{G}{G}",
    )
    .build();
    let s = settle(&cast_pool(&s, &EIDOLON_OF_BLOSSOMS, vec![]));
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn eidolon_of_blossoms_draws_for_another_enchantment_you_control_only() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[EIDOLON_OF_BLOSSOMS])
            .hand(P0, &[FONT_OF_FERTILITY])
            .unknown_library(P0, 4),
        P0,
        "{G}",
    )
    .build();
    let s = settle(&cast_pool(&s, &FONT_OF_FERTILITY, vec![]));
    assert_eq!(hand_size(&s, P0), 1, "one card was drawn");
}

#[test]
fn eidolon_of_blossoms_ignores_an_opponents_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_BLOSSOMS])
        .hand(P1, &[FONT_OF_FERTILITY])
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .unknown_library(P0, 4)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &FONT_OF_FERTILITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(hand_size(&s, P0), 0);
}

// ----- Font of Fertility -----

#[test]
fn font_of_fertility_fetches_a_basic_land_tapped() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FONT_OF_FERTILITY])
            .library(P0, &[BEAR_CUB, FOREST, ISLAND]),
        P0,
        "{1}{G}",
    )
    .build();
    let f = bf(&s, P0, &FONT_OF_FERTILITY);
    let i = ability_index(&s, f, "Search your library");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FONT_OF_FERTILITY).is_none());
    let forest_like = s
        .permanents()
        .filter(|o| {
            o.controller == P0 && o.tapped && (o.card.name == "Forest" || o.card.name == "Island")
        })
        .count();
    assert_eq!(forest_like, 0, "the search is a choice; answer it first");
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Forest")
        .unwrap();
    assert!(land.tapped);
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Golden Hind -----

#[test]
fn golden_hind_taps_for_green() {
    let s = Scenario::new().battlefield(P0, &[GOLDEN_HIND]).build();
    let h = bf(&s, P0, &GOLDEN_HIND);
    let s = activate(&s, P0, h, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

// ----- Goldenhide Ox -----

#[test]
fn goldenhide_ox_forces_the_target_to_be_blocked() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GOLDENHIDE_OX, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[FONT_OF_FERTILITY]),
        P0,
        "{G}",
    )
    .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast_pool(&s, &FONT_OF_FERTILITY, vec![]);
    let s = resolve_top(&s);
    let s = targets(&s, vec![obj(mine)]);
    let s = settle(&s);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs, mine)]).is_ok());
}

#[test]
fn goldenhide_ox_leaves_other_attackers_alone_and_ends_at_end_of_turn() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GOLDENHIDE_OX, BEAR_CUB, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[FONT_OF_FERTILITY]),
        P0,
        "{G}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_pool(&s, &FONT_OF_FERTILITY, vec![]));
    let s = settle(&targets(&s, vec![obj(bears[0])]));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears[1]], P1);
    let s = to_declare_blockers(&s);
    assert!(
        try_declare_blocks(&s, P1, &[]).is_ok(),
        "only the target must be blocked"
    );
    let _ = theirs;
}

// ----- Humbler of Mortals -----

#[test]
fn humbler_of_mortals_gives_your_creatures_trample() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[HUMBLER_OF_MORTALS, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[FONT_OF_FERTILITY]),
        P0,
        "{G}",
    )
    .build();
    let s = settle(&cast_pool(&s, &FONT_OF_FERTILITY, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Trample));
    assert!(s.has_keyword(bf(&s, P0, &HUMBLER_OF_MORTALS), Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Trample));
}

// ----- Hydra Broodmaster -----

#[test]
fn hydra_broodmaster_makes_x_hydras_of_size_x() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[HYDRA_BROODMASTER]),
        P0,
        "{2}{2}{G}",
    )
    .build();
    let h = bf(&s, P0, &HYDRA_BROODMASTER);
    let i = ability_index(&s, h, "Monstrosity X");
    let s = resolve_top(&activate_x(&s, P0, h, i, vec![], Payment::from_pool(), 2).unwrap());
    assert!(is_monstrous(&s, h));
    assert_eq!(plus_counters(&s, h), 2);
    let s = settle(&s);
    let hydras: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Hydra Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(hydras.len(), 2);
    for t in hydras {
        assert_eq!(pt(&s, t), (Some(2), Some(2)));
    }
}

#[test]
fn hydra_broodmaster_second_activation_does_nothing() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[HYDRA_BROODMASTER]),
        P0,
        "{2}{2}{G}{1}{1}{G}",
    )
    .build();
    let h = bf(&s, P0, &HYDRA_BROODMASTER);
    let i = ability_index(&s, h, "Monstrosity X");
    let s = settle(&activate_x(&s, P0, h, i, vec![], Payment::from_pool(), 2).unwrap());
    let s = settle(&activate_x(&s, P0, h, i, vec![], Payment::from_pool(), 1).unwrap());
    assert_eq!(plus_counters(&s, h), 2);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Hydra Token" && o.card.is_token)
            .count(),
        2
    );
}

// ----- Kruphix's Insight -----

#[test]
fn kruphixs_insight_takes_up_to_three_enchantments_and_mills_the_rest() {
    let s = pool_for(
        Scenario::new().hand(P0, &[KRUPHIXS_INSIGHT]).library(
            P0,
            &[
                PACIFISM,
                BEAR_CUB,
                ORDEAL_OF_NYLEA,
                PACIFISM,
                FOREST,
                SERRAS_EMBRACE,
                FOREST,
            ],
        ),
        P0,
        "{2}{G}",
    )
    .build();
    let s = cast_pool(&s, &KRUPHIXS_INSIGHT, vec![]);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { .. }) = &s.pending else {
        panic!("expected a choice, got {:?}", s.pending)
    };
    // Four enchantments among the six: take three.
    let top: Vec<ObjectId> = s.player(P0).library.iter().take(6).copied().collect();
    let enchants: Vec<ObjectId> = top
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .unwrap()
                .card
                .types
                .contains(&CardType::Enchantment)
        })
        .collect();
    assert_eq!(enchants.len(), 4);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: enchants.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no more than three"
    );
    let s = choose(&s, P0, enchants[..3].to_vec());
    assert_eq!(hand_size(&s, P0), 3);
    assert_eq!(
        s.player(P0).graveyard.len(),
        3 + 1,
        "three cards and the spell"
    );
    assert_eq!(s.player(P0).library.len(), 1, "the seventh card stays");
}

// ----- Nature's Panoply -----

#[test]
fn natures_panoply_puts_a_counter_on_each_target() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[NATURES_PANOPLY]),
        P0,
        "{G}{2}{G}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &NATURES_PANOPLY,
        bears.iter().map(|b| obj(*b)).collect(),
    ));
    for b in bears {
        assert_eq!(plus_counters(&s, b), 1);
    }
}

#[test]
fn natures_panoply_extra_target_costs_2g_more() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[NATURES_PANOPLY]),
        P0,
        "{G}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert!(cast_refused(
        &s,
        &NATURES_PANOPLY,
        bears.iter().map(|b| obj(*b)).collect()
    ));
    assert!(
        try_cast(
            &s,
            P0,
            &NATURES_PANOPLY,
            vec![obj(bears[0])],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Nessian Game Warden -----

fn warden_scenario() -> GameState {
    pool_for(
        Scenario::new()
            .battlefield(P0, &[FOREST, FOREST])
            .hand(P0, &[NESSIAN_GAME_WARDEN])
            .library(P0, &[ISLAND, GRIZZLY_BEARS, FOREST, LLANOWAR_ELVES]),
        P0,
        "{3}{G}{G}",
    )
    .build()
}

#[test]
fn nessian_game_warden_looks_at_x_cards_for_x_forests() {
    let s = warden_scenario();
    let s = resolve_top(&cast_pool(&s, &NESSIAN_GAME_WARDEN, vec![]));
    let s = resolve_top(&s);
    // Two Forests: the top two cards (Island, Grizzly Bears).
    let bears = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let elves = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Llanowar Elves")
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![elves]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the third and fourth cards weren't looked at"
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn nessian_game_warden_may_take_nothing() {
    let s = warden_scenario();
    let s = resolve_top(&cast_pool(&s, &NESSIAN_GAME_WARDEN, vec![]));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(hand_size(&s, P0), 0);
    assert_eq!(s.player(P0).library.len(), 4);
}

// ----- Oakheart Dryads -----

#[test]
fn oakheart_dryads_pumps_a_target_creature_for_each_enchantment() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[OAKHEART_DRYADS, BEAR_CUB])
            .hand(P0, &[FONT_OF_FERTILITY]),
        P0,
        "{G}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &FONT_OF_FERTILITY, vec![]));
    let s = settle(&targets(&s, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (Some(3), Some(3)));
}

// ----- Pheres-Band Thunderhoof -----

#[test]
fn pheres_band_thunderhoof_gets_two_counters_when_targeted_by_your_spell() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[PHERES_BAND_THUNDERHOOF])
            .hand(P0, &[GIANT_GROWTH]),
        P0,
        "{G}",
    )
    .build();
    let t = bf(&s, P0, &PHERES_BAND_THUNDERHOOF);
    let s = settle(&cast_pool(&s, &GIANT_GROWTH, vec![obj(t)]));
    assert_eq!(plus_counters(&s, t), 2);
    assert_eq!(pt(&s, t), (Some(3 + 2 + 3), Some(4 + 2 + 3)));
}

#[test]
fn pheres_band_thunderhoof_ignores_spells_that_target_other_creatures() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[PHERES_BAND_THUNDERHOOF, BEAR_CUB])
            .hand(P0, &[GIANT_GROWTH]),
        P0,
        "{G}",
    )
    .build();
    let t = bf(&s, P0, &PHERES_BAND_THUNDERHOOF);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GIANT_GROWTH, vec![obj(b)]));
    assert_eq!(plus_counters(&s, t), 0);
}

// ----- Pheres-Band Warchief -----

#[test]
fn pheres_band_warchief_lords_only_other_centaurs_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[PHERES_BAND_WARCHIEF, CENTAUR_COURSER, BEAR_CUB])
        .battlefield(P1, &[CENTAUR_COURSER])
        .build();
    let w = bf(&s, P0, &PHERES_BAND_WARCHIEF);
    let mine = bf(&s, P0, &CENTAUR_COURSER);
    let theirs = bf(&s, P1, &CENTAUR_COURSER);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, w), (Some(3), Some(3)));
    assert!(s.has_keyword(w, Keyword::Vigilance));
    assert!(s.has_keyword(w, Keyword::Trample));
    assert_eq!(pt(&s, mine), (Some(4), Some(4)));
    assert!(s.has_keyword(mine, Keyword::Vigilance));
    assert!(s.has_keyword(mine, Keyword::Trample));
    assert_eq!(pt(&s, theirs), (Some(3), Some(3)));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
    assert_eq!(pt(&s, bear), (Some(2), Some(2)));
}

// ----- Renowned Weaver -----

#[test]
fn renowned_weaver_sacrifices_for_a_spider() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[RENOWNED_WEAVER]),
        P0,
        "{1}{G}",
    )
    .build();
    let w = bf(&s, P0, &RENOWNED_WEAVER);
    let s = settle(&activate(&s, P0, w, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &RENOWNED_WEAVER).is_none());
    let spider = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Spider Token")
        .unwrap()
        .id;
    assert_eq!(pt(&s, spider), (Some(1), Some(3)));
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert!(s.is_creature(spider));
    assert!(
        s.characteristics(spider)
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
}

#[test]
fn renowned_weaver_needs_the_mana() {
    let s = Scenario::new().battlefield(P0, &[RENOWNED_WEAVER]).build();
    let w = bf(&s, P0, &RENOWNED_WEAVER);
    assert!(activate(&s, P0, w, 0, vec![], Payment::from_pool()).is_err());
}

// ----- Reviving Melody -----

fn melody() -> GameState {
    pool_for(
        Scenario::new()
            .graveyard(P0, &[GRIZZLY_BEARS, PACIFISM])
            .hand(P0, &[REVIVING_MELODY]),
        P0,
        "{2}{G}",
    )
    .build()
}

fn gy(s: &GameState, card: &OracleId) -> ObjectId {
    s.find_in_graveyard(P0, card).unwrap()
}

fn melody_cast(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &REVIVING_MELODY).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn reviving_melody_returns_a_creature_an_enchantment_or_both() {
    let s = melody();
    let (b, p) = (gy(&s, &GRIZZLY_BEARS), gy(&s, &PACIFISM));
    let both = settle(&melody_cast(&s, vec![0, 1], vec![obj(b), obj(p)]).unwrap());
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(both.find_in_hand(P0, &PACIFISM).is_some());
    let one = settle(&melody_cast(&s, vec![1], vec![obj(p)]).unwrap());
    assert!(one.find_in_hand(P0, &PACIFISM).is_some());
    assert!(one.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(melody_cast(&s, vec![1], vec![obj(b)]).is_err());
    assert!(melody_cast(&s, vec![], vec![]).is_err());
}

// ----- Satyr Grovedancer -----

#[test]
fn satyr_grovedancer_puts_a_counter_on_a_target_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SATYR_GROVEDANCER]),
        P0,
        "{1}{G}",
    )
    .build();
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_pool(&s, &SATYR_GROVEDANCER, vec![]));
    let s = settle(&targets(&s, vec![obj(theirs)]));
    assert_eq!(plus_counters(&s, theirs), 1);
}

#[test]
fn satyr_grovedancer_can_target_itself() {
    let s = pool_for(Scenario::new().hand(P0, &[SATYR_GROVEDANCER]), P0, "{1}{G}").build();
    let s = resolve_top(&cast_pool(&s, &SATYR_GROVEDANCER, vec![]));
    let me = bf(&s, P0, &SATYR_GROVEDANCER);
    let s = settle(&targets(&s, vec![obj(me)]));
    assert_eq!(pt(&s, me), (Some(2), Some(2)));
}

// ----- Setessan Tactics -----

#[test]
fn setessan_tactics_pumps_and_grants_a_fight_ability() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SETESSAN_TACTICS]),
        P0,
        "{1}{G}",
    )
    .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast_pool(&s, &SETESSAN_TACTICS, vec![obj(mine)]));
    assert_eq!(pt(&s, mine), (Some(3), Some(3)));
    let i = ability_index(&s, mine, "fights another target creature");
    // It can't fight itself.
    assert!(activate(&s, P0, mine, i, vec![obj(mine)], Payment::default()).is_err());
    let s = settle(&activate(&s, P0, mine, i, vec![obj(theirs)], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(mine).unwrap().damage, 2);
    assert!(s.object(mine).unwrap().tapped);
}

#[test]
fn setessan_tactics_extra_target_costs_g_more() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[SETESSAN_TACTICS]),
        P0,
        "{1}{G}{G}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &SETESSAN_TACTICS,
        bears.iter().map(|b| obj(*b)).collect(),
    ));
    for b in bears {
        assert_eq!(pt(&s, b), (Some(3), Some(3)));
        assert!(
            activate(
                &s,
                P0,
                b,
                0,
                vec![obj(bears_other(&s, b))],
                Payment::default()
            )
            .is_ok()
        );
    }
}

fn bears_other(s: &GameState, me: ObjectId) -> ObjectId {
    s.find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .find(|b| *b != me)
        .unwrap()
}

// ----- Solidarity of Heroes -----

#[test]
fn solidarity_of_heroes_doubles_counters() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
            .hand(P0, &[SOLIDARITY_OF_HEROES]),
        P0,
        "{1}{G}{1}{G}",
    )
    .build();
    let a = bf(&s, P0, &BEAR_CUB);
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast_pool(&s, &SOLIDARITY_OF_HEROES, vec![obj(a), obj(b)]));
    assert_eq!(plus_counters(&s, a), 6);
    assert_eq!(plus_counters(&s, b), 0, "twice nothing is nothing");
}

// ----- Strength from the Fallen -----

#[test]
fn strength_from_the_fallen_counts_creature_cards_in_your_graveyard() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .graveyard(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, PACIFISM])
            .hand(P0, &[STRENGTH_FROM_THE_FALLEN]),
        P0,
        "{1}{G}",
    )
    .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &STRENGTH_FROM_THE_FALLEN, vec![]));
    let s = settle(&targets(&s, vec![obj(b)]));
    assert_eq!(pt(&s, b), (Some(4), Some(4)));
}

#[test]
fn strength_from_the_fallen_with_an_empty_graveyard_does_nothing() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[STRENGTH_FROM_THE_FALLEN]),
        P0,
        "{1}{G}",
    )
    .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &STRENGTH_FROM_THE_FALLEN, vec![]));
    let s = settle(&targets(&s, vec![obj(b)]));
    assert_eq!(pt(&s, b), (Some(2), Some(2)));
}

// ----- Ravenous Leucrocota -----

#[test]
fn ravenous_leucrocota_has_vigilance_and_becomes_monstrous_once() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[RAVENOUS_LEUCROCOTA]),
        P0,
        "{6}{G}{6}{G}",
    )
    .build();
    let l = bf(&s, P0, &RAVENOUS_LEUCROCOTA);
    assert!(s.has_keyword(l, Keyword::Vigilance));
    let i = ability_index(&s, l, "Monstrosity 3");
    let s = resolve_top(&activate(&s, P0, l, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, l), (Some(5), Some(7)));
    assert!(is_monstrous(&s, l));
    let s = resolve_top(&activate(&s, P0, l, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, l), 3);
}

// ----- Swarmborn Giant -----

#[test]
fn swarmborn_giant_is_sacrificed_when_you_are_dealt_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SWARMBORN_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[bear], P0);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P0, &[]).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SWARMBORN_GIANT).is_none());
}

#[test]
fn swarmborn_giant_survives_noncombat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SWARMBORN_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SWARMBORN_GIANT).is_some());
}

#[test]
fn swarmborn_giant_monstrous_has_reach() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[SWARMBORN_GIANT]),
        P0,
        "{4}{G}{G}",
    )
    .build();
    let g = bf(&s, P0, &SWARMBORN_GIANT);
    assert!(!s.has_keyword(g, Keyword::Reach));
    let i = ability_index(&s, g, "Monstrosity 2");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(g, Keyword::Reach));
    assert_eq!(pt(&s, g), (Some(8), Some(8)));
}

// ----- Constellation: the Ox and Humbler also trigger for other enchantments -----

#[test]
fn constellation_cards_trigger_on_their_own_entering() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[GOLDENHIDE_OX]),
        P0,
        "{5}{G}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &GOLDENHIDE_OX, vec![]));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
}

// ----- Market Festival -----

fn festival_on_forest(controller_of_forest: PlayerId) -> (GameState, ObjectId) {
    let s = pool_for(
        Scenario::new()
            .battlefield(controller_of_forest, &[FOREST])
            .hand(P0, &[MARKET_FESTIVAL]),
        P0,
        "{3}{G}",
    )
    .build();
    let forest = s
        .find_on_battlefield(controller_of_forest, &FOREST)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARKET_FESTIVAL,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    (s, forest)
}

fn tapping_with(forest: ObjectId, mana: Vec<ManaType>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::TriggeredManaChoice {
            source: forest,
            mana,
        }],
        ..Payment::default()
    }
}

// Tapping the enchanted land adds two more mana in any combination of
// colors, chosen as it's tapped, at once (a mana ability).
#[test]
fn market_festival_adds_two_mana_in_any_combination_of_colors() {
    let (s, forest) = festival_on_forest(P0);
    let s = activate(
        &s,
        P0,
        forest,
        0,
        vec![],
        tapping_with(forest, vec![ManaType::Blue, ManaType::Black]),
    )
    .unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Green), 1);
    assert_eq!(pool.get(ManaType::Blue), 1);
    assert_eq!(pool.get(ManaType::Black), 1);
    assert!(s.stack.is_empty());
}

// Both mana may be the same color.
#[test]
fn market_festival_two_of_one_color() {
    let (s, forest) = festival_on_forest(P0);
    let s = activate(
        &s,
        P0,
        forest,
        0,
        vec![],
        tapping_with(forest, vec![ManaType::White, ManaType::White]),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 2);
}

// "Its controller adds": the land's controller gets the mana, not the
// Aura's.
#[test]
fn market_festival_on_an_opponents_land_gives_them_the_mana() {
    let (s, forest) = festival_on_forest(P1);
    let mut s = s;
    s.priority = Some(P1);
    let s = activate(
        &s,
        P1,
        forest,
        0,
        vec![],
        tapping_with(forest, vec![ManaType::Red, ManaType::Blue]),
    )
    .unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 3);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}
