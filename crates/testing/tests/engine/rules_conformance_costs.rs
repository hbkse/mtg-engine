//! Rules-conformance suite for casting and cost determination, written from
//! the Comprehensive Rules text: the steps of casting a spell (601.2a-i)
//! and activating an ability (602.2), the total cost (601.2f: the mana
//! cost or an alternative cost, plus additional costs and increases, minus
//! reductions, never below {0}), paying it (118.3, 601.2g-h, mana
//! abilities 605.3), X (107.3), mana restrictions (106.6) and priority
//! around casting (117). Behaviour already tested elsewhere (`rules_costs`,
//! `rules_casting`, `rules_alternative_costs`, `rules_mana`,
//! `rules_activating`, `casting`) isn't repeated here.

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mana::ManaRestriction;
use mtg_engine::stack::StackSource;
use mtg_engine::*;

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-{name}"))
}

/// An instant costing `cost` that makes its controller gain 1 life.
fn instant(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::instant(id(name), name, cost).spell(vec![], Effect::gain_life(1))
}

/// An instant costing `cost`: "You gain X life."
fn x_instant(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::instant(id(name), name, cost).spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::X,
        },
    )
}

/// An artifact with one static ability.
fn with_static(name: &str, ability: StaticAbility) -> CardDefinition {
    CardDefinition::artifact(id(name), name, "{3}").with_ability(Ability::Static(ability))
}

/// "Spells cost {n} less to cast" (only its controller's, 118.7a).
fn reducer(name: &str, n: u32) -> CardDefinition {
    with_static(
        name,
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell(),
            amount: n,
            per: None,
        },
    )
}

/// "Spells cost {n} more to cast" (anyone's).
fn taxer(name: &str, n: u32) -> CardDefinition {
    with_static(
        name,
        StaticAbility::CostIncrease {
            spells: ObjectFilter::spell(),
            amount: n,
        },
    )
}

/// "Whenever you cast a spell with mana value `mv`, you gain 1 life."
fn mv_watcher(mv: u32) -> CardDefinition {
    CardDefinition::artifact(id(&format!("watcher-{mv}")), "Watcher", "{3}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().mana_value(mv)),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever you cast a spell, you gain 1 life."),
    )
}

/// The pool total of `player`.
fn pool(s: &GameState, player: PlayerId) -> u32 {
    s.player(player).mana_pool.total()
}

fn cast_named(s: &GameState, name: &str, payment: Payment) -> Result<GameState, InvalidAction> {
    let card = s
        .find_in_hand_named(P0, name)
        .unwrap_or_else(|| panic!("{name} not in hand"));
    cast_from(s, P0, card, vec![], payment)
}

fn cast_named_x(
    s: &GameState,
    name: &str,
    x: u32,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand_named(P0, name).unwrap();
    apply(
        s,
        GameAction::cast(P0, card).x(x).payment(payment).build(),
        &ApplyFlags::NONE,
    )
}

/// Asserts `apply` refuses `action` and leaves the state it was given as
/// it was (rules 601.2e / 602.2 / 734: the game returns to the moment
/// before the illegal action).
fn refused(s: &GameState, action: GameAction) -> InvalidAction {
    let before = s.clone();
    let err = apply(s, action, &ApplyFlags::NONE).expect_err("the action should be refused");
    assert_eq!(*s, before, "a refused action changed its input");
    err
}

// ----- 601.2: proposing and casting ------------------------------------------

/// Rules 601.2 / 601.2c / 601.2e: a spell proposed with no legal target
/// for its required target is illegal; the game returns to the moment
/// before it was proposed (the card stays in hand, mana sources named in
/// the payment untapped).
#[test]
fn an_illegal_proposal_returns_to_before_the_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    // "Any target" but naming a land: not a legal target.
    refused(
        &s,
        GameAction::cast(P0, shock)
            .targets(vec![Target::Object(mountain)])
            .payment(Payment::tap(&[mountain]))
            .build(),
    );
}

/// Rules 601.2h / 118.3: partial payments aren't allowed: with mana for
/// only part of the total cost the cast is refused, nothing spent.
#[test]
fn a_partial_payment_is_refused() {
    let s = Scenario::new()
        .card_in_hand(P0, instant("Pricey", "{2}{R}"))
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Pricey").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
}

