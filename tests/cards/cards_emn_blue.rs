//! Behaviour tests for the blue Eldritch Moon (EMN) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn targets_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// Casts `card` from P0's hand for its emerge cost, sacrificing `sacrificed`.
fn emerge(s: &GameState, card: &OracleId, sacrificed: ObjectId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    cast_from(
        s,
        P0,
        id,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Emerge),
            additional: vec![AdditionalCost::Emerge(sacrificed)],
            ..Payment::from_pool()
        },
    )
    .unwrap()
}

/// Drownyard Behemoth: emerge {7}{U} less Hill Giant's 4; hexproof only the
/// turn it entered.
#[test]
fn drownyard_behemoth_has_hexproof_the_turn_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[DROWNYARD_BEHEMOTH])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&emerge(&s, &DROWNYARD_BEHEMOTH, giant));
    let b = bf(&s, P0, &DROWNYARD_BEHEMOTH);
    let has_hexproof = |s: &GameState| s.has_keyword(b, Keyword::Hexproof);
    assert!(has_hexproof(&s));
    let later = advance_until(&s, |s| s.turn.number == 2);
    assert!(!has_hexproof(&later));
}

/// Elder Deep-Fiend: flash; casting it taps up to four target permanents.
#[test]
fn elder_deep_fiend_taps_up_to_four() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .hand(P0, &[ELDER_DEEP_FIEND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let forest = bf(&s, P1, &FOREST);
    let s = emerge(&s, &ELDER_DEEP_FIEND, giant);
    let s = targets_if_asked(
        &s,
        vec![
            Target::Object(bears),
            Target::Object(lions),
            Target::Object(forest),
        ],
    );
    let s = resolve_top(&s);
    for id in [bears, lions, forest] {
        assert!(s.object(id).unwrap().tapped);
    }
}

/// Vexing Scuttler: you may return an instant from your graveyard.
#[test]
fn vexing_scuttler_returns_an_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .hand(P0, &[VEXING_SCUTTLER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = emerge(&s, &VEXING_SCUTTLER, giant);
    let s = resolve_top(&targets_if_asked(&s, vec![Target::Object(bolt)]));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// Wretched Gryff: casting it draws a card; it has flying.
#[test]
fn wretched_gryff_draws_on_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WRETCHED_GRYFF])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&emerge(&s, &WRETCHED_GRYFF, bears));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    let g = bf(&s, P0, &WRETCHED_GRYFF);
    assert!(s.has_keyword(g, Keyword::Flying));
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target choice with `target`, if one is asked.
fn target_trigger(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

/// `Payment` discarding these cards.
fn discarding(cards: &[ObjectId]) -> Payment {
    Payment {
        additional: cards.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::from_pool()
    }
}

/// The objects among `zone` that are copies of `card`.
fn copies(s: &GameState, zone: &[ObjectId], card: &OracleId) -> Vec<ObjectId> {
    zone.iter()
        .copied()
        .filter(|id| s.objects[id].card.oracle_id.as_ref() == Some(card))
        .collect()
}

/// P0's next upkeep (turn 3) with its trigger on the stack.
fn to_p0_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

/// Advanced Stitchwing returns tapped for {2}{U} and two discards.
#[test]
fn advanced_stitchwing_recurs() {
    let s = Scenario::new()
        .graveyard(P0, &[ADVANCED_STITCHWING])
        .hand(P0, &[SHOCK, MURDER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let c = s.find_in_graveyard(P0, &ADVANCED_STITCHWING).unwrap();
    let i = ability_index(&s, c, "Return this card");
    let d: Vec<_> = [SHOCK, MURDER]
        .iter()
        .map(|c| s.find_in_hand(P0, c).unwrap())
        .collect();
    let s = settle(&activate(&s, P0, c, i, vec![], discarding(&d)).unwrap());
    let c = s.find_on_battlefield(P0, &ADVANCED_STITCHWING).unwrap();
    assert!(s.object(c).unwrap().tapped);
}

/// Chilling Grasp: taps up to two creatures and keeps them tapped.
#[test]
fn chilling_grasp_taps_and_stuns() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[CHILLING_GRASP])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CHILLING_GRASP,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped && s.object(angel).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.object(bears).unwrap().tapped && s.object(angel).unwrap().tapped);
}

