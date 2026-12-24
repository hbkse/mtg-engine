//! Behaviour tests for the black Theros Beyond Death (THB) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    settle(&choose_targets(s, P0, targets))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn in_exile(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.name == name)
}

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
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

/// P0's Saga on the battlefield with chapter `chapter` just triggered in the
/// precombat main phase.
fn at_chapter(saga: OracleId, chapter: u32, setup: impl FnOnce(Scenario) -> Scenario) -> GameState {
    let s = setup(
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, std::slice::from_ref(&saga))
            .counters(P0, &saga, CounterKind::lore(), chapter - 2),
    )
    .build();
    advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
    })
}

// ---------------------------------------------------------------------------
// Cards

/// Agonizing Remorse: a nonland card from their hand or any card from their
/// graveyard is exiled; you lose 1 life.
#[test]
fn agonizing_remorse_exiles_a_card_from_hand_or_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[AGONIZING_REMORSE])
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &AGONIZING_REMORSE, vec![Target::Player(P1)]);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card in hand"
    );
    let s = choose(&s, P0, vec![lions]);
    assert!(in_exile(&s, "Savannah Lions"));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Aphemia: at your end step, exile an enchantment card from your graveyard
/// for a Zombie.
#[test]
fn aphemia_exiles_an_enchantment_for_a_zombie() {
    let build = |gy: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[APHEMIA_THE_CACOPHONY])
            .graveyard(P0, gy)
            .build()
    };
    let s = build(&[RULE_OF_LAW, GRIZZLY_BEARS]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    let rule = s.find_in_graveyard(P0, &RULE_OF_LAW).unwrap();
    let s = settle(&choose(&s, P0, vec![rule]));
    assert_eq!(named(&s, P0, "Zombie Token"), 1);
    assert!(in_exile(&s, "Rule of Law"));
    // Nothing to exile: no Zombie.
    let s = through_end_step(&build(&[GRIZZLY_BEARS]));
    assert_eq!(named(&s, P0, "Zombie Token"), 0);
}

