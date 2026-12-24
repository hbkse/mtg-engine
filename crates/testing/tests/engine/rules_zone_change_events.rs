//! Zone-change events (rules 400.7, 603.6c, 603.10a, 700.1): every way a
//! card leaves a zone is one recorded event, and every way rules text reads
//! such an event agrees about it — a trigger ("whenever a card leaves your
//! graveyard"), a static ability's condition, a cost reduction checked while
//! casting (601.2f), a count and a condition checked while resolving — also
//! after the card has moved on again (cast from the graveyard and resolved,
//! drawn and then cast).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

const WITNESS: &str = "test-zone-witness";
const PROBE: &str = "test-zone-probe";

/// "A card left your [zone]" (owned by you, wherever it went).
fn left_your(zone: FilterZone) -> EventFilter {
    EventFilter::new(EventKind::ZoneChange)
        .from(zone)
        .object(ObjectFilter::in_zone(FilterZone::Any).you_own())
}

/// A 0/1 that reads the event two ways: "whenever [event], [nothing]" (a
/// trigger, counted as it triggers) and "as long as [event] happened this turn, this
/// creature has flying" (a static ability's condition).
fn witness(event: &EventFilter) -> CardDefinition {
    CardDefinition::creature(OracleId::new(WITNESS), "Zone Witness", "{0}", &[], 0, 1)
        .with_ability(Ability::triggered(
            Trigger::On(event.clone()),
            vec![],
            Effect::seq(vec![]),
        ))
        .with_ability(Ability::as_long_as(
            Condition::happened_this_turn(event.clone()),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
}

/// An instant that reads the event three ways: "this spell costs {1} less
/// to cast if [event] happened this turn" (601.2f), "you gain 1 life for
/// each [event] this turn" and "if [event] happened this turn, you gain 100
/// life" (both as it resolves).
fn probe(event: &EventFilter) -> CardDefinition {
    CardDefinition::instant(OracleId::new(PROBE), "Zone Probe", "{1}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::happened_this_turn(event.clone())),
        })
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::CountEvents {
                        event: event.clone(),
                        window: Window::ThisTurn,
                    },
                },
                Effect::when(
                    Condition::happened_this_turn(event.clone()),
                    Effect::gain_life(100),
                ),
            ]),
        )
}

/// P0's position with the witness on the battlefield and the probe in hand.
fn base(zone: FilterZone) -> Scenario {
    let event = left_your(zone);
    Scenario::new()
        .permanent(P0, witness(&event))
        .card_in_hand(P0, probe(&event))
}

/// What each reader says, and that they agree with `expected` events
/// (the probe leaving the hand itself counts too for `zone` hand).
fn assert_all_read(s: &GameState, zone: FilterZone, expected: usize, what: &str) {
    let witness = s
        .find_on_battlefield(P0, &OracleId::new(WITNESS))
        .expect("the witness");
    let triggered = s
        .history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::AbilityTriggered { source, .. } if *source == witness))
        .count();
    assert_eq!(triggered, expected, "{what}: the trigger");
    assert_eq!(
        s.has_keyword(witness, Keyword::Flying),
        expected > 0,
        "{what}: the static ability's condition"
    );
    // Casting the probe moves it from the hand first (601.2a).
    let expected_casting = expected + usize::from(zone == FilterZone::Hand);
    let probe = s
        .find_in_hand(P0, &OracleId::new(PROBE))
        .expect("the probe");
    let without_mana = GameState {
        players: s
            .players
            .iter()
            .cloned()
            .map(|mut p| {
                p.mana_pool = Default::default();
                p
            })
            .collect(),
        ..s.clone()
    };
    assert_eq!(
        cast_from(&without_mana, P0, probe, vec![], Payment::from_pool()).is_ok(),
        expected_casting > 0,
        "{what}: the cost reduction"
    );
    let life = s.player(P0).life;
    let with_mana = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(s);
    let after = settle(&cast_from(&with_mana, P0, probe, vec![], Payment::from_pool()).unwrap());
    let gained = after.player(P0).life - life;
    assert_eq!(
        gained % 100,
        expected_casting as i32,
        "{what}: the count as it resolves"
    );
    assert_eq!(
        gained >= 100,
        expected_casting > 0,
        "{what}: the condition as it resolves"
    );
}

/// Resolves the whole stack (the witness's triggers and the spell below
/// them).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn flashback(s: &GameState, card: ObjectId) -> GameState {
    cast_from(
        s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .unwrap()
}

