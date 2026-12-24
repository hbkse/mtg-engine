//! Ravnica Allegiance (RNA): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;

use mtg_engine::*;

/// A `{0}` instant that deals 1 damage to a player or hits a permanent for
/// the tests' targeting checks.
fn zap() -> CardDefinition {
    CardDefinition::instant(OracleId::new("rna-u-zap"), "Test Zap", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0))
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn gy_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).graveyard.len()
}

fn lib_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).library.len()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn blue(n: u32) -> Scenario {
    Scenario::new().mana(P0, ManaType::Blue, n)
}

/// Arrester's Admonition: bounce; addendum draws only when cast in your own
/// main phase, not on the opponent's turn, and not when countered / illegal.
#[test]
fn arresters_admonition_addendum_draws_in_main_phase_only() {
    let s = blue(1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[ARRESTERS_ADMONITION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARRESTERS_ADMONITION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(hand_size(&s, P0), 1, "drew a card");

    // On the opponent's turn: no addendum.
    let s = blue(1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[ARRESTERS_ADMONITION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARRESTERS_ADMONITION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(hand_size(&s, P0), 0, "no addendum on their turn");
}

/// Arrester's Admonition: if the target is illegal on resolution, nothing
/// happens, no card is drawn.
#[test]
fn arresters_admonition_fizzles_without_draw() {
    let bounce = CardDefinition::instant(OracleId::new("rna-u-bounce"), "Test Bounce", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        );
    let s = blue(1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[ARRESTERS_ADMONITION])
        .card_in_hand(P1, bounce)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &ARRESTERS_ADMONITION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let b = s.find_in_hand_named(P1, "Test Bounce").unwrap();
    let s = cast_from(&s, P1, b, vec![Target::Object(bears)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 0, "no card drawn");
}

/// Benthic Biomancer: adapt puts a counter once; the counters trigger loots;
/// a second adapt with a counter on it does nothing (no new trigger).
#[test]
fn benthic_biomancer_adapt_triggers_loot() {
    let s = blue(2)
        .battlefield(P0, &[BENTHIC_BIOMANCER])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let me = s.find_on_battlefield(P0, &BENTHIC_BIOMANCER).unwrap();
    let idx = ability_index(&s, me, "Adapt 1");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, me), 1);
    // The trigger is on the stack; resolve it: draw, then discard.
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        })
    ));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(gy_size(&s, P0), 1);
}

/// Benthic Biomancer: adapt again does nothing while it has a counter.
#[test]
fn benthic_biomancer_second_adapt_does_nothing() {
    let s = blue(2)
        .battlefield(P0, &[BENTHIC_BIOMANCER])
        .counters(P0, &BENTHIC_BIOMANCER, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .build();
    let me = s.find_on_battlefield(P0, &BENTHIC_BIOMANCER).unwrap();
    let idx = ability_index(&s, me, "Adapt 1");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, me), 1);
    assert!(s.stack.is_empty(), "no counters put, no loot trigger");
}