/// Aspect of Lamprey: the opponent discards two; lifelink.
#[test]
fn aspect_of_lamprey_makes_the_opponent_discard_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ASPECT_OF_LAMPREY])
        .hand(P1, &[LIGHTNING_BOLT, FOREST, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &ASPECT_OF_LAMPREY, vec![Target::Object(bears)]);
    let s = targets(&s, vec![Target::Player(P1)]);
    let hand = s.player(P1).hand.clone();
    let s = settle(&choose(&s, P1, hand[..2].to_vec()));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// Blight-Breath Catoblepas: -X/-X for your devotion to black.
#[test]
fn blight_breath_catoblepas_shrinks_by_devotion() {
    let s = Scenario::new()
        .hand(P0, &[BLIGHT_BREATH_CATOBLEPAS])
        .battlefield(P0, &[VAMPIRE_INTERLOPER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(&s, &BLIGHT_BREATH_CATOBLEPAS, vec![]);
    // Interloper {1}{B} and the Catoblepas {4}{B}{B}: devotion 3.
    let s = targets(&s, vec![Target::Object(angel)]);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
}

/// Discordant Piper: dies, leaves a Goat.
#[test]
fn discordant_piper_leaves_a_goat() {
    let s = Scenario::new()
        .battlefield(P0, &[DISCORDANT_PIPER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let piper = s.find_on_battlefield(P0, &DISCORDANT_PIPER).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(piper)]);
    let goat = s.find_on_battlefield_named(P0, "Goat Token").unwrap();
    assert_eq!((s.power(goat), s.toughness(goat)), (Some(0), Some(1)));
}

/// Drag to the Underworld: costs {X} less (devotion to black); destroys.
#[test]
fn drag_to_the_underworld_costs_less_with_devotion() {
    let build = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[VAMPIRE_INTERLOPER])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[DRAG_TO_THE_UNDERWORLD])
            .mana(P0, ManaType::Black, mana)
            .build()
    };
    let s = build(2);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // {2}{B}{B} less 1 generic: {1}{B}{B} needs three.
    assert!(
        try_cast(
            &s,
            P0,
            &DRAG_TO_THE_UNDERWORLD,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(3);
    let s = cast_and_settle(&s, &DRAG_TO_THE_UNDERWORLD, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Eat to Extinction: exile a creature or planeswalker, then surveil 1.
#[test]
fn eat_to_extinction_exiles_and_surveils() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .hand(P0, &[EAT_TO_EXTINCTION])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EAT_TO_EXTINCTION,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_and_settle(&s, &EAT_TO_EXTINCTION, vec![Target::Object(angel)]);
    assert!(in_exile(&s, "Serra Angel"));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Elspeth's Nightmare: I destroys a small creature, II strips a noncreature
/// card from their hand, III exiles their graveyard.
#[test]
fn elspeths_nightmare_runs_its_three_chapters() {
    let s = Scenario::new()
        .hand(P0, &[ELSPETHS_NIGHTMARE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELSPETHS_NIGHTMARE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, vec![Target::Object(giant)]), "power 3");
    let s = targets(&s, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    let s = at_chapter(ELSPETHS_NIGHTMARE, 2, |sc| {
        sc.hand(P1, &[LIGHTNING_BOLT, MIRES_GRASP, FOREST, GRIZZLY_BEARS])
    });
    let s = targets(&s, vec![Target::Player(P1)]);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land"
    );
    let s = settle(&choose(&s, P0, vec![bolt]));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());

    let s = at_chapter(ELSPETHS_NIGHTMARE, 3, |sc| {
        sc.graveyard(P1, &[GRIZZLY_BEARS])
    });
    let s = targets(&s, vec![Target::Player(P1)]);
    assert!(s.player(P1).graveyard.is_empty());
    assert!(in_exile(&s, "Grizzly Bears"));
}

/// Enemy of Enlightenment: smaller for each card in opponents' hands; each
/// player discards at your upkeep.
#[test]
fn enemy_of_enlightenment_shrinks_and_makes_everyone_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[ENEMY_OF_ENLIGHTENMENT])
        .hand(P0, &[FOREST])
        .hand(P1, &[ISLAND, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let enemy = s.find_on_battlefield(P0, &ENEMY_OF_ENLIGHTENMENT).unwrap();
    assert_eq!((s.power(enemy), s.toughness(enemy)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let mut s = s;
    for p in [P0, P1] {
        if let Some(Decision::EffectChoice { player, .. }) = &s.pending
            && *player == p
        {
            let hand = s.player(p).hand.clone();
            s = settle(&choose(&s, p, vec![hand[0]]));
        }
    }
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Erebos's Intervention: -X/-X and gain X, or exile up to twice X cards.
#[test]
fn ereboss_intervention_has_two_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[EREBOSS_INTERVENTION])
            .graveyard(P0, &[FOREST, ISLAND])
            .graveyard(P1, &[SWAMP, MOUNTAIN, PLAINS])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &EREBOSS_INTERVENTION).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(angel)])
            .x(2)
            .mode(Some(0))
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    assert_eq!(s.player(P0).life, 22);

    let s = build();
    let card = s.find_in_hand(P0, &EREBOSS_INTERVENTION).unwrap();
    let gy: Vec<Target> = [P0, P1]
        .iter()
        .flat_map(|p| s.player(*p).graveyard.clone())
        .take(4)
        .map(Target::Object)
        .collect();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(gy)
            .x(2)
            .mode(Some(1))
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.exile.len(), 4, "up to twice X");
}

/// Final Death: exile target creature.
#[test]
fn final_death_exiles_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FINAL_DEATH])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(&s, &FINAL_DEATH, vec![Target::Object(angel)]);
    assert!(in_exile(&s, "Serra Angel"));
}

/// Funeral Rites: draw two, lose 2, mill two.
#[test]
fn funeral_rites_draws_loses_and_mills() {
    let s = Scenario::new()
        .hand(P0, &[FUNERAL_RITES])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_and_settle(&s, &FUNERAL_RITES, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Gravebreaker Lamia: tutors a card to the graveyard; your graveyard spells
/// cost {1} less.
#[test]
fn gravebreaker_lamia_searches_to_the_graveyard_and_discounts() {
    let s = Scenario::new()
        .hand(P0, &[GRAVEBREAKER_LAMIA])
        .library(P0, &[FOREST, FAITHFUL_MENDING])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = find_in_library(&s, P0, &FAITHFUL_MENDING).unwrap();
    let s = cast_and_settle(&s, &GRAVEBREAKER_LAMIA, vec![]);
    let s = settle(&choose(&s, P0, vec![card]));
    assert!(s.find_in_graveyard(P0, &FAITHFUL_MENDING).is_some());

    // Flashback {1}{W}{U} costs {W}{U} with the Lamia.
    let build = |lamia: bool| {
        let mut b = Scenario::new()
            .graveyard(P0, &[FAITHFUL_MENDING])
            .unknown_library(P0, 4)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1);
        if lamia {
            b = b.battlefield(P0, &[GRAVEBREAKER_LAMIA]);
        }
        b.build()
    };
    let flashback = |s: &GameState| {
        let id = s.find_in_graveyard(P0, &FAITHFUL_MENDING).unwrap();
        cast_from(
            s,
            P0,
            id,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
    };
    assert!(flashback(&build(false)).is_err());
    assert!(flashback(&build(true)).is_ok());
}

/// Grim Physician: dies, an opposing creature gets -1/-1.
#[test]
fn grim_physician_shrinks_a_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_PHYSICIAN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let physician = s.find_on_battlefield(P0, &GRIM_PHYSICIAN).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(physician)]);
    let s = targets(&s, vec![Target::Object(lions)]);
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "2/1 gets -1/-1"
    );
}

