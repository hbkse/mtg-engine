//! Strixhaven: School of Mages (STX): multicolored cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn drain_m(mut s: GameState, p: PlayerId, target: Option<Target>) -> GameState {
    loop {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, p, target.into_iter().collect());
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            return s;
        }
    }
}

// ----- Extus, Oriq Overlord // Awaken the Blood Avatar -----------------------------------

#[test]
fn extus_returns_a_nonlegendary_creature_card_when_you_cast_an_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &[GRIZZLY_BEARS, BLEX_VEXING_PEST_SEARCH_FOR_BLEX])
        .mana(P0, ManaType::Red, 1)
        .build();
    let extus = s
        .find_on_battlefield(P0, &EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR)
        .unwrap();
    assert!(s.has_keyword(extus, Keyword::DoubleStrike));
    let blex = s
        .find_in_graveyard(P0, &BLEX_VEXING_PEST_SEARCH_FOR_BLEX)
        .unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The legendary card is no legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(blex)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = drain_m(s, P0, Some(Target::Object(bears)));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P0, &BLEX_VEXING_PEST_SEARCH_FOR_BLEX)
            .is_some()
    );
}

#[test]
fn awaken_the_blood_avatar_makes_an_avatar_and_the_opponent_sacrifices() {
    let s = Scenario::new()
        .hand(P0, &[EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 7)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = if s.pending.is_some() {
        let candidates = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) => candidates.clone(),
            other => panic!("{other:?}"),
        };
        choose(&s, P1, candidates)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let avatar = s.find_on_battlefield_named(P0, "Avatar Token").unwrap();
    assert_eq!((s.power(avatar), s.toughness(avatar)), (Some(3), Some(6)));
    assert!(s.has_keyword(avatar, Keyword::Haste));
}

#[test]
fn awaken_the_blood_avatar_costs_two_less_for_each_creature_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // {6}{B}{R} costs eight; two sacrifices make it four.
    let cast = |sacrifices: &[ObjectId]| {
        try_cast_back_face(
            &s,
            P0,
            &EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR,
            vec![],
            Payment {
                additional: sacrifices
                    .iter()
                    .map(|id| AdditionalCost::Sacrifice(*id))
                    .collect(),
                ..Payment::from_pool()
            },
        )
    };
    assert!(cast(&[bears]).is_err());
    let s2 = cast(&[bears, cub]).unwrap();
    assert!(s2.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s2.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Practical Research to Spirit Summoning -----

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Casts Lightning Bolt at the opponent's face with `P0`'s pool, leaving the
/// spell and whatever it triggered on the stack.
fn bolt(s: &GameState) -> GameState {
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
}

fn finish(mut s: GameState) -> GameState {
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn two_modes(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

// ----- Practical Research ----------------------------------------------------------------

#[test]
fn practical_research_discards_one_instant_or_two_cards() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PRACTICAL_RESEARCH])
            .library(
                P0,
                &[LIGHTNING_BOLT, FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS],
            )
            .mana(P0, ManaType::Blue, 4)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRACTICAL_RESEARCH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 4);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    // Discarding the instant is enough.
    let one = choose(&s, P0, vec![bolt]);
    assert_eq!(one.player(P0).hand.len(), 3);
    assert!(one.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    // Declining it means discarding two cards.
    let two = choose(&s, P0, vec![]);
    let cards: Vec<ObjectId> = two.player(P0).hand.iter().copied().take(2).collect();
    let two = choose(&two, P0, cards);
    assert_eq!(two.player(P0).hand.len(), 2);
}

// ----- Prismari Apprentice ---------------------------------------------------------------

