//! Dominaria (DOM): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn kicked_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn library_len(s: &GameState, p: PlayerId) -> usize {
    s.player(p).library.len()
}

/// Academy Drake: a 2/2 flier, 4/4 when kicked.
#[test]
fn academy_drake_enters_with_counters_when_kicked() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .hand(P0, &[ACADEMY_DRAKE])
            .mana(P0, ManaType::Blue, 7)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &ACADEMY_DRAKE, vec![], pay));
        let drake = on_bf(&s, P0, &ACADEMY_DRAKE);
        (s.clone(), drake)
    };
    let (s, drake) = play(false);
    assert_eq!(pt(&s, drake), (2, 2));
    assert!(s.has_keyword(drake, Keyword::Flying));
    let (s, drake) = play(true);
    assert_eq!(plus_counters(&s, drake), 2);
    assert_eq!(pt(&s, drake), (4, 4));
}

/// Academy Journeymage: costs {1} less with a Wizard (only {1} for two);
/// its enters trigger bounces an opponent's creature only.
#[test]
fn academy_journeymage_costs_less_with_a_wizard_and_bounces() {
    let cast_with = |wizards: &[OracleId], mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, wizards)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[ACADEMY_JOURNEYMAGE])
            .mana(P0, ManaType::Blue, mana)
            .build();
        try_cast(&s, P0, &ACADEMY_JOURNEYMAGE, vec![], Payment::from_pool())
    };
    assert!(cast_with(&[], 4).is_err());
    assert!(cast_with(&[], 5).is_ok());
    assert!(cast_with(&[NABAN_DEAN_OF_ITERATION], 4).is_ok());
    assert!(
        cast_with(&[NABAN_DEAN_OF_ITERATION, MERFOLK_TRICKSTER], 3).is_err(),
        "two Wizards still reduce by only {{1}}"
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, NABAN_DEAN_OF_ITERATION])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ACADEMY_JOURNEYMAGE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACADEMY_JOURNEYMAGE,
        vec![],
        Payment::from_pool(),
    ));
    // Naban doubles the Wizard's enters trigger: two instances.
    assert!(targets_refused(&s, vec![Target::Object(bears)]));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "the second instance asks for its targets"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 2, "exactly two triggers");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Arcane Flight: +1/+1 and flying.
