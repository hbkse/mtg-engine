//! Face-down spells and permanents (rule 708): casting face down with morph
//! (702.37) and disguise (702.168), manifest (701.40), manifest dread
//! (701.62) and cloak (701.58), turning face up (116.2b), what a face-down
//! object is (708.2) and who sees it (708.5, 708.9).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::mechanics::face_down::FaceDown;

use mtg_engine::stack::StackSource;

use mtg_engine::*;

fn test_morph() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-morph"),
        "Test Morph",
        "{4}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_ability(Ability::morph("{1}{G}"))
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_ability(
        Ability::triggered(Trigger::turned_face_up(), vec![], Effect::draw(1))
            .with_text("When this creature is turned face up, draw a card."),
    )
}

fn test_megamorph() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-megamorph"),
        "Test Megamorph",
        "{3}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(Ability::megamorph("{G}"))
}

fn test_disguise() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-disguise"),
        "Test Disguise",
        "{2}{G}",
        &["Elf"],
        3,
        3,
    )
    .with_ability(Ability::disguise("{G}"))
}

fn test_sorcery(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{G}")
        .spell(vec![], effect)
}

fn with_alternative(sources: &[ObjectId], alternative: AlternativeCost) -> Payment {
    Payment {
        alternative: Some(alternative),
        ..Payment::tap(sources)
    }
}

fn spell_on_top(s: &GameState) -> ObjectId {
    match s.stack.last().unwrap().source {
        StackSource::Spell(id) => id,
        _ => panic!("expected a spell"),
    }
}

/// Casts `name` from P0's hand face down (`how`) with the Forests, and
/// resolves it; returns the state and the face-down permanent.
fn cast_face_down(s: &GameState, name: &str, how: AlternativeCost) -> (GameState, ObjectId) {
    let card = s.find_in_hand_named(P0, name).unwrap();
    let forests: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .take(3)
        .collect();
    let s = cast_from(s, P0, card, vec![], with_alternative(&forests, how)).unwrap();
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    (s, id)
}

fn turn_face_up(s: &GameState, id: ObjectId, payment: Payment) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::turn_face_up(P0, id).payment(payment).build(),
        &ApplyFlags::NONE,
    )
}

/// Rules 708.1 / 702.37 / 702.37a / 702.37c / 702.37g / 708.4: a card with morph is cast face down
/// for {3}: on the stack it's a 2/2 creature spell with no name, text,
/// subtypes or mana cost, seen only by its controller (708.5).
#[test]
fn a_card_with_morph_is_cast_face_down_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, test_morph())
        .build();
    let card = s.find_in_hand_named(P0, "Test Morph").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        with_alternative(&forests, AlternativeCost::Morph),
    )
    .unwrap();
    let spell = spell_on_top(&s);
    let o = s.object(spell).unwrap();
    assert!(o.face_down && o.face_down_as == Some(FaceDown::Morph));
    let c = s.characteristics(spell).unwrap();
    assert_eq!(c.name, "", "708.2a: no name");
    assert_eq!(c.types, vec![CardType::Creature]);
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
    assert!(c.mana_cost.is_none() && c.subtypes.is_empty() && c.abilities.is_empty());
    assert!(c.colors.is_empty());
    assert!(
        s.visible_to(spell, P0),
        "708.5: its controller may look at it"
    );
    assert!(!s.visible_to(spell, P1));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .all(|l| !l.contains("Test Morph")),
        "nothing names it: {:?}",
        s.log
    );
}

/// Rules 702.37d / 702.168c: only a morph or disguise ability lets a card
/// be cast face down.
#[test]
fn a_card_without_morph_cant_be_cast_face_down() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            with_alternative(&forests, AlternativeCost::Morph)
        )
        .is_err()
    );
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            with_alternative(&forests, AlternativeCost::Disguise)
        )
        .is_err()
    );
}

/// Rules 708.3 / 708.4 / 702.37c: the face-down spell resolves into a
/// face-down 2/2 permanent; its "enters" ability doesn't trigger.
#[test]
fn a_face_down_spell_becomes_a_face_down_permanent_whose_enters_abilities_dont_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, test_morph())
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let o = s.object(id).unwrap();
    assert!(o.is_on_battlefield() && o.face_down);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(s.stack.is_empty(), "no enters trigger");
    assert_eq!(s.player(P0).life, 20);
    assert!(s.visible_to(id, P0) && !s.visible_to(id, P1), "708.5");
    let view = s.view_for(P1);
    assert!(view.object(id).unwrap().card.unknown, "hidden from P1");
    assert_eq!(
        (view.power(id), view.toughness(id)),
        (Some(2), Some(2)),
        "708.2: still a face-down 2/2 in P1's view"
    );
    assert!(view.characteristics(id).unwrap().is_creature());
    assert_eq!(
        s.view_for(P0).object(id),
        s.object(id),
        "its controller sees it"
    );
}

/// Rules 116.2b / 702.37e / 708.8: turning a face-down permanent face up is
/// a special action any time its controller has priority (here with a
/// spell on the stack): pay its morph cost; it doesn't use the stack, it's
/// the same object (its "enters" ability doesn't trigger), and "when this
/// is turned face up" triggers.
#[test]
fn turning_a_permanent_face_up_is_a_special_action_for_its_morph_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .battlefield(P0, &[MOUNTAIN])
        .card_in_hand(P0, test_morph())
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND; 3])
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains),
    );
    assert_eq!(s.stack.len(), 1);
    let untapped: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .collect();
    assert!(
        turn_face_up(&s, id, Payment::tap(&untapped[..2])).is_err(),
        "a manifested permanent's mana cost only (this one is a morph)"
    );
    assert!(
        turn_face_up(
            &s,
            id,
            with_alternative(&untapped[..1], AlternativeCost::Morph)
        )
        .is_err(),
        "the whole morph cost is paid"
    );
    let timestamp = s.object(id).unwrap().timestamp;
    let s = turn_face_up(
        &s,
        id,
        with_alternative(&untapped[..2], AlternativeCost::Morph),
    )
    .unwrap();
    let o = s.object(id).unwrap();
    assert!(
        !o.face_down && o.face_down_as.is_none(),
        "same object, face up"
    );
    assert!(o.timestamp > timestamp, "613.7f: a new timestamp");
    assert_eq!(s.characteristics(id).unwrap().name, "Test Morph");
    assert_eq!(s.power(id), Some(5));
    assert!(s.visible_to(id, P1));
    assert_eq!(
        s.priority,
        Some(P0),
        "116.3: its controller gets priority again"
    );
    assert_eq!(
        s.stack.len(),
        2,
        "Bolt and the turned-face-up trigger, no enters"
    );
    assert_eq!(
        s.stack.last().unwrap().text.as_deref(),
        Some("When this creature is turned face up, draw a card.")
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert_eq!(s.player(P0).life, 20, "708.8: it didn't enter again");
}

/// Rule 702.37e: only its controller may turn it face up, and a face-up
/// permanent can't be.
#[test]
fn only_the_controller_turns_a_face_down_permanent_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .card_in_hand(P0, test_morph())
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let untapped: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .collect();
    let s2 = act(&s, GameAction::pass(P0));
    assert_eq!(s2.priority, Some(P1));
    assert!(
        apply(
            &s2,
            GameAction::turn_face_up(P1, id)
                .payment(Payment::default())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = turn_face_up(&s, id, with_alternative(&untapped, AlternativeCost::Morph)).unwrap();
    assert!(turn_face_up(&s, id, with_alternative(&[], AlternativeCost::Morph)).is_err());
}

/// Rule 702.37b: turned face up for its megamorph cost, it gets a +1/+1
/// counter.
#[test]
fn megamorph_puts_a_counter_on_it_as_its_turned_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, test_megamorph())
        .build();
    let (s, id) = cast_face_down(&s, "Test Megamorph", AlternativeCost::Morph);
    let last = *s.find_all_on_battlefield(P0, &FOREST).last().unwrap();
    let s = turn_face_up(&s, id, with_alternative(&[last], AlternativeCost::Morph)).unwrap();
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(id), Some(5));
}

/// Rules 702.168 / 702.168a-b / 702.168d / 702.168f / 708.4: disguise casts it face down for {3} as a
/// 2/2 with ward {2}, and turns it face up for its disguise cost.
#[test]
fn disguise_casts_a_face_down_two_two_with_ward_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, test_disguise())
        .build();
    let (s, id) = cast_face_down(&s, "Test Disguise", AlternativeCost::Disguise);
    assert_eq!(s.object(id).unwrap().face_down_as, Some(FaceDown::Disguise));
    assert_eq!(s.abilities_of(id), vec![Ability::ward("{2}", 0)]);
    let last = *s.find_all_on_battlefield(P0, &FOREST).last().unwrap();
    assert!(turn_face_up(&s, id, with_alternative(&[last], AlternativeCost::Morph)).is_err());
    let s = turn_face_up(&s, id, with_alternative(&[last], AlternativeCost::Disguise)).unwrap();
    assert_eq!(s.power(id), Some(3));
    assert!(!s.abilities_of(id).contains(&Ability::ward("{2}", 0)));
}

