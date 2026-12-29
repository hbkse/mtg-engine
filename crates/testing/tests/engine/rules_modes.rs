//! Modal spells and abilities that choose several modes (rule 700.2d):
//! "choose up to X", "choose both instead" when a condition holds, and
//! "choose one that hasn't been chosen this turn" (700.2).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn cast_modes(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Rule 700.2d: "Choose two": each chosen mode with its own targets, in
/// order; the same mode can't be chosen twice.
#[test]
fn kolaghans_command_chooses_two_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[KOLAGHANS_COMMAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let err = cast_modes(
        &s,
        &KOLAGHANS_COMMAND,
        vec![Target::Object(cub), Target::Object(cub)],
        vec![3, 3],
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
    let err = cast_modes(&s, &KOLAGHANS_COMMAND, vec![Target::Object(cub)], vec![3]).unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
    let s = cast_modes(
        &s,
        &KOLAGHANS_COMMAND,
        vec![Target::Object(lions), Target::Object(cub)],
        vec![0, 3],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Rule 700.2d: "You may choose the same mode more than once": a mode
/// chosen three times happens three times.
#[test]
fn mystic_confluence_repeats_a_mode() {
    let s = Scenario::new()
        .hand(P0, &[MYSTIC_CONFLUENCE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast_modes(&s, &MYSTIC_CONFLUENCE, vec![], vec![2, 2, 2]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
}

fn spark(id: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(vec![], Effect::gain_life(1))
}

fn available_modes(s: &GameState) -> Vec<usize> {
    match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected a mode choice, got {other:?}"),
    }
}

/// Rule 700.2: "Whenever you cast a noncreature spell, choose one that
/// hasn't been chosen this turn —": a mode chosen this turn can't be
/// chosen again until the next turn.
#[test]
fn a_mode_not_chosen_this_turn() {
    let vision = CardDefinition::artifact(OracleId::new("vision"), "Vision", "{4}").with_ability(
        Ability::triggered_modal(
            Trigger::you_cast(ObjectFilter::spell()),
            None,
            vec![
                (vec![], Effect::gain_life(10)),
                (vec![], Effect::gain_life(100)),
            ],
            false,
        )
        .modes_once_each_turn(),
    );
    let s = Scenario::new()
        .permanent(P0, vision)
        .card_in_hand(P0, spark("spark-a"))
        .card_in_hand(P0, spark("spark-b"))
        .build();
    let a = s.find_in_hand_named(P0, "spark-a").unwrap();
    let s = cast_from(&s, P0, a, vec![], Payment::from_pool()).unwrap();
    assert_eq!(available_modes(&s), vec![0, 1]);
    let s = option(&s, P0, 0);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 31);
    let b = s.find_in_hand_named(P0, "spark-b").unwrap();
    let s = cast_from(&s, P0, b, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        available_modes(&s),
        vec![1],
        "the first mode was chosen this turn"
    );
    // A new turn: every mode is available again.
    let vision = s.find_on_battlefield_named(P0, "Vision").unwrap();
    let s = option(&s, P0, 1);
    let s = advance_until(&s, |s| s.turn.number > 1);
    assert!(s.object(vision).unwrap().chosen_modes_this_turn.is_empty());
}

/// Rule 700.2d: "When this enters, choose up to X —", X computed as the
/// ability is put on the stack.
#[test]
fn choose_up_to_x_modes() {
    let crew = |x: Amount| {
        CardDefinition::creature(OracleId::new("crew"), "Crew", "{0}", &[], 2, 2).with_ability(
            Ability::triggered_modal(
                Trigger::this_enters(),
                None,
                vec![
                    (vec![], Effect::gain_life(1)),
                    (vec![], Effect::gain_life(10)),
                    (vec![], Effect::gain_life(100)),
                ],
                false,
            )
            .choosing_amount(x)
            .choosing_up_to(),
        )
    };
    let others = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control().other()),
        what: Aggregate::Count,
    };
    let enter = |card: CardDefinition, bears: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, bears)
            .card_in_hand(P0, card)
            .build();
        let c = s.find_in_hand_named(P0, "Crew").unwrap();
        resolve_top(&cast_from(&s, P0, c, vec![], Payment::from_pool()).unwrap())
    };
    // Two other creatures: up to two modes.
    let s = enter(crew(others.clone()), &[BEAR_CUB, BEAR_CUB]);
    assert_eq!(available_modes(&s), vec![0, 1, 2]);
    let s = option(&s, P0, 2);
    assert_eq!(available_modes(&s), vec![0, 1]);
    let s = option(&s, P0, 0);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 121);
    // None: X is 0, so no mode is chosen and the ability is removed.
    let s = enter(crew(others), &[]);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 700.2d: "When this enters, choose one or both —": stopping is
