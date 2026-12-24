//! Zendikar Rising (ZNR): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn settle(mut s: GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, p, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

// ----- Anticognition ---------------------------------------------------------------------

fn anticognition(p1_graveyard: usize, p1_spare_mana: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ANTICOGNITION])
        .graveyard(P1, &vec![FOREST; p1_graveyard])
        .unknown_library(P0, 5)
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Colorless, p1_spare_mana)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &ANTICOGNITION,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    (s, spell)
}

#[test]
fn anticognition_counters_unless_its_controller_pays_two() {
    let (s, _) = anticognition(0, 2);
    let s = resolve_top(&s);
    // Pay: the Bears resolve.
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    let paid = resolve_top(&paid);
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // Don't pay: countered.
    let declined = pay(&s, P1, None);
    assert!(declined.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn anticognition_with_eight_cards_in_their_graveyard_counters_and_scries() {
    let (s, _) = anticognition(8, 2);
    let s = resolve_top(&s);
    // No payment asked: countered, and its caster scries 2.
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn anticognition_targets_only_creature_and_planeswalker_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[ANTICOGNITION])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &ANTICOGNITION,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Bubble Snare ----------------------------------------------------------------------

#[test]
fn bubble_snare_kept_creature_doesn_t_untap() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::End)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .attached(P0, &BUBBLE_SNARE, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn bubble_snare_taps_the_creature_only_when_kicked() {
    for kicked in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[BUBBLE_SNARE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let payment = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &BUBBLE_SNARE,
            vec![Target::Object(bears)],
            payment,
        ));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.object(bears).unwrap().tapped, kicked);
    }
}

// ----- Charix, the Raging Isle -----------------------------------------------------------

#[test]
fn charix_grows_by_the_islands_and_loses_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARIX_THE_RAGING_ISLE, ISLAND, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let charix = s.find_on_battlefield(P0, &CHARIX_THE_RAGING_ISLE).unwrap();
    assert_eq!(pt(&s, charix), (Some(0), Some(17)));
    let i = ability_index(&s, charix, "gets +X/-X");
    let s = resolve_top(&activate(&s, P0, charix, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, charix), (Some(2), Some(15)));
}

#[test]
fn charix_taxes_opposing_spells_that_target_it() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[CHARIX_THE_RAGING_ISLE])
        .mana(P1, ManaType::Red, 1)
        .build();
    let charix = s.find_on_battlefield(P0, &CHARIX_THE_RAGING_ISLE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(charix)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[CHARIX_THE_RAGING_ISLE])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let charix = s.find_on_battlefield(P0, &CHARIX_THE_RAGING_ISLE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(charix)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Chilling Trap ---------------------------------------------------------------------

#[test]
fn chilling_trap_shrinks_and_draws_only_with_a_wizard() {
    for (wizard, draws) in [(true, 1), (false, 0)] {
        let field = if wizard {
            vec![CUNNING_GEYSERMAGE]
        } else {
            vec![GRIZZLY_BEARS]
        };
        let s = Scenario::new()
            .hand(P0, &[CHILLING_TRAP])
            .battlefield(P0, &field)
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CHILLING_TRAP,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert_eq!(pt(&s, giant), (Some(-1), Some(3)));
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

// ----- Cleric of Chill Depths ------------------------------------------------------------

#[test]
fn cleric_of_chill_depths_freezes_what_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CLERIC_OF_CHILL_DEPTHS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cleric = s.find_on_battlefield(P0, &CLERIC_OF_CHILL_DEPTHS).unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: giant,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, cleric, giant);
    let s = settle(s, P0, vec![]);
    // The Giant stays tapped through its controller's next untap step.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && s.turn.number > 1
            && s.turn.step == Step::PrecombatMain
            && s.turn.number >= 3
    });
    assert!(s.object(giant).unwrap().tapped);
}

// ----- Confounding Conundrum -------------------------------------------------------------

#[test]
fn confounding_conundrum_bounces_a_land_on_the_second_land_entering() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[FOREST, BEANSTALK_GIANT_FERTILE_FOOTSTEPS])
        .library(P1, &[ISLAND, GRIZZLY_BEARS])
        .battlefield(P0, &[CONFOUNDING_CONUNDRUM])
        .mana(P1, ManaType::Green, 3)
        .build();
    // The first land entering: nothing.
    let s = play_land(&s, P1, &FOREST);
    assert!(s.stack.is_empty());
    // A second one, from Fertile Footsteps.
    let card = s
        .find_in_hand(P1, &BEANSTALK_GIANT_FERTILE_FOOTSTEPS)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P1, card, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    let s = resolve_top(&s);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

#[test]
fn confounding_conundrum_ignores_your_own_lands() {
    let s = Scenario::new()
        .hand(P0, &[FOREST, ISLAND])
        .battlefield(P0, &[CONFOUNDING_CONUNDRUM])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty());
}

// ----- Cunning Geysermage ----------------------------------------------------------------

#[test]
fn cunning_geysermage_bounces_another_creature_only_when_kicked() {
    for kicked in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[CUNNING_GEYSERMAGE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let payment = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &CUNNING_GEYSERMAGE, vec![], payment));
        let s = settle(s, P0, vec![Target::Object(bears)]);
        assert_eq!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(), kicked);
    }
}