/// Rules 708.11 / 614.1e: "As this is turned face up, put two +1/+1 counters on it"
/// is applied while it turns face up, by the special action or an effect,
/// before "when this is turned face up" triggers; not as it enters.
#[test]
fn as_turned_face_up_is_applied_while_it_turns() {
    let card = CardDefinition::creature(
        OracleId::new("test-swell"),
        "Test Swell",
        "{G}",
        &["Ooze"],
        1,
        1,
    )
    .with_ability(Ability::disguise("{G}"))
    .with_ability(Ability::as_turned_face_up(
        Effect::plus_one_counters_on_self(2),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature is turned face up, you gain life equal to its power."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, card.clone())
        .build();
    let (s, id) = cast_face_down(&s, "Test Swell", AlternativeCost::Disguise);
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let last = *s.find_all_on_battlefield(P0, &FOREST).last().unwrap();
    let up = turn_face_up(&s, id, with_alternative(&[last], AlternativeCost::Disguise)).unwrap();
    assert_eq!(
        up.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let up = resolve_top(&up);
    assert_eq!(up.player(P0).life, 23);
    // By an effect.
    let unveil = test_sorcery(
        "Test Unveil",
        Effect::TurnFaceUp(Objects::Matching(ObjectFilter::permanent().face_down(true))),
    );
    let s2 = Scenario::new().card_in_hand(P0, unveil).add_to(&s);
    let spell = s2.find_in_hand_named(P0, "Test Unveil").unwrap();
    let s2 = resolve_top(&cast_from(&s2, P0, spell, vec![], Payment::tap(&[last])).unwrap());
    assert_eq!(
        s2.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    // Cast face up, it enters without them.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, card)
        .build();
    let hand = s.find_in_hand_named(P0, "Test Swell").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_from(&s, P0, hand, vec![], Payment::tap(&forests)).unwrap());
    let id = s.find_on_battlefield_named(P0, "Test Swell").unwrap();
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Rules 702.168e / 107.3: an X in a disguise cost is chosen as the special
/// action is taken and paid; the permanent's other abilities refer to that
/// X ("when this is turned face up, draw X cards").
#[test]
fn x_in_a_disguise_cost_is_chosen_as_its_turned_face_up() {
    let card = CardDefinition::creature(
        OracleId::new("test-x-disguise"),
        "Test X Disguise",
        "{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(Ability::disguise("{X}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        )
        .with_text("When this creature is turned face up, draw X cards."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .card_in_hand(P0, card)
        .library(P0, &[ISLAND; 5])
        .build();
    let (s, id) = cast_face_down(&s, "Test X Disguise", AlternativeCost::Disguise);
    let untapped: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .collect();
    assert_eq!(untapped.len(), 3);
    let way = mtg_engine::queries::face_up_options(&s, P0);
    assert_eq!(way.len(), 1);
    assert!(way[0].has_x);
    let x_up = |x: u32, lands: &[ObjectId]| {
        apply(
            &s,
            GameAction::turn_face_up(P0, id)
                .payment(with_alternative(lands, AlternativeCost::Disguise))
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(x_up(2, &untapped[..2]).is_err(), "X = 2 costs {{2}}{{G}}");
    let s = x_up(2, &untapped).unwrap();
    assert_eq!(s.object(id).unwrap().x, 2);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

/// Rules 702.168d / 118.7a: "Disguise {3}{G}. This cost is reduced by {1}
/// for each instant and sorcery card in your graveyard": the reduction
/// takes generic mana only, and the query shows the reduced cost.
#[test]
fn a_disguise_cost_reduced_by_an_amount() {
    let card = CardDefinition::creature(
        OracleId::new("test-cheap-disguise"),
        "Test Cheap Disguise",
        "{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(Ability::disguise_costs_less(
        "{3}{G}",
        Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            what: Aggregate::Count,
        },
    ));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .card_in_hand(P0, card)
        .graveyard(P0, &[LIGHTNING_BOLT, SHOCK, MURDER, FOREST])
        .build();
    let (s, id) = cast_face_down(&s, "Test Cheap Disguise", AlternativeCost::Disguise);
    let way = mtg_engine::queries::face_up_options(&s, P0);
    assert_eq!(way.len(), 1);
    assert_eq!(way[0].cost, "{G}");
    assert_eq!(way[0].kind, mtg_engine::queries::FaceUpKind::Disguise);
    let untapped: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .collect();
    let up = turn_face_up(
        &s,
        id,
        with_alternative(&untapped[..1], AlternativeCost::Disguise),
    );
    assert!(up.unwrap().object(id).is_some_and(|o| !o.face_down));
}

/// Rules 601.2f / 708.4: "face-down spells you cast cost {1} less" is judged
/// by the spell as it's being cast: the card cast face down costs {2}, the
/// same card cast face up its full {2}{G}.
#[test]
fn a_reduction_for_face_down_spells_skips_a_face_up_spell() {
    let reducer = CardDefinition::enchantment(OracleId::new("test-mask"), "Test Mask", "{0}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().face_down(true),
            amount: 1,
            per: None,
        }));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .permanent(P0, reducer)
        .card_in_hand(P0, test_disguise())
        .build();
    let card = s.find_in_hand_named(P0, "Test Disguise").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        cast_from(&s, P0, card, vec![], Payment::tap(&forests)).is_err(),
        "face up: {{2}}{{G}} with two Forests"
    );
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        with_alternative(&forests, AlternativeCost::Disguise),
    )
    .unwrap();
    assert!(s.object(spell_on_top(&s)).unwrap().face_down);
}

/// Rules 601.2f / 608.2h: "the first face-down spell you cast each turn costs
/// {2} less" counts the face-down spells that already resolved, and no
/// face-up one.
#[test]
fn rule_608_2h_the_first_face_down_spell_each_turn() {
    let reducer = CardDefinition::enchantment(OracleId::new("test-veil"), "Test Veil", "{0}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .nth_among_spells_this_turn(1, ObjectFilter::spell().face_down(true)),
            amount: 2,
            per: None,
        }));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .permanent(P0, reducer)
        .card_in_hand(P0, test_sorcery("Test Rest", Effect::gain_life(1)))
        .card_in_hand(P0, test_disguise())
        .card_in_hand(P0, test_morph())
        .build();
    let untapped = |s: &GameState| -> Vec<ObjectId> {
        s.find_all_on_battlefield(P0, &FOREST)
            .into_iter()
            .filter(|f| !s.object(*f).unwrap().tapped)
            .collect()
    };
    let cast = |s: &GameState, name: &str, n: usize, how: Option<AlternativeCost>| {
        let payment = Payment {
            alternative: how,
            ..Payment::tap(&untapped(s)[..n])
        };
        cast_from(
            s,
            P0,
            s.find_in_hand_named(P0, name).unwrap(),
            vec![],
            payment,
        )
    };
    let s = resolve_top(&cast(&s, "Test Rest", 1, None).unwrap());
    let morph = Some(AlternativeCost::Morph);
    let s = cast(&s, "Test Morph", 1, morph).unwrap();
    let s = resolve_top(&s);
    let disguise = Some(AlternativeCost::Disguise);
    assert!(
        cast(&s, "Test Disguise", 1, disguise).is_err(),
        "the second"
    );
    cast(&s, "Test Disguise", 3, disguise).unwrap();
}

/// Rules 106.6 / 708.4: mana "spend only to cast face-down spells" is judged
/// by the spell as it's being cast: it doesn't pay for a face-up one.
#[test]
fn mana_for_face_down_spells_cant_pay_for_a_face_up_spell() {
    let land = CardDefinition::land(OracleId::new("test-mask-land"), "Test Mask Land")
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                restriction: Some(mtg_engine::mana::ManaRestriction {
                    spells: Some(ObjectFilter::spell().face_down(true)),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ));
    let bear = CardDefinition::creature(
        OracleId::new("test-cub"),
        "Test Cub",
        "{1}",
        &["Bear"],
        1,
        1,
    );
    let s = Scenario::new()
        .permanent(P0, land)
        .card_in_hand(P0, bear)
        .build();
    let card = s.find_in_hand_named(P0, "Test Cub").unwrap();
    let land = s.find_on_battlefield_named(P0, "Test Mask Land").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&[land])).is_err());
}

/// Rules 701.40a / 701.40b: a manifested creature card is a face-down 2/2
/// that may be turned face up for its mana cost; 708.3: it didn't enter
/// with its own abilities.
#[test]
fn a_manifested_creature_card_turns_face_up_for_its_mana_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, test_sorcery("Test Manifest", Effect::manifest_top(1)))
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests[..1])).unwrap();
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let o = s.object(id).unwrap();
    assert!(o.face_down && o.face_down_as == Some(FaceDown::Manifest));
    assert_eq!(o.card.oracle_id, Some(BEAR_CUB));
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(
        turn_face_up(
            &s,
            id,
            with_alternative(&forests[1..], AlternativeCost::Morph)
        )
        .is_err(),
        "no morph cost"
    );
    let s = turn_face_up(&s, id, Payment::tap(&forests[1..])).unwrap();
    assert_eq!(s.characteristics(id).unwrap().oracle_id, Some(BEAR_CUB));
}

/// Rule 701.40b: a manifested card that isn't a creature card can't be
/// turned face up for its mana cost.
#[test]
fn a_manifested_noncreature_card_cant_be_turned_face_up_for_its_mana_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 1])
        .battlefield(P0, &[MOUNTAIN])
        .card_in_hand(P0, test_sorcery("Test Manifest", Effect::manifest_top(1)))
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(
        s.object(id).unwrap().face_down,
        "an instant manifests as a 2/2"
    );
    assert!(s.is_creature(id));
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(turn_face_up(&s, id, Payment::tap(&mountains)).is_err());
}

/// Rules 701.62 / 701.62a: manifest dread: look at the top two cards, manifest one,
/// the other goes to the graveyard; the player sees both while choosing.
#[test]
fn manifest_dread_manifests_one_of_the_top_two_and_mills_the_other() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, test_sorcery("Test Dread", Effect::manifest_dread()))
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Dread").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 2);
    assert!(
        looked
            .iter()
            .all(|id| s.visible_to(*id, P0) && !s.visible_to(*id, P1))
    );
    let bear = *looked
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id == Some(BEAR_CUB))
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(s.object(id).unwrap().card.oracle_id, Some(BEAR_CUB));
    assert_eq!(s.player(P0).graveyard.len(), 2, "Bolt and the sorcery");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// A creature with "whenever you manifest dread, put a card you put into
/// your graveyard this way into your hand".
fn test_dread_watcher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-dread-watcher"),
        "Test Dread Watcher",
        "{1}{U}",
        &["Human"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::manifests_dread(Who::You),
            vec![],
            Effect::ReturnToHand(Objects::Triggering),
        )
        .with_text("Whenever you manifest dread, put a card you put into your graveyard this way into your hand."),
    )
}

/// The manifest dread choice pending: the card to manifest among the two
/// looked at, by oracle id.
fn dread_choice(s: &GameState, keep: &OracleId) -> ObjectId {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    *looked
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(keep))
        .unwrap()
}

/// Rule 701.62b: "whenever you manifest dread" triggers once the process is
/// complete, and is about the card put into the graveyard this way.
#[test]
fn whenever_you_manifest_dread_sees_the_card_put_into_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, test_dread_watcher())
        .card_in_hand(P0, test_sorcery("Test Dread", Effect::manifest_dread()))
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Dread").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    let bear = dread_choice(&s, &BEAR_CUB);
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(s.stack.len(), 1, "the trigger");
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// Rule 701.62b: it triggers even if all of it was impossible (an empty
/// library), and on another player's manifest dread only for "a player".
#[test]
fn manifest_dread_with_an_empty_library_still_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, test_dread_watcher())
        .card_in_hand(P0, test_sorcery("Test Dread", Effect::manifest_dread()))
        .build();
    let card = s.find_in_hand_named(P0, "Test Dread").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "the trigger, with nothing milled");
}

