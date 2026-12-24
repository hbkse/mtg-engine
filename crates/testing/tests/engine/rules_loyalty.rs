//! Loyalty abilities once each turn, or more (rule 606.3). Loyalty costs (rule 606.5): Carth the Lion's additional [+1] combines
//! with a loyalty ability's own cost into one. "[−X]" (107.7): the X chosen
//! as it's activated. Compleated (702.150a): fewer loyalty counters for
//! each Phyrexian symbol paid with life.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A "[−X]" loyalty ability whose target names X: "target creature card
/// with mana value X from your graveyard".
fn minus_x_reanimator() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-minus-x"),
        "Test Walker",
        "{3}",
        "Liliana",
        5,
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::X),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("−X: Return target creature card with mana value X."),
    )
}

/// "{0}: For each planeswalker you control, you may activate one of its
/// loyalty abilities once this turn as though none of its loyalty abilities
/// have been activated this turn."
fn loyalty_refresher() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-refresher"), "Test Refresher", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::rule_about(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .you_control(),
                ),
                |it| StaticAbility::AdditionalLoyaltyActivation { filter: it },
            ),
        )
        .with_text("{0}: For each planeswalker you control, you may activate one more."),
    )
}

#[test]
fn an_effect_allows_one_more_loyalty_activation_each_time() {
    // Rule 606.3: once each turn, unless an effect allows another; each
    // such effect allows one more.
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS])
        .permanent(P0, loyalty_refresher())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let refresher = s.find_on_battlefield_named(P0, "Test Refresher").unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let plus_one = |s: &GameState| {
        activate(
            s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let refresh = |s: &GameState| {
        resolve_top(&activate(s, P0, refresher, 0, vec![], Payment::default()).unwrap())
    };
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(matches!(
        plus_one(&s),
        Err(InvalidAction::LoyaltyAlreadyActivated { .. })
    ));
    // Two effects: two more.
    let s = refresh(&refresh(&s));
    let s = resolve_top(&plus_one(&s).unwrap());
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err());
    assert_eq!(s.object(vess).unwrap().counter(&CounterKind::Loyalty), 8);
    // It lasts this turn only.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err());
}

/// "{0}: You may activate loyalty abilities of each planeswalker you
/// control twice this turn rather than only once."
fn loyalty_twice() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-twice"), "Test Twice", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::rule_about(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .you_control(),
                ),
                |it| StaticAbility::LoyaltyActivationsEachTurn {
                    filter: it,
                    times: 2,
                },
            ),
        )
        .with_text("{0}: Twice rather than only once."),
    )
}

#[test]
fn twice_rather_than_once_does_not_add_up() {
    // Rule 606.3: "twice this turn rather than only once" sets the limit to
    // two however many such effects there are; "as though none had been
    // activated" still adds one more on top.
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS])
        .permanent(P0, loyalty_twice())
        .permanent(P0, loyalty_refresher())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let twice = s.find_on_battlefield_named(P0, "Test Twice").unwrap();
    let refresher = s.find_on_battlefield_named(P0, "Test Refresher").unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let plus_one = |s: &GameState| {
        activate(
            s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let use_it = |s: &GameState, id: ObjectId| {
        resolve_top(&activate(s, P0, id, 0, vec![], Payment::default()).unwrap())
    };
    let s = use_it(&use_it(&s, twice), twice);
    let s = resolve_top(&plus_one(&s).unwrap());
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(
        matches!(
            plus_one(&s),
            Err(InvalidAction::LoyaltyAlreadyActivated { .. })
        ),
        "two effects still mean twice"
    );
    let s = use_it(&s, refresher);
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err());
}

/// "{0}: You may activate the loyalty abilities of planeswalkers you
/// control twice this turn rather than only once" (a rule-changing effect,
/// 611.2c: a player ability until end of turn).
fn loyalty_twice_for_you() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-twice-you"), "Test Twice You", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(
                StaticAbility::LoyaltyActivationsEachTurn {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .you_control(),
                    times: 2,
                },
            )]),
        )
        .with_text("{0}: Twice this turn rather than only once."),
    )
}

