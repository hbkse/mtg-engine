//! Behaviour tests for the black Aetherdrift (DFT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn black(n: u32) -> Scenario {
    Scenario::new().mana(P0, ManaType::Black, n)
}

/// Ancient Vendetta: "Choose a card name. Search target opponent's
/// graveyard, hand, and library for up to four cards with that name and
/// exile them. Then that player shuffles."
#[test]
fn ancient_vendetta_exiles_up_to_four_cards_with_the_chosen_name() {
    let s = Scenario::new()
        .hand(P0, &[ANCIENT_VENDETTA])
        .hand(P1, &[BEAR_CUB, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .library(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &ANCIENT_VENDETTA,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = name(&s, P0, "Bear Cub");
    // Five Bear Cubs in the three zones: up to four are exiled; the player
    // chooses which.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 5);
    let s = choose(&s, P0, candidates[..4].to_vec());
    let exiled = s
        .exile
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.owner == P1))
        .count();
    assert_eq!(exiled, 4);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// Bloodghast: "This creature can't block." and "has haste as long as an
/// opponent has 10 or less life."
#[test]
fn bloodghast_cant_block_and_has_haste_against_a_low_life_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODGHAST])
        .life(P1, 11)
        .build();
    let ghast = s.find_on_battlefield(P0, &BLOODGHAST).unwrap();
    assert!(!s.has_keyword(ghast, Keyword::Haste));
    let s = Scenario::new()
        .battlefield(P0, &[BLOODGHAST])
        .life(P1, 10)
        .build();
    let ghast = s.find_on_battlefield(P0, &BLOODGHAST).unwrap();
    assert!(s.has_keyword(ghast, Keyword::Haste));
    // It can't block.
    let s = Scenario::new()
        .battlefield(P0, &[BLOODGHAST])
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ghast = s.find_on_battlefield(P0, &BLOODGHAST).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: ghast,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Bloodghast: "Landfall — Whenever a land you control enters, you may
/// return this card from your graveyard to the battlefield."
#[test]
fn bloodghast_returns_from_the_graveyard_on_landfall() {
    let s = Scenario::new()
        .graveyard(P0, &[BLOODGHAST])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &BLOODGHAST).is_some());
    // Declined.
    let s = Scenario::new()
        .graveyard(P0, &[BLOODGHAST])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &BLOODGHAST).is_none());
    assert!(s.find_in_graveyard(P0, &BLOODGHAST).is_some());
    // An opponent's land doesn't trigger it.
    let s = Scenario::new()
        .graveyard(P0, &[BLOODGHAST])
        .hand(P1, &[FOREST])
        .active_player(P1)
        .build();
    let s = play_land(&s, P1, &FOREST);
    assert!(s.stack.is_empty());
}

/// Carrion Cruiser: "When this Vehicle enters, mill two cards. Then return
/// a creature or Vehicle card from your graveyard to your hand."
#[test]
fn carrion_cruiser_returns_a_creature_or_vehicle_card_after_milling() {
    let s = black(2)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[CARRION_CRUISER])
        .graveyard(P0, &[CHROMATIC_SPHERE, FOREST])
        .library(P0, &[BEAR_CUB, GREAT_GILDED_BOAT, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CARRION_CRUISER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Both milled cards are creature/Vehicle cards; the artifact and the
    // land in the graveyard are not candidates.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2);
    let boat = s.find_in_graveyard(P0, &GREAT_GILDED_BOAT).unwrap();
    let s = choose(&s, P0, vec![boat]);
    assert!(s.find_in_hand(P0, &GREAT_GILDED_BOAT).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some());
}

/// Chitin Gravestalker: "This spell costs {1} less to cast for each
/// artifact and/or creature card in your graveyard." Cycling {2}.
#[test]
fn chitin_gravestalker_costs_less_for_artifact_and_creature_cards() {
    let build = |graveyard: &[OracleId], mana: u32| {
        Scenario::new()
            .hand(P0, &[CHITIN_GRAVESTALKER])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    // Three artifact/creature cards (and a land, which doesn't count):
    // {2}{B} suffices.
    let s = build(&[BEAR_CUB, CHROMATIC_SPHERE, GREAT_GILDED_BOAT, FOREST], 2);
    let cast_ok = try_cast(&s, P0, &CHITIN_GRAVESTALKER, vec![], Payment::from_pool());
    assert!(cast_ok.is_ok());
    // The land doesn't reduce: with two such cards {3}{B} is needed.
    let s = build(&[BEAR_CUB, CHROMATIC_SPHERE, FOREST], 2);
    assert!(try_cast(&s, P0, &CHITIN_GRAVESTALKER, vec![], Payment::from_pool()).is_err());
    let s = build(&[BEAR_CUB, CHROMATIC_SPHERE, FOREST], 3);
    assert!(try_cast(&s, P0, &CHITIN_GRAVESTALKER, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn chitin_gravestalker_cycles() {
    let s = Scenario::new()
        .hand(P0, &[CHITIN_GRAVESTALKER])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &CHITIN_GRAVESTALKER).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &CHITIN_GRAVESTALKER).is_some());
}

/// Cryptcaller Chariot: "Whenever you discard one or more cards, create that
/// many tapped 2/2 black Zombie creature tokens."
#[test]
fn cryptcaller_chariot_makes_a_tapped_zombie_per_discarded_card() {
    // Two cards discarded together make two Zombies.
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTCALLER_CHARIOT])
        .hand(P0, &[MIND_ROT, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    // Exactly two cards in hand: both are discarded without a choice.
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    let zombies = s.find_all_on_battlefield(P0, &cards::token_ids::ZOMBIE_2_2_BLACK);
    assert_eq!(zombies.len(), 2);
    assert!(zombies.iter().all(|z| s.object(*z).unwrap().tapped));
    // One card discarded makes one.
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[CRYPTCALLER_CHARIOT])
        .hand(P0, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = discard_for_life(&s, card);
    let s = resolve_top(&s);
    assert_eq!(
        s.find_all_on_battlefield(P0, &cards::token_ids::ZOMBIE_2_2_BLACK)
            .len(),
        1
    );
    // The opponent's discards don't.
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTCALLER_CHARIOT])
        .hand(P0, &[RIPCLAW_WRANGLER])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIPCLAW_WRANGLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(
        s.find_all_on_battlefield(P0, &cards::token_ids::ZOMBIE_2_2_BLACK)
            .is_empty()
    );
}

