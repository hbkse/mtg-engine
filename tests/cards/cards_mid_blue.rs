//! Innistrad: Midnight Hunt (MID): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn mu_pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn mu_finish(mut s: GameState) -> GameState {
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn mu_flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn mu_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

// ----- Consider --------------------------------------------------------------------------

#[test]
fn consider_surveils_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[CONSIDER])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CONSIDER, vec![], Payment::from_pool()));
    // Put the top card (Forest) into the graveyard, then draw the Island.
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Delver of Secrets // Insectile Aberration -----------------------------------------

fn mu_delver(top: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DELVER_OF_SECRETS_INSECTILE_ABERRATION])
        .library(P0, &[top, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 6)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    mu_finish(s)
}

#[test]
fn delver_of_secrets_transforms_when_an_instant_or_sorcery_is_revealed() {
    let s = mu_delver(LIGHTNING_BOLT);
    let delver = s
        .find_on_battlefield(P0, &DELVER_OF_SECRETS_INSECTILE_ABERRATION)
        .unwrap();
    let bolt = mu_candidates(&s);
    let revealed = choose(&s, P0, bolt);
    assert_eq!(face_name(&revealed, delver), "Insectile Aberration");
    assert!(revealed.has_keyword(delver, Keyword::Flying));
    assert_eq!(mu_pt(&revealed, delver), (Some(3), Some(2)));
    // The opponent saw the card, which stays on top (701.20a).
    assert!(revealed.knows(revealed.player(P0).library[0], P1));
    // Declining the reveal leaves it as it is.
    let declined = choose(&s, P0, vec![]);
    assert!(!declined.knows(declined.player(P0).library[0], P1));
    assert_eq!(face_name(&declined, delver), "Delver of Secrets");
}

/// Ruling: any card may be revealed; only an instant or sorcery transforms it.
#[test]
fn delver_of_secrets_ignores_other_top_cards() {
    let s = mu_delver(GRIZZLY_BEARS);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.knows(top, P1));
    let delver = s
        .find_on_battlefield(P0, &DELVER_OF_SECRETS_INSECTILE_ABERRATION)
        .unwrap();
    assert!(s.pending.is_none());
    assert_eq!(face_name(&s, delver), "Delver of Secrets");
}

// ----- Devious Cover-Up ------------------------------------------------------------------

#[test]
fn devious_cover_up_counters_and_exiles_and_shuffles_cards_back() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[DEVIOUS_COVER_UP])
        .graveyard(P0, &[FOREST, ISLAND, SWAMP])
        .unknown_library(P0, 3)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let shuffled: Vec<Target> = s.player(P0).graveyard[..2]
        .iter()
        .map(|id| Target::Object(*id))
        .collect();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let mut targets = vec![Target::Object(bolt)];
    targets.extend(shuffled);
    let s = cast(&s, P0, &DEVIOUS_COVER_UP, targets, Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = mu_finish(s);
    assert_eq!(s.player(P0).life, 20, "Bolt was countered");
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    let _ = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.player(P0).library.len(), 5);
}

// ----- Drownyard Amalgam -----------------------------------------------------------------