// ----- Deliberate ------------------------------------------------------------------------

#[test]
fn deliberate_scries_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[DELIBERATE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DELIBERATE, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Expedition Diviner ----------------------------------------------------------------

#[test]
fn expedition_diviner_draws_when_it_dies_only_with_another_wizard() {
    for (wizard, draws) in [(true, 1), (false, 0)] {
        let field = if wizard {
            vec![EXPEDITION_DIVINER, CUNNING_GEYSERMAGE]
        } else {
            vec![EXPEDITION_DIVINER, GRIZZLY_BEARS]
        };
        let s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &field)
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Red, 1)
            .build();
        let diviner = s.find_on_battlefield(P0, &EXPEDITION_DIVINER).unwrap();
        assert!(s.has_keyword(diviner, Keyword::Flying));
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(diviner)],
            Payment::from_pool(),
        ));
        let s = settle(s, P0, vec![]);
        assert!(s.find_in_graveyard(P0, &EXPEDITION_DIVINER).is_some());
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

/// Ruling (rule 603.10a): "if the only creatures you control are two
/// Expedition Diviners and both die at the same time, their abilities each
/// trigger": each looks back at the other as it was before the sweeper.
#[test]
fn two_expedition_diviners_dying_together_both_draw() {
    let s = Scenario::new()
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(P0, &[EXPEDITION_DIVINER, EXPEDITION_DIVINER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    let s = settle(s, P0, vec![]);
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "both Diviners and the Wrath"
    );
    assert_eq!(s.player(P0).hand.len(), 2, "each draws");
}

// ----- Field Research --------------------------------------------------------------------

#[test]
fn field_research_draws_two_or_three_if_kicked() {
    for (kicked, draws) in [(false, 2), (true, 3)] {
        let s = Scenario::new()
            .hand(P0, &[FIELD_RESEARCH])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let payment = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &FIELD_RESEARCH, vec![], payment));
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

// ----- Glacial Grasp ---------------------------------------------------------------------

#[test]
fn glacial_grasp_taps_mills_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[GLACIAL_GRASP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLACIAL_GRASP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Inscription of Insight ------------------------------------------------------------

#[test]
fn inscription_of_insight_chooses_one_mode_unkicked() {
    let s = Scenario::new()
        .hand(P0, &[INSCRIPTION_OF_INSIGHT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &INSCRIPTION_OF_INSIGHT,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

#[test]
fn inscription_of_insight_kicked_chooses_any_number() {
    let s = Scenario::new()
        .hand(P0, &[INSCRIPTION_OF_INSIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &INSCRIPTION_OF_INSIGHT).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(giant), Target::Player(P0)])
                .payment(kicked_pool())
                .modes(vec![0, 2])
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    // An Illusion as big as my hand (the Bears).
    let illusion = s
        .find_on_battlefield_named(P0, "Illusion Token")
        .expect("an Illusion");
    assert_eq!(pt(&s, illusion), (Some(1), Some(1)));
}

#[test]
fn inscription_of_insight_refuses_several_modes_unkicked() {
    let s = Scenario::new()
        .hand(P0, &[INSCRIPTION_OF_INSIGHT])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_hand(P0, &INSCRIPTION_OF_INSIGHT).unwrap();
    let r = apply(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .modes(vec![1, 2])
            .targets(vec![Target::Player(P0)])
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

// ----- Jace, Mirror Mage -----------------------------------------------------------------

#[test]
fn jace_mirror_mage_scries_and_loses_loyalty_by_the_drawn_card() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_MIRROR_MAGE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_MIRROR_MAGE).unwrap();
    let i = ability_index(&s, jace, "Draw a card and reveal");
    let zero = resolve_top(&activate(&s, P0, jace, i, vec![], Payment::default()).unwrap());
    // Bears have mana value 2.
    assert_eq!(zero.object(jace).unwrap().counter(&CounterKind::Loyalty), 2);
    let j = ability_index(&s, jace, "Scry 2");
    let plus = resolve_top(&activate(&s, P0, jace, j, vec![], Payment::default()).unwrap());
    let plus = keep_all(&plus);
    assert_eq!(plus.object(jace).unwrap().counter(&CounterKind::Loyalty), 5);
}

/// Two draws replacing the one: no card is "that card".
#[test]
fn jace_mirror_mage_loses_no_loyalty_for_a_replaced_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_MIRROR_MAGE, THOUGHT_REFLECTION])
        .library(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_MIRROR_MAGE).unwrap();
    let i = ability_index(&s, jace, "Draw a card and reveal");
    let s = resolve_top(&activate(&s, P0, jace, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 4);
}

#[test]
fn jace_mirror_mage_kicked_makes_a_nonlegendary_copy_with_one_loyalty() {
    let s = Scenario::new()
        .hand(P0, &[JACE_MIRROR_MAGE])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &JACE_MIRROR_MAGE, vec![], kicked_pool()));
    let s = resolve_top(&s);
    let jaces: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Jace, Mirror Mage")
        .map(|o| o.id)
        .collect();
    assert_eq!(jaces.len(), 2, "the original and its token copy");
    let loyalties: Vec<u32> = jaces
        .iter()
        .map(|id| s.object(*id).unwrap().counter(&CounterKind::Loyalty))
        .collect();
    assert!(
        loyalties.contains(&4) && loyalties.contains(&1),
        "{loyalties:?}"
    );
}

