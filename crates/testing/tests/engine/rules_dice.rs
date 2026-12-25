//! Rolling dice (rule 706): one or several at once (706.1), the natural
//! result and modifiers (706.2), the results table (706.3, 706.3a), rolling
//! again (706.3c), an ignored roll (706.6) and "whenever you roll one or more dice" / "a natural 20"
//! triggers.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::rng::Rng;

use mtg_engine::mechanics::dice;

use mtg_engine::*;

/// A seed whose first d`sides` rolls are `naturals`, in order.
fn seed_for(sides: u64, naturals: &[u64]) -> u64 {
    (0..100_000u64)
        .find(|seed| {
            let mut r = Rng::new(*seed);
            naturals.iter().all(|n| r.below(sides) + 1 == *n)
        })
        .expect("a seed")
}

/// "Roll a d20. 1–9: gain 1 life. 10–19: gain 2 life. 20: gain 5 life."
fn table() -> Effect {
    Effect::roll_die(
        20,
        vec![
            (1, 9, Effect::gain_life(1)),
            (10, 19, Effect::gain_life(2)),
            (20, 20, Effect::gain_life(5)),
        ],
    )
}

fn roller(effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-roll"), "Test Roll", "{0}").spell(vec![], effect)
}

/// Casts and resolves the roller with the game's dice rolling `naturals`.
fn roll(s: &GameState, naturals: &[u64]) -> GameState {
    roll_sided(s, 20, naturals)
}

fn rolls(s: &GameState) -> Vec<(u32, i32)> {
    s.history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DieRolled {
                natural, result, ..
            } => Some((*natural, *result)),
            _ => None,
        })
        .collect()
}

/// Rules 706.1a / 706.3 / 706.3a: a d20's result picks the row of the
/// results table it falls in.
#[test]
fn a_results_table_follows_the_roll() {
    let s = Scenario::new().card_in_hand(P0, roller(table())).build();
    for (natural, life) in [(5, 21), (15, 22), (20, 25)] {
        let after = roll(&s, &[natural]);
        assert_eq!(after.player(P0).life, life, "natural {natural}");
        assert_eq!(rolls(&after), vec![(natural as u32, natural as i32)]);
    }
}

/// Rules 706.2 / 706.3b: "roll a d20 and subtract the number of cards in
/// your hand. If the result is 0 or less, discard your hand": the roll,
/// its modifier and the instruction for the result are one ability; the
/// modified result picks the row; the natural result stays recorded.
#[test]
fn a_modifier_changes_the_result() {
    let deck = roller(
        Effect::roll_die(20, vec![(1, 20, Effect::gain_life(1))])
            .die_modifier(Amount::Scaled(
                Box::new(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    what: Aggregate::Count,
                }),
                -1,
            ))
            .die_result_at_most(
                0,
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
            ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, deck)
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let low = roll(&s, &[2]);
    assert!(low.player(P0).hand.is_empty(), "2 - 3 = -1: discarded");
    assert_eq!(low.player(P0).life, 20);
    assert_eq!(rolls(&low), vec![(2, -1)]);
    let high = roll(&s, &[10]);
    assert_eq!(high.player(P0).hand.len(), 3);
    assert_eq!(high.player(P0).life, 21);
}

/// Rule 706.6: "if you would roll one or more dice, instead roll that many
/// dice plus one and ignore the lowest roll": the higher of two counts, and
/// the ignored roll never happened (one roll recorded).
#[test]
fn an_extra_die_and_the_lowest_ignored() {
    let guide = CardDefinition::enchantment(OracleId::new("test-guide"), "Test Guide", "{0}")
        .with_ability(Ability::Static(StaticAbility::RollExtraDie {
            who: Who::You,
            ignoring: Default::default(),
            next_time: false,
        }));
    let s = Scenario::new()
        .permanent(P0, guide)
        .card_in_hand(P0, roller(table()))
        .build();
    let after = roll(&s, &[3, 17]);
    assert_eq!(after.player(P0).life, 22, "17 kept");
    assert_eq!(rolls(&after), vec![(17, 17)]);
    let after = roll(&s, &[20, 4]);
    assert_eq!(after.player(P0).life, 25, "20 kept");
}