#[test]
fn prismari_apprentice_can_t_be_blocked_after_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[PRISMARI_APPRENTICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let apprentice = s.find_on_battlefield(P0, &PRISMARI_APPRENTICE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = finish(bolt(&s));
    assert_eq!(plus(&s, apprentice), 0, "Bolt has mana value 1");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[apprentice], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: apprentice,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

#[test]
fn prismari_apprentice_grows_for_a_big_spell() {
    let s = Scenario::new()
        .hand(P0, &[PRACTICAL_RESEARCH])
        .battlefield(P0, &[PRISMARI_APPRENTICE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let apprentice = s.find_on_battlefield(P0, &PRISMARI_APPRENTICE).unwrap();
    let s = cast(&s, P0, &PRACTICAL_RESEARCH, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(plus(&s, apprentice), 1, "mana value 5");
}

// ----- Prismari Command ------------------------------------------------------------------

#[test]
fn prismari_command_chooses_two_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PRISMARI_COMMAND])
            .battlefield(P1, &[ORNITHOPTER])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    // Damage and a Treasure.
    let s = build();
    let s = resolve_top(
        &two_modes(
            &s,
            &PRISMARI_COMMAND,
            vec![Target::Player(P1), Target::Player(P0)],
            vec![0, 2],
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(count(&s, P0, "Treasure Token"), 1);
    // Loot two and destroy an artifact.
    let s = build();
    let orni = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(
        &two_modes(
            &s,
            &PRISMARI_COMMAND,
            vec![Target::Player(P0), Target::Object(orni)],
            vec![1, 3],
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    // Two cards drawn, both discarded.
    assert_eq!(s.player(P0).hand.len(), 0);
    // One mode alone is refused.
    let s = build();
    assert!(two_modes(&s, &PRISMARI_COMMAND, vec![Target::Player(P1)], vec![0]).is_err());
}

// ----- Prismari Pledgemage ---------------------------------------------------------------

#[test]
fn prismari_pledgemage_attacks_after_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[PRISMARI_PLEDGEMAGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pledge = s.find_on_battlefield(P0, &PRISMARI_PLEDGEMAGE).unwrap();
    assert!(s.has_keyword(pledge, Keyword::Defender));
    let go = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let refused = go(&s);
    assert!(
        apply(
            &refused,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: pledge,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = finish(bolt(&s));
    let s = go(&s);
    let s = attack(&s, P0, &[pledge], P1);
    assert!(s.object(pledge).unwrap().tapped);
}

// ----- Quandrix Apprentice ---------------------------------------------------------------

#[test]
fn quandrix_apprentice_takes_a_land_from_the_top_three() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[QUANDRIX_APPRENTICE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = resolve_top(&bolt(&s));
    // Only a land among the top three is a candidate (the Island is fourth).
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

// ----- Quandrix Cultivator and Pledgemage ------------------------------------------------

#[test]
fn quandrix_cultivator_fetches_a_forest_or_island() {
    let s = Scenario::new()
        .hand(P0, &[QUANDRIX_CULTIVATOR])
        .library(P0, &[SWAMP, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &QUANDRIX_CULTIVATOR,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![swamp]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![island]);
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(!s.object(land).unwrap().tapped);
}

#[test]
fn quandrix_pledgemage_grows_with_each_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[QUANDRIX_PLEDGEMAGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pledge = s.find_on_battlefield(P0, &QUANDRIX_PLEDGEMAGE).unwrap();
    let s = finish(bolt(&s));
    assert_eq!(pt(&s, pledge), (Some(3), Some(3)));
}

// ----- Quintorius, Field Historian -------------------------------------------------------

#[test]
fn quintorius_makes_spirits_when_cards_leave_your_graveyard_and_pumps_them() {
    let s = Scenario::new()
        .hand(P0, &[RETURNED_PASTCALLER])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[QUINTORIUS_FIELD_HISTORIAN])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let quintorius = s
        .find_on_battlefield(P0, &QUINTORIUS_FIELD_HISTORIAN)
        .unwrap();
    assert_eq!(pt(&s, quintorius), (Some(2), Some(4)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETURNED_PASTCALLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = finish(s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!(pt(&s, spirit), (Some(4), Some(2)), "3/2 and +1/+0");
    let caller = s.find_on_battlefield(P0, &RETURNED_PASTCALLER).unwrap();
    assert_eq!(pt(&s, caller), (Some(5), Some(2)), "a Spirit too");
    assert_eq!(pt(&s, quintorius), (Some(2), Some(4)));
}

// ----- Radiant Scrollwielder -------------------------------------------------------------

#[test]
fn radiant_scrollwielder_gives_your_spells_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[RADIANT_SCROLLWIELDER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = finish(bolt(&s));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn radiant_scrollwielder_recasts_a_random_instant_from_exile_at_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[RADIANT_SCROLLWIELDER])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = finish(s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = finish(s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23, "lifelink");
    // Exiled instead of going to the graveyard.
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
}

// ----- Reconstruct History ---------------------------------------------------------------

#[test]
fn reconstruct_history_returns_one_card_of_each_type_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[RECONSTRUCT_HISTORY])
        .graveyard(
            P0,
            &[
                ORNITHOPTER,
                PACIFISM,
                LIGHTNING_BOLT,
                DIVINATION,
                AJANI_SLEEPER_AGENT,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let id = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    let targets = vec![
        id(&ORNITHOPTER),
        id(&PACIFISM),
        id(&LIGHTNING_BOLT),
        id(&DIVINATION),
        id(&AJANI_SLEEPER_AGENT),
    ];
    // A creature card is no legal target for any slot.
    let mut bad = targets.clone();
    bad[0] = id(&GRIZZLY_BEARS);
    assert!(try_cast(&s, P0, &RECONSTRUCT_HISTORY, bad, Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECONSTRUCT_HISTORY,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 5);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let spell = exiled(&s, &RECONSTRUCT_HISTORY);
    assert!(s.object(spell).is_some());
}

#[test]
fn reconstruct_history_takes_up_to_one_of_each() {
    let s = Scenario::new()
        .hand(P0, &[RECONSTRUCT_HISTORY])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECONSTRUCT_HISTORY,
        vec![Target::Unchosen, Target::Unchosen, Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Relic Sloth and Spirit Summoning --------------------------------------------------

#[test]
fn relic_sloth_has_vigilance_and_menace() {
    let s = Scenario::new().battlefield(P0, &[RELIC_SLOTH]).build();
    let sloth = s.find_on_battlefield(P0, &RELIC_SLOTH).unwrap();
    assert!(s.has_keyword(sloth, Keyword::Vigilance));
    assert!(s.has_keyword(sloth, Keyword::Menace));
    assert_eq!(pt(&s, sloth), (Some(4), Some(4)));
}

#[test]
fn spirit_summoning_is_a_lesson_that_makes_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[SPIRIT_SUMMONING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &SPIRIT_SUMMONING).unwrap();
    assert!(
        s.characteristics(card)
            .unwrap()
            .subtypes
            .iter()
            .any(|t| t == "Lesson")
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIRIT_SUMMONING,
        vec![],
        Payment::from_pool(),
    ));
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!(pt(&s, spirit), (Some(3), Some(2)));
}

// ----- Returned Pastcaller ---------------------------------------------------------------

#[test]
fn returned_pastcaller_returns_a_spirit_instant_or_sorcery() {
    let build = || {
        Scenario::new()
            .hand(P0, &[RETURNED_PASTCALLER])
            .graveyard(
                P0,
                &[
                    RETURNED_PASTCALLER,
                    DIVINATION,
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                ],
            )
            .mana(P0, ManaType::Red, 5)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let spirit = s.find_in_graveyard(P0, &RETURNED_PASTCALLER).unwrap();
    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETURNED_PASTCALLER,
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
    for pick in [spirit, divination] {
        let t = choose_targets(&s, P0, vec![Target::Object(pick)]);
        let t = finish(t);
        assert_eq!(t.player(P0).hand.len(), 1);
    }
}

// ----- Rip Apart -------------------------------------------------------------------------

#[test]
fn rip_apart_burns_a_creature_or_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[RIP_APART])
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let orni = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let burn = resolve_top(&cast_mode(
        &s,
        P0,
        &RIP_APART,
        vec![Target::Object(giant)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(burn.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let destroy = resolve_top(&cast_mode(
        &s,
        P0,
        &RIP_APART,
        vec![Target::Object(orni)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(destroy.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    // A creature that isn't an artifact is no target of the second mode.
    assert!(try_cast_mode_rip(&s, vec![Target::Object(giant)], 1).is_err());
}

fn try_cast_mode_rip(
    s: &GameState,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &RIP_APART).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(mode)
            .build(),
        &ApplyFlags::NONE,
    )
}

// ----- Rise of Extus ---------------------------------------------------------------------

#[test]
fn rise_of_extus_exiles_a_creature_and_a_spell_card_then_learns() {
    let s = Scenario::new()
        .hand(P0, &[RISE_OF_EXTUS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .sideboard(P0, &[ENVIRONMENTAL_SCIENCES])
        .mana(P0, ManaType::White, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    // The second target must be an instant or sorcery card.
    assert!(
        try_cast(
            &s,
            P0,
            &RISE_OF_EXTUS,
            vec![Target::Object(giant), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RISE_OF_EXTUS,
        vec![Target::Object(giant), Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &ENVIRONMENTAL_SCIENCES).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Rootha, Mercurial Artist ----------------------------------------------------------

#[test]
fn rootha_returns_to_hand_to_copy_a_spell_you_control() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[ROOTHA_MERCURIAL_ARTIST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let rootha = s.find_on_battlefield(P0, &ROOTHA_MERCURIAL_ARTIST).unwrap();
    let s = bolt(&s);
    let bolt = spell_at(&s, 0);
    let i = ability_index(&s, rootha, "Copy target");
    let s = activate(
        &s,
        P0,
        rootha,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    // The copy may get new targets: keep the opponent.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = finish(s);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_in_hand(P0, &ROOTHA_MERCURIAL_ARTIST).is_some());
}

// ----- Rushed Rebirth --------------------------------------------------------------------

#[test]
fn rushed_rebirth_fetches_a_cheaper_creature_when_the_target_dies() {
    let build = || {
        Scenario::new()
            .hand(P0, &[RUSHED_REBIRTH, LIGHTNING_BOLT])
            .battlefield(P0, &[HILL_GIANT])
            .library(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUSHED_REBIRTH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = finish(s);
    // The Giant (mana value 4) dies: Serra Angel (5) is too expensive.
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(back).unwrap().tapped);
}

#[test]
fn rushed_rebirth_does_nothing_if_the_creature_survives() {
    let s = Scenario::new()
        .hand(P0, &[RUSHED_REBIRTH])
        .battlefield(P0, &[HILL_GIANT])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUSHED_REBIRTH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.pending.is_none());
}

// ----- Shadewing Laureate ----------------------------------------------------------------

#[test]
fn shadewing_laureate_puts_a_counter_when_another_flier_dies() {
    for (dying, counters) in [(ORNITHOPTER, 1), (GRIZZLY_BEARS, 0)] {
        let s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &[SHADEWING_LAUREATE, dying.clone()])
            .mana(P0, ManaType::Red, 1)
            .build();
        let laureate = s.find_on_battlefield(P0, &SHADEWING_LAUREATE).unwrap();
        assert!(s.has_keyword(laureate, Keyword::Flying));
        let victim = s.find_on_battlefield(P0, &dying).unwrap();
        let mut s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(victim)],
            Payment::from_pool(),
        ));
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Object(laureate)]);
        }
        let s = finish(s);
        assert_eq!(plus(&s, laureate), counters, "{dying}");
    }
}

#[test]
fn shadewing_laureate_ignores_its_own_death() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SHADEWING_LAUREATE, ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let laureate = s.find_on_battlefield(P0, &SHADEWING_LAUREATE).unwrap();
    let orni = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(laureate)],
        Payment::from_pool(),
    )));
    assert_eq!(plus(&s, orni), 0);
}

// ----- Silverquill cards -----------------------------------------------------------------

#[test]
fn silverquill_apprentice_pumps_a_creature_on_magecraft() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SILVERQUILL_APPRENTICE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = bolt(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = finish(s);
    assert_eq!(s.power(bears), Some(3));
}

#[test]
fn silverquill_command_chooses_two_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SILVERQUILL_COMMAND])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P0, &[BEAR_CUB, HILL_GIANT])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 3)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let big = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    // The Giant card has mana value 4: no legal target for the reanimation.
    assert!(
        two_modes(
            &s,
            &SILVERQUILL_COMMAND,
            vec![Target::Object(bears), Target::Object(big)],
            vec![0, 1]
        )
        .is_err()
    );
    let s = resolve_top(
        &two_modes(
            &s,
            &SILVERQUILL_COMMAND,
            vec![Target::Object(bears), Target::Object(cub)],
            vec![0, 1],
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());

    // Draw and lose 1, and the opponent sacrifices.
    let s = build();
    let s = resolve_top(
        &two_modes(
            &s,
            &SILVERQUILL_COMMAND,
            vec![Target::Player(P0), Target::Player(P1)],
            vec![2, 3],
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn silverquill_pledgemage_chooses_flying_or_lifelink() {
    for (option_index, flying) in [(0, true), (1, false)] {
        let s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &[SILVERQUILL_PLEDGEMAGE])
            .mana(P0, ManaType::Red, 1)
            .build();
        let pledge = s.find_on_battlefield(P0, &SILVERQUILL_PLEDGEMAGE).unwrap();
        let s = resolve_top(&bolt(&s));
        let s = option(&s, P0, option_index);
        assert_eq!(s.has_keyword(pledge, Keyword::Flying), flying);
        assert_eq!(s.has_keyword(pledge, Keyword::Lifelink), !flying);
    }
}

#[test]
fn silverquill_silencer_punishes_casting_the_chosen_name() {
    let build = || {
        let s = Scenario::new()
            .hand(P0, &[SILVERQUILL_SILENCER])
            .hand(P1, &[LIGHTNING_BOLT, SHOCK])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P1, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SILVERQUILL_SILENCER,
            vec![],
            Payment::from_pool(),
        ));
        let s = name(&s, P0, "Lightning Bolt");
        act(&s, GameAction::pass(P0))
    };
    // A different spell is fine.
    let s = build();
    let other = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(other.stack.len(), 1);
    // The chosen name costs the caster 3 life and draws a card for you.
    let s = build();
    let hit = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let hit = finish(hit);
    assert_eq!(hit.player(P1).life, 17);
    assert_eq!(hit.player(P0).hand.len(), 1);
}

// ----- Spectacle Mage --------------------------------------------------------------------

#[test]
fn spectacle_mage_discounts_big_instants_and_sorceries() {
    let s = Scenario::new()
        .hand(P0, &[PRACTICAL_RESEARCH, LIGHTNING_BOLT])
        .battlefield(P0, &[SPECTACLE_MAGE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = s.find_on_battlefield(P0, &SPECTACLE_MAGE).unwrap();
    assert!(s.has_keyword(mage, Keyword::Flying));
    // {3}{U}{R} costs {2}{U}{R}.
    let s = cast(&s, P0, &PRACTICAL_RESEARCH, vec![], Payment::from_pool());
    assert!(s.player(P0).mana_pool.is_empty());
    // A one-mana spell gets no discount (no change to its colored cost anyway).
    let s = Scenario::new()
        .hand(P0, &[PRACTICAL_RESEARCH])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&s, P0, &PRACTICAL_RESEARCH, vec![], Payment::from_pool()).is_err());
}

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn inkling() -> CardDefinition {
    cards::token(&cards::token_ids::INKLING_2_1_WHITE_BLACK).unwrap()
}

fn counters_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne) as i32
}

// ----- Aether Helix ----------------------------------------------------------------------

/// Aether Helix: returns any permanent, and a permanent card from your own graveyard.
#[test]
fn aether_helix_returns_a_permanent_and_a_permanent_card_from_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[AETHER_HELIX])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    for bad in [bolt, angel] {
        assert!(
            try_cast(
                &s,
                P0,
                &AETHER_HELIX,
                vec![Target::Object(cub), Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "a permanent card in your graveyard"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &AETHER_HELIX,
        vec![Target::Object(cub), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Beledros Witherbloom --------------------------------------------------------------

/// Beledros Witherbloom: a Pest at the beginning of each upkeep, its controller's or not.
#[test]
fn beledros_witherbloom_makes_a_pest_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[BELEDROS_WITHERBLOOM])
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // The opponent's upkeep.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.priority.is_some() && !s.stack.is_empty()
    });
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Pest Token").len(), 1);
    // Its controller's own.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep
            && s.turn.active_player == P0
            && s.priority.is_some()
            && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Pest Token").len(), 2);
    assert!(named(&s, P1, "Pest Token").is_empty());
}

/// Beledros Witherbloom: paying 10 life untaps all your lands, once each turn.
#[test]
fn beledros_witherbloom_untaps_lands_for_ten_life_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BELEDROS_WITHERBLOOM])
        .battlefield_tapped(P0, &[FOREST, SWAMP])
        .battlefield_tapped(P1, &[ISLAND])
        .build();
    let dragon = s.find_on_battlefield(P0, &BELEDROS_WITHERBLOOM).unwrap();
    let index = ability_index(&s, dragon, "Untap all lands");
    let s = resolve_top(&activate(&s, P0, dragon, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 10);
    for land in [FOREST, SWAMP] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(!s.object(id).unwrap().tapped);
    }
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped, "only your lands");
    assert!(activate(&s, P0, dragon, index, vec![], Payment::default()).is_err());
}

// ----- Biomathematician ------------------------------------------------------------------

/// Biomathematician: makes a Fractal, then a counter on each Fractal you control.
#[test]
fn biomathematician_puts_a_counter_on_each_fractal_you_control() {
    let s = Scenario::new()
        .hand(P0, &[BIOMATHEMATICIAN, BIOMATHEMATICIAN])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BIOMATHEMATICIAN,
        vec![],
        Payment::from_pool(),
    )));
    let first = named(&s, P0, "Fractal Token")[0];
    assert_eq!(counters_on(&s, first), 1);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BIOMATHEMATICIAN,
        vec![],
        Payment::from_pool(),
    )));
    let fractals = named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 2);
    let mut counters: Vec<i32> = fractals.iter().map(|f| counters_on(&s, *f)).collect();
    counters.sort();
    assert_eq!(counters, vec![1, 2]);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(counters_on(&s, cub), 0);
}