// ----- Living Tempest --------------------------------------------------------------------

#[test]
fn living_tempest_has_flash_and_flying() {
    let s = Scenario::new().battlefield(P0, &[LIVING_TEMPEST]).build();
    let t = s.find_on_battlefield(P0, &LIVING_TEMPEST).unwrap();
    assert!(s.has_keyword(t, Keyword::Flash));
    assert!(s.has_keyword(t, Keyword::Flying));
}

// ----- Lullmage's Domination -------------------------------------------------------------

#[test]
fn lullmages_domination_steals_a_creature_with_mana_value_x() {
    let s = Scenario::new()
        .hand(P0, &[LULLMAGES_DOMINATION])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // X = 2: the Giant (mana value 4) is illegal.
    let card = s.find_in_hand(P0, &LULLMAGES_DOMINATION).unwrap();
    let wrong = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(giant)])
            .x(2)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(wrong.is_err());
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &LULLMAGES_DOMINATION,
        vec![Target::Object(bears)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn lullmages_domination_costs_three_less_against_a_full_graveyard() {
    for (graveyard, ok) in [(8, true), (7, false)] {
        let s = Scenario::new()
            .hand(P0, &[LULLMAGES_DOMINATION])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .graveyard(P1, &vec![FOREST; graveyard])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let card = s.find_in_hand(P0, &LULLMAGES_DOMINATION).unwrap();
        let r = apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bears)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), ok, "{graveyard} cards");
    }
}

// ----- Maddening Cacophony ---------------------------------------------------------------

#[test]
fn maddening_cacophony_mills_eight_or_half_the_library_when_kicked() {
    for (kicked, milled) in [(false, 8), (true, 11)] {
        let s = Scenario::new()
            .hand(P0, &[MADDENING_CACOPHONY])
            .unknown_library(P1, 21)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let payment = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &MADDENING_CACOPHONY, vec![], payment));
        assert_eq!(s.player(P1).graveyard.len(), milled, "kicked {kicked}");
    }
}

// ----- Master of Winds -------------------------------------------------------------------

#[test]
fn master_of_winds_loots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[MASTER_OF_WINDS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASTER_OF_WINDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Two drawn, one to discard.
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn master_of_winds_may_flip_its_size_when_you_cast_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[OPT])
        .battlefield(P0, &[MASTER_OF_WINDS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let master = s.find_on_battlefield(P0, &MASTER_OF_WINDS).unwrap();
    assert_eq!(pt(&s, master), (Some(1), Some(4)));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // "You may": yes, then 4/1.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert_eq!(pt(&s, master), (Some(4), Some(1)));
}

// ----- Merfolk Falconer, Risen Riptide, Roost of Drakes ----------------------------------

#[test]
fn kicked_spell_payoffs_trigger_only_on_kicked_spells() {
    let s = Scenario::new()
        .hand(P0, &[FIELD_RESEARCH, FIELD_RESEARCH])
        .battlefield(P0, &[MERFOLK_FALCONER, RISEN_RIPTIDE, ROOST_OF_DRAKES])
        .unknown_library(P0, 12)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let riptide = s.find_on_battlefield(P0, &RISEN_RIPTIDE).unwrap();
    // Unkicked: nothing triggers.
    let plain = cast(&s, P0, &FIELD_RESEARCH, vec![], Payment::from_pool());
    assert_eq!(plain.stack.len(), 1);
    let plain = resolve_top(&plain);
    assert_eq!(pt(&plain, riptide), (Some(0), Some(5)));
    // Kicked: scry 2, Riptide 5/5 and a Drake.
    let kicked = cast(&plain, P0, &FIELD_RESEARCH, vec![], kicked_pool());
    assert_eq!(kicked.stack.len(), 4);
    let mut s = kicked;
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            }) => keep_all(&s),
            _ if !s.stack.is_empty() => resolve_top(&s),
            _ => break,
        };
    }
    assert_eq!(count_named(&s, P0, "Drake Token"), 1);
    assert_eq!(pt(&s, riptide), (Some(5), Some(5)));
}

#[test]
fn roost_of_drakes_makes_a_drake_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[ROOST_OF_DRAKES])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &ROOST_OF_DRAKES, vec![], kicked_pool()));
    let s = resolve_top(&s);
    let drake = s
        .find_on_battlefield_named(P0, "Drake Token")
        .expect("a Drake");
    assert_eq!(pt(&s, drake), (Some(2), Some(2)));
    assert!(s.has_keyword(drake, Keyword::Flying));
}

// ----- Merfolk Windrobber ----------------------------------------------------------------