/// A permanent with "you may play cards from your graveyard and from
/// exile" (rules 601.3, 305.1).
fn permission() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-zone-permission"), "Permission", "{0}")
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_graveyard().you_own(),
        )))
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_exile().you_own(),
        )))
}

/// "Return target card from your graveyard to your hand" / "exile" /
/// "put it on top of your library" / "onto the battlefield", as a test
/// instant.
fn mover(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        effect,
    )
}

/// Rules 601.2a / 603.10a: a card cast with flashback left the graveyard,
/// while the spell is on the stack and after it resolved and was exiled.
#[test]
fn a_card_cast_from_the_graveyard_left_it() {
    let s = base(FilterZone::Graveyard)
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    assert_all_read(&s, FilterZone::Graveyard, 0, "nothing yet");
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = flashback(&s, think);
    assert_all_read(&s, FilterZone::Graveyard, 1, "flashback, on the stack");
    let s = settle(&s);
    exiled(&s, &THINK_TWICE);
    assert_all_read(&s, FilterZone::Graveyard, 1, "flashback, resolved");
}

/// Rules 601.3 / 400.7: cast from the graveyard with a permission, then
/// back in the graveyard as a new object.
#[test]
fn a_card_cast_with_a_permission_left_the_graveyard() {
    let s = base(FilterZone::Graveyard)
        .permanent(P0, permission())
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = settle(&cast_from(&s, P0, think, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &THINK_TWICE).is_some());
    assert_all_read(&s, FilterZone::Graveyard, 1, "cast with a permission");
}

/// Rule 305.1: a land played from the graveyard left it; it still did
/// after the land died.
#[test]
fn a_land_played_from_the_graveyard_left_it() {
    let s = base(FilterZone::Graveyard)
        .permanent(P0, permission())
        .graveyard(P0, &[FOREST])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_all_read(&s, FilterZone::Graveyard, 1, "a land played");
}

/// Rule 702.84a: unearth's activation doesn't move the card; its
/// resolution does.
#[test]
fn an_unearthed_card_left_the_graveyard_as_it_resolved() {
    let s = base(FilterZone::Graveyard)
        .graveyard(P0, &[RECONSTRUCTED_THOPTER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let thopter = s.find_in_graveyard(P0, &RECONSTRUCTED_THOPTER).unwrap();
    let i = ability_index(&s, thopter, "Unearth");
    let s = activate(&s, P0, thopter, i, vec![], Payment::from_pool()).unwrap();
    assert_all_read(&s, FilterZone::Graveyard, 0, "unearth activated");
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &RECONSTRUCTED_THOPTER).is_some());
    assert_all_read(&s, FilterZone::Graveyard, 1, "unearth resolved");
}

/// Rule 702.66a: cards exiled to pay for delve left the graveyard, as a
/// cost.
#[test]
fn cards_exiled_for_delve_left_the_graveyard() {
    let s = base(FilterZone::Graveyard)
        .hand(P0, &[TREASURE_CRUISE])
        .graveyard(P0, &[FOREST; 7])
        .library(P0, &[SWAMP; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let s = cast(
        &s,
        P0,
        &TREASURE_CRUISE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Delve(yard)],
            ..Payment::from_pool()
        },
    );
    let s = settle(&s);
    assert_all_read(&s, FilterZone::Graveyard, 7, "delve");
}

/// Effects moving cards out of the graveyard: exiled, returned to the hand
/// (then cast and resolved: a new object in the graveyard again), put into
/// the library, put onto the battlefield (then destroyed).
#[test]
fn cards_moved_out_of_the_graveyard_by_effects_left_it() {
    let moves: Vec<(&str, Effect)> = vec![
        ("test-exiler", Effect::exile(Objects::Target(0))),
        ("test-returner", Effect::ReturnToHand(Objects::Target(0))),
        (
            "test-commander",
            Effect::PutIntoCommandZone(Objects::Target(0)),
        ),
        (
            "test-tucker",
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        ),
        (
            "test-reanimator",
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ),
    ];
    for (name, effect) in moves {
        let s = base(FilterZone::Graveyard)
            .card_in_hand(P0, mover(name, effect))
            .graveyard(P0, &[GRIZZLY_BEARS])
            .build();
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let mover = s.find_in_hand(P0, &OracleId::new(name)).unwrap();
        let s = settle(
            &cast_from(
                &s,
                P0,
                mover,
                vec![Target::Object(bears)],
                Payment::default(),
            )
            .unwrap(),
        );
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none(), "{name}");
        assert_all_read(&s, FilterZone::Graveyard, 1, name);
    }
}