/// "Whenever you roll one or more dice" triggers once per roll; "when you
/// roll a natural 20, return this card from your graveyard to your hand"
/// works from the graveyard.
#[test]
fn rolling_triggers_and_a_natural_twenty() {
    let fan = CardDefinition::enchantment(OracleId::new("test-fan"), "Test Fan", "{0}")
        .with_ability(
            Ability::triggered(Trigger::rolls_dice(Who::You), vec![], Effect::draw(1))
                .with_text("roll"),
        );
    let crit = CardDefinition::instant(OracleId::new("test-crit"), "Test Crit", "{0}")
        .spell(vec![], Effect::gain_life(1))
        .with_ability(Ability::triggered_from_graveyard(
            Trigger::rolls_natural(Who::You, 20),
            None,
            vec![],
            Effect::ReturnToHand(Objects::This),
        ));
    let s = Scenario::new()
        .permanent(P0, fan)
        .card_in_graveyard(P0, crit)
        .card_in_hand(P0, roller(table()))
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let low = roll(&s, &[7]);
    assert_eq!(low.stack.len(), 1, "the roll trigger only");
    let high = roll(&s, &[20]);
    assert_eq!(high.stack.len(), 2, "and the natural 20");
    let mut high = high;
    while !high.stack.is_empty() {
        high = resolve_top(&high);
    }
    assert!(high.find_in_hand_named(P0, "Test Crit").is_some());
}

/// Rule 706.3c: "you may roll again": the same die and table again.
#[test]
fn rolling_again_uses_the_same_table() {
    let wild = roller(Effect::roll_die(
        20,
        vec![
            (1, 14, Effect::gain_life(1)),
            (
                15,
                20,
                Effect::seq(vec![
                    Effect::gain_life(2),
                    Effect::Optional {
                        effect: Box::new(Effect::RollAgain),
                    },
                ]),
            ),
        ],
    ));
    let s = Scenario::new().card_in_hand(P0, wild).build();
    let s = roll(&s, &[16, 3]);
    assert_eq!(s.player(P0).life, 22);
    let again = option(&s, P0, 1);
    assert_eq!(again.player(P0).life, 23, "rolled a 3: gain 1");
    let stop = option(&s, P0, 0);
    assert_eq!(stop.player(P0).life, 22);
}

/// A game whose next d`sides` rolls are `naturals`, with a card in hand
/// that does `effect` (free).
fn game_rolling(s: Scenario, sides: u64, naturals: &[u64], effect: Effect) -> GameState {
    let mut s = s.card_in_hand(P0, roller(effect)).build();
    s.rng = Rng::new(seed_for(sides, naturals));
    s
}

fn cast_roller(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Roll").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// "If you would roll one or more dice, instead roll that many dice plus
/// one and ignore the lowest roll."
fn guide() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-guide"), "Test Guide", "{0}").with_ability(
        Ability::Static(StaticAbility::RollExtraDie {
            who: Who::You,
            ignoring: Default::default(),
            next_time: false,
        }),
    )
}

/// "Whenever you roll one or more dice, you gain life equal to the highest
/// result."
fn gambler() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-gambler"), "Test Gambler", "{0}").with_ability(
        Ability::triggered(
            Trigger::rolls_dice(Who::You),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ),
    )
}

fn gain(name: &'static str) -> Effect {
    Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::named(name),
    }
}

fn opponent_loses(name: &'static str) -> Effect {
    Effect::LoseLife {
        player: PlayerRef::EachOpponent,
        amount: Amount::named(name),
    }
}

/// "Roll two d8 and choose one result. You gain that much life. Each
/// opponent loses life equal to the other result."
fn two_and_choose() -> Effect {
    Effect::seq(vec![
        Effect::roll_and_choose(2, 8, "that", "other"),
        gain("that"),
        opponent_loses("other"),
    ])
}

/// Rules 706.2 / 706.4: "X, where X is the result": the result, modifiers
/// included, is the roll's number.
#[test]
fn the_result_without_a_table_is_a_number() {
    let s = game_rolling(
        Scenario::new(),
        20,
        &[7],
        Effect::seq(vec![
            Effect::roll_die(20, vec![])
                .die_modifier(Amount::Fixed(3))
                .named("result"),
            gain("result"),
        ]),
    );
    assert_eq!(cast_roller(&s).player(P0).life, 30);
}