#[test]
fn merfolk_windrobber_mills_on_damage_and_sacrifices_for_a_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MERFOLK_WINDROBBER])
        .unknown_library(P1, 5)
        .build();
    let robber = s.find_on_battlefield(P0, &MERFOLK_WINDROBBER).unwrap();
    assert!(s.has_keyword(robber, Keyword::Flying));
    let s = attack(&s, P0, &[robber], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = settle(s, P0, vec![]);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

#[test]
fn merfolk_windrobber_sacrifices_only_against_eight_cards() {
    for (cards, ok) in [(8, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[MERFOLK_WINDROBBER])
            .graveyard(P1, &vec![FOREST; cards])
            .unknown_library(P0, 3)
            .build();
        let robber = s.find_on_battlefield(P0, &MERFOLK_WINDROBBER).unwrap();
        let i = ability_index(&s, robber, "Sacrifice this creature");
        let r = activate(&s, P0, robber, i, vec![], Payment::default());
        assert_eq!(r.is_ok(), ok, "{cards} cards");
        if let Ok(r) = r {
            let r = resolve_top(&r);
            assert_eq!(r.player(P0).hand.len(), 1);
        }
    }
}

// ----- Ruin Crab -------------------------------------------------------------------------

#[test]
fn ruin_crab_mills_the_opponent_on_landfall() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[RUIN_CRAB])
        .unknown_library(P1, 6)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = settle(s, P0, vec![]);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

// ----- Sea Gate Stormcaller --------------------------------------------------------------

#[test]
fn sea_gate_stormcaller_copies_the_next_cheap_spell_once_or_twice_if_kicked() {
    for (kicked, draws) in [(false, 2), (true, 3)] {
        let s = Scenario::new()
            .hand(P0, &[SEA_GATE_STORMCALLER, OPT])
            .unknown_library(P0, 12)
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Colorless, 6)
            .build();
        let payment = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &SEA_GATE_STORMCALLER, vec![], payment));
        let s = resolve_top(&s);
        let mut s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
        for _ in 0..12 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Scry { .. },
                    ..
                }) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                _ => break,
            };
        }
        assert_eq!(s.player(P0).hand.len(), draws, "kicked {kicked}");
    }
}

// ----- Shell Shield ----------------------------------------------------------------------

#[test]
fn shell_shield_adds_toughness_and_hexproof_when_kicked() {
    for kicked in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[SHELL_SHIELD])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let payment = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHELL_SHIELD,
            vec![Target::Object(bears)],
            payment,
        ));
        assert_eq!(pt(&s, bears), (Some(2), Some(5)));
        assert_eq!(s.has_keyword(bears, Keyword::Hexproof), kicked);
    }
}

// ----- Skyclave Squid --------------------------------------------------------------------

#[test]
fn skyclave_squid_attacks_only_after_a_land_enters() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[SKYCLAVE_SQUID])
        .build();
    let squid = s.find_on_battlefield(P0, &SKYCLAVE_SQUID).unwrap();
    assert!(s.has_keyword(squid, Keyword::Defender));
    let s = play_land(&s, P0, &FOREST);
    let s = settle(s, P0, vec![]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[squid], P1);
    assert!(s.object(squid).unwrap().is_attacking());
}

#[test]
fn skyclave_squid_can_t_attack_without_a_land() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SKYCLAVE_SQUID])
        .build();
    let squid = s.find_on_battlefield(P0, &SKYCLAVE_SQUID).unwrap();
    let r = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: squid,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

// ----- Sure-Footed Infiltrator -----------------------------------------------------------

#[test]
fn sure_footed_infiltrator_is_unblockable_by_tapping_another_rogue_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SURE_FOOTED_INFILTRATOR, MERFOLK_WINDROBBER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let inf = s.find_on_battlefield(P0, &SURE_FOOTED_INFILTRATOR).unwrap();
    let robber = s.find_on_battlefield(P0, &MERFOLK_WINDROBBER).unwrap();
    let i = ability_index(&s, inf, "can't be blocked");
    let s = activate(
        &s,
        P0,
        inf,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![robber])],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(robber).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[inf], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = settle(s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Tazeem Roilmage -------------------------------------------------------------------

#[test]
fn tazeem_roilmage_returns_an_instant_or_sorcery_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[TAZEEM_ROILMAGE])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(&s, P0, &TAZEEM_ROILMAGE, vec![], kicked_pool()));
    let s = settle(s, P0, vec![Target::Object(bolt)]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Windrider Wizard ------------------------------------------------------------------

#[test]
fn windrider_wizard_loots_for_instants_sorceries_and_wizards() {
    let s = Scenario::new()
        .hand(P0, &[OPT, GRIZZLY_BEARS])
        .battlefield(P0, &[WINDRIDER_WIZARD])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let wizard = s.find_on_battlefield(P0, &WINDRIDER_WIZARD).unwrap();
    assert!(s.has_keyword(wizard, Keyword::Flying));
    // A Bear: no trigger.
    let bears_cast = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears_cast.stack.len(), 1);
    // An instant: "you may draw, if you do discard".
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Zulaport Duelist ------------------------------------------------------------------

#[test]
fn zulaport_duelist_shrinks_a_creature_and_mills_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[ZULAPORT_DUELIST])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZULAPORT_DUELIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(s, P0, vec![Target::Object(giant)]);
    assert_eq!(pt(&s, giant), (Some(1), Some(3)));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    let duelist = s.find_on_battlefield(P0, &ZULAPORT_DUELIST).unwrap();
    assert!(s.has_keyword(duelist, Keyword::Flash));
}

