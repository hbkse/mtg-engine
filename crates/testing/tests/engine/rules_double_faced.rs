//! Double-faced cards (rule 712) and transforming (rule 701.27): each face
//! has its own characteristics, a permanent or spell has only those of the
//! face that's up, the back face of a modal card may be cast, transforming
//! keeps the object, and copies copy the face that's up.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::state::DelayedAt;
use mtg_engine::*;

fn mana(cost: &str) -> Cost {
    Cost::Mana(ManaCost::parse(cost).unwrap())
}

fn transform_this(cost: &str) -> Ability {
    Ability::activated(vec![mana(cost)], vec![], Effect::Transform(Objects::This))
}

const SHIFTER: OracleId = OracleId::from_static("test-shifter");

/// A transforming double-faced card (rule 712.2): "Test Villager" {1}{G}
/// 2/2 Human, "{1}: Transform this." and "{0}: At the beginning of the next
/// end step, transform this."; back face "Test Werewolf", a green (color
/// indicator) 4/4 Werewolf with trample and "{1}: Transform this."
fn shifter() -> CardDefinition {
    let back = CardDefinition::creature(SHIFTER, "Test Werewolf", "", &["Werewolf"], 4, 4)
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Trample])
        .with_ability(transform_this("{1}"));
    CardDefinition::creature(SHIFTER, "Test Villager", "{1}{G}", &["Human"], 2, 2)
        .with_ability(transform_this("{1}"))
        .with_ability(Ability::activated(
            vec![mana("{0}")],
            vec![],
            Effect::delayed(DelayedAt::NextEndStep, Effect::Transform(Objects::This)),
        ))
        .with_back_face(back)
}

const HERO: OracleId = OracleId::from_static("test-hero");

/// A modal double-faced card (rule 712.3): "Test Hero" {1}{W} 1/1, back
/// face "Test Champion" {3}{W}{W} 5/5 flying.
fn hero() -> CardDefinition {
    CardDefinition::creature(HERO, "Test Hero", "{1}{W}", &["Human"], 1, 1).with_modal_back_face(
        CardDefinition::creature(HERO, "Test Champion", "{3}{W}{W}", &["Angel"], 5, 5)
            .with_keywords(&[Keyword::Flying]),
    )
}

const BOLT_GIANT: OracleId = OracleId::from_static("test-bolt-giant");

/// A modal double-faced card whose front is an instant: "Test Zap" {R}
/// deals 3 damage to any target; back face "Test Giant" {3}{R}{R} 5/5.
fn bolt_giant() -> CardDefinition {
    CardDefinition::instant(BOLT_GIANT, "Test Zap", "{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
        )
        .with_modal_back_face(CardDefinition::creature(
            BOLT_GIANT,
            "Test Giant",
            "{3}{R}{R}",
            &["Giant"],
            5,
            5,
        ))
}

const SAGE: OracleId = OracleId::from_static("test-sage");

/// "Whenever this creature enters or transforms into Test Sage, you gain 1
/// life. {0}: Transform this." // "Whenever this creature transforms into
/// Test Seer, you gain 3 life. {0}: Transform this."
fn sage() -> CardDefinition {
    let gain = |n| Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(n),
    };
    let back = CardDefinition::creature(SAGE, "Test Seer", "", &["Wizard"], 1, 1)
        .with_color_indicator(&[Color::Blue])
        .with_ability(Ability::triggered(
            Trigger::transforms_into_this(),
            vec![],
            gain(3),
        ))
        .with_ability(transform_this("{0}"));
    CardDefinition::creature(SAGE, "Test Sage", "{U}", &["Wizard"], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::transforms_into_this(),
            ]),
            vec![],
            gain(1),
        ))
        .with_ability(transform_this("{0}"))
        .with_back_face(back)
}

const WALKER: OracleId = OracleId::from_static("test-walker");

/// A double-faced planeswalker: "Test Walker" {2}{U} loyalty 3, "+1:
/// Transform this."; back face "Test Walker, Ascended" (loyalty 3): "−1:
/// You gain 5 life."
fn walker() -> CardDefinition {
    let back = CardDefinition::planeswalker(WALKER, "Test Walker, Ascended", "", "Test", 3)
        .with_color_indicator(&[Color::Blue])
        .with_ability(Ability::loyalty(
            -1,
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(5),
            },
        ));
    CardDefinition::planeswalker(WALKER, "Test Walker", "{2}{U}", "Test", 3)
        .with_ability(Ability::loyalty(
            1,
            vec![],
            Effect::Transform(Objects::This),
        ))
        .with_back_face(back)
}

fn transformed(card: CardDefinition) -> CardDefinition {
    card.turned_over().unwrap()
}