/// Rules 706.4 / 608.2d: "roll two d8 and choose one result": both are
/// rolled, then the player chooses; the rest reads that result and the
/// other. One roll of several dice is one "whenever you roll one or more
/// dice" (603.2c).
#[test]
fn rolling_two_and_choosing_a_result() {
    let s = game_rolling(
        Scenario::new().permanent(P0, gambler()),
        8,
        &[3, 6],
        two_and_choose(),
    );
    let s = cast_roller(&s);
    assert_eq!(rolls(&s), vec![(3, 3), (6, 6)]);
    let labels = queries::choice_labels(&s);
    assert_eq!(labels.len(), 2);
    assert!(
        labels[0].to_lowercase().contains("choose 3") && labels[0].contains('6'),
        "{labels:?}"
    );
    let low = option(&s, P0, 0);
    assert_eq!((low.player(P0).life, low.player(P1).life), (23, 14));
    assert_eq!(low.stack.len(), 1, "one roll, one trigger");
    let high = option(&s, P0, 1);
    assert_eq!((high.player(P0).life, high.player(P1).life), (26, 17));
    assert_eq!(resolve_top(&high).player(P0).life, 32, "the highest result");
}

/// Both dice show the same: nothing to choose, and the other result is the
/// other die's.
#[test]
fn two_equal_results_leave_no_choice() {
    let s = game_rolling(Scenario::new(), 8, &[5, 5], two_and_choose());
    let s = cast_roller(&s);
    assert!(s.pending.is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (25, 15));
}

/// Rule 706.6: "roll that many dice plus one and ignore the lowest roll"
/// adds one die to the whole roll, not one to each; the choice is among
/// the two left.
#[test]
fn one_extra_die_for_the_whole_roll() {
    let s = game_rolling(
        Scenario::new().permanent(P0, guide()),
        8,
        &[4, 2, 7, 8],
        two_and_choose(),
    );
    let s = cast_roller(&s);
    assert_eq!(rolls(&s), vec![(4, 4), (7, 7)]);
    let s = option(&s, P0, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (27, 16));
}

/// Rule 706.6: "roll two d20 and ignore the lower roll": the ignored roll
/// happened to nobody, tied or not, and the table reads the other.
#[test]
fn ignoring_the_lower_roll() {
    let Effect::RollDie(rows) = table() else {
        unreachable!()
    };
    let two = || {
        let mut two = Effect::roll_dice(Amount::Fixed(2), 20).ignoring_lowest_roll();
        if let Effect::RollDie(r) = &mut two {
            r.results = rows.results.clone();
        }
        two
    };
    for (naturals, kept, life) in [([12, 4], 12, 22), ([4, 20], 20, 25), ([9, 9], 9, 21)] {
        let s = game_rolling(Scenario::new(), 20, &naturals, two());
        let s = cast_roller(&s);
        assert_eq!(rolls(&s), vec![(kept, kept as i32)]);
        assert_eq!(s.player(P0).life, life);
    }
    // With an extra die, three are rolled and one is left.
    let s = game_rolling(
        Scenario::new().permanent(P0, guide()),
        20,
        &[3, 11, 5],
        two(),
    );
    assert_eq!(rolls(&cast_roller(&s)), vec![(11, 11)]);
}

/// "Roll X d6 ... the total of those results" (rule 706.4); with X 0 no die
/// is rolled, so nothing adds one (614.1a) and nothing triggers.
#[test]
fn the_total_of_several_dice() {
    let total = |n| {
        Effect::seq(vec![
            Effect::roll_dice(Amount::Fixed(n), 6).named("total"),
            gain("total"),
        ])
    };
    let s = game_rolling(Scenario::new(), 6, &[2, 5, 5], total(3));
    assert_eq!(cast_roller(&s).player(P0).life, 32);
    let watched = Scenario::new()
        .permanent(P0, guide())
        .permanent(P0, gambler());
    let s = cast_roller(&game_rolling(watched, 6, &[2], total(0)));
    assert_eq!(s.player(P0).life, 20);
    assert!(rolls(&s).is_empty() && s.stack.is_empty());
}

/// Rule 608.2c: whoever performs the instruction rolls: their triggers see
/// it, their extra die counts.
#[test]
fn each_player_rolls_their_own_die() {
    let s = game_rolling(
        Scenario::new()
            .permanent(P0, gambler())
            .permanent(P1, guide()),
        20,
        &[8, 3, 15],
        Effect::seq(vec![
            Effect::roll_die(20, vec![]).named("yours"),
            Effect::performed_by(PlayerRef::EachOpponent, Effect::roll_die(20, vec![]))
                .named("theirs"),
            gain("yours"),
            opponent_loses("theirs"),
        ]),
    );
    let s = cast_roller(&s);
    let by: Vec<_> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DieRolled {
                player, natural, ..
            } => Some((*player, *natural)),
            _ => None,
        })
        .collect();
    assert_eq!(by, vec![(P0, 8), (P1, 15)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (28, 5));
    assert_eq!(s.stack.len(), 1, "only your roll");
}