/// offered only once a mode is chosen.
#[test]
fn a_triggered_ability_choosing_one_or_both() {
    let fan = CardDefinition::creature(OracleId::new("fan"), "Fan", "{0}", &[], 2, 2).with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (vec![], Effect::gain_life(1)),
                (vec![], Effect::gain_life(10)),
            ],
        )
        .choosing_at_least(1),
    );
    let s = Scenario::new().card_in_hand(P0, fan).build();
    let card = s.find_in_hand_named(P0, "Fan").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        panic!("expected a mode choice, got {:?}", s.pending);
    };
    assert_eq!(choose_none, None, "at least one mode");
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 2
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P0, 1);
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        panic!("expected a second mode choice, got {:?}", s.pending);
    };
    // One is enough: stop there.
    let one = option(&s, P0, choose_none.expect("may stop after one"));
    let one = advance_until(&one, |s| s.stack.is_empty());
    assert_eq!(one.player(P0).life, 30);
    // Or both.
    let both = option(&s, P0, 0);
    let both = advance_until(&both, |s| s.stack.is_empty());
    assert_eq!(both.player(P0).life, 31);
}

/// Rules 603.12 / 700.2d: "When you do, choose up to that many —": a
/// modal reflexive trigger, its number of modes computed as it triggers,
/// each mode with its own target, chosen as it's put on the stack.
#[test]
fn a_modal_reflexive_trigger_chooses_up_to_that_many() {
    let spell = |n: i32| {
        CardDefinition::sorcery(OracleId::new("test-volley"), "Test Volley", "{0}").spell(
            vec![],
            Effect::reflexive_modal(
                vec![
                    (
                        vec![TargetSpec::player()],
                        Effect::LoseLife {
                            player: PlayerRef::Target(0),
                            amount: Amount::Fixed(2),
                        },
                    ),
                    (vec![], Effect::gain_life(10)),
                    (vec![], Effect::gain_life(100)),
                ],
                Amount::Fixed(n),
                true,
            ),
        )
    };
    let run = |n: i32| {
        let s = Scenario::new().card_in_hand(P0, spell(n)).build();
        let card = s.find_in_hand_named(P0, "Test Volley").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = run(2);
    assert_eq!(available_modes(&s), vec![0, 1, 2]);
    let s = option(&s, P0, 1);
    assert_eq!(available_modes(&s), vec![0, 2]);
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 30);
    assert_eq!(s.player(P1).life, 18);
    // Up to: none chosen, and it's removed.
    let s = run(1);
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        panic!("expected a mode choice");
    };
    let s = option(&s, P0, choose_none.unwrap());
    assert!(s.stack.is_empty());
    // "That many" is 0: it doesn't trigger.
    assert!(run(0).pending.is_none());
}

/// Rules 700.2d / 601.4: "Choose one. If this spell was kicked, choose both
/// instead.": whether both modes may be chosen depends on the kicker, a
/// choice 601.2b lists later, which the caster may consider while choosing
/// the modes.
#[test]
fn more_modes_if_a_condition_holds_as_it_is_cast() {
    let strike = {
        let mut c = CardDefinition::instant(OracleId::new("strike"), "Strike", "{0}")
            .with_ability(Ability::Kicker(ManaCost::parse("{1}").unwrap()))
            .modal(vec![
                (vec![], Effect::gain_life(1)),
                (vec![], Effect::gain_life(10)),
            ]);
        if let Some(Ability::Spell(spell)) = c.abilities.last_mut() {
            spell.choose_more_if = Some((Condition::Kicked, 2));
        }
        c
    };
    let s = Scenario::new()
        .card_in_hand(P0, strike)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Strike").unwrap();
    let cast = |mode: Option<usize>, modes: Vec<usize>, kick: bool| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    additional: if kick {
                        vec![AdditionalCost::Kicker { times: 1 }]
                    } else {
                        vec![]
                    },
                    ..Payment::from_pool()
                })
                .mode(mode)
                .modes(modes)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // A client asks how many, with what's declared so far.
    let asked = |additional: Vec<AdditionalCost>| {
        let action = GameAction::cast(P0, card)
            .payment(Payment {
                additional,
                ..Payment::default()
            })
            .build();
        queries::modes_to_choose(&s, &action).unwrap()
    };
    let plain = asked(vec![]);
    assert_eq!((plain.min, plain.max), (1, 1));
    assert_eq!(plain.prompt, "Choose one");
    let kicked = asked(vec![AdditionalCost::Kicker { times: 1 }]);
    assert_eq!((kicked.min, kicked.max), (2, 2));
    assert_eq!(kicked.prompt, "Choose 2");
    assert!(cast(None, vec![0, 1], false).is_err(), "one mode unkicked");
    assert!(cast(Some(1), vec![], true).is_err(), "both when kicked");
    let s = resolve_top(&cast(Some(1), vec![], false).unwrap());
    assert_eq!(s.player(P0).life, 30);
    let s2 = cast(None, vec![0, 1], true).unwrap();
    let s2 = resolve_top(&s2);
    assert_eq!(s2.player(P0).life, 31);
}

