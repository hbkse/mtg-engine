//! Suspend (rule 702.62): the special action from hand (116.2f, 702.62c),
//! the upkeep time-counter removal, the free cast when the last counter is
//! removed (702.62d) with haste for a creature, "suspended card"
//! (702.62b), "gains suspend", and a spell exiled with time counters as it
//! resolves.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 3/3 creature with "Suspend 2—{G}" (mana cost {4}{G}).
fn suspend_creature() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-suspend-creature"),
        "Suspended Beast",
        "{4}{G}",
        &["Beast"],
        3,
        3,
    )
    .suspend(2, "{G}")
}

/// An instant "You gain 3 life" with "Suspend 1—{W}".
fn suspend_instant() -> CardDefinition {
    CardDefinition::instant(
        OracleId::new("test-suspend-instant"),
        "Suspended Prayer",
        "{2}{W}",
    )
    .spell(vec![], Effect::gain_life(3))
    .suspend(1, "{W}")
}

/// A sorcery with no mana cost (rule 118.6) "You gain 4 life", "Suspend
/// 1—{U}".
fn no_cost_sorcery() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-suspend-nocost"), "Costless Vision", "")
        .with_color_indicator(&[Color::Blue])
        .spell(vec![], Effect::gain_life(4))
        .suspend(1, "{U}")
}

/// A creature with "Suspend X—{X}{W}. X can't be 0".
fn suspend_x_creature() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-suspend-x"),
        "Variable Knight",
        "{3}{W}",
        &["Knight"],
        2,
        2,
    )
    .suspend_x("{X}{W}")
}

fn base() -> Scenario {
    Scenario::new()
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
}

fn time(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::time())
}

fn exiled_named(s: &GameState, name: &str) -> ObjectId {
    *s.exile
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == name)
        .unwrap_or_else(|| panic!("{name} isn't in exile"))
}

fn suspend(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Advances to the beginning of `player`'s upkeep on a turn after `turn`,
/// with the suspend trigger on the stack.
fn to_upkeep(s: &GameState, player: PlayerId) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.active_player == player
            && s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && !s.stack.is_empty()
    })
}

/// Rules 702.62a / 116.2f: suspending a creature card is a special action
/// (no stack) taken when it could be cast: the suspend cost is paid and the
/// card is exiled face up with N time counters on it; it's then a
/// suspended card (702.62b).
#[test]
fn rule_702_62a_suspending_exiles_with_time_counters() {
    let s = base()
        .card_in_hand(P0, suspend_creature())
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.player(P0).hand[0];
    let s = suspend(&s, card).unwrap();
    assert!(s.stack.is_empty(), "the action doesn't use the stack");
    assert_eq!(s.priority, Some(P0));
    let exiled = exiled_named(&s, "Suspended Beast");
    assert_eq!(time(&s, exiled), 2);
    assert!(!s.object(exiled).unwrap().face_down);
    assert!(targets_match(&s, &ObjectFilter::suspended(), exiled));
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{G}} paid");
}

fn targets_match(s: &GameState, filter: &ObjectFilter, id: ObjectId) -> bool {
    s.objects_matching(filter, P0, None).contains(&id)
}

/// Rules 702.62a / 702.62c: suspending follows the card's casting timing:
/// a creature only when a sorcery could be cast, an instant any time its
/// owner has priority.
#[test]
fn rule_702_62c_suspend_follows_casting_timing() {
    let s = base()
        .card_in_hand(P0, suspend_creature())
        .card_in_hand(P0, suspend_instant())
        .card_in_hand(P0, test_instant())
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let quick = s.find_in_hand_named(P0, "Quick Test").unwrap();
    let s = act(&s, GameAction::cast(P0, quick).build());
    assert_eq!(s.stack.len(), 1);
    let creature = s.find_in_hand_named(P0, "Suspended Beast").unwrap();
    let instant = s.find_in_hand_named(P0, "Suspended Prayer").unwrap();
    assert_eq!(
        suspend(&s, creature).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    let s = suspend(&s, instant).unwrap();
    assert_eq!(time(&s, exiled_named(&s, "Suspended Prayer")), 1);
}

/// An instant costing {0}: "You gain 1 life".
fn test_instant() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-quick"), "Quick Test", "{0}")
        .spell(vec![], Effect::gain_life(1))
}