#[test]
fn arcane_flight_pumps_and_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARCANE_FLIGHT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCANE_FLIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Artificer's Assistant: scry 1 when you cast a historic spell, not for
/// other spells.
#[test]
fn artificers_assistant_scries_on_historic_casts() {
    let s = Scenario::new()
        .battlefield(P0, &[ARTIFICERS_ASSISTANT])
        .hand(P0, &[SOL_RING, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 1, "no trigger");
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    assert!(matches!(
        c.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    assert!(keep_all(&c).pending.is_none());
}

/// Blink of an Eye: bounces a nonland permanent, draws only when kicked.
#[test]
fn blink_of_an_eye_draws_when_kicked() {
    let play = |kicked: bool, target: OracleId| {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .hand(P0, &[BLINK_OF_AN_EYE])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let t = on_bf(&s, P1, &target);
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        try_cast(&s, P0, &BLINK_OF_AN_EYE, vec![Target::Object(t)], pay).map(|s| resolve_top(&s))
    };
    assert!(play(false, FOREST).is_err(), "lands aren't legal");
    let plain = play(false, HILL_GIANT).unwrap();
    assert!(plain.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(plain.find_in_hand(P0, &ISLAND).is_none());
    let kicked = play(true, HILL_GIANT).unwrap();
    assert!(kicked.find_in_hand(P0, &ISLAND).is_some());
}

/// Cloudreader Sphinx: flying, scry 2 as it enters.
#[test]
fn cloudreader_sphinx_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDREADER_SPHINX])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CLOUDREADER_SPHINX,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.has_keyword(on_bf(&s, P0, &CLOUDREADER_SPHINX), Keyword::Flying));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Cold-Water Snapper: opponents can't target it, its controller can.
#[test]
fn cold_water_snapper_has_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[COLD_WATER_SNAPPER])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let snapper = on_bf(&s, P0, &COLD_WATER_SNAPPER);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(snapper)],
            Payment::from_pool()
        )
        .is_err()
    );
    let mine = Scenario::new()
        .battlefield(P0, &[COLD_WATER_SNAPPER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let snapper = on_bf(&mine, P0, &COLD_WATER_SNAPPER);
    assert!(
        try_cast(
            &mine,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(snapper)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Deep Freeze: base 0/4, defender, loses other abilities, a blue Wall in
/// addition to its other colors and types.
#[test]
fn deep_freeze_turns_a_creature_into_a_wall() {
    let s = Scenario::new()
        .battlefield(P1, &[AVEN_SENTRY])
        .hand(P0, &[DEEP_FREEZE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let sentry = on_bf(&s, P1, &AVEN_SENTRY);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEEP_FREEZE,
        vec![Target::Object(sentry)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, sentry), (0, 4));
    assert!(s.has_keyword(sentry, Keyword::Defender));
    assert!(!s.has_keyword(sentry, Keyword::Flying));
    let c = s.characteristics(sentry).unwrap();
    assert!(c.has_subtype("Wall"));
    assert!(c.has_subtype("Bird"), "keeps its other types");
    assert!(c.colors.contains(&Color::Blue) && c.colors.contains(&Color::White));
}

/// Diligent Excavator: a historic cast makes a target player mill two.
#[test]
fn diligent_excavator_mills_on_historic_casts() {
    let s = Scenario::new()
        .battlefield(P0, &[DILIGENT_EXCAVATOR])
        .hand(P0, &[SOL_RING, LIGHTNING_BOLT])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 1, "no trigger for a nonhistoric spell");
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = resolve_top(&c);
    assert_eq!(library_len(&c, P1), 4);
}

/// Homarid Explorer: target player mills four.
#[test]
fn homarid_explorer_mills_four() {
    let s = Scenario::new()
        .hand(P0, &[HOMARID_EXPLORER])
        .unknown_library(P1, 8)
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOMARID_EXPLORER,
        vec![],
        Payment::from_pool(),
    ));
    let on_self = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(library_len(&on_self, P0), 4);
    assert_eq!(library_len(&on_self, P1), 8);
    let on_opp = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(library_len(&on_opp, P1), 4);
}

/// Rescue: returns a permanent you control, not an opponent's.
#[test]
fn rescue_returns_your_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RESCUE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &RESCUE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESCUE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Relic Runner: blockable until you've cast a historic spell this turn;
/// then it can't be blocked.
#[test]
fn relic_runner_is_unblockable_after_a_historic_cast() {
    let run = |cast_historic: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[RELIC_RUNNER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SOL_RING])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let runner = on_bf(&s, P0, &RELIC_RUNNER);
        let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
        let s = if cast_historic {
            resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()))
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[runner], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: runner,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(run(false), "blockable without a historic cast");
    assert!(!run(true), "unblockable after one");
}

/// Temporal Machinations: bounce a creature; draw only if you control an
/// artifact afterwards (the bounced artifact creature doesn't count).
#[test]
fn temporal_machinations_draws_with_an_artifact() {
    let play = |board: &[OracleId], target_card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, board)
            .hand(P0, &[TEMPORAL_MACHINATIONS])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let t = on_bf(&s, P0, &target_card);
        resolve_top(&cast(
            &s,
            P0,
            &TEMPORAL_MACHINATIONS,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ))
    };
    let none = play(&[GRIZZLY_BEARS], GRIZZLY_BEARS);
    assert!(none.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(none.find_in_hand(P0, &ISLAND).is_none());
    let with = play(&[GRIZZLY_BEARS, SOL_RING], GRIZZLY_BEARS);
    assert!(with.find_in_hand(P0, &ISLAND).is_some());
    let only = play(&[CRYSTAL_BARRICADE], CRYSTAL_BARRICADE);
    assert!(only.find_in_hand(P0, &CRYSTAL_BARRICADE).is_some());
    assert!(only.find_in_hand(P0, &ISLAND).is_none(), "checked after");
}