/// Cursecloth Wrappings: "Zombies you control get +1/+1. {T}: Target
/// creature card in your graveyard gains embalm until end of turn. The
/// embalm cost is equal to its mana cost." The embalmed token is a white
/// Zombie with no mana cost, so it gets +1/+1.
#[test]
fn cursecloth_wrappings_grants_embalm_for_the_mana_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSECLOTH_WRAPPINGS])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wrappings = s.find_on_battlefield(P0, &CURSECLOTH_WRAPPINGS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, wrappings, "gains embalm");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wrappings,
            i,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    let embalm = ability_index(&s, cub, "Embalm");
    let s = resolve_top(&activate(&s, P0, cub, embalm, vec![], Payment::from_pool()).unwrap());
    let token = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token && c.has_subtype("Zombie") && c.has_subtype("Bear"));
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!(c.mana_cost, None);
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(3)));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none(), "exiled");
}

/// Demonic Junker: "Affinity for artifacts" and "When this Vehicle enters,
/// for each player, destroy up to one target creature that player controls.
/// If a creature you controlled was destroyed this way, put two +1/+1
/// counters on this Vehicle."
#[test]
fn demonic_junker_destroys_a_creature_per_player_and_grows_if_yours_died() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DEMONIC_JUNKER])
            .battlefield(
                P0,
                &[
                    BEAR_CUB,
                    CHROMATIC_SPHERE,
                    CHROMATIC_SPHERE,
                    CHROMATIC_SPHERE,
                ],
            )
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    // Affinity: three artifacts make it {3}{B}.
    let s = build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &DEMONIC_JUNKER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(mine), Target::Object(theirs)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let junker = s.find_on_battlefield(P0, &DEMONIC_JUNKER).unwrap();
    let counters = |s: &GameState| {
        s.object(junker)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(counters(&s), 2);
    // Only the opponent's creature: no counters.
    let s = build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &DEMONIC_JUNKER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let junker = s.find_on_battlefield(P0, &DEMONIC_JUNKER).unwrap();
    assert_eq!(
        s.object(junker)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    // Two targets controlled by the same player are refused.
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_JUNKER])
        .battlefield(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &DEMONIC_JUNKER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: bears.iter().map(|b| Target::Object(*b)).collect()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Demonic Junker: "Affinity for artifacts" counts only the artifacts you
/// control (rule 702.41a), not the opponent's.
#[test]
fn demonic_junker_affinity_ignores_the_opponents_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_JUNKER])
        .battlefield(P1, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(
        try_cast(&s, P0, &DEMONIC_JUNKER, vec![], Payment::from_pool()).is_err(),
        "{{3}}{{B}} can't pay {{6}}{{B}}"
    );
}