/// Rules 606.3 / 611.2c: "you may activate the loyalty abilities of
/// planeswalkers you control twice this turn rather than only once"
/// changes the rules, so it covers a planeswalker that comes under your
/// control after it resolves too; it lasts the turn.
#[test]
fn twice_this_turn_covers_planeswalkers_you_control_later() {
    let s = Scenario::new()
        .permanent(P0, loyalty_twice_for_you())
        .card_in_hand(P0, crate::cards::card(&LILIANA_VESS).unwrap())
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let twice = s.find_on_battlefield_named(P0, "Test Twice You").unwrap();
    let s = resolve_top(&activate(&s, P0, twice, 0, vec![], Payment::default()).unwrap());
    let s = resolve_top(&cast(&s, P0, &LILIANA_VESS, vec![], Payment::from_pool()));
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let plus_one = |s: &GameState| {
        activate(
            s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let s = resolve_top(&plus_one(&s).unwrap());
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(matches!(
        plus_one(&s),
        Err(InvalidAction::LoyaltyAlreadyActivated { .. })
    ));
    // The next turn, once again.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err());
}

/// "{0}: For each planeswalker you control, you may activate one of its
/// loyalty abilities once this turn as though none of its loyalty
/// abilities have been activated this turn" (The Chain Veil's shape: a
/// player ability until end of turn, rule 611.2c).
fn one_more_for_you() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-one-more-you"), "Test One More", "{0}")
        .with_ability(
            Ability::activated(
                vec![],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::AdditionalLoyaltyActivation {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .you_control(),
                    },
                )]),
            )
            .with_text("{0}: For each planeswalker you control, one more."),
        )
}

/// Rules 606.3 / 611.2c: "for each planeswalker you control, you may
/// activate one of its loyalty abilities once this turn as though none ...
/// had been activated" is one more activation each time it resolves (The
/// Chain Veil's rulings: twice, two more), for a planeswalker that comes
/// under your control after it resolved too, on top of "twice rather than
/// only once"; it lasts the turn.
#[test]
fn one_more_loyalty_activation_for_you_adds_up_and_covers_later_planeswalkers() {
    let s = Scenario::new()
        .permanent(P0, one_more_for_you())
        .permanent(P0, loyalty_twice_for_you())
        .card_in_hand(P0, crate::cards::card(&LILIANA_VESS).unwrap())
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let more = s.find_on_battlefield_named(P0, "Test One More").unwrap();
    let use_it =
        |s: &GameState| resolve_top(&activate(s, P0, more, 0, vec![], Payment::default()).unwrap());
    let s = use_it(&use_it(&s));
    let s = resolve_top(&cast(&s, P0, &LILIANA_VESS, vec![], Payment::from_pool()));
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let plus_one = |s: &GameState| {
        activate(
            s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let mut s = s;
    for _ in 0..3 {
        s = resolve_top(&plus_one(&s).unwrap());
    }
    assert!(matches!(
        plus_one(&s),
        Err(InvalidAction::LoyaltyAlreadyActivated { .. })
    ));
    // With "twice rather than only once" too: two plus two.
    let twice = s.find_on_battlefield_named(P0, "Test Twice You").unwrap();
    let s = resolve_top(&activate(&s, P0, twice, 0, vec![], Payment::default()).unwrap());
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err());
    // The next turn, once again.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err());
}

#[test]
fn minus_x_loyalty_target_restriction_reads_the_chosen_x() {
    // Rules 107.3a / 602.2b / 107.7: X is chosen as the ability is
    // activated, before its targets (601.2b-c), and keeps that value until
    // it resolves (608.2b rechecks the target with it).
    let s = Scenario::new()
        .permanent(P0, minus_x_reanimator())
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let walker = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    // A 2-mana card isn't a legal target for X = 4.
    assert!(
        activate_x(
            &s,
            P0,
            walker,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
            4
        )
        .is_err()
    );
    let s = activate_x(
        &s,
        P0,
        walker,
        0,
        vec![Target::Object(giant)],
        Payment::default(),
        4,
    )
    .unwrap();
    assert_eq!(s.object(walker).unwrap().counter(&CounterKind::Loyalty), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Rule 606.5: "loyalty abilities cost an additional [+1]" combines with
/// the ability's own loyalty cost into a single cost: −3 and +1 remove two
/// counters, +1 and +1 add two.
#[test]
fn carth_makes_loyalty_abilities_cost_an_additional_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CARTH_THE_LION, AJANI_CALLER_OF_THE_PRIDE, BEAR_CUB])
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let loyalty = |s: &GameState| s.object(ajani).unwrap().counter(&CounterKind::Loyalty);
    // −3 and +1 make a single −2.
    let minus = activate(
        &s,
        P0,
        ajani,
        1,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(loyalty(&minus), 2);
    // +1 and +1 make +2.
    let plus = activate(
        &s,
        P0,
        ajani,
        0,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(loyalty(&plus), 6);
}

#[test]
fn carth_looks_for_a_planeswalker_when_one_dies() {
    let s = Scenario::new()
        .mana(P1, ManaType::Red, 2)
        .battlefield(P0, &[CARTH_THE_LION, AJANI_CALLER_OF_THE_PRIDE])
        .library(P0, &[FOREST, AJANI_CALLER_OF_THE_PRIDE, FOREST])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let bolt = |s: &GameState| {
        resolve_top(&cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(ajani)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&bolt(&s));
    assert_eq!(s.stack.len(), 1, "a planeswalker you control died");
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &AJANI_CALLER_OF_THE_PRIDE).is_some());
}

// ----- Compleated (702.150a) -------------------------------------------------

/// A compleated planeswalker with this cost and loyalty.
fn compleated_walker(cost: &str, loyalty: u32) -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-compleated"),
        "Test Compleated",
        cost,
        "Jace",
        loyalty,
    )
    .with_ability(Ability::compleated())
}