/// Rule 700.2d: "Choose one. If [condition], choose one or more instead":
/// with the condition, any number of the modes from one to all of them.
#[test]
fn one_or_more_modes_if_a_condition_holds_as_it_is_cast() {
    let game = CardDefinition::instant(OracleId::new("game"), "Game", "{0}")
        .with_ability(Ability::Kicker(ManaCost::parse("{1}").unwrap()))
        .modal(vec![
            (vec![], Effect::gain_life(1)),
            (vec![], Effect::gain_life(10)),
            (vec![], Effect::gain_life(100)),
        ])
        .choosing_more_if(Condition::Kicked, 1, 3);
    let s = Scenario::new()
        .card_in_hand(P0, game)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Game").unwrap();
    let cast = |mode: Option<usize>, modes: Vec<usize>, kick: bool| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    additional: if kick {
                        vec![AdditionalCost::Kicker { times: 1 }]
                    } else {
                        vec![]
                    },
                    ..Payment::from_pool()
                })
                .mode(mode)
                .modes(modes)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(None, vec![0, 1], false).is_err(), "one mode unkicked");
    assert!(cast(None, vec![0, 0], true).is_err(), "each mode once");
    let life = |s: GameState| resolve_top(&s).player(P0).life;
    assert_eq!(life(cast(Some(1), vec![], false).unwrap()), 30);
    assert_eq!(
        life(cast(Some(1), vec![], true).unwrap()),
        30,
        "one is enough"
    );
    assert_eq!(life(cast(None, vec![0, 2], true).unwrap()), 121);
    assert_eq!(life(cast(None, vec![0, 1, 2], true).unwrap()), 131);
}

/// Rules 700.2d / 601.2i: "Choose one. If you control a creature as you
/// cast this spell, you may choose both instead": the "as you cast"
/// condition (`Condition::WhenCast`) is judged while the spell is being
/// cast, so both modes may be chosen when it holds then.
#[test]
fn more_modes_if_a_condition_holds_as_you_cast_this_spell() {
    let game = || {
        CardDefinition::instant(OracleId::new("test-both"), "Both", "{0}")
            .modal(vec![
                (vec![], Effect::gain_life(1)),
                (vec![], Effect::gain_life(10)),
            ])
            .choosing_more_if(
                Condition::WhenCast(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature().you_control()),
                        what: Aggregate::Count,
                    },
                    n: 1,
                })),
                1,
                2,
            )
    };
    let cast_both = |creature: bool| {
        let mut sc = Scenario::new().card_in_hand(P0, game());
        if creature {
            sc = sc.battlefield(P0, &[BEAR_CUB]);
        }
        let s = sc.build();
        let card = s.find_in_hand_named(P0, "Both").unwrap();
        apply(
            &s,
            GameAction::cast(P0, card).modes(vec![0, 1]).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_both(false).is_err(), "no creature: one mode");
    let s = cast_both(true).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 31);
}

