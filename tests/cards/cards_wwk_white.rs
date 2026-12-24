//! Behaviour tests for the white Worldwake (WWK) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Apex Hawks: multikicker {1}{W}; kicked twice it's a 4/4 flier.
#[test]
fn apex_hawks_grow_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[APEX_HAWKS])
        .mana(P0, ManaType::White, 7)
        .build();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Kicker { times: 2 }];
    let s = resolve_top(&cast(&s, P0, &APEX_HAWKS, vec![], p));
    let hawks = s.find_on_battlefield(P0, &APEX_HAWKS).unwrap();
    assert_eq!(s.power(hawks), Some(4));
    assert!(s.has_keyword(hawks, Keyword::Flying));
    assert!(s.player(P0).mana_pool.total() == 0);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked_payment(times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times }],
        ..Payment::from_pool()
    }
}

/// Answers each pending optional with `yes` when its text contains `key`.
fn answer(s: &GameState, key: &str) -> GameState {
    let mut t = s.clone();
    for _ in 0..8 {
        t = match t.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { text, .. },
                player,
                ..
            }) => {
                let yes = text.as_deref().is_some_and(|x| x.contains(key));
                settle(&option(&t, player, usize::from(yes)))
            }
            None if !t.stack.is_empty() => resolve_top(&t),
            _ => break,
        };
    }
    t
}

/// Equips `equipment` to `creature` by activating its equip ability.
fn equip_to(s: &GameState, equipment: ObjectId, creature: ObjectId) -> GameState {
    let i = ability_index(s, equipment, "Equip");
    settle(
        &activate(
            s,
            P0,
            equipment,
            i,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        )
        .expect("equip is legal"),
    )
}