// ----- Blade Historian -------------------------------------------------------------------

/// Blade Historian: attacking creatures you control have double strike; others don't.
#[test]
fn blade_historian_gives_attackers_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADE_HISTORIAN, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(cub, Keyword::DoubleStrike));
    let s = attack(&s, P0, &[cub], P1);
    assert!(s.has_keyword(cub, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(!s.has_keyword(theirs, Keyword::DoubleStrike));
}

// ----- Blood Researcher ------------------------------------------------------------------

/// Blood Researcher: a +1/+1 counter each time you gain life, not when the opponent does.
#[test]
fn blood_researcher_grows_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_RESEARCHER])
        .hand(P0, &[ANGELS_MERCY])
        .hand(P1, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::White, 4)
        .build();
    let researcher = s.find_on_battlefield(P0, &BLOOD_RESEARCHER).unwrap();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(counters_on(&s, researcher), 1);
    assert_eq!(s.power(researcher), Some(3));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(counters_on(&s, researcher), 1, "the opponent's life gain");
}

// ----- Blot Out the Sky ------------------------------------------------------------------

/// Blot Out the Sky: X tapped Inklings; with X of 6 or more, noncreature nonland permanents die.
#[test]
fn blot_out_the_sky_makes_tapped_inklings_and_destroys_noncreature_permanents_at_six() {
    for (x, destroyed) in [(2u32, false), (5, false), (6, true)] {
        let s = Scenario::new()
            .hand(P0, &[BLOT_OUT_THE_SKY])
            .battlefield(P0, &[BEAR_CUB, FOREST])
            .battlefield(P1, &[GOLDEN_EGG])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, x)
            .build();
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &BLOT_OUT_THE_SKY,
            vec![],
            x,
            Payment::from_pool(),
        ));
        let inklings = named(&s, P0, "Inkling Token");
        assert_eq!(inklings.len() as u32, x);
        for i in &inklings {
            assert!(s.object(*i).unwrap().tapped);
            assert!(s.has_keyword(*i, Keyword::Flying));
        }
        assert_eq!(
            s.find_on_battlefield(P1, &GOLDEN_EGG).is_none(),
            destroyed,
            "X = {x}"
        );
        assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
        assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    }
}

// ----- Body of Research ------------------------------------------------------------------

/// Body of Research: a Fractal with a counter for each card in your library.
#[test]
fn body_of_research_counts_the_cards_in_your_library() {
    let s = Scenario::new()
        .hand(P0, &[BODY_OF_RESEARCH])
        .unknown_library(P0, 7)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BODY_OF_RESEARCH,
        vec![],
        Payment::from_pool(),
    ));
    let fractal = named(&s, P0, "Fractal Token")[0];
    assert_eq!(s.power(fractal), Some(7));
    assert_eq!(s.toughness(fractal), Some(7));
}

// ----- Closing Statement -----------------------------------------------------------------