/// Rules 601.2a / 601.2i / 117.3c / 117.7: a spell cast while another is
/// on the stack becomes the topmost object, its caster controls it, and
/// the caster (who had priority) gets priority again.
#[test]
fn a_cast_spell_is_on_top_and_its_caster_keeps_priority() {
    let s = Scenario::new()
        .card_in_hand(P0, instant("First", "{R}"))
        .card_in_hand(P0, instant("Second", "{R}"))
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_named(&s, "First", Payment::from_pool()).unwrap();
    let s = cast_named(&s, "Second", Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let top = s.stack.last().unwrap();
    assert_eq!(top.controller, P0);
    let StackSource::Spell(top_id) = top.source else {
        panic!("a spell on top")
    };
    assert_eq!(s.object(top_id).unwrap().card.name, "Second");
    assert_eq!(s.priority, Some(P0));
    // Rule 405.5 / 608.1: last in, first out.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.stack.len(), 1);
}

/// Rule 601.2i: abilities that trigger on casting trigger once the spell
/// becomes cast and go on the stack above it, before its caster gets
/// priority.
#[test]
fn cast_triggers_go_above_the_spell() {
    let s = Scenario::new()
        .permanent(P0, mv_watcher(1))
        .card_in_hand(P0, instant("Spell", "{R}"))
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_named(&s, "Spell", Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert!(matches!(s.stack[0].source, StackSource::Spell(_)));
    assert!(!matches!(s.stack[1].source, StackSource::Spell(_)));
    assert_eq!(s.priority, Some(P0));
}

/// Rules 118.8d / 601.2b / 702.33a: an additional cost (kicker) doesn't
/// change the spell's mana cost: a cast trigger for mana value 1 sees the
/// kicked {R} spell as mana value 1.
#[test]
fn an_additional_cost_doesnt_change_the_mana_value() {
    let kicked_spell = instant("Kickable", "{R}").with_ability(Ability::kicker("{2}"));
    let s = Scenario::new()
        .permanent(P0, mv_watcher(1))
        .card_in_hand(P0, kicked_spell)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_named(
        &s,
        "Kickable",
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(pool(&s, P0), 0, "the kicker was paid");
    assert_eq!(s.stack.len(), 2, "the mana value 1 trigger");
}

/// Rule 118.9c: an alternative cost doesn't change the spell's mana cost:
/// a {4}{R} spell cast for its {R} alternative cost is mana value 5.
#[test]
fn an_alternative_cost_doesnt_change_the_mana_value() {
    let spell = instant("Alt", "{4}{R}")
        .with_ability(Ability::alternative_cost(ManaCost::parse("{R}").unwrap()));
    let s = Scenario::new()
        .permanent(P0, mv_watcher(5))
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_named(
        &s,
        "Alt",
        Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the mana value 5 trigger");
}

// ----- 601.2f: the total cost -------------------------------------------------

/// Rules 601.2f / 118.9d / 118.8a: the total cost is the alternative cost
/// plus additional costs and increases, minus reductions: {1}{R}
/// (alternative to {5}{R}) + {1} kicker + {1} tax − {2} = {1}{R}.
#[test]
fn the_total_cost_starts_from_the_alternative_cost() {
    let spell = instant("Alt Kick", "{5}{R}")
        .with_ability(Ability::alternative_cost(
            ManaCost::parse("{1}{R}").unwrap(),
        ))
        .with_ability(Ability::kicker("{1}"));
    let base = Scenario::new()
        .permanent(P0, reducer("Reducer", 2))
        .permanent(P1, taxer("Taxer", 1))
        .card_in_hand(P0, spell);
    let payment = || Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let short = base.clone().mana(P0, ManaType::Red, 1).build();
    assert!(cast_named(&short, "Alt Kick", payment()).is_err());
    let s = base.mana(P0, ManaType::Red, 2).build();
    let s = cast_named(&s, "Alt Kick", payment()).unwrap();
    assert_eq!(pool(&s, P0), 0);
    assert_eq!(s.stack[0].kicked, 1);
}

/// Rules 601.2f / 118.7a: a generic reduction never reduces colored mana,
/// and the mana component can't be reduced below {0}: with {3} less, {R}{R}
/// still costs {R}{R} and {1} costs nothing.
#[test]
fn a_generic_reduction_stops_at_the_colored_mana_and_at_zero() {
    let s = Scenario::new()
        .permanent(P0, reducer("Reducer", 3))
        .card_in_hand(P0, instant("Double Red", "{R}{R}"))
        .card_in_hand(P0, instant("One", "{1}"))
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(cast_named(&s, "Double Red", Payment::from_pool()).is_err());
    let s = cast_named(&s, "One", Payment::from_pool()).unwrap();
    assert_eq!(pool(&s, P0), 1, "{{1}} reduced to {{0}}");
}

/// Rules 601.2f / 118.7a: reductions apply to the whole total cost, the
/// additional costs included: {1} with a {2} kicker and {3} less is {0}.
#[test]
fn a_reduction_applies_to_additional_costs_too() {
    let spell = instant("Kicked One", "{1}").with_ability(Ability::kicker("{2}"));
    let s = Scenario::new()
        .permanent(P0, reducer("Reducer", 3))
        .card_in_hand(P0, spell)
        .build();
    let s = cast_named(
        &s,
        "Kicked One",
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.stack[0].kicked, 1);
}

/// Rule 601.2f: "if multiple cost reductions apply, the player may apply
/// them in any order": with a {2} reduction that "can't reduce the mana in
/// that cost to less than one mana" and an unconditional {2} one, a {3}
/// activation cost costs {0} (the limited one first).
#[test]
fn several_reductions_apply_in_the_best_order() {
    let tool = CardDefinition::artifact(id("tool"), "Tool", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{3}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{3}: You gain 1 life."),
    );
    let tools = ObjectFilter::permanent().named("Tool");
    let s = Scenario::new()
        .permanent(P0, tool)
        .permanent(
            P0,
            with_static(
                "Limited",
                StaticAbility::activation_cost_reduction(tools.clone(), Amount::Fixed(2))
                    .leaving_at_least(1),
            ),
        )
        .permanent(
            P0,
            with_static(
                "Plain",
                StaticAbility::activation_cost_reduction(tools, Amount::Fixed(2)),
            ),
        )
        .build();
    let tool = s.find_on_battlefield_named(P0, "Tool").unwrap();
    let s = resolve_top(&activate(&s, P0, tool, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 118.5 / 118.5a / 118.3a: a {0} spell must still be cast (paying
/// {0} is acknowledging it), and casting it needs no mana.
#[test]
fn a_zero_cost_spell_is_cast_like_any_other() {
    let s = Scenario::new()
        .card_in_hand(P0, instant("Free Spell", "{0}"))
        .build();
    assert!(
        s.find_in_hand_named(P0, "Free Spell").is_some(),
        "it doesn't cast itself"
    );
    let s = cast_named(&s, "Free Spell", Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 118.6 / 118.6a: an unpayable cost stays unpayable when increased;
/// an alternative cost ("without paying its mana cost") may still be paid.
#[test]
fn an_unpayable_cost_can_be_replaced_by_an_alternative_cost() {
    let mut card = instant("No Cost", "{0}");
    card.mana_cost = None;
    let s = Scenario::new()
        .permanent(P1, taxer("Taxer", 1))
        .card_in_hand(P0, card)
        .mana(P0, ManaType::Red, 5)
        .build();
    assert!(cast_named(&s, "No Cost", Payment::from_pool()).is_err());
    let s = Scenario::new()
        .permanent(
            P0,
            with_static(
                "Free Instants",
                StaticAbility::cast_without_paying_mana_cost(ObjectFilter::spell(), Who::You),
            ),
        )
        .permanent(P1, taxer("Taxer", 1))
        .card_in_hand(P0, {
            let mut card = instant("No Cost", "{0}");
            card.mana_cost = None;
            card
        })
        .mana(P0, ManaType::Red, 1)
        .build();
    // 118.9d: the increase applies to the alternative cost ({0} + {1}).
    let s = cast_named(&s, "No Cost", free()).unwrap();
    assert_eq!(pool(&s, P0), 0);
}

/// Rule 118.7f: a reduction by a Phyrexian symbol reduces one mana of its
/// color: {G/P} less makes {1}{G}{G} cost {1}{G}.
#[test]
fn a_phyrexian_reduction_reduces_its_color() {
    let s = Scenario::new()
        .permanent(
            P0,
            with_static(
                "Phyrexian Reducer",
                StaticAbility::cost_reduction_mana(ObjectFilter::spell(), "{G/P}"),
            ),
        )
        .card_in_hand(P0, instant("Green", "{1}{G}{G}"))
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_named(&s, "Green", Payment::from_pool()).unwrap();
    assert_eq!(pool(&s, P0), 0);
}

/// Rules 118.13 / 118.13a: a hybrid symbol is paid either way, chosen as
/// the spell is proposed: {R/G} with red or with green, not blue.
#[test]
fn a_hybrid_symbol_is_paid_with_either_color() {
    for (mana, ok) in [
        (ManaType::Red, true),
        (ManaType::Green, true),
        (ManaType::Blue, false),
    ] {
        let s = Scenario::new()
            .card_in_hand(P0, instant("Hybrid", "{R/G}"))
            .mana(P0, mana, 1)
            .build();
        assert_eq!(
            cast_named(&s, "Hybrid", Payment::from_pool()).is_ok(),
            ok,
            "{mana:?}"
        );
    }
}

// ----- 601.2g-h, 605: mana abilities and paying -------------------------------

/// Rules 601.2g / 601.2h: mana abilities are activated before costs are
/// paid, so a creature tapped for mana can then be sacrificed for the
/// spell's additional cost.
#[test]
fn a_creature_tapped_for_mana_can_be_sacrificed_for_the_same_spell() {
    let spell = CardDefinition::instant(id("offering"), "Offering", "{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature().you_control(),
        )))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .card_in_hand(P0, spell)
        .build();
    let elf = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = cast_named(
        &s,
        "Offering",
        Payment {
            additional: vec![AdditionalCost::Sacrifice(elf)],
            ..Payment::tap(&[elf])
        },
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert_eq!(pool(&s, P0), 0);
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 118.3c / 118.2: activating mana abilities isn't mandatory: a cost
/// paid from mana already in the pool leaves the lands untapped.
#[test]
fn mana_abilities_arent_mandatory() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .card_in_hand(P0, instant("Spell", "{R}"))
        .mana(P0, ManaType::Red, 1)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast_named(&s, "Spell", Payment::from_pool()).unwrap();
    assert!(!s.object(mountain).unwrap().tapped);
}

/// Rules 605.3a / 605.3b / 117.1d: a mana ability may be activated while a
/// spell is on the stack; it doesn't use the stack and resolves at once,
/// and its controller keeps priority.
#[test]
fn a_mana_ability_doesnt_use_the_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .card_in_hand(P0, instant("Spell", "{0}"))
        .build();
    let s = cast_named(&s, "Spell", Payment::from_pool()).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, mountain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "only the spell");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.priority, Some(P0));
}

/// Rules 605.2 / 605.1a: a mana ability remains one even when it adds no
/// mana ("add {G} for each Elf you control" with no Elf): it still doesn't
/// use the stack.
#[test]
fn a_mana_ability_that_adds_nothing_is_still_a_mana_ability() {
    let land =
        CardDefinition::land(id("elf-land"), "Elf Land").with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Green],
                count: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().you_control().subtype("Elf")),
                    what: Aggregate::Count,
                },
            }),
        ));
    let s = Scenario::new().permanent(P0, land).build();
    let land = s.find_on_battlefield_named(P0, "Elf Land").unwrap();
    let s = activate(&s, P0, land, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.stack.is_empty());
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(pool(&s, P0), 0);
}