/// Admonition Angel: landfall exiles a nonland permanent (not itself, not a
/// land); when it leaves, every card it exiled returns under its owner's
/// control.
#[test]
fn admonition_angel_exiles_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[ADMONITION_ANGEL])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[PLAINS, BLAZE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let angel = bf(&s, P0, &ADMONITION_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let forest = bf(&s, P1, &FOREST);
    let t = play_land(&s, P0, &PLAINS);
    // Neither the Angel itself nor a land is a legal target.
    for bad in [angel, forest] {
        assert!(
            apply(
                &t,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let t = choose_targets(&t, P0, vec![Target::Object(giant)]);
    let t = settle(&t);
    let t = settle(&option(&t, P0, 1));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(!exiled_owned_by(&t, P1).is_empty());
    // Kill the Angel: the Giant comes back.
    let t = settle(&cast_x(
        &t,
        P0,
        &BLAZE,
        vec![Target::Object(angel)],
        6,
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &ADMONITION_ANGEL).is_none());
    let back = bf(&t, P1, &HILL_GIANT);
    assert_eq!(t.object(back).unwrap().controller, P1);
    // Declined: nothing exiled.
    let u = play_land(&s, P0, &PLAINS);
    let u = choose_targets(&u, P0, vec![Target::Object(giant)]);
    let u = settle(&option(&settle(&u), P0, 0));
    assert!(u.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Archon of Redemption: flying; whenever it or another creature with flying
/// you control enters you may gain life equal to its power.
#[test]
fn archon_of_redemption_gains_life_for_fliers() {
    let s = Scenario::new()
        .hand(P0, &[ARCHON_OF_REDEMPTION, CLOUDHEATH_DRAKE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &ARCHON_OF_REDEMPTION,
        vec![],
        Payment::from_pool(),
    ));
    let t = settle(&option(&t, P0, 1));
    assert_eq!(t.player(P0).life, 23);
    // Another flier (3 power).
    let t = settle(&cast(
        &t,
        P0,
        &CLOUDHEATH_DRAKE,
        vec![],
        Payment::from_pool(),
    ));
    let t = settle(&option(&t, P0, 1));
    assert_eq!(t.player(P0).life, 26);
    // A ground creature: no trigger.
    let t = settle(&cast(&t, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(t.pending.is_none());
    assert_eq!(t.player(P0).life, 26);
}

/// Fledgling Griffin: landfall gives flying until end of turn.
#[test]
fn fledgling_griffin_flies_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEDGLING_GRIFFIN])
        .hand(P0, &[PLAINS])
        .build();
    let g = bf(&s, P0, &FLEDGLING_GRIFFIN);
    assert!(!s.has_keyword(g, Keyword::Flying));
    let t = settle(&play_land(&s, P0, &PLAINS));
    assert!(t.has_keyword(g, Keyword::Flying));
}

/// Guardian Zendikon: the land is a 2/6 white Wall creature with defender
/// and still a land; when it dies it returns to its owner's hand.
#[test]
fn guardian_zendikon_makes_a_wall_land() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[GUARDIAN_ZENDIKON, BLAZE])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 8)
        .build();
    let plains = bf(&s, P0, &PLAINS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &GUARDIAN_ZENDIKON,
        vec![Target::Object(plains)],
        Payment::from_pool(),
    ));
    let c = t.characteristics(plains).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Wall"));
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!((t.power(plains), t.toughness(plains)), (Some(2), Some(6)));
    assert!(t.has_keyword(plains, Keyword::Defender));
    // Killing it returns the land card to hand.
    let u = settle(&cast_x(
        &t,
        P0,
        &BLAZE,
        vec![Target::Object(plains)],
        6,
        Payment::from_pool(),
    ));
    let u = act(&u, GameAction::pass(P0));
    assert!(u.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(u.find_in_hand(P0, &PLAINS).is_some());
}

/// Hada Freeblade: a 0/1 that gets a +1/+1 counter (may) when it or another
/// Ally enters.
#[test]
fn hada_freeblade_grows() {
    let s = Scenario::new()
        .hand(P0, &[HADA_FREEBLADE])
        .mana(P0, ManaType::White, 1)
        .build();
    let t = settle(&cast(&s, P0, &HADA_FREEBLADE, vec![], Payment::from_pool()));
    let h = bf(&t, P0, &HADA_FREEBLADE);
    assert_eq!((t.power(h), t.toughness(h)), (Some(0), Some(1)));
    let t = settle(&option(&t, P0, 1));
    assert_eq!((t.power(h), t.toughness(h)), (Some(1), Some(2)));
}

/// Iona's Judgment: exile a creature or an enchantment (not a land).
#[test]
fn ionas_judgment_exiles_creatures_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, OOZE_GARDEN, FOREST])
        .hand(P0, &[IONAS_JUDGMENT])
        .mana(P0, ManaType::White, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let garden = bf(&s, P1, &OOZE_GARDEN);
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &IONAS_JUDGMENT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    for target in [giant, garden] {
        let t = resolve_top(&cast(
            &s,
            P0,
            &IONAS_JUDGMENT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(t.object(target).is_none());
        assert!(!exiled_owned_by(&t, P1).is_empty());
    }
}

/// Join the Ranks: two 1/1 white Soldier Ally tokens; each Ally entering
/// triggers Allies, so Hada Freeblade triggers twice.
#[test]
fn join_the_ranks_makes_two_allies() {
    let s = Scenario::new()
        .battlefield(P0, &[HADA_FREEBLADE])
        .hand(P0, &[JOIN_THE_RANKS])
        .mana(P0, ManaType::White, 4)
        .build();
    let hada = bf(&s, P0, &HADA_FREEBLADE);
    let t = resolve_top(&cast(&s, P0, &JOIN_THE_RANKS, vec![], Payment::from_pool()));
    let tokens: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Soldier Ally Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert_eq!(
        (t.power(tokens[0]), t.toughness(tokens[0])),
        (Some(1), Some(1))
    );
    assert!(t.characteristics(tokens[0]).unwrap().has_subtype("Ally"));
    // Two Ally entries: two counters on Hada (both accepted).
    let t = answer(&t, "counter");
    assert_eq!(
        t.object(hada)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Kitesail Apprentice: while equipped it gets +1/+1 and has flying.
#[test]
fn kitesail_apprentice_flies_when_equipped() {
    let s = Scenario::new()
        .battlefield(P0, &[KITESAIL_APPRENTICE, SHORT_SWORD])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let k = bf(&s, P0, &KITESAIL_APPRENTICE);
    let sword = bf(&s, P0, &SHORT_SWORD);
    assert_eq!((s.power(k), s.toughness(k)), (Some(1), Some(1)));
    assert!(!s.has_keyword(k, Keyword::Flying));
    let t = equip_to(&s, sword, k);
    // +1/+1 from the Apprentice's own ability, plus the Sword's +1/+1.
    assert_eq!((t.power(k), t.toughness(k)), (Some(3), Some(3)));
    assert!(t.has_keyword(k, Keyword::Flying));
}

/// Kor Firewalker: protection from red; whenever any player casts a red
/// spell you may gain 1 life.
#[test]
fn kor_firewalker_gains_life_from_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[KOR_FIREWALKER])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let k = bf(&s, P0, &KOR_FIREWALKER);
    // Protection from red: Bolt can't target it.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(k)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    let t = settle(&option(&t, P0, 1));
    assert_eq!(t.player(P0).life, 21);
    // An opponent's red spell counts too (declined this time).
    let s2 = act(&s, GameAction::pass(P0));
    let t = cast(
        &s2,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    let t = settle(&option(&t, P0, 0));
    assert_eq!(t.player(P0).life, 17);
}

/// Lightkeeper of Emeria: flying; gain 2 life for each time it was kicked.
#[test]
fn lightkeeper_of_emeria_gains_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTKEEPER_OF_EMERIA])
        .mana(P0, ManaType::White, 7)
        .build();
    for (times, gained) in [(0u32, 0), (1, 2), (3, 6)] {
        let t = settle(&cast(
            &s,
            P0,
            &LIGHTKEEPER_OF_EMERIA,
            vec![],
            kicked_payment(times),
        ));
        assert_eq!(t.player(P0).life, 20 + gained, "kicked {times}");
        let l = bf(&t, P0, &LIGHTKEEPER_OF_EMERIA);
        assert!(t.has_keyword(l, Keyword::Flying));
    }
}