/// Closing Statement: destroys a creature you don't control and puts a counter on yours.
#[test]
fn closing_statement_destroys_and_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[CLOSING_STATEMENT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CLOSING_STATEMENT,
            vec![Target::Object(mine), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you don't control"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &CLOSING_STATEMENT,
            vec![Target::Object(theirs), Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let with = resolve_top(&cast(
        &s,
        P0,
        &CLOSING_STATEMENT,
        vec![Target::Object(theirs), Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert!(with.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(counters_on(&with, mine), 1);
    let without = resolve_top(&cast(
        &s,
        P0,
        &CLOSING_STATEMENT,
        vec![Target::Object(theirs), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(without.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(counters_on(&without, mine), 0);
}

/// Closing Statement: costs {2} less during your own end step, not in your main phase or theirs.
#[test]
fn closing_statement_costs_two_less_in_your_end_step() {
    for (step, active, cheap) in [
        (Step::End, P0, true),
        (Step::PrecombatMain, P0, false),
        (Step::End, P1, false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[CLOSING_STATEMENT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1)
            .active_player(active)
            .step(step)
            .build();
        let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let result = try_cast(
            &s,
            P0,
            &CLOSING_STATEMENT,
            vec![Target::Object(theirs), Target::Unchosen],
            Payment::from_pool(),
        );
        assert_eq!(result.is_ok(), cheap, "{step:?} on {active:?}'s turn");
    }
}

// ----- Cram Session ----------------------------------------------------------------------

/// Cram Session: gain 4 life, then learn (a Lesson from outside the game).
#[test]
fn cram_session_gains_four_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[CRAM_SESSION])
        .sideboard(P0, &[ELEMENTAL_SUMMONING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRAM_SESSION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 24);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &ELEMENTAL_SUMMONING).is_some());
}

/// Cram Session: a hybrid cost, paid with green as well; learning may rummage instead.
#[test]
fn cram_session_can_rummage_instead() {
    let s = Scenario::new()
        .hand(P0, &[CRAM_SESSION, BEAR_CUB])
        .library(P0, &[ISLAND])
        .sideboard(P0, &[ELEMENTAL_SUMMONING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRAM_SESSION, vec![], Payment::from_pool()));
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &ELEMENTAL_SUMMONING).is_none());
}

// ----- Creative Outburst -----------------------------------------------------------------

/// Creative Outburst: 5 damage to any target, then one of the top five cards into your hand.
#[test]
fn creative_outburst_deals_five_and_digs() {
    let s = Scenario::new()
        .hand(P0, &[CREATIVE_OUTBURST])
        .library(
            P0,
            &[
                ISLAND,
                FOREST,
                SERRA_ANGEL,
                MOUNTAIN,
                BEAR_CUB,
                SWAMP,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CREATIVE_OUTBURST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
    // The other four from the top went to the bottom.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(SWAMP));
}

/// Creative Outburst: {U/R}{U/R}, discard it from your hand: a Treasure.
#[test]
fn creative_outburst_discards_for_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[CREATIVE_OUTBURST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &CREATIVE_OUTBURST).unwrap();
    let index = ability_index(&s, card, "Discard this card");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &CREATIVE_OUTBURST).is_some());
    assert_eq!(named(&s, P0, "Treasure Token").len(), 1);
}

// ----- Culling Ritual --------------------------------------------------------------------

/// Culling Ritual: destroys nonland permanents with mana value 2 or less and adds that much mana.
#[test]
fn culling_ritual_destroys_cheap_nonland_permanents_and_adds_mana() {
    let s = Scenario::new()
        .hand(P0, &[CULLING_RITUAL])
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL, FOREST, FOREST],
        )
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CULLING_RITUAL, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 2);
    // Three permanents destroyed: three mana, each {B} or {G} (chosen one
    // at a time).
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

// ----- Culmination of Studies ------------------------------------------------------------

/// Culmination of Studies: exiles the top X; Treasures for lands, cards for blue, damage for red.
#[test]
fn culmination_of_studies_counts_what_it_exiled() {
    let s = Scenario::new()
        .hand(P0, &[CULMINATION_OF_STUDIES])
        .library(P0, &[FOREST, OPT, SHOCK, MOUNTAIN, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CULMINATION_OF_STUDIES,
        vec![],
        4,
        Payment::from_pool(),
    ));
    assert_eq!(
        named(&s, P0, "Treasure Token").len(),
        2,
        "Forest and Mountain"
    );
    assert_eq!(s.player(P1).life, 19, "Shock is red");
    assert!(
        s.find_in_hand(P0, &ISLAND).is_some(),
        "Opt is blue: one card"
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.exile.len(), 4);
}

// ----- Daemogoth Titan -------------------------------------------------------------------

/// Daemogoth Titan: sacrifice a creature whenever it attacks.
#[test]
fn daemogoth_titan_sacrifices_a_creature_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[DAEMOGOTH_TITAN, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let titan = s.find_on_battlefield(P0, &DAEMOGOTH_TITAN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[titan], P1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &DAEMOGOTH_TITAN).is_some());
}

/// Daemogoth Titan: and when it blocks (its controller may have to sacrifice the Titan).
#[test]
fn daemogoth_titan_sacrifices_a_creature_when_it_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[DAEMOGOTH_TITAN])
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let titan = s.find_on_battlefield(P0, &DAEMOGOTH_TITAN).unwrap();
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, titan, cub);
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P0, &DAEMOGOTH_TITAN).is_some(),
        "the only creature it could sacrifice"
    );
}

// ----- Daemogoth Woe-Eater ---------------------------------------------------------------

fn woe_eater_upkeep(others: &[OracleId]) -> GameState {
    let mut mine = vec![DAEMOGOTH_WOE_EATER];
    mine.extend_from_slice(others);
    let s = Scenario::new()
        .battlefield(P0, &mine)
        .hand(P1, &[ISLAND, FOREST])
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    resolve_top(&s)
}

/// Daemogoth Woe-Eater: sacrifices another creature at your upkeep and stays.
#[test]
fn daemogoth_woe_eater_sacrifices_another_creature() {
    let s = woe_eater_upkeep(&[BEAR_CUB]);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_on_battlefield(P0, &DAEMOGOTH_WOE_EATER).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 2, "no discard");
}

/// Daemogoth Woe-Eater: sacrificing itself makes each opponent discard, you draw and gain 2.
#[test]
fn daemogoth_woe_eater_pays_off_when_sacrificed() {
    let s = woe_eater_upkeep(&[]);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![island])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &DAEMOGOTH_WOE_EATER).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Decisive Denial -------------------------------------------------------------------

/// Decisive Denial, first mode: your creature fights one you don't control.
#[test]
fn decisive_denial_fights() {
    let s = Scenario::new()
        .hand(P0, &[DECISIVE_DENIAL])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    for targets in [
        vec![Target::Object(cub), Target::Object(cub)],
        vec![Target::Object(angel), Target::Object(angel)],
    ] {
        assert!(try_cast(&s, P0, &DECISIVE_DENIAL, targets, Payment::from_pool()).is_err());
    }
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DECISIVE_DENIAL,
        vec![Target::Object(angel), Target::Object(cub)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

fn denial_vs_bolt() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[DECISIVE_DENIAL])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 3)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment {
            // Only the red.
            ..Payment::from_pool()
        },
    );
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    cast_mode(
        &s,
        P0,
        &DECISIVE_DENIAL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
        Some(1),
    )
}

/// Decisive Denial, second mode: counters a noncreature spell unless its controller pays {3}.
#[test]
fn decisive_denial_counters_unless_its_controller_pays_three() {
    let s = resolve_top(&denial_vs_bolt());
    let s = pay(&s, P1, None);
    assert_eq!(s.player(P0).life, 20, "countered");
    let s = resolve_top(&denial_vs_bolt());
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17, "paid, so the Bolt resolved");
}

// ----- Dina, Soul Steeper ----------------------------------------------------------------

/// Dina, Soul Steeper: each opponent loses 1 life whenever you gain life.
#[test]
fn dina_drains_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[DINA_SOUL_STEEPER])
        .hand(P0, &[ANGELS_MERCY])
        .hand(P1, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 27, "the opponent's life gain");
}

/// Dina, Soul Steeper: sacrifice another creature for +X/+0, X its power.
#[test]
fn dina_sacrifices_another_creature_for_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[DINA_SOUL_STEEPER, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let dina = s.find_on_battlefield(P0, &DINA_SOUL_STEEPER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, dina, "Sacrifice another creature");
    let with = |sacrifice| Payment {
        additional: vec![AdditionalCost::Sacrifice(sacrifice)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, dina, index, vec![], with(dina)).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, dina, index, vec![], with(angel)).unwrap());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!((s.power(dina), s.toughness(dina)), (Some(5), Some(3)));
}