fn on_battlefield(s: &GameState, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(P0, card).unwrap()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn a_double_faced_card_in_hand_has_only_its_front_face() {
    // Rules 712.6 / 712.6a: outside the battlefield and the stack.
    let s = Scenario::new().card_in_hand(P0, hero()).build();
    let id = s.find_in_hand(P0, &HERO).unwrap();
    let c = s.characteristics(id).unwrap();
    assert_eq!(c.name, "Test Hero");
    assert_eq!(c.mana_value(), 2);
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
}

#[test]
fn the_back_face_of_a_modal_card_is_cast_for_its_own_cost_and_enters_face_up() {
    // Rules 712.8b / 712.6e: the caster chooses the back face; the spell
    // has only its characteristics (mana value 5); 712.10: it enters with
    // that face up.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .card_in_hand(P0, hero())
        .build();
    let s = try_cast_back_face(&s, P0, &HERO, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{3}}{{W}}{{W}}");
    let spell = spell_at(&s, 0);
    let c = s.characteristics(spell).unwrap();
    assert_eq!(c.name, "Test Champion");
    assert_eq!(c.mana_value(), 5);
    let s = resolve_top(&s);
    let id = on_battlefield(&s, &HERO);
    assert_eq!(face_name(&s, id), "Test Champion");
    assert_eq!(s.power(id), Some(5));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!(s.characteristics(id).unwrap().mana_value(), 5);
}

#[test]
fn the_front_face_of_a_modal_card_is_cast_by_default() {
    // Rule 712.8: front face up unless the caster chooses otherwise.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .card_in_hand(P0, hero())
        .build();
    let s = resolve_top(&cast(&s, P0, &HERO, vec![], Payment::from_pool()));
    assert_eq!(face_name(&s, on_battlefield(&s, &HERO)), "Test Hero");
}

#[test]
fn only_the_face_being_cast_is_evaluated() {
    // Rule 712.8c: during the opponent's turn, the instant front face may
    // be cast; the creature back face may not (sorcery timing, 307.1).
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Red, 5)
        .card_in_hand(P0, bolt_giant())
        .build();
    let s = {
        let mut s = s;
        s.priority = Some(P0);
        s
    };
    assert_eq!(
        try_cast_back_face(&s, P0, &BOLT_GIANT, vec![], Payment::from_pool()).err(),
        Some(InvalidAction::SorceryTiming)
    );
    assert!(
        try_cast(
            &s,
            P0,
            &BOLT_GIANT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn a_transforming_card_cant_be_cast_back_face_up() {
    // Rules 712.8 / 712.8a: only an effect lets it be cast transformed.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .card_in_hand(P0, shifter())
        .build();
    assert!(matches!(
        try_cast_back_face(&s, P0, &SHIFTER, vec![], Payment::from_pool()),
        Err(InvalidAction::InvalidChoice { .. })
    ));
}

#[test]
fn transforming_turns_the_permanent_over_and_keeps_the_object() {
    // Rules 701.27a / 701.27c / 712.6d / 712.15: the same object, with its counters
    // and the effects that applied to it, now with the back face's
    // characteristics, and its front face's mana value.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .permanent(P0, shifter())
        .build();
    let id = on_battlefield(&s, &SHIFTER);
    let s = {
        let mut s = s;
        s.objects
            .get_mut(&id)
            .unwrap()
            .counters
            .insert(CounterKind::PlusOnePlusOne, 1);
        s
    };
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(id).is_some(), "same object");
    assert_eq!(face_name(&s, id), "Test Werewolf");
    assert_eq!(s.power(id), Some(5), "4/4 with its +1/+1 counter");
    assert!(s.has_keyword(id, Keyword::Trample));
    let c = s.characteristics(id).unwrap();
    assert_eq!(c.colors, vec![Color::Green]);
    assert_eq!(c.subtypes, vec!["Werewolf".to_string()]);
    assert_eq!(c.mana_value(), 2, "the front face's mana cost (712.6d)");
    // It transforms back with its back face's ability (after trample).
    let s = resolve_top(&activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, id), "Test Villager");
}

/// Rules 701.27a / 101.2: a permanent that "can't transform" doesn't,
/// whatever tells it to: its own "transform this" does nothing.
#[test]
fn rule_701_27a_a_permanent_that_cant_transform_doesnt() {
    let binder = CardDefinition::enchantment(OracleId::new("test-binder"), "Test Binder", "{2}{W}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().subtype("Human"),
            restriction: Restriction::CantTransform,
        }));
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .permanent(P0, shifter())
        .permanent(P0, binder)
        .build();
    let id = on_battlefield(&s, &SHIFTER);
    assert!(s.cant_transform(id));
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, id), "Test Villager", "it can't transform");
}

#[test]
fn an_ability_doesnt_transform_its_source_if_it_transformed_since() {
    // Rule 701.27g: two activations of "transform this" on the stack: the
    // first to resolve transforms it, the second does nothing (it doesn't
    // turn it back).
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .permanent(P0, shifter())
        .build();
    let id = on_battlefield(&s, &SHIFTER);
    let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    let s = resolve_all(&s);
    assert_eq!(face_name(&s, id), "Test Werewolf");
}

#[test]
fn a_delayed_trigger_doesnt_transform_its_source_if_it_transformed_since() {
    // Rule 701.27g: since the delayed triggered ability was created.
    let base = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .permanent(P0, shifter())
        .build();
    let id = on_battlefield(&base, &SHIFTER);
    let s = resolve_top(&activate(&base, P0, id, 1, vec![], Payment::from_pool()).unwrap());
    let at_end =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    // Untouched, it transforms at the end step.
    let untouched = resolve_top(&at_end(&s));
    assert_eq!(face_name(&untouched, id), "Test Werewolf");
    // Transformed in between, it stays as it is.
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, id), "Test Werewolf");
    let s = resolve_top(&at_end(&s));
    assert_eq!(face_name(&s, id), "Test Werewolf");
}

#[test]
fn a_permanent_that_isnt_double_faced_doesnt_transform() {
    // Rules 701.27d / 712.7.
    let card = CardDefinition::creature(
        OracleId::new("test-single"),
        "Test Single",
        "{G}",
        &["Bear"],
        2,
        2,
    )
    .with_ability(transform_this("{0}"));
    let s = Scenario::new().permanent(P0, card).build();
    let id = s.find_on_battlefield_named(P0, "Test Single").unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, id), "Test Single");
    assert_eq!(s.object(id).unwrap().transformations, 0);
}

#[test]
fn a_transformed_permanent_is_front_face_up_in_other_zones() {
    // Rule 712.6a: in the graveyard it has only its front face.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .permanent(P0, transformed(shifter()))
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let id = on_battlefield(&s, &SHIFTER);
    assert_eq!(face_name(&s, id), "Test Werewolf");
    let s = {
        let mut s = s;
        s.objects.get_mut(&id).unwrap().damage = 1;
        s
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard(P0, &SHIFTER).unwrap();
    assert_eq!(face_name(&s, card), "Test Villager");
}

#[test]
fn a_card_returned_to_the_battlefield_enters_front_face_up() {
    // Rule 712.11: put onto the battlefield from anywhere but the stack.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .permanent(P0, transformed(shifter()))
        .hand(P0, &[CLOUDSHIFT])
        .build();
    let id = on_battlefield(&s, &SHIFTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    let back = on_battlefield(&s, &SHIFTER);
    assert_ne!(back, id, "a new object (400.7)");
    assert_eq!(face_name(&s, back), "Test Villager");
}

fn flicker_transformed() -> CardDefinition {
    // "Exile target creature you control, then return that card to the
    // battlefield transformed under your control."
    CardDefinition::instant(OracleId::new("test-flip-flicker"), "Test Flip", "{0}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
        ]),
    )
}