/// Demonic Junker (rule 701.8a): your creature destroyed but exiled instead
/// (the opponent's Leyline of the Void, 614.6) was still destroyed this
/// way, so the Vehicle gets its counters.
#[test]
fn demonic_junker_counts_a_creature_destroyed_into_exile() {
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_JUNKER])
        .battlefield(
            P0,
            &[
                BEAR_CUB,
                CHROMATIC_SPHERE,
                CHROMATIC_SPHERE,
                CHROMATIC_SPHERE,
            ],
        )
        .battlefield(P1, &[LEYLINE_OF_THE_VOID])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &DEMONIC_JUNKER, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mine)]));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(s.exile.iter().any(|&id| {
        s.object(id)
            .is_some_and(|o| o.card.oracle_id == Some(BEAR_CUB))
    }));
    let junker = s.find_on_battlefield(P0, &DEMONIC_JUNKER).unwrap();
    assert_eq!(
        s.object(junker)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Engine Rat: "Deathtouch" and "{5}{B}: Each opponent loses 2 life."
#[test]
fn engine_rat_drains_two_for_six_mana() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 5)
        .battlefield(P0, &[ENGINE_RAT])
        .build();
    let rat = s.find_on_battlefield(P0, &ENGINE_RAT).unwrap();
    assert!(s.has_keyword(rat, Keyword::Deathtouch));
    let i = ability_index(&s, rat, "Each opponent loses 2 life");
    let s = resolve_top(&activate(&s, P0, rat, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Gonti, Night Minister: "Whenever a creature deals combat damage to one of
/// your opponents, its controller looks at the top card of that opponent's
/// library and exiles it face down. They may play that card for as long as
/// it remains exiled. Mana of any type can be spent to cast a spell this
/// way." and "Whenever a player casts a spell they don't own, that player
/// creates a Treasure token."
#[test]
fn gonti_night_minister_steals_the_top_card_and_pays_out_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[GONTI_NIGHT_MINISTER, BEAR_CUB, SWAMP, SWAMP])
        .library(P1, &[BEAR_CUB, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = hit_unblocked(&s, bear);
    let s = resolve_top(&s);
    let card = exiled(&s, &BEAR_CUB);
    assert_eq!(s.player(P1).library.len(), 1);
    // Cast it with mana of any type; casting a spell you don't own pays a
    // Treasure.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&swamps)).unwrap();
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::TREASURE)
            .is_some()
    );
    let s = resolve_top(&s);
    assert!(s.find_all_on_battlefield(P0, &BEAR_CUB).len() == 2);
}

#[test]
fn gonti_night_minister_gives_no_treasure_for_your_own_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GONTI_NIGHT_MINISTER])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger");
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::TREASURE)
            .is_none()
    );
}

/// Gonti: an opponent's creature dealing combat damage to you does nothing.
#[test]
fn gonti_night_minister_ignores_damage_to_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GONTI_NIGHT_MINISTER])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some() || s.turn.step == Step::End
    });
    assert!(s.player(P0).life < 20);
    assert!(s.exile.is_empty());
}

/// Grim Bauble: "When this artifact enters, target creature an opponent
/// controls gets -2/-2 until end of turn." and "{2}{B}, {T}, Sacrifice this
/// artifact: Surveil 2."
#[test]
fn grim_bauble_shrinks_an_opponents_creature() {
    let s = black(1)
        .hand(P0, &[GRIM_BAUBLE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIM_BAUBLE, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn grim_bauble_sacrifices_to_surveil() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[GRIM_BAUBLE])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB])
        .build();
    let bauble = s.find_on_battlefield(P0, &GRIM_BAUBLE).unwrap();
    let i = ability_index(&s, bauble, "Surveil 2");
    let s = resolve_top(&activate(&s, P0, bauble, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIM_BAUBLE).is_some());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Grim Javelineer: "Whenever you attack, target attacking creature gets