/// Weight of Memory: draw three, target player mills three.
#[test]
fn weight_of_memory_draws_and_mills() {
    let s = Scenario::new()
        .hand(P0, &[WEIGHT_OF_MEMORY])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WEIGHT_OF_MEMORY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(library_len(&s, P0), 3);
    assert_eq!(library_len(&s, P1), 3);
}

/// Unwind: counters a noncreature spell (not a creature spell) and
/// untaps up to three lands.
#[test]
fn unwind_counters_noncreature_spells_and_untaps_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_tapped(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[UNWIND])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let bolt = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let with_bolt = act(&bolt, GameAction::pass(P1));
    let bolt_spell = spell_at(&with_bolt, 0);
    let bears = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let with_bears = act(&bears, GameAction::pass(P1));
    let bears_spell = spell_at(&with_bears, 0);
    assert!(
        try_cast(
            &with_bears,
            P0,
            &UNWIND,
            vec![Target::Object(bears_spell)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &with_bolt,
        P0,
        &UNWIND,
        vec![Target::Object(bolt_spell)],
        Payment::from_pool(),
    ));
    let lands = c.find_all_on_battlefield(P0, &PLAINS);
    let c = choose(&c, P0, lands[..3].to_vec());
    assert!(c.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(c.player(P0).life, 20, "the Bolt was countered");
    let untapped = lands
        .iter()
        .filter(|l| !c.object(**l).unwrap().tapped)
        .count();
    assert_eq!(untapped, 3);
}

/// Wizard's Retort: counters a spell; costs {1} less with a Wizard.
#[test]
fn wizards_retort_counters_and_costs_less_with_a_wizard() {
    let setup = |wizard: bool, blue: u32| {
        let board: &[OracleId] = if wizard { &[MERFOLK_TRICKSTER] } else { &[] };
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, board)
            .hand(P0, &[WIZARDS_RETORT])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, blue)
            .mana(P1, ManaType::Red, 1)
            .build();
        let bolt = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let s = act(&bolt, GameAction::pass(P1));
        let spell = spell_at(&s, 0);
        try_cast(
            &s,
            P0,
            &WIZARDS_RETORT,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
    };
    assert!(setup(false, 2).is_err());
    let countered = resolve_top(&setup(false, 3).unwrap());
    assert_eq!(countered.player(P0).life, 20);
    assert!(setup(true, 2).is_ok());
    assert!(setup(true, 1).is_err());
}

/// Zahid: {3}{U} plus tapping an untapped artifact instead of its mana
/// cost; not with a tapped artifact or none.
#[test]
fn zahid_can_be_cast_for_four_and_an_artifact() {
    let alt = |ring: bool, tapped: bool, blue: u32| {
        let mut sc = Scenario::new().hand(P0, &[ZAHID_DJINN_OF_THE_LAMP]);
        if ring && tapped {
            sc = sc.battlefield_tapped(P0, &[SOL_RING]);
        } else if ring {
            sc = sc.battlefield(P0, &[SOL_RING]);
        }
        let s = sc.mana(P0, ManaType::Blue, blue).build();
        let tap = if ring {
            vec![AdditionalCost::Tap(vec![on_bf(&s, P0, &SOL_RING)])]
        } else {
            vec![]
        };
        let r = try_cast(
            &s,
            P0,
            &ZAHID_DJINN_OF_THE_LAMP,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Printed),
                additional: tap,
                ..Payment::from_pool()
            },
        );
        r.map(|s| resolve_top(&s))
    };
    let s = alt(true, false, 4).unwrap();
    let zahid = on_bf(&s, P0, &ZAHID_DJINN_OF_THE_LAMP);
    assert_eq!(pt(&s, zahid), (5, 6));
    assert!(s.has_keyword(zahid, Keyword::Flying));
    assert!(s.object(on_bf(&s, P0, &SOL_RING)).unwrap().tapped);
    assert!(alt(true, true, 4).is_err(), "tapped artifact");
    assert!(alt(false, false, 4).is_err(), "no artifact");
    assert!(alt(true, false, 3).is_err(), "not enough mana");
    // The printed cost still works.
    let full = Scenario::new()
        .hand(P0, &[ZAHID_DJINN_OF_THE_LAMP])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let full = resolve_top(&cast(
        &full,
        P0,
        &ZAHID_DJINN_OF_THE_LAMP,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        full.find_on_battlefield(P0, &ZAHID_DJINN_OF_THE_LAMP)
            .is_some()
    );
}