#[test]
fn a_card_put_onto_the_battlefield_transformed_enters_back_face_up() {
    // Rule 712.11a.
    let s = Scenario::new()
        .permanent(P0, shifter())
        .card_in_hand(P0, flicker_transformed())
        .build();
    let id = on_battlefield(&s, &SHIFTER);
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &OracleId::new("test-flip-flicker"),
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = on_battlefield(&s, &SHIFTER);
    assert_ne!(back, id);
    assert_eq!(face_name(&s, back), "Test Werewolf");
    assert_eq!(s.power(back), Some(4));
}

#[test]
fn a_card_that_isnt_double_faced_isnt_put_onto_the_battlefield_transformed() {
    // Rule 712.11a: it stays in its current zone.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, flicker_transformed())
        .build();
    let id = on_battlefield(&s, &BEAR_CUB);
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &OracleId::new("test-flip-flicker"),
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.object(exiled(&s, &BEAR_CUB)).unwrap().zone, Zone::Exile);
}

#[test]
fn a_modal_card_whose_front_face_isnt_a_permanent_isnt_put_onto_the_battlefield() {
    // Rule 712.11b: it stays in its zone (here the graveyard).
    let reanimate = CardDefinition::sorcery(OracleId::new("test-reanimate"), "Test Raise", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        );
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .card_in_hand(P0, bolt_giant())
        .card_in_hand(P0, reanimate)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOLT_GIANT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard(P0, &BOLT_GIANT).unwrap();
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &OracleId::new("test-reanimate"),
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BOLT_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &BOLT_GIANT).is_none());
}

#[test]
fn transforms_into_triggers_for_the_face_it_becomes() {
    // Rule 701.27f: "whenever this transforms into [face]" triggers if it
    // is that face right after transforming.
    let s = Scenario::new().permanent(P0, sage()).build();
    let id = on_battlefield(&s, &SAGE);
    let s = resolve_all(&activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, id), "Test Seer");
    assert_eq!(s.player(P0).life, 23, "Test Seer's trigger");
    let s = resolve_all(&activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, id), "Test Sage");
    assert_eq!(s.player(P0).life, 24, "Test Sage's trigger");
}

#[test]
fn a_transforming_planeswalker_keeps_its_loyalty_and_its_loyalty_activation() {
    // Rules 712.15 / 606.3: the same permanent, so its loyalty counters
    // stay and a loyalty ability of its back face can't be activated this
    // turn after one of its front face was.
    let s = Scenario::new().permanent(P0, walker()).build();
    let id = on_battlefield(&s, &WALKER);
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, id), "Test Walker, Ascended");
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::Loyalty), 4);
    assert_eq!(
        activate(&s, P0, id, 0, vec![], Payment::from_pool()).err(),
        Some(InvalidAction::LoyaltyAlreadyActivated { object: id })
    );
}

#[test]
fn the_legend_rule_compares_the_faces_that_are_up() {
    // Rule 704.5j with 712.6c-d: a legendary double-faced permanent with
    // its back face up doesn't share a name with one front face up.
    let legendary = || shifter_legendary();
    let s = Scenario::new()
        .permanent(P0, legendary())
        .permanent(P0, transformed(legendary()))
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let ids: Vec<ObjectId> = s.battlefield.clone();
    // Any action checks state-based actions: both stay.
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(ids[0])],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield.len(), 2);
    // Transformed to the same face, the legend rule applies.
    let s = activate(&s, P0, ids[1], 1, vec![], Payment::from_pool());
    let s = resolve_top(&s.unwrap_or_else(|e| panic!("{e}")));
    assert!(matches!(s.pending, Some(Decision::LegendRule { .. })));
}

fn shifter_legendary() -> CardDefinition {
    let mut c = shifter();
    c.supertypes.push(Supertype::Legendary);
    if let Some(dfc) = &mut c.double_faced {
        dfc.other_face.supertypes.push(Supertype::Legendary);
    }
    c
}

#[test]
fn a_copy_of_a_transformed_permanent_copies_its_back_face_only() {
    // Rule 707.8: the copiable values of the face that's up; 712.6d: the
    // copy's mana value is 0; 701.27d: the copy isn't double-faced, so it
    // doesn't transform.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 4)
        .permanent(P0, transformed(shifter()))
        .hand(P0, &[SPARK_DOUBLE])
        .build();
    let original = on_battlefield(&s, &SHIFTER);
    let s = resolve_top(&cast(&s, P0, &SPARK_DOUBLE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![original]);
    let s = resolve_all(&s);
    let copy = *s.battlefield.iter().find(|id| **id != original).unwrap();
    let c = s.characteristics(copy).unwrap();
    assert_eq!(c.name, "Test Werewolf");
    assert_eq!(c.mana_value(), 0);
    assert!(!c.is_double_faced());
    let s = {
        let mut s = s;
        s.player_mut(P0).mana_pool.add(ManaType::Green, 1);
        s
    };
    let s = resolve_top(&activate(&s, P0, copy, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, copy), "Test Werewolf");
}

#[test]
fn a_token_copy_of_a_transformed_permanent_is_double_faced_back_face_up() {
    // Rule 707.8a: a token copy of a double-faced permanent has both faces
    // and enters with the same face up.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .permanent(P0, transformed(shifter()))
        .hand(P0, &[ELECTRODUPLICATE])
        .build();
    let original = on_battlefield(&s, &SHIFTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELECTRODUPLICATE,
        vec![Target::Object(original)],
        Payment::from_pool(),
    ));
    let token = *s
        .battlefield
        .iter()
        .find(|id| **id != original && s.object(**id).unwrap().card.is_token)
        .unwrap();
    assert_eq!(face_name(&s, token), "Test Werewolf");
    let s = {
        let mut s = s;
        s.player_mut(P0).mana_pool.add(ManaType::Green, 1);
        s
    };
    let s = resolve_top(&activate(&s, P0, token, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, token), "Test Villager");
}