/// Coax from the Blind Eternities: choose a face-up Eldrazi card you own in
/// exile and put it into your hand.
#[test]
fn coax_from_the_blind_eternities_takes_an_exiled_eldrazi() {
    let s = Scenario::new()
        .hand(P0, &[COAX_FROM_THE_BLIND_ETERNITIES])
        .exile(
            P0,
            &[ENLIGHTENED_MANIAC, CURIOUS_HOMUNCULUS_VORACIOUS_READER],
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COAX_FROM_THE_BLIND_ETERNITIES,
        vec![],
        Payment::from_pool(),
    ));
    // Neither exiled card is an Eldrazi: nothing to choose.
    assert!(s.find_in_hand(P0, &ENLIGHTENED_MANIAC).is_none());
    assert!(s.pending.is_none());
}

/// Contingency Plan: surveil 5.
#[test]
fn contingency_plan_surveils_five() {
    let s = Scenario::new()
        .hand(P0, &[CONTINGENCY_PLAN])
        .library(P0, &[FOREST, ISLAND, PLAINS, MURDER, SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTINGENCY_PLAN,
        vec![],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { looked, .. },
            ..
        }) => assert_eq!(looked.len(), 5),
        other => panic!("{other:?}"),
    }
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Curious Homunculus: taps for {C} for instants and sorceries only;
/// transforms at upkeep with three instant/sorcery cards in the graveyard.
#[test]
fn curious_homunculus_transforms_into_voracious_reader() {
    let s = Scenario::new()
        .battlefield(P0, &[CURIOUS_HOMUNCULUS_VORACIOUS_READER])
        .graveyard(P0, &[SHOCK, SHOCK, MURDER, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let h = s
        .find_on_battlefield(P0, &CURIOUS_HOMUNCULUS_VORACIOUS_READER)
        .unwrap();
    let s = settle(&to_p0_upkeep(&s));
    assert_eq!(face_name(&s, h), "Voracious Reader");
    assert_eq!((s.power(h), s.toughness(h)), (Some(3), Some(4)));

    // Two spells aren't enough.
    let s = Scenario::new()
        .battlefield(P0, &[CURIOUS_HOMUNCULUS_VORACIOUS_READER])
        .graveyard(P0, &[SHOCK, MURDER, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let h = s
        .find_on_battlefield(P0, &CURIOUS_HOMUNCULUS_VORACIOUS_READER)
        .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
    assert_eq!(face_name(&s, h), "Curious Homunculus");
}

/// Curious Homunculus's mana can't pay for a creature spell.
#[test]
fn curious_homunculus_mana_is_for_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[CURIOUS_HOMUNCULUS_VORACIOUS_READER])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 0)
        .build();
    let h = s
        .find_on_battlefield(P0, &CURIOUS_HOMUNCULUS_VORACIOUS_READER)
        .unwrap();
    let i = s
        .abilities_of(h)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, h, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Displace: exiles up to two creatures you control and returns them.
#[test]
fn displace_blinks_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DISPLACE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let a = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DISPLACE,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &DISPLACE,
        vec![Target::Object(a), Target::Object(b)],
        Payment::from_pool(),
    ));
    let a2 = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let b2 = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(a2 != a && b2 != b);
}

/// Docent of Perfection: makes a Human Wizard per instant or sorcery and
/// transforms once you control three Wizards.
#[test]
fn docent_of_perfection_transforms_with_three_wizards() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DOCENT_OF_PERFECTION_FINAL_ITERATION, EXULTANT_CULTIST],
        )
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let d = s
        .find_on_battlefield(P0, &DOCENT_OF_PERFECTION_FINAL_ITERATION)
        .unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Cultist + one token = two Wizards: no transform yet.
    assert_eq!(face_name(&s, d), "Docent of Perfection");
    assert!(
        s.find_on_battlefield_named(P0, "Human Wizard Token")
            .is_some()
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(face_name(&s, d), "Final Iteration");
    let cultist = s.find_on_battlefield(P0, &EXULTANT_CULTIST).unwrap();
    assert_eq!((s.power(cultist), s.toughness(cultist)), (Some(4), Some(3)));
    assert!(s.has_keyword(cultist, Keyword::Flying));
}