fn cast_skydiver(s: &GameState, x: u32, kicked: bool) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &THIEVING_SKYDIVER).unwrap();
    let mut payment = Payment::from_pool();
    if kicked {
        payment.additional = vec![AdditionalCost::Kicker { times: 1 }];
    }
    apply(
        s,
        GameAction::cast(P0, card).x(x).payment(payment).build(),
        &ApplyFlags::NONE,
    )
}

/// Thieving Skydiver: "Kicker {X}. X can't be 0." and "When this creature
/// enters, if it was kicked, gain control of target artifact with mana
/// value X or less. If that artifact is an Equipment, attach it to this
/// creature." (rules 702.33a, 107.3a)
#[test]
fn thieving_skydiver_steals_and_equips_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[THIEVING_SKYDIVER])
        .battlefield(P1, &[SHORT_SWORD, ORNITHOPTER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    assert!(
        queries::cast_info(&s, s.find_in_hand(P0, &THIEVING_SKYDIVER).unwrap(), false)
            .unwrap()
            .has_x
    );
    assert!(cast_skydiver(&s, 0, true).is_err(), "X can't be 0");
    assert!(cast_skydiver(&s, 1, false).is_err(), "no X without kicker");
    let sword = s.find_on_battlefield(P1, &SHORT_SWORD).unwrap();
    let s = resolve_top(&cast_skydiver(&s, 1, true).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(sword)]);
    let s = resolve_top(&s);
    let diver = s.find_on_battlefield(P0, &THIEVING_SKYDIVER).unwrap();
    assert_eq!(s.object(sword).unwrap().controller, P0);
    assert_eq!(s.object(sword).unwrap().attached_to, Some(diver));
}

/// Thieving Skydiver unkicked: no trigger.
#[test]
fn thieving_skydiver_unkicked_steals_nothing() {
    let s = Scenario::new()
        .hand(P0, &[THIEVING_SKYDIVER])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast_skydiver(&s, 0, false).unwrap());
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}

// ---------------------------------------------------------------------------
// Modal double-faced cards, blue fronts (rule 712.9)

/// Plays `card`'s land face from hand and checks it: the front face can't be
/// played as a land, the face enters (tapped unless a paid-life choice is
/// answered "pay"), and it taps for `mana`.
fn land_face(card: &OracleId, name: &str, mana: ManaType, pays_life: bool) {
    let s = Scenario::new().hand(P0, std::slice::from_ref(card)).build();
    let id = s.find_in_hand(P0, card).unwrap();
    assert!(apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE).is_err());
    let played = act(&s, GameAction::play_land(P0, id).back_face(true).build());
    let (s, tapped) = if pays_life {
        // "You may pay 3 life. If you don't, it enters tapped."
        let paid = option(&played, P0, 1);
        assert_eq!(paid.player(P0).life, 17);
        let declined = option(&played, P0, 0);
        assert_eq!(declined.player(P0).life, 20);
        let land = declined.find_on_battlefield(P0, card).unwrap();
        assert!(declined.object(land).unwrap().tapped);
        (paid, false)
    } else {
        (played, true)
    };
    let land = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, land), name);
    assert_eq!(s.object(land).unwrap().tapped, tapped);
    assert_eq!(s.lands_played_this_turn(P0), 1);
    let mut s = s;
    s.object_mut(land).unwrap().tapped = false;
    // The mana ability is the face's last ability.
    let last = s.abilities_of(land).len() - 1;
    let s = activate(&s, P0, land, last, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(mana), 1, "{name}");
}

#[test]
fn blue_modal_lands_enter_tapped_and_tap_for_blue() {
    land_face(
        &BEYEEN_VEIL_BEYEEN_COAST,
        "Beyeen Coast",
        ManaType::Blue,
        false,
    );
    land_face(
        &GLASSPOOL_MIMIC_GLASSPOOL_SHORE,
        "Glasspool Shore",
        ManaType::Blue,
        false,
    );
    land_face(
        &JWARI_DISRUPTION_JWARI_RUINS,
        "Jwari Ruins",
        ManaType::Blue,
        false,
    );
    land_face(
        &SILUNDI_VISION_SILUNDI_ISLE,
        "Silundi Isle",
        ManaType::Blue,
        false,
    );
    land_face(
        &UMARA_WIZARD_UMARA_SKYFALLS,
        "Umara Skyfalls",
        ManaType::Blue,
        false,
    );
}

#[test]
fn sea_gate_reborn_pays_life_or_enters_tapped() {
    land_face(
        &SEA_GATE_RESTORATION_SEA_GATE_REBORN,
        "Sea Gate, Reborn",
        ManaType::Blue,
        true,
    );
}

#[test]
fn beyeen_veil_shrinks_only_your_opponents_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BEYEEN_VEIL_BEYEEN_COAST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEYEEN_VEIL_BEYEEN_COAST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(3)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(0), Some(2)));
}