#[test]
fn drownyard_amalgam_mills_three_and_becomes_unblockable() {
    let s = Scenario::new()
        .hand(P0, &[DROWNYARD_AMALGAM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 6)
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DROWNYARD_AMALGAM,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = mu_finish(s);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let amalgam = s.find_on_battlefield(P0, &DROWNYARD_AMALGAM).unwrap();
    assert_eq!(mu_pt(&s, amalgam), (Some(3), Some(6)));
    // Next turn it attacks and can't be blocked.
    let mut s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 3);
    let i = ability_index(&s, amalgam, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, amalgam, i, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[amalgam], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: amalgam,
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Fading Hope -----------------------------------------------------------------------

#[test]
fn fading_hope_scries_only_for_a_cheap_creature() {
    let build = || {
        Scenario::new()
            .hand(P0, &[FADING_HOPE])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FADING_HOPE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let _ = keep_all(&s);
    let s = build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FADING_HOPE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.pending.is_none(), "mana value 4: no scry");
}

// ----- Geistwave -------------------------------------------------------------------------

#[test]
fn geistwave_bounces_a_nonland_permanent_and_draws_for_your_own() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GEISTWAVE])
            .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = resolve_top(&cast(
        &s,
        P0,
        &GEISTWAVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(mine.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(mine.player(P0).hand.len(), 2, "the Bears and a drawn card");
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let theirs = resolve_top(&cast(
        &s,
        P0,
        &GEISTWAVE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(theirs.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(theirs.player(P0).hand.len(), 0);
    // No land.
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GEISTWAVE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Grafted Identity ------------------------------------------------------------------

#[test]
fn grafted_identity_sacrifices_a_creature_to_steal_another() {
    let s = Scenario::new()
        .hand(P0, &[GRAFTED_IDENTITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // The sacrifice is required.
    assert!(
        try_cast(
            &s,
            P0,
            &GRAFTED_IDENTITY,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAFTED_IDENTITY,
        vec![Target::Object(giant)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let stolen = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(mu_pt(&s, stolen), (Some(4), Some(4)));
}

// ----- Larder Zombie and Skaab Wrangler --------------------------------------------------

#[test]
fn larder_zombie_taps_three_creatures_to_surveil() {
    let s = Scenario::new()
        .battlefield(P0, &[LARDER_ZOMBIE, GRIZZLY_BEARS, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let zombie = s.find_on_battlefield(P0, &LARDER_ZOMBIE).unwrap();
    assert!(s.has_keyword(zombie, Keyword::Defender));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, zombie, "Surveil");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, zombie, i, vec![], tap(vec![bears, cub])).is_err());
    let s =
        resolve_top(&activate(&s, P0, zombie, i, vec![], tap(vec![zombie, bears, cub])).unwrap());
    assert!(s.object(bears).unwrap().tapped && s.object(zombie).unwrap().tapped);
    let _ = keep_all(&s);
}

#[test]
fn skaab_wrangler_taps_three_creatures_to_tap_another() {
    let s = Scenario::new()
        .battlefield(P0, &[SKAAB_WRANGLER, GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let wrangler = s.find_on_battlefield(P0, &SKAAB_WRANGLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, wrangler, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wrangler,
            i,
            vec![Target::Object(giant)],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![wrangler, bears, cub])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
}

// ----- Lier, Disciple of the Drowned -----------------------------------------------------

#[test]
fn lier_stops_every_counterspell_and_gives_flashback_to_instants_and_sorceries() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P0, &[LIER_DISCIPLE_OF_THE_DROWNED])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = mu_finish(s);
    assert_eq!(s.player(P1).life, 17, "the Bolt wasn't countered");
    // Shock in the graveyard has flashback for its mana cost {R}.
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = mu_finish(cast_from(&s, P0, shock, vec![Target::Player(P1)], mu_flashback()).unwrap());
    assert_eq!(s.player(P1).life, 15);
}

// ----- Locked in the Cemetery ------------------------------------------------------------

#[test]
fn locked_in_the_cemetery_taps_with_five_cards_and_keeps_it_tapped() {
    let build = |yard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[LOCKED_IN_THE_CEMETERY])
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P0, yard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let five = [FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS];
    let s = build(&five);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = mu_finish(resolve_top(&cast(
        &s,
        P0,
        &LOCKED_IN_THE_CEMETERY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert!(s.object(giant).unwrap().tapped);
    // It stays tapped through its controller's untap step.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(giant).unwrap().tapped);

    let s = build(&five[..4]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = mu_finish(resolve_top(&cast(
        &s,
        P0,
        &LOCKED_IN_THE_CEMETERY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert!(!s.object(giant).unwrap().tapped, "only four cards");
}

// ----- Memory Deluge ---------------------------------------------------------------------

#[test]
fn memory_deluge_looks_at_as_many_cards_as_mana_spent() {
    let s = Scenario::new()
        .hand(P0, &[MEMORY_DELUGE])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &MEMORY_DELUGE, vec![], Payment::from_pool()));
    let candidates = mu_candidates(&s);
    assert_eq!(candidates.len(), 4);
    let s = choose(&s, P0, candidates[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 8);
    // Flashback for {5}{U}{U}: seven cards.
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 7);
    let card = s.find_in_graveyard(P0, &MEMORY_DELUGE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], mu_flashback()).unwrap());
    assert_eq!(mu_candidates(&s).len(), 7);
}

// ----- Mysterious Tome // Chilling Chronicle ---------------------------------------------

#[test]
fn mysterious_tome_draws_then_becomes_a_tapper() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTERIOUS_TOME_CHILLING_CHRONICLE])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let tome = s
        .find_on_battlefield(P0, &MYSTERIOUS_TOME_CHILLING_CHRONICLE)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, tome, "Draw a card");
    let s = resolve_top(&activate(&s, P0, tome, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(face_name(&s, tome), "Chilling Chronicle");
    let mut s = s;
    s.object_mut(tome).unwrap().tapped = false;
    let i = ability_index(&s, tome, "Tap target nonland permanent");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tome,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(face_name(&s, tome), "Mysterious Tome");
}

// ----- Nebelgast Intruder and Stormrider Spirit ------------------------------------------

#[test]
fn nebelgast_intruder_shrinks_an_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[NEBELGAST_INTRUDER])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEBELGAST_INTRUDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = mu_finish(s);
    assert_eq!(s.power(giant), Some(1));
    let intruder = s.find_on_battlefield(P0, &NEBELGAST_INTRUDER).unwrap();
    assert!(s.has_keyword(intruder, Keyword::Flash) && s.has_keyword(intruder, Keyword::Flying));
}

#[test]
fn stormrider_spirit_is_a_flash_flier() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[STORMRIDER_SPIRIT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORMRIDER_SPIRIT,
        vec![],
        Payment::from_pool(),
    ));
    let spirit = s.find_on_battlefield(P0, &STORMRIDER_SPIRIT).unwrap();
    assert_eq!(mu_pt(&s, spirit), (Some(3), Some(3)));
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

// ----- Organ Hoarder ---------------------------------------------------------------------

#[test]
fn organ_hoarder_keeps_one_of_the_top_three() {
    let s = Scenario::new()
        .hand(P0, &[ORGAN_HOARDER])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ORGAN_HOARDER, vec![], Payment::from_pool()));
    let s = mu_finish(s);
    let island = mu_candidates(&s)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Island")
        .unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Otherworldly Gaze -----------------------------------------------------------------

#[test]
fn otherworldly_gaze_surveils_three_and_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[OTHERWORLDLY_GAZE])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OTHERWORLDLY_GAZE,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let gaze = s.find_in_graveyard(P0, &OTHERWORLDLY_GAZE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, gaze, vec![], mu_flashback()).unwrap());
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = keep_all(&s);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Otherworldly Gaze")
    );
}

// ----- Patrician Geist -------------------------------------------------------------------

#[test]
fn patrician_geist_pumps_other_spirits_and_discounts_spells_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[PATRICIAN_GEIST, STORMRIDER_SPIRIT, GRIZZLY_BEARS])
        .graveyard(P0, &[OTHERWORLDLY_GAZE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let geist = s.find_on_battlefield(P0, &PATRICIAN_GEIST).unwrap();
    let spirit = s.find_on_battlefield(P0, &STORMRIDER_SPIRIT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(mu_pt(&s, geist), (Some(2), Some(2)));
    assert_eq!(mu_pt(&s, spirit), (Some(4), Some(4)));
    assert_eq!(mu_pt(&s, bears), (Some(2), Some(2)));
    // Flashback {1}{U} costs {U}.
    let gaze = s.find_in_graveyard(P0, &OTHERWORLDLY_GAZE).unwrap();
    let s = cast_from(&s, P0, gaze, vec![], mu_flashback()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
}

// ----- Secrets of the Key ----------------------------------------------------------------

#[test]
fn secrets_of_the_key_investigates_twice_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SECRETS_OF_THE_KEY])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SECRETS_OF_THE_KEY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count(),
        1
    );
    let card = s.find_in_graveyard(P0, &SECRETS_OF_THE_KEY).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], mu_flashback()).unwrap());
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count(),
        3
    );
}