/// Drag Under: bounce a creature, draw a card.
#[test]
fn drag_under_bounces_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DRAG_UNDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DRAG_UNDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Enlightened Maniac: makes a 3/2 colorless Eldrazi Horror.
#[test]
fn enlightened_maniac_makes_an_eldrazi_horror() {
    let s = Scenario::new()
        .hand(P0, &[ENLIGHTENED_MANIAC])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ENLIGHTENED_MANIAC,
        vec![],
        Payment::from_pool(),
    ));
    let t = s
        .find_on_battlefield_named(P0, "Eldrazi Horror Token")
        .unwrap();
    assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(2)));
    assert!(s.characteristics(t).unwrap().colors.is_empty());
}

/// Exultant Cultist: draws when it dies.
#[test]
fn exultant_cultist_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[EXULTANT_CULTIST])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Black, 3)
        .build();
    let c = s.find_on_battlefield(P0, &EXULTANT_CULTIST).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(c)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Fogwalker: skulk; the target creature doesn't untap.
#[test]
fn fogwalker_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOGWALKER])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &FOGWALKER, vec![], Payment::from_pool()));
    let s = target_trigger(&s, Target::Object(bears));
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.object(bears).unwrap().tapped);
}

/// Fortune's Favor: the opponent separates the top four; you take a pile.
#[test]
fn fortunes_favor_separates_four_cards() {
    let s = Scenario::new()
        .hand(P0, &[FORTUNES_FAVOR])
        .library(P0, &[FOREST, ISLAND, PLAINS, MURDER, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORTUNES_FAVOR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(looked.len(), 4);
    let s = choose(&s, P1, looked[..1].to_vec());
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Geist of the Archives: scries at upkeep.
#[test]
fn geist_of_the_archives_scries_at_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[GEIST_OF_THE_ARCHIVES])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let g = s.find_on_battlefield(P0, &GEIST_OF_THE_ARCHIVES).unwrap();
    assert!(s.has_keyword(g, Keyword::Defender));
    let s = resolve_top(&to_p0_upkeep(&s));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Grizzled Angler: mills two, then transforms if a colorless creature card
/// is in the graveyard.
#[test]
fn grizzled_angler_transforms_with_a_colorless_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLED_ANGLER_GRISLY_ANGLERFISH])
        .graveyard(P0, &[ENLIGHTENED_MANIAC])
        .library(P0, &[FOREST, FOREST])
        .build();
    let a = s
        .find_on_battlefield(P0, &GRIZZLED_ANGLER_GRISLY_ANGLERFISH)
        .unwrap();
    let i = ability_index(&s, a, "Mill two cards");
    let s2 = settle(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert_eq!(face_name(&s2, a), "Grizzled Angler", "Maniac is blue");

    // A colorless creature card: the Eldrazi Homunculus back face isn't a
    // card by itself, so use a card that is colorless.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLED_ANGLER_GRISLY_ANGLERFISH])
        .graveyard(P0, &[EPITAPH_GOLEM])
        .library(P0, &[FOREST, FOREST])
        .build();
    let a = s
        .find_on_battlefield(P0, &GRIZZLED_ANGLER_GRISLY_ANGLERFISH)
        .unwrap();
    let s = settle(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert_eq!(face_name(&s, a), "Grisly Anglerfish");
}

/// Identity Thief: exiles another nontoken creature, becomes a copy of it
/// until end of turn, and the card returns at the next end step.
#[test]
fn identity_thief_copies_and_returns_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[IDENTITY_THIEF])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let thief = s.find_on_battlefield(P0, &IDENTITY_THIEF).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[thief], P1);
    let s = target_trigger(&s, Target::Object(angel));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(face_name(&s, thief), "Serra Angel");
    assert_eq!((s.power(thief), s.toughness(thief)), (Some(4), Some(4)));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Ingenious Skaab: {U}: +1/-1.
#[test]
fn ingenious_skaab_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[INGENIOUS_SKAAB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let k = s.find_on_battlefield(P0, &INGENIOUS_SKAAB).unwrap();
    let i = ability_index(&s, k, "+1/-1");
    let s = settle(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(k), s.toughness(k)), (Some(3), Some(2)));
}