/// +1/+0 until end of turn. When that creature dies this turn, surveil 1."
#[test]
fn grim_javelineer_pumps_an_attacker_and_surveils_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_JAVELINEER])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let jav = s.find_on_battlefield(P0, &GRIM_JAVELINEER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[jav], P1);
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Object(jav)]),
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!(s.power(jav), Some(4));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, jav);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ) || s.turn.step == Step::End
    });
    // The Javelineer (3/2 with +1/+0) took 2 damage from the Bear Cub and
    // died; its surveil asks.
    assert!(s.find_in_graveyard(P0, &GRIM_JAVELINEER).is_some());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn grim_javelineer_only_targets_attacking_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_JAVELINEER, BEAR_CUB])
        .build();
    let jav = s.find_on_battlefield(P0, &GRIM_JAVELINEER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[jav], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Hellish Sideswipe: "As an additional cost to cast this spell, sacrifice
/// an artifact or creature. Destroy target creature or Vehicle. If the
/// sacrificed permanent was a Vehicle, draw a card."
#[test]
fn hellish_sideswipe_draws_only_if_a_vehicle_was_sacrificed() {
    let build = |sacrifice: OracleId| {
        Scenario::new()
            .hand(P0, &[HELLISH_SIDESWIPE])
            .battlefield(P0, &[sacrifice])
            .battlefield(P1, &[BEAR_CUB, GREAT_GILDED_BOAT])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let payment = |victim| Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::from_pool()
    };
    // A creature: no card.
    let s = build(BEAR_CUB);
    let victim = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HELLISH_SIDESWIPE,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "the sacrifice is a cost"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HELLISH_SIDESWIPE,
        vec![Target::Object(theirs)],
        payment(victim),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    // A Vehicle (not a creature) sacrificed, a Vehicle destroyed: draw.
    let s = build(GREAT_GILDED_BOAT);
    let victim = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let their_boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HELLISH_SIDESWIPE,
        vec![Target::Object(their_boat)],
        payment(victim),
    ));
    assert!(s.find_in_graveyard(P1, &GREAT_GILDED_BOAT).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // A noncreature, non-Vehicle artifact can't be targeted.
    let s = build(CHROMATIC_SPHERE);
    let victim = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HELLISH_SIDESWIPE,
            vec![Target::Object(victim)],
            payment(victim)
        )
        .is_err()
    );
}

/// Intimidation Tactics: "Target opponent reveals their hand. You choose an
/// artifact or creature card from it. Exile that card." Cycling {3}.
#[test]
fn intimidation_tactics_exiles_an_artifact_or_creature_card() {
    let s = black(1)
        .hand(P0, &[INTIMIDATION_TACTICS])
        .hand(P1, &[BEAR_CUB, FOREST, CHROMATIC_SPHERE])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTIMIDATION_TACTICS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2, "the land isn't a candidate");
    let sphere = s.find_in_hand(P1, &CHROMATIC_SPHERE).unwrap();
    let s = choose(&s, P0, vec![sphere]);
    assert!(s.find_in_hand(P1, &CHROMATIC_SPHERE).is_none());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).is_some_and(|o| o.owner == P1))
    );
}

#[test]
fn intimidation_tactics_cycles() {
    let s = Scenario::new()
        .hand(P0, &[INTIMIDATION_TACTICS])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_hand(P0, &INTIMIDATION_TACTICS).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Kalakscion, Hunger Tyrant: a 7/2 with no abilities.
#[test]
fn kalakscion_is_a_seven_two() {
    let s = Scenario::new()
        .battlefield(P0, &[KALAKSCION_HUNGER_TYRANT])
        .build();
    let k = s
        .find_on_battlefield(P0, &KALAKSCION_HUNGER_TYRANT)
        .unwrap();
    assert_eq!((s.power(k), s.toughness(k)), (Some(7), Some(2)));
}

/// Locust Spray: "Target creature gets -1/-1 until end of turn." Cycling {B}.
#[test]
fn locust_spray_shrinks_a_creature_but_not_a_vehicle() {
    let s = black(1)
        .hand(P0, &[LOCUST_SPRAY])
        .battlefield(P1, &[BEAR_CUB, GREAT_GILDED_BOAT])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LOCUST_SPRAY,
            vec![Target::Object(boat)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOCUST_SPRAY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(1), Some(1)));
}

#[test]
fn locust_spray_cycles() {
    let s = black(1)
        .hand(P0, &[LOCUST_SPRAY])
        .library(P0, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand(P0, &LOCUST_SPRAY).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Maximum Overdrive: "Put a +1/+1 counter on target creature. It gains
/// deathtouch and indestructible until end of turn."
#[test]
fn maximum_overdrive_adds_a_counter_deathtouch_and_indestructible() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[MAXIMUM_OVERDRIVE])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAXIMUM_OVERDRIVE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

/// Pactdoll Terror: "Whenever this creature or another artifact you control
/// enters, each opponent loses 1 life and you gain 1 life."
#[test]
fn pactdoll_terror_drains_when_it_or_another_artifact_enters() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[PACTDOLL_TERROR])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PACTDOLL_TERROR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    // Another artifact you control.
    let s = Scenario::new()
        .battlefield(P0, &[PACTDOLL_TERROR])
        .hand(P0, &[CHROMATIC_SPHERE, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    // A nonartifact creature doesn't trigger it.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

#[test]
fn pactdoll_terror_ignores_an_opponents_artifact() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PACTDOLL_TERROR])
        .hand(P1, &[CHROMATIC_SPHERE])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P1, &CHROMATIC_SPHERE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Quag Feast: "Choose target creature, planeswalker, or Vehicle. Mill two