/// Rules 701.62a / 701.40a: "its controller manifests dread": that player
/// looks and chooses, and the permanent is theirs; "you" didn't manifest
/// dread.
#[test]
fn another_player_manifests_dread() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, test_dread_watcher())
        .card_in_hand(
            P0,
            test_sorcery(
                "Test Their Dread",
                Effect::manifest_dread_by(PlayerRef::EachOpponent),
            ),
        )
        .library(P1, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Their Dread").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("expected the choice");
    };
    assert_eq!(*player, P1);
    let bear = dread_choice(&s, &BEAR_CUB);
    let s = choose(&s, P1, vec![bear]);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(s.object(id).unwrap().controller, P1);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.stack.is_empty(), "P0 didn't manifest dread");
}

/// Rules 701.62a / 608.2c: "manifest dread X times, then put X +1/+1
/// counters on each of those creatures": every creature manifested this
/// way is "those creatures".
#[test]
fn manifest_dread_several_times_then_each_of_those_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(
            P0,
            test_sorcery(
                "Test Onslaught",
                Effect::seq(vec![
                    Effect::manifest_dread_times(Amount::Fixed(2)).named("manifested"),
                    Effect::PutCounters {
                        on: Objects::named("manifested"),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(2),
                    },
                ]),
            ),
        )
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND, FOREST, PLAINS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Onslaught").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    let bear = dread_choice(&s, &BEAR_CUB);
    let s = choose(&s, P0, vec![bear]);
    let island = dread_choice(&s, &ISLAND);
    let s = choose(&s, P0, vec![island]);
    let face_down: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().face_down)
        .collect();
    assert_eq!(face_down.len(), 2);
    for id in face_down {
        assert_eq!(s.power(id), Some(4), "both got the counters");
    }
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rules 400.7, 708.3: a face-down permanent that is blinked returns as a new
/// object, face up (nothing tells it to enter face down): a manifested-dread
/// Omniscience comes back as Omniscience, an enchantment, not a 2/2.
#[test]
fn a_blinked_face_down_permanent_returns_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, PLAINS])
        .card_in_hand(P0, test_sorcery("Test Dread", Effect::manifest_dread()))
        .hand(P0, &[CLOUDSHIFT])
        .library(P0, &[OMNISCIENCE, ISLAND, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Dread").unwrap();
    let forest = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&forest)).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    let omniscience = *looked
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id == Some(OMNISCIENCE))
        .unwrap();
    let s = choose(&s, P0, vec![omniscience]);
    let face_down = *s.battlefield.last().unwrap();
    assert!(s.object(face_down).unwrap().face_down);
    assert!(s.is_creature(face_down), "a face-down 2/2");
    assert!(!s.visible_to(face_down, P1));

    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(face_down)],
        Payment::tap(&plains),
    ));
    assert!(s.object(face_down).is_none(), "a new object (400.7)");
    let back = s
        .find_on_battlefield(P0, &OMNISCIENCE)
        .expect("Omniscience returned");
    let obj = s.object(back).unwrap();
    assert!(!obj.face_down, "it returns face up");
    assert!(obj.face_down_as.is_none());
    assert!(!s.is_creature(back), "an enchantment, not a 2/2");
    assert!(s.visible_to(back, P1), "public again");
}

/// Rule 701.58a: a cloaked card is a face-down 2/2 with ward {2}.
#[test]
fn a_cloaked_card_has_ward_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .card_in_hand(P0, test_sorcery("Test Cloak", Effect::cloak_top(1)))
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Cloak").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert_eq!(s.object(id).unwrap().face_down_as, Some(FaceDown::Cloak));
    assert_eq!(s.abilities_of(id), vec![Ability::ward("{2}", 0)]);
    // Ward triggers when an opponent targets it.
    let s = act(&s, GameAction::pass(P0));
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::tap(&mountains),
    );
    assert_eq!(s.stack.len(), 2, "ward's trigger on the Bolt");
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .all(|l| !l.contains("Bear Cub")),
        "708.5: the trigger's source isn't named"
    );
}

/// Rule 708.9: a face-down permanent that leaves the battlefield is
/// revealed: it's a face-up card in the graveyard.
#[test]
fn a_face_down_permanent_is_revealed_as_it_leaves_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P1, &[MOUNTAIN])
        .card_in_hand(P0, test_morph())
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let s = act(&s, GameAction::pass(P0));
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::tap(&mountains),
    );
    let s = resolve_top(&s);
    assert!(s.object(id).is_none());
    let dead = s.player(P0).graveyard[0];
    let o = s.object(dead).unwrap();
    assert!(!o.face_down && o.face_down_as.is_none());
    assert_eq!(o.card.name, "Test Morph");
    assert!(s.visible_to(dead, P1));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("is revealed: Test Morph"))
    );
    assert!(
        s.stack.is_empty(),
        "its dies trigger isn't printed; nothing"
    );
}

/// Rule 708.9: a face-down spell countered is revealed; rule 708.9: at the
/// end of the game every face-down permanent is.
#[test]
fn face_down_objects_are_revealed_at_the_end_of_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, test_morph())
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    assert!(!s.visible_to(id, P1));
    let s = act(&s, GameAction::Concede { player: P0 });
    assert!(s.is_finished());
    assert!(s.visible_to(id, P1));
}

/// Rules 707.2 / 708.2: a copy of a face-down permanent copies the
/// face-down characteristics, not the card.
#[test]
fn a_copy_of_a_face_down_permanent_is_a_nameless_two_two() {
    let copy = CardDefinition::sorcery(OracleId::new("test-copy"), "Test Copy", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
            tapped: false,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, test_morph())
        .card_in_hand(P0, copy)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let card = s.find_in_hand_named(P0, "Test Copy").unwrap();
    let last = *s.find_all_on_battlefield(P0, &FOREST).last().unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(id)],
        Payment::tap(&[last]),
    )
    .unwrap();
    let s = resolve_top(&s);
    let token = *s.battlefield.last().unwrap();
    assert_ne!(token, id);
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token);
    assert_eq!(c.name, "");
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
    assert!(c.abilities.is_empty(), "no morph, no triggers");
    assert!(
        !s.object(token).unwrap().face_down,
        "the copy itself is face up"
    );
    // It has words wherever players read what it is.
    let log = mtg_engine::queries::log_text(&s);
    assert!(
        log.contains(&format!("Player 1 creates a nameless token ({token})")),
        "{log:?}"
    );
    assert_eq!(
        mtg_engine::queries::board_view(&s)[&token.0].name,
        "a nameless permanent"
    );
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let bolt = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Object(token)],
        Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN)),
    );
    let s = resolve_top(&bolt.unwrap());
    let log = mtg_engine::queries::log_text(&s);
    assert!(
        log.last()
            .unwrap()
            .starts_with("a nameless permanent moves from the battlefield"),
        "{log:?}"
    );
}

/// Rules 201.2a / 708.2a: a face-down permanent has no name
/// (`Predicate::Nameless`, "creatures that don't have a name"); a face-up
/// one has its own.
#[test]
fn a_face_down_permanent_has_no_name() {
    let purge = test_sorcery(
        "Test Purge",
        Effect::Destroy(Objects::Matching(ObjectFilter::creature().nameless(true))),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, test_morph())
        .card_in_hand(P0, purge)
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let card = s.find_in_hand_named(P0, "Test Purge").unwrap();
    let last = *s.find_all_on_battlefield(P0, &FOREST).last().unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&[last])).unwrap());
    assert!(s.object(id).is_none(), "the nameless 2/2 is destroyed");
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Rules 702.168a / 406.3 / 701.58a: "Exile any number of face-up creatures
/// you control with disguise in a face-down pile, shuffle that pile, then
/// cloak them": only face-up creatures with a disguise ability may be
/// chosen (`Predicate::WithKeywordAbility`); they come back as cloaked 2/2s in a
/// random order (`Effect::ShufflePile`), and the opponent's view links none
/// of them to the creature it was.
#[test]
fn face_up_creatures_with_disguise_are_exiled_shuffled_and_cloaked() {
    let expose = test_sorcery(
        "Test Expose",
        Effect::Sequence(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::creature()
                    .you_control()
                    .face_down(false)
                    .with_keyword_ability(KeywordAbility::Disguise, true),
            )
            .named("chosen"),
            Effect::ExileFaceDown(Objects::named("chosen")).named("exiled"),
            Effect::ShufflePile(Objects::named("exiled")).named("put away"),
            Effect::cloak(Objects::named("put away")),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, test_disguise())
        .card_in_hand(P0, expose)
        .build();
    // A face-down one with disguise can't be chosen (it has only ward now).
    let (s, down) = cast_face_down(&s, "Test Disguise", AlternativeCost::Disguise);
    let s = Scenario::new()
        .permanent(P0, test_disguise())
        .permanent(P0, test_disguise())
        .add_to(&s);
    let ups: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.characteristics(*id).unwrap().name == "Test Disguise")
        .collect();
    assert_eq!(ups.len(), 2);
    let card = s.find_in_hand_named(P0, "Test Expose").unwrap();
    let last = *s.find_all_on_battlefield(P0, &FOREST).last().unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&[last])).unwrap());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![down]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, ups.clone());
    let cloaked: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().face_down_as == Some(FaceDown::Cloak))
        .collect();
    assert_eq!(cloaked.len(), 2);
    assert!(s.exile.is_empty());
    let view = s.view_for(P1);
    for id in &cloaked {
        let o = view.object(*id).unwrap();
        assert_eq!(o.previous_id, None, "nothing links it to what it was");
        assert!(!s.visible_to(*id, P1));
        assert!(s.visible_to(*id, P0));
    }
}

/// Rule 708.9: a face-down spell that leaves the stack other than by
/// resolving (countered) is revealed: a face-up card in the graveyard.
#[test]
fn a_countered_face_down_spell_is_revealed() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P1, &[ISLAND; 3])
        .card_in_hand(P0, test_morph())
        .hand(P1, &[CANCEL])
        .build();
    let card = s.find_in_hand_named(P0, "Test Morph").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        with_alternative(&forests, AlternativeCost::Morph),
    )
    .unwrap();
    let spell = spell_on_top(&s);
    let s = act(&s, GameAction::pass(P0));
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    let countered = s.player(P0).graveyard[0];
    let o = s.object(countered).unwrap();
    assert!(!o.face_down && o.card.name == "Test Morph");
    assert!(s.visible_to(countered, P1));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("is revealed: Test Morph"))
    );
}