/// Loam Lion: +1/+2 as long as you control a Forest (just once, and only
/// yours).
#[test]
fn loam_lion_needs_a_forest() {
    let size = |mine: &[OracleId], theirs: &[OracleId]| {
        let mut all = vec![LOAM_LION];
        all.extend_from_slice(mine);
        let s = Scenario::new()
            .battlefield(P0, &all)
            .battlefield(P1, theirs)
            .build();
        let l = bf(&s, P0, &LOAM_LION);
        (s.power(l), s.toughness(l))
    };
    assert_eq!(size(&[], &[]), (Some(1), Some(1)));
    assert_eq!(size(&[FOREST], &[]), (Some(2), Some(3)));
    assert_eq!(size(&[FOREST, FOREST], &[]), (Some(2), Some(3)));
    assert_eq!(size(&[PLAINS], &[FOREST]), (Some(1), Some(1)));
}

/// Marsh Threader: swampwalk.
#[test]
fn marsh_threader_has_swampwalk() {
    let run = |theirs: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MARSH_THREADER])
            .battlefield(P1, &[GRIZZLY_BEARS, theirs])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let a = bf(&s, P0, &MARSH_THREADER);
        let b = bf(&s, P1, &GRIZZLY_BEARS);
        let t = advance_until(&attack(&s, P0, &[a], P1), |s| {
            s.turn.step == Step::DeclareBlockers
        });
        try_declare_blocks(&t, P1, &[(b, a)]).is_err()
    };
    assert!(run(SWAMP));
    assert!(!run(FOREST));
}