/// Casts the walker from P0's hand with `mana` floating, paying `life`
/// Phyrexian symbols with life, and resolves it.
fn cast_compleated(cost: &str, loyalty: u32, mana: &[(ManaType, u32)], life: u32) -> GameState {
    let mut scenario = Scenario::new().card_in_hand(P0, compleated_walker(cost, loyalty));
    for (kind, n) in mana {
        scenario = scenario.mana(P0, *kind, *n);
    }
    let s = scenario.build();
    let paid = Payment {
        phyrexian_life: life,
        ..Payment::from_pool()
    };
    let s = try_cast(&s, P0, &OracleId::new("test-compleated"), vec![], paid).unwrap();
    resolve_top(&s)
}

fn walker_loyalty(s: &GameState) -> Option<u32> {
    s.find_on_battlefield(P0, &OracleId::new("test-compleated"))
        .map(|id| s.object(id).unwrap().counter(&CounterKind::Loyalty))
}

#[test]
fn compleated_enters_with_two_fewer_loyalty_for_a_symbol_paid_with_life() {
    let blue = [(ManaType::Blue, 4)];
    let paid_mana = cast_compleated("{2}{U}{U/P}", 5, &blue, 0);
    assert_eq!(walker_loyalty(&paid_mana), Some(5), "no life paid");
    let paid_life = cast_compleated("{2}{U}{U/P}", 5, &blue, 1);
    assert_eq!(paid_life.player(P0).life, 18);
    assert_eq!(walker_loyalty(&paid_life), Some(3), "rule 702.150a: 5 - 2");
}