/// Inevitable End: the enchanted creature's controller sacrifices a creature
/// at their upkeep.
#[test]
fn inevitable_end_makes_its_controller_sacrifice_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .hand(P0, &[INEVITABLE_END])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &INEVITABLE_END, vec![Target::Object(lions)]);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let s = if s.pending.is_some() {
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        settle(&choose(&s, P1, vec![bears]))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Lampad of Death's Vigil: {1}, sacrifice a creature: drain 1.
#[test]
fn lampad_of_deaths_vigil_drains_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[LAMPAD_OF_DEATHS_VIGIL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let lampad = s.find_on_battlefield(P0, &LAMPAD_OF_DEATHS_VIGIL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, lampad, "Each opponent loses 1 life");
    let s = settle(
        &activate(
            &s,
            P0,
            lampad,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.player(P1).life, s.player(P0).life), (19, 21));
}

/// Minion's Return: flash; when enchanted creature dies, it comes back under
/// your control.
#[test]
fn minions_return_brings_the_creature_back() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[MINIONS_RETURN, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &MINIONS_RETURN, vec![Target::Object(lions)]);
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Mire Triton: deathtouch; mill two and gain 2.
#[test]
fn mire_triton_mills_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[MIRE_TRITON])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast_and_settle(&s, &MIRE_TRITON, vec![]);
    let triton = s.find_on_battlefield(P0, &MIRE_TRITON).unwrap();
    assert!(s.has_keyword(triton, Keyword::Deathtouch));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).life, 22);
}

/// Mire's Grasp: -3/-3.
#[test]
fn mires_grasp_kills_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[MIRES_GRASP, MIRES_GRASP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(&s, &MIRES_GRASP, vec![Target::Object(angel)]);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    let s = cast_and_settle(&s, &MIRES_GRASP, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Mindwrack Harpy: each player mills three at the beginning of combat.
#[test]
fn mindwrack_harpy_mills_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDWRACK_HARPY])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Nightmare Shepherd: another nontoken creature dying may come back as a 1/1
/// Nightmare copy.
#[test]
fn nightmare_shepherd_copies_dying_creatures_as_nightmares() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTMARE_SHEPHERD, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    // 3 damage kills the 3/3.
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    let token = s.find_on_battlefield_named(P0, "Hill Giant").unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(s.characteristics(token).unwrap().has_subtype("Nightmare"));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_none(), "exiled");
    // A token dying doesn't trigger it again.
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(token)]);
    assert!(s.pending.is_none());
}

/// Nyxborn Marauder: a vanilla enchantment creature.
#[test]
fn nyxborn_marauder_is_a_four_three_enchantment_creature() {
    let s = Scenario::new().battlefield(P0, &[NYXBORN_MARAUDER]).build();
    let m = s.find_on_battlefield(P0, &NYXBORN_MARAUDER).unwrap();
    assert_eq!((s.power(m), s.toughness(m)), (Some(4), Some(3)));
    assert!(
        s.characteristics(m)
            .unwrap()
            .has_type(CardType::Enchantment)
    );
}

/// Pharika's Libation: the opponent sacrifices a creature or an enchantment.
#[test]
fn pharikas_libation_has_two_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, RULE_OF_LAW])
            .hand(P0, &[PHARIKAS_LIBATION])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = cast_mode(
        &build(),
        P0,
        &PHARIKAS_LIBATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &RULE_OF_LAW).is_some());
    let s = cast_mode(
        &build(),
        P0,
        &PHARIKAS_LIBATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &RULE_OF_LAW).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Rage-Scarred Berserker: +1/+0 and indestructible for a creature.