/// cards, then destroy the chosen permanent if its mana value is less than
/// or equal to the number of cards in your graveyard."
#[test]
fn quag_feast_destroys_only_if_the_graveyard_is_big_enough() {
    let build = |graveyard: &[OracleId]| {
        black(1)
            .mana(P0, ManaType::Colorless, 1)
            .hand(P0, &[QUAG_FEAST])
            .graveyard(P0, graveyard)
            .library(P0, &[FOREST, FOREST, FOREST])
            .battlefield(
                P1,
                &[CHITIN_GRAVESTALKER, GREAT_GILDED_BOAT, CHROMATIC_SPHERE],
            )
            .build()
    };
    // Mana value 6 against a graveyard of 2 after milling: it survives.
    let s = build(&[]);
    let big = s.find_on_battlefield(P1, &CHITIN_GRAVESTALKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUAG_FEAST,
        vec![Target::Object(big)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.find_on_battlefield(P1, &CHITIN_GRAVESTALKER).is_some());
    // With four cards already there, the graveyard holds six: destroyed.
    let s = build(&[FOREST, FOREST, FOREST, FOREST]);
    let big = s.find_on_battlefield(P1, &CHITIN_GRAVESTALKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUAG_FEAST,
        vec![Target::Object(big)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &CHITIN_GRAVESTALKER).is_some());
    // A Vehicle of mana value 3: two cards isn't enough, three is.
    let s = build(&[]);
    let boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUAG_FEAST,
        vec![Target::Object(boat)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).is_some());
    let s = build(&[FOREST]);
    let boat = s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUAG_FEAST,
        vec![Target::Object(boat)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GREAT_GILDED_BOAT).is_some());
    // A plain artifact isn't a legal target.
    let s = build(&[]);
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &QUAG_FEAST,
            vec![Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Ripclaw Wrangler: "When this Vehicle enters, each opponent discards a
/// card."
#[test]
fn ripclaw_wrangler_makes_the_opponent_discard() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[RIPCLAW_WRANGLER])
        .hand(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIPCLAW_WRANGLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &RIPCLAW_WRANGLER).is_some());
}

/// Risky Shortcut: "Draw two cards. Each player loses 2 life."
#[test]
fn risky_shortcut_draws_two_and_costs_both_players_life() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[RISKY_SHORTCUT])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(&s, P0, &RISKY_SHORTCUT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

/// Shefet Archfiend: "When this creature enters, all other creatures get
/// -2/-2 until end of turn." Cycling {2}.
#[test]
fn shefet_archfiend_shrinks_every_other_creature() {
    let s = black(2)
        .mana(P0, ManaType::Colorless, 5)
        .hand(P0, &[SHEFET_ARCHFIEND])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHEFET_ARCHFIEND,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    let archfiend = s.find_on_battlefield(P0, &SHEFET_ARCHFIEND).unwrap();
    assert_eq!(s.toughness(archfiend), Some(5));
    assert!(s.has_keyword(archfiend, Keyword::Flying));
}

#[test]
fn shefet_archfiend_cycles() {
    let s = Scenario::new()
        .hand(P0, &[SHEFET_ARCHFIEND])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SHEFET_ARCHFIEND).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Spin Out: "Destroy target creature or Vehicle."
#[test]
fn spin_out_destroys_a_creature_or_a_vehicle() {
    let build = || {
        black(2)
            .mana(P0, ManaType::Colorless, 1)
            .hand(P0, &[SPIN_OUT])
            .battlefield(P1, &[BEAR_CUB, GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
            .build()
    };
    for victim in [BEAR_CUB, GREAT_GILDED_BOAT] {
        let s = build();
        let id = s.find_on_battlefield(P1, &victim).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SPIN_OUT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &victim).is_some());
    }
    let s = build();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SPIN_OUT,
            vec![Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Syphon Fuel: "Target creature gets -6/-6 until end of turn. You gain 2
/// life."
#[test]
fn syphon_fuel_kills_a_creature_and_gains_two_life() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 4)
        .life(P0, 10)
        .hand(P0, &[SYPHON_FUEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYPHON_FUEL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 12);
}

/// The Last Ride: "The Last Ride gets -X/-X, where X is your life total."
/// and "{2}{B}, Pay 2 life: Draw a card."
#[test]
fn the_last_ride_shrinks_with_your_life_total() {
    let s = Scenario::new()
        .life(P0, 10)
        .battlefield(P0, &[THE_LAST_RIDE, BEAR_CUB])
        .build();
    let ride = s.find_on_battlefield(P0, &THE_LAST_RIDE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, ride, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ride,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(ride), s.toughness(ride)), (Some(3), Some(3)));
}

#[test]
fn the_last_ride_draws_for_two_life() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[THE_LAST_RIDE])
        .library(P0, &[FOREST])
        .build();
    let ride = s.find_on_battlefield(P0, &THE_LAST_RIDE).unwrap();
    let i = ability_index(&s, ride, "Draw a card");
    let s = resolve_top(&activate(&s, P0, ride, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 18);
}