/// Rules 706.1a / 706.2: "whenever you roll a die's highest natural
/// result": the natural result, whatever the modifier, once for each die.
#[test]
fn a_dies_highest_natural_result() {
    let ward = || {
        CardDefinition::enchantment(OracleId::new("test-ward"), "Test Ward", "{0}").with_ability(
            Ability::triggered(
                Trigger::rolls_highest_natural(Who::You),
                vec![],
                Effect::gain_life(1),
            ),
        )
    };
    for (naturals, triggers) in [([4, 4], 2), ([4, 3], 1), ([3, 3], 0)] {
        let s = game_rolling(
            Scenario::new().permanent(P0, ward()),
            4,
            &naturals,
            Effect::roll_dice(Amount::Fixed(2), 4).die_modifier(Amount::Fixed(1)),
        );
        assert_eq!(cast_roller(&s).stack.len(), triggers, "{naturals:?}");
    }
}

/// Rules 118.3 / 706.1: "{0}, Roll a d8: You gain X life, where X is the
/// result": rolled as the cost is paid, so before the ability resolves, and
/// X on the stack is the result, whatever X the action says.
#[test]
fn rolling_a_die_as_a_cost() {
    let golem = CardDefinition::artifact(OracleId::new("test-golem"), "Test Golem", "{0}")
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RollDie { sides: 8 },
                    Cost::Mana(ManaCost::parse("{1}").unwrap()),
                ],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            )
            .with_text("gain X"),
        );
    let mut s = Scenario::new()
        .permanent(P0, golem)
        .permanent(P0, gambler())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    s.rng = Rng::new(seed_for(8, &[6]));
    let id = s.find_on_battlefield_named(P0, "Test Golem").unwrap();
    let i = ability_index(&s, id, "gain X");
    assert!(queries::can_activate(&s, P0, id, i));
    let s = activate_x(&s, P0, id, i, vec![], Payment::from_pool(), 2).unwrap();
    assert_eq!(rolls(&s), vec![(6, 6)]);
    assert_eq!(s.stack.len(), 2, "the ability and the roll's trigger");
    assert_eq!(s.stack[0].x, 6);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 32);
    assert!(
        activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err(),
        "no mana left"
    );
}

/// Names the engine reads: both a choice's names are given by the roll
/// (`misused_names`), and a name nothing reads is found.
#[test]
fn the_names_of_a_choice_of_results() {
    assert_eq!(misused_names(&roller(two_and_choose())), vec![]);
    let unread = Effect::seq(vec![
        Effect::roll_and_choose(2, 8, "that", "other"),
        gain("that"),
    ]);
    assert_eq!(misused_names(&roller(unread)), vec![Name::new("other")]);
}

/// `roll`, with dice of `sides` sides.
fn roll_sided(s: &GameState, sides: u64, naturals: &[u64]) -> GameState {
    let mut s = s.clone();
    s.rng = Rng::new(seed_for(sides, naturals));
    let card = s.find_in_hand_named(P0, "Test Roll").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// "Roll three d6. You gain 1 life for each even result. If you rolled 6
/// exactly twice, draw a card."
fn three_dice() -> Effect {
    Effect::seq(vec![
        Effect::roll_dice(Amount::Fixed(3), 6),
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::dice_rolled(vec![EventPredicate::AmountEven]),
        },
        Effect::when(
            Condition::AmountEquals {
                amount: Amount::dice_rolled(vec![
                    EventPredicate::AmountAtLeast(6),
                    EventPredicate::AmountAtMost(6),
                ]),
                n: 2,
            },
            Effect::draw(1),
        ),
    ])
}