/// Rule 700.2e: "An opponent chooses one —": the caster's opponent chooses
/// the mode as the spell is cast, among the modes it can be cast with; the
/// caster may not choose it.
#[test]
fn an_opponent_chooses_the_mode_as_the_spell_is_cast() {
    let offer = CardDefinition::sorcery(OracleId::new("test-offer"), "Test Offer", "{0}")
        .modal(vec![
            (vec![], Effect::gain_life(3)),
            (vec![TargetSpec::creature()], Effect::damage(2, 0)),
            (vec![], Effect::gain_life(5)),
        ])
        .modes_chosen_by_opponent();
    let s = Scenario::new().card_in_hand(P0, offer).build();
    let card = s.find_in_hand_named(P0, "Test Offer").unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card).mode(0).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the caster doesn't choose"
    );
    let s = act(&s, GameAction::cast(P0, card).build());
    match &s.pending {
        Some(Decision::ChooseSpellMode {
            player: P1,
            caster: P0,
            available,
            ..
        }) => assert_eq!(available, &vec![0, 2], "no creature to target"),
        other => panic!("expected P1 to choose the mode, got {other:?}"),
    }
    assert!(s.stack.is_empty(), "the cast waits on the choice");
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P1,
                option: 1
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P1, 0);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.priority, Some(P0));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 700.2e / 601.2b-c: the opponent chooses the mode before the caster
/// names that mode's targets.
#[test]
fn the_caster_names_the_targets_of_the_mode_an_opponent_chose() {
    let offer = CardDefinition::sorcery(OracleId::new("test-offer"), "Test Offer", "{0}")
        .modal(vec![
            (vec![], Effect::gain_life(3)),
            (
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                Effect::Destroy(Objects::EachTarget),
            ),
        ])
        .modes_chosen_by_opponent();
    let s = Scenario::new()
        .card_in_hand(P0, offer)
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let card = s.find_in_hand_named(P0, "Test Offer").unwrap();
    let bear = Target::Object(s.find_on_battlefield(P1, &BEAR_CUB).unwrap());
    let angel = Target::Object(s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap());
    assert!(
        cast_from(&s, P0, card, vec![bear], Payment::default()).is_err(),
        "the mode comes first"
    );
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    assert_eq!(resolve_top(&option(&s, P1, 0)).player(P0).life, 23);
    let s = option(&s, P1, 1);
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P0));
    let words = mtg_engine::queries::pending_description(&s).unwrap();
    assert_eq!(words.text, "Choose targets for Test Offer");
    let options =
        mtg_engine::queries::target_options(&s, P0, &mtg_engine::queries::TargetQuery::default())
            .unwrap();
    assert_eq!(options[0].legal, vec![bear, angel]);
    let aim = |player, targets| {
        let action = GameAction::ChooseTargets { player, targets };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(aim(P0, vec![Target::Player(P1)]).is_err());
    assert!(aim(P1, vec![bear]).is_err());
    assert!(resolve_top(&aim(P0, vec![]).unwrap()).battlefield.len() == 2);
    let s = resolve_top(&aim(P0, vec![bear, angel]).unwrap());
    assert!(s.battlefield.is_empty());
}

/// A tiered instant: {R}, "• {0} — 1 damage", "• {2} — 2 damage", "•
/// {1}{R} — 3 damage", each to any target.
fn tiered_bolt() -> CardDefinition {
    let damage = |n| Effect::damage(n, 0);
    CardDefinition::instant(OracleId::new("test-tiered"), "Test Tiered", "{R}").tiered(vec![
        ("{0}", vec![TargetSpec::any_target()], damage(1)),
        ("{2}", vec![TargetSpec::any_target()], damage(2)),
        ("{1}{R}", vec![TargetSpec::any_target()], damage(3)),
    ])
}

/// Rules 702.183 / 702.183a / 700.2h / 601.2f: tiered: the chosen mode's cost is an
/// additional cost, part of the total cost; a mode whose cost can't be paid
/// can't be chosen.
#[test]
fn tiered_pays_the_chosen_modes_cost() {
    let s = Scenario::new()
        .card_in_hand(P0, tiered_bolt())
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.player(P0).hand[0];
    let cast_mode = |s: &GameState, mode| {
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_mode(&s, 1).is_err(),
        "{{R}} + {{2}} is more than {{R}}{{R}}"
    );
    assert!(cast_mode(&s, 2).is_err(), "{{R}} + {{1}}{{R}}");
    let s1 = cast_mode(&s, 0).unwrap();
    assert_eq!(s1.player(P0).mana_pool.total(), 1, "{{R}} + {{0}}");
    assert_eq!(resolve_top(&s1).player(P1).life, 19);
    let s = Scenario::new()
        .card_in_hand(P0, tiered_bolt())
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.player(P0).hand[0];
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .mode(Some(2))
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// "Choose up to five {P} worth of modes. You may choose the same mode more
/// than once. {P} — You gain 1 life. {P}{P} — It deals 2 damage to any
/// target. {P}{P}{P} — Draw a card."
fn test_season() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-season"), "Test Season", "{0}").pawprint_modes(
        5,
        vec![
            (1, vec![], Effect::gain_life(1)),
            (2, vec![TargetSpec::any_target()], Effect::damage(2, 0)),
            (3, vec![], Effect::draw(1)),
        ],
    )
}