/// Wickerfolk Indomitable: "You may cast this card from your graveyard by
/// paying 2 life and sacrificing an artifact or creature in addition to
/// paying its other costs."
#[test]
fn wickerfolk_indomitable_is_cast_from_the_graveyard_for_life_and_a_sacrifice() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 3)
        .graveyard(P0, &[WICKERFOLK_INDOMITABLE])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let card = s.find_in_graveyard(P0, &WICKERFOLK_INDOMITABLE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "a sacrifice is required"
    );
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &WICKERFOLK_INDOMITABLE).is_some());
}

/// Wreckage Wickerfolk: "Flying" and "When this creature enters, surveil 2."
#[test]
fn wreckage_wickerfolk_surveils_two_when_it_enters() {
    let s = black(1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[WRECKAGE_WICKERFOLK])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WRECKAGE_WICKERFOLK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let wickerfolk = s.find_on_battlefield(P0, &WRECKAGE_WICKERFOLK).unwrap();
    assert!(s.has_keyword(wickerfolk, Keyword::Flying));
    let top_two = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, top_two);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Wretched Doll: "{B}, {T}: Surveil 1."
#[test]
fn wretched_doll_surveils_one() {
    let s = black(1)
        .battlefield(P0, &[WRETCHED_DOLL])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let doll = s.find_on_battlefield(P0, &WRETCHED_DOLL).unwrap();
    let i = ability_index(&s, doll, "Surveil 1");
    let s = resolve_top(&activate(&s, P0, doll, i, vec![], Payment::from_pool()).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.object(doll).unwrap().tapped);
}

/// The Speed Demon: at the beginning of your end step, you draw X cards and
/// lose X life, X being your speed (rule 702.179f).
#[test]
fn the_speed_demon_draws_and_drains_by_your_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SPEED_DEMON])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .speed(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(
        s.player(P0).speed,
        Some(3),
        "losing life yourself doesn't raise it"
    );
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The cards the pending card choice offers.
fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Back on Track: "Return target creature or Vehicle card from your
/// graveyard to the battlefield. Create a 1/1 colorless Pilot creature
/// token with ..."
#[test]
fn back_on_track_returns_a_creature_or_vehicle_and_makes_a_pilot() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BACK_ON_TRACK])
            .graveyard(P0, &[BEAR_CUB, GREAT_GILDED_BOAT, LIGHTNING_BOLT])
            .graveyard(P1, &[LLANOWAR_ELVES])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = build();
    for refused in [
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap(),
        s.find_in_graveyard(P1, &LLANOWAR_ELVES).unwrap(),
    ] {
        assert!(
            try_cast(
                &s,
                P0,
                &BACK_ON_TRACK,
                vec![Target::Object(refused)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    for card in [BEAR_CUB, GREAT_GILDED_BOAT] {
        let s = build();
        let target = s.find_in_graveyard(P0, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BACK_ON_TRACK,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P0, &card).is_some());
        let pilot = s.find_on_battlefield_named(P0, "Pilot Token").unwrap();
        assert_eq!((s.power(pilot), s.toughness(pilot)), (Some(1), Some(1)));
    }
}

/// Deathless Pilot (2/2): "This creature saddles Mounts and crews Vehicles
/// as though its power were 2 greater. {3}{B}: Return this card from your
/// graveyard to your hand."
#[test]
fn deathless_pilot_crews_as_power_four_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHLESS_PILOT, BEAR_CUB, EARTHRUMBLER])
        .build();
    let pilot = s.find_on_battlefield(P0, &DEATHLESS_PILOT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let rumbler = s.find_on_battlefield(P0, &EARTHRUMBLER).unwrap();
    let crew = |tapped: ObjectId| {
        let i = ability_index(&s, rumbler, "Crew");
        activate(
            &s,
            P0,
            rumbler,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![tapped])],
                ..Payment::from_pool()
            },
        )
    };
    assert!(crew(bear).is_err(), "power 2 isn't crew 3");
    let s = settle(&crew(pilot).unwrap());
    assert!(s.is_creature(rumbler));

    let s = Scenario::new()
        .graveyard(P0, &[DEATHLESS_PILOT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let id = s.find_in_graveyard(P0, &DEATHLESS_PILOT).unwrap();
    let i = ability_index(&s, id, "Return this card");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &DEATHLESS_PILOT).is_some());
}