/// Returned to the hand, then cast and resolved: the card that left the
/// graveyard is now a different object, back in it.
#[test]
fn a_card_returned_to_hand_then_cast_still_left_the_graveyard() {
    let s = base(FilterZone::Graveyard)
        .card_in_hand(
            P0,
            mover("test-returner", Effect::ReturnToHand(Objects::Target(0))),
        )
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let mover = s.find_in_hand(P0, &OracleId::new("test-returner")).unwrap();
    let s = settle(
        &cast_from(
            &s,
            P0,
            mover,
            vec![Target::Object(think)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = settle(&cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &THINK_TWICE).is_some());
    assert_all_read(&s, FilterZone::Graveyard, 1, "returned, then cast");
}

/// A permanent card that died left the battlefield (603.6c), also after it
/// was exiled from the graveyard.
#[test]
fn a_permanent_that_died_and_was_exiled_left_the_battlefield() {
    let s = base(FilterZone::Battlefield)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, mover("test-exiler", Effect::exile(Objects::Target(0))))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_all_read(&s, FilterZone::Battlefield, 1, "died");
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let mover = s.find_in_hand(P0, &OracleId::new("test-exiler")).unwrap();
    let s = settle(
        &cast_from(
            &s,
            P0,
            mover,
            vec![Target::Object(card)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_all_read(&s, FilterZone::Battlefield, 1, "died, then exiled");
}

/// Cards that left the hand: a spell cast from it and resolved (now in the
/// graveyard as another object), a land played from it.
#[test]
fn cards_cast_or_played_from_the_hand_left_it() {
    let s = base(FilterZone::Hand)
        .hand(P0, &[THINK_TWICE, FOREST])
        .library(P0, &[SWAMP, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()));
    assert_all_read(&s, FilterZone::Hand, 1, "a spell cast from the hand");
    let s = play_land(&s, P0, &FOREST);
    assert_all_read(&s, FilterZone::Hand, 2, "and a land played from it");
}

/// Cards that left the library: drawn, then cast and resolved.
#[test]
fn a_card_drawn_then_cast_left_the_library() {
    let s = base(FilterZone::Library)
        .hand(P0, &[THINK_TWICE])
        .library(P0, &[THINK_TWICE, SWAMP])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()));
    assert_all_read(&s, FilterZone::Library, 1, "drawn");
    // The drawn Think Twice is cast and draws again: the first card drawn
    // is a new object in the graveyard now.
    let s = settle(&cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool()));
    assert_all_read(&s, FilterZone::Library, 2, "drawn, cast, drawn again");
}

/// Cards that left exile: cast with a permission and resolved (now in
/// the graveyard), and a land played from exile.
#[test]
fn cards_cast_or_played_from_exile_left_it() {
    let s = base(FilterZone::Exile)
        .permanent(P0, permission())
        .exile(P0, &[THINK_TWICE, FOREST])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let think = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&THINK_TWICE))
        .unwrap();
    let s = settle(&cast_from(&s, P0, think, vec![], Payment::from_pool()).unwrap());
    assert_all_read(&s, FilterZone::Exile, 1, "cast from exile");
    let forest = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert_all_read(&s, FilterZone::Exile, 2, "and a land played from exile");
}