fn cast_season(
    s: &GameState,
    targets: Vec<Target>,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand_named(P0, "Test Season").unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Rules 700.2i / 700.2d / 107.18: modes whose pawprints total at most the budget,
/// a mode as many times as fits, each repetition with its own targets.
#[test]
fn pawprint_modes_total_at_most_the_budget() {
    let s = Scenario::new()
        .card_in_hand(P0, test_season())
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let after = resolve_top(&cast_season(&s, vec![], vec![0, 0, 0, 0, 0]).unwrap());
    assert_eq!(after.player(P0).life, 25, "{{P}} five times");
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let after = resolve_top(
        &cast_season(
            &s,
            vec![Target::Player(P1), Target::Object(cub)],
            vec![0, 1, 1],
        )
        .unwrap(),
    );
    assert_eq!(
        after.player(P1).life,
        18,
        "the first {{P}}{{P}} at the player"
    );
    assert!(
        after.find_in_graveyard(P1, &BEAR_CUB).is_some(),
        "the second at the creature"
    );
    assert_eq!(after.player(P0).life, 21);
    let after = resolve_top(&cast_season(&s, vec![Target::Player(P1)], vec![1, 2]).unwrap());
    assert_eq!(
        after.player(P0).hand.len(),
        1,
        "{{P}}{{P}} then {{P}}{{P}}{{P}}"
    );
    assert_eq!(after.player(P1).life, 18);
    let err = cast_season(&s, vec![], vec![2, 2]).unwrap_err();
    assert!(
        matches!(err, InvalidAction::InvalidChoice { .. }),
        "six {{P}}: {err}"
    );
    let err = cast_season(&s, vec![], vec![0, 0, 0, 0, 0, 0]).unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
}

/// Rules 700.2i / 107.1c: "up to" any number of modes includes none; the
/// spell then resolves doing nothing. A single mode is still `modes`.
#[test]
fn pawprint_modes_may_choose_none() {
    let s = Scenario::new().card_in_hand(P0, test_season()).build();
    let after = resolve_top(&cast_season(&s, vec![], vec![]).unwrap());
    assert!(after.stack.is_empty());
    assert_eq!(after.player(P0).graveyard.len(), 1);
    assert_eq!(after.player(P0).life, 20);
    let card = s.find_in_hand_named(P0, "Test Season").unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card).mode(Some(0)).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "pawprint modes are chosen as `modes`"
    );
    let after = resolve_top(&cast_season(&s, vec![], vec![0]).unwrap());
    assert_eq!(after.player(P0).life, 21);
}

/// Rules 700.2 / 700.2d: "Whenever you cast a modal spell, you gain life
/// equal to the number of times you chose a mode for that spell": a modal
/// spell triggers it (a repeated mode counting each time); a spell without
/// modes doesn't.
#[test]
fn a_modal_spell_and_the_number_of_modes_chosen_for_it() {
    let counter =
        CardDefinition::enchantment(OracleId::new("test-mode-counter"), "Mode Counter", "{0}")
            .with_ability(Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().modal()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ModesChosen,
                    },
                },
            ));
    // Three modes, one repeated: 3.
    let s = Scenario::new()
        .permanent(P0, counter.clone())
        .card_in_hand(P0, test_season())
        .build();
    let s = cast_season(&s, vec![], vec![0, 0, 0]).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_top(&s).player(P0).life, 23);
    // One mode of a "choose one" spell: 1.
    let s = Scenario::new()
        .permanent(P0, counter.clone())
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let charm = s.find_in_hand(P0, &BOROS_CHARM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, charm)
            .mode(0)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(resolve_top(&s).player(P0).life, 21);
    // Not modal: no trigger.
    let s = Scenario::new()
        .permanent(P0, counter)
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
    assert_eq!(s.stack.len(), 1);
}

/// Rule 608.2c: the chosen modes are followed in the order written,
/// whatever order they were chosen in. A spell's modes are given in that
/// order (with their targets), so a list out of order is refused: Final
/// Showdown's "choose a creature, it gains indestructible" then "destroy
/// all creatures" can't run the other way round.
#[test]
fn a_spells_modes_are_given_in_the_order_written() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[FINAL_SHOWDOWN])
        .mana(P0, ManaType::White, 7)
        .build();
    let err = cast_modes(&s, &FINAL_SHOWDOWN, vec![], vec![2, 1]).unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[FINAL_SHOWDOWN])
        .mana(P0, ManaType::White, 7)
        .build();
    let card = s.find_in_hand(P0, &FINAL_SHOWDOWN).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![1, 2])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Rule 608.2c: a triggered ability's modes, chosen one at a time, are