// ----- Double Major ----------------------------------------------------------------------

/// Double Major: copies a creature spell you control, and the copy isn't legendary.
#[test]
fn double_major_copies_a_creature_spell_without_legendary() {
    let s = Scenario::new()
        .hand(P0, &[DINA_SOUL_STEEPER, DOUBLE_MAJOR, OPT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    // An instant or sorcery isn't a creature spell.
    let opt = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt_spell = opt.stack[0].source_object();
    assert!(
        try_cast(
            &opt,
            P0,
            &DOUBLE_MAJOR,
            vec![Target::Object(opt_spell)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(&s, P0, &DINA_SOUL_STEEPER, vec![], Payment::from_pool());
    let dina_spell = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &DOUBLE_MAJOR,
        vec![Target::Object(dina_spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let dinas = named(&s, P0, "Dina, Soul Steeper");
    assert_eq!(dinas.len(), 2, "the legend rule doesn't apply to the copy");
    let legendary = dinas
        .iter()
        .filter(|d| {
            s.characteristics(**d)
                .unwrap()
                .supertypes
                .contains(&Supertype::Legendary)
        })
        .count();
    assert_eq!(legendary, 1);
}

// ----- Dramatic Finale -------------------------------------------------------------------

/// Dramatic Finale: creature tokens you control get +1/+1, yours only.
#[test]
fn dramatic_finale_pumps_your_creature_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAMATIC_FINALE, BEAR_CUB])
        .permanent(P0, inkling())
        .permanent(P1, inkling())
        .build();
    let mine = named(&s, P0, "Inkling Token")[0];
    let theirs = named(&s, P1, "Inkling Token")[0];
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(1)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(2), Some(2)));
}

/// Dramatic Finale: nontoken creatures dying make an Inkling, once each turn; tokens dying don't.
#[test]
fn dramatic_finale_makes_an_inkling_once_each_turn() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[DRAMATIC_FINALE, BEAR_CUB, GRIZZLY_BEARS])
        .permanent(P0, inkling())
        .mana(P0, ManaType::Red, 3)
        .build();
    let token_id = named(&s, P0, "Inkling Token")[0];
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let kill = |s: &GameState, target: ObjectId| {
        let mut s = cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    // A token dying, or an opponent's creature, doesn't trigger it.
    let s = kill(&s, token_id);
    assert!(s.stack.is_empty());
    assert_eq!(named(&s, P0, "Inkling Token").len(), 0);
    let s = kill(&s, cub);
    assert_eq!(named(&s, P0, "Inkling Token").len(), 1);
    // The second nontoken creature to die this turn doesn't make another.
    let s = kill(&s, bears);
    assert_eq!(named(&s, P0, "Inkling Token").len(), 1);
}

// ----- Elemental Expressionist -----------------------------------------------------------

/// Elemental Expressionist: the chosen creature is exiled instead of leaving, making an Elemental.
#[test]
fn elemental_expressionist_exiles_and_makes_an_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[ELEMENTAL_EXPRESSIONIST, BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[OPT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    // Opt resolves: scry 1, then draw.
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    let s = keep_all(&s);
    // The chosen creature is exiled instead of dying. Casting the Bolt
    // is magecraft again: a second instance of each ability on it.
    let expressionist = s.find_on_battlefield(P0, &ELEMENTAL_EXPRESSIONIST).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert_eq!(s.exile.len(), 1);
    // Each instance of the granted ability triggers separately.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(named(&s, P0, "Elemental Token").len(), 2);
    // Another creature dies as usual.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(expressionist)]);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(named(&s, P0, "Elemental Token").len(), 2);
}

// ----- Elemental Masterpiece -------------------------------------------------------------

/// Elemental Masterpiece: two 4/4 Elementals.
#[test]
fn elemental_masterpiece_makes_two_elementals() {
    let s = Scenario::new()
        .hand(P0, &[ELEMENTAL_MASTERPIECE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELEMENTAL_MASTERPIECE,
        vec![],
        Payment::from_pool(),
    ));
    let elementals = named(&s, P0, "Elemental Token");
    assert_eq!(elementals.len(), 2);
    assert_eq!(s.power(elementals[0]), Some(4));
}

/// Elemental Masterpiece: {U/R}{U/R}, discard it: a Treasure.
#[test]
fn elemental_masterpiece_discards_for_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[ELEMENTAL_MASTERPIECE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &ELEMENTAL_MASTERPIECE).unwrap();
    let index = ability_index(&s, card, "Discard this card");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Treasure Token").len(), 1);
    assert!(s.find_in_graveyard(P0, &ELEMENTAL_MASTERPIECE).is_some());
}

// ----- Elemental Summoning ---------------------------------------------------------------

/// Elemental Summoning: a Lesson that makes a 4/4 Elemental.
#[test]
fn elemental_summoning_makes_an_elemental() {
    let s = Scenario::new()
        .hand(P0, &[ELEMENTAL_SUMMONING])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_hand(P0, &ELEMENTAL_SUMMONING).unwrap();
    assert!(s.characteristics(card).unwrap().has_subtype("Lesson"));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELEMENTAL_SUMMONING,
        vec![],
        Payment::from_pool(),
    ));
    let elemental = named(&s, P0, "Elemental Token")[0];
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(4), Some(4))
    );
}

// ----- Eureka Moment ---------------------------------------------------------------------

/// Eureka Moment: draw two, then you may put a land card from your hand onto the battlefield.
#[test]
fn eureka_moment_draws_and_may_put_a_land_onto_the_battlefield() {
    for put in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[EUREKA_MOMENT, BEAR_CUB])
            .library(P0, &[FOREST, SWAMP, ISLAND])
            .mana(P0, ManaType::Green, 3)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &EUREKA_MOMENT, vec![], Payment::from_pool()));
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
        // Only land cards are offered.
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
        let s = choose(&s, P0, if put { vec![forest] } else { vec![] });
        assert_eq!(s.find_on_battlefield(P0, &FOREST).is_some(), put);
        assert_eq!(s.find_in_hand(P0, &FOREST).is_some(), !put);
        assert!(s.find_in_hand(P0, &SWAMP).is_some());
    }
}

// ----- Spiteful Squad --------------------------------------------------------------------

/// Spiteful Squad: enters with two +1/+1 counters, has deathtouch.
#[test]
fn spiteful_squad_enters_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[SPITEFUL_SQUAD])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPITEFUL_SQUAD, vec![], Payment::from_pool()));
    let squad = s.find_on_battlefield(P0, &SPITEFUL_SQUAD).unwrap();
    assert_eq!(counters_on(&s, squad), 2);
    assert_eq!((s.power(squad), s.toughness(squad)), (Some(2), Some(2)));
    assert!(s.has_keyword(squad, Keyword::Deathtouch));
}

/// Spiteful Squad: dying puts its counters on target creature you control.
#[test]
fn spiteful_squad_passes_its_counters_on_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITEFUL_SQUAD, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &SPITEFUL_SQUAD, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let squad = s.find_on_battlefield(P0, &SPITEFUL_SQUAD).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(squad)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Its controller's creature, not the opponent's.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SPITEFUL_SQUAD).is_some());
    assert_eq!(counters_on(&s, cub), 2);
}

// ----- Square Up -------------------------------------------------------------------------

/// Square Up: base power and toughness 4/4, counters still apply.
#[test]
fn square_up_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .hand(P0, &[SQUARE_UP])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SQUARE_UP,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
}

// ----- Stonebound Mentor -----------------------------------------------------------------

/// Stonebound Mentor: scry 1 when cards leave your graveyard, not the opponent's.
#[test]
fn stonebound_mentor_scries_when_cards_leave_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[AETHER_HELIX])
        .battlefield(P0, &[STONEBOUND_MENTOR])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &AETHER_HELIX,
        vec![Target::Object(cub), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

// ----- Tanazir Quandrix ------------------------------------------------------------------

/// Tanazir Quandrix: doubles the +1/+1 counters on target creature you control.
#[test]
fn tanazir_quandrix_doubles_counters_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[TANAZIR_QUANDRIX])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TANAZIR_QUANDRIX,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!(counters_on(&s, cub), 6);
}

/// Tanazir Quandrix: attacking, you may make the other creatures' base power and
/// toughness equal to its own until end of turn.
#[test]
fn tanazir_quandrix_may_copy_its_size_to_other_creatures() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[TANAZIR_QUANDRIX, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .step(Step::DeclareAttackers)
            .build();
        let tanazir = s.find_on_battlefield(P0, &TANAZIR_QUANDRIX).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P0, &[tanazir], P1);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        let expected = if yes { (4, 4) } else { (2, 2) };
        assert_eq!(
            (s.power(cub), s.toughness(cub)),
            (Some(expected.0), Some(expected.1))
        );
        assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
    }
}