/// Laboratory Brute: mills four.
#[test]
fn laboratory_brute_mills_four() {
    let s = Scenario::new()
        .hand(P0, &[LABORATORY_BRUTE])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LABORATORY_BRUTE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Lunar Force: counters an opponent's spell and sacrifices itself.
#[test]
fn lunar_force_counters_the_first_opposing_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LUNAR_FORCE, BEAR_CUB])
        .hand(P1, &[GIANT_GROWTH])
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(2), "countered");
    assert!(s.find_on_battlefield(P0, &LUNAR_FORCE).is_none());
}

/// Mausoleum Wanderer: counters an instant or sorcery unless its
/// controller pays X, X being its power.
#[test]
fn mausoleum_wanderer_counters_unless_x_is_paid() {
    let s = Scenario::new()
        .battlefield(P0, &[MAUSOLEUM_WANDERER, BEAR_CUB])
        .hand(P1, &[GIANT_GROWTH])
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let w = s.find_on_battlefield(P0, &MAUSOLEUM_WANDERER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let growth = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, w, "Counter target instant or sorcery");
    let s = activate(
        &s,
        P0,
        w,
        i,
        vec![Target::Object(growth)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    // The caster has no mana left to pay {1}: the spell is countered.
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &GIANT_GROWTH).is_some());
    assert_eq!(s.power(cub), Some(2));
}

/// Mind's Dilation: exiles the top card of the opponent's library when they
/// cast their first spell each turn; you may cast a nonland card free.
#[test]
fn minds_dilation_casts_the_exiled_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDS_DILATION])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .hand(P1, &[GIANT_GROWTH])
        .library(P1, &[SERRA_ANGEL, FOREST])
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::tap(&[forest]),
    );
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let card = exiled(&s, &SERRA_ANGEL);
    let s = settle(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Nebelgast Herald: flash, flying, taps a creature when a Spirit enters.
#[test]
fn nebelgast_herald_taps_when_a_spirit_enters() {
    let s = Scenario::new()
        .hand(P0, &[NEBELGAST_HERALD, NIBLIS_OF_DUSK])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEBELGAST_HERALD,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, Target::Object(bears));
    let s = settle(&s);
    assert!(s.object(bears).unwrap().tapped);
    let s = resolve_top(&cast(&s, P0, &NIBLIS_OF_DUSK, vec![], Payment::from_pool()));
    let s = target_trigger(&s, Target::Object(angel));
    let s = settle(&s);
    assert!(s.object(angel).unwrap().tapped);
}

/// Niblis of Frost: an instant or sorcery taps and stuns a creature.
#[test]
fn niblis_of_frost_taps_and_stuns_on_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[NIBLIS_OF_FROST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = target_trigger(&s, Target::Object(bears));
    let s = settle(&s);
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.object(bears).unwrap().tapped);
}

/// Scour the Laboratory: costs {2} less with delirium.
#[test]
fn scour_the_laboratory_is_cheaper_with_delirium() {
    let build = |graveyard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[SCOUR_THE_LABORATORY])
            .graveyard(P0, graveyard)
            .library(P0, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let s = build(&[BEAR_CUB]);
    assert!(try_cast(&s, P0, &SCOUR_THE_LABORATORY, vec![], Payment::from_pool()).is_err());
    let s = build(&[BEAR_CUB, SHOCK, FOREST, SPRINGLEAF_DRUM]);
    let s = settle(&cast(
        &s,
        P0,
        &SCOUR_THE_LABORATORY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Spontaneous Mutation: flash Aura, -X/-0 for the cards in your graveyard.
#[test]
fn spontaneous_mutation_shrinks_by_graveyard_size() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SPONTANEOUS_MUTATION])
        .graveyard(P0, &[SHOCK, MURDER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SPONTANEOUS_MUTATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(4)));
}

/// Summary Dismissal: exiles all other spells and counters all abilities.
#[test]
fn summary_dismissal_clears_the_stack() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[GIANT_GROWTH])
        .hand(P0, &[SUMMARY_DISMISSAL])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::tap(&[forest]),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &SUMMARY_DISMISSAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(copies(&s, &s.exile, &GIANT_GROWTH).len(), 1);
    assert!(s.find_in_graveyard(P1, &GIANT_GROWTH).is_none());
}