/// Gas Guzzler: "Start your engines! This creature enters tapped. Max
/// speed — {B}, Sacrifice another creature or Vehicle: Draw a card."
#[test]
fn gas_guzzler_enters_tapped_and_sacrifices_for_cards_at_max_speed() {
    let s = Scenario::new()
        .hand(P0, &[GAS_GUZZLER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &GAS_GUZZLER, vec![], Payment::from_pool()));
    let guzzler = s.find_on_battlefield(P0, &GAS_GUZZLER).unwrap();
    assert!(s.object(guzzler).unwrap().tapped);
    assert_eq!(s.player(P0).speed, Some(1));

    let build = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[GAS_GUZZLER, BEAR_CUB, GREAT_GILDED_BOAT])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Black, 2)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let guzzler = s.find_on_battlefield(P0, &GAS_GUZZLER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let boat = s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).unwrap();
    let i = ability_index(&s, guzzler, "Sacrifice another");
    let sac = |s: &GameState, id: ObjectId| {
        activate(
            s,
            P0,
            guzzler,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(id)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(sac(&s, bear).is_err(), "below max speed");
    let s = build(4);
    assert!(sac(&s, guzzler).is_err(), "another");
    let after = resolve_top(&sac(&s, bear).unwrap());
    assert!(after.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(after.find_in_hand(P0, &FOREST).is_some());
    let after = resolve_top(&sac(&s, boat).unwrap());
    assert!(after.find_on_battlefield(P0, &GREAT_GILDED_BOAT).is_none());
    assert_eq!(after.player(P0).hand.len(), 1);
}

/// Gastal Raider: "When this creature enters, target opponent reveals
/// their hand. You choose an instant or sorcery card from it. That player
/// discards that card. Max speed — This creature gets +1/+1 and has
/// menace."
#[test]
fn gastal_raider_makes_them_discard_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[GASTAL_RAIDER])
        .hand(P1, &[LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = cast(&s, P0, &GASTAL_RAIDER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(card_candidates(&s), vec![bolt], "only the instant");
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_none());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);

    for (speed, bonus) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[GASTAL_RAIDER])
            .speed(P0, speed)
            .build();
        let raider = s.find_on_battlefield(P0, &GASTAL_RAIDER).unwrap();
        let expected = if bonus { (3, 2) } else { (2, 1) };
        assert_eq!(
            (s.power(raider), s.toughness(raider)),
            (Some(expected.0), Some(expected.1))
        );
        assert_eq!(s.has_keyword(raider, Keyword::Menace), bonus);
    }
}

/// Gastal Raider: "That player discards that card" — a discard its
/// controller's ability causes (rule 701.9a), so the opponent's Guerrilla
/// Tactics ("when a spell or ability an opponent controls causes you to
/// discard this card") triggers.
#[test]
fn gastal_raider_discard_is_caused_by_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[GASTAL_RAIDER])
        .hand(P1, &[GUERRILLA_TACTICS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let tactics = s.find_in_hand(P1, &GUERRILLA_TACTICS).unwrap();
    let s = cast(&s, P0, &GASTAL_RAIDER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![tactics]);
    assert!(s.find_in_graveyard(P1, &GUERRILLA_TACTICS).is_some());
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 16, "Guerrilla Tactics dealt 4");
}