/// Rules 706.1 / 706.4: several dice in one roll, each with its result, and
/// numbers over the results of this roll alone.
#[test]
fn several_dice_are_rolled_at_once() {
    let s = Scenario::new()
        .card_in_hand(P0, roller(three_dice()))
        .card_in_hand(P0, roller(three_dice()))
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let after = roll_sided(&s, 6, &[6, 3, 6]);
    assert_eq!(rolls(&after), vec![(6, 6), (3, 3), (6, 6)]);
    assert_eq!(after.player(P0).life, 22, "two even results");
    assert_eq!(after.player(P0).library.len(), 1, "6 exactly twice");
    // The earlier rolls don't count for the next one.
    let after = roll_sided(&after, 6, &[2, 6, 1]);
    assert_eq!(after.player(P0).life, 24, "two even results more");
    assert_eq!(after.player(P0).library.len(), 1, "one 6 this time");
    let after = roll_sided(&s, 6, &[6, 6, 6]);
    assert_eq!(after.player(P0).library.len(), 2, "three 6s aren't two");
}

/// Rules 603.2c / 706.2: "whenever you roll one or more dice" triggers once
/// for the roll, "whenever you roll a 4 or higher" for each such result,
/// with the modifiers counted.
#[test]
fn one_roll_of_several_dice_triggers_once() {
    let fan = CardDefinition::enchantment(OracleId::new("test-fan"), "Test Fan", "{0}")
        .with_ability(Ability::triggered(
            Trigger::rolls_dice(Who::You),
            vec![],
            Effect::draw(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::rolled_dice(Who::You).with(EventPredicate::AmountAtLeast(4))),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, fan)
        .card_in_hand(
            P0,
            roller(Effect::roll_dice(Amount::Fixed(3), 6).die_modifier(Amount::Fixed(1))),
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let after = roll_sided(&s, 6, &[3, 2, 6]);
    assert_eq!(rolls(&after), vec![(3, 4), (2, 3), (6, 7)]);
    let after = resolve_stack(&after);
    assert_eq!(after.player(P0).library.len(), 2, "once for the roll");
    assert_eq!(after.player(P0).life, 22, "for the 4 and the 7");
}

/// Rules 706.3a / 706.3c: with several dice, each result's row happens; "roll
/// again" rolls as many.
#[test]
fn several_dice_and_a_results_table() {
    let mut effect = Effect::roll_die(
        6,
        vec![(1, 4, Effect::gain_life(1)), (5, 6, Effect::RollAgain)],
    );
    if let Effect::RollDie(die) = &mut effect {
        die.count = Some(Amount::Fixed(2));
    }
    let s = Scenario::new().card_in_hand(P0, roller(effect)).build();
    let after = roll_sided(&s, 6, &[2, 5, 1, 1]);
    assert_eq!(after.player(P0).life, 23);
    assert_eq!(rolls(&after).len(), 4);
}

/// Rule 706.4: without a results table the result is used as the effect
/// says: "roll a d20. You gain life equal to the result" (after the
/// modifier, 706.2); and a row for a result of N or more (706.3a).
#[test]
fn rule_706_4_a_result_without_a_table() {
    let equal = |die: Effect| {
        Effect::seq(vec![
            die.named("result"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("result"),
            },
        ])
    };
    let with = |e| Scenario::new().card_in_hand(P0, roller(e)).build();
    let s = with(equal(Effect::roll_die(20, vec![])));
    assert_eq!(roll(&s, &[13]).player(P0).life, 33);
    let s = with(equal(
        Effect::roll_die(20, vec![]).die_modifier(Amount::Fixed(3)),
    ));
    assert_eq!(roll(&s, &[13]).player(P0).life, 36);
    let s = with(
        Effect::roll_die(20, vec![(1, 14, Effect::gain_life(1))])
            .die_modifier(Amount::Fixed(5))
            .die_result_at_least(15, Effect::gain_life(7)),
    );
    assert_eq!(roll(&s, &[9]).player(P0).life, 21);
    assert_eq!(roll(&s, &[10]).player(P0).life, 27);
    assert_eq!(roll(&s, &[20]).player(P0).life, 27);
}

/// Rule 706.3a / 706.5: how many of the results are different: 1 of two dice
/// is "you rolled doubles".
#[test]
fn different_results_and_doubles() {
    let effect = |count| {
        Effect::seq(vec![
            Effect::roll_dice(Amount::Fixed(count), 6),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::different_results(),
            },
        ])
    };
    for (naturals, life) in [([1, 4, 4], 22), ([5, 5, 5], 21), ([1, 2, 3], 23)] {
        let s = game_rolling(Scenario::new(), 6, &naturals, effect(3));
        assert_eq!(cast_roller(&s).player(P0).life, life, "{naturals:?}");
    }
    let s = game_rolling(Scenario::new(), 6, &[2, 2], effect(2));
    assert_eq!(cast_roller(&s).player(P0).life, 21, "doubles");
}

/// Rules 603.2c / 706.2: "whenever you roll a 1 or 2, [that many]": once for
/// each such die, with its own result.
#[test]
fn rolling_a_die_triggers_for_each_with_its_result() {
    let acrobat = CardDefinition::enchantment(OracleId::new("test-acrobat"), "Test Acrobat", "{0}")
        .with_ability(Ability::triggered(
            Trigger::rolls_a_die(
                Who::You,
                vec![
                    EventPredicate::AmountAtLeast(1),
                    EventPredicate::AmountAtMost(2),
                ],
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ));
    let s = Scenario::new().permanent(P0, acrobat);
    let s = game_rolling(s, 6, &[2, 5, 1, 2], Effect::roll_dice(Amount::Fixed(4), 6));
    let s = cast_roller(&s);
    assert_eq!(s.stack.len(), 3);
    assert_eq!(resolve_stack(&s).player(P0).life, 25);
}

fn all_named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| *o.card.name == *name)
        .map(|o| o.id)
        .collect()
}