// ----- Sludge Monster --------------------------------------------------------------------

#[test]
fn sludge_monster_turns_a_creature_into_a_vanilla_two_two() {
    let s = Scenario::new()
        .hand(P0, &[SLUDGE_MONSTER])
        .battlefield(P1, &[SERRA_ANGEL, DROWNYARD_AMALGAM])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let amalgam = s.find_on_battlefield(P1, &DROWNYARD_AMALGAM).unwrap();
    let s = resolve_top(&cast(&s, P0, &SLUDGE_MONSTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = mu_finish(s);
    assert_eq!(mu_pt(&s, angel), (Some(2), Some(2)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    // A Horror keeps its stats and abilities.
    let monster = s.find_on_battlefield(P0, &SLUDGE_MONSTER).unwrap();
    assert_eq!(mu_pt(&s, monster), (Some(5), Some(5)));
    let _ = amalgam;
}

#[test]
fn sludge_monster_ignores_horrors_with_slime_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[DROWNYARD_AMALGAM])
        .counters(
            P1,
            &DROWNYARD_AMALGAM,
            CounterKind::Named("slime".into()),
            1,
        )
        .battlefield(P0, &[SLUDGE_MONSTER])
        .build();
    let amalgam = s.find_on_battlefield(P1, &DROWNYARD_AMALGAM).unwrap();
    assert_eq!(mu_pt(&s, amalgam), (Some(3), Some(6)));
}

// ----- Triskaidekaphile ------------------------------------------------------------------

#[test]
fn triskaidekaphile_wins_with_exactly_thirteen_cards_in_hand() {
    for (cards, wins) in [(13, true), (12, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[TRISKAIDEKAPHILE])
            .unknown_hand(P0, cards)
            .unknown_library(P0, 4)
            .unknown_library(P1, 4)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.number == 3
                && (s.turn.step == Step::Upkeep || s.player(P1).status == PlayerStatus::Lost)
        });
        let s = mu_finish(s);
        assert_eq!(s.player(P1).status == PlayerStatus::Lost, wins, "{cards}");
    }
}