/// Rules 702.62c / 702.61a: while a spell with split second is on the
/// stack its owner couldn't begin to cast the card, so they can't suspend
/// it.
#[test]
fn rule_702_62c_split_second_stops_suspending() {
    let split = CardDefinition::instant(OracleId::new("test-split"), "Split Test", "{0}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(vec![], Effect::gain_life(1));
    let s = base()
        .card_in_hand(P0, suspend_instant())
        .card_in_hand(P0, split)
        .mana(P0, ManaType::White, 1)
        .build();
    let split = s.find_in_hand_named(P0, "Split Test").unwrap();
    let s = act(&s, GameAction::cast(P0, split).build());
    let instant = s.find_in_hand_named(P0, "Suspended Prayer").unwrap();
    assert!(suspend(&s, instant).is_err());
    assert!(
        queries::cast_info(&s, instant, false)
            .unwrap()
            .suspend
            .is_none()
    );
}

/// Rules 702.62a / 118.6 / 702.62d: a card with no mana cost can't be cast
/// from hand, but it can be suspended (its owner could begin to cast it),
/// and cast without paying its mana cost when the last counter is removed.
#[test]
fn rule_702_62a_a_card_without_mana_cost_is_suspended_and_cast_free() {
    let s = base()
        .card_in_hand(P0, no_cost_sorcery())
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.player(P0).hand[0];
    assert!(cast_from(&s, P0, card, vec![], Payment::default()).is_err());
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.suspend.as_deref(), Some("{U}"));
    assert_eq!(info.suspend_count, Some(1));
    assert_eq!(info.labels.suspend.as_deref(), Some("Suspend 1—{U}"));
    let s = suspend(&s, card).unwrap();
    // Rule 702.62a: at P0's next upkeep, the counter comes off; the last
    // one's trigger offers the free cast.
    let s = to_upkeep(&s, P0);
    let s = resolve_top(&s);
    let exiled = exiled_named(&s, "Costless Vision");
    assert_eq!(time(&s, exiled), 0);
    assert_eq!(s.stack.len(), 1, "the last-counter trigger");
    let s = resolve_top(&s);
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::CastIfAble {
                    card,
                    free: true,
                    optional: true,
                    ..
                },
            ..
        }) => *card,
        other => panic!("expected the suspend cast, got {other:?}"),
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(s.player(P0).life, 24);
}