/// Rules 708.2 / 708.2a: an effect that puts cards onto the battlefield face
/// down with stated characteristics (Tezzeret, Cruel Machinist's −7: "They're
/// 5/5 artifact creatures") makes them exactly that and nothing else; a
/// creature card among them can't be turned face up for its mana cost.
#[test]
fn face_down_with_stated_characteristics() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_CRUEL_MACHINIST])
        .counters(P0, &TEZZERET_CRUEL_MACHINIST, CounterKind::Loyalty, 4)
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let tezzeret = s
        .find_on_battlefield(P0, &TEZZERET_CRUEL_MACHINIST)
        .unwrap();
    let index = ability_index(&s, tezzeret, "−7");
    let s = resolve_top(&activate(&s, P0, tezzeret, index, vec![], Payment::default()).unwrap());
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand);
    assert!(s.player(P0).hand.is_empty());
    let down: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().face_down)
        .collect();
    assert_eq!(down.len(), 2);
    let artifact_creatures = ObjectFilter::creature().with_type(CardType::Artifact);
    for id in &down {
        assert_eq!((s.power(*id), s.toughness(*id)), (Some(5), Some(5)));
        assert!(
            s.objects_matching(&artifact_creatures, P0, None)
                .contains(id)
        );
        let c = s.characteristics(*id).unwrap();
        assert!(c.name.is_empty() && c.subtypes.is_empty() && c.mana_cost.is_none());
    }
    let bear = down
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .unwrap();
    assert!(turn_face_up(&s, bear, Payment::from_pool()).is_err());
}

/// Rules 110.2a / 708.2a: "put it onto the battlefield face down under its
/// owner's control": a face-down 2/2 its owner controls, not the effect's
/// controller (`PutOntoBattlefieldFaceDown::under`).
#[test]
fn a_card_put_onto_the_battlefield_face_down_under_its_owners_control() {
    let raise = CardDefinition::sorcery(OracleId::new("test-raise"), "Test Raise", "{G}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::PutOntoBattlefieldFaceDown {
            what: Objects::Target(0),
            face_down: FaceDown::Stated {
                power: 2,
                toughness: 2,
                artifact: false,
                subtype: None,
            },
            under: Some(PlayerRef::OwnerOfTarget(0)),
            tapped: false,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, raise)
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Raise").unwrap();
    let cub = s.player(P1).graveyard[0];
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(cub)],
            Payment::tap(&forests),
        )
        .unwrap(),
    );
    let id = *s.battlefield.last().unwrap();
    let o = s.object(id).unwrap();
    assert!(o.face_down);
    assert_eq!(o.controller, P1);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(s.abilities_of(id).is_empty(), "no ward (708.2a)");
}

/// Rules 406.3 / 607.2a: "exile the top card of your library face down"
/// with the source (`Effect::ExileFaceDownWithSource`): nobody, its owner
/// included, sees it; the source's linked ability finds "the cards exiled
/// with" it, also when the source was sacrificed to activate it (603.10a
/// looks back).
#[test]
fn cards_exiled_face_down_with_the_source_are_hidden_and_linked() {
    let dots = CardDefinition::enchantment(OracleId::new("test-dots"), "Test Dots", "{R}")
        .with_ability(
            Ability::activated(
                vec![],
                vec![],
                Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("Exile the top card of your library face down."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::ReturnToHand(Objects::ExiledWithThis),
            )
            .with_text("Sacrifice this enchantment: Put all cards exiled with this enchantment into their owners' hands."),
        );
    let s = Scenario::new()
        .permanent(P0, dots)
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let src = s.find_on_battlefield_named(P0, "Test Dots").unwrap();
    let s = resolve_top(&activate(&s, P0, src, 0, vec![], Payment::default()).unwrap());
    let s = resolve_top(&activate(&s, P0, src, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.exile.len(), 2);
    for id in &s.exile {
        let o = s.object(*id).unwrap();
        assert!(o.face_down);
        assert!(!s.visible_to(*id, P0), "you can't look at it");
        assert!(!s.visible_to(*id, P1));
    }
    assert_eq!(s.object(src).unwrap().exiled_with.len(), 2);
    let s = resolve_top(&activate(&s, P0, src, 1, vec![], Payment::default()).unwrap());
    assert!(s.exile.is_empty());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Rule 708.8: an effect turns a face-down permanent face up without any
/// cost: "when this is turned face up" triggers, its enters ability
/// doesn't (it doesn't enter again).
#[test]
fn an_effect_turns_a_face_down_permanent_face_up_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, test_morph())
        .card_in_hand(
            P0,
            test_sorcery(
                "Test Unveil",
                Effect::TurnFaceUp(Objects::Matching(ObjectFilter::permanent().face_down(true))),
            ),
        )
        .library(P0, &[ISLAND; 3])
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let card = s.find_in_hand_named(P0, "Test Unveil").unwrap();
    let forest = *s
        .find_all_on_battlefield(P0, &FOREST)
        .iter()
        .find(|f| !s.object(**f).unwrap().tapped)
        .unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&[forest])).unwrap();
    let s = resolve_top(&s);
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!(s.power(id), Some(5));
    assert_eq!(s.stack.len(), 1, "its turned-face-up trigger only");
    let life = s.player(P0).life;
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert_eq!(s.player(P0).life, life);
}

/// Rules 708.7 / 101.2: "it can't be turned face up" stops the special
/// action, whatever the cost, and an effect turning it face up.
#[test]
fn a_permanent_that_cant_be_turned_face_up_stays_face_down() {
    let lock = CardDefinition::enchantment(OracleId::new("test-lock"), "Test Lock", "{U}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().face_down(true),
            restriction: Restriction::CantBeTurnedFaceUp,
        }));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .permanent(P1, lock)
        .card_in_hand(P0, test_morph())
        .card_in_hand(
            P0,
            test_sorcery(
                "Test Unveil",
                Effect::TurnFaceUp(Objects::Matching(ObjectFilter::permanent().face_down(true))),
            ),
        )
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let untapped: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .collect();
    assert!(
        turn_face_up(
            &s,
            id,
            with_alternative(&untapped[..2], AlternativeCost::Morph)
        )
        .is_err()
    );
    let card = s.find_in_hand_named(P0, "Test Unveil").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&untapped[..1])).unwrap();
    let s = resolve_top(&s);
    assert!(s.object(id).unwrap().face_down);
    assert!(s.stack.is_empty());
}

/// Rule 701.40g: a manifested instant or sorcery card an effect would turn
/// face up is revealed and stays face down; a creature card turns up.
#[test]
fn a_manifested_instant_stays_face_down_when_an_effect_would_turn_it_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .card_in_hand(P0, test_sorcery("Test Manifest", Effect::manifest_top(2)))
        .card_in_hand(
            P0,
            test_sorcery(
                "Test Unveil",
                Effect::TurnFaceUp(Objects::Matching(ObjectFilter::permanent().face_down(true))),
            ),
        )
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&forests[..1])).unwrap());
    let card = s.find_in_hand_named(P0, "Test Unveil").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&forests[1..])).unwrap());
    let by_card = |id: &OracleId| {
        *s.battlefield
            .iter()
            .find(|o| s.object(**o).unwrap().card.oracle_id.as_ref() == Some(id))
            .unwrap()
    };
    assert!(!s.object(by_card(&BEAR_CUB)).unwrap().face_down);
    assert!(s.object(by_card(&LIGHTNING_BOLT)).unwrap().face_down);
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "a face-down creature is revealed and stays face down: Lightning Bolt")
    );
}

/// Rule 708.12: "if it's a creature card" about a face-down permanent asks
/// about its card, ignoring the face-down characteristics.
#[test]
fn a_face_down_permanents_card_type_is_its_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, test_sorcery("Test Manifest", Effect::manifest_top(2)))
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    let creature_card =
        ObjectFilter::permanent().with(Predicate::TypeFaceUp(vec![CardType::Creature]));
    let face_down: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().face_down)
        .collect();
    assert_eq!(face_down.len(), 2);
    let matching: Vec<ObjectId> = s.objects_matching(&creature_card, P0, None);
    let bear = face_down
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(BEAR_CUB))
        .unwrap();
    assert!(matching.contains(&bear));
    assert_eq!(
        matching.iter().filter(|id| face_down.contains(id)).count(),
        1,
        "the manifested Bolt is a 2/2 creature but not a creature card"
    );
}

/// An exception to rule 708.5: "you may look at face-down creatures your
/// opponents control any time".
#[test]
fn a_player_may_look_at_face_down_creatures_an_effect_lets_them() {
    let eye = CardDefinition::artifact(OracleId::new("test-eye"), "Test Eye", "{1}").with_ability(
        Ability::Static(StaticAbility::MayLookAt(
            ObjectFilter::creature().face_down(true).opponent_controls(),
        )),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, test_morph())
        .build();
    let (s, id) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    assert!(!s.visible_to(id, P1));
    let s = Scenario::new().permanent(P1, eye).add_to(&s);
    assert!(s.visible_to(id, P1));
}

/// Rules 603.6a / 708.3: whether a permanent entered face down is part of
/// the entering, even after it's turned face up.
#[test]
fn a_permanent_that_entered_face_down_is_remembered_as_such() {
    let entered_face_down = Condition::Happened {
        event: EventFilter::new(EventKind::Entered)
            .object(ObjectFilter::permanent().you_control())
            .with(EventPredicate::EnteredFaceDown),
        window: Window::ThisTurn,
    };
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, test_morph())
        .card_in_hand(
            P0,
            test_sorcery(
                "Test Unveil",
                Effect::seq(vec![
                    Effect::TurnFaceUp(Objects::Matching(
                        ObjectFilter::permanent().face_down(true),
                    )),
                    Effect::when(entered_face_down, Effect::gain_life(5)),
                ]),
            ),
        )
        .library(P0, &[ISLAND; 3])
        .build();
    let (s, _) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let card = s.find_in_hand_named(P0, "Test Unveil").unwrap();
    let forest = *s
        .find_all_on_battlefield(P0, &FOREST)
        .iter()
        .find(|f| !s.object(**f).unwrap().tapped)
        .unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&[forest])).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
}