/// followed in the order written: "draw a card" before "discard your
/// hand" even when the discard was chosen first.
#[test]
fn a_triggered_abilitys_modes_follow_the_order_written() {
    let fan = CardDefinition::creature(OracleId::new("fan"), "Fan", "{0}", &[], 2, 2).with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (vec![], Effect::draw(1)),
                (
                    vec![],
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                ),
            ],
        )
        .choosing_at_least(1),
    );
    let s = Scenario::new()
        .card_in_hand(P0, fan)
        .library(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Fan").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    let Some(Decision::TriggerMode { available, .. }) = s.pending.clone() else {
        panic!("expected a second mode choice, got {:?}", s.pending);
    };
    let draw = available.iter().position(|m| *m == 0).unwrap();
    let s = option(&s, P0, draw);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 0, "drew, then discarded the hand");
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Rules 700.2 / 700.2a: "{0}: Choose one that hasn't been chosen —" on an
/// activated ability: a mode chosen once can't be chosen again for that
/// object, the queries say which modes are taken, and once every mode has
/// been chosen the ability can't be activated.
#[test]
fn an_activated_ability_chooses_a_mode_that_hasnt_been_chosen() {
    let gain = |n: i32| {
        SpellMode::new(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(n),
            },
        )
    };
    let bowls = CardDefinition::artifact(OracleId::new("test-bowls"), "Test Bowls", "{0}")
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![gain(1), gain(2)],
                ..ActivatedAbility::new(vec![], vec![], Effect::seq(vec![]))
            })
            .modes_once()
            .with_text("{0}: Choose one that hasn't been chosen —"),
        );
    let s = Scenario::new().permanent(P0, bowls).build();
    let bowls = s
        .permanents()
        .find(|o| o.card.name == "Test Bowls")
        .unwrap()
        .id;
    let with_mode = |s: &GameState, mode: usize| {
        apply(
            s,
            GameAction::activate(P0, bowls, 0).mode(mode).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_top(&with_mode(&s, 0).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(with_mode(&s, 0).is_err(), "already chosen");
    let modes = &queries::abilities(&s, bowls, None)[0].modes;
    assert!(modes[0].chosen && !modes[1].chosen);
    assert!(queries::can_activate(&s, P0, bowls, 0));

    let s = resolve_top(&with_mode(&s, 1).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(with_mode(&s, 1).is_err());
    assert!(!queries::can_activate(&s, P0, bowls, 0), "no mode left");
}

/// Rule 700.2: "{1}: Choose one that hasn't been chosen this turn —" on an
/// activated ability: only this turn's choices count; next turn every mode
/// is available again.
#[test]
fn an_activated_ability_chooses_a_mode_not_chosen_this_turn() {
    let gain = |n: i32| {
        SpellMode::new(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(n),
            },
        )
    };
    let bowls = CardDefinition::artifact(OracleId::new("test-bowls"), "Test Bowls", "{0}")
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![gain(1), gain(2)],
                ..ActivatedAbility::new(vec![], vec![], Effect::seq(vec![]))
            })
            .modes_once_each_turn()
            .with_text("{0}: Choose one that hasn't been chosen this turn —"),
        );
    let s = Scenario::new()
        .permanent(P0, bowls)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bowls = s
        .permanents()
        .find(|o| o.card.name == "Test Bowls")
        .unwrap()
        .id;
    let with_mode = |s: &GameState, mode: usize| {
        apply(
            s,
            GameAction::activate(P0, bowls, 0).mode(mode).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_top(&with_mode(&s, 0).unwrap());
    assert!(with_mode(&s, 0).is_err(), "already chosen this turn");
    let modes = &queries::abilities(&s, bowls, None)[0].modes;
    assert!(modes[0].chosen && !modes[1].chosen);
    let s = resolve_top(&with_mode(&s, 1).unwrap());
    assert!(
        !queries::can_activate(&s, P0, bowls, 0),
        "no mode left this turn"
    );
    // P1's turn: both again.
    let s = advance_until(&s, |n| n.turn.number == 2 && n.priority == Some(P1));
    let s = act(&s, GameAction::pass(P1));
    let s = with_mode(&s, 0);
    assert!(s.is_ok(), "{s:?}");
}

/// Rules 700.2 / 700.2b: "choose one at random —": as the ability is put
/// on the stack, its mode is chosen at random (`state.rng`) with no
/// decision, only among the modes that can be chosen (a mode with no legal
/// target can't be).
#[test]
fn a_mode_chosen_at_random_is_one_that_can_be_chosen() {
    let merry = CardDefinition::enchantment(OracleId::new("test-merry"), "Merry", "{0}")
        .with_ability(
            Ability::triggered_modal(
                Trigger::your_upkeep(),
                None,
                vec![
                    (vec![], Effect::gain_life(1)),
                    (vec![], Effect::gain_life(2)),
                    (
                        vec![TargetSpec::object(
                            ObjectFilter::permanent().with_type(CardType::Artifact),
                        )],
                        Effect::Destroy(Objects::Target(0)),
                    ),
                ],
                false,
            )
            .modes_at_random(),
        );
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..20 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::Untap)
            .permanent(P0, merry.clone())
            .library(P0, &[FOREST; 3])
            .build();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        assert!(s.pending.is_none(), "nobody chooses the mode");
        assert_eq!(s.turn.step, Step::Upkeep);
        let s = resolve_top(&s);
        let gained = s.player(P0).life - 20;
        assert!([1, 2].contains(&gained), "gained {gained}");
        seen.insert(gained);
    }
    assert_eq!(seen.len(), 2, "either mode may come up");
}