/// Chillbringer: taps the target and it stays tapped through its
/// controller's next untap step.
#[test]
fn chillbringer_taps_and_freezes() {
    let s = blue(5)
        .hand(P0, &[CHILLBRINGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &CHILLBRINGER, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
    // Only the next untap step: one turn later it untaps.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.number > 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(bears).unwrap().tapped);
}

/// Chillbringer: can't target its own side's creatures.
#[test]
fn chillbringer_targets_opponents_creatures_only() {
    let s = blue(5)
        .hand(P0, &[CHILLBRINGER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &CHILLBRINGER, vec![], Payment::from_pool()));
    // No legal target: nothing is asked, and nothing tapped.
    assert!(!s.object(bears).unwrap().tapped);
}

/// Clear the Mind: the target player shuffles their graveyard into their
/// library; you draw.
#[test]
fn clear_the_mind_shuffles_graveyard_and_draws() {
    let s = blue(3)
        .hand(P0, &[CLEAR_THE_MIND])
        .graveyard(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_THE_MIND,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(gy_size(&s, P1), 0);
    assert_eq!(lib_size(&s, P1), 7);
    assert_eq!(hand_size(&s, P0), 1);
}

/// Clear the Mind targeting yourself leaves it as the only card in your
/// graveyard.
#[test]
fn clear_the_mind_on_yourself_leaves_itself_in_graveyard() {
    let s = blue(3)
        .hand(P0, &[CLEAR_THE_MIND])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_THE_MIND,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(gy_size(&s, P0), 1);
    assert!(s.find_in_graveyard(P0, &CLEAR_THE_MIND).is_some());
    assert_eq!(lib_size(&s, P0), 5, "5 + 1 shuffled in - 1 drawn");
}

/// Clear the Mind can target a player with an empty graveyard; you still draw.
#[test]
fn clear_the_mind_with_empty_graveyard_still_draws() {
    let s = blue(3)
        .hand(P0, &[CLEAR_THE_MIND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_THE_MIND,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(lib_size(&s, P1), 5);
}

/// Code of Constraint: -4/-0 and draw; addendum taps and freezes it.
#[test]
fn code_of_constraint_addendum_taps_and_freezes() {
    let setup = |active: PlayerId| {
        blue(1)
            .mana(P0, ManaType::Colorless, 2)
            .hand(P0, &[CODE_OF_CONSTRAINT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .active_player(active)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup(P0);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CODE_OF_CONSTRAINT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(-2));
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");

    // Outside your main phase: -4/-0 and a card, no tap.
    let s = setup(P1);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CODE_OF_CONSTRAINT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(-2));
    assert_eq!(hand_size(&s, P0), 1);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Coral Commando: a vanilla 3/2.
#[test]
fn coral_commando_is_a_vanilla_three_two() {
    let s = Scenario::new().battlefield(P0, &[CORAL_COMMANDO]).build();
    let id = s.find_on_battlefield(P0, &CORAL_COMMANDO).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
}

/// Eyes Everywhere: scry 1 each upkeep.
#[test]
fn eyes_everywhere_scries_at_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[EYES_EVERYWHERE])
        .step(Step::End)
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Eyes Everywhere: exchanges control with a nonland permanent, sorcery
/// speed only; a land is not a legal target.
#[test]
fn eyes_everywhere_exchanges_control() {
    let setup = |active: PlayerId| {
        blue(6)
            .battlefield(P0, &[EYES_EVERYWHERE])
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .active_player(active)
            .build()
    };
    let s = setup(P0);
    let me = s.find_on_battlefield(P0, &EYES_EVERYWHERE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let idx = ability_index(&s, me, "Exchange control");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &EYES_EVERYWHERE).is_some());

    // Not at instant speed (the opponent's turn).
    let s = setup(P1);
    let me = s.find_on_battlefield(P0, &EYES_EVERYWHERE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Faerie Duelist: flash; its enters trigger gives an opposing creature
/// -2/-0, and can't target your own creature.
#[test]
fn faerie_duelist_shrinks_an_opposing_creature() {
    let s = blue(2)
        .hand(P0, &[FAERIE_DUELIST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &FAERIE_DUELIST, vec![], Payment::from_pool()));
    assert!(choose_targets_fails(&s, vec![Target::Object(mine)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert_eq!(s.power(theirs), Some(0));
    assert_eq!(s.power(mine), Some(2));
}

fn choose_targets_fails(s: &GameState, targets: Vec<Target>) -> bool {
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

/// Humongulus: hexproof.
#[test]
fn humongulus_has_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMONGULUS])
        .card_in_hand(P1, zap())
        .active_player(P1)
        .build();
    let me = s.find_on_battlefield(P0, &HUMONGULUS).unwrap();
    let card = s.find_in_hand_named(P1, "Test Zap").unwrap();
    assert!(cast_from(&s, P1, card, vec![Target::Object(me)], Payment::from_pool()).is_err());
}

/// Mass Manipulation: X targets, permanent control change.
#[test]
fn mass_manipulation_steals_x_creatures() {
    let s = blue(4)
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[MASS_MANIPULATION])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    // A land isn't a legal target; the wrong number of targets isn't either.
    let try_x = |targets: Vec<Target>, x: u32| {
        let card = s.find_in_hand(P0, &MASS_MANIPULATION).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_x(vec![Target::Object(bears), Target::Object(forest)], 2).is_err());
    assert!(try_x(vec![Target::Object(bears)], 2).is_err());
    let s2 = cast_x(
        &s,
        P0,
        &MASS_MANIPULATION,
        vec![Target::Object(bears), Target::Object(angel)],
        2,
        Payment::from_pool(),
    );
    let s2 = resolve_top(&s2);
    assert!(s2.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s2.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s2.find_on_battlefield(P1, &FOREST).is_some());
}

/// Mesmerizing Benthid: two Illusion tokens, and hexproof while you control
/// an Illusion.
#[test]
fn mesmerizing_benthid_makes_illusions_and_gains_hexproof() {
    let s = blue(2)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[MESMERIZING_BENTHID])
        .card_in_hand(P1, zap())
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MESMERIZING_BENTHID,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let illusions: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(token_ids::ILLUSION_0_2_BLUE))
        .map(|o| o.id)
        .collect();
    assert_eq!(illusions.len(), 2);
    let me = s.find_on_battlefield(P0, &MESMERIZING_BENTHID).unwrap();
    assert!(s.has_keyword(me, Keyword::Hexproof));
}

#[test]
fn mesmerizing_benthid_without_an_illusion_has_no_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[MESMERIZING_BENTHID])
        .card_in_hand(P1, zap())
        .active_player(P1)
        .build();
    let me = s.find_on_battlefield(P0, &MESMERIZING_BENTHID).unwrap();
    assert!(!s.has_keyword(me, Keyword::Hexproof));
    let card = s.find_in_hand_named(P1, "Test Zap").unwrap();
    assert!(cast_from(&s, P1, card, vec![Target::Object(me)], Payment::from_pool()).is_ok());
}

/// Persistent Petitioners: {1},{T}: mill a card.
#[test]
fn persistent_petitioners_mills_one() {
    let s = blue(1)
        .battlefield(P0, &[PERSISTENT_PETITIONERS])
        .unknown_library(P1, 20)
        .build();
    let me = s.find_on_battlefield(P0, &PERSISTENT_PETITIONERS).unwrap();
    let idx = ability_index(&s, me, "mills a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(gy_size(&s, P1), 1);
}

/// Four untapped Advisors mill twelve; three don't, nor do tapped ones.
#[test]
fn persistent_petitioners_four_advisors_mill_twelve() {
    let four = [PERSISTENT_PETITIONERS; 4];
    let s = Scenario::new()
        .battlefield(P0, &four)
        .unknown_library(P1, 20)
        .build();
    let me = s.find_on_battlefield(P0, &PERSISTENT_PETITIONERS).unwrap();
    let idx = ability_index(&s, me, "mills twelve");
    let all = s.find_all_on_battlefield(P0, &PERSISTENT_PETITIONERS);
    let pay_with = |ids: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            pay_with(&all[..3])
        )
        .is_err()
    );
    let s =
        resolve_top(&activate(&s, P0, me, idx, vec![Target::Player(P1)], pay_with(&all)).unwrap());
    assert_eq!(gy_size(&s, P1), 12);
    for id in all {
        assert!(s.object(id).unwrap().tapped);
    }
}

/// Precognitive Perception: draw three; scry 3 first with the addendum.
#[test]
fn precognitive_perception_addendum_scries_first() {
    let s = blue(2)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[PRECOGNITIVE_PERCEPTION])
        .unknown_library(P0, 8)
        .build();
    let s = cast(
        &s,
        P0,
        &PRECOGNITIVE_PERCEPTION,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert_eq!(hand_size(&s, P0), 3);

    let s = blue(2)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[PRECOGNITIVE_PERCEPTION])
        .active_player(P1)
        .unknown_library(P0, 8)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRECOGNITIVE_PERCEPTION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no scry outside your main phase");
    assert_eq!(hand_size(&s, P0), 3);
}

/// Prying Eyes: draw four, discard two.
#[test]
fn prying_eyes_draws_four_discards_two() {
    let s = blue(2)
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[PRYING_EYES])
        .unknown_library(P0, 8)
        .build();
    let s = resolve_top(&cast(&s, P0, &PRYING_EYES, vec![], Payment::from_pool()));
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 4);
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(hand_size(&s, P0), 2);
    assert_eq!(gy_size(&s, P0), 3, "two discards and the spell");
}