/// Merfolk Trickster: flash; taps an opponent's creature, which loses all
/// abilities until end of turn.
#[test]
fn merfolk_trickster_taps_and_removes_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[AVEN_SENTRY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MERFOLK_TRICKSTER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let sentry = on_bf(&s, P1, &AVEN_SENTRY);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(sentry, Keyword::Flying));
    let s = act(&s, GameAction::pass(P1));
    let entered = resolve_top(&cast(
        &s,
        P0,
        &MERFOLK_TRICKSTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(targets_refused(&entered, vec![Target::Object(bears)]));
    let done = resolve_top(&choose_targets(&entered, P0, vec![Target::Object(sentry)]));
    assert!(done.object(sentry).unwrap().tapped);
    assert!(!done.has_keyword(sentry, Keyword::Flying));
}

/// Slinn Voda: unkicked it does nothing; kicked it returns every creature
/// except Merfolk, Krakens, Leviathans, Octopuses and Serpents.
#[test]
fn slinn_voda_kicked_bounces_most_creatures() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, MERFOLK_TRICKSTER])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SLINN_VODA_THE_RISING_DEEP])
            .mana(P0, ManaType::Blue, 10)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &SLINN_VODA_THE_RISING_DEEP,
            vec![],
            pay,
        )))
    };
    let plain = play(false);
    assert!(plain.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = play(true);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &MERFOLK_TRICKSTER).is_some());
    assert!(
        s.find_on_battlefield(P0, &SLINN_VODA_THE_RISING_DEEP)
            .is_some()
    );
}