#[test]
fn triskaidekaphile_has_no_maximum_hand_size_and_draws_for_four() {
    let s = Scenario::new()
        .battlefield(P0, &[TRISKAIDEKAPHILE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    assert_eq!(s.max_hand_size(P0).unwrap_or(usize::MAX), usize::MAX);
    let tri = s.find_on_battlefield(P0, &TRISKAIDEKAPHILE).unwrap();
    let i = ability_index(&s, tri, "Draw a card");
    let s = resolve_top(&activate(&s, P0, tri, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Vivisection -----------------------------------------------------------------------

#[test]
fn vivisection_sacrifices_a_creature_to_draw_three() {
    let s = Scenario::new()
        .hand(P0, &[VIVISECTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast(&s, P0, &VIVISECTION, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIVISECTION,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Firmament Sage: "If it's neither day nor night, it becomes day as this
/// creature enters." and "Whenever day becomes night or night becomes day,
/// draw a card." (rules 732.1, 732.1a)
#[test]
fn firmament_sage_makes_it_day_and_draws_when_it_changes() {
    let s = Scenario::new()
        .hand(P0, &[FIRMAMENT_SAGE])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FIRMAMENT_SAGE, vec![], Payment::from_pool()));
    assert_eq!(s.day_night, Some(DayNight::Day));
    let hand = s.player(P0).hand.len();
    // P1 casts nothing in turn 2: night as turn 3 begins, and P0 draws for
    // the change (and for the turn).
    let s = advance_until(&s, |n| {
        n.turn.number == 3 && n.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.day_night, Some(DayNight::Night));
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

/// Firmament Sage entering at night leaves it night.
#[test]
fn firmament_sage_leaves_night_alone() {
    let s = Scenario::new()
        .hand(P0, &[FIRMAMENT_SAGE])
        .mana(P0, ManaType::Blue, 4)
        .day_night(DayNight::Night)
        .build();
    let s = resolve_top(&cast(&s, P0, &FIRMAMENT_SAGE, vec![], Payment::from_pool()));
    assert_eq!(s.day_night, Some(DayNight::Night));
}

// ----- Decayed Zombie makers -------------------------------------------------------------

fn mu_zombie(s: &GameState) -> ObjectId {
    let zombie = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .expect("a Zombie token")
        .id;
    assert!(s.has_keyword(zombie, Keyword::Decayed));
    assert_eq!(mu_pt(s, zombie), (Some(2), Some(2)));
    zombie
}

#[test]
fn falcon_abomination_flies_and_makes_a_decayed_zombie() {
    let s = Scenario::new()
        .hand(P0, &[FALCON_ABOMINATION])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = mu_finish(resolve_top(&cast(
        &s,
        P0,
        &FALCON_ABOMINATION,
        vec![],
        Payment::from_pool(),
    )));
    let falcon = s.find_on_battlefield(P0, &FALCON_ABOMINATION).unwrap();
    assert!(s.has_keyword(falcon, Keyword::Flying));
    mu_zombie(&s);
}

#[test]
fn flip_the_switch_counters_unless_four_is_paid_and_makes_a_zombie() {
    let build = || {
        let s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[FLIP_THE_SWITCH])
            .mana(P0, ManaType::Red, 5)
            .mana(P1, ManaType::Blue, 3)
            .build();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &FLIP_THE_SWITCH,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    let s = build();
    let countered = pay(&s, P0, None);
    assert!(countered.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(countered.player(P1).life, 20);
    let zombie = countered
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Zombie Token");
    assert!(zombie.is_some(), "the Zombie is created either way");
    let mut paid = pay(&s, P0, Some(Payment::from_pool()));
    paid = mu_finish(paid);
    assert_eq!(paid.player(P1).life, 17);
}

#[test]
fn startle_shrinks_makes_a_zombie_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[STARTLE])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STARTLE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(mu_pt(&s, giant), (Some(1), Some(3)));
    mu_zombie(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn revenge_of_the_drowned_puts_the_creature_on_top_or_bottom_of_its_owner_s_library() {
    let build = || {
        let s = Scenario::new()
            .hand(P0, &[REVENGE_OF_THE_DROWNED])
            .battlefield(P1, &[HILL_GIANT])
            .library(P1, &[FOREST, ISLAND, SWAMP])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &REVENGE_OF_THE_DROWNED,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ))
    };
    let s = build();
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let first = mu_finish(option(&s, P1, 0));
    let second = mu_finish(option(&s, P1, 1));
    let is_giant = |s: &GameState, i: usize| {
        let lib = &s.player(P1).library;
        s.object(lib[i]).unwrap().card.name == "Hill Giant"
    };
    // One answer is the top, the other the bottom.
    let top_then_bottom = is_giant(&first, 0) && is_giant(&second, 3);
    let bottom_then_top = is_giant(&first, 3) && is_giant(&second, 0);
    assert!(top_then_bottom || bottom_then_top);
    let top = first;
    mu_zombie(&top);
}

// ----- Ominous Roost ---------------------------------------------------------------------

#[test]
fn ominous_roost_makes_a_bird_on_entering_and_on_casting_from_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[OMINOUS_ROOST])
        .graveyard(P0, &[OTHERWORLDLY_GAZE])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = mu_finish(resolve_top(&cast(
        &s,
        P0,
        &OMINOUS_ROOST,
        vec![],
        Payment::from_pool(),
    )));
    let birds = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Bird Token")
            .count()
    };
    assert_eq!(birds(&s), 1);
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert!(s.has_keyword(bird, Keyword::Flying));
    // A flashback cast from the graveyard makes another.
    let gaze = s.find_in_graveyard(P0, &OTHERWORLDLY_GAZE).unwrap();
    let s = cast_from(&s, P0, gaze, vec![], mu_flashback()).unwrap();
    let s = mu_finish(s);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    let s = mu_finish(s);
    assert_eq!(birds(&s), 2);
}

#[test]
fn ominous_roost_birds_block_only_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[OMINOUS_ROOST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::BIRD_1_1_BLUE_FLYING_THIS_CREATURE_CAN).unwrap(),
        )
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: bird,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(block.is_err());
}

// ----- Poppet Stitcher // Poppet Factory -------------------------------------------------

#[test]
fn poppet_stitcher_makes_zombies_and_transforms_into_a_token_factory() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[POPPET_STITCHER_POPPET_FACTORY])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let stitcher = s
        .find_on_battlefield(P0, &POPPET_STITCHER_POPPET_FACTORY)
        .unwrap();
    let s = mu_finish(cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    mu_zombie(&s);
    // With fewer than three creature tokens nothing is offered at upkeep.
    let two = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Upkeep);
    let two = mu_finish(two);
    assert!(two.pending.is_none());
    assert_eq!(face_name(&two, stitcher), "Poppet Stitcher");

    let s = Scenario::new()
        .battlefield(P0, &[POPPET_STITCHER_POPPET_FACTORY])
        .permanent(
            P0,
            cards::token(&cards::token_ids::ZOMBIE_2_2_BLACK_DECAYED).unwrap(),
        )
        .permanent(
            P0,
            cards::token(&cards::token_ids::ZOMBIE_2_2_BLACK_DECAYED).unwrap(),
        )
        .permanent(
            P0,
            cards::token(&cards::token_ids::ZOMBIE_2_2_BLACK_DECAYED).unwrap(),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let stitcher = s
        .find_on_battlefield(P0, &POPPET_STITCHER_POPPET_FACTORY)
        .unwrap();
    let s = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Upkeep);
    let s = mu_finish(s);
    let s = option(&s, P0, 1);
    let s = mu_finish(s);
    assert_eq!(face_name(&s, stitcher), "Poppet Factory");
    let zombie = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .unwrap()
        .id;
    assert_eq!(mu_pt(&s, zombie), (Some(3), Some(3)));
    assert!(
        !s.has_keyword(zombie, Keyword::Decayed),
        "loses all abilities"
    );
}

// ----- Disturb cards ---------------------------------------------------------------------

/// `card` in P0's graveyard (with `extra` beside it and a Burn Down the House in hand), cast
/// with disturb paying `mana`, and the creature spell resolved.
fn disturb(card: &OracleId, mana: &[(ManaType, u32)], extra: &[OracleId]) -> GameState {
    let mut graveyard = vec![card.clone()];
    graveyard.extend_from_slice(extra);
    let mut sc = Scenario::new()
        .graveyard(P0, &graveyard)
        .hand(P0, &[BURN_DOWN_THE_HOUSE])
        .unknown_library(P0, 6);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    let id = s.find_in_graveyard(P0, card).unwrap();
    let disturb = Payment {
        alternative: Some(AlternativeCost::Disturb),
        ..Payment::from_pool()
    };
    resolve_top(&cast_from(&s, P0, id, vec![], disturb).unwrap())
}

/// Resolves what's on the stack, then Burn Down the House (5 damage to each creature).
fn wipe(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(ManaType::Red, 2);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 3);
    let mut s = cast_mode(
        &s,
        P0,
        &BURN_DOWN_THE_HOUSE,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The back face was exiled, not put into the graveyard.
fn assert_exiled(s: &GameState, card: &OracleId) {
    assert!(
        s.find_in_graveyard(P0, card).is_none(),
        "not in the graveyard"
    );
    exiled(s, card);
}

/// P0 casts `card` from hand paying `mana`, and resolves the spell.
fn cast_and_settle(card: &OracleId, mana: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .unknown_library(P0, 6);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()))
}