/// Pteramander: adapt 4 costs {1} less per instant and sorcery in your
/// graveyard, never less than {U}; adapt only without counters.
#[test]
fn pteramander_adapt_cost_reduction() {
    let build = |gy: &[OracleId], mana: u32| {
        blue(1)
            .mana(P0, ManaType::Colorless, mana)
            .battlefield(P0, &[PTERAMANDER])
            .graveyard(P0, gy)
            .build()
    };
    let s = build(&[], 6);
    let me = s.find_on_battlefield(P0, &PTERAMANDER).unwrap();
    let idx = ability_index(&s, me, "Adapt 4");
    assert!(activate(&s, P0, me, idx, vec![], Payment::from_pool()).is_err());

    let s = build(&[OPT, OPT], 5);
    let me = s.find_on_battlefield(P0, &PTERAMANDER).unwrap();
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, me), 4);
    assert_eq!(s.power(me), Some(5));

    // Many spells: floor of {U}.
    let s = build(&[OPT; 9], 0);
    let me = s.find_on_battlefield(P0, &PTERAMANDER).unwrap();
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, me), 4);
}

/// Quench: counters unless its controller pays {2}.
#[test]
fn quench_counters_unless_controller_pays() {
    for pays in [false, true] {
        let s = Scenario::new()
            .mana(P0, ManaType::Blue, 2)
            .hand(P0, &[QUENCH])
            .hand(P1, &[GRIZZLY_BEARS])
            .mana(P1, ManaType::Green, 4)
            .active_player(P1)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let bears = spell_at(&s, 0);
        let s = cast(
            &s,
            P0,
            &QUENCH,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = pay(&s, P1, pays.then(Payment::from_pool));
        let s = resolve_top(&s);
        assert_eq!(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
            pays,
            "paid: {pays}"
        );
    }
}

/// Sage's Row Savant: scry 2 when it enters.
#[test]
fn sages_row_savant_scries_two() {
    let s = blue(2)
        .hand(P0, &[SAGES_ROW_SAVANT])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAGES_ROW_SAVANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Senate Courier: {1}{W} gives vigilance until end of turn.
#[test]
fn senate_courier_gains_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SENATE_COURIER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let me = s.find_on_battlefield(P0, &SENATE_COURIER).unwrap();
    assert!(!s.has_keyword(me, Keyword::Vigilance));
    let idx = ability_index(&s, me, "vigilance");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(me, Keyword::Vigilance));
}