/// Rules 708.2 / 202.3 / 105.2c: an amount that reads a face-down spell's
/// colors reads its characteristics (colorless), not the printed card:
/// Ramos puts no counter on itself for a spell cast face down.
#[test]
fn a_face_down_spell_has_no_colors_to_count() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P0, &[RAMOS_DRAGON_ENGINE])
        .card_in_hand(P0, test_morph())
        .build();
    let ramos = s.find_on_battlefield(P0, &RAMOS_DRAGON_ENGINE).unwrap();
    let card = s.find_in_hand_named(P0, "Test Morph").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        with_alternative(&forests, AlternativeCost::Morph),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the spell and Ramos's trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(ramos)
            .unwrap()
            .counter(&mtg_engine::object::CounterKind::PlusOnePlusOne),
        0
    );
}

/// Rules 708.2 / 202.3: a face-down permanent's mana value is 0 (it has no
/// mana cost), whatever the card's is.
#[test]
fn a_face_down_permanents_mana_value_is_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, test_morph())
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("test-weigh"), "Test Weigh", "{G}").spell(
                vec![TargetSpec::creature()],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ),
        )
        .build();
    let (s, morph) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let card = s.find_in_hand_named(P0, "Test Weigh").unwrap();
    let forest = *s
        .find_all_on_battlefield(P0, &FOREST)
        .iter()
        .find(|f| !s.object(**f).unwrap().tapped)
        .unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(morph)],
        Payment::tap(&[forest]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 708.2 / 105.2c: Dragonfire Blade's equip ability costs {1} less
/// for each color of the creature it targets: a face-down creature is
/// colorless, so the full {4}.
#[test]
fn an_equip_reduction_by_colors_counts_none_for_a_face_down_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 7])
        .battlefield(P0, &[DRAGONFIRE_BLADE])
        .card_in_hand(P0, test_morph())
        .build();
    let (s, morph) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let blade = s.find_on_battlefield(P0, &DRAGONFIRE_BLADE).unwrap();
    let untapped: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .collect();
    assert_eq!(untapped.len(), 4);
    let equip = s
        .abilities_of(blade)
        .iter()
        .position(|a| matches!(a, Ability::EquipCostsLess { .. }))
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            blade,
            equip,
            vec![Target::Object(morph)],
            Payment::tap(&untapped[..3]),
        )
        .is_err(),
        "three mana doesn't pay {{4}}"
    );
    assert!(
        activate(
            &s,
            P0,
            blade,
            equip,
            vec![Target::Object(morph)],
            Payment::tap(&untapped),
        )
        .is_ok()
    );
}

/// Rules 700.5a / 708.2: devotion counts the mana costs after copy effects
/// (layer 1), so a face-down permanent adds nothing.
#[test]
fn a_face_down_permanent_adds_no_devotion() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .card_in_hand(P0, test_morph())
        .card_in_hand(
            P0,
            test_sorcery(
                "Test Devotion",
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Devotion(vec![mtg_engine::mana::Color::Green]),
                },
            ),
        )
        .build();
    let (s, _) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let card = s.find_in_hand_named(P0, "Test Devotion").unwrap();
    let forest = *s
        .find_all_on_battlefield(P0, &FOREST)
        .iter()
        .find(|f| !s.object(**f).unwrap().tapped)
        .unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&[forest])).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 601.3e / 708.4: cast face down from exile, a card is a face-down
/// creature spell, and that's what a restriction on casting judges:
/// Soulless Jailer ("noncreature spells") doesn't stop it.
#[test]
fn a_cast_restriction_judges_a_face_down_spell_by_its_face_down_characteristics() {
    let reach = CardDefinition::enchantment(OracleId::new("test-reach-fd"), "Test Reach", "{0}")
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_exile().you_own(),
        )));
    let s = Scenario::new()
        .permanent(P0, reach)
        .battlefield(P1, &[SOULLESS_JAILER])
        .battlefield(P0, &[FOREST; 3])
        .card_in_exile(P0, test_morph())
        .build();
    let card = s.exile[0];
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        with_alternative(&forests, AlternativeCost::Morph),
    )
    .unwrap();
    assert!(s.object(spell_on_top(&s)).unwrap().face_down);
}

/// Rules 406.3 / 406.3a: a card exiled face down is seen only by a player
/// allowed to look at it: having it in one's hand isn't being instructed to
/// look at it ("exile your hand face down": nobody may look), and "you may
/// look at that card for as long as it remains exiled" lets its controller
/// look at one they never saw.
#[test]
fn cards_exiled_face_down_and_who_may_look_at_them() {
    let exiler = CardDefinition::artifact(OracleId::new("test-exiler"), "Exiler", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::seq(vec![
                Effect::ExileFaceDown(Objects::Matching(
                    ObjectFilter::card_in_hand().you_control(),
                )),
                Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayLookWhileExiled {
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                },
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            ]),
        ));
    let s = Scenario::new()
        .permanent(P0, exiler)
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let id = s.find_on_battlefield_named(P0, "Exiler").unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    let exiled = |name: &str| {
        s.objects
            .values()
            .find(|o| o.zone == Zone::Exile && o.card.name == name)
            .unwrap()
            .id
    };
    let (bears, giant, angel) = (
        exiled("Grizzly Bears"),
        exiled("Hill Giant"),
        exiled("Serra Angel"),
    );
    assert!(!s.visible_to(bears, P0), "only in hand, never looked at");
    assert!(s.visible_to(giant, P0), "may look while exiled");
    assert!(!s.visible_to(angel, P0), "never seen");
    for id in [bears, giant, angel] {
        assert!(!s.visible_to(id, P1));
    }
}

/// Rules 708.2a-b, 613.7f, 702.37e: "{1}{G}: Turn this enchantment face
/// down" makes it a 2/2 face-down creature with no name or text and a new
/// timestamp; without a morph cost it can't be turned face up. A morph
/// creature turned face down can be turned face up for its morph cost.
#[test]
fn rule_708_2a_a_permanent_turned_face_down_by_an_effect() {
    let aether = CardDefinition::enchantment(OracleId::new("test-aether"), "Test Aether", "{G}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}{G}").unwrap())],
                vec![],
                Effect::TurnFaceDown(Objects::This),
            )
            .with_text("{1}{G}: Turn this enchantment face down."),
        );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .permanent(P0, aether)
        .permanent(P0, test_morph())
        .card_in_hand(
            P0,
            test_sorcery(
                "Hide",
                Effect::TurnFaceDown(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let aether = s.find_on_battlefield_named(P0, "Test Aether").unwrap();
    let morph = s.find_on_battlefield_named(P0, "Test Morph").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let timestamp = s.object(aether).unwrap().timestamp;
    let s = resolve_top(&activate(&s, P0, aether, 0, vec![], Payment::tap(&forests[..2])).unwrap());
    let o = s.object(aether).unwrap();
    assert!(o.face_down);
    assert!(o.timestamp > timestamp, "613.7f: a new timestamp");
    let c = s.characteristics(aether).unwrap();
    assert!(c.has_type(CardType::Creature) && !c.has_type(CardType::Enchantment));
    assert_eq!((s.power(aether), s.toughness(aether)), (Some(2), Some(2)));
    assert!(c.name.is_empty());
    assert!(
        turn_face_up(&s, aether, Payment::tap(&forests[2..3])).is_err(),
        "no morph cost"
    );
    // The morph creature (and the already face-down one, unaffected).
    let card = s.find_in_hand_named(P0, "Hide").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&forests[2..3])).unwrap());
    assert!(s.object(morph).unwrap().face_down);
    assert_eq!(s.power(morph), Some(2));
    let s = turn_face_up(
        &s,
        morph,
        with_alternative(&forests[3..5], AlternativeCost::Morph),
    )
    .unwrap();
    assert_eq!(s.power(morph), Some(5));
}

/// Rules 106.6, 702.37e, 116.2b: mana spendable only to "pay a morph cost"
/// pays a morph cost, not a disguise cost (both turn a permanent face up).
#[test]
fn rule_106_6_mana_only_for_a_morph_cost() {
    let deceiver = CardDefinition::creature(
        OracleId::new("test-deceiver"),
        "Test Deceiver",
        "{1}{U}",
        &["Snake"],
        0,
        4,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
                mana: mtg_engine::effect::ManaProduce::Fixed(vec![ManaType::Colorless]),
                restriction: Some(mtg_engine::mana::ManaRestriction {
                    special_actions: vec![
                        mtg_engine::mana::SpecialActionKind::MorphCost,
                        mtg_engine::mana::SpecialActionKind::ManifestedManaCost,
                    ],
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
    }));
    let disguised = CardDefinition::creature(
        OracleId::new("test-disguise-two"),
        "Test Disguise Two",
        "{2}{G}",
        &["Elf"],
        3,
        3,
    )
    .with_ability(Ability::disguise("{1}{G}"));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 8])
        .permanent(P0, deceiver)
        .card_in_hand(P0, test_morph())
        .card_in_hand(P0, disguised)
        .build();
    let (s, morph) = cast_face_down(&s, "Test Morph", AlternativeCost::Morph);
    let (s, disguise) = cast_face_down(&s, "Test Disguise Two", AlternativeCost::Disguise);
    let deceiver = s.find_on_battlefield_named(P0, "Test Deceiver").unwrap();
    let forest = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .find(|f| !s.object(*f).unwrap().tapped)
        .unwrap();
    let pay = |alternative| Payment {
        alternative: Some(alternative),
        ..Payment::tap(&[deceiver, forest])
    };
    assert!(
        turn_face_up(&s, disguise, pay(AlternativeCost::Disguise)).is_err(),
        "not a morph cost"
    );
    let s = turn_face_up(&s, morph, pay(AlternativeCost::Morph)).unwrap();
    assert!(!s.object(morph).unwrap().face_down);
}