/// Rule 701.59a: cards exiled to collect evidence as a cost left the
/// graveyard.
#[test]
fn cards_exiled_to_collect_evidence_left_the_graveyard() {
    let detective = CardDefinition::creature(
        OracleId::new("test-detective"),
        "Detective",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::collect_evidence(3)],
        vec![],
        Effect::seq(vec![]),
    ));
    let s = base(FilterZone::Graveyard)
        .permanent(P0, detective)
        .graveyard(P0, &[SHOCK, BEAR_CUB])
        .build();
    let det = s.find_on_battlefield_named(P0, "Detective").unwrap();
    let yard = s.player(P0).graveyard.clone();
    let s = settle(
        &activate(
            &s,
            P0,
            det,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::CollectEvidence(yard)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_all_read(&s, FilterZone::Graveyard, 2, "collect evidence");
}

/// A creature card with an instant Adventure, "Test Outing".
fn adventurer() -> CardDefinition {
    let id = OracleId::new("test-zone-adventurer");
    CardDefinition::creature(id.clone(), "Test Adventurer", "{3}{G}", &["Human"], 3, 3)
        .with_adventure(
            CardDefinition::instant(id, "Test Outing", "{G}")
                .with_subtypes(&["Adventure"])
                .spell(vec![], Effect::seq(vec![])),
        )
}

/// Rule 603.10a: "a creature card left your graveyard" looks back at the
/// card as it was in the graveyard: a creature card cast as its instant
/// Adventure (716.3b: an instant on the stack) left it, and a land card
/// didn't count as one, whatever became of each.
#[test]
fn leaving_the_graveyard_is_judged_as_the_card_was_there() {
    let creature_left = EventFilter::new(EventKind::ZoneChange)
        .from(FilterZone::Graveyard)
        .object(
            ObjectFilter::in_zone(FilterZone::Any)
                .you_own()
                .with_type(CardType::Creature),
        );
    let s = Scenario::new()
        .permanent(P0, witness(&creature_left))
        .card_in_hand(P0, probe(&creature_left))
        .permanent(P0, permission())
        .card_in_hand(P0, mover("test-exiler", Effect::exile(Objects::Target(0))))
        .card_in_graveyard(P0, adventurer())
        .graveyard(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let mover = s.find_in_hand(P0, &OracleId::new("test-exiler")).unwrap();
    let s = settle(
        &cast_from(
            &s,
            P0,
            mover,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_all_read(&s, FilterZone::Graveyard, 0, "a land card left");
    let card = s
        .find_in_graveyard(P0, &OracleId::new("test-zone-adventurer"))
        .unwrap();
    let on_stack = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_all_read(&on_stack, FilterZone::Graveyard, 1, "cast as its Adventure");
    let s = settle(&on_stack);
    assert_all_read(&s, FilterZone::Graveyard, 1, "its Adventure resolved");
}

/// Rule 603.7c: a delayed trigger set up by a permanent for when that same
/// permanent leaves the battlefield.
#[test]
fn a_permanent_can_wait_for_itself_to_leave() {
    let anchor = CardDefinition::artifact(OracleId::new("test-anchor"), "Anchor", "{0}")
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::delayed(
                mtg_engine::state::DelayedAt::LeavesBattlefield {
                    target: Objects::This,
                    to_graveyard: true,
                    to_exile: true,
                    elsewhere: true,
                },
                Effect::gain_life(3),
            ),
        ));
    let end = CardDefinition::sorcery(OracleId::new("test-end"), "End", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, anchor)
        .card_in_hand(P0, end)
        .build();
    let id = OracleId::new;
    let s = resolve_stack(&cast(
        &s,
        P0,
        &id("test-anchor"),
        vec![],
        Payment::default(),
    ));
    let anchor = s.find_on_battlefield_named(P0, "Anchor").unwrap();
    let target = vec![Target::Object(anchor)];
    let s = resolve_stack(&cast(&s, P0, &id("test-end"), target, Payment::default()));
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 614.1a / 614.12: "if an opponent who controls at least as many
/// lands as you would put a land onto the battlefield" counts the lands
/// before it.
#[test]
fn an_entering_land_isnt_counted_before_it_enters() {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let count = |over| Amount::Aggregate {
        over: Objects::Matching(over),
        what: Aggregate::Count,
    };
    let toll = CardDefinition::enchantment(OracleId::new("test-toll"), "Toll", "{0}").with_ability(
        Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: count(lands().opponent_controls()),
                n: 1,
            },
            StaticAbility::Replace {
                event: ProposedEvent::Enters {
                    what: lands().put_onto_battlefield_by(ControllerFilter::Opponent),
                },
                instead: Instead::EventThenEffect(Box::new(Effect::GainLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::Fixed(1),
                })),
            },
        ),
    );
    let life = |before: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[ISLAND])
            .permanent(P0, toll.clone())
            .battlefield(P1, before)
            .build();
        play_land(&s, P1, &ISLAND).player(P1).life
    };
    assert_eq!((life(&[]), life(&[FOREST])), (20, 21));
}

/// Rule 400.7j: "exile the creatures sacrificed this way" finds the cards
/// they became.
#[test]
fn sacrificed_for_a_cost_then_exiled() {
    let pyre = CardDefinition::artifact(OracleId::new("test-pyre"), "Pyre", "{0}").with_ability(
        Ability::activated(
            vec![Cost::sacrifice_any_number(
                ObjectFilter::creature().you_control(),
                0,
            )],
            vec![],
            Effect::exile(Objects::PermanentsPaidForCost),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, pyre)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let pyre = s.find_on_battlefield_named(P0, "Pyre").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, pyre, 0, vec![], payment).unwrap());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Rule 608.2h: "if there were three or more card types among the