/// Rules 702.62a / 702.62d: each upkeep removes one time counter; when the
/// last is removed its owner may cast the creature without paying its mana
/// cost, and it has haste: it can attack the turn it enters.
#[test]
fn rule_702_62a_counters_come_off_and_the_creature_is_cast_with_haste() {
    let s = base()
        .card_in_hand(P0, suspend_creature())
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.player(P0).hand[0];
    let s = suspend(&s, card).unwrap();
    // Not on the opponent's upkeep.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(time(&s, exiled_named(&s, "Suspended Beast")), 2);
    let s = to_upkeep(&s, P0);
    let s = resolve_top(&s);
    assert_eq!(time(&s, exiled_named(&s, "Suspended Beast")), 1);
    assert!(s.stack.is_empty(), "not the last counter yet");
    let s = to_upkeep(&s, P0);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let card = exiled_named(&s, "Suspended Beast");
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    // The haste applies to the spell already, and to the permanent.
    let spell = spell_at(&s, 0);
    assert!(s.has_keyword(spell, Keyword::Haste));
    let s = resolve_top(&s);
    let beast = s.find_on_battlefield_named(P0, "Suspended Beast").unwrap();
    assert!(s.has_keyword(beast, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[beast], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 17);
    // Rule 702.62a: the haste lasts as long as P0 controls it, past this
    // turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.has_keyword(beast, Keyword::Haste));
}

/// Rule 702.62a: the haste lasts only until its owner loses control of the
/// permanent.
#[test]
fn rule_702_62a_haste_ends_when_control_is_lost() {
    let s = base()
        .card_in_hand(P0, suspend_creature())
        .hand(P0, &[HARMLESS_OFFERING])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Suspended Beast").unwrap();
    let s = suspend(&s, card).unwrap();
    let s = resolve_top(&to_upkeep(&s, P0));
    let s = resolve_top(&resolve_top(&to_upkeep(&s, P0)));
    let card = exiled_named(&s, "Suspended Beast");
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let beast = s.find_on_battlefield_named(P0, "Suspended Beast").unwrap();
    assert!(s.has_keyword(beast, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let s = cast(
        &s,
        P0,
        &HARMLESS_OFFERING,
        vec![Target::Player(P1), Target::Object(beast)],
        Payment::tap(&mountains),
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(beast).unwrap().controller, P1);
    assert!(!s.has_keyword(beast, Keyword::Haste));
}

/// Rule 702.62a: "If you don't [cast it], it remains exiled" with no time
/// counters: no longer suspended.
#[test]
fn rule_702_62a_declining_leaves_the_card_exiled() {
    let s = base()
        .card_in_hand(P0, suspend_instant())
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.player(P0).hand[0];
    let s = suspend(&s, card).unwrap();
    let s = resolve_top(&resolve_top(&to_upkeep(&s, P0)));
    let s = option(&s, P0, 0);
    let exiled = exiled_named(&s, "Suspended Prayer");
    assert_eq!(time(&s, exiled), 0);
    assert!(!targets_match(&s, &ObjectFilter::suspended(), exiled));
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 702.62a / 107.3: "Suspend X—{X}{W}. X can't be 0": X is chosen
/// with the action, paid in the cost, and is the number of time counters.
#[test]
fn rule_702_62a_suspend_x() {
    let s = base()
        .card_in_hand(P0, suspend_x_creature())
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.player(P0).hand[0];
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.suspend_count, None);
    assert_eq!(info.labels.suspend.as_deref(), Some("Suspend X—{X}{W}"));
    assert!(suspend(&s, card).is_err(), "X can't be 0");
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(time(&s, exiled_named(&s, "Variable Knight")), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rule 702.62a: "[it] gains suspend": a card in exile without suspend
/// gains its triggered abilities, so with time counters on it it's a
/// suspended card whose counters come off each upkeep and which may be cast
/// when the last is removed.
#[test]
fn rule_702_62a_a_card_in_exile_gains_suspend() {
    let delay = CardDefinition::sorcery(OracleId::new("test-delay"), "Test Delay", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_hand().you_own())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutCounters {
                on: Objects::named("exiled"),
                counter: CounterKind::time(),
                count: Amount::Fixed(1),
            },
            Effect::gain_suspend(Objects::named("exiled")),
        ]),
    );
    let s = base()
        .card_in_hand(P0, delay)
        .card_in_hand(P0, test_instant())
        .build();
    let delay = s.find_in_hand_named(P0, "Test Delay").unwrap();
    let quick = s.find_in_hand_named(P0, "Quick Test").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, delay)
            .targets(vec![Target::Object(quick)])
            .build(),
    ));
    let exiled = exiled_named(&s, "Quick Test");
    assert!(targets_match(&s, &ObjectFilter::suspended(), exiled));
    let s = resolve_top(&resolve_top(&to_upkeep(&s, P0)));
    let card = exiled_named(&s, "Quick Test");
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 608.2n / 702.62b: "exile this card with three time counters on
/// it" as a spell with suspend resolves: it's then suspended.
#[test]
fn rule_702_62b_a_spell_exiled_with_time_counters_is_suspended() {
    let escape = CardDefinition::instant(OracleId::new("test-escape"), "Test Escape", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_life(2),
                Effect::ExileAsItResolves {
                    spells: Objects::This,
                    counters: vec![(CounterKind::time(), 3)],
                    optional: false,
                    plotted: false,
                    if_you_do: None,
                },
            ]),
        )
        .suspend(3, "{2}{W}");
    let s = base().card_in_hand(P0, escape).build();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&act(&s, GameAction::cast(P0, card).build()));
    let exiled = exiled_named(&s, "Test Escape");
    assert_eq!(time(&s, exiled), 3);
    assert!(targets_match(&s, &ObjectFilter::suspended(), exiled));
}

/// Rules 702.62a / 116.2f: clients are offered the special action: the
/// cards in hand that may be suspended now, with the cost, the number of
/// counters, whether the mana pays it and the action's words.
#[test]
fn rule_702_62a_suspend_options_offer_the_special_action() {
    let s = base()
        .card_in_hand(P0, suspend_creature())
        .card_in_hand(P0, suspend_x_creature())
        .card_in_hand(P0, test_instant())
        .mana(P0, ManaType::Green, 1)
        .build();
    let options = queries::suspend_options(&s, P0);
    assert_eq!(options.len(), 2);
    let beast = options
        .iter()
        .find(|o| o.name == "Suspended Beast")
        .unwrap();
    assert_eq!(beast.cost, "{G}");
    assert_eq!(beast.count, Some(2));
    assert!(beast.payable);
    assert_eq!(beast.label, "Suspend Suspended Beast: 2—{G}");
    let knight = options
        .iter()
        .find(|o| o.name == "Variable Knight")
        .unwrap();
    assert_eq!(knight.count, None);
    assert!(!knight.payable, "{{1}}{{W}} isn't in the pool");
    assert!(queries::suspend_options(&s, P1).is_empty());
}