#[test]
fn glasspool_mimic_may_enter_as_a_copy_of_your_creature() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GLASSPOOL_MIMIC_GLASSPOOL_SHORE])
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLASSPOOL_MIMIC_GLASSPOOL_SHORE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    // Only a creature you control: the opponent's Angel is no option.
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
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
    let copied = choose(&s, P0, vec![giant]);
    let copy = copied
        .find_all_on_battlefield(P0, &HILL_GIANT)
        .into_iter()
        .find(|id| *id != giant)
        .unwrap();
    let c = copied.characteristics(copy).unwrap();
    assert!(c.has_subtype("Giant") && c.has_subtype("Shapeshifter") && c.has_subtype("Rogue"));
    assert_eq!(copied.power(copy), Some(3));

    // Declined, it is a 0/0 and dies.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLASSPOOL_MIMIC_GLASSPOOL_SHORE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(
        s.find_on_battlefield(P0, &GLASSPOOL_MIMIC_GLASSPOOL_SHORE)
            .is_none()
    );
}

#[test]
fn jwari_disruption_counters_unless_one_is_paid() {
    let build = || {
        Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[JWARI_DISRUPTION_JWARI_RUINS])
            .mana(P0, ManaType::Red, 2)
            .mana(P1, ManaType::Blue, 2)
            .build()
    };
    let go = || {
        let s = build();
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
            &JWARI_DISRUPTION_JWARI_RUINS,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    let s = go();
    let countered = pay(&s, P0, None);
    assert!(countered.stack.is_empty());
    assert!(countered.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(countered.player(P1).life, 20);
    let paid = resolve_top(&pay(&s, P0, Some(Payment::from_pool())));
    assert_eq!(paid.player(P1).life, 17);
}

#[test]
fn sea_gate_restoration_draws_for_the_hand_plus_one() {
    let s = Scenario::new()
        .hand(P0, &[SEA_GATE_RESTORATION_SEA_GATE_REBORN, FOREST, ISLAND])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEA_GATE_RESTORATION_SEA_GATE_REBORN,
        vec![],
        Payment::from_pool(),
    ));
    // Two cards in hand once it resolves: draw three.
    assert_eq!(s.player(P0).hand.len(), 5);
    assert_eq!(s.max_hand_size(P0).unwrap_or(usize::MAX), usize::MAX);
}

#[test]
fn silundi_vision_takes_an_instant_or_sorcery_from_the_top_six() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SILUNDI_VISION_SILUNDI_ISLE])
            .library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                    FOREST,
                    ISLAND,
                    SWAMP,
                    MOUNTAIN,
                    PLAINS,
                ],
            )
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILUNDI_VISION_SILUNDI_ISLE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).library.len(), 6);

    // Declining takes nothing.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILUNDI_VISION_SILUNDI_ISLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 7);
}

#[test]
fn umara_wizard_flies_after_an_instant_sorcery_or_wizard_spell() {
    for (spell, flies) in [
        (LIGHTNING_BOLT, true),
        (WINDRIDER_WIZARD, true),
        (GRIZZLY_BEARS, false),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&spell))
            .battlefield(P0, &[UMARA_WIZARD_UMARA_SKYFALLS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Green, 2)
            .build();
        let wizard = s
            .find_on_battlefield(P0, &UMARA_WIZARD_UMARA_SKYFALLS)
            .unwrap();
        assert!(!s.has_keyword(wizard, Keyword::Flying));
        let targets = if spell == LIGHTNING_BOLT {
            vec![Target::Player(P1)]
        } else {
            vec![]
        };
        let s = cast(&s, P0, &spell, targets, Payment::from_pool());
        let mut s = s;
        while !s.stack.is_empty() && s.pending.is_none() {
            s = resolve_top(&s);
        }
        assert_eq!(s.has_keyword(wizard, Keyword::Flying), flies, "{spell}");
        assert_eq!((s.power(wizard), s.toughness(wizard)), (Some(4), Some(3)));
    }
}

// ----- Party cards -----------------------------------------------------------------------------

fn party_member(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", subtypes, 1, 1)
}

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Cascade Seer: scry X, X the number of creatures in your party.
#[test]
fn cascade_seer_scries_the_party_size() {
    let s = Scenario::new()
        .permanent(P0, party_member("Test Cleric", &["Cleric"]))
        .hand(P0, &[CASCADE_SEER])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle_stack(&cast(&s, P0, &CASCADE_SEER, vec![], Payment::from_pool()));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 2, "the Seer (Wizard) and the Cleric"),
        other => panic!("{other:?}"),
    }
}

fn concerted(spare: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, party_member("Test Cleric", &["Cleric"]))
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P0, &[CONCERTED_DEFENSE])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, spare)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &CONCERTED_DEFENSE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    (s, spell)
}