#[test]
fn rage_scarred_berserker_boosts_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RAGE_SCARRED_BERSERKER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &RAGE_SCARRED_BERSERKER, vec![]);
    let s = targets(&s, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Scavenging Harpy: exile a card from an opponent's graveyard only.
#[test]
fn scavenging_harpy_exiles_from_an_opponents_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SCAVENGING_HARPY])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mine = s.find_in_graveyard(P0, &FOREST).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &SCAVENGING_HARPY, vec![]);
    assert!(refused_targets(&s, vec![Target::Object(mine)]));
    let s = targets(&s, vec![Target::Object(lions)]);
    assert!(in_exile(&s, "Savannah Lions"));
}

/// Soulreaper of Mogis: {2}{B}, sacrifice a creature: draw.
#[test]
fn soulreaper_of_mogis_draws_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULREAPER_OF_MOGIS, GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let reaper = s.find_on_battlefield(P0, &SOULREAPER_OF_MOGIS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, reaper, "Draw a card");
    let s = settle(
        &activate(
            &s,
            P0,
            reaper,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Treacherous Blessing: draw three; losing life for spells; sacrifice when
/// targeted.
#[test]
fn treacherous_blessing_draws_costs_life_and_dies_to_targeting() {
    let s = Scenario::new()
        .hand(P0, &[TREACHEROUS_BLESSING, LIGHTNING_BOLT, DISENCHANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_and_settle(&s, &TREACHEROUS_BLESSING, vec![]);
    assert_eq!(s.player(P0).hand.len(), 5);
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).life, 19, "lose 1 for casting a spell");
    let blessing = s.find_on_battlefield(P0, &TREACHEROUS_BLESSING).unwrap();
    let s = cast_and_settle(&s, &DISENCHANT, vec![Target::Object(blessing)]);
    assert!(s.find_on_battlefield(P0, &TREACHEROUS_BLESSING).is_none());
}

/// Tymaret Calls the Dead: mill, maybe exile for a Zombie; III counts Zombies.
#[test]
fn tymaret_calls_the_dead_makes_zombies_then_gains_and_scries() {
    let s = at_chapter(TYMARET_CALLS_THE_DEAD, 2, |sc| {
        sc.library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND, SWAMP])
            .graveyard(P0, &[SAVANNAH_LIONS])
    });
    let s = settle(&s);
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&choose(&s, P0, vec![lions]));
    assert_eq!(named(&s, P0, "Zombie Token"), 1);

    let s = at_chapter(TYMARET_CALLS_THE_DEAD, 3, |sc| {
        sc.battlefield(P0, &[DISCORDANT_PIPER, MIRE_TRITON])
            .unknown_library(P0, 5)
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 22, "two Zombies");
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Tymaret, Chosen from Death: toughness is your devotion to black; exiles
/// graveyard cards and gains life for creatures.
#[test]
fn tymaret_chosen_from_death_scales_and_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[TYMARET_CHOSEN_FROM_DEATH])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let tymaret = s
        .find_on_battlefield(P0, &TYMARET_CHOSEN_FROM_DEATH)
        .unwrap();
    assert_eq!((s.power(tymaret), s.toughness(tymaret)), (Some(2), Some(2)));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let i = ability_index(&s, tymaret, "Exile up to two target cards");
    let s = settle(
        &activate(
            &s,
            P0,
            tymaret,
            i,
            vec![Target::Object(bears), Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).life, 21, "one creature card");
}