/// Rules 702.37a, 702.37e, 701.20a: "Morph—Reveal a green card in your
/// hand": turned face up by naming a green card in hand to reveal (it stays
/// there); not without one, nor with a card that doesn't match.
#[test]
fn rule_702_37e_a_morph_cost_that_reveals_a_card() {
    let charger = CardDefinition::creature(
        OracleId::new("test-charger"),
        "Test Charger",
        "{1}{G}",
        &["Horse"],
        3,
        1,
    )
    .with_ability(Ability::morph_reveal(
        ObjectFilter::card_in_hand().color(Color::Green),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, charger)
        .hand(P0, &[GIANT_GROWTH, LIGHTNING_BOLT])
        .build();
    let (s, id) = cast_face_down(&s, "Test Charger", AlternativeCost::Morph);
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let ways = queries::face_up_options(&s, P0);
    assert_eq!(ways.len(), 1);
    assert_eq!(ways[0].reveal_candidates, vec![growth]);
    assert_eq!(ways[0].costs[0].candidates, vec![growth]);
    assert!(ways[0].payable);
    let reveal = |card| Payment {
        alternative: Some(AlternativeCost::Morph),
        additional: vec![AdditionalCost::Reveal(card)],
        ..Payment::default()
    };
    assert!(
        turn_face_up(&s, id, with_alternative(&[], AlternativeCost::Morph)).is_err(),
        "a card must be revealed"
    );
    assert!(turn_face_up(&s, id, reveal(bolt)).is_err(), "not green");
    let s = turn_face_up(&s, id, reveal(growth)).unwrap();
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!(s.power(id), Some(3));
    assert!(
        s.find_in_hand(P0, &GIANT_GROWTH).is_some(),
        "it stays in hand"
    );
}

/// Rules 702.37a, 702.37e, 118.3: "Morph—Discard a card": a morph cost of
/// other costs than mana is paid like an activated ability's, each part
/// named in the payment; the face-up option lists the choice it asks for.
#[test]
fn rule_702_37e_a_morph_cost_that_isnt_mana() {
    let raider = CardDefinition::creature(
        OracleId::new("test-raider"),
        "Test Raider",
        "{3}{B}{B}",
        &["Warrior"],
        5,
        5,
    )
    .with_ability(Ability::morph_with(vec![Cost::DiscardCard]));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, raider)
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let (s, id) = cast_face_down(&s, "Test Raider", AlternativeCost::Morph);
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let ways = queries::face_up_options(&s, P0);
    assert_eq!(ways.len(), 1);
    assert_eq!(ways[0].costs.len(), 1);
    assert_eq!(ways[0].costs[0].candidates, vec![growth]);
    assert!(!ways[0].label.is_empty());
    assert!(
        turn_face_up(&s, id, with_alternative(&[], AlternativeCost::Morph)).is_err(),
        "a card must be discarded"
    );
    let s = turn_face_up(
        &s,
        id,
        Payment {
            alternative: Some(AlternativeCost::Morph),
            additional: vec![AdditionalCost::Discard(growth)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!(s.power(id), Some(5));
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
}

/// Rules 702.37e / 118.3: "Morph—Sacrifice two [permanents]" says how many,
/// and is payable only with that many to sacrifice.
#[test]
fn rule_118_3_a_morph_cost_there_isnt_enough_for() {
    let volcanist = || {
        CardDefinition::creature(
            OracleId::new("test-volcanist"),
            "Test Volcanist",
            "{3}{R}",
            &["Goblin"],
            3,
            1,
        )
        .with_ability(Ability::morph_with(vec![Cost::sacrifice_permanents(
            ObjectFilter::permanent().subtype("Mountain"),
            2,
            vec![],
        )]))
    };
    for (mountains, payable) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST; 3])
            .battlefield(P0, &vec![MOUNTAIN; mountains])
            .card_in_hand(P0, volcanist())
            .build();
        let (s, _) = cast_face_down(&s, "Test Volcanist", AlternativeCost::Morph);
        let way = queries::face_up_options(&s, P0).remove(0);
        assert_eq!(way.payable, payable, "{mountains} Mountains");
        assert_eq!(way.label, "Turn face up: morph—Sacrifice 2 Mountains");
    }
}

/// A */* with "As this creature enters or is turned face up, it becomes
/// your choice of 5/1 or 1/5", morph {0}, and "When this creature is
/// turned face up, you gain 1 life."
fn test_aquamorph() -> CardDefinition {
    let pt = |p: i32, t: i32| mtg_engine::effect::CharacteristicChanges {
        set_base_pt: Some((p, t)),
        ..Default::default()
    };
    CardDefinition::creature(
        OracleId::new("test-aquamorph"),
        "Test Aquamorph",
        "{2}{U}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::AsEntersBecomes {
            options: vec![pt(5, 1), pt(1, 5)],
            by_coin_flip: false,
        }
        .or_as_turned_face_up(),
    ))
    .with_ability(Ability::morph("{0}"))
    .with_ability(
        Ability::triggered(Trigger::turned_face_up(), vec![], Effect::gain_life(1))
            .with_text("When this creature is turned face up, you gain 1 life."),
    )
}

/// Rule 708.11: "as this creature enters or is turned face up, it becomes
/// your choice of 5/1 or 1/5": turned face up, the choice is made while
/// it's being turned (before state-based actions see a 0/0, and before
/// its "when turned face up" ability triggers); turned face down and up
/// again, it's made again.
#[test]
fn rule_708_11_a_choice_made_as_it_is_turned_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, test_aquamorph())
        .card_in_hand(P0, test_flip())
        .build();
    let (s, id) = cast_face_down(&s, "Test Aquamorph", AlternativeCost::Morph);
    let s = turn_face_up(&s, id, with_alternative(&[], AlternativeCost::Morph)).unwrap();
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::Becomes { options: 2 },
            ..
        })
    ));
    assert!(s.stack.is_empty(), "nothing has triggered yet");
    assert_prompt_readable("becomes as turned face up", &s);
    let s = option(&s, P0, 1);
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(5)));
    assert_eq!(s.stack.len(), 1, "then it's turned face up: the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    // Turned face down and face up again: chosen again.
    let flip = s.find_in_hand_named(P0, "Test Flip").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, flip, vec![Target::Object(id)], Payment::default()).unwrap(),
    );
    assert!(s.object(id).unwrap().face_down);
    let s = turn_face_up(&s, id, with_alternative(&[], AlternativeCost::Morph)).unwrap();
    assert!(matches!(s.pending, Some(Decision::EnterChoice { .. })));
    let s = option(&s, P0, 0);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(1)));
}

/// A free instant: "Turn target creature face down."
fn test_flip() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-flip"), "Test Flip", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::TurnFaceDown(Objects::Target(0)),
    )
}

/// A 1/1 with "As this creature enters or is turned face up, you may
/// choose another creature on the battlefield. If you do, until this
/// creature is turned face down, it becomes a copy of that creature,
/// except it has 'At the beginning of your upkeep, you may turn this
/// creature face down.'" and morph {0}.
fn test_shifter() -> CardDefinition {
    let flip_down = Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::TurnFaceDown(Objects::This)),
        },
    )
    .with_text("At the beginning of your upkeep, you may turn this creature face down.");
    CardDefinition::creature(
        OracleId::new("test-shifter"),
        "Test Shifter",
        "{3}{U}{U}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_ability(Ability::Static(
        StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature().other(),
            except: CopyExceptions {
                add_abilities: vec![flip_down],
                until_turned_face_down: true,
                ..Default::default()
            },
            then: None,
        }
        .or_as_turned_face_up(),
    ))
    .with_ability(Ability::morph("{0}"))
}

/// Rules 708.11 / 707.9a / 611.2b: "as this creature enters or is turned
/// face up, you may choose another creature. If you do, until this
/// creature is turned face down, it becomes a copy of that creature,
/// except it has [ability]": chosen as it's turned face up; turned face
/// down (by the ability it gained), the copy ends and its own morph cost
/// turns it face up again, with the choice made again.
#[test]
fn rule_708_11_a_copy_until_it_is_turned_face_down() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, test_shifter())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let (s, id) = cast_face_down(&s, "Test Shifter", AlternativeCost::Morph);
    let s = turn_face_up(&s, id, with_alternative(&[], AlternativeCost::Morph)).unwrap();
    let Some(Decision::EnterAsCopy { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(candidates, vec![bear]);
    assert_prompt_readable("copy as turned face up", &s);
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(s.object(id).unwrap().card.name, "Bear Cub");
    assert_eq!(s.power(id), Some(2));
    // The next upkeep: turn it face down; the copy ends.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let o = s.object(id).unwrap();
    assert!(o.face_down);
    assert_eq!(o.card.name, "Test Shifter", "the copy ended");
    // Its own morph cost turns it face up; choosing nothing, it's itself.
    let s = advance_until(&s, |s| s.priority == Some(P0) && s.stack.is_empty());
    let s = turn_face_up(&s, id, with_alternative(&[], AlternativeCost::Morph)).unwrap();
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.object(id).unwrap().card.name, "Test Shifter");
    assert_eq!(s.power(id), Some(1));
}

/// Rules 406.3 / 406.3a: "turn the exiled card face up": a card exiled
/// face down (no characteristics) is turned face up in exile, the same
/// object, a creature card again.
#[test]
fn rule_406_3_an_exiled_face_down_card_turned_face_up() {
    let spell = CardDefinition::sorcery(OracleId::new("test-unveil"), "Test Unveil", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ExileFaceDown(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            Effect::TurnFaceUp(Objects::named("exiled")),
        ]),
    );
    let s = Scenario::new()
        .library(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Unveil").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let exiled = s.objects_matching(
        &ObjectFilter::card_in_exile().with_type(CardType::Creature),
        P0,
        None,
    );
    assert_eq!(exiled.len(), 1);
    assert!(!s.object(exiled[0]).unwrap().face_down);
}