/// Rules 111.7 / 707.8a / 712.6a: a token that's a copy of a double-faced
/// permanent is a token whichever face is up, however often it has turned
/// over: it ceases to exist once it leaves the battlefield, though a card
/// with its back face up turns to its front face there.
#[test]
fn a_double_faced_token_is_a_token_with_either_face_up() {
    for (copied, turns) in [
        (transformed(shifter()), 0),
        (transformed(shifter()), 1),
        (shifter(), 1),
        (shifter(), 2),
    ] {
        let murder = CardDefinition::instant(OracleId::new("test-murder"), "Murder", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        );
        let s = Scenario::new()
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::Colorless, 2)
            .permanent(P0, copied)
            .hand(P0, &[ELECTRODUPLICATE])
            .card_in_hand(P0, murder)
            .build();
        let original = on_battlefield(&s, &SHIFTER);
        let target = vec![Target::Object(original)];
        let s = cast(&s, P0, &ELECTRODUPLICATE, target, Payment::from_pool());
        let mut s = resolve_top(&s);
        let token = *s.battlefield.iter().find(|id| **id != original).unwrap();
        for _ in 0..turns {
            // "{1}: Transform this", after trample on the back face.
            let transforms = usize::from(face_name(&s, token) == "Test Werewolf");
            let turning = activate(&s, P0, token, transforms, vec![], Payment::from_pool());
            s = resolve_top(&turning.unwrap());
        }
        assert!(s.object(token).unwrap().card.is_token, "{turns} turns");
        let murder = s.find_in_hand_named(P0, "Murder").unwrap();
        let target = vec![Target::Object(token)];
        let s = cast_from(&s, P0, murder, target, Payment::default()).unwrap();
        let s = resolve_top(&s);
        assert!(s.battlefield.iter().all(|id| *id == original));
        let left: Vec<&str> = (s.player(P0).graveyard.iter())
            .map(|id| s.object(*id).unwrap().card.name.as_str())
            .collect();
        assert_eq!(left, ["Electroduplicate", "Murder"], "{turns} turns");
    }
}

/// Rule 712.11a: "return it to the battlefield transformed under its
/// owner's control" (`PutOntoBattlefieldTransformedUnder`).
#[test]
fn a_card_returned_transformed_under_its_owners_control() {
    let flicker =
        CardDefinition::instant(OracleId::new("test-owner-flip"), "Test Owner Flip", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::OwnerOfTarget(0),
                    None,
                ),
            ]),
        );
    let s = Scenario::new()
        .permanent(P1, shifter())
        .card_in_hand(P0, flicker)
        .build();
    let id = s.find_on_battlefield(P1, &SHIFTER).unwrap();
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &OracleId::new("test-owner-flip"),
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = s
        .find_on_battlefield(P1, &SHIFTER)
        .expect("under its owner's control");
    assert_eq!(face_name(&s, back), "Test Werewolf");
}

const GOD: OracleId = OracleId::from_static("test-god");

const STRANGLER: OracleId = OracleId::from_static("test-strangler");

/// "Test Strangler" {0} 1/1, "When this creature dies, return it to the
/// battlefield transformed under your control attached to target creature
/// an opponent controls."; back face "Test Grasp", an Aura with "Enchant
/// creature" and "Enchanted creature gets -1/-1".
fn strangler() -> CardDefinition {
    let back = CardDefinition::aura(STRANGLER, "Test Grasp", "", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        }));
    CardDefinition::creature(STRANGLER, "Test Strangler", "{0}", &["Human"], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None)
                .attached_to(Objects::Target(0)),
        ))
        .with_back_face(back)
}

const GRACE: OracleId = OracleId::from_static("test-grace");

/// "Test Grace", an Aura (enchant creature) with "When enchanted creature
/// dies, return this card to the battlefield transformed under your
/// control attached to target opponent."; back face "Test Restraints", an
/// Aura with "Enchant player" and "Enchanted player can't gain life".
fn grace() -> CardDefinition {
    let back =
        CardDefinition::aura_enchanting_player(GRACE, "Test Restraints", "", ControllerFilter::Any);
    CardDefinition::aura(GRACE, "Test Grace", "{0}", ObjectFilter::creature())
        .with_ability(Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![TargetSpec::opponent()],
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None)
                .attached_to_player(PlayerRef::Target(0)),
        ))
        .with_back_face(back)
}

fn kill() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

#[test]
fn a_card_returned_transformed_attached_to_an_object() {
    // Rules 712.11a / 303.4f: the effect says what the Aura enters
    // attached to.
    let s = Scenario::new()
        .permanent(P0, strangler())
        .battlefield(P1, &[crate::cards::ids::HILL_GIANT])
        .card_in_hand(P0, kill())
        .build();
    let me = on_battlefield(&s, &STRANGLER);
    let giant = s
        .find_on_battlefield(P1, &crate::cards::ids::HILL_GIANT)
        .unwrap();
    let card = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(me)], Payment::default()).unwrap(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let grasp = on_battlefield(&s, &STRANGLER);
    assert_eq!(face_name(&s, grasp), "Test Grasp");
    assert_eq!(s.object(grasp).unwrap().attached_to, Some(giant));
    assert_eq!(s.power(giant), Some(2));
}

#[test]
fn a_card_returned_transformed_attached_to_a_player() {
    // Rules 712.11a / 303.4f / 702.5d: an Aura that enchants players enters
    // attached to the player the effect names.
    let s = Scenario::new()
        .battlefield(P0, &[crate::cards::ids::BEAR_CUB])
        .card_in_hand(P0, grace())
        .card_in_hand(P0, kill())
        .build();
    let bear = s
        .find_on_battlefield(P0, &crate::cards::ids::BEAR_CUB)
        .unwrap();
    let card = s.find_in_hand(P0, &GRACE).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap(),
    );
    let kill_card = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            kill_card,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let restraints = on_battlefield(&s, &GRACE);
    assert_eq!(face_name(&s, restraints), "Test Restraints");
    assert_eq!(s.object(restraints).unwrap().attached_to_player, Some(P1));
}