/// Rules 117.1d / 605.3a / 118.12: a mana ability may be activated when a
/// resolving spell asks for a payment ("counter target spell unless its
/// controller pays {1}"): the land is tapped as part of that payment.
#[test]
fn mana_abilities_pay_a_cost_asked_for_during_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .card_in_hand(P0, instant("Spell", "{0}"))
        .hand(P1, &[FORCE_SPIKE])
        .mana(P1, ManaType::Blue, 1)
        .build();
    let s = cast_named(&s, "Spell", Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &FORCE_SPIKE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = pay(&s, P0, Some(Payment::tap(&[mountain])));
    assert_eq!(s.stack.len(), 1, "the spell wasn't countered");
    assert!(s.object(mountain).unwrap().tapped);
}

// ----- 117: priority around casting -------------------------------------------

/// Rules 117.3b / 117.4: when all players pass in succession the top of the
/// stack resolves, and then the active player receives priority, even if
/// the other player cast it.
#[test]
fn after_a_resolution_the_active_player_gets_priority() {
    let s = Scenario::new()
        .card_in_hand(P0, instant("Mine", "{0}"))
        .card_in_hand(P1, instant("Theirs", "{0}"))
        .build();
    let s = cast_named(&s, "Mine", Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.priority, Some(P1));
    let theirs = s.find_in_hand_named(P1, "Theirs").unwrap();
    let s = cast_from(&s, P1, theirs, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.priority, Some(P1), "117.3c");
    let s = act(&s, GameAction::pass(P1));
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.player(P1).life, 21, "their spell resolved");
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.priority, Some(P0));
}

// ----- 107.3: X -----------------------------------------------------------------

/// Rules 107.3a / 118.9: an X in an alternative cost is announced with the
/// cast, and the spell's X is that value.
#[test]
fn x_in_an_alternative_cost_is_announced() {
    let spell = x_instant("Alt X", "{5}{G}").with_ability(Ability::alternative_cost(
        ManaCost::parse("{X}{G}").unwrap(),
    ));
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_named_x(
        &s,
        "Alt X",
        2,
        Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(pool(&s, P0), 0);
    assert_eq!(s.stack[0].x, 2);
    assert_eq!(resolve_top(&s).player(P0).life, 22);
}

/// Rule 107.3b: cast without paying its mana cost (nor an alternative cost
/// with X), the only legal choice for X is 0.
#[test]
fn x_is_zero_when_cast_without_paying_the_mana_cost() {
    let s = Scenario::new()
        .permanent(
            P0,
            with_static(
                "Free Instants",
                StaticAbility::cast_without_paying_mana_cost(ObjectFilter::spell(), Who::You),
            ),
        )
        .card_in_hand(P0, x_instant("X Spell", "{X}{G}"))
        .build();
    let card = s.find_in_hand_named(P0, "X Spell").unwrap();
    refused(&s, GameAction::cast(P0, card).x(3).payment(free()).build());
    let s = resolve_top(&cast_named_x(&s, "X Spell", 0, free()).unwrap());
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 107.3k / 107.3g: an activated ability's X is chosen for that
/// activation, independent of the X its permanent was cast with (which is 0
/// off the stack).
#[test]
fn an_abilitys_x_is_independent_of_its_objects_x() {
    let engine = CardDefinition::artifact(id("x-engine"), "X Engine", "{X}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        )
        .with_text("{X}: You gain X life."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, engine)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast_named_x(&s, "X Engine", 3, Payment::from_pool()).unwrap());
    let engine = s.find_on_battlefield_named(P0, "X Engine").unwrap();
    let s = resolve_top(&activate_x(&s, P0, engine, 0, vec![], Payment::from_pool(), 1).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(pool(&s, P0), 0);
}

// ----- 106.6: mana restrictions --------------------------------------------------

/// A land: "{T}: Add {R}. Spend this mana only to cast creature spells."
fn creature_mana_land() -> CardDefinition {
    CardDefinition::land(id("creature-land"), "Creature Land").with_ability(Ability::Activated(
        ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Red]),
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                        ..ManaRestriction::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        },
    ))
}