/// Rule 406.3: "turn all cards exiled with this creature face up" (Grimoire
/// Thief): cards exiled face down become face up where they are, the same
/// objects, and the source's link to them survives its sacrifice as the
/// ability's cost (603.10a looks back); "counter all spells with those
/// names" (201.2) then finds them by name, whoever controls the spells.
#[test]
fn exiled_face_down_cards_turned_face_up_by_an_effect() {
    let thief = CardDefinition::creature(
        OracleId::new("test-thief"),
        "Test Thief",
        "{0}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![],
            vec![TargetSpec::opponent()],
            Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::Fixed(2)),
            }),
        )
        .with_text("exile"),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::TurnFaceUp(Objects::ExiledWithThis).named("turned"),
                Effect::counter_all(
                    Some(ObjectFilter::spell().shares(
                        SharedQuality::Name,
                        ObjectFilter::in_zone(FilterZone::Exile).among(Objects::named("turned")),
                    )),
                    None,
                ),
            ]),
        )
        .with_text("sacrifice"),
    );
    let s = Scenario::new()
        .permanent(P0, thief)
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .library(P1, &[LIGHTNING_BOLT, FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let thief = s.find_on_battlefield_named(P0, "Test Thief").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            thief,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 1);
    let exiled: Vec<ObjectId> = s.exile.clone();
    assert_eq!(exiled.len(), 2);
    assert!(exiled.iter().all(|id| s.object(*id).unwrap().face_down));
    // Two spells on the stack: a Bolt and a Shock.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&activate(&s, P0, thief, 1, vec![], Payment::default()).unwrap());
    for id in &exiled {
        let card = s.object(*id).expect("the same objects, still in exile");
        assert!(!card.face_down);
    }
    // The Bolt was countered; the Shock is still on the stack.
    assert_eq!(s.stack.len(), 1);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Rules 118.7 / 702.37e: "all morph costs cost {2} more", for each
/// permanent that says so, whatever the cost.
#[test]
fn rule_702_37e_morph_costs_can_cost_more() {
    let tax = || {
        CardDefinition::enchantment(OracleId::new("morph-tax"), "Morph Tax", "{1}")
            .with_ability(Ability::Static(StaticAbility::MorphCostIncrease(2)))
    };
    let morph = CardDefinition::creature(OracleId::new("mo"), "Mo", "{5}", &["Bird"], 3, 3)
        .with_ability(Ability::morph("{U}"));
    let s = Scenario::new()
        .permanent(P1, tax())
        .permanent(P0, tax())
        .card_in_hand(P0, morph)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.player(P0).hand[0];
    let payment = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    let id = *s.permanents_controlled_by(P0).last().unwrap();
    let costs = mechanics::face_down::face_up_costs(&s, P0, id);
    assert_eq!(costs[0].cost.to_string(), "{4}{U}");
}

/// Rules 712.13 / 713.7: an effect can't turn a double-faced permanent or a
/// meld card face down.
#[test]
fn rule_712_13_double_faced_permanents_cant_be_turned_face_down() {
    let creature =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{1}", &["Human"], 3, 3);
    let double = creature("Day").with_back_face(creature("Night"));
    let meld = creature("Half").melds_with(OracleId::new("other"), OracleId::new("whole"));
    for card in [double, meld] {
        let name = card.name.clone();
        let s = Scenario::new()
            .permanent(P0, card)
            .card_in_hand(P0, test_flip())
            .build();
        let id = s.find_on_battlefield_named(P0, &name).unwrap();
        let spell = s.player(P0).hand[0];
        let s = resolve_top(
            &cast_from(&s, P0, spell, vec![Target::Object(id)], Payment::default()).unwrap(),
        );
        assert!(!s.object(id).unwrap().face_down, "{name}");
        assert_eq!(s.power(id), Some(3));
    }
}

/// Rule 702.26f: only "for as long as" durations end as the permanent they
/// track phases out: "until this creature is turned face down" doesn't.
#[test]
fn rule_702_26f_a_copy_until_turned_face_down_outlasts_phasing() {
    let away = CardDefinition::instant(OracleId::new("away"), "Away", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::phase_out(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, test_shifter())
        .card_in_hand(P0, away)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let (s, id) = cast_face_down(&s, "Test Shifter", AlternativeCost::Morph);
    let s = turn_face_up(&s, id, with_alternative(&[], AlternativeCost::Morph)).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let spell = s.player(P0).hand[0];
    let s = resolve_top(
        &cast_from(&s, P0, spell, vec![Target::Object(id)], Payment::default()).unwrap(),
    );
    assert!(s.object(id).unwrap().phased_out.is_some());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(id).unwrap().phased_out.is_none());
    assert_eq!(s.object(id).unwrap().card.name, "Bear Cub");
    // It gained "you may turn this creature face down".
    let s = option(&resolve_top(&s), P0, 1);
    let o = s.object(id).unwrap();
    assert!(o.face_down);
    assert_eq!(o.card.name, "Test Shifter", "the copy ended");
}

/// Rule 708.4: "you may cast that card face down": which cards their mana
/// cost and the mana spent on {X} allow, by amount and types (a Phyrexian
/// symbol wants its color), and the creature turns face up only as it acts.
#[test]
fn rule_708_4_a_card_cast_face_down_by_an_effect_turns_up_as_it_acts() {
    let mask = CardDefinition::artifact(OracleId::new("test-mask"), "Mask", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
            vec![],
            Effect::may_cast(
                Objects::Matching(
                    ObjectFilter::card_in_hand()
                        .you_own()
                        .with(Predicate::ManaCostPayableByManaSpentOnX),
                ),
                true,
            )
            .cast_face_down(),
        ),
    );
    let hidden = |cost: &str| {
        CardDefinition::creature(
            OracleId::new("test-hidden"),
            "Hidden",
            cost,
            &["Bear"],
            3,
            4,
        )
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::gain_life(3),
        ))
    };
    let offered = |cost: &str| {
        let s = Scenario::new()
            .permanent(P0, mask.clone())
            .card_in_hand(P0, hidden(cost))
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let source = s.find_on_battlefield_named(P0, "Mask").unwrap();
        let action = GameAction::activate(P0, source, 0).x(2).build();
        resolve_top(&apply(&s, action, &ApplyFlags::NONE).unwrap())
    };
    for (cost, castable) in [
        ("{1}{G}", true),
        ("{0}", true),
        ("{G/W}{R/P}", true),
        ("{G}{G}", false),
        ("{W/P}", false),
        ("{S}", false),
        ("{3}", false),
    ] {
        assert_eq!(offered(cost).pending.is_some(), castable, "{cost}");
    }
    let s = offered("{1}{G}");
    let card = s.find_in_hand_named(P0, "Hidden").unwrap();
    let action = queries::casting::cast_action(&s, card, false, None).unwrap();
    let s = apply(&s, action, &ApplyFlags::NONE).unwrap();
    assert!(s.object(s.stack[0].source_object()).unwrap().face_down);
    let s = resolve_top(&s);
    let id = s.permanents().find(|o| o.face_down).unwrap().id;
    assert_eq!(s.player(P0).life, 20);
    // Rule 708.7: nothing it has turns it face up for a cost.
    assert!(mtg_engine::mechanics::face_down::face_up_costs(&s, P0, id).is_empty());
    let mut s = s;
    s.object_mut(id).unwrap().summoning_sick = false;
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[id], P1);
    // Rule 508.1f: attacking taps it.
    assert!(!s.object(id).unwrap().face_down);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 708.2 / 708.2a / 708.3 / 305.6: "return it to the battlefield face
/// down ... It's a Forest land. (It has no other types or abilities.)": it
/// enters as that land, so nothing sees a creature enter; its only ability
/// is the Forest's mana ability; 702.37e / 708.8: a morph cost still turns
/// it up, and then it's its card again.
#[test]
fn rule_708_2_a_card_put_onto_the_battlefield_face_down_as_a_forest_land() {
    let garden = CardDefinition::sorcery(OracleId::new("test-garden"), "Test Garden", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::PutOntoBattlefieldFaceDown {
            what: Objects::Target(0),
            face_down: FaceDown::Land {
                land_type: mtg_engine::subtypes::BasicLandType::Forest,
            },
            under: Some(PlayerRef::OwnerOfTarget(0)),
            tapped: false,
        },
    );
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature enters, you gain 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, garden)
        .card_in_graveyard(P0, test_morph())
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Garden").unwrap();
    let morph = s.player(P0).graveyard[0];
    let targets = vec![Target::Object(morph)];
    let s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
    assert!(
        s.stack.is_empty() && s.pending_triggers.is_empty(),
        "no creature entered"
    );
    let id = *s.battlefield.last().unwrap();
    let c = s.characteristics(id).unwrap();
    assert_eq!(
        (c.types.as_slice(), c.name.as_str()),
        (&[CardType::Land][..], "")
    );
    assert_eq!(c.subtypes, ["Forest"]);
    assert!(c.colors.is_empty() && c.mana_cost.is_none() && c.power.is_none());
    assert_eq!(s.ability_list(id).len(), 1, "{{T}}: Add {{G}}");
    let shown = queries::board_view(&s);
    let shown = serde_json::to_string(&shown).unwrap();
    assert!(shown.contains("a face-down Forest land"), "{shown}");

    // It taps for {G}, which pays for its morph cost.
    let morph_cost = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::tap(&[id])
    };
    let s = turn_face_up(&s, id, morph_cost).unwrap();
    let c = s.characteristics(id).unwrap();
    assert_eq!(
        (c.types.as_slice(), c.name.as_str()),
        (&[CardType::Creature][..], "Test Morph")
    );
    assert_eq!(c.subtypes, ["Beast"]);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
}

/// Rules 110.5b / 701.58a: "cloak those cards. They enter tapped": each
/// enters tapped; one cloaked without those words doesn't.
#[test]
fn cards_cloaked_tapped_enter_tapped() {
    let cloaked = |effect: Effect| {
        let s = Scenario::new()
            .card_in_hand(
                P0,
                CardDefinition::instant(OracleId::new("test-cloak"), "Cloak", "{0}")
                    .spell(vec![], effect),
            )
            .library(P0, &[BEAR_CUB, FOREST, FOREST])
            .build();
        let card = s.find_in_hand_named(P0, "Cloak").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        s.permanents()
            .map(|o| (o.face_down, o.tapped))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        cloaked(Effect::cloak_top(2).tapped()),
        vec![(true, true), (true, true)]
    );
    assert_eq!(cloaked(Effect::cloak_top(1)), vec![(true, false)]);
}

/// Rule 708.2: "turn target creature face down. It's a 2/2 Horror creature"
/// (`Effect::TurnFaceDownAs`): the listed characteristics are the ones it
/// has, and its copiable values (707.2); turned face up it's itself again.
#[test]
fn rule_708_2_turned_face_down_with_stated_characteristics() {
    let s = Scenario::new()
        .permanent(P0, test_morph())
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[FOREST, FOREST])
        .card_in_hand(
            P0,
            test_sorcery(
                "Plant",
                Effect::TurnFaceDownAs {
                    what: Objects::Matching(ObjectFilter::creature()),
                    face_down: FaceDown::stated(2, 2, Some("Horror")),
                },
            ),
        )
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("test-twin"), "Twin", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::CreateTokenCopies {
                    tapped: false,
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    attached_to: None,
                },
            ),
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let morph = s.find_on_battlefield_named(P0, "Test Morph").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let card = s.find_in_hand_named(P0, "Plant").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    for id in [morph, cub] {
        let c = s.characteristics(id).unwrap();
        assert!(s.object(id).unwrap().face_down);
        assert_eq!(c.subtypes, ["Horror"]);
        assert_eq!(c.types, [CardType::Creature]);
        assert!(c.name.is_empty() && c.abilities.is_empty() && c.colors.is_empty());
        assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    }
    let view = mtg_engine::queries::board_view(&s);
    let words = serde_json::to_string(&view).unwrap();
    assert!(words.contains("a face-down 2/2 Horror creature"), "{words}");
    // A copy of it is a face-up 2/2 Horror.
    let twin = s.find_in_hand_named(P0, "Twin").unwrap();
    let before = s.battlefield.clone();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            twin,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let token = *s.battlefield.iter().find(|i| !before.contains(i)).unwrap();
    assert!(!s.object(token).unwrap().face_down);
    assert_eq!(s.characteristics(token).unwrap().subtypes, ["Horror"]);
    assert_eq!(s.power(token), Some(2));
    let s = turn_face_up(
        &s,
        morph,
        with_alternative(&forests, AlternativeCost::Morph),
    )
    .unwrap();
    assert_eq!(s.power(morph), Some(5));
    assert!(!s.characteristics(morph).unwrap().has_subtype("Horror"));
}