/// "Test God" {0} 3/3 God, "When this creature dies, return it to the
/// battlefield tapped and transformed under its owner's control with two
/// time counters on it."; back face "Test Temple", a land.
fn god() -> CardDefinition {
    let back = CardDefinition::land(GOD, "Test Temple");
    CardDefinition::creature(GOD, "Test God", "{0}", &["God"], 3, 3)
        .with_ability(Ability::when_dies(
            Effect::put_onto_battlefield_transformed(
                Objects::This,
                PlayerRef::OwnerOfThis,
                Some((CounterKind::Named("time".into()), Amount::Fixed(2))),
            )
            .tapped(),
        ))
        .with_back_face(back)
}

/// Rules 712.11a / 110.5b / 122.6a: "return it to the battlefield tapped
/// and transformed with N counters": it enters tapped (it never becomes
/// tapped: "whenever a permanent becomes tapped" doesn't trigger) and with
/// the counters on it.
#[test]
fn a_card_returned_tapped_and_transformed_enters_tapped() {
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let watcher = CardDefinition::enchantment(OracleId::new("test-watch"), "Test Watch", "{0}")
        .with_ability(Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::permanent()),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, god())
        .permanent(P0, watcher)
        .card_in_hand(P0, kill)
        .build();
    let id = s.find_on_battlefield(P0, &GOD).unwrap();
    let s = resolve_all(
        &try_cast(
            &s,
            P0,
            &OracleId::new("test-kill"),
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let temple = on_battlefield(&s, &GOD);
    assert_eq!(face_name(&s, temple), "Test Temple");
    assert!(s.object(temple).unwrap().tapped);
    assert_eq!(
        s.object(temple)
            .unwrap()
            .counter(&CounterKind::Named("time".into())),
        2
    );
    assert_eq!(s.player(P0).life, 20, "it never became tapped");
}

const ORIGIN: OracleId = OracleId::from_static("test-origin");

/// A transforming card whose front face is a sorcery: "Test Origin" {G}
/// "You gain 1 life. Exile this spell, then put it onto the battlefield
/// transformed under its owner's control with two +1/+1 counters on it.";
/// back face "Test Summon", a green 2/2 Elemental.
fn origin() -> CardDefinition {
    let back = CardDefinition::creature(ORIGIN, "Test Summon", "", &["Elemental"], 2, 2)
        .with_color_indicator(&[Color::Green]);
    CardDefinition::sorcery(ORIGIN, "Test Origin", "{G}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_life(1),
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::OwnerOfThis,
                    Some((CounterKind::PlusOnePlusOne, Amount::Fixed(2))),
                ),
            ]),
        )
        .with_back_face(back)
}

/// Rules 712.11a / 122.6a / 608.2n: a resolving sorcery front face exiles
/// itself and enters the battlefield transformed (its back face is a
/// permanent, 701.27e doesn't apply to entering) with the counters the
/// effect gives it; it isn't put into the graveyard afterwards.
#[test]
fn a_sorcery_front_face_enters_transformed_with_counters() {
    let s = Scenario::new()
        .card_in_hand(P0, origin())
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&try_cast(&s, P0, &ORIGIN, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    let summon = on_battlefield(&s, &ORIGIN);
    assert_eq!(face_name(&s, summon), "Test Summon");
    assert_eq!(
        s.object(summon)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne),
        Some(&2)
    );
    assert_eq!(s.power(summon), Some(4));
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.exile.is_empty());
}

const NOVICE: OracleId = OracleId::from_static("test-novice");

/// "Test Novice" {1}{B} 2/2, "{0}: Transform this."; back face "Test
/// Adept" 4/4, "As this creature transforms into Test Adept, you gain 5
/// life."
fn novice() -> CardDefinition {
    let back = CardDefinition::creature(NOVICE, "Test Adept", "", &["Wizard"], 4, 4)
        .with_color_indicator(&[Color::Black])
        .with_ability(Ability::as_transforms_into(Effect::gain_life(5)));
    CardDefinition::creature(NOVICE, "Test Novice", "{1}{B}", &["Human"], 2, 2)
        .with_ability(transform_this("{0}"))
        .with_back_face(back)
}

/// Rule 701.27i: an "as [this] transforms into [face]" ability of the face
/// it transforms into is applied while it transforms, not as a trigger
/// afterward: nothing goes on the stack.
#[test]
fn an_as_transforms_ability_applies_while_transforming() {
    let s = Scenario::new().permanent(P0, novice()).build();
    let id = on_battlefield(&s, &NOVICE);
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, id), "Test Adept");
    assert!(s.stack.is_empty(), "not a trigger");
    assert_eq!(s.player(P0).life, 25);
}

/// Rules 701.27i / 712.11a: a card put onto the battlefield transformed
/// doesn't transform, so its "as transforms" ability isn't applied.
#[test]
fn an_as_transforms_ability_isnt_applied_entering_transformed() {
    let s = Scenario::new()
        .permanent(P0, novice())
        .card_in_hand(P0, flicker_transformed())
        .build();
    let id = on_battlefield(&s, &NOVICE);
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &OracleId::new("test-flip-flicker"),
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = on_battlefield(&s, &NOVICE);
    assert_eq!(face_name(&s, back), "Test Adept");
    assert_eq!(s.player(P0).life, 20);
}

/// A transforming artifact with "{0}: Transform this artifact." on each
/// face.
fn turner() -> CardDefinition {
    let id = OracleId::new("test-turner");
    let turn =
        || Ability::activated(vec![], vec![], Effect::Transform(Objects::This)).with_text("t");
    CardDefinition::artifact(id.clone(), "Turner", "{1}")
        .with_ability(turn())
        .with_back_face(CardDefinition::artifact(id, "Turned", "{1}").with_ability(turn()))
}