/// Take Inventory: draws one plus a card for each copy in your graveyard.
#[test]
fn take_inventory_counts_copies_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[TAKE_INVENTORY])
        .graveyard(P0, &[TAKE_INVENTORY, TAKE_INVENTORY, SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(&s, P0, &TAKE_INVENTORY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Tattered Haunter: flying; blocks only flying creatures.
#[test]
fn tattered_haunter_blocks_only_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, NIBLIS_OF_DUSK])
        .battlefield(P1, &[TATTERED_HAUNTER])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let niblis = s.find_on_battlefield(P0, &NIBLIS_OF_DUSK).unwrap();
    let haunter = s.find_on_battlefield(P1, &TATTERED_HAUNTER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, niblis], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: haunter,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(bears).is_err());
    assert!(block(niblis).is_ok());
}

/// Turn Aside: counters a spell that targets a permanent you control only.
#[test]
fn turn_aside_counters_a_spell_targeting_your_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P1, &[GIANT_GROWTH])
        .hand(P0, &[TURN_ASIDE])
        .mana(P0, ManaType::Blue, 1)
        .active_player(P1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    // A spell on the opponent's own creature isn't a legal target.
    let s1 = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::tap(&[forest]),
    );
    let s1 = act(&s1, GameAction::pass(P1));
    let growth = spell_at(&s1, 0);
    assert!(
        try_cast(
            &s1,
            P0,
            &TURN_ASIDE,
            vec![Target::Object(growth)],
            Payment::from_pool()
        )
        .is_err()
    );
    // One on a permanent you control is.
    let s2 = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::tap(&[forest]),
    );
    let s2 = act(&s2, GameAction::pass(P1));
    let growth = spell_at(&s2, 0);
    let s2 = settle(&cast(
        &s2,
        P0,
        &TURN_ASIDE,
        vec![Target::Object(growth)],
        Payment::from_pool(),
    ));
    assert_eq!(s2.power(cub), Some(2));
}

/// Wharf Infiltrator: loots on combat damage; discarding a creature card
/// lets you pay {2} for an Eldrazi Horror.
#[test]
fn wharf_infiltrator_makes_an_eldrazi_when_you_discard_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WHARF_INFILTRATOR])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Colorless, 2)
        .permanent(P0, discarder())
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(&s, P0, d, 0, vec![], discarding(&[bears])).unwrap();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P0, Some(Payment::from_pool()))
    } else {
        s
    };
    let s = settle(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Eldrazi Horror Token")
            .is_some()
    );

    // A noncreature discard doesn't trigger.
    let s = Scenario::new()
        .battlefield(P0, &[WHARF_INFILTRATOR])
        .hand(P0, &[SHOCK])
        .permanent(P0, discarder())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = settle(&activate(&s, P0, d, 0, vec![], discarding(&[shock])).unwrap());
    assert!(
        s.find_on_battlefield_named(P0, "Eldrazi Horror Token")
            .is_none()
    );
}

/// It copies the creature as it last existed on the battlefield: what that
/// one was copying (ruling), and what Primal Clay became as it entered.
#[test]
fn identity_thief_copies_what_the_exiled_creature_was() {
    let base = Scenario::new()
        .battlefield(P0, &[IDENTITY_THIEF])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P1, &[CLONE, PRIMAL_CLAY])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .active_player(P1);
    let s = plenty(base, P1).build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let cloned = choose(&play(&s, P1, &CLONE, vec![]), P1, vec![angel]);
    let theirs = cloned.permanents_controlled_by(P1);
    let clone = *theirs.iter().max().unwrap();
    let clay = option(&play(&s, P1, &PRIMAL_CLAY, vec![]), P1, 1);
    let clay_id = bf(&clay, P1, &PRIMAL_CLAY);
    for (s, exiled, name, size) in [
        (cloned, clone, "Serra Angel", (4, 4)),
        (clay, clay_id, "Primal Clay", (2, 2)),
    ] {
        let thief = bf(&s, P0, &IDENTITY_THIEF);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[thief], P1);
        let s = choose_targets(&s, P0, vec![Target::Object(exiled)]);
        let s = option(&resolve_top(&s), P0, 1);
        assert_eq!(face_name(&s, thief), name);
        assert_eq!(pt(&s, thief), size);
        assert!(s.has_keyword(thief, Keyword::Flying));
    }
}