/// Venomous Hierophant: deathtouch; mill three.
#[test]
fn venomous_hierophant_mills_three() {
    let s = Scenario::new()
        .hand(P0, &[VENOMOUS_HIEROPHANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_and_settle(&s, &VENOMOUS_HIEROPHANT, vec![]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Demon of Loathing: combat damage makes that player sacrifice a creature.
#[test]
fn demon_of_loathing_makes_the_player_sacrifice() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEMON_OF_LOATHING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let demon = s.find_on_battlefield(P0, &DEMON_OF_LOATHING).unwrap();
    let s = attack(&s, P0, &[demon], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 13);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Underworld Sentinel: exiles creature cards as it attacks and returns them
/// when it dies.
#[test]
fn underworld_sentinel_returns_what_it_exiled() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UNDERWORLD_SENTINEL])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[SUNGOLD_BARRAGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let sentinel = s.find_on_battlefield(P0, &UNDERWORLD_SENTINEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[sentinel], P1);
    let s = targets(&s, vec![Target::Object(bears)]);
    assert!(in_exile(&s, "Grizzly Bears"));
    // It dies (Sungold Barrage): the exiled card returns.
    let s = cast_and_settle(&s, &SUNGOLD_BARRAGE, vec![Target::Object(sentinel)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

/// Erebos, Bleak-Hearted: not a creature below five devotion; pays life to
/// draw when another creature dies; sacrifices for -2/-1.
#[test]
fn erebos_bleak_hearted_is_a_god_with_a_death_engine() {
    let s = Scenario::new()
        .battlefield(P0, &[EREBOS_BLEAK_HEARTED, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let erebos = s.find_on_battlefield(P0, &EREBOS_BLEAK_HEARTED).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Devotion to black is 1: not a creature.
    assert!(
        !s.characteristics(erebos)
            .unwrap()
            .has_type(CardType::Creature)
    );
    assert!(
        s.characteristics(erebos)
            .unwrap()
            .has_type(CardType::Enchantment)
    );
    // Another creature dies: pay 2 life, draw.
    let dead = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    let paid = pay(&dead, P0, Some(Payment::default()));
    assert_eq!(paid.player(P0).life, 18);
    assert_eq!(paid.player(P0).hand.len(), 1);
    let declined = pay(&dead, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.player(P0).hand.is_empty());
    // {1}{B}, sacrifice another creature: -2/-1.
    let i = ability_index(&s, erebos, "Sacrifice another creature");
    let pay_with = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            erebos,
            i,
            vec![Target::Object(giant)],
            pay_with(erebos)
        )
        .is_err(),
        "another creature"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            erebos,
            i,
            vec![Target::Object(giant)],
            pay_with(bears),
        )
        .unwrap(),
    );
    // The sacrificed Bears also triggered Erebos's own draw.
    let s = settle(&pay(&s, P0, None));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(2)));
}

/// Erebos is a creature with devotion to black of five or more.
#[test]
fn erebos_bleak_hearted_is_a_creature_with_enough_devotion() {
    let build = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[EREBOS_BLEAK_HEARTED])
            .battlefield(P0, others)
            .build();
        let erebos = s.find_on_battlefield(P0, &EREBOS_BLEAK_HEARTED).unwrap();
        s.characteristics(erebos)
            .unwrap()
            .has_type(CardType::Creature)
    };
    // {3}{B} (1), Demon of Loathing {5}{B}{B} (2), Tymaret {B}{B} (2): five.
    assert!(!build(&[DEMON_OF_LOATHING]));
    assert!(build(&[DEMON_OF_LOATHING, TYMARET_CHOSEN_FROM_DEATH]));
}

/// Omen of the Dead: flash; returns a creature card; scry 2 for {2}{B}.
#[test]
fn omen_of_the_dead_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[OMEN_OF_THE_DEAD])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 4)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OMEN_OF_THE_DEAD,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        refused_targets(&s, vec![Target::Object(forest)]),
        "a creature card"
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = targets(&s, vec![Target::Object(bears)]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let omen = s.find_on_battlefield(P0, &OMEN_OF_THE_DEAD).unwrap();
    let i = ability_index(&s, omen, "Scry 2");
    let s = activate(&s, P0, omen, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &OMEN_OF_THE_DEAD).is_none());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Temple Thief: can't be blocked by enchanted or enchantment creatures.