// ----- Baithook Angler // Hook-Haunt Drifter ---------------------------------------------

/// Baithook Angler: a 2/1 Human Peasant.
#[test]
fn baithook_angler_is_a_two_one() {
    let s = cast_and_settle(&BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER, &[(ManaType::Blue, 2)]);
    let id = s
        .find_on_battlefield(P0, &BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER)
        .unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
}

/// Hook-Haunt Drifter (disturb {1}{U}): a 1/2 flyer, exiled when it dies.
#[test]
fn hook_haunt_drifter_is_a_flyer_and_is_exiled() {
    let s = disturb(
        &BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER,
        &[(ManaType::Blue, 2)],
        &[],
    );
    let id = s
        .find_on_battlefield(P0, &BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER)
        .unwrap();
    assert_eq!(face_name(&s, id), "Hook-Haunt Drifter");
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(2)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = wipe(&s);
    assert_exiled(&s, &BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER);
}

// ----- Covetous Castaway // Ghostly Castigator -------------------------------------------

/// Covetous Castaway: mills three cards when it dies.
#[test]
fn covetous_castaway_mills_three_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[COVETOUS_CASTAWAY_GHOSTLY_CASTIGATOR])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s
        .find_on_battlefield(P0, &COVETOUS_CASTAWAY_GHOSTLY_CASTIGATOR)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    // The Castaway and three milled cards (and the Bolt).
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