// ----- Tend the Pests --------------------------------------------------------------------

/// Tend the Pests: sacrifice a creature, then X Pests where X is its power.
#[test]
fn tend_the_pests_makes_pests_equal_to_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .hand(P0, &[TEND_THE_PESTS])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &TEND_THE_PESTS, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(&s, P0, &TEND_THE_PESTS, vec![], sac(cub)).is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast(&s, P0, &TEND_THE_PESTS, vec![], sac(angel)));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(named(&s, P0, "Pest Token").len(), 4);
}

// ----- Thrilling Discovery ---------------------------------------------------------------

/// Thrilling Discovery: gain 2, then you may discard two cards to draw three.
#[test]
fn thrilling_discovery_may_discard_two_to_draw_three() {
    for discard in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[THRILLING_DISCOVERY, BEAR_CUB, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &THRILLING_DISCOVERY,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, 22);
        let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let s = choose(&s, P0, if discard { vec![cub, bears] } else { vec![] });
        assert_eq!(s.player(P0).hand.len(), if discard { 3 } else { 2 });
    }
}

/// Thrilling Discovery: with fewer than two cards you can't discard, so you draw nothing.
#[test]
fn thrilling_discovery_needs_two_cards_to_discard() {
    let s = Scenario::new()
        .hand(P0, &[THRILLING_DISCOVERY, BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRILLING_DISCOVERY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Vanishing Verse -------------------------------------------------------------------

/// Vanishing Verse: exiles a monocolored permanent only.
#[test]
fn vanishing_verse_exiles_a_monocolored_permanent() {
    let s = Scenario::new()
        .hand(P0, &[VANISHING_VERSE])
        .battlefield(P1, &[BEAR_CUB, DINA_SOUL_STEEPER, EXCAVATED_WALL, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let dina = s.find_on_battlefield(P1, &DINA_SOUL_STEEPER).unwrap();
    let wall = s.find_on_battlefield(P1, &EXCAVATED_WALL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    for bad in [dina, wall, forest] {
        assert!(
            try_cast(
                &s,
                P0,
                &VANISHING_VERSE,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "multicolored and colorless permanents are not monocolored"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &VANISHING_VERSE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.exile.len(), 1);
}

// ----- Velomachus Lorehold ---------------------------------------------------------------

fn velomachus(top: &[OracleId], then_attack: bool) -> GameState {
    let mut library = top.to_vec();
    library.extend_from_slice(&[ISLAND, SWAMP, PLAINS]);
    let s = Scenario::new()
        .battlefield(P0, &[VELOMACHUS_LOREHOLD])
        .library(P0, &library)
        .step(Step::DeclareAttackers)
        .build();
    let velomachus = s.find_on_battlefield(P0, &VELOMACHUS_LOREHOLD).unwrap();
    if then_attack {
        resolve_top(&attack(&s, P0, &[velomachus], P1))
    } else {
        s
    }
}

/// Velomachus Lorehold: casts an instant or sorcery with mana value up to its power for free;
/// the rest of the top seven go to the bottom.
#[test]
fn velomachus_lorehold_casts_a_spell_from_the_top_seven_for_free() {
    let top = [
        BODY_OF_RESEARCH,
        FOREST,
        DIVINATION,
        MOUNTAIN,
        BEAR_CUB,
        SERRA_ANGEL,
        GRIZZLY_BEARS,
    ];
    let s = velomachus(&top, true);
    // Body of Research (mana value 6) can't be cast: Divination is the only
    // candidate, offered at once.
    let divination = find_in_library(&s, P0, &DIVINATION).unwrap();
    let s = cast_from(&s, P0, divination, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "Divination was cast");
    let s = resolve_top(&s);
    // The cards drawn are the ones that were under the top seven.
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).library.len(), 6 + 1);
}

/// Velomachus Lorehold: declining to cast puts all seven on the bottom.
#[test]
fn velomachus_lorehold_may_decline_to_cast() {
    let top = [
        DIVINATION,
        FOREST,
        MOUNTAIN,
        BEAR_CUB,
        SERRA_ANGEL,
        GRIZZLY_BEARS,
        LLANOWAR_ELVES,
    ];
    let s = velomachus(&top, true);
    let s = option(&s, P0, 0);
    assert!(s.stack.is_empty());
    let first = s.player(P0).library[0];
    assert_eq!(s.object(first).unwrap().card.oracle_id, Some(ISLAND));
    assert_eq!(s.player(P0).library.len(), 10);
    assert!(s.find_in_hand(P0, &DIVINATION).is_none());
}

/// Velomachus Lorehold: nothing castable, or declining: all seven go to the bottom.
#[test]
fn velomachus_lorehold_puts_the_rest_on_the_bottom() {
    let top = [
        BODY_OF_RESEARCH,
        FOREST,
        MOUNTAIN,
        BEAR_CUB,
        SERRA_ANGEL,
        GRIZZLY_BEARS,
        LLANOWAR_ELVES,
    ];
    let s = velomachus(&top, true);
    assert!(s.pending.is_none(), "no card to choose");
    assert!(s.stack.is_empty());
    let first = s.player(P0).library[0];
    assert_eq!(s.object(first).unwrap().card.oracle_id, Some(ISLAND));
    assert_eq!(s.player(P0).library.len(), 10);
}

// ----- Witherbloom Apprentice / Pledgemage -----------------------------------------------

/// Witherbloom Apprentice: magecraft drain 1; a creature spell doesn't trigger it.
#[test]
fn witherbloom_apprentice_drains_on_magecraft() {
    let s = Scenario::new()
        .battlefield(P0, &[WITHERBLOOM_APPRENTICE])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(s.stack.len() == 1, "no trigger for a creature spell");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16, "3 damage and 1 drained");
    assert_eq!(s.player(P0).life, 21);
}

/// Witherbloom Pledgemage: magecraft gain 1 life.
#[test]
fn witherbloom_pledgemage_gains_life_on_magecraft() {
    let s = Scenario::new()
        .battlefield(P0, &[WITHERBLOOM_PLEDGEMAGE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Witherbloom Command ---------------------------------------------------------------

fn command(
    modes: Vec<usize>,
    targets: Vec<Target>,
    s: &GameState,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &WITHERBLOOM_COMMAND).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .modes(modes)
            .targets(targets)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Witherbloom Command: mill three then return a land card; and drain 2.
#[test]
fn witherbloom_command_mills_returns_a_land_and_drains() {
    let s = Scenario::new()
        .hand(P0, &[WITHERBLOOM_COMMAND])
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = command(vec![0, 3], vec![Target::Player(P0), Target::Player(P1)], &s).unwrap();
    let s = resolve_top(&s);
    // Three milled lands: choose which one returns.
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Witherbloom Command: destroys a noncreature nonland permanent with mana value 2 or less,
/// and gives -3/-1.
#[test]
fn witherbloom_command_destroys_a_cheap_permanent_and_shrinks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[WITHERBLOOM_COMMAND])
        .battlefield(P1, &[GOLDEN_EGG, LETTER_OF_ACCEPTANCE, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let egg = s.find_on_battlefield(P1, &GOLDEN_EGG).unwrap();
    let letter = s.find_on_battlefield(P1, &LETTER_OF_ACCEPTANCE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    for bad in [letter, cub, forest] {
        assert!(
            command(
                vec![1, 2],
                vec![Target::Object(bad), Target::Object(cub)],
                &s
            )
            .is_err(),
            "mana value 2 or less, noncreature and nonland"
        );
    }
    let s = resolve_top(
        &command(
            vec![1, 2],
            vec![Target::Object(egg), Target::Object(cub)],
            &s,
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GOLDEN_EGG).is_some());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(-1), Some(1)));
}

// ----- Zimone, Quandrix Prodigy ----------------------------------------------------------

/// Zimone, Quandrix Prodigy: puts a land from your hand onto the battlefield tapped.
#[test]
fn zimone_quandrix_prodigy_puts_a_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ZIMONE_QUANDRIX_PRODIGY])
        .hand(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let zimone = s.find_on_battlefield(P0, &ZIMONE_QUANDRIX_PRODIGY).unwrap();
    let index = ability_index(&s, zimone, "put a land card");
    let s = resolve_top(&activate(&s, P0, zimone, index, vec![], Payment::from_pool()).unwrap());
    let in_hand = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![in_hand]);
    let forest = s.find_on_battlefield(P0, &FOREST).expect("a land came in");
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Zimone, Quandrix Prodigy: draw one card, or two with eight or more lands.
#[test]
fn zimone_quandrix_prodigy_draws_two_with_eight_lands() {
    for (lands, drawn) in [(7usize, 1usize), (8, 2)] {
        let mut battlefield = vec![ZIMONE_QUANDRIX_PRODIGY];
        battlefield.extend(std::iter::repeat_n(FOREST, lands));
        let s = Scenario::new()
            .battlefield(P0, &battlefield)
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let zimone = s.find_on_battlefield(P0, &ZIMONE_QUANDRIX_PRODIGY).unwrap();
        let index = ability_index(&s, zimone, "Draw a card");
        let s =
            resolve_top(&activate(&s, P0, zimone, index, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).hand.len(), drawn, "{lands} lands");
    }
}

// ----- Harness Infinity ------------------------------------------------------------------

/// Harness Infinity: the hand and graveyard trade places; it's exiled, not
/// put in the graveyard or the hand.
#[test]
fn harness_infinity_exchanges_hand_and_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[HARNESS_INFINITY, FOREST])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARNESS_INFINITY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(HARNESS_INFINITY))
    );
}

// ----- Maelstrom Muse --------------------------------------------------------------------

/// "{3}{R}: deal 3 damage to target player" (an instant).
fn test_blast() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-blast"), "Test Blast", "{3}{R}")
        .spell(vec![TargetSpec::player()], Effect::damage(3, 0))
}

/// Maelstrom Muse attacks: the next instant costs {2} less (its power):
/// {1}{R} for the first, the full {3}{R} for the next (rule 118.7a: only
/// generic mana is reduced).
#[test]
fn maelstrom_muse_makes_the_next_instant_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[MAELSTROM_MUSE])
        .card_in_hand(P0, test_blast())
        .card_in_hand(P0, test_blast())
        .mana(P0, ManaType::Red, 2)
        .step(Step::DeclareAttackers)
        .build();
    let muse = s.find_on_battlefield(P0, &MAELSTROM_MUSE).unwrap();
    assert!(s.has_keyword(muse, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[muse], P1));
    let blasts = s.player(P0).hand.clone();
    let blast_at = |s: &GameState, blast: ObjectId| {
        apply(
            s,
            GameAction::cast(P0, blast)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_top(&blast_at(&s, blasts[0]).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    assert!(blast_at(&s, blasts[1]).is_err(), "only the next spell");
}

// ----- Shadrix Silverquill ---------------------------------------------------------------

fn shadrix_at_combat() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SHADRIX_SILVERQUILL, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .step(Step::PrecombatMain)
        .build();
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    })
}