/// Rules 106.6 / 601.2f: mana spendable "only to cast creature spells" pays
/// any part of a creature spell's total cost, its kicker included.
#[test]
fn restricted_mana_pays_a_matching_spells_additional_cost() {
    let creature = CardDefinition::creature(id("kick-bear"), "Kick Bear", "{G}", &["Bear"], 2, 2)
        .with_ability(Ability::kicker("{1}"));
    let s = Scenario::new()
        .permanent(P0, creature_mana_land())
        .card_in_hand(P0, creature)
        .mana(P0, ManaType::Green, 1)
        .build();
    let land = s.find_on_battlefield_named(P0, "Creature Land").unwrap();
    let s = cast_named(
        &s,
        "Kick Bear",
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::tap(&[land])
        },
    )
    .unwrap();
    assert_eq!(s.stack[0].kicked, 1);
    assert_eq!(pool(&s, P0), 0);
}

/// Rule 106.6: mana spendable "only to cast creature spells" can't pay a
/// cost asked for while a spell resolves ("unless its controller pays
/// {1}"), even for a creature spell.
#[test]
fn restricted_mana_cant_pay_a_resolution_cost() {
    let creature = CardDefinition::creature(id("bear"), "Test Bear", "{0}", &["Bear"], 2, 2);
    let s = Scenario::new()
        .permanent(P0, creature_mana_land())
        .card_in_hand(P0, creature)
        .hand(P1, &[FORCE_SPIKE])
        .mana(P1, ManaType::Blue, 1)
        .build();
    let s = cast_named(&s, "Test Bear", Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &FORCE_SPIKE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let land = s.find_on_battlefield_named(P0, "Creature Land").unwrap();
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::tap(&[land])),
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the restricted mana can't pay it"
    );
}

/// Rule 106.6: mana spendable "only to cast creature spells" can't pay an
/// activated ability's cost.
#[test]
fn restricted_mana_cant_pay_an_activation_cost() {
    let tool = CardDefinition::artifact(id("tool"), "Tool", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{1}: You gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, creature_mana_land())
        .permanent(P0, tool)
        .build();
    let land = s.find_on_battlefield_named(P0, "Creature Land").unwrap();
    let tool = s.find_on_battlefield_named(P0, "Tool").unwrap();
    refused(
        &s,
        GameAction::activate(P0, tool, 0)
            .payment(Payment::tap(&[land]))
            .build(),
    );
}

// ----- 602: activated abilities ---------------------------------------------------