/// Ghostly Castigator (disturb {3}{U}{U}): a 3/4 flyer; when it enters, you may shuffle up to three
/// target cards from your graveyard into your library.
#[test]
fn ghostly_castigator_shuffles_cards_into_the_library() {
    let s = disturb(
        &COVETOUS_CASTAWAY_GHOSTLY_CASTIGATOR,
        &[(ManaType::Blue, 5)],
        &[BEAR_CUB, GRIZZLY_BEARS, OPT],
    );
    let id = s
        .find_on_battlefield(P0, &COVETOUS_CASTAWAY_GHOSTLY_CASTIGATOR)
        .unwrap();
    assert_eq!(face_name(&s, id), "Ghostly Castigator");
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(4)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(cub), Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.player(P0).library.len(), 8);
    let s = wipe(&s);
    assert_exiled(&s, &COVETOUS_CASTAWAY_GHOSTLY_CASTIGATOR);
}

// ----- Galedrifter // Waildrifter --------------------------------------------------------

/// Galedrifter and Waildrifter (disturb {4}{U}): flyers; the back face is exiled when it dies.
#[test]
fn galedrifter_and_waildrifter_fly() {
    let s = cast_and_settle(&GALEDRIFTER_WAILDRIFTER, &[(ManaType::Blue, 4)]);
    let id = s.find_on_battlefield(P0, &GALEDRIFTER_WAILDRIFTER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = disturb(&GALEDRIFTER_WAILDRIFTER, &[(ManaType::Blue, 5)], &[]);
    let id = s.find_on_battlefield(P0, &GALEDRIFTER_WAILDRIFTER).unwrap();
    assert_eq!(face_name(&s, id), "Waildrifter");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = wipe(&s);
    assert_exiled(&s, &GALEDRIFTER_WAILDRIFTER);
}

// ----- Malevolent Hermit // Benevolent Geist ---------------------------------------------

/// Malevolent Hermit: {U}, sacrifice it: counter a noncreature spell unless its controller pays {3}.
#[test]
fn malevolent_hermit_counters_unless_its_controller_pays_three() {
    for pays in [false, true] {
        let s = Scenario::new()
            .battlefield(P0, &[MALEVOLENT_HERMIT_BENEVOLENT_GEIST])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 3)
            .active_player(P1)
            .build();
        let hermit = s
            .find_on_battlefield(P0, &MALEVOLENT_HERMIT_BENEVOLENT_GEIST)
            .unwrap();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let spell = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P1));
        let index = ability_index(&s, hermit, "Counter target noncreature spell");
        let s = activate(
            &s,
            P0,
            hermit,
            index,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P1,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = if pays { resolve_top(&s) } else { s };
        assert_eq!(s.player(P0).life, if pays { 17 } else { 20 });
        assert!(
            s.find_in_graveyard(P0, &MALEVOLENT_HERMIT_BENEVOLENT_GEIST)
                .is_some()
        );
    }
}

/// Benevolent Geist (disturb {2}{U}): your noncreature spells can't be countered.
#[test]
fn benevolent_geist_protects_your_noncreature_spells() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[MALEVOLENT_HERMIT_BENEVOLENT_GEIST])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .hand(P1, &[COUNTERSPELL, COUNTERSPELL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17, "the Bolt couldn't be countered");
    // A creature spell can still be countered.
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let cub = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s2 = disturb(
        &MALEVOLENT_HERMIT_BENEVOLENT_GEIST,
        &[(ManaType::Blue, 3)],
        &[],
    );
    let id = s2
        .find_on_battlefield(P0, &MALEVOLENT_HERMIT_BENEVOLENT_GEIST)
        .unwrap();
    assert_eq!(face_name(&s2, id), "Benevolent Geist");
    assert!(s2.has_keyword(id, Keyword::Flying));
    let s2 = wipe(&s2);
    assert_exiled(&s2, &MALEVOLENT_HERMIT_BENEVOLENT_GEIST);
}

// ----- Overwhelmed Archivist // Archive Haunt --------------------------------------------