/// Rules 702.150a / 107.4f: a {B} paid with life ("for each {B} in a cost,
/// you may pay 2 life rather than pay that mana") isn't a Phyrexian symbol:
/// only the {B/P} paid with life takes loyalty, whichever way it's paid so.
#[test]
fn compleated_counts_only_phyrexian_symbols() {
    let blood = CardDefinition::enchantment(OracleId::new("test-blood"), "Test Blood", "{0}")
        .with_ability(Ability::Static(StaticAbility::PayLifeForMana(Color::Black)));
    let s = Scenario::new()
        .permanent(P0, blood)
        .card_in_hand(P0, compleated_walker("{B}{B/P}", 5))
        .mana(P0, ManaType::Black, 1)
        .build();
    let cast = |life_for: &str| {
        let life_for = ManaCost::parse(life_for).unwrap().symbols;
        let paid = Payment {
            phyrexian_life: 1,
            life_for,
            ..Payment::from_pool()
        };
        let walker = OracleId::new("test-compleated");
        resolve_top(&try_cast(&s, P0, &walker, vec![], paid).unwrap())
    };
    assert_eq!(walker_loyalty(&cast("")), Some(5));
    assert_eq!(walker_loyalty(&cast("{B}")), Some(5));
    assert_eq!(walker_loyalty(&cast("{B/P}")), Some(3));
}

/// Rules 702.150 / 702.150a: two fewer for each symbol paid with life (Nissa's two
/// {G/P}), hybrid Phyrexian symbols included (107.4f).
#[test]
fn compleated_counts_each_phyrexian_symbol_paid_with_life() {
    let green = [(ManaType::Green, 7)];
    let one = cast_compleated("{3}{G}{G}{G/P}{G/P}", 7, &green, 1);
    assert_eq!(walker_loyalty(&one), Some(5));
    let both = cast_compleated("{3}{G}{G}{G/P}{G/P}", 7, &green, 2);
    assert_eq!(both.player(P0).life, 16);
    assert_eq!(walker_loyalty(&both), Some(3), "7 - 4");
    let hybrid = cast_compleated(
        "{2}{R}{R/G/P}{G}",
        5,
        &[(ManaType::Red, 3), (ManaType::Green, 1)],
        1,
    );
    assert_eq!(walker_loyalty(&hybrid), Some(3));
}

/// Rules 616.1e / 616.2: compleated and "twice that many counters" both
/// modify the loyalty counters it enters with, in an order its controller
/// chooses: by default the older effect (the doubler) first, 5 × 2 − 2;
/// the choice is listed.
#[test]
fn compleated_and_a_counter_doubler_apply_in_a_chosen_order() {
    let doubler = CardDefinition::enchantment(OracleId::new("test-doubler"), "Doubler", "{G}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::CountersPut {
                on: ObjectFilter::permanent().you_control(),
                counter: None,
                by: Who::You,
                on_players: None,
            },
            instead: Instead::Double,
        }));
    let s = Scenario::new()
        .permanent(P0, doubler)
        .card_in_hand(P0, compleated_walker("{2}{U}{U/P}", 5))
        .mana(P0, ManaType::Blue, 3)
        .build();
    let paid = Payment {
        phyrexian_life: 1,
        ..Payment::from_pool()
    };
    let s = try_cast(&s, P0, &OracleId::new("test-compleated"), vec![], paid).unwrap();
    let s = resolve_top(&s);
    assert_eq!(walker_loyalty(&s), Some(8));
    assert_eq!(s.replacement_choices.len(), 1);
}

/// Rules 702.150a / 704.5i: a planeswalker left with no loyalty counters
/// goes to its owner's graveyard.
#[test]
fn compleated_with_no_loyalty_left_dies() {
    let s = cast_compleated("{U/P}", 2, &[], 1);
    assert_eq!(walker_loyalty(&s), None);
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Test Compleated")
    );
}

/// "You may activate the loyalty abilities of planeswalkers you control
/// twice each turn rather than only once."
fn twice_each_turn() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-twice-each-turn"), "Test Oath", "{3}")
        .with_ability(Ability::Static(StaticAbility::LoyaltyActivationsEachTurn {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .you_control(),
            times: 2,
        }))
}