/// Rule 701.27h: "a transformed permanent" is a transforming double-faced
/// permanent with its back face up: once turned back over, it isn't; a
/// modal double-faced permanent never is (712.3). Rule 712.1: "a
/// double-faced card" is either kind, wherever it is, a double-faced token
/// too (111.10i).
#[test]
fn transformed_permanents_and_double_faced_cards() {
    let transformed = ObjectFilter::permanent().transformed();
    let double_faced = ObjectFilter::in_zone(FilterZone::Any).double_faced();
    let modal =
        CardDefinition::creature(OracleId::new("test-mdfc"), "Front", "{1}", &["Elf"], 1, 1)
            .with_modal_back_face(CardDefinition::land(OracleId::new("test-mdfc"), "Back"));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, modal)
        .permanent(P0, turner())
        .hand(P0, &[ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT])
        .build();
    let matching =
        |s: &GameState, f: &ObjectFilter, id| s.objects_matching(f, P0, None).contains(&id);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let front = s.find_on_battlefield_named(P0, "Front").unwrap();
    let turner = s.find_on_battlefield_named(P0, "Turner").unwrap();
    let in_hand = s
        .find_in_hand(P0, &ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT)
        .unwrap();
    assert!(matching(&s, &double_faced, front) && matching(&s, &double_faced, in_hand));
    assert!(matching(&s, &double_faced, turner));
    assert!(!matching(&s, &double_faced, bears));
    assert!(!matching(&s, &transformed, turner) && !matching(&s, &transformed, front));

    let s = resolve_top(&activate(&s, P0, turner, 0, vec![], Payment::default()).unwrap());
    assert_eq!(face_name(&s, turner), "Turned");
    assert!(matching(&s, &transformed, turner));
    let s = resolve_top(&activate(&s, P0, turner, 0, vec![], Payment::default()).unwrap());
    assert_eq!(face_name(&s, turner), "Turner");
    assert!(!matching(&s, &transformed, turner), "front face up again");
}

/// Rules 105.2 / 105.5: "exactly two colors".
#[test]
fn exactly_two_colors() {
    let two = ObjectFilter::creature().exactly_two_colors();
    let creature = |name: &str, colors: &[Color]| {
        let mut c = CardDefinition::creature(OracleId::new(name), name, "{1}", &["Elf"], 1, 1);
        c.colors = colors.to_vec();
        c
    };
    let s = Scenario::new()
        .permanent(P0, creature("one", &[Color::Red]))
        .permanent(P0, creature("two", &[Color::Red, Color::Green]))
        .permanent(
            P0,
            creature("three", &[Color::Red, Color::Green, Color::Blue]),
        )
        .build();
    let named = |n: &str| s.find_on_battlefield_named(P0, n).unwrap();
    let hits = s.objects_matching(&two, P0, None);
    assert_eq!(hits, vec![named("two")]);
    let not_two = ObjectFilter::creature().with(Predicate::Not(Box::new(Predicate::ColorCount {
        min: Some(2),
        max: Some(2),
    })));
    let mut others = s.objects_matching(&not_two, P0, None);
    others.sort();
    let mut expected = vec![named("one"), named("three")];
    expected.sort();
    assert_eq!(others, expected);
}

/// Rule 613.7g: a double-faced permanent receives a new timestamp each time
/// it transforms: newer than a permanent that entered after it.
#[test]
fn a_permanent_gets_a_new_timestamp_as_it_transforms() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .permanent(P0, shifter())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let shifter = s
        .permanents()
        .find(|o| o.card.name == "Test Villager")
        .unwrap()
        .id;
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let before = s.object(shifter).unwrap().timestamp;
    assert!(before < s.object(bears).unwrap().timestamp);
    let s = resolve_top(&activate(&s, P0, shifter, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, shifter), "Test Werewolf");
    assert!(s.object(shifter).unwrap().timestamp > s.object(bears).unwrap().timestamp);
}

const RAID: OracleId = OracleId::from_static("test-raid");

/// A spell // land modal double-faced card (rule 712.3): "Test Raid" {1}{W}
/// sorcery, "You gain 2 life."; back face "Test Plateau", a land that
/// enters tapped with "{T}: Add {W}."
fn raid() -> CardDefinition {
    CardDefinition::sorcery(RAID, "Test Raid", "{1}{W}")
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        )
        .with_modal_back_face(
            CardDefinition::land(RAID, "Test Plateau")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::White)),
        )
}

const PATHWAY: OracleId = OracleId::from_static("test-pathway");

/// A land // land modal double-faced card: "Test Bright Pathway" ({T}: Add
/// {W}) // "Test Grim Pathway" (as it enters, you may pay 3 life; if you
/// don't, it enters tapped; {T}: Add {B}).
fn pathway() -> CardDefinition {
    CardDefinition::land(PATHWAY, "Test Bright Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_modal_back_face(
            CardDefinition::land(PATHWAY, "Test Grim Pathway")
                .with_ability(Ability::as_enters_choose(
                    EnterChoiceKind::PayLifeOrEnterTapped(3),
                ))
                .with_ability(Ability::tap_for_mana(ManaType::Black)),
        )
}

fn play_face(s: &GameState, card: ObjectId, back_face: bool) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(P0, card).back_face(back_face).build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn a_modal_cards_land_back_face_is_played_and_enters_with_that_face_up() {
    // Rule 712.9: the player chooses a face that's a land; it enters with
    // that face up, and that face's own "enters tapped" applies.
    let s = Scenario::new().card_in_hand(P0, raid()).build();
    let id = s.find_in_hand(P0, &RAID).unwrap();
    let s = play_face(&s, id, true).unwrap();
    let land = on_battlefield(&s, &RAID);
    assert_eq!(face_name(&s, land), "Test Plateau");
    assert!(
        s.object(land).unwrap().tapped,
        "the back face enters tapped"
    );
    // Rule 305.2: it's the land play for the turn.
    assert_eq!(s.lands_played_this_turn(P0), 1);
}