/// sacrificed permanents" counts their types as they last existed on the
/// battlefield, a token's and an animated land's included.
#[test]
fn card_types_among_the_permanents_sacrificed_for_a_cost() {
    let altar = CardDefinition::artifact(OracleId::new("test-altar"), "Altar", "{0}").with_ability(
        Ability::activated(
            vec![Cost::sacrifice_any_number(
                ObjectFilter::permanent().you_control(),
                0,
            )],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::PermanentsPaidForCost,
                    what: Aggregate::DistinctCardTypes,
                },
            },
        ),
    );
    let animator = CardDefinition::enchantment(OracleId::new("test-animator"), "Animator", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        }));
    let mut myr = CardDefinition::creature_token("Myr", &[], &["Myr"], 1, 1);
    myr.types.push(CardType::Artifact);
    let gained = |animated: bool, names: &[&str]| {
        let mut s = Scenario::new()
            .permanent(P0, altar.clone())
            .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
            .permanent(P0, myr.clone());
        if animated {
            s = s.permanent(P0, animator.clone());
        }
        let s = s.build();
        let named = |n: &str| s.find_on_battlefield_named(P0, n).unwrap();
        let additional = names
            .iter()
            .map(|n| AdditionalCost::Sacrifice(named(n)))
            .collect();
        let payment = Payment {
            additional,
            ..Payment::default()
        };
        resolve_top(&activate(&s, P0, named("Altar"), 0, vec![], payment).unwrap())
            .player(P0)
            .life
            - 20
    };
    assert_eq!(gained(false, &[]), 0);
    assert_eq!(gained(false, &["Forest", "Grizzly Bears"]), 2);
    assert_eq!(gained(false, &["Myr Token", "Forest"]), 3);
    assert_eq!(gained(false, &["Forest"]), 1);
    assert_eq!(gained(true, &["Forest"]), 2);
}

/// Rule 109.2a: "a creature card put into your graveyard from anywhere" is
/// about the card there, whatever it was on the battlefield: a land that was
/// a creature isn't a creature card, a creature that was only an enchantment
/// is. So as it happens, and so looking back over the turn.
#[test]
fn a_creature_card_put_into_a_graveyard_is_judged_there() {
    let creature_card_put = || {
        EventFilter::new(EventKind::ZoneChange)
            .to(FilterZone::Graveyard)
            .object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .token(false)
                    .you_own(),
            )
    };
    let mourner = CardDefinition::artifact(OracleId::new("test-mourner"), "Mourner", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(creature_card_put()),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(creature_card_put()),
            vec![],
            Effect::gain_life(10),
        ));
    let becomes = |what: ObjectFilter, types: Vec<CardType>| {
        CardDefinition::enchantment(OracleId::new("test-changer"), "Changer", "{0}").with_ability(
            Ability::Static(StaticAbility::SetCharacteristics {
                filter: what,
                changes: CharacteristicChanges {
                    set_types: Some(types),
                    set_base_pt: Some((1, 1)),
                    ..Default::default()
                },
            }),
        )
    };
    let blast = || {
        CardDefinition::sorcery(OracleId::new("test-blast"), "Blast", "{0}").spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    let life = |changer: Option<CardDefinition>, victim: &OracleId| {
        let mut s = Scenario::new()
            .permanent(P0, mourner.clone())
            .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
            .card_in_hand(P0, blast());
        if let Some(changer) = changer {
            s = s.permanent(P0, changer);
        }
        let s = s.build();
        let target = Target::Object(s.find_on_battlefield(P0, victim).unwrap());
        let card = s.player(P0).hand[0];
        let s = cast_from(&s, P0, card, vec![target], Payment::default()).unwrap();
        through_end_step(&resolve_stack(&s)).player(P0).life
    };
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let bears = || ObjectFilter::permanent().named("Grizzly Bears");
    let living = || Some(becomes(lands(), vec![CardType::Land, CardType::Creature]));
    let stilled = || Some(becomes(bears(), vec![CardType::Enchantment]));
    assert_eq!(life(None, &GRIZZLY_BEARS), 31);
    assert_eq!(life(None, &FOREST), 20);
    assert_eq!(life(living(), &FOREST), 20, "a land card");
    assert_eq!(life(stilled(), &GRIZZLY_BEARS), 31, "a creature card");
}