/// Rules 706.6 / 611.2a: "the next time target player would roll one or more
/// dice this turn, instead they roll that many dice plus one and you choose
/// one of those rolls to ignore": once, and the ignored roll never happened.
#[test]
fn a_chosen_roll_is_ignored_the_next_time() {
    let trick = CardDefinition::instant(OracleId::new("test-trick"), "Test Trick", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::player_gets(
            PlayerRef::Controller,
            StaticAbility::RollExtraDie {
                who: Who::TargetPlayer(0),
                ignoring: dice::IgnoredRoll::Chosen,
                next_time: true,
            },
        ),
    );
    let two_rolls = Effect::seq(vec![
        Effect::roll_die(6, vec![]).named("first"),
        Effect::roll_die(6, vec![]).named("second"),
        gain("first"),
        opponent_loses("second"),
    ]);
    // The opponent chooses about player 0's roll.
    let s = Scenario::new()
        .permanent(P0, gambler())
        .card_in_hand(P1, trick.clone());
    let s = game_rolling(s, 6, &[6, 2, 4], two_rolls.clone());
    let s = act(&s, GameAction::pass(P0));
    // Nobody rolled yet: the pass ended the step's priority only for P0.
    let trick_card = s.find_in_hand_named(P1, "Test Trick").unwrap();
    let s = cast_from(
        &s,
        P1,
        trick_card,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = cast_roller(&s);
    let (player, results, options) = dice_options(&s);
    assert_eq!((player, results), (P1, vec![6, 2]));
    assert_eq!(options.len(), 2);
    let after = dice_answer(&s, |o| *o == dice::RollOption::Ignore { result: 6 });
    assert_eq!(
        rolls(&after),
        vec![(2, 2), (4, 4)],
        "one die the second time"
    );
    let after = resolve_stack(&after);
    assert_eq!(after.player(P1).life, 16);
    assert_eq!(after.player(P0).life, 20 + 2 + 2 + 4);
    let after = dice_answer(&s, |o| *o == dice::RollOption::Ignore { result: 2 });
    assert_eq!(rolls(&after), vec![(6, 6), (4, 4)]);
    // Rule 611.2a: not used by its controller's own roll.
    let own = Scenario::new().card_in_hand(P0, trick);
    let s = game_rolling(own, 6, &[3, 5], two_rolls);
    let card = s.find_in_hand_named(P0, "Test Trick").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let s = cast_roller(&s);
    assert_eq!(rolls(&s), vec![(3, 3), (5, 5)]);
}

/// "After you roll a die, you may pay 1 life. If you do, increase or
/// decrease the result by 1. Do this only once each turn."
fn shift() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-shift"), "Test Shift", "{0}").with_ability(
        Ability::Static(StaticAbility::ChangesRolls {
            sides: None,
            change: dice::RollChange::IncreaseOrDecrease(1),
            cost: Some(Cost::PayLife(1)),
            once_each_turn: true,
        }),
    )
}

/// "After you roll a die, you may remove a +1/+1 counter from this creature.
/// If you do, increase or decrease the result by 1."
fn nudger() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-nudger"),
        "Test Nudger",
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::ChangesRolls {
        sides: None,
        change: dice::RollChange::IncreaseOrDecrease(1),
        cost: Some(Cost::RemoveCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: 1,
        }),
        once_each_turn: false,
    }))
}