#[test]
fn a_static_ability_allows_loyalty_abilities_twice_each_turn() {
    // Rule 606.3: the static ability sets the limit to two, every turn,
    // and only while it's on the battlefield.
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS])
        .permanent(P0, twice_each_turn())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let plus_one = |s: &GameState| {
        activate(
            s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let s = resolve_top(&plus_one(&s).unwrap());
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(matches!(
        plus_one(&s),
        Err(InvalidAction::LoyaltyAlreadyActivated { .. })
    ));
    // Next turn, twice again.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_ok());
}

#[test]
fn a_static_twice_each_turn_applies_only_to_what_it_names() {
    // Rule 606.3: an opponent's planeswalker isn't "a planeswalker you
    // control" for the static ability's controller.
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS])
        .permanent(P1, twice_each_turn())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        activate(
            &s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
}

/// Rules 606.4 / 122.1: a negative loyalty cost removes loyalty counters:
/// "whenever one or more loyalty counters are removed" triggers for it,
/// "that much" being the counters removed.
#[test]
fn a_loyalty_cost_removes_loyalty_counters() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-removed-walker"),
        "Test Walker",
        "{3}",
        "Chandra",
        5,
    )
    .with_ability(Ability::triggered(
        Trigger::On(
            EventFilter::new(EventKind::CountersRemoved)
                .object(ObjectFilter::attached_self())
                .with(EventPredicate::Counter(CounterKind::Loyalty)),
        ),
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::EventAmount,
        },
    ))
    .with_ability(Ability::loyalty(-2, vec![], Effect::draw(0)))
    .with_ability(Ability::loyalty(1, vec![], Effect::draw(0)));
    let s = Scenario::new().permanent(P0, walker).build();
    let id = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
    let life = s.player(P0).life;
    let s = activate(&s, P0, id, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::Loyalty), 3);
    assert_eq!(s.stack.len(), 2, "the ability and the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 2);
}

/// Rules 120.3c / 306.8: damage dealt to a planeswalker removes that many
/// loyalty counters, so "whenever one or more loyalty counters are removed
/// from [this]" triggers (Chandra, Fire Artisan), "that much" being the
/// counters actually removed: all of them when the damage is lethal, and
/// it still triggers as the planeswalker dies.
#[test]
fn damage_to_a_planeswalker_removes_loyalty_counters() {
    let walker = |loyalty| {
        CardDefinition::planeswalker(
            OracleId::new("test-damaged-walker"),
            "Test Walker",
            "{3}",
            "Chandra",
            loyalty,
        )
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CountersRemoved)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::Counter(CounterKind::Loyalty)),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ))
    };
    for (loyalty, gained) in [(5, 3), (2, 2)] {
        let s = Scenario::new()
            .permanent(P0, walker(loyalty))
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .active_player(P1)
            .build();
        let id = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
        let s = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        assert_eq!(s.stack.len(), 1, "the trigger ({loyalty} loyalty)");
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, 20 + gained);
    }
}

/// Rules 306.5b / 107.3m: printed loyalty X: cast with X = 3, it enters
/// with three loyalty counters; put onto the battlefield without being
/// cast, X is 0 and it dies to 704.5i.
#[test]
fn rule_306_5b_printed_loyalty_x_is_the_spells_x() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-x-walker"),
        "X Walker",
        "{X}{G}",
        "Nissa",
        0,
    )
    .with_loyalty_x();
    assert_eq!(walker.loyalty, None);
    let s = Scenario::new()
        .card_in_hand(P0, walker.clone())
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand_named(P0, "X Walker").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment::from_pool())
            .build(),
    ));
    let id = s.find_on_battlefield_named(P0, "X Walker").unwrap();
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::Loyalty), 3);

    let reanimate = CardDefinition::sorcery(OracleId::new("test-put"), "Put", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard().you_own(),
        )),
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, walker)
        .card_in_hand(P0, reanimate)
        .build();
    let put = s.find_in_hand_named(P0, "Put").unwrap();
    let s = resolve_top(&cast_from(&s, P0, put, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "X Walker").is_none());
    assert!(s.find_in_graveyard_named(P0, "X Walker").is_some());
}