/// "{0}, Remove a time counter from a permanent you control or suspended
/// card you own: This creature gets +2/+0 until end of turn." (Rift
/// Elemental, without the mana.)
fn rift() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-rift"),
        "Test Rift",
        "{0}",
        &["Elemental"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::remove_counters_from(
            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::permanent().you_control(),
                ObjectFilter::suspended().you_own(),
            ]),
            CounterKind::time(),
            1,
        )],
        vec![],
        Effect::pump_self(2, 0),
    ))
}

/// Rules 118.3 / 122.1 / 702.62b: a remove-counters cost whose filter
/// names cards in exile ("a suspended card you own") can take a counter
/// from one; the client is offered it; another player's suspended card
/// can't pay it.
#[test]
fn rule_122_1_a_counter_removed_as_a_cost_from_a_suspended_card() {
    let s = base()
        .permanent(P0, rift())
        .card_in_hand(P0, suspend_creature())
        .card_in_hand(P1, suspend_instant())
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::White, 1)
        .build();
    let beast = s.find_in_hand_named(P0, "Suspended Beast").unwrap();
    let s = suspend(&s, beast).unwrap();
    let pass = |s: &GameState, p| apply(s, GameAction::pass(p), &ApplyFlags::NONE).unwrap();
    let s = pass(&s, P0);
    let prayer = s.find_in_hand_named(P1, "Suspended Prayer").unwrap();
    let s = apply(
        &s,
        GameAction::suspend(P1, prayer)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = pass(&s, P1);
    let theirs = exiled_named(&s, "Suspended Prayer");
    let beast = exiled_named(&s, "Suspended Beast");
    let me = s.find_on_battlefield_named(P0, "Test Rift").unwrap();
    // The client is offered the suspended card's counter.
    let costs = s.abilities_of(me);
    let Ability::Activated(a) = &costs[0] else {
        panic!("an activated ability")
    };
    let choices = queries::cost_choices(&s, P0, me, &a.costs);
    assert!(
        choices[0].counters.iter().any(|(id, _, _)| *id == beast),
        "{:?}",
        choices[0].counters
    );
    let removing = |id| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            id,
            CounterKind::time(),
            1,
        )])],
        ..Payment::default()
    };
    assert!(!choices[0].counters.iter().any(|(id, _, _)| *id == theirs));
    assert!(
        activate(&s, P0, me, 0, vec![], removing(theirs)).is_err(),
        "not a card P0 owns"
    );
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], removing(beast)).unwrap());
    assert_eq!(time(&s, beast), 1);
    assert_eq!(s.power(me), Some(3));
}

/// "{T}: You may cast a spell with suspend from your hand. If you do, pay
/// its suspend cost rather than its mana cost."
fn face_of_boe() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-boe"), "Test Boe", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::may_cast(
                Objects::Matching(
                    ObjectFilter::card_in_hand()
                        .you_control()
                        .with_keyword_ability(KeywordAbility::Suspend, true),
                ),
                false,
            )
            .for_its_suspend_cost(),
        ),
    )
}

fn for_suspend_cost(s: &GameState, card: ObjectId, x: u32) -> Result<GameState, InvalidAction> {
    let cast = GameAction::cast(P0, card)
        .x(x)
        .payment(Payment {
            alternative: Some(AlternativeCost::Offered),
            ..Payment::from_pool()
        })
        .build();
    apply(s, cast, &ApplyFlags::NONE)
}