#[test]
fn a_modal_cards_spell_face_cant_be_played_as_a_land() {
    // Rules 712.9 / 712.6a: only a face that's a land may be chosen; in
    // hand the card is its front face, a sorcery.
    let s = Scenario::new().card_in_hand(P0, raid()).build();
    let id = s.find_in_hand(P0, &RAID).unwrap();
    assert!(matches!(
        play_face(&s, id, false),
        Err(InvalidAction::NotALand { .. })
    ));
}

#[test]
fn only_a_modal_card_has_a_back_face_to_play() {
    // Rule 712.9 is about modal double-faced cards: a land that isn't one
    // (or a transforming card) has no back face to choose.
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .card_in_hand(P0, shifter())
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(play_face(&s, forest, true).is_err());
    let shifter = s.find_in_hand(P0, &SHIFTER).unwrap();
    assert!(play_face(&s, shifter, true).is_err());
}

#[test]
fn either_face_of_a_land_land_modal_card_may_be_played() {
    // Rule 712.9: front face by default ...
    let s = Scenario::new().card_in_hand(P0, pathway()).build();
    let id = s.find_in_hand(P0, &PATHWAY).unwrap();
    let front = play_face(&s, id, false).unwrap();
    let land = on_battlefield(&front, &PATHWAY);
    assert_eq!(face_name(&front, land), "Test Bright Pathway");
    assert!(!front.object(land).unwrap().tapped);
    assert!(front.pending.is_none());
    // ... or the back face, whose "as this land enters" choice applies.
    let back = play_face(&s, id, true).unwrap();
    assert!(matches!(
        back.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::PayLifeOrEnterTapped(3),
            ..
        })
    ));
    let paid = option(&back, P0, 1);
    let land = on_battlefield(&paid, &PATHWAY);
    assert_eq!(face_name(&paid, land), "Test Grim Pathway");
    assert!(!paid.object(land).unwrap().tapped);
    assert_eq!(paid.player(P0).life, 17);
}

#[test]
fn a_permission_to_play_lands_is_judged_by_the_face_played() {
    // Rule 712.9 (Zendikar Rising release notes): "you may play lands from
    // your graveyard" lets a modal card be played by its land face, though
    // in the graveyard it's its front face, a sorcery (712.6a).
    let s = Scenario::new()
        .battlefield(P0, &[CRUCIBLE_OF_WORLDS])
        .card_in_graveyard(P0, raid())
        .build();
    let id = s.find_in_graveyard(P0, &RAID).unwrap();
    assert!(play_face(&s, id, false).is_err());
    let s = play_face(&s, id, true).unwrap();
    assert_eq!(face_name(&s, on_battlefield(&s, &RAID)), "Test Plateau");
}

#[test]
fn the_playable_query_offers_each_land_face() {
    // Rule 712.9: "Play Test Plateau" for a spell // land card (besides
    // casting its front face), and both faces of a land // land card.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .card_in_hand(P0, raid())
        .card_in_hand(P0, pathway())
        .build();
    let raid = s.find_in_hand(P0, &RAID).unwrap();
    let pathway = s.find_in_hand(P0, &PATHWAY).unwrap();
    let playable = queries::playable_cards(&s, P0);
    let labels: Vec<(ObjectId, bool, &str)> = playable
        .cards
        .iter()
        .map(|c| (c.object, c.back_face, c.label.as_str()))
        .collect();
    assert!(
        labels.contains(&(raid, true, "Play Test Plateau")),
        "{labels:?}"
    );
    assert!(
        labels.contains(&(raid, false, "Cast Test Raid")),
        "{labels:?}"
    );
    assert!(
        !labels.contains(&(raid, false, "Play Test Raid")),
        "{labels:?}"
    );
    assert!(labels.contains(&(pathway, false, "Play Test Bright Pathway")));
    assert!(labels.contains(&(pathway, true, "Play Test Grim Pathway")));
    for c in &playable.cards {
        apply(&s, c.action.clone(), &ApplyFlags::NONE).unwrap();
    }
}

const DISCOVERY: OracleId = OracleId::from_static("test-discovery");

/// "Test Discovery" {0} sorcery: "You may play lands and cast spells from
/// among cards in exile."
fn discovery() -> CardDefinition {
    CardDefinition::sorcery(DISCOVERY, "Test Discovery", "{0}").spell(
        vec![],
        Effect::cast_any_number(
            Objects::Matching(ObjectFilter::in_zone(FilterZone::Exile)),
            false,
        )
        .playing_lands(),
    )
}

fn in_exile(s: &GameState, card: &OracleId) -> ObjectId {
    s.exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap()
}

#[test]
fn playing_lands_from_among_cards_offers_a_modal_cards_land_face() {
    // Rule 712.9 (release notes): "play lands ... from among them" lets a
    // spell // land card be played by its land face, or cast.
    let s = Scenario::new()
        .card_in_hand(P0, discovery())
        .card_in_exile(P0, raid())
        .build();
    let s = resolve_top(&cast(&s, P0, &DISCOVERY, vec![], Payment::from_pool()));
    let raid = in_exile(&s, &RAID);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, lands, .. },
            ..
        }) => {
            assert_eq!(cards, &vec![raid]);
            assert_eq!(lands, &vec![raid]);
        }
        other => panic!("expected the play choice, got {other:?}"),
    }
    assert!(play_face(&s, raid, false).is_err());
    let s = play_face(&s, raid, true).unwrap();
    assert_eq!(face_name(&s, on_battlefield(&s, &RAID)), "Test Plateau");
}

const UNEARTH: OracleId = OracleId::from_static("test-unearth-land");

/// "Test Unearth" {0} sorcery: "You may play a land card from exile."
/// (`Effect::PlayLand`, as Djinn of Wishes plays the revealed land.)
fn unearth() -> CardDefinition {
    CardDefinition::sorcery(UNEARTH, "Test Unearth", "{0}").spell(
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::PlayLand(Objects::Matching(ObjectFilter::in_zone(
                FilterZone::Exile,
            )))),
        },
    )
}