/// Shimmer of Possibility: one of the top four to hand, the other three to
/// the bottom.
#[test]
fn shimmer_of_possibility_takes_one_of_four() {
    let s = blue(2)
        .hand(P0, &[SHIMMER_OF_POSSIBILITY])
        .library(
            P0,
            &[FOREST, ISLAND, PLAINS, MOUNTAIN, SWAMP, GRIZZLY_BEARS],
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIMMER_OF_POSSIBILITY,
        vec![],
        Payment::from_pool(),
    ));
    let top: Vec<ObjectId> = s.player(P0).library[..4].to_vec();
    let pick = top[1];
    let s = choose(&s, P0, vec![pick]);
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(lib_size(&s, P0), 5);
    // The two cards that were below the top four are now on top.
    let names: Vec<String> = s.player(P0).library[..2]
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["Swamp".to_string(), "Grizzly Bears".to_string()]
    );
}

/// Skatewing Spy: creatures you control with a +1/+1 counter have flying;
/// adapt 2.
#[test]
fn skatewing_spy_grants_flying_to_creatures_with_counters() {
    let s = blue(6)
        .battlefield(P0, &[SKATEWING_SPY, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[GIANT_SPIDER])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &GIANT_SPIDER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let me = s.find_on_battlefield(P0, &SKATEWING_SPY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.has_keyword(me, Keyword::Flying));
    assert!(!s.has_keyword(spider, Keyword::Flying), "only yours");
    let idx = ability_index(&s, me, "Adapt 2");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, me), 2);
    assert!(s.has_keyword(me, Keyword::Flying));
    assert_eq!(s.power(me), Some(4));
}