/// Rules 603.6c / 603.10: "put into a graveyard from anywhere" is never a
/// leaves-the-battlefield condition, so a permanent is judged as the card it
/// is in the graveyard; "dies" is, so it's judged as it last existed.
#[test]
fn put_into_a_graveyard_from_anywhere_is_about_the_card() {
    let gains =
        |id: &str, trigger: Trigger, n: i32| {
            CardDefinition::enchantment(OracleId::new(id), id, "{0}")
                .with_ability(Ability::triggered(trigger, vec![], Effect::gain_life(n)))
        };
    let change = |types: Vec<CardType>| {
        CardDefinition::instant(OracleId::new("test-change"), "Change", "{0}").spell(
            vec![TargetSpec::permanent()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_types: Some(types),
                    set_base_pt: Some((3, 3)),
                    ..Default::default()
                }),
            ),
        )
    };
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    );
    let life = |card: &OracleId, types: Vec<CardType>| {
        let s = Scenario::new()
            .permanent(
                P0,
                gains(
                    "Anywhere",
                    Trigger::On(
                        EventFilter::new(EventKind::ZoneChange)
                            .to(FilterZone::Graveyard)
                            .object(ObjectFilter::creature().represented_by_card()),
                    ),
                    1,
                ),
            )
            .permanent(
                P0,
                gains("Dies", Trigger::dies(ObjectFilter::creature()), 10),
            )
            .battlefield(P0, std::slice::from_ref(card))
            .card_in_hand(P0, change(types))
            .card_in_hand(P0, kill.clone())
            .build();
        let it = vec![Target::Object(s.find_on_battlefield(P0, card).unwrap())];
        let play = |s: &GameState, id: &str| {
            let card = s.find_in_hand(P0, &OracleId::new(id)).unwrap();
            resolve_stack(&cast_from(s, P0, card, it.clone(), Payment::from_pool()).unwrap())
        };
        play(&play(&s, "test-change"), "test-kill").player(P0).life - 20
    };
    assert_eq!(life(&GRIZZLY_BEARS, vec![CardType::Creature]), 11);
    assert_eq!(life(&GRIZZLY_BEARS, vec![CardType::Enchantment]), 1);
    assert_eq!(life(&SOL_RING, vec![CardType::Creature]), 10);
    assert_eq!(life(&SOL_RING, vec![CardType::Artifact]), 0);
}

/// Rules 603.7c / 400.7j: a delayed ability still finds what the cards it
/// was told of became, turns after they left the battlefield.
#[test]
fn cards_exiled_on_an_earlier_turn_are_known_as_they_return() {
    let blink = CardDefinition::instant(OracleId::new("test-blink"), "Blink", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Sequence(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::Delayed {
                at: state::DelayedAt::NextEndStep,
                effect: Box::new(Effect::Sequence(vec![
                    Effect::this_turn_only(StaticAbility::EntersTapped {
                        filter: ObjectFilter::permanent().became(Objects::named("exiled")),
                    }),
                    Effect::put_onto_battlefield(Objects::named("exiled")),
                ])),
                targets: vec![],
                this_turn: false,
            },
        ]),
    );
    let tapped = |step: Step| {
        let s = Scenario::new()
            .step(step)
            .battlefield(P0, &[FOREST])
            .unknown_library(P1, 3)
            .card_in_hand(P0, blink.clone())
            .build();
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        let card = s.find_in_hand_named(P0, "Blink").unwrap();
        let s = cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        );
        let s = advance_until(&resolve_top(&s.unwrap()), |s| {
            s.find_on_battlefield(P0, &FOREST).is_some()
        });
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        s.object(forest).unwrap().tapped
    };
    assert!(tapped(Step::PostcombatMain));
    assert!(tapped(Step::End), "at the next turn's end step");
}

/// Rules 603.7c / 603.10a: "whenever that creature dies this turn, if [...]"
/// knows the creature that died from another.
#[test]
fn a_delayed_ability_knows_the_creature_that_dies() {
    let watch = CardDefinition::instant(OracleId::new("test-watch"), "Watch", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::delayed(
            state::DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                ObjectFilter::creature().with(Predicate::IsTarget(0)),
            ))),
            Effect::gain_life(1),
        ),
    );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .card_in_hand(P0, watch)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let watch = s.find_in_hand_named(P0, "Watch").unwrap();
    let s = cast_from(
        &s,
        P0,
        watch,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s.unwrap());
    let life = |id: ObjectId| {
        let bolt = vec![Target::Object(id)];
        let s = cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool());
        resolve_stack(&s).player(P0).life
    };
    assert_eq!((life(bears), life(cub)), (21, 20));
}