/// Shadrix Silverquill: two modes, each for a different player: the
/// opponent gets an Inkling, P0's creatures get +1/+1 counters.
#[test]
fn shadrix_silverquill_gives_two_modes_to_different_players() {
    let s = shadrix_at_combat();
    let s = option(&option(&s, P0, 0), P0, 2);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1), Target::Player(P1)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "each mode targets a different player"
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Player(P0)]);
    let s = resolve_top(&s);
    let inkling = s
        .permanents()
        .find(|o| o.card.name == "Inkling Token")
        .expect("an Inkling");
    assert_eq!(inkling.controller, P1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    let shadrix = s.find_on_battlefield(P0, &SHADRIX_SILVERQUILL).unwrap();
    assert_eq!(s.power(shadrix), Some(3));
    assert!(s.has_keyword(shadrix, Keyword::DoubleStrike));
}

/// Shadrix Silverquill: the draw-and-lose mode, or no mode at all.
#[test]
fn shadrix_silverquill_may_choose_none() {
    let s = shadrix_at_combat();
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        unreachable!()
    };
    let none = option(&s, P0, choose_none.unwrap());
    assert!(none.stack.is_empty());
    let s = option(&option(&s, P0, 1), P0, 0);
    // The modes in printed order: the Inkling's player, then the drawer.
    let s = choose_targets(&s, P0, vec![Target::Player(P0), Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Inkling Token" && o.controller == P0)
    );
}

// ----- Flamescroll Celebrant // Revel in Silence -----------------------------------------

/// Flamescroll Celebrant: an opponent activating a non-mana ability takes 1
/// damage; {1}{R} gives it +2/+0.
#[test]
fn flamescroll_celebrant_punishes_activations_and_pumps() {
    let pinger = CardDefinition::artifact(OracleId::new("test-dial"), "Test Dial", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE])
        .permanent(P1, pinger)
        .build();
    let dial = s.find_on_battlefield_named(P1, "Test Dial").unwrap();
    let s = activate(&s, P1, dial, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the Celebrant triggers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);

    let s = Scenario::new()
        .battlefield(P0, &[FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let celebrant = s
        .find_on_battlefield(P0, &FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, celebrant, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(celebrant), Some(4));
}

/// Revel in Silence: this turn the opponent can't cast spells or activate
/// planeswalkers' loyalty abilities; it's exiled.
#[test]
fn revel_in_silence_silences_the_opponent_this_turn() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Test",
        3,
    )
    .with_ability(Ability::loyalty(1, vec![], Effect::gain_life(1)));
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE])
        .mana(P0, ManaType::White, 2)
        .permanent(P1, walker)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let card = s
        .find_in_hand(P0, &FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE)
        .unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .back_face(true)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.exile.iter().any(|id| {
        s.object(*id).unwrap().card.oracle_id == Some(FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE)
    }));
    assert_eq!(s.priority, Some(P1));
    let walker = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
    assert!(activate(&s, P1, walker, 0, vec![], Payment::from_pool()).is_err());
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P1, bolt)
                .targets(vec![Target::Player(P0)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Hofri Ghostforge ------------------------------------------------------------------

/// Hofri Ghostforge: a dying creature is exiled and comes back as a Spirit
/// token copy (3/3 with trample and haste under Hofri); when the token
/// leaves, the exiled card goes to the graveyard.
#[test]
fn hofri_ghostforge_turns_the_dead_into_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[HOFRI_GHOSTFORGE, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none(), "exiled");
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Grizzly Bears")
        .expect("a Spirit copy")
        .id;
    assert!(s.characteristics(token).unwrap().has_subtype("Spirit"));
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(3)));
    assert!(s.has_keyword(token, Keyword::Trample));
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // A token dying doesn't trigger it.
    assert!(s.permanents().all(|o| !o.card.is_token));
}

// ----- Quandrix Command ------------------------------------------------------------------

/// Quandrix Command: bounce a creature and have the opponent shuffle two
/// cards from their graveyard (only theirs) into their library.
#[test]
fn quandrix_command_bounces_and_shuffles_graveyard_cards_back() {
    let s = Scenario::new()
        .hand(P0, &[QUANDRIX_COMMAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST, ISLAND])
        .graveyard(P0, &[SWAMP])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &QUANDRIX_COMMAND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let island = s.find_in_graveyard(P1, &ISLAND).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let cast = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![0, 3])
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast(vec![
            Target::Object(bears),
            Target::Player(P1),
            Target::Object(swamp)
        ])
        .is_err()
    );
    let s = resolve_top(
        &cast(vec![
            Target::Object(bears),
            Target::Player(P1),
            Target::Object(forest),
            Target::Object(island),
        ])
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Quandrix Command: two +1/+1 counters and a countered artifact spell.
#[test]
fn quandrix_command_counters_an_artifact_and_grows_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[QUANDRIX_COMMAND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P1,
            CardDefinition::artifact(OracleId::new("test-rock"), "Test Rock", "{0}"),
        )
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .active_player(P1)
        .build();
    let rock = s.find_in_hand_named(P1, "Test Rock").unwrap();
    let s = act(&s, GameAction::cast(P1, rock).build());
    let s = act(&s, GameAction::pass(P1));
    let spell = s.stack[0].source_object();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &QUANDRIX_COMMAND).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![1, 2])
            .targets(vec![Target::Object(spell), Target::Object(bears)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.stack.is_empty(), "countered");
    assert_eq!(s.power(bears), Some(4));
}

// ----- Venerable Warsinger ---------------------------------------------------------------