/// Rules 706.2a-b: the player sees every result, then pays and shifts one,
/// once each turn; the roll's triggers and the instruction see what's left.
#[test]
fn a_result_is_increased_or_decreased_once_each_turn() {
    let two = Effect::seq(vec![
        Effect::roll_dice(Amount::Fixed(2), 6).named("total"),
        gain("total"),
    ]);
    let s = Scenario::new()
        .permanent(P0, shift())
        .permanent(P0, gambler())
        .card_in_hand(P0, roller(two.clone()));
    let s = game_rolling(s, 6, &[6, 3, 1, 1], two);
    let s = cast_roller(&s);
    let (player, results, options) = dice_options(&s);
    assert_eq!((player, results), (P0, vec![6, 3]));
    assert_eq!(options.len(), 5, "keep, 6 to 7 or 5, 3 to 4 or 2");
    let kept = dice_answer(&s, |o| *o == dice::RollOption::Keep);
    assert_eq!(kept.player(P0).life, 29, "nothing paid");
    let s = dice_answer(&s, |o| {
        matches!(
            o,
            dice::RollOption::Change {
                result: 6,
                to: 7,
                ..
            }
        )
    });
    assert_eq!(rolls(&s), vec![(6, 7), (3, 3)]);
    assert_eq!(s.player(P0).life, 20 - 1 + 10);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20 - 1 + 10 + 7);
    // Once each turn: no question about the next roll.
    let s = cast_roller(&s);
    assert_eq!(rolls(&s).len(), 4);
    // Kept, it's still there to be used.
    assert!(matches!(
        cast_roller(&resolve_stack(&kept)).pending,
        Some(Decision::DiceRolled { .. })
    ));
}

/// Rules 706.2a-b / 118.3: a cost for each change: one ability changes each
/// die once, two of them both the same die, and with nothing to pay with
/// there's no question.
#[test]
fn several_effects_change_the_same_result() {
    let one = Effect::seq(vec![Effect::roll_die(6, vec![]).named("r"), gain("r")]);
    let bare = Scenario::new().permanent(P0, nudger());
    let s = cast_roller(&game_rolling(bare, 6, &[3], one.clone()));
    assert_eq!(s.player(P0).life, 23, "no counter to remove");
    let s = Scenario::new()
        .permanent(P0, nudger())
        .permanent(P0, nudger());
    let mut s = game_rolling(s, 6, &[6], one);
    let nudgers = all_named(&s, "Test Nudger");
    for n in &nudgers {
        s.objects
            .get_mut(n)
            .unwrap()
            .counters
            .insert(CounterKind::PlusOnePlusOne, 2);
    }
    let s = cast_roller(&s);
    let up = |s: &GameState, by: ObjectId| {
        dice_answer(
            s,
            |o| matches!(o, dice::RollOption::Change { source, result, to } if *source == by && to > result),
        )
    };
    let s = up(&s, nudgers[0]);
    let (_, results, options) = dice_options(&s);
    assert_eq!(results, vec![7]);
    assert_eq!(options.len(), 3, "keep, or the other's two");
    let s = up(&s, nudgers[1]);
    assert_eq!(s.player(P0).life, 28);
    assert_eq!(pt(&s, nudgers[0]), (2, 2));
    assert_eq!(pt(&s, nudgers[1]), (2, 2));
}