/// Naru Meha: flash; copies an instant or sorcery spell you control (not
/// an opponent's) and pumps your other Wizards.
#[test]
fn naru_meha_copies_your_spell_and_pumps_wizards() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_TRICKSTER])
        .battlefield(P1, &[NABAN_DEAN_OF_ITERATION])
        .hand(P0, &[NARU_MEHA_MASTER_WIZARD, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt_spell = spell_at(&bolt, 0);
    let entered = resolve_top(&cast(
        &bolt,
        P0,
        &NARU_MEHA_MASTER_WIZARD,
        vec![],
        Payment::from_pool(),
    ));
    let naru = on_bf(&entered, P0, &NARU_MEHA_MASTER_WIZARD);
    assert_eq!(pt(&entered, naru), (3, 3));
    assert_eq!(
        pt(&entered, on_bf(&entered, P0, &MERFOLK_TRICKSTER)),
        (3, 3)
    );
    assert_eq!(
        pt(&entered, on_bf(&entered, P1, &NABAN_DEAN_OF_ITERATION)),
        (2, 1)
    );
    let t = choose_targets(&entered, P0, vec![Target::Object(bolt_spell)]);
    let mut c = resolve_top(&t);
    if matches!(
        c.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ) {
        c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    }
    let c = resolve_top(&resolve_top(&c));
    assert_eq!(c.player(P1).life, 14, "the Bolt and its copy");
}

/// Karn's Temporal Sundering: castable only with a legendary creature or
/// planeswalker; extra turn, optional bounce, then exiled.
#[test]
fn karns_temporal_sundering_takes_an_extra_turn() {
    let setup = |legend: bool| {
        let board: &[OracleId] = if legend {
            &[BAIRD_STEWARD_OF_ARGIVE]
        } else {
            &[GRIZZLY_BEARS]
        };
        Scenario::new()
            .battlefield(P0, board)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[KARNS_TEMPORAL_SUNDERING])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .mana(P0, ManaType::Blue, 6)
            .build()
    };
    let no = setup(false);
    assert!(
        try_cast(
            &no,
            P0,
            &KARNS_TEMPORAL_SUNDERING,
            vec![Target::Player(P0), Target::Unchosen],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = setup(true);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bounced = resolve_top(&cast(
        &s,
        P0,
        &KARNS_TEMPORAL_SUNDERING,
        vec![Target::Player(P0), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(bounced.find_in_hand(P1, &HILL_GIANT).is_some());
    exiled(&bounced, &KARNS_TEMPORAL_SUNDERING);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KARNS_TEMPORAL_SUNDERING,
        vec![Target::Player(P0), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P0, "the extra turn is P0's");
}

/// In Bolas's Clutches: you control the enchanted permanent, which is
/// legendary; the Aura is legendary too.
#[test]
fn in_bolass_clutches_steals_a_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[IN_BOLASS_CLUTCHES])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &IN_BOLASS_CLUTCHES,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert!(
        s.characteristics(giant)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    assert!(
        s.characteristics(on_bf(&s, P0, &IN_BOLASS_CLUTCHES))
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
}

/// Curator's Ward: hexproof for the enchanted permanent; draws two when a
/// historic permanent leaves, for the Ward's controller (even for an
/// opponent's permanent), and nothing for a nonhistoric one.
#[test]
fn curators_ward_draws_two_when_a_historic_permanent_leaves() {
    // Hexproof: an opponent can't target the warded Sol Ring.
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .attached(P0, &CURATORS_WARD, P0, &SOL_RING)
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::White, 2)
        .active_player(P1)
        .build();
    let ring = on_bf(&s, P0, &SOL_RING);
    assert!(
        try_cast(
            &s,
            P1,
            &DISENCHANT,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );

    let leave = |host: OracleId, controller: PlayerId, remover: OracleId, mana: ManaType| {
        let s = Scenario::new()
            .battlefield(controller, std::slice::from_ref(&host))
            .attached(P0, &CURATORS_WARD, controller, &host)
            .hand(controller, std::slice::from_ref(&remover))
            .library(P0, &[FOREST, ISLAND, MOUNTAIN])
            .mana(controller, mana, 2)
            .active_player(controller)
            .build();
        let t = on_bf(&s, controller, &host);
        let s = cast(
            &s,
            controller,
            &remover,
            vec![Target::Object(t)],
            Payment::from_pool(),
        );
        resolve_top(&resolve_top(&s))
    };
    let mine = leave(SOL_RING, P0, DISENCHANT, ManaType::White);
    assert_eq!(mine.player(P0).hand.len(), 2);
    let theirs = leave(SOL_RING, P1, DISENCHANT, ManaType::White);
    assert_eq!(
        theirs.player(P0).hand.len(),
        2,
        "the Ward's controller draws"
    );
    let plain = leave(GRIZZLY_BEARS, P0, LIGHTNING_BOLT, ManaType::Red);
    assert_eq!(plain.player(P0).hand.len(), 0, "not historic");
}

/// Sentinel of the Pearl Trident: flash; may exile one of your historic
/// permanents, returned at the beginning of the next end step.
#[test]
fn sentinel_of_the_pearl_trident_blinks_a_historic_permanent() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
            .battlefield(P1, &[SOL_RING])
            .hand(P0, &[SENTINEL_OF_THE_PEARL_TRIDENT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Blue, 5)
            .build()
    };
    let s = setup();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = on_bf(&s, P1, &SOL_RING);
    let entered = resolve_top(&cast(
        &s,
        P0,
        &SENTINEL_OF_THE_PEARL_TRIDENT,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [bears, theirs] {
        assert!(targets_refused(&entered, vec![Target::Object(bad)]));
    }
    let t = choose_targets(&entered, P0, vec![Target::Object(ring)]);
    let yes = option(&resolve_top(&t), P0, 1);
    assert!(yes.find_on_battlefield(P0, &SOL_RING).is_none());
    let back = advance_until(&yes, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let back = resolve_top(&back);
    assert!(back.find_on_battlefield(P0, &SOL_RING).is_some());
    let no = option(&resolve_top(&t), P0, 0);
    assert!(no.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Naban: a Wizard entering makes triggered abilities of your permanents
/// trigger an additional time, including its own; other creatures don't.
#[test]
fn naban_doubles_triggers_from_wizards_entering() {
    let triggers = |naban: bool, card: OracleId, mana: ManaType, n: u32| {
        let board: &[OracleId] = if naban {
            &[NABAN_DEAN_OF_ITERATION]
        } else {
            &[]
        };
        let s = Scenario::new()
            .battlefield(P0, board)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, std::slice::from_ref(&card))
            .unknown_library(P1, 10)
            .mana(P0, mana, n)
            .build();
        let mut s = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        let giant = on_bf(&s, P1, &HILL_GIANT);
        let mut count = 0;
        while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            count += 1;
            let target = if card == HOMARID_EXPLORER {
                Target::Player(P1)
            } else {
                Target::Object(giant)
            };
            s = choose_targets(&s, P0, vec![target]);
        }
        count
    };
    assert_eq!(triggers(false, MERFOLK_TRICKSTER, ManaType::Blue, 2), 1);
    assert_eq!(triggers(true, MERFOLK_TRICKSTER, ManaType::Blue, 2), 2);
    assert_eq!(
        triggers(true, HOMARID_EXPLORER, ManaType::Blue, 4),
        1,
        "not a Wizard"
    );
}

/// Precognition Field: instants and sorceries may be cast from the top of
/// your library, other cards may not; {3} exiles the top card.
#[test]
fn precognition_field_casts_instants_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[PRECOGNITION_FIELD])
        .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let top = s.player(P0).library[0];
    let second = s.player(P0).library[1];
    assert!(cast_from(&s, P0, second, vec![], Payment::from_pool()).is_err());
    let c = resolve_top(
        &cast_from(&s, P0, top, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(c.player(P1).life, 17);
    let creature_top = Scenario::new()
        .battlefield(P0, &[PRECOGNITION_FIELD])
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let top = creature_top.player(P0).library[0];
    assert!(cast_from(&creature_top, P0, top, vec![], Payment::from_pool()).is_err());
    let field = on_bf(&creature_top, P0, &PRECOGNITION_FIELD);
    let i = ability_index(&creature_top, field, "Exile the top card");
    let e =
        resolve_top(&activate(&creature_top, P0, field, i, vec![], Payment::from_pool()).unwrap());
    assert!(find_in_library(&e, P0, &GRIZZLY_BEARS).is_none());
    assert!(
        e.exile
            .iter()
            .any(|id| e.object(*id).unwrap().card.name == "Grizzly Bears")
    );
}

/// Time of Ice chapters I and II: tap an opponent's creature that doesn't
/// untap while you control the Saga.
#[test]
fn time_of_ice_taps_and_freezes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TIME_OF_ICE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &TIME_OF_ICE, vec![], Payment::from_pool()));
    assert!(targets_refused(&s, vec![Target::Object(bears)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.object(giant).unwrap().tapped);
    // Through P1's untap step it stays tapped.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(giant).unwrap().tapped, "doesn't untap");
}

/// Time of Ice chapter III: return all tapped creatures, any controller.
#[test]
fn time_of_ice_returns_all_tapped_creatures() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[TIME_OF_ICE, SAVANNAH_LIONS])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[AVEN_SENTRY])
        .counters(P0, &TIME_OF_ICE, CounterKind::lore(), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &AVEN_SENTRY).is_some());
}

/// The Mirari Conjecture I and II: return an instant, then a sorcery
/// card from your graveyard to your hand.
#[test]
fn the_mirari_conjecture_returns_instants_then_sorceries() {
    let s = Scenario::new()
        .hand(P0, &[THE_MIRARI_CONJECTURE])
        .graveyard(P0, &[LIGHTNING_BOLT, WEIGHT_OF_MEMORY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let weight = s.find_in_graveyard(P0, &WEIGHT_OF_MEMORY).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &THE_MIRARI_CONJECTURE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(targets_refused(&c, vec![Target::Object(weight)]));
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Object(bolt)]));
    assert!(c.find_in_hand(P0, &LIGHTNING_BOLT).is_some());

    let two = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_MIRARI_CONJECTURE])
        .graveyard(P0, &[LIGHTNING_BOLT, WEIGHT_OF_MEMORY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bolt = two.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let weight = two.find_in_graveyard(P0, &WEIGHT_OF_MEMORY).unwrap();
    let t = advance_until(&two, |s| s.pending.is_some() || !s.stack.is_empty());
    assert!(targets_refused(&t, vec![Target::Object(bolt)]));
    let t = resolve_top(&choose_targets(&t, P0, vec![Target::Object(weight)]));
    assert!(t.find_in_hand(P0, &WEIGHT_OF_MEMORY).is_some());
}

/// The Mirari Conjecture III: this turn each instant or sorcery you cast
/// is copied, and the copy can get new targets.
#[test]
fn the_mirari_conjecture_copies_spells_this_turn() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(
            P0,
            &[THE_MIRARI_CONJECTURE, MOUNTAIN, MOUNTAIN, SAVANNAH_LIONS],
        )
        .counters(P0, &THE_MIRARI_CONJECTURE, CounterKind::lore(), 1)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let t = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let t = resolve_top(&t);
    let mountains = t.find_all_on_battlefield(P0, &MOUNTAIN);
    let c = cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    );
    let mut c = resolve_top(&c);
    assert!(
        matches!(
            c.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            })
        ),
        "{:?}",
        c.pending
    );
    c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = resolve_top(&resolve_top(&c));
    assert_eq!(c.player(P1).life, 14, "the Bolt and its copy");
}