/// Venerable Warsinger: 3 combat damage to a player lets P0 return a
/// creature card with mana value 3 or less (not 5) from the graveyard.
#[test]
fn venerable_warsinger_returns_a_creature_with_mana_value_up_to_its_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[VENERABLE_WARSINGER])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let singer = s.find_on_battlefield(P0, &VENERABLE_WARSINGER).unwrap();
    assert!(s.has_keyword(singer, Keyword::Vigilance));
    assert!(s.has_keyword(singer, Keyword::Trample));
    let s = attack(&s, P0, &[singer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
    });
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Killian, Ink Duelist --------------------------------------------------------------

/// Killian: a {2}{R} spell targeting a creature costs {R}; aimed at a
/// player it pays in full.
#[test]
fn killian_makes_creature_targeting_spells_cheaper() {
    let blast = CardDefinition::instant(OracleId::new("test-blast"), "Test Blast", "{2}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0));
    let s = Scenario::new()
        .battlefield(P0, &[KILLIAN_INK_DUELIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, blast)
        .mana(P0, ManaType::Red, 1)
        .build();
    let killian = s.find_on_battlefield(P0, &KILLIAN_INK_DUELIST).unwrap();
    assert!(s.has_keyword(killian, Keyword::Lifelink));
    assert!(s.has_keyword(killian, Keyword::Menace));
    let card = s.find_in_hand_named(P0, "Test Blast").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).is_err());
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Kasmina, Enigma Sage --------------------------------------------------------------

fn kasmina_index(s: &GameState, id: ObjectId, loyalty: i32) -> usize {
    queries::abilities(s, id, None)
        .iter()
        .position(|a| {
            a.text
                .as_deref()
                .is_some_and(|t| t.starts_with(if loyalty < 0 { "−8" } else { "+2" }))
        })
        .expect("the ability")
}

/// Kasmina's −8: an instant or sorcery sharing a color with her (green or
/// blue: Giant Growth, not Lightning Bolt), exiled, cast for free.
#[test]
fn kasmina_ultimate_finds_a_spell_sharing_her_color() {
    let s = Scenario::new()
        .battlefield(P0, &[KASMINA_ENIGMA_SAGE, GRIZZLY_BEARS])
        .counters(P0, &KASMINA_ENIGMA_SAGE, CounterKind::Loyalty, 6)
        .library(P0, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .build();
    let kasmina = s.find_on_battlefield(P0, &KASMINA_ENIGMA_SAGE).unwrap();
    let index = kasmina_index(&s, kasmina, -8);
    let s = resolve_top(&activate(&s, P0, kasmina, index, vec![], Payment::from_pool()).unwrap());
    let growth = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(GIANT_GROWTH));
    let bolt = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(LIGHTNING_BOLT));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert!(candidates.contains(&growth.unwrap()));
            assert!(!candidates.contains(&bolt.unwrap()));
        }
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Kasmina lends her loyalty abilities to another planeswalker; its −8
/// shares a color with that planeswalker (red: Lightning Bolt).
#[test]
fn kasminas_lent_ultimate_shares_a_color_with_the_other_planeswalker() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-red-walker"),
        "Test Red Walker",
        "{R}",
        "Test",
        8,
    );
    let s = Scenario::new()
        .battlefield(P0, &[KASMINA_ENIGMA_SAGE])
        .permanent(P0, walker)
        .library(P0, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .build();
    let red = s.find_on_battlefield_named(P0, "Test Red Walker").unwrap();
    let index = kasmina_index(&s, red, -8);
    let s = resolve_top(&activate(&s, P0, red, index, vec![], Payment::from_pool()).unwrap());
    let bolt = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(LIGHTNING_BOLT));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![bolt.unwrap()]),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Kasmina's −X makes a 0/0 Fractal with X +1/+1 counters; +2 scries.
#[test]
fn kasmina_makes_a_fractal_with_x_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[KASMINA_ENIGMA_SAGE])
        .counters(P0, &KASMINA_ENIGMA_SAGE, CounterKind::Loyalty, 2)
        .build();
    let kasmina = s.find_on_battlefield(P0, &KASMINA_ENIGMA_SAGE).unwrap();
    let index = queries::abilities(&s, kasmina, None)
        .iter()
        .position(|a| a.text.as_deref().is_some_and(|t| t.starts_with("−X")))
        .unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, kasmina, index)
            .x(3)
            .payment(Payment::from_pool())
            .build(),
    ));
    let fractal = s
        .permanents()
        .find(|o| o.card.name == "Fractal Token")
        .expect("a Fractal")
        .id;
    assert_eq!(s.power(fractal), Some(3));
}

// ----- Plargg, Dean of Chaos // Augusta, Dean of Order -----------------------------------

/// Plargg: {T}, discard a card: draw a card.
#[test]
fn plargg_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let plargg = s
        .find_on_battlefield(P0, &PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER)
        .unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            plargg,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Plargg: reveal until a nonlegendary nonland card with mana value 3 or
/// less (not Serra Angel); declining to cast it, it goes to the bottom with
/// every other revealed card, below the unrevealed Swamp.
#[test]
fn plargg_reveals_until_a_cheap_spell_and_bottoms_what_isnt_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER])
        .library(P0, &[FOREST, SERRA_ANGEL, DIVINATION, SWAMP])
        .mana(P0, ManaType::Red, 5)
        .build();
    let plargg = s
        .find_on_battlefield(P0, &PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, plargg, 1, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => assert_eq!(s.object(*card).unwrap().card.name, "Divination"),
        other => panic!("expected the offer to cast, got {other:?}"),
    }
    let s = option(&s, P0, 0);
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names[0], "Swamp");
    let mut bottom = names[1..].to_vec();
    bottom.sort();
    assert_eq!(bottom, ["Divination", "Forest", "Serra Angel"]);
}

/// Augusta, Dean of Order: attacking untaps the team, then P0 taps any
/// number; tapped creatures get +1/+0, untapped ones +0/+1.
#[test]
fn augusta_untaps_attackers_and_pumps_by_tapped_state() {
    let s = Scenario::new()
        .hand(P0, &[PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let card = s
        .find_in_hand(P0, &PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER)
        .unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .back_face(true)
            .payment(Payment::from_pool())
            .build(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.toughness(bears), Some(3), "untapped: +0/+1");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, cub], P1);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let s = choose(&s, P0, vec![bears]);
    assert!(s.object(bears).unwrap().tapped);
    assert!(!s.object(cub).unwrap().tapped);
    assert_eq!(s.power(bears), Some(3), "tapped: +1/+0");
    assert_eq!(s.toughness(cub), Some(3), "untapped: +0/+1");
}

/// Double Major on a blitzed creature spell: the token is what the copy
/// became, so it has haste, is sacrificed at the end step and draws a card
/// (702.152b, 707.10).
#[test]
fn double_major_copies_a_blitzed_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MAYHEM_PATROL, DOUBLE_MAJOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let blitz = Payment {
        alternative: Some(AlternativeCost::Blitz),
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &MAYHEM_PATROL, vec![], blitz);
    let spell = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_stack(&play(&s, P0, &DOUBLE_MAJOR, spell));
    let both = s.permanents_controlled_by(P0);
    assert_eq!(both.len(), 2);
    assert!(both.iter().all(|id| s.has_keyword(*id, Keyword::Haste)));
    let s = through_end_step(&s);
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Double Major on a creature spell cast for its sneak cost: the token
/// enters tapped and attacking too (702.190b).
#[test]
fn double_major_copies_a_sneaked_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P0, &[TROPICAL_ISLAND; 2])
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[FOOT_NINJAS, DOUBLE_MAJOR])
        .step(Step::DeclareAttackers)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = advance_until(&attack(&s, P0, &[lions], P1), |s| {
        s.turn.step == Step::DeclareBlockers && s.pending.is_none()
    });
    let sneak = Payment {
        additional: vec![AdditionalCost::Return(lions)],
        alternative: Some(AlternativeCost::Sneak),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS))
    };
    let s = cast(&s, P0, &FOOT_NINJAS, vec![], sneak);
    let spell = vec![Target::Object(spell_at(&s, 0))];
    let green_blue = Payment::tap(&s.find_all_on_battlefield(P0, &TROPICAL_ISLAND));
    let s = resolve_stack(&cast(&s, P0, &DOUBLE_MAJOR, spell, green_blue));
    let ninjas = s.find_all_on_battlefield(P0, &FOOT_NINJAS);
    assert_eq!(ninjas.len(), 2);
    for id in ninjas {
        let o = s.object(id).unwrap();
        assert!(o.tapped);
        assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    }
}