/// Concerted Defense: counter a noncreature spell unless its controller pays {1} plus {1} per party member.
#[test]
fn concerted_defense_taxes_one_plus_the_party() {
    let (s, _) = concerted(2);
    let s = resolve_top(&s);
    // One party member: {2}. Paying lets the Bolt through.
    let paid = resolve_top(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 17);
    let declined = pay(&s, P1, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

#[test]
fn concerted_defense_cant_be_paid_short() {
    let (s, _) = concerted(1);
    let s = resolve_top(&s);
    // Only {1} floats: the tax is {2}.
    let r = apply(
        &s,
        GameAction::PayCost {
            player: P1,
            payment: Some(Payment::from_pool()),
        },
        &ApplyFlags::NONE,
    );
    assert!(r.is_err() || r.unwrap().player(P0).life == 20);
}

#[test]
fn concerted_defense_ignores_creature_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CONCERTED_DEFENSE])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &CONCERTED_DEFENSE,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Seafloor Stalker: the ability costs {1} less for each creature in your party; it grows and can't be blocked.
#[test]
fn seafloor_stalker_discounts_its_ability_and_evades() {
    let build = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[SEAFLOOR_STALKER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    // The Stalker is a Rogue: a party of one, so {3}{U}.
    let s = build(2);
    let st = s.find_on_battlefield(P0, &SEAFLOOR_STALKER).unwrap();
    let i = ability_index(&s, st, "can't be blocked");
    assert!(activate(&s, P0, st, i, vec![], Payment::from_pool()).is_err());
    let s = build(3);
    let st = s.find_on_battlefield(P0, &SEAFLOOR_STALKER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&activate(&s, P0, st, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(st), Some(3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[st], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: st,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "can't be blocked this turn");
}

/// Skyclave Plunder: look at the top three plus the party size, three into your hand.
#[test]
fn skyclave_plunder_looks_at_three_plus_the_party() {
    let s = Scenario::new()
        .permanent(P0, party_member("Test Cleric", &["Cleric"]))
        .hand(P0, &[SKYCLAVE_PLUNDER])
        .library(P0, &[FOREST, MOUNTAIN, PLAINS, ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKYCLAVE_PLUNDER,
        vec![],
        Payment::from_pool(),
    ));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::ChooseCards {
                    candidates,
                    min,
                    max,
                    ..
                },
            ..
        }) => {
            assert_eq!((*min, *max), (3, 3));
            candidates.clone()
        }
        other => panic!("{other:?}"),
    };
    assert_eq!(candidates.len(), 4, "three plus one party member");
    let s = choose(&s, P0, candidates[..3].to_vec());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Coralhelm Chronicler: loots whenever you cast a kicked spell.
#[test]
fn coralhelm_chronicler_loots_for_kicked_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CORALHELM_CHRONICLER])
        .hand(P0, &[SKYCLAVE_RELIC, SPARE_SUPPLIES])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let plain = cast(&s, P0, &SPARE_SUPPLIES, vec![], Payment::from_pool());
    assert_eq!(plain.stack.len(), 1, "no trigger for an unkicked spell");
    let s = cast(&s, P0, &SKYCLAVE_RELIC, vec![], kicked());
    assert_eq!(s.stack.len(), 2, "the spell and the loot trigger");
}

/// Coralhelm Chronicler: on entering, may take a card with a kicker ability from the top five.
#[test]
fn coralhelm_chronicler_finds_a_kicker_card() {
    let s = Scenario::new()
        .hand(P0, &[CORALHELM_CHRONICLER])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                SKYCLAVE_RELIC,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle_stack(&cast(
        &s,
        P0,
        &CORALHELM_CHRONICLER,
        vec![],
        Payment::from_pool(),
    ));
    let relic = find_in_library(&s, P0, &SKYCLAVE_RELIC).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![relic]);
    assert!(s.find_in_hand(P0, &SKYCLAVE_RELIC).is_some());
}