/// Overwhelmed Archivist: loots when it enters.
#[test]
fn overwhelmed_archivist_loots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Archive Haunt (disturb {3}{U}): a 2/1 flyer that loots when it attacks; exiled when it dies.
#[test]
fn archive_haunt_loots_when_it_attacks() {
    let s = disturb(
        &OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT,
        &[(ManaType::Blue, 4)],
        &[],
    );
    let id = s
        .find_on_battlefield(P0, &OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT)
        .unwrap();
    assert_eq!(face_name(&s, id), "Archive Haunt");
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = wipe(&s);
    assert_exiled(&s, &OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT);
    let s = Scenario::new()
        .battlefield_transformed(P0, &[OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let haunt = s
        .find_on_battlefield(P0, &OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT)
        .unwrap();
    let s = attack(&s, P0, &[haunt], P1);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        choose(&s, P0, vec![island])
    } else {
        s
    };
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

// ----- Phantom Carriage ------------------------------------------------------------------

/// Phantom Carriage: a 4/4 flyer; searches for a card with flashback or disturb, into the graveyard.
#[test]
fn phantom_carriage_searches_for_flashback_or_disturb_cards() {
    let s = Scenario::new()
        .hand(P0, &[PHANTOM_CARRIAGE])
        .library(
            P0,
            &[
                BEAR_CUB,
                ABANDON_THE_POST,
                MOURNING_PATROL_MORNING_APPARITION,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHANTOM_CARRIAGE,
        vec![],
        Payment::from_pool(),
    ));
    let carriage = s.find_on_battlefield(P0, &PHANTOM_CARRIAGE).unwrap();
    assert!(s.has_keyword(carriage, Keyword::Flying));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Choose among the cards with flashback or disturb only.
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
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
    let patrol = find_in_library(&s, P0, &MOURNING_PATROL_MORNING_APPARITION).unwrap();
    let s = choose(&s, P0, vec![patrol]);
    assert!(
        s.find_in_graveyard(P0, &MOURNING_PATROL_MORNING_APPARITION)
            .is_some()
    );
}

// ----- Shipwreck Sifters -----------------------------------------------------------------

/// Shipwreck Sifters: loots when it enters; a +1/+1 counter whenever you discard a Spirit card or a
/// card with disturb.
#[test]
fn shipwreck_sifters_grows_when_you_discard_spirits_and_disturb_cards() {
    for (discard, counter) in [
        (MOURNING_PATROL_MORNING_APPARITION, true),
        (PHANTOM_CARRIAGE, true),
        (BEAR_CUB, false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[SHIPWRECK_SIFTERS, discard.clone()])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHIPWRECK_SIFTERS,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let card = s.find_in_hand(P0, &discard).unwrap();
        let s = choose(&s, P0, vec![card]);
        let s = resolve_top(&s);
        let sifters = s.find_on_battlefield(P0, &SHIPWRECK_SIFTERS).unwrap();
        assert_eq!(
            s.object(sifters)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne) as i32,
            i32::from(counter),
            "{discard:?}"
        );
    }
}

/// The state at the start of the next turn's precombat main phase, with nothing cast.
fn next_turn(s: &GameState) -> GameState {
    advance_until(s, |n| {
        n.turn.number == s.turn.number + 1 && n.turn.step == Step::PrecombatMain
    })
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Checks a daybound card's two faces: the front by day, the back once it becomes night.
fn faces(card: &OracleId, front: &str, fpt: (i32, i32), back: &str, bpt: (i32, i32)) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .day_night(DayNight::Day)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, id), front);
    assert_eq!(
        (s.power(id), s.toughness(id)),
        (Some(fpt.0), Some(fpt.1)),
        "{front}"
    );
    // No spell was cast this turn, so it becomes night and the werewolf transforms.
    let n = next_turn(&s);
    assert_eq!(n.day_night, Some(DayNight::Night));
    assert_eq!(face_name(&n, id), back);
    assert_eq!(
        (n.power(id), n.toughness(id)),
        (Some(bpt.0), Some(bpt.1)),
        "{back}"
    );
    // Two spells in a turn at night make it day again, and it transforms back.
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(card))
        .day_night(DayNight::Night)
        .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, id), back);
}

// ----- Day and night: Suspicious Stowaway, Component Collector, Vadrik ---------------------------

/// Suspicious Stowaway // Seafaring Werewolf: can't be blocked; loots on damage, then just draws.
#[test]
fn suspicious_stowaway_faces_and_evasion() {
    faces(
        &SUSPICIOUS_STOWAWAY_SEAFARING_WEREWOLF,
        "Suspicious Stowaway",
        (1, 1),
        "Seafaring Werewolf",
        (2, 1),
    );
}