/// Rules 614.1a / 701.12a / 208.4b: "instead roll them and you may exchange
/// one result with this creature's base power or base toughness": one result
/// at most, of the named kind of die, before the instruction's modifier.
#[test]
fn a_result_is_exchanged_with_base_power_or_toughness() {
    let whacker = CardDefinition::creature(
        OracleId::new("test-whacker"),
        "Test Whacker",
        "{0}",
        &[],
        2,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::ChangesRolls {
        sides: Some(6),
        change: dice::RollChange::ExchangeWithBasePowerOrToughness,
        cost: None,
        once_each_turn: false,
    }));
    let roll = |sides| {
        Effect::seq(vec![
            Effect::roll_dice(Amount::Fixed(2), sides)
                .die_modifier(Amount::Fixed(1))
                .named("r"),
            gain("r"),
        ])
    };
    let with = Scenario::new().permanent(P0, whacker.clone());
    let mut s = game_rolling(with, 6, &[3, 5], roll(6));
    let whacks = all_named(&s, "Test Whacker")[0];
    // Counters aren't part of the base power and toughness.
    s.objects
        .get_mut(&whacks)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    let s = cast_roller(&s);
    let (_, results, options) = dice_options(&s);
    assert_eq!(results, vec![3, 5]);
    assert_eq!(options.len(), 4, "keep; 3 or 5 with 2; 3 with 5");
    let kept = dice_answer(&s, |o| *o == dice::RollOption::Keep);
    assert_eq!((kept.player(P0).life, pt(&kept, whacks)), (30, (3, 6)));
    let power = dice_answer(&s, |o| {
        matches!(
            o,
            dice::RollOption::Exchange {
                result: 5,
                to: 2,
                toughness: false,
                ..
            }
        )
    });
    assert_eq!((power.player(P0).life, pt(&power, whacks)), (27, (6, 6)));
    assert_eq!(rolls(&power), vec![(3, 4), (5, 3)]);
    let toughness = dice_answer(&s, |o| {
        matches!(
            o,
            dice::RollOption::Exchange {
                result: 3,
                toughness: true,
                ..
            }
        )
    });
    assert_eq!(
        (toughness.player(P0).life, pt(&toughness, whacks)),
        (32, (3, 4))
    );
    // Another kind of die, or another player's.
    let s = game_rolling(
        Scenario::new().permanent(P0, whacker.clone()),
        8,
        &[3, 4],
        roll(8),
    );
    assert_eq!(cast_roller(&s).player(P0).life, 29);
    let s = game_rolling(Scenario::new().permanent(P1, whacker), 6, &[3, 4], roll(6));
    assert_eq!(cast_roller(&s).player(P0).life, 29);
}

/// Rules 706.8a-b: results stored on a permanent, more of them by a second
/// roll, any number of them rerolled, each die replaced by its new result.
#[test]
fn results_are_stored_and_rerolled() {
    let alike = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::MostStoredResultsAlike,
    };
    let centaur = CardDefinition::creature(
        OracleId::new("test-centaur"),
        "Test Centaur",
        "{0}",
        &[],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: alike(),
        toughness: alike(),
    }))
    .with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::roll_dice(Amount::Fixed(5), 6).storing_results(),
        )
        .with_text("store"),
    )
    .with_ability(
        Ability::activated(vec![], vec![], Effect::RerollStoredResults).with_text("reroll"),
    );
    let mut s = Scenario::new().permanent(P0, centaur).build();
    s.rng = Rng::new(seed_for(6, &[1, 1, 3, 3, 4]));
    let centaur = all_named(&s, "Test Centaur")[0];
    let use_it = |s: &GameState, text: &str| {
        let i = ability_index(s, centaur, text);
        resolve_top(&activate(s, P0, centaur, i, vec![], Payment::from_pool()).unwrap())
    };
    let nothing = use_it(&s, "reroll");
    assert_eq!(nothing.pending, None, "nothing stored, nothing to ask");
    assert_eq!(pt(&s, centaur), (3, 3));
    let mut s = use_it(&s, "store");
    assert_eq!(pt(&s, centaur), (5, 5), "1 1 3 3 4");
    s.rng = Rng::new(seed_for(6, &[3, 3]));
    let asked = use_it(&s, "reroll");
    let (_, results, options) = dice_options(&asked);
    assert_eq!(results, vec![1, 1, 3, 3, 4]);
    assert_eq!(options.len(), 4, "stop, a 1, a 3, a 4");
    let one = |o: &dice::RollOption| matches!(o, dice::RollOption::Reroll { result } if result.value == 1);
    let stop = |o: &dice::RollOption| *o == dice::RollOption::Keep;
    let kept = dice_answer(&asked, stop);
    assert_eq!(pt(&kept, centaur), (5, 5));
    assert_eq!(rolls(&kept).len(), 5, "nothing rolled");
    let after = dice_answer(&dice_answer(&dice_answer(&asked, one), one), stop);
    assert_eq!(rolls(&after).len(), 7);
    assert_eq!(pt(&after, centaur), (7, 7), "3 3 4 3 3");
    // Stored results are the permanent's: they add up.
    assert_eq!(after.object(centaur).unwrap().stored_results.len(), 5);
    let more = use_it(&after, "store");
    assert_eq!(more.object(centaur).unwrap().stored_results.len(), 10);
}