/// Marshal's Anthem: +1/+1 for your creatures; for each time it was kicked,
/// up to that many creature cards from your graveyard return.
#[test]
fn marshals_anthem_returns_creatures_per_kick() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, SAVANNAH_LIONS, CRAW_WURM, FOREST])
        .hand(P0, &[MARSHALS_ANTHEM])
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let wurm = s.find_in_graveyard(P0, &CRAW_WURM).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    // Unkicked: +1/+1, nothing returns (no targets chosen).
    let t = settle(&cast(
        &s,
        P0,
        &MARSHALS_ANTHEM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
    assert!(t.find_in_graveyard(P0, &HILL_GIANT).is_some());
    // Kicked twice: up to two creature cards return.
    let t = resolve_top(&cast(&s, P0, &MARSHALS_ANTHEM, vec![], kicked_payment(2)));
    for bad in [
        vec![
            Target::Object(giant),
            Target::Object(lions),
            Target::Object(wurm),
        ],
        vec![Target::Object(forest)],
    ] {
        assert!(
            apply(
                &t,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: bad
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let t = settle(&choose_targets(
        &t,
        P0,
        vec![Target::Object(giant), Target::Object(lions)],
    ));
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(t.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(t.find_in_graveyard(P0, &CRAW_WURM).is_some());
}

/// Perimeter Captain: defender 0/4; gain 2 life (may) whenever a creature you
/// control with defender blocks.
#[test]
fn perimeter_captain_gains_life_when_defenders_block() {
    for accept in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PERIMETER_CAPTAIN, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let captain = bf(&s, P0, &PERIMETER_CAPTAIN);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let giant = bf(&s, P1, &HILL_GIANT);
        assert!(s.has_keyword(captain, Keyword::Defender));
        let t = advance_until(&attack(&s, P1, &[giant], P0), |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let t = block(&t, P0, captain, giant);
        let t = settle(&t);
        let t = if t.pending.is_some() {
            settle(&option(&t, P0, usize::from(accept)))
        } else {
            t
        };
        assert_eq!(t.player(P0).life, if accept { 22 } else { 20 });
        let _ = bears;
    }
    // A creature without defender blocking doesn't trigger it.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PERIMETER_CAPTAIN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = advance_until(&attack(&s, P1, &[giant], P0), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let t = settle(&block(&t, P0, bears, giant));
    assert!(t.pending.is_none());
    assert_eq!(t.player(P0).life, 20);
}

/// Refraction Trap: {W} instead only after an opponent cast a red instant or
/// sorcery this turn; prevents 3 damage from a source you choose and deals
/// that much to its target.
#[test]
fn refraction_trap_reflects_damage() {
    let setup = || {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .hand(P0, &[REFRACTION_TRAP])
            .mana(P1, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        act(&s, GameAction::pass(P1))
    };
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = setup();
    let bolt = spell_at(&s, 0);
    let t = try_cast(
        &s,
        P0,
        &REFRACTION_TRAP,
        vec![Target::Player(P1)],
        alt.clone(),
    )
    .expect("a red instant was cast");
    let t = resolve_top(&t);
    // The source is chosen as the Trap resolves.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the source choice, got {:?}", t.pending);
    };
    assert!(candidates.contains(&bolt));
    let t = settle(&choose(&t, P0, vec![bolt]));
    let t = resolve_stack(&t);
    // Bolt's 3 damage to P0 was prevented and reflected at P1.
    assert_eq!((t.player(P0).life, t.player(P1).life), (20, 17));
    // Without a red instant or sorcery this turn the alternative cost isn't
    // available.
    let s = Scenario::new()
        .hand(P0, &[REFRACTION_TRAP])
        .mana(P0, ManaType::White, 1)
        .build();
    assert!(try_cast(&s, P0, &REFRACTION_TRAP, vec![Target::Player(P1)], alt).is_err());
}

/// Rest for the Weary: 4 life, or 8 if a land entered under your control this
/// turn (an opponent's land doesn't count).
#[test]
fn rest_for_the_weary_checks_landfall_on_resolution() {
    let s = Scenario::new()
        .hand(P0, &[REST_FOR_THE_WEARY, PLAINS])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::White, 2)
        .build();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &REST_FOR_THE_WEARY,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.player(P0).life, 24);
    let landed = play_land(&s, P0, &PLAINS);
    let big = resolve_top(&cast(
        &landed,
        P0,
        &REST_FOR_THE_WEARY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(big.player(P1).life, 28);
    assert_eq!(big.player(P0).life, 20);
}

/// Ruin Ghost: exile target land you control and return it: a new object,
/// untapped, without counters.
#[test]
fn ruin_ghost_blinks_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[RUIN_GHOST])
        .battlefield_tapped(P0, &[FOREST])
        .counters(P0, &FOREST, CounterKind::Named("charge".into()), 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let ghost = bf(&s, P0, &RUIN_GHOST);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    let t = settle(
        &activate(
            &s,
            P0,
            ghost,
            0,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = bf(&t, P0, &FOREST);
    assert_ne!(back, forest);
    assert!(!t.object(back).unwrap().tapped);
    assert_eq!(
        t.object(back)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        0
    );
    assert!(t.object(ghost).unwrap().tapped);
}

/// Stoneforge Mystic: search for an Equipment card (only those); {1}{W},{T}:
/// put any Equipment from hand onto the battlefield.
#[test]
fn stoneforge_mystic_fetches_and_cheats_equipment() {
    let s = Scenario::new()
        .hand(P0, &[STONEFORGE_MYSTIC])
        .library(P0, &[GRIZZLY_BEARS, SHORT_SWORD, LEONIN_SCIMITAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &STONEFORGE_MYSTIC,
        vec![],
        Payment::from_pool(),
    ));
    let t = option(&t, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    assert_eq!(candidates.len(), 2);
    let sword = find_in_library(&t, P0, &SHORT_SWORD).unwrap();
    let t = choose(&t, P0, vec![sword]);
    assert!(t.find_in_hand(P0, &SHORT_SWORD).is_some());
    // The activated ability puts it onto the battlefield (unattached).
    let s = Scenario::new()
        .battlefield(P0, &[STONEFORGE_MYSTIC])
        .hand(P0, &[SHORT_SWORD, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let m = bf(&s, P0, &STONEFORGE_MYSTIC);
    let i = ability_index(&s, m, "Equipment card from your hand");
    let t = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    assert_eq!(candidates.len(), 1);
    let t = choose(&t, P0, candidates);
    let sword = bf(&t, P0, &SHORT_SWORD);
    assert!(t.object(sword).unwrap().attached_to.is_none());
    assert!(t.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Talus Paladin: two independent optional parts: Allies gain lifelink, and
/// a +1/+1 counter on it.
#[test]
fn talus_paladin_choices_are_independent() {
    for (lifelink, counter) in [(true, false), (false, true), (true, true), (false, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[TALUS_PALADIN])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let t = settle(&cast(&s, P0, &TALUS_PALADIN, vec![], Payment::from_pool()));
        let t = settle(&option(&t, P0, usize::from(lifelink)));
        let t = if t.pending.is_some() {
            settle(&option(&t, P0, usize::from(counter)))
        } else {
            t
        };
        let p = bf(&t, P0, &TALUS_PALADIN);
        assert_eq!(t.has_keyword(p, Keyword::Lifelink), lifelink);
        assert!(!t.has_keyword(bears, Keyword::Lifelink));
        assert_eq!(t.power(p), Some(if counter { 3 } else { 2 }));
    }
}

/// Terra Eternal: all lands (anyone's) have indestructible.
#[test]
fn terra_eternal_protects_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRA_ETERNAL])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[DESECRATED_EARTH])
        .mana(P0, ManaType::Black, 5)
        .build();
    let forest = bf(&s, P1, &FOREST);
    assert!(s.has_keyword(forest, Keyword::Indestructible));
    let t = settle(&cast(
        &s,
        P0,
        &DESECRATED_EARTH,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &FOREST).is_some());
}

/// Veteran's Reflexes: +1/+1 and untap.
#[test]
fn veterans_reflexes_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VETERANS_REFLEXES])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.object(bears).unwrap().tapped);
    let t = resolve_top(&cast(
        &s,
        P0,
        &VETERANS_REFLEXES,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
    assert!(!t.object(bears).unwrap().tapped);
}

// ----- Rulings -----------------------------------------------------------------

/// Archon of Redemption: "this creature or another creature you control with
/// flying": it triggers for itself even without flying (entering while its
/// flying is removed); a flier entering triggers it once.
#[test]
fn archon_of_redemption_triggers_for_itself_without_flying() {
    use mtg_engine::effect::CharacteristicChanges;
    let grounding =
        CardDefinition::enchantment(OracleId::new("test-grounding"), "Grounding", "{0}")
            .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
                filter: ObjectFilter::creature(),
                changes: CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                },
            }));
    let s = Scenario::new()
        .permanent(P0, grounding)
        .hand(P0, &[ARCHON_OF_REDEMPTION])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &ARCHON_OF_REDEMPTION,
        vec![],
        Payment::from_pool(),
    ));
    let archon = bf(&t, P0, &ARCHON_OF_REDEMPTION);
    assert!(!t.has_keyword(archon, Keyword::Flying));
    let t = settle(&option(&t, P0, 1));
    assert_eq!(t.player(P0).life, 23, "triggers for itself");
    assert!(t.pending.is_none() && t.stack.is_empty());
    // With flying: one trigger for itself, not two.
    let s = Scenario::new()
        .hand(P0, &[ARCHON_OF_REDEMPTION])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &ARCHON_OF_REDEMPTION,
        vec![],
        Payment::from_pool(),
    ));
    let t = settle(&option(&t, P0, 1));
    assert!(t.pending.is_none() && t.stack.is_empty(), "one trigger");
    assert_eq!(t.player(P0).life, 23);
}