/// Rules 602.2 / 602.2b / 118.3: an activation whose cost can't be paid
/// fully is illegal and changes nothing; a {T} ability of a tapped
/// permanent can't be activated.
#[test]
fn an_unpayable_activation_changes_nothing() {
    let pinger = CardDefinition::artifact(id("pinger"), "Pinger", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::Mana(ManaCost::parse("{2}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{2}, {T}: You gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, pinger.clone())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id_ = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    refused(
        &s,
        GameAction::activate(P0, id_, 0)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = Scenario::new()
        .permanent_tapped(P0, pinger)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let id_ = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    refused(
        &s,
        GameAction::activate(P0, id_, 0)
            .payment(Payment::from_pool())
            .build(),
    );
}

/// Rules 602.2b / 601.2f / 118.7a: an activated ability's total cost is
/// determined like a spell's: a {2} reduction leaves a {1}{R} cost at {R}
/// (never reducing colored mana).
#[test]
fn an_activation_reduction_doesnt_reduce_colored_mana() {
    let tool = CardDefinition::artifact(id("red-tool"), "Red Tool", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}{R}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{1}{R}: You gain 1 life."),
    );
    let tools = ObjectFilter::permanent().named("Red Tool");
    let s = Scenario::new()
        .permanent(P0, tool)
        .permanent(
            P0,
            with_static(
                "Reducer",
                StaticAbility::activation_cost_reduction(tools, Amount::Fixed(2)),
            ),
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let tool = s.find_on_battlefield_named(P0, "Red Tool").unwrap();
    let s = activate(&s, P0, tool, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
}

/// Rules 602.5 / 602.5a / 302.6: a creature's {T} ability can't be
/// activated unless it's been under its controller's control since their
/// most recent turn began; haste ignores that.
#[test]
fn a_summoning_sick_creatures_tap_ability_cant_be_activated() {
    let tapper = |haste: bool| {
        let c = CardDefinition::creature(
            id(if haste { "hasty" } else { "slow" }),
            if haste { "Hasty" } else { "Slow" },
            "{0}",
            &["Elf"],
            1,
            1,
        )
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
                .with_text("{T}: You gain 1 life."),
        );
        if haste {
            c.with_keywords(&[Keyword::Haste])
        } else {
            c
        }
    };
    let s = Scenario::new()
        .card_in_hand(P0, tapper(false))
        .card_in_hand(P0, tapper(true))
        .build();
    let s = resolve_top(&cast_named(&s, "Slow", Payment::from_pool()).unwrap());
    let s = resolve_top(&cast_named(&s, "Hasty", Payment::from_pool()).unwrap());
    let slow = s.find_on_battlefield_named(P0, "Slow").unwrap();
    let hasty = s.find_on_battlefield_named(P0, "Hasty").unwrap();
    refused(
        &s,
        GameAction::activate(P0, slow, 0)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&activate(&s, P0, hasty, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

// ----- 601.2f: the total cost is locked in before it's paid -------------------

/// An artifact: "Spells you cast cost {1} less to cast. {T}, Sacrifice this
/// artifact: Add {R}."
/// Pays by activating `source`'s second ability (its mana ability after
/// its static one).
fn second_ability(source: ObjectId) -> Payment {
    Payment {
        mana_sources: vec![ManaSource::new(source, 1, None)],
        ..Payment::from_pool()
    }
}

fn sacrificial_reducer() -> CardDefinition {
    reducer("Sacrificial Reducer", 1).with_ability(Ability::mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        Effect::add_mana(ManaType::Red),
    ))
}

/// Rules 601.2f / 601.2g: the total cost is determined, and locked in,
/// before mana abilities are activated to pay it: sacrificing the reducer
/// for mana doesn't take its reduction back. {1}{R} less {1} is {R}, which
/// the reducer's own mana pays.
#[test]
fn a_reducer_sacrificed_for_mana_still_reduced_the_cost() {
    let s = Scenario::new()
        .permanent(P0, sacrificial_reducer())
        .card_in_hand(P0, instant("Spell", "{1}{R}"))
        .build();
    let reducer = s
        .find_on_battlefield_named(P0, "Sacrificial Reducer")
        .unwrap();
    let s = cast_named(&s, "Spell", second_ability(reducer)).unwrap();
    assert!(
        s.find_on_battlefield_named(P0, "Sacrificial Reducer")
            .is_none()
    );
    assert_eq!(pool(&s, P0), 0);
    assert_eq!(s.stack.len(), 1);
}

/// Rules 601.2f / 601.2h: the reducer sacrificed for the spell's own
/// additional cost reduced the total cost, determined before it's paid.
#[test]
fn a_reducer_sacrificed_for_the_additional_cost_still_reduced_it() {
    let spell = CardDefinition::instant(id("fling-art"), "Artifact Fling", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, reducer("Reducer", 1))
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Red, 1)
        .build();
    let reducer = s.find_on_battlefield_named(P0, "Reducer").unwrap();
    let s = cast_named(
        &s,
        "Artifact Fling",
        Payment {
            additional: vec![AdditionalCost::Sacrifice(reducer)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.find_on_battlefield_named(P0, "Reducer").is_none());
    assert_eq!(pool(&s, P0), 0);
}

/// An artifact: "Spells cost {1} more to cast. {T}, Sacrifice this
/// artifact: Add {R}."
fn taxer_def() -> CardDefinition {
    taxer("Sacrificial Taxer", 1).with_ability(Ability::mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        Effect::add_mana(ManaType::Red),
    ))
}

/// Rules 601.2f / 601.2g: a cost increase from a permanent sacrificed for
/// mana while paying still applies: the total cost was locked in first.
#[test]
fn a_taxer_sacrificed_for_mana_still_increased_the_cost() {
    let s = Scenario::new()
        .permanent(P0, taxer_def())
        .card_in_hand(P0, instant("Spell", "{R}"))
        .build();
    let taxer = s
        .find_on_battlefield_named(P0, "Sacrificial Taxer")
        .unwrap();
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(second_ability(taxer))
            .build(),
    );
    // With one more mana floating, the locked-in {1}{R} is paid.
    let s = Scenario::new()
        .permanent(P0, taxer_def())
        .card_in_hand(P0, instant("Spell", "{R}"))
        .mana(P0, ManaType::Red, 1)
        .build();
    let taxer = s
        .find_on_battlefield_named(P0, "Sacrificial Taxer")
        .unwrap();
    let s = cast_named(&s, "Spell", second_ability(taxer)).unwrap();
    assert_eq!(pool(&s, P0), 0);
}

/// Rules 202.3e / 601.2i: a spell cast with X has its X counted in its mana
/// value on the stack, as its cast triggers see it: {X}{R} with X 2 is
/// mana value 3.
#[test]
fn a_cast_trigger_sees_x_in_the_mana_value() {
    let s = Scenario::new()
        .permanent(P0, mv_watcher(3))
        .card_in_hand(P0, x_instant("X Spell", "{X}{R}"))
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_named_x(&s, "X Spell", 2, Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
}

/// Rule 202.3e: the mana values among spells (their total, the greatest, the
/// least, how many different ones) count the X chosen for each, as do
/// requirements on several of them and comparisons between them.
#[test]
fn rule_202_3e_mana_values_among_spells_count_the_x_chosen() {
    let mut s = Scenario::new()
        .card_in_hand(P0, x_instant("Four", "{X}{R}"))
        .card_in_hand(P0, x_instant("Five", "{X}{X}{R}"))
        .card_in_hand(P0, instant("Three", "{2}{R}"))
        .mana(P0, ManaType::Red, 12)
        .build();
    for (name, x) in [("Four", 3), ("Five", 2)] {
        s = cast_named_x(&s, name, x, Payment::from_pool()).unwrap();
    }
    s = cast_named(&s, "Three", Payment::from_pool()).unwrap();
    let among = |what| {
        let over = Objects::Matching(ObjectFilter::spell());
        s.evaluate_amount(&Amount::Aggregate { over, what }, P0, None)
    };
    assert_eq!(among(Aggregate::TotalManaValue), 12);
    assert_eq!(among(Aggregate::GreatestManaValue), 5);
    assert_eq!(among(Aggregate::LeastManaValue), 3);
    assert_eq!(among(Aggregate::DistinctManaValues), 3);
    let spells = ObjectFilter::spell();
    let greatest = spells
        .clone()
        .greatest_mana_value_among_its_controllers(spells);
    let found = s.objects_matching(&greatest, P0, None);
    let names: Vec<_> = found
        .iter()
        .map(|id| s.object(*id).unwrap().name())
        .collect();
    assert_eq!(names, ["Five"]);
}

/// Rule 202.3e: "target spells with total mana value N or less" counts the X
/// chosen for each.
#[test]
fn rule_202_3e_a_total_mana_value_limit_on_target_spells_counts_x() {
    let limit = |n| {
        let returner = CardDefinition::instant(id("returner"), "Returner", "{0}").spell(
            vec![
                TargetSpec::object(ObjectFilter::spell())
                    .any_number()
                    .together(Together::TotalManaValueAtMost(Amount::Fixed(n))),
            ],
            Effect::gain_life(1),
        );
        let s = Scenario::new()
            .card_in_hand(P0, x_instant("X Spell", "{X}{R}"))
            .card_in_hand(P0, returner)
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = cast_named_x(&s, "X Spell", 3, Payment::from_pool()).unwrap();
        let spell = s.stack[0].source_object();
        let returner = s.find_in_hand_named(P0, "Returner").unwrap();
        cast_from(
            &s,
            P0,
            returner,
            vec![Target::Object(spell)],
            Payment::default(),
        )
    };
    assert!(limit(4).is_ok());
    assert!(limit(3).is_err());
}

/// Rules 202.3e / 608.2h: a spell that has left the stack is judged with the X
/// it had there: "whenever you cast a spell, if its mana value is 4 ..."
/// still sees 4 as it resolves once {X}{R} with X 3 was countered.
#[test]
fn rule_202_3e_a_spell_gone_from_the_stack_keeps_its_x() {
    let watcher =
        CardDefinition::artifact(id("watcher"), "Watcher", "{3}").with_ability(Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::when(
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::spell().mana_value(4),
                },
                Effect::draw(1),
            ),
        ));
    let counter = CardDefinition::instant(id("counter"), "Counter", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::counter(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, x_instant("X Spell", "{X}{R}"))
        .card_in_hand(P1, counter)
        .mana(P0, ManaType::Red, 4)
        .library(P0, &[MOUNTAIN; 2])
        .build();
    let s = cast_named_x(&s, "X Spell", 3, Payment::from_pool()).unwrap();
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let counter = s.find_in_hand_named(P1, "Counter").unwrap();
    let target = vec![Target::Object(spell)];
    let s = resolve_top(&cast_from(&s, P1, counter, target, Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1, "the spell is gone, the trigger waits");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Rules 202.3e / 614.12: a creature cast with X enters as it will be on the
/// battlefield, where X is 0: {X}{G} is mana value 1 there, whatever X was.
#[test]
fn rule_202_3e_x_is_zero_for_a_creature_as_it_enters() {
    let enters_tapped = |name: &str, filter: ObjectFilter| {
        with_static(name, StaticAbility::EntersTapped { filter })
    };
    let hydra = || CardDefinition::creature(id("hydra"), "Hydra", "{X}{G}", &["Hydra"], 1, 1);
    let tapped = |filter: ObjectFilter| {
        let s = Scenario::new()
            .permanent(P0, enters_tapped("Tapper", filter))
            .card_in_hand(P0, hydra())
            .mana(P0, ManaType::Green, 4)
            .build();
        let mut s = s;
        let tapper = s.find_on_battlefield_named(P0, "Tapper").unwrap();
        s.object_mut(tapper).unwrap().chosen_parity = Some(1);
        let s = resolve_top(&cast_named_x(&s, "Hydra", 3, Payment::from_pool()).unwrap());
        let hydra = s.find_on_battlefield_named(P0, "Hydra").unwrap();
        s.object(hydra).unwrap().tapped
    };
    assert!(tapped(ObjectFilter::creature().mana_value(1)));
    assert!(!tapped(ObjectFilter::creature().mana_value(4)));
    assert!(tapped(ObjectFilter::creature().chosen_parity()));
}

/// Rules 118.3 / 602.2b / 601.2g: a permanent tapped for mana while paying
/// an ability's cost is tapped by then, so it can't pay that ability's {T}
/// too; and one mana ability listed twice is activated only once.
#[test]
fn a_permanent_tapped_for_mana_cant_pay_a_tap_cost_too() {
    let relay = CardDefinition::artifact(id("relay"), "Relay", "{1}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap()), Cost::Tap],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("{1}, {T}: You gain 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, relay)
        .battlefield(P0, &[MOUNTAIN])
        .card_in_hand(P0, instant("Double", "{R}{R}"))
        .build();
    let relay = s.find_on_battlefield_named(P0, "Relay").unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    refused(
        &s,
        GameAction::activate(P0, relay, 1)
            .payment(Payment::tap(&[relay]))
            .build(),
    );
    let card = s.find_in_hand_named(P0, "Double").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::tap(&[mountain, mountain]))
            .build(),
    );
    // Paid by another source, it's fine.
    let s = activate(&s, P0, relay, 1, vec![], Payment::tap(&[mountain])).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 302.6 / 602.5a: summoning sickness stops only a creature's own {T}
/// abilities (its mana abilities included); it can still be tapped to pay
/// another cost ("tap an untapped creature you control"), and a
/// noncreature artifact's {T} ability works the turn it enters.
#[test]
fn summoning_sickness_stops_only_a_creatures_own_tap_abilities() {
    let drummer = CardDefinition::artifact(id("drum"), "Drum", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::creature().you_control().tapped(false),
                    1,
                )],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Tap an untapped creature you control: You gain 1 life."),
        )
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(2))
                .with_text("{T}: You gain 2 life."),
        );
    let s = Scenario::new()
        .card_in_hand(P0, drummer)
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let s = resolve_top(&cast_named(&s, "Drum", Payment::from_pool()).unwrap());
    let elf = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let drum = s.find_on_battlefield_named(P0, "Drum").unwrap();
    // The Elves' own mana ability: summoning sick.
    refused(
        &s,
        GameAction::activate(P0, elf, 0)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            drum,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![elf])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.object(elf).unwrap().tapped);
    let s = resolve_top(&activate(&s, P0, drum, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 602.2: only an object's controller can activate its activated
/// abilities (unless it says otherwise).
#[test]
fn only_the_controller_activates_an_ability() {
    let tool = CardDefinition::artifact(id("tool3"), "Tool Three", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{0}: You gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, tool)
        .card_in_hand(P0, instant("Spell", "{0}"))
        .build();
    let s = cast_named(&s, "Spell", Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let tool = s.find_on_battlefield_named(P0, "Tool Three").unwrap();
    refused(
        &s,
        GameAction::activate(P1, tool, 0)
            .payment(Payment::from_pool())
            .build(),
    );
}

/// Rules 118.3a / 106.4: mana produced beyond what the cost needs stays in
/// the pool: a land adding {R}{R} pays {R} and leaves {R}.
#[test]
fn excess_mana_stays_in_the_pool() {
    let land =
        CardDefinition::land(id("double-land"), "Double Land").with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
        ));
    let s = Scenario::new()
        .permanent(P0, land)
        .card_in_hand(P0, instant("Spell", "{R}"))
        .build();
    let land = s.find_on_battlefield_named(P0, "Double Land").unwrap();
    let s = cast_named(&s, "Spell", Payment::tap(&[land])).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Rules 118.8 / 118.3: a mandatory additional cost must be paid: not
/// naming a creature to sacrifice, or having none, makes the cast illegal.
#[test]
fn a_mandatory_additional_cost_must_be_paid() {
    let spell = || {
        CardDefinition::instant(id("offering"), "Offering", "{0}")
            .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )))
            .spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, spell())
        .build();
    let card = s.find_in_hand_named(P0, "Offering").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = Scenario::new().card_in_hand(P0, spell()).build();
    let card = s.find_in_hand_named(P0, "Offering").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
}