/// "When this enters, you may choose two. Each mode must target a
/// different player. • Target player gains 1 life. • Target player gains
/// 10 life. • Target player gains 100 life."
fn test_elder() -> CardDefinition {
    let gain = |n: i32| {
        (
            vec![TargetSpec::player().each_different()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(n),
            },
        )
    };
    CardDefinition::creature(OracleId::new("test-elder"), "Test Elder", "{0}", &[], 2, 2)
        .with_ability(
            Ability::triggered_modal_choose(
                Trigger::this_enters(),
                None,
                2,
                vec![gain(1), gain(10), gain(100)],
            )
            .choosing_all_or_none(),
        )
}

fn elder_enters() -> GameState {
    let s = Scenario::new().card_in_hand(P0, test_elder()).build();
    let card = s.find_in_hand_named(P0, "Test Elder").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// Rule 700.2: "you may choose two": none (the ability is removed), or
/// exactly two; once one is chosen, stopping isn't offered.
#[test]
fn you_may_choose_two_is_two_or_none() {
    let s = elder_enters();
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        panic!("expected a mode choice, got {:?}", s.pending);
    };
    let none = option(&s, P0, choose_none.expect("may choose none"));
    assert!(none.stack.is_empty() && none.pending.is_none());
    let s = option(&s, P0, 0);
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        panic!("expected a second mode choice, got {:?}", s.pending);
    };
    assert_eq!(choose_none, None, "two, not one");
}

/// Rule 115.3 (an exception the text states): each mode targets a
/// different player.
#[test]
fn each_mode_must_target_a_different_player() {
    let s = option(&option(&elder_enters(), P0, 0), P0, 2);
    // Once the first is chosen, only the other is offered for the second.
    let after = |chosen: Vec<Target>| {
        let query = mtg_engine::queries::TargetQuery {
            chosen,
            ..Default::default()
        };
        let second = mtg_engine::queries::target_options(&s, P0, &query)
            .unwrap()
            .remove(1);
        assert!(second.depends_on_earlier);
        second.legal
    };
    assert_eq!(after(vec![]).len(), 2);
    assert_eq!(after(vec![Target::Player(P0)]), [Target::Player(P1)]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P0), Target::Player(P0)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Player(P0)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 21);
    assert_eq!(s.player(P0).life, 120);
}