#[test]
fn an_effect_playing_a_land_lets_the_player_choose_its_land_face() {
    // Rule 712.9: playing a land // land card, its player chooses the face.
    let s = Scenario::new()
        .card_in_hand(P0, unearth())
        .card_in_exile(P0, pathway())
        .build();
    let s = resolve_top(&cast(&s, P0, &UNEARTH, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let pathway = in_exile(&s, &PATHWAY);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { lands, .. },
            ..
        }) if lands == &vec![pathway]
    ));
    assert!(queries::pending_description(&s).is_some());
    let s = play_face(&s, pathway, true).unwrap();
    assert!(matches!(s.pending, Some(Decision::EnterChoice { .. })));
    let s = option(&s, P0, 0);
    let land = on_battlefield(&s, &PATHWAY);
    assert_eq!(face_name(&s, land), "Test Grim Pathway");
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.lands_played_this_turn(P0), 1);
}

const HOARDER: OracleId = OracleId::from_static("test-hoarder");

/// "Test Hoarder": "{0}, Exile any number of cards from your graveyard:
/// Transform this."; back face "Test Hoard": "As this transforms into Test
/// Hoard, return a card exiled with it to its owner's hand."
fn hoarder() -> CardDefinition {
    let back = CardDefinition::creature(HOARDER, "Test Hoard", "", &["Horror"], 3, 3)
        .with_color_indicator(&[Color::Black])
        .with_ability(Ability::as_transforms_into(Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_exile().exiled_with_source(),
                1,
            )
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ])));
    CardDefinition::creature(HOARDER, "Test Hoarder", "{1}{B}", &["Human"], 1, 1)
        .with_ability(Ability::activated(
            vec![
                mana("{0}"),
                Cost::ExileAnyNumber {
                    filter: ObjectFilter::card_in_graveyard().you_control(),
                    together: vec![],
                },
            ],
            vec![],
            Effect::Transform(Objects::This),
        ))
        .with_back_face(back)
}

#[test]
fn a_permanent_transforming_by_its_own_ability_chooses_as_it_transforms() {
    // Rules 406.6 / 607.2a: cards its cost exiled are exiled with it;
    // 701.27i: "as this transforms into" applies while it transforms, here
    // during its own ability's resolution, so its controller chooses then.
    let s = Scenario::new()
        .permanent(P0, hoarder())
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let id = on_battlefield(&s, &HOARDER);
    let cards: Vec<ObjectId> = [GRIZZLY_BEARS, SERRA_ANGEL]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let payment = Payment {
        additional: cards.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], payment).unwrap());
    assert_eq!(face_name(&s, id), "Test Hoard");
    assert!(s.pending.is_some(), "asks which exiled card");
    let angel = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Exile && o.card.name == "Serra Angel")
        .unwrap()
        .id;
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// "{0}: Transform this." on each face, before "{0}: You gain [n] life.
/// Activate only once each turn."
fn once_each_turn_on_both_faces() -> CardDefinition {
    let id = || OracleId::new("test-once-a-turn");
    let gain = |n| Ability::activated_once_per_turn(vec![], vec![], Effect::gain_life(n));
    CardDefinition::creature(id(), "Test Day", "{1}", &["Human"], 1, 1)
        .with_ability(transform_this("{0}"))
        .with_ability(gain(1))
        .with_back_face(
            CardDefinition::creature(id(), "Test Night", "", &["Werewolf"], 2, 2)
                .with_ability(transform_this("{0}"))
                .with_ability(gain(10)),
        )
}

/// Rule 602.5b: "activate only once each turn" is about that ability: one
/// face's is used up, not the other's, and stays so if it turns back.
#[test]
fn each_face_keeps_its_own_once_each_turn_abilities() {
    let s = Scenario::new()
        .permanent(P0, once_each_turn_on_both_faces())
        .build();
    let id = s.battlefield[0];
    let use_it = |s: &GameState, i: usize| activate(s, P0, id, i, vec![], Payment::default());
    let s = resolve_top(&use_it(&s, 1).unwrap());
    assert!(use_it(&s, 1).is_err());
    let s = resolve_top(&use_it(&s, 0).unwrap());
    assert_eq!(s.characteristics(id).unwrap().name, "Test Night");
    let s = resolve_top(&use_it(&s, 1).expect("the back face's own ability"));
    assert_eq!(s.player(P0).life, 31);
    assert!(use_it(&s, 1).is_err());
    let s = resolve_top(&use_it(&s, 0).unwrap());
    assert_eq!(s.characteristics(id).unwrap().name, "Test Day");
    assert!(use_it(&s, 1).is_err(), "used this turn already");
}

/// Rules 712.8 / 613.2a: a permanent that transforms while it's a copy
/// until end of turn has its back face up once that ends.
#[test]
fn transforming_during_a_copy_effect_lasts_beyond_it() {
    let one = |targets, e| Ability::activated(vec![], targets, e);
    let tools = CardDefinition::artifact(OracleId::new("test-tools"), "Test Tools", "{1}")
        .with_ability(one(
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: Default::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ))
        .with_ability(one(
            vec![TargetSpec::creature()],
            Effect::Transform(Objects::Target(0)),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, shifter())
        .permanent(P0, tools)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield_named(P0, "Grizzly Bears").unwrap();
    let id = s.find_on_battlefield_named(P0, "Test Villager").unwrap();
    let tools = s.find_on_battlefield_named(P0, "Test Tools").unwrap();
    let (this, that) = (Target::Object(id), Target::Object(bears));
    let s = resolve_top(&activate(&s, P0, tools, 0, vec![this, that], Payment::default()).unwrap());
    let s = resolve_top(&activate(&s, P0, tools, 1, vec![this], Payment::default()).unwrap());
    assert_eq!(s.characteristics(id).unwrap().name, "Grizzly Bears");
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.characteristics(id).unwrap().name, "Test Werewolf");
}