/// Skitter Eel: adapt 2 once.
#[test]
fn skitter_eel_adapts_once() {
    let s = blue(3)
        .mana(P0, ManaType::Colorless, 6)
        .battlefield(P0, &[SKITTER_EEL])
        .build();
    let me = s.find_on_battlefield(P0, &SKITTER_EEL).unwrap();
    let idx = ability_index(&s, me, "Adapt 2");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(me), Some(5));
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(me), Some(5), "has counters: no more");
}

/// Slimebind: flash Aura giving -4/-0.
#[test]
fn slimebind_shrinks_power_and_has_flash() {
    let s = blue(2)
        .hand(P0, &[SLIMEBIND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLIMEBIND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(-2), Some(2)));
}

/// Sphinx of Foresight: scry 1 on each upkeep.
#[test]
fn sphinx_of_foresight_scries_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_FORESIGHT])
        .step(Step::End)
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Swirling Torrent: one or both modes; no modes is refused.
#[test]
fn swirling_torrent_modes() {
    let setup = || {
        blue(6)
            .hand(P0, &[SWIRLING_TORRENT])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let both = resolve_top(&cast_modes(
        &s,
        vec![0, 1],
        vec![Target::Object(bears), Target::Object(angel)],
    ));
    assert_eq!(s.player(P1).library.len(), 5);
    assert_eq!(lib_size(&both, P1), 6, "bears on top of the library");
    assert!(both.find_in_hand(P1, &SERRA_ANGEL).is_some());

    let first = resolve_top(&cast_modes(&s, vec![0], vec![Target::Object(bears)]));
    assert_eq!(lib_size(&first, P1), 6);
    assert!(first.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    let second = resolve_top(&cast_modes(&s, vec![1], vec![Target::Object(angel)]));
    assert!(second.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert_eq!(lib_size(&second, P1), 5);
}

fn cast_modes(s: &GameState, modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &SWIRLING_TORRENT).unwrap();
    act(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
    )
}

/// Thought Collapse: counter a spell; its controller mills three.
#[test]
fn thought_collapse_counters_and_mills_its_controller() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[THOUGHT_COLLAPSE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .unknown_library(P1, 10)
        .unknown_library(P0, 10)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHT_COLLAPSE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(gy_size(&s, P1), 4, "bears and three milled");
    assert_eq!(gy_size(&s, P0), 1, "only Thought Collapse");
}

/// Wall of Lost Thoughts: defender; mills four from the target player.
#[test]
fn wall_of_lost_thoughts_mills_four() {
    let s = blue(2)
        .hand(P0, &[WALL_OF_LOST_THOUGHTS])
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WALL_OF_LOST_THOUGHTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(gy_size(&s, P1), 4);
    let me = s.find_on_battlefield(P0, &WALL_OF_LOST_THOUGHTS).unwrap();
    assert!(s.has_keyword(me, Keyword::Defender));
}

/// Windstorm Drake: other creatures you control with flying get +1/+0.
#[test]
fn windstorm_drake_pumps_other_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[WINDSTORM_DRAKE, SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let drake = s.find_on_battlefield(P0, &WINDSTORM_DRAKE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(drake), Some(3), "not itself");
    assert_eq!(s.power(angel), Some(5));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(4));
}

/// Thought Collapse: an uncounterable spell is a legal target; it isn't
/// countered but its controller still mills three.
#[test]
fn thought_collapse_on_an_uncounterable_spell_still_mills() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[THOUGHT_COLLAPSE])
        .hand(P1, &[CARNAGE_TYRANT])
        .mana(P1, ManaType::Green, 6)
        .active_player(P1)
        .unknown_library(P1, 10)
        .unknown_library(P0, 10)
        .build();
    let s = cast(&s, P1, &CARNAGE_TYRANT, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let tyrant = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHT_COLLAPSE,
        vec![Target::Object(tyrant)],
        Payment::from_pool(),
    ));
    assert_eq!(gy_size(&s, P1), 3, "milled three");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &CARNAGE_TYRANT).is_some());
}