/// Hour of Victory: "Start your engines! When this enchantment enters,
/// create a 2/2 black Zombie creature token. Max speed — {1}{B}, Sacrifice
/// this enchantment: Search your library for a card, put it into your hand,
/// then shuffle. Activate only as a sorcery."
#[test]
fn hour_of_victory_makes_a_zombie_and_tutors_at_max_speed() {
    let s = Scenario::new()
        .hand(P0, &[HOUR_OF_VICTORY])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HOUR_OF_VICTORY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));

    let build = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[HOUR_OF_VICTORY])
            .library(P0, &[FOREST, SERRA_ANGEL])
            .mana(P0, ManaType::Black, 2)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let hour = s.find_on_battlefield(P0, &HOUR_OF_VICTORY).unwrap();
    let i = ability_index(&s, hour, "Search your library");
    assert!(activate(&s, P0, hour, i, vec![], Payment::from_pool()).is_err());
    let s = build(4);
    let s = settle(&activate(&s, P0, hour, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &HOUR_OF_VICTORY).is_none());
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Momentum Breaker: "When this enchantment enters, each opponent
/// sacrifices a creature or Vehicle of their choice. Each opponent who
/// can't discards a card. {2}, Sacrifice this enchantment: You gain life
/// equal to your speed."
#[test]
fn momentum_breaker_sacrifices_or_discards() {
    let cast_it = |s: &GameState| {
        settle(&cast(
            s,
            P0,
            &MOMENTUM_BREAKER,
            vec![],
            Payment::from_pool(),
        ))
    };
    let base = || {
        Scenario::new()
            .hand(P0, &[MOMENTUM_BREAKER])
            .mana(P0, ManaType::Black, 2)
    };
    // A creature: sacrificed, nothing discarded.
    let s = cast_it(
        &base()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P1, &[FOREST])
            .build(),
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).hand.len(), 1);
    // A noncreature Vehicle counts.
    let s = cast_it(
        &base()
            .battlefield(P1, &[GREAT_GILDED_BOAT])
            .hand(P1, &[FOREST])
            .build(),
    );
    assert!(s.find_on_battlefield(P1, &GREAT_GILDED_BOAT).is_none());
    assert_eq!(s.player(P1).hand.len(), 1);
    // Neither (a plain artifact): they discard.
    let s = cast_it(
        &base()
            .battlefield(P1, &[CHROMATIC_SPHERE])
            .hand(P1, &[FOREST])
            .build(),
    );
    assert!(s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_some());
    assert!(s.player(P1).hand.is_empty());

    // Sacrifice: gain life equal to your speed.
    let s = Scenario::new()
        .battlefield(P0, &[MOMENTUM_BREAKER])
        .mana(P0, ManaType::Colorless, 2)
        .speed(P0, 3)
        .build();
    let breaker = s.find_on_battlefield(P0, &MOMENTUM_BREAKER).unwrap();
    let i = ability_index(&s, breaker, "gain life equal");
    let s = resolve_top(&activate(&s, P0, breaker, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &MOMENTUM_BREAKER).is_none());
}

/// Mutant Surveyor: "{2}: This creature gets +1/+1 until end of turn. Max
/// speed — {3}, Exile this card from your graveyard: Draw a card."
#[test]
fn mutant_surveyor_pumps_and_draws_from_the_graveyard_at_max_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[MUTANT_SURVEYOR])
        .mana(P0, ManaType::Black, 2)
        .build();
    let surveyor = s.find_on_battlefield(P0, &MUTANT_SURVEYOR).unwrap();
    let i = ability_index(&s, surveyor, "+1/+1");
    let s = resolve_top(&activate(&s, P0, surveyor, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(surveyor), s.toughness(surveyor)),
        (Some(3), Some(4))
    );

    let build = |speed: u32| {
        Scenario::new()
            .graveyard(P0, &[MUTANT_SURVEYOR])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 3)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let id = s.find_in_graveyard(P0, &MUTANT_SURVEYOR).unwrap();
    let i = ability_index(&s, id, "Exile this card");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
    let s = build(4);
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Risen Necroregent: "Max speed — At the beginning of your end step,
/// create a 2/2 black Zombie creature token."
#[test]
fn risen_necroregent_makes_a_zombie_each_end_step_only_at_max_speed() {
    for (speed, zombies) in [(3, 0), (4, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[RISEN_NECROREGENT])
            .speed(P0, speed)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = settle(&s);
        let made = s
            .battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Zombie Token")
            .count();
        assert_eq!(made, zombies, "speed {speed}");
    }
}

/// Streaking Oilgorger: "Flying, haste. Max speed — This creature has
/// lifelink."
#[test]
fn streaking_oilgorger_has_lifelink_only_at_max_speed() {
    for (speed, lifelink) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[STREAKING_OILGORGER])
            .speed(P0, speed)
            .build();
        let id = s.find_on_battlefield(P0, &STREAKING_OILGORGER).unwrap();
        assert!(s.has_keyword(id, Keyword::Flying));
        assert!(s.has_keyword(id, Keyword::Haste));
        assert_eq!(s.has_keyword(id, Keyword::Lifelink), lifelink);
    }
}

// ----- Rulings ----------------------------------------------------------------

#[test]
fn guerrilla_tactics_deals_two_damage_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[GUERRILLA_TACTICS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUERRILLA_TACTICS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn guerrilla_tactics_discarded_as_a_cost_does_not_trigger() {
    // Ruling: only a discard caused by an opponent's spell or ability counts,
    // not one paid as a cost.
    let s = Scenario::new()
        .hand(P0, &[WILD_GUESS, GUERRILLA_TACTICS])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let tactics = s.find_in_hand(P0, &GUERRILLA_TACTICS).unwrap();
    let s = cast(
        &s,
        P0,
        &WILD_GUESS,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(tactics)],
            ..Payment::from_pool()
        },
    );
    assert!(s.find_in_graveyard(P0, &GUERRILLA_TACTICS).is_some());
    assert_eq!(s.stack.len(), 1, "only Wild Guess");
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn guerrilla_tactics_discarded_by_an_opponents_spell_deals_four() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[GUERRILLA_TACTICS])
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}