#[test]
fn temple_thief_evades_enchantment_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEMPLE_THIEF])
        .battlefield(P1, &[NYXBORN_MARAUDER, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .attached(P1, &MINIONS_RETURN, P1, &SAVANNAH_LIONS)
        .build();
    let thief = s.find_on_battlefield(P0, &TEMPLE_THIEF).unwrap();
    let marauder = s.find_on_battlefield(P1, &NYXBORN_MARAUDER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[thief], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked_by = |blocker: ObjectId| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: thief,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(blocked_by(marauder), "an enchantment creature");
    assert!(blocked_by(lions), "an enchanted creature");
    assert!(!blocked_by(bears), "a plain creature");
}

/// Pays an escape cost from the pool, exiling `exiled` (rule 702.138a).
fn escape_paying(exiled: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

/// The cards in P0's graveyard other than `but`, the first `n` of them.
fn escape_others(s: &GameState, but: ObjectId, n: usize) -> Vec<ObjectId> {
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != but)
        .collect();
    others[..n].to_vec()
}

/// Escapes `card` from P0's graveyard with `n` other cards exiled, then
/// resolves the stack while nothing is asked.
fn escape_and_resolve(s: &GameState, card: &OracleId, n: usize, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).expect("in the graveyard");
    let exiled = escape_others(s, id, n);
    let mut s =
        cast_from(s, P0, id, targets, escape_paying(&exiled)).unwrap_or_else(|e| panic!("{e}"));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

const ESCAPE_FILLER: [OracleId; 8] = [
    FOREST, ISLAND, SWAMP, MOUNTAIN, FOREST, ISLAND, SWAMP, MOUNTAIN,
];

/// Woe Strider: "When this creature enters, create a 0/1 white Goat ...
/// This creature escapes with two +1/+1 counters on it."
#[test]
fn woe_strider_escapes_with_two_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[WOE_STRIDER])
        .graveyard(P0, &ESCAPE_FILLER[..4])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = escape_and_resolve(&s, &WOE_STRIDER, 4, vec![]);
    let strider = s.find_on_battlefield(P0, &WOE_STRIDER).expect("escaped");
    assert_eq!(s.power(strider), Some(5));
    assert!(s.permanents().any(|o| o.card.name == "Goat Token"));
}

/// Pharika's Spawn: "When it enters this way, each opponent sacrifices a
/// non-Gorgon creature of their choice" — only when it escaped.
#[test]
fn pharikas_spawn_makes_opponents_sacrifice_only_when_it_escaped() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[PHARIKAS_SPAWN])
        .graveyard(P0, &ESCAPE_FILLER[..3])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = escape_and_resolve(&s, &PHARIKAS_SPAWN, 3, vec![]);
    let spawn = s.find_on_battlefield(P0, &PHARIKAS_SPAWN).unwrap();
    assert_eq!(s.power(spawn), Some(5), "two +1/+1 counters");
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "sacrificed"
    );

    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PHARIKAS_SPAWN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let mut s = cast(&s, P0, &PHARIKAS_SPAWN, vec![], Payment::from_pool());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "cast from hand"
    );
}

/// Cling to Dust: "Exile target card from a graveyard. If it was a
/// creature card, you gain 3 life. Otherwise, you draw a card."
#[test]
fn cling_to_dust_escapes_and_gains_for_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[CLING_TO_DUST])
        .graveyard(P0, &ESCAPE_FILLER[..5])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let life = s.player(P0).life;
    let s = escape_and_resolve(&s, &CLING_TO_DUST, 5, vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).life, life + 3);
    assert!(s.player(P1).graveyard.is_empty());
}

/// Fruit of Tizerus: "Target player loses 2 life. Escape—{3}{B}, Exile
/// three other cards from your graveyard."
#[test]
fn fruit_of_tizerus_escapes() {
    let s = Scenario::new()
        .graveyard(P0, &[FRUIT_OF_TIZERUS])
        .graveyard(P0, &ESCAPE_FILLER[..3])
        .mana(P0, ManaType::Black, 4)
        .build();
    let life = s.player(P1).life;
    let s = escape_and_resolve(&s, &FRUIT_OF_TIZERUS, 3, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, life - 2);
}

/// Mogis's Favor: "Enchanted creature gets +2/-1."
#[test]
fn mogiss_favor_escapes_onto_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[MOGISS_FAVOR])
        .graveyard(P0, &ESCAPE_FILLER[..2])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = escape_and_resolve(&s, &MOGISS_FAVOR, 2, vec![Target::Object(bears)]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(1)));
}

/// Underworld Charger: "This creature can't block ... escapes with two
/// +1/+1 counters on it."
#[test]
fn underworld_charger_escapes_with_two_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[UNDERWORLD_CHARGER])
        .graveyard(P0, &ESCAPE_FILLER[..3])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = escape_and_resolve(&s, &UNDERWORLD_CHARGER, 3, vec![]);
    let charger = s.find_on_battlefield(P0, &UNDERWORLD_CHARGER).unwrap();
    assert_eq!(s.power(charger), Some(5));
}

/// Hateful Eidolon: "Whenever an enchanted creature dies, draw a card for
/// each Aura you controlled that was attached to it."
#[test]
fn hateful_eidolon_draws_for_each_of_your_auras_on_the_dead_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HATEFUL_EIDOLON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &MOGISS_FAVOR, P1, &GRIZZLY_BEARS)
        .attached(P1, &MOGISS_FAVOR, P1, &GRIZZLY_BEARS)
        .library(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).hand.len(), 1, "one Aura P0 controlled");
}