/// Rules 106.6 / 106.6a: a replacement effect that increases the mana
/// produced gives every mana the restriction: doubled mana "only for
/// creature spells" still can't pay an activation cost, but pays a
/// creature spell.
#[test]
fn increased_restricted_mana_keeps_the_restriction() {
    let tool = CardDefinition::artifact(id("tool2"), "Tool Two", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{2}: You gain 1 life."),
    );
    let bear = CardDefinition::creature(id("big-bear"), "Big Bear", "{1}{R}", &["Bear"], 2, 2);
    let s = Scenario::new()
        .battlefield(P0, &[MANA_REFLECTION])
        .permanent(P0, creature_mana_land())
        .permanent(P0, tool)
        .card_in_hand(P0, bear)
        .build();
    let land = s.find_on_battlefield_named(P0, "Creature Land").unwrap();
    let s = activate(&s, P0, land, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(pool(&s, P0), 2);
    let tool = s.find_on_battlefield_named(P0, "Tool Two").unwrap();
    refused(
        &s,
        GameAction::activate(P0, tool, 0)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = cast_named(&s, "Big Bear", Payment::from_pool()).unwrap();
    assert_eq!(pool(&s, P0), 0);
}

/// Rules 118.12a / 118.3a / 118.5: "unless its controller pays {X}" with X
/// 0: paying {0} is always possible, so the spell isn't countered.
#[test]
fn unless_pays_zero_can_always_be_paid() {
    let leak = CardDefinition::instant(id("x-leak"), "X Leak", "{X}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount { amount: Amount::X },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, instant("Spell", "{0}"))
        .card_in_hand(P1, leak)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let s = cast_named(&s, "Spell", Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let leak = s.find_in_hand_named(P1, "X Leak").unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, leak)
            .targets(vec![Target::Object(spell)])
            .x(0)
            .payment(Payment::from_pool())
            .build(),
    );
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = pay(&s, P0, Some(Payment::from_pool()));
    }
    assert_eq!(s.stack.len(), 1, "the spell wasn't countered");
}

/// Rule 602.5b: "activate only once each turn" keeps applying to the
/// object after its controller changes: its new controller can't activate
/// it again this turn.
#[test]
fn a_once_each_turn_restriction_survives_a_change_of_control() {
    let relic = CardDefinition::artifact(id("relic"), "Relic", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{0}: You gain 1 life. Activate only once each turn.")
        .activate_only_once_each_turn(),
    );
    let s = Scenario::new()
        .permanent(P0, relic)
        .hand(P0, &[HARMLESS_OFFERING])
        .card_in_hand(P0, instant("Spell", "{0}"))
        .mana(P0, ManaType::Red, 3)
        .build();
    let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
    let s = resolve_top(&activate(&s, P0, relic, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    let s = give_away(&s, P0, relic);
    let s = cast_named(&s, "Spell", Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.priority, Some(P1));
    refused(
        &s,
        GameAction::activate(P1, relic, 0)
            .payment(Payment::from_pool())
            .build(),
    );
}

// ----- 601.2a-b: what the cost can be paid with ----------------------------------

/// Rules 601.2a / 601.2h: the spell is on the stack before its costs are
/// paid, so "discard a card" can't be paid by discarding the spell itself.
#[test]
fn a_spell_cant_pay_its_cost_with_itself_from_hand() {
    let spell = CardDefinition::instant(id("tithe"), "Tithe", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Tithe").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Discard(card)],
                ..Payment::from_pool()
            })
            .build(),
    );
}

/// Rules 601.2a / 601.2h / 702.34a: a card cast from the graveyard is on the
/// stack as its costs are paid, so "exile a card from your graveyard" can't
/// exile the card being cast.
#[test]
fn a_spell_cast_from_the_graveyard_cant_exile_itself_for_its_cost() {
    let spell = CardDefinition::sorcery(id("echo"), "Grave Echo", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
            ObjectFilter::card_in_graveyard().you_own(),
        )))
        .with_ability(Ability::flashback("{0}"))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new().card_in_graveyard(P0, spell).build();
    let card = s.player(P0).graveyard[0];
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Flashback),
                additional: vec![AdditionalCost::Exile(card)],
                ..Payment::from_pool()
            })
            .build(),
    );
}