/// Sphinx of Foresight: revealed from the opening hand, scry 3 at the first
/// upkeep (and the scry 1 trigger too).
#[test]
fn sphinx_of_foresight_opening_hand_scry_three() {
    let mut deck0: Vec<OracleId> = vec![SPHINX_OF_FORESIGHT];
    deck0.extend(vec![ISLAND; 20]);
    let g = Game::new(&deck0, &[FOREST; 20]);
    let sphinx = g.hand(P0, &SPHINX_OF_FORESIGHT);
    assert!(matches!(
        g.s.pending,
        Some(Decision::OpeningHand { player: P0, .. })
    ));
    let s = choose(&g.s, P0, vec![sphinx]);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        )
    });
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked: cards, .. },
            ..
        }) => assert_eq!(cards.len(), 3),
        other => panic!("{other:?}"),
    }
}

/// Verity Circle: an opponent's creature tapped by its ability offers a
/// draw; one tapped by attacking doesn't.
#[test]
fn verity_circle_draws_when_an_opponents_creature_is_tapped_not_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[VERITY_CIRCLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 3)
        .build();
    let circle = s.find_on_battlefield(P0, &VERITY_CIRCLE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, circle, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            circle,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "the draw trigger");
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), hand + 1);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VERITY_CIRCLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    assert!(s.stack.is_empty(), "attacking doesn't trigger it");
}

/// Verity Circle can't tap a creature with flying.
#[test]
fn verity_circle_cant_tap_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[VERITY_CIRCLE])
        .battlefield(P1, &[BIRDS_OF_PARADISE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let circle = s.find_on_battlefield(P0, &VERITY_CIRCLE).unwrap();
    let birds = s.find_on_battlefield(P1, &BIRDS_OF_PARADISE).unwrap();
    let idx = ability_index(&s, circle, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            circle,
            idx,
            vec![Target::Object(birds)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Clear the Mind: with an empty target graveyard the target player still
/// shuffles their library (not the caster's).
#[test]
fn clear_the_mind_shuffles_the_target_players_library() {
    let order = |s: &GameState, p: PlayerId| -> Vec<String> {
        s.player(p)
            .library
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect()
    };
    let cards = [
        FOREST,
        ISLAND,
        MOUNTAIN,
        PLAINS,
        SWAMP,
        GRIZZLY_BEARS,
        HILL_GIANT,
        SAVANNAH_LIONS,
        SOL_RING,
        LIGHTNING_BOLT,
        DISENCHANT,
        CANCEL,
    ];
    let s = blue(3)
        .hand(P0, &[CLEAR_THE_MIND])
        .library(P0, &cards)
        .library(P1, &cards)
        .build();
    let before_opp = order(&s, P1);
    let before_me = order(&s, P0);
    let c = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_THE_MIND,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_ne!(
        order(&c, P1),
        before_opp,
        "the opponent's library was shuffled"
    );
    assert_eq!(
        order(&c, P0),
        before_me[1..],
        "mine kept its order (one drawn)"
    );
}