/// Rules 700.2b / 115.3: "Each mode must target a different player": a mode
/// that would leave no different player for its target can't be chosen. With
/// one opponent, "choose one or more" is one mode, and "choose two" none.
#[test]
fn no_more_modes_than_different_targets() {
    let gain = |n: i32| {
        (
            vec![TargetSpec::opponent().each_different()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(n),
            },
        )
    };
    let enters = |choosing: fn(Ability) -> Ability| {
        let ability = Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![gain(1), gain(10), gain(100)],
        );
        let id = OracleId::new("test-envoy");
        let envoy = CardDefinition::creature(id, "Test Envoy", "{0}", &[], 2, 2)
            .with_ability(choosing(ability));
        let s = Scenario::new().card_in_hand(P0, envoy).build();
        let card = s.find_in_hand_named(P0, "Test Envoy").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = enters(|a| a.choosing_at_least(1));
    assert_eq!(available_modes(&s), [0, 1, 2]);
    let s = option(&s, P0, 1);
    assert!(
        !matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "no other opponent for a second mode"
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(resolve_top(&s).player(P1).life, 30);
    for two in [
        |a| a,
        Ability::choosing_all_or_none as fn(Ability) -> Ability,
    ] {
        let s = enters(two);
        assert!(
            s.pending.is_none() && s.stack.is_empty(),
            "two can't be chosen"
        );
    }
}

/// Rules 700.2d / 601.2c: a chosen mode's target that refers to an earlier
/// target of the same mode ("target player shuffles up to three target
/// cards from their graveyard") is judged within that mode's own targets,
/// whatever modes come before it.
#[test]
fn a_modes_target_referring_to_its_own_earlier_target() {
    let command = CardDefinition::instant(OracleId::new("test-command"), "Test Command", "{0}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::creature()], Effect::gain_life(1)),
                (
                    vec![
                        TargetSpec::player(),
                        TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .owned_by(ControllerFilter::TargetPlayer(0)),
                        )
                        .up_to(Amount::Fixed(3)),
                    ],
                    Effect::PutIntoLibrary {
                        what: Objects::EachTarget,
                        position: LibraryPosition::Shuffled,
                    },
                ),
            ],
        );
    let s = Scenario::new()
        .card_in_hand(P0, command)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST])
        .graveyard(P0, &[ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Command").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let cast = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1])
                .targets(targets)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast(vec![
            Target::Object(bears),
            Target::Player(P1),
            Target::Object(island)
        ])
        .is_err(),
        "not a card in that player's graveyard"
    );
    let s = cast(vec![
        Target::Object(bears),
        Target::Player(P1),
        Target::Object(forest),
    ])
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Rules 700.2d / 107.3a: "Choose X. You may choose the same mode more than
/// once": as many modes as the X announced, none for 0; a copy has the same
/// ones.
#[test]
fn a_spell_choosing_x_modes() {
    let modes = || {
        vec![
            (vec![], Effect::gain_life(1)),
            (vec![TargetSpec::any_target()], Effect::damage(2, 0)),
        ]
    };
    let position = |repeatable: bool| {
        Scenario::new()
            .card_in_hand(
                P0,
                CardDefinition::sorcery(OracleId::new("test-x"), "Choose X", "{X}{X}{B}")
                    .modal_choose_x(repeatable, modes()),
            )
            .mana(P0, ManaType::Black, 7)
            .build()
    };
    let cast_with = |s: &GameState, x: u32, modes: &[usize]| {
        let card = s.find_in_hand_named(P0, "Choose X").unwrap();
        let targets = modes.iter().filter(|m| **m == 1);
        let targets = targets.map(|_| Target::Player(P1)).collect();
        let cast = GameAction::cast(P0, card)
            .x(x)
            .modes(modes.to_vec())
            .targets(targets)
            .payment(Payment::from_pool())
            .build();
        apply(s, cast, &ApplyFlags::NONE)
    };
    let s = position(true);
    let card = s.find_in_hand_named(P0, "Choose X").unwrap();
    let info = mtg_engine::queries::cast_info(&s, card, false).unwrap();
    assert!(info.choose_x && info.has_x);
    assert_eq!(
        info.labels.modes.as_deref(),
        Some("Choose X (a mode may be chosen more than once)")
    );
    let three = resolve_top(&cast_with(&s, 3, &[0, 1, 1]).unwrap());
    assert_eq!((three.player(P0).life, three.player(P1).life), (21, 16));
    let none = cast_with(&s, 0, &[]).unwrap();
    assert_eq!(none.player(P0).mana_pool.total(), 6);
    let none = resolve_top(&none);
    assert_eq!((none.player(P0).life, none.player(P1).life), (20, 20));
    assert!(cast_with(&s, 2, &[0]).is_err(), "too few");
    assert!(cast_with(&s, 1, &[0, 0]).is_err(), "too many");
    assert!(cast_with(&s, 1, &[]).is_err());
    let one = GameAction::cast(P0, card)
        .x(1)
        .mode(Some(0))
        .payment(Payment::from_pool())
        .build();
    assert!(
        apply(&s, one, &ApplyFlags::NONE).is_err(),
        "modes, not mode"
    );
    let s = position(false);
    assert!(cast_with(&s, 2, &[0, 0]).is_err(), "each at most once");
    assert!(cast_with(&s, 2, &[0, 1]).is_ok());
}