/// Rules 601.2b / 702.33a / 702.33c: a kicker that isn't multikicker is
/// paid at most once; announcing it twice is illegal.
#[test]
fn a_plain_kicker_is_paid_at_most_once() {
    let spell = instant("Kick Once", "{0}").with_ability(Ability::kicker("{1}"));
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Kick Once").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Kicker { times: 2 }],
                ..Payment::from_pool()
            })
            .build(),
    );
}

/// Rules 107.3a / 601.2b / 119.4 / 118.3: "as an additional cost, pay X
/// life": X is announced with the cast, the life paid then; more life than
/// the player has can't be paid.
#[test]
fn x_life_as_an_additional_cost() {
    let spell = CardDefinition::instant(id("blood-x"), "Blood X", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::PayXLife))
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .life(P0, 5)
        .unknown_library(P0, 10)
        .build();
    let card = s.find_in_hand_named(P0, "Blood X").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .x(6)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = cast_named_x(&s, "Blood X", 3, Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).life, 2, "paid as it was cast");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Rules 118.9d / 601.2f / 702.34a: cost increases and reductions apply to
/// a flashback cost like to a mana cost: {2}{R} flashback, {1} more and
/// {2} less, is {1}{R}.
#[test]
fn increases_and_reductions_apply_to_a_flashback_cost() {
    let spell = CardDefinition::sorcery(id("flash-back"), "Flash Back", "{R}")
        .with_ability(Ability::flashback("{2}{R}"))
        .spell(vec![], Effect::gain_life(1));
    let base = Scenario::new()
        .permanent(P0, reducer("Reducer", 2))
        .permanent(P1, taxer("Taxer", 1))
        .card_in_graveyard(P0, spell);
    let payment = || Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = base.clone().mana(P0, ManaType::Red, 1).build();
    let card = s.player(P0).graveyard[0];
    refused(&s, GameAction::cast(P0, card).payment(payment()).build());
    let s = base.mana(P0, ManaType::Red, 2).build();
    let card = s.player(P0).graveyard[0];
    let s = cast_from(&s, P0, card, vec![], payment()).unwrap();
    assert_eq!(pool(&s, P0), 0);
}