/// Nimble Trapfinder: unblockable once another party-type creature entered under your control this turn.
#[test]
fn nimble_trapfinder_evades_after_a_party_member_enters() {
    for (enter, blockable) in [(false, true), (true, false)] {
        let mut b = Scenario::new()
            .battlefield(P0, &[NIMBLE_TRAPFINDER])
            .battlefield(P1, &[GRIZZLY_BEARS]);
        if enter {
            b = b.card_in_hand(P0, party_member("Test Cleric", &["Cleric"]));
        }
        let s = b.mana(P0, ManaType::Colorless, 1).build();
        let s = if enter {
            settle_stack(&cast(
                &s,
                P0,
                &OracleId::new("Test Cleric"),
                vec![],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let t = s.find_on_battlefield(P0, &NIMBLE_TRAPFINDER).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[t], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let r = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: t,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), blockable, "entered: {enter}");
    }
}

/// Nimble Trapfinder: it doesn't count itself entering.
#[test]
fn nimble_trapfinder_does_not_count_itself() {
    let s = Scenario::new()
        .hand(P0, &[NIMBLE_TRAPFINDER])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-haste"), "Test Haste", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ),
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle_stack(&cast(
        &s,
        P0,
        &NIMBLE_TRAPFINDER,
        vec![],
        Payment::from_pool(),
    ));
    let t = s.find_on_battlefield(P0, &NIMBLE_TRAPFINDER).unwrap();
    // Haste, so it can attack the turn it entered.
    let s = settle_stack(&cast(
        &s,
        P0,
        &OracleId::new("test-haste"),
        vec![Target::Object(t)],
        Payment::default(),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[t], P1);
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
                    attacker: t
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    );
}

/// Nimble Trapfinder: with a full party, creatures gain a combat-damage draw ability until end of turn.
#[test]
fn nimble_trapfinder_grants_card_draw_with_a_full_party() {
    let s = Scenario::new()
        .battlefield(P0, &[NIMBLE_TRAPFINDER])
        .permanent(P0, party_member("Test Cleric", &["Cleric"]))
        .permanent(P0, party_member("Test Warrior", &["Warrior"]))
        .permanent(P0, party_member("Test Wizard", &["Wizard"]))
        .library(P0, &[FOREST, FOREST])
        .build();
    let t = s.find_on_battlefield(P0, &NIMBLE_TRAPFINDER).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = settle_stack(&s);
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[t], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle_stack(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

// ----- Exact wording and rulings ---------------------------------------------------------

/// Cunning Geysermage: "other target creature" can't be itself.
#[test]
fn cunning_geysermage_can_t_target_itself() {
    let s = Scenario::new()
        .hand(P0, &[CUNNING_GEYSERMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CUNNING_GEYSERMAGE, vec![], kicked_pool()));
    let mage = s.find_on_battlefield(P0, &CUNNING_GEYSERMAGE).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mage)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Master of Winds: a Wizard spell triggers it, and the other size works.
#[test]
fn master_of_winds_triggers_on_a_wizard_spell_and_can_pick_either_size() {
    for (pick, expected) in [(0, (Some(4), Some(1))), (1, (Some(1), Some(4)))] {
        let s = Scenario::new()
            .hand(P0, &[SEA_GATE_STORMCALLER])
            .battlefield(P0, &[MASTER_OF_WINDS])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let master = s.find_on_battlefield(P0, &MASTER_OF_WINDS).unwrap();
        let s = cast(&s, P0, &SEA_GATE_STORMCALLER, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = option(&s, P0, 1);
        let s = option(&s, P0, pick);
        assert_eq!(pt(&s, master), expected);
    }
}

/// Inscription of Insight, mode 2: scry 2, then draw two cards.
#[test]
fn inscription_of_insight_scries_then_draws_in_mode_two() {
    let s = Scenario::new()
        .hand(P0, &[INSCRIPTION_OF_INSIGHT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &INSCRIPTION_OF_INSIGHT,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Sea Gate Stormcaller: a spell with mana value 3 isn't copied and doesn't
/// use up the permission; the next cheap one is.
#[test]
fn sea_gate_stormcaller_skips_expensive_spells() {
    let big = CardDefinition::instant(OracleId::new("test-big"), "Test Big", "{3}")
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .hand(P0, &[SEA_GATE_STORMCALLER, OPT])
        .card_in_hand(P0, big)
        .unknown_library(P0, 12)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEA_GATE_STORMCALLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-big"),
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no copy");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "OPT and the drawn card");
    let mut s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the copy is on the stack");
    for _ in 0..12 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            }) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            _ => break,
        };
    }
    assert_eq!(s.player(P0).hand.len(), 3, "the card plus two OPT draws");
}

/// Thieving Skydiver: the artifact's mana value must be X or less, and a
/// non-Equipment stays unattached.
#[test]
fn thieving_skydiver_refuses_a_costly_artifact_and_leaves_others_unattached() {
    let costly = CardDefinition::artifact(OracleId::new("test-costly"), "Costly Gizmo", "{3}");
    let s = Scenario::new()
        .hand(P0, &[THIEVING_SKYDIVER])
        .battlefield(P1, &[ORNITHOPTER])
        .permanent(P1, costly)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let gizmo = s.find_on_battlefield_named(P1, "Costly Gizmo").unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast_skydiver(&s, 1, true).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(gizmo)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 3 is above X = 1"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(thopter)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(thopter).unwrap().controller, P0);
    assert_eq!(s.object(thopter).unwrap().attached_to, None);
}

/// Chilling Trap: "If you control a Wizard" counts a noncreature Wizard
/// permanent (a changeling artifact).
#[test]
fn chilling_trap_draws_with_a_noncreature_wizard() {
    let s = Scenario::new()
        .hand(P0, &[CHILLING_TRAP])
        .battlefield(P0, &[FIRDOCH_CORE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHILLING_TRAP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Sure-Footed Infiltrator: "Tap another untapped Rogue you control" can
/// tap a noncreature Rogue permanent (a changeling artifact).
#[test]
fn sure_footed_infiltrator_taps_a_noncreature_rogue() {
    let s = Scenario::new()
        .battlefield(P0, &[SURE_FOOTED_INFILTRATOR, FIRDOCH_CORE])
        .build();
    let inf = s.find_on_battlefield(P0, &SURE_FOOTED_INFILTRATOR).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let i = ability_index(&s, inf, "can't be blocked");
    let s = activate(
        &s,
        P0,
        inf,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![core])],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.object(core).unwrap().tapped);
}

/// Nimble Trapfinder: "another Cleric, Rogue, Warrior, or Wizard" entering
/// is any such permanent, a noncreature changeling artifact too.
#[test]
fn nimble_trapfinder_evades_after_a_noncreature_party_member_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[NIMBLE_TRAPFINDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let t = s.find_on_battlefield(P0, &NIMBLE_TRAPFINDER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[t], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: t,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "it can't be blocked");
}