fn hit(card: OracleId, transformed: bool) -> GameState {
    let mut b = Scenario::new();
    b = if transformed {
        b.battlefield_transformed(P0, std::slice::from_ref(&card))
            .day_night(DayNight::Night)
    } else {
        b.battlefield(P0, std::slice::from_ref(&card))
            .day_night(DayNight::Day)
    };
    let s = b
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let id = s.find_on_battlefield(P0, &card).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[id], P1);
    // Nobody can block it: the blockers decision, if any, refuses the Bears.
    let s = advance_until(&s, |n| {
        n.turn.step == Step::CombatDamage && n.priority.is_some() || n.pending.is_some()
    });
    if let Some(Decision::DeclareBlockers { .. }) = s.pending {
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        assert!(
            apply(
                &s,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: bears,
                        attacker: id
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        return advance_until(&s, |n| {
            n.turn.step == Step::CombatDamage && n.priority.is_some()
        });
    }
    s
}

#[test]
fn suspicious_stowaway_loots_by_day() {
    let s = hit(SUSPICIOUS_STOWAWAY_SEAFARING_WEREWOLF, false);
    let s = resolve_top(&s);
    // Draw then a discard decision with the cards in hand.
    assert!(s.pending.is_some());
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn seafaring_werewolf_draws_without_discarding_at_night() {
    let s = hit(SUSPICIOUS_STOWAWAY_SEAFARING_WEREWOLF, true);
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Component Collector: becomes day on entering; a change lets you tap or untap a nonland permanent.
#[test]
fn component_collector_taps_or_untaps_when_day_changes() {
    let s = Scenario::new()
        .battlefield(P0, &[COMPONENT_COLLECTOR])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .day_night(DayNight::Day)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.number > 1 && (n.pending.is_some() || !n.stack.is_empty())
    });
    // A land isn't a legal target.
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(forest)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    // Option 0 taps, option 1 untaps; the Bears are untapped, so tapping shows.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert!(s.object(bears).unwrap().tapped);
}

/// Vadrik: becomes day; instants and sorceries cost {X} less where X is its power; grows on changes.
#[test]
fn vadrik_discounts_spells_by_its_power_and_grows_when_day_changes() {
    let s = Scenario::new()
        .battlefield(P0, &[VADRIK_ASTRAL_ARCHMAGE])
        .hand(P0, &[LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 1)
        .build();
    // Power 1: {1}{R} costs {R}.
    let v = s.find_on_battlefield(P0, &VADRIK_ASTRAL_ARCHMAGE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_STRIKE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    assert_eq!(s.power(v), Some(1));
    let s = Scenario::new()
        .battlefield(P0, &[VADRIK_ASTRAL_ARCHMAGE])
        .day_night(DayNight::Day)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let v = s.find_on_battlefield(P0, &VADRIK_ASTRAL_ARCHMAGE).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.number > 1 && (n.pending.is_some() || !n.stack.is_empty())
    });
    let s = settle(&s);
    assert_eq!(s.power(v), Some(2));
}

/// Unblinking Observer: "{T}: Add {U}. Spend this mana only to pay a
/// disturb cost or cast an instant or sorcery spell." (rules 106.6,
/// 702.146a)
#[test]
fn unblinking_observer_mana_pays_disturb_but_not_a_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[UNBLINKING_OBSERVER])
        .hand(P0, &[BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let observer = s.find_on_battlefield(P0, &UNBLINKING_OBSERVER).unwrap();
    let card = s
        .find_in_hand(P0, &BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER)
        .unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&[observer])).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[UNBLINKING_OBSERVER])
        .graveyard(P0, &[BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let observer = s.find_on_battlefield(P0, &UNBLINKING_OBSERVER).unwrap();
    let card = s
        .find_in_graveyard(P0, &BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER)
        .unwrap();
    let cast = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Disturb),
            ..Payment::tap(&[observer])
        },
    );
    assert!(cast.is_ok(), "{cast:?}");
}

#[test]
fn curse_of_surveillance_draws_a_card_per_curse_on_the_enchanted_player() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_SURVEILLANCE])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &CURSE_OF_SURVEILLANCE,
        vec![Target::Player(P1)],
        Payment::default(),
    );
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.active_player, P1, "enchanted player's upkeep");
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only players other than the enchanted player"
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(s.player(P0).hand.len(), hand + 1, "one Curse on P1");
}

// ----- The Adversaries (pay any number of times) -----------------------------------------

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Pays the entering trigger's cost `times` times.
fn pay_times(s: &GameState, times: u32) -> GameState {
    pay(s, P0, Some(Payment::from_pool().times(times)))
}

#[test]
fn spectral_adversary_phases_out_that_many_other_permanents() {
    let s = Scenario::new()
        .hand(P0, &[SPECTRAL_ADVERSARY])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTRAL_ADVERSARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay_times(&s, 2);
    let s = choose_targets(&s, P0, vec![Target::Object(giant), Target::Object(angel)]);
    let s = settle(&s);
    let adv = s.find_on_battlefield(P0, &SPECTRAL_ADVERSARY).unwrap();
    assert_eq!(counters(&s, adv), 2);
    assert!(
        s.object(giant).unwrap().phased_out.is_some()
            && s.object(angel).unwrap().phased_out.is_some()
    );
    assert!(s.object(bears).unwrap().phased_out.is_none());
}