/// "As an additional cost to cast this spell, sacrifice an artifact."
fn artifact_offering() -> CardDefinition {
    CardDefinition::instant(id("art-offering"), "Artifact Offering", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )))
        .spell(vec![], Effect::gain_life(1))
}

/// Rules 118.3 / 118.10 / 601.2g-h: a Treasure sacrificed for mana is gone
/// when the other costs are paid: it can't also be the artifact sacrificed
/// for the spell's additional cost.
#[test]
fn a_permanent_sacrificed_for_mana_cant_pay_another_cost() {
    let s = Scenario::new()
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .card_in_hand(P0, artifact_offering())
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let card = s.find_in_hand_named(P0, "Artifact Offering").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(treasure)],
                mana_sources: vec![ManaSource::new(treasure, 0, Some(ManaType::Red))],
                ..Payment::from_pool()
            })
            .build(),
    );
}

/// Rules 118.3 / 601.2e: a payment naming an object that doesn't exist pays
/// nothing; the cast is refused.
#[test]
fn a_cost_paid_with_an_object_that_doesnt_exist_is_refused() {
    let s = Scenario::new()
        .card_in_hand(P0, artifact_offering())
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Artifact Offering").unwrap();
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(ObjectId(9999))],
                ..Payment::from_pool()
            })
            .build(),
    );
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                mana_sources: vec![ManaSource::new(ObjectId(9999), 0, None)],
                ..Payment::from_pool()
            })
            .build(),
    );
}

/// Rules 601.2g-h / 702.51a: a creature tapped for mana is tapped when the
/// costs are paid, so it can't also be tapped for convoke.
#[test]
fn a_creature_tapped_for_mana_cant_convoke_the_same_spell() {
    let spell = CardDefinition::sorcery(id("convoker"), "Convoked", "{1}{G}")
        .with_keywords(&[Keyword::Convoke])
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .card_in_hand(P0, spell)
        .build();
    let elf = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Convoked").unwrap();
    let with_convoke = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Convoke(ids)],
        ..Payment::tap(&[elf])
    };
    refused(
        &s,
        GameAction::cast(P0, card)
            .payment(with_convoke(vec![elf]))
            .build(),
    );
    let s = cast_from(&s, P0, card, vec![], with_convoke(vec![bear])).unwrap();
    assert!(s.object(bear).unwrap().tapped);
}

/// Rules 601.2c / 601.2h / 608.2b: targets are chosen before the costs are
/// paid, so a spell may target the creature sacrificed for its own
/// additional cost; it's cast, and as it resolves its only target is gone,
/// so it doesn't resolve.
#[test]
fn a_spell_may_target_what_its_cost_sacrifices() {
    let spell = CardDefinition::instant(id("bone-split"), "Bone Split", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature().you_control(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, spell)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Bone Split").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bear)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Rules 602.2b / 601.2g-h / 118.3: for an ability too, a Treasure
/// sacrificed for mana can't also be the artifact its cost sacrifices.
#[test]
fn an_ability_cant_sacrifice_what_a_mana_ability_sacrificed() {
    let altar = CardDefinition::artifact(id("altar"), "Altar", "{1}").with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{1}").unwrap()),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{1}, Sacrifice an artifact: You gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, altar)
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .build();
    let altar = s.find_on_battlefield_named(P0, "Altar").unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    refused(
        &s,
        GameAction::activate(P0, altar, 0)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(treasure)],
                mana_sources: vec![ManaSource::new(treasure, 0, Some(ManaType::Red))],
                ..Payment::from_pool()
            })
            .build(),
    );
}

/// Rules 602.1e / 601.2g-h: "you may tap an untapped creature you control
/// rather than pay that mana": a creature tapped for mana while paying can't
/// also be tapped this way.
#[test]
fn a_creature_tapped_for_mana_cant_be_tapped_for_an_abilitys_mana_too() {
    let engine = CardDefinition::artifact(id("tap-engine"), "Tap Engine", "{1}").with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{2}").unwrap()),
                Cost::MayTapCreaturesForMana,
            ],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{2}: You gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, engine)
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let engine = s.find_on_battlefield_named(P0, "Tap Engine").unwrap();
    let elf = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let paying = |tapped: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(tapped)],
        ..Payment::tap(&[elf])
    };
    refused(
        &s,
        GameAction::activate(P0, engine, 0)
            .payment(paying(vec![elf]))
            .build(),
    );
    let s = resolve_top(&activate(&s, P0, engine, 0, vec![], paying(vec![bear])).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 117.1 / 117.1a / 307.1: only the player with priority casts
/// spells; an instant may be cast with a spell on the stack, a sorcery
/// only in its caster's main phase with the stack empty.
#[test]
fn casting_needs_priority_and_sorcery_timing() {
    let sorcery = CardDefinition::sorcery(id("slow"), "Slow Spell", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .card_in_hand(P0, instant("Spell", "{0}"))
        .card_in_hand(P0, sorcery)
        .card_in_hand(P1, instant("Their Spell", "{0}"))
        .build();
    let theirs = s.find_in_hand_named(P1, "Their Spell").unwrap();
    refused(
        &s,
        GameAction::cast(P1, theirs)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = cast_named(&s, "Spell", Payment::from_pool()).unwrap();
    let slow = s.find_in_hand_named(P0, "Slow Spell").unwrap();
    refused(
        &s,
        GameAction::cast(P0, slow)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(cast_named(&s, "Slow Spell", Payment::from_pool()).is_ok());
}