/// Rules 611.2f / 708.4: "the next face-down creature spell you cast this
/// turn costs {3} less to cast" is used up by it: the one after costs its
/// full {3}.
#[test]
fn the_next_face_down_spell_only() {
    let projektor = CardDefinition::artifact(OracleId::new("test-lens"), "Test Lens", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .face_down(true),
                ability: Box::new(Ability::CostsLessBy(Amount::Fixed(3))),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, projektor)
        .card_in_hand(P0, test_morph())
        .card_in_hand(P0, test_morph())
        .build();
    let lens = s.find_on_battlefield_named(P0, "Test Lens").unwrap();
    let s = resolve_top(&activate(&s, P0, lens, 0, vec![], Payment::default()).unwrap());
    let morph = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Morph").unwrap();
        cast_from(
            s,
            P0,
            card,
            vec![],
            with_alternative(&[], AlternativeCost::Morph),
        )
    };
    let s = resolve_top(&morph(&s).expect("costs nothing"));
    assert!(s.next_spell_effects.is_empty(), "used up");
    assert!(morph(&s).is_err());
}

/// Rules 708.2 / 707.2: an effect that lists what a face-down permanent is
/// ("It's a 2/2 Cyberman artifact creature"): those are its copiable values,
/// in the words clients show too.
#[test]
fn rule_708_2_face_down_characteristics_an_effect_lists() {
    let convert = test_sorcery(
        "Convert",
        Effect::TurnFaceDownAs {
            what: Objects::Matching(ObjectFilter::creature()),
            face_down: FaceDown::stated_artifact(2, 2, Some("Cyberman")),
        },
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .permanent(P0, test_morph())
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[CLONE])
        .mana(P0, ManaType::Blue, 4)
        .card_in_hand(P0, convert)
        .build();
    let morph = s.find_on_battlefield_named(P0, "Test Morph").unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let card = s.find_in_hand_named(P0, "Convert").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let is_cyberman = |s: &GameState, id: ObjectId| {
        let c = s.characteristics(id).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
        assert!(c.name.is_empty());
        assert_eq!(c.types, [CardType::Artifact, CardType::Creature]);
        assert_eq!(c.subtypes, ["Cyberman"]);
        assert!(c.mana_cost.is_none() && c.abilities.is_empty());
    };
    is_cyberman(&s, morph);
    is_cyberman(&s, wurm);
    let view = queries::board_view(&s);
    assert_eq!(
        view[&wurm.0].face_down.as_deref(),
        Some("a face-down 2/2 Cyberman artifact creature, with stated characteristics")
    );
    assert!(turn_face_up(&s, wurm, Payment::from_pool()).is_err());
    // Rule 707.2: a copy of one is a Cyberman, face up.
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![wurm]);
    let clone = *s.battlefield.last().unwrap();
    assert!(clone != wurm && !s.object(clone).unwrap().face_down);
    is_cyberman(&s, clone);
    // Rules 702.37e / 708.8: a morph cost of its own turns one face up, and
    // it isn't a Cyberman any more.
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let up = turn_face_up(
        &s,
        morph,
        Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(up.characteristics(morph).unwrap().subtypes, ["Beast"]);
    assert_eq!(up.power(morph), Some(5));
}

/// Rules 603.6a / 110.5b / 708.3: "put [these cards] onto the battlefield
/// face down and tapped": at the same time (manifesting is one at a time,
/// 701.40e), and entering tapped isn't becoming tapped. An instant card can
/// be one of them: face down it's a creature (400.4a).
#[test]
fn cards_put_onto_the_battlefield_face_down_enter_together() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{1}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(ObjectFilter::creature())),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(10),
        ));
    let enlist = |face_down| {
        test_sorcery(
            "Enlist",
            Effect::PutOntoBattlefieldFaceDown {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::EachOpponent,
                    count: Box::new(Amount::Fixed(2)),
                },
                face_down,
                under: None,
                tapped: true,
            },
        )
    };
    for (face_down, triggers) in [
        (FaceDown::stated_artifact(2, 2, Some("Cyberman")), 1),
        (FaceDown::Manifest, 2),
    ] {
        let s = Scenario::new()
            .mana(P0, ManaType::Green, 1)
            .permanent(P0, watcher.clone())
            .card_in_hand(P0, enlist(face_down))
            .library(P1, &[SIEGE_WURM, OPT, FOREST])
            .build();
        let card = s.find_in_hand_named(P0, "Enlist").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.stack.len(), triggers);
        assert_eq!(s.player(P1).library.len(), 1);
        let new: Vec<_> = s.permanents().filter(|o| o.face_down).collect();
        assert_eq!(new.len(), 2);
        for o in new {
            assert!(o.tapped && o.controller == P0 && o.owner == P1);
            assert!(s.visible_to(o.id, P0) && !s.visible_to(o.id, P1));
        }
        assert_eq!(resolve_stack(&s).player(P0).life, 20 + triggers as i32);
    }
}

/// "Note the name of target instant or sorcery card in your graveyard and put
/// it onto the battlefield face down. It's a 3/3 creature with ..."
/// (`FaceDown::NotedSpell`).
fn noter() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-noter"), "Test Noter", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::in_zone(
            FilterZone::Graveyard,
        ))],
        Effect::PutOntoBattlefieldFaceDown {
            what: Objects::Target(0),
            face_down: FaceDown::NotedSpell {
                power: 3,
                toughness: 3,
            },
            under: None,
            tapped: false,
        },
    )
}

fn free_spell(name: &'static str, target: TargetSpec, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(vec![target], effect)
}

/// Player 0 has a 3/3 made of a noted "You gain 7 life", which can attack.
fn noted(with: Vec<CardDefinition>) -> (GameState, ObjectId) {
    let spell = CardDefinition::sorcery(OracleId::new("test-seven"), "Test Seven", "{5}{W}")
        .spell(vec![], Effect::gain_life(7));
    let mut scenario = Scenario::new()
        .card_in_graveyard(P0, spell)
        .card_in_hand(P0, noter());
    for card in with {
        scenario = scenario.card_in_hand(P0, card);
    }
    let s = scenario.build();
    let card = s.find_in_graveyard_named(P0, "Test Seven").unwrap();
    let mut s = cast_named(&s, "Test Noter", card);
    let made = s.permanents().next().expect("on the battlefield").id;
    s.objects.get_mut(&made).unwrap().summoning_sick = false;
    (s, made)
}

fn cast_named(s: &GameState, name: &str, target: ObjectId) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    let target = vec![Target::Object(target)];
    resolve_top(&cast_from(s, P0, card, target, Payment::from_pool()).unwrap())
}

/// Rules 708.2 / 707.13: the face-down card has only the characteristics it's
/// given, and its combat damage makes a copy of the noted card, which may be
/// cast for free; the card itself stays on the battlefield.
#[test]
fn a_noted_spell_is_cast_by_its_damage() {
    let (s, made) = noted(vec![]);
    let c = s.characteristics(made).unwrap();
    assert!(c.is_creature() && c.name.is_empty() && c.subtypes.is_empty());
    assert_eq!(pt(&s, made), (3, 3));
    assert_state_readable("noted", &s);
    let hit = resolve_top(&hit_unblocked(&s, made));
    assert_prompt_readable("noted", &hit);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, free: true },
        ..
    }) = hit.pending
    else {
        panic!("a copy to cast: {:?}", hit.pending);
    };
    let paid = Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    let cast = resolve_stack(&cast_from(&hit, P0, copy, vec![], paid).unwrap());
    assert_eq!((cast.player(P0).life, cast.player(P1).life), (27, 17));
    assert!(cast.object(made).unwrap().is_on_battlefield());
    let declined = option(&hit, P0, 0);
    assert_eq!(declined.player(P0).life, 20);
}

/// Rules 708.2 / 614.1a / 708.7: it's exiled instead of leaving, an
/// instruction to turn it face up does nothing, and one exiled to be returned
/// stays in exile (an instant or sorcery card can't enter, 304.4 / 307.4).
#[test]
fn a_noted_spell_is_exiled_and_never_turned_up() {
    let bounce = free_spell(
        "Test Bounce",
        TargetSpec::object(ObjectFilter::creature()),
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let reveal = free_spell(
        "Test Reveal",
        TargetSpec::object(ObjectFilter::creature()),
        Effect::TurnFaceUp(Objects::Target(0)),
    );
    let (s, made) = noted(vec![bounce, reveal]);
    let s = cast_named(&s, "Test Reveal", made);
    assert!(s.object(made).unwrap().face_down);
    assert_eq!(pt(&s, made), (3, 3));
    let s = cast_named(&s, "Test Bounce", made);
    assert!(s.find_in_hand_named(P0, "Test Seven").is_none());
    let exiled = s
        .exile
        .iter()
        .filter_map(|id| s.object(*id))
        .next()
        .unwrap();
    assert_eq!(
        (&*exiled.card.name, exiled.face_down),
        ("Test Seven", false)
    );
}

/// Rule 707.2: a copy of it has its characteristics and abilities, but the
/// noted name isn't among its copiable values: no copy is made.
#[test]
fn a_copy_of_a_noted_spell_has_no_name_noted() {
    let copier = free_spell(
        "Test Copier",
        TargetSpec::object(ObjectFilter::creature()),
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Target(0),
            count: 1.into(),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions::default(),
        },
    );
    let (s, made) = noted(vec![copier]);
    let mut s = cast_named(&s, "Test Copier", made);
    let token = s
        .permanents()
        .find(|o| o.card.is_token)
        .expect("a token")
        .id;
    s.objects.get_mut(&token).unwrap().summoning_sick = false;
    assert_eq!(pt(&s, token), (3, 3));
    let hit = hit_unblocked(&s, token);
    assert_eq!(hit.stack.len(), 1);
    let hit = resolve_top(&hit);
    assert_eq!(hit.pending, None);
    assert!(hit.stack.is_empty());
}