/// Rules 118.9 / 702.62a: a spell cast for its suspend cost rather than its
/// mana cost, one with no mana cost (118.6a) included; it's cast at once and
/// isn't suspended. Only a card with suspend is offered.
#[test]
fn rule_118_9_a_spell_cast_for_its_suspend_cost() {
    let s = base()
        .permanent(P0, face_of_boe())
        .card_in_hand(P0, no_cost_sorcery())
        .card_in_hand(P0, suspend_creature())
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let boe = s.find_on_battlefield_named(P0, "Test Boe").unwrap();
    let vision = s.find_in_hand_named(P0, "Costless Vision").unwrap();
    let beast = s.find_in_hand_named(P0, "Suspended Beast").unwrap();
    let s = resolve_top(&activate(&s, P0, boe, 0, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(*candidates, [vision, beast]);
    let s = choose(&s, P0, vec![vision]);
    let offered = mtg_engine::queries::pending_cast(&s).unwrap();
    assert_eq!(offered.mana.as_deref(), Some("{U}"));
    assert_eq!(offered.castable, [vision]);
    assert!(!offered.required);
    assert!(
        cast_from(&s, P0, vision, vec![], free()).is_err(),
        "not free"
    );
    let cast = for_suspend_cost(&s, vision, 0).unwrap();
    assert_eq!(cast.player(P0).mana_pool.total(), 1, "{{U}} paid");
    assert_eq!(resolve_top(&cast).player(P0).life, 24);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand_named(P0, "Costless Vision").is_some());
}

/// Rule 107.3a: "Suspend X—{X}{W}. X can't be 0": X is chosen for the cost
/// paid, and can't be 0.
#[test]
fn rule_107_3a_a_suspend_cost_with_x_paid_to_cast() {
    let s = base()
        .permanent(P0, face_of_boe())
        .card_in_hand(P0, suspend_x_creature())
        .mana(P0, ManaType::White, 3)
        .build();
    let boe = s.find_on_battlefield_named(P0, "Test Boe").unwrap();
    let knight = s.find_in_hand_named(P0, "Variable Knight").unwrap();
    let s = resolve_top(&activate(&s, P0, boe, 0, vec![], Payment::default()).unwrap());
    let offered = mtg_engine::queries::pending_cast(&s).unwrap();
    assert_eq!((offered.min_x, offered.castable), (1, vec![knight]));
    assert!(for_suspend_cost(&s, knight, 0).is_err());
    let s = for_suspend_cost(&s, knight, 2).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Variable Knight").is_some());
}

/// A sorcery that exiles a card from your hand with one time counter on it
/// and gives it suspend, and `card` in hand beside it: `card` is suspended
/// and P0's upkeep has come, its last counter being removed.
fn last_counter_removed(card: CardDefinition) -> GameState {
    let name = card.name.clone();
    let delay = CardDefinition::sorcery(OracleId::new("test-delay"), "Test Delay", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_hand().you_own())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutCounters {
                on: Objects::named("exiled"),
                counter: CounterKind::time(),
                count: Amount::Fixed(1),
            },
            Effect::gain_suspend(Objects::named("exiled")),
        ]),
    );
    let s = base()
        .card_in_hand(P0, delay)
        .card_in_hand(P0, card)
        .build();
    let delay = s.find_in_hand_named(P0, "Test Delay").unwrap();
    let card = s.find_in_hand_named(P0, &name).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, delay)
            .targets(vec![Target::Object(card)])
            .build(),
    ));
    resolve_top(&resolve_top(&to_upkeep(&s, P0)))
}

/// A land creature, "Test Arbor".
fn land_creature() -> CardDefinition {
    CardDefinition::land(OracleId::new("test-arbor"), "Test Arbor")
        .also_type(CardType::Creature)
        .with_pt(1, 1)
}

/// Rules 702.62a / 305.3: "you may play it" of a suspended land: it's
/// played as the last counter is removed, one of the player's land plays
/// (305.2a); nothing was cast, so it has no haste.
#[test]
fn rule_702_62a_a_suspended_land_is_played() {
    let s = last_counter_removed(land_creature());
    let card = exiled_named(&s, "Test Arbor");
    assert_eq!(time(&s, card), 0);
    assert_eq!(
        queries::pending_description(&s).unwrap().text,
        "Play Test Arbor"
    );
    assert_eq!(queries::choice_labels(&s), ["Don't play it"]);
    assert!(
        queries::playable_lands(&s, P0)
            .cards
            .iter()
            .any(|c| c.object == card)
    );
    let play = GameAction::play_land(P0, card).build();
    let s = act(&s, play);
    let land = s.find_on_battlefield_named(P0, "Test Arbor").unwrap();
    assert!(!s.has_keyword(land, Keyword::Haste));
    assert_eq!(s.lands_played_this_turn(P0), 1);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Rule 702.62a: "if you don't, it remains exiled".
#[test]
fn rule_702_62a_a_suspended_land_may_be_left_in_exile() {
    let s = last_counter_removed(land_creature());
    let s = act(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 0,
        },
    );
    assert_eq!(time(&s, exiled_named(&s, "Test Arbor")), 0);
    assert!(s.pending.is_none());
}