/// The Antiquities War I and II: take an artifact from the top five.
#[test]
fn the_antiquities_war_finds_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[THE_ANTIQUITIES_WAR])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                SOL_RING,
                FOREST,
                ISLAND,
                MOUNTAIN,
                CRYSTAL_BARRICADE,
            ],
        )
        .mana(P0, ManaType::Blue, 4)
        .build();
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_ANTIQUITIES_WAR,
        vec![],
        Payment::from_pool(),
    )));
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    let barricade = find_in_library(&c, P0, &CRYSTAL_BARRICADE).unwrap();
    let ring = find_in_library(&c, P0, &SOL_RING).unwrap();
    for bad in [bears, barricade] {
        assert!(
            apply(
                &c,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let c = choose(&c, P0, vec![ring]);
    assert!(c.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(library_len(&c, P0), 5);
}

/// The Antiquities War III: artifacts you control (at that time) become
/// 5/5 artifact creatures until end of turn.
#[test]
fn the_antiquities_war_animates_artifacts() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_ANTIQUITIES_WAR, SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING])
        .counters(P0, &THE_ANTIQUITIES_WAR, CounterKind::lore(), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ring = on_bf(&s, P0, &SOL_RING);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = on_bf(&s, P1, &SOL_RING);
    let t = advance_until(&s, |s| !s.stack.is_empty());
    let t = resolve_top(&t);
    assert_eq!(pt(&t, ring), (5, 5));
    assert!(
        t.characteristics(ring)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    assert_eq!(pt(&t, bears), (2, 2));
    assert!(t.power(theirs).is_none(), "the opponent's isn't a creature");
}
