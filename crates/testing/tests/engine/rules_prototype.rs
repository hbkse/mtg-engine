//! Prototype (rules 702.160, 719): casting a prototype card prototyped,
//! the characteristics of the spell and the permanent it becomes, copies
//! of them, the card in every other zone, and what the client queries
//! offer. A test prototype card ({6} 5/5 colorless Golem, prototype
//! {1}{G} 2/3) is the vehicle.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A {6} 5/5 colorless artifact creature with "Prototype {1}{G} — 2/3".
fn golem() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-prototype-golem"),
        "Test Prototype Golem",
        "{6}",
        &["Golem"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
    .with_prototype("{1}{G}", 2, 3)
}

/// A {9} 7/7 colorless Shapeshifter with "Prototype {2}{U}{U} — 3/3" that
/// "may enter as a copy of an artifact or creature you control, except
/// it's an artifact creature in addition to its other types, and its power
/// and toughness are equal to this creature's power and toughness".
fn metamorph() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-prototype-metamorph"),
        "Test Metamorph",
        "{9}",
        &["Shapeshifter"],
        7,
        7,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{2}{U}{U}", 3, 3)
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature()
            .with_type(CardType::Artifact)
            .you_control(),
        except: CopyExceptions {
            add_types: vec![CardType::Artifact, CardType::Creature],
            own_power_toughness: true,
            ..Default::default()
        },
        then: None,
    }))
}

fn cast_prototyped(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card).prototyped().build(),
        &ApplyFlags::NONE,
    )
}

fn in_hand(s: &GameState) -> ObjectId {
    s.find_in_hand_named(P0, "Test Prototype Golem").unwrap()
}

fn golem_on_battlefield(s: &GameState) -> ObjectId {
    s.find_on_battlefield_named(P0, "Test Prototype Golem")
        .unwrap()
}

/// What the tests read of an object: power, toughness, mana value, colors.
fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>, u32, Vec<Color>) {
    let c = s.characteristics(id).unwrap();
    (c.power, c.toughness, c.mana_value(), c.colors.clone())
}

/// A prototyped Test Golem on P0's battlefield, cast (paid with green) and
/// resolved, in the position `more` adds to.
fn prototyped_golem(more: impl FnOnce(Scenario) -> Scenario) -> GameState {
    let s = more(Scenario::new().card_in_hand(P0, golem())).build();
    let payment = Payment {
        mana_sources: s
            .battlefield
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name == "Forest")
            .map(|source| ManaSource::new(source, 0, None))
            .collect(),
        ..Payment::default()
    };
    let s = apply(
        &s,
        GameAction::cast(P0, in_hand(&s))
            .prototyped()
            .payment(payment)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    resolve_top(&s)
}

/// Rules 719.3 / 719.3a / 719.3b / 105.2 / 202.3 / 719.5: cast prototyped,
/// the spell and the permanent it becomes have only the prototype's mana
/// cost (its mana value 2), power and toughness, and are green; its types,
/// subtypes and abilities stay the card's.
#[test]
fn a_prototyped_spell_and_permanent_have_the_prototypes_values() {
    let s = Scenario::new()
        .card_in_hand(P0, golem())
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_prototyped(&s, in_hand(&s)).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{1}}{{G}} paid");
    let spell = spell_at(&s, 0);
    assert_eq!(stats(&s, spell), (Some(2), Some(3), 2, vec![Color::Green]));
    assert!(s.object(spell).unwrap().card.is_prototyped);
    let s = resolve_top(&s);
    let golem = golem_on_battlefield(&s);
    assert_eq!(stats(&s, golem), (Some(2), Some(3), 2, vec![Color::Green]));
    let c = s.characteristics(golem).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.is_creature());
    assert_eq!(c.subtypes, vec!["Golem".to_string()]);
    assert!(s.has_keyword(golem, Keyword::Trample));
    assert!(c.is_prototyped, "it was cast prototyped");
}

/// Rule 719.4: cast normally, it has only its normal characteristics:
/// {6}, 5/5, colorless; its normal cost can't be paid with the prototype's
/// mana.
#[test]
fn cast_normally_it_has_its_normal_characteristics() {
    let s = Scenario::new()
        .card_in_hand(P0, golem())
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(matches!(
        cast_from(&s, P0, in_hand(&s), vec![], Payment::from_pool()),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    let s = Scenario::new()
        .card_in_hand(P0, golem())
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast_from(&s, P0, in_hand(&s), vec![], Payment::from_pool()).unwrap());
    let golem = golem_on_battlefield(&s);
    assert_eq!(stats(&s, golem), (Some(5), Some(5), 6, vec![]));
    assert!(!s.characteristics(golem).unwrap().is_prototyped);
}

/// Rules 702.160 / 702.160a: only a card with prototype can be cast prototyped.
#[test]
fn a_card_without_prototype_cant_be_cast_prototyped() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        cast_prototyped(&s, bear),
        Err(InvalidAction::InvalidChoice { .. })
    ));
}

/// Rule 719.4: a prototyped permanent that leaves the battlefield is the
/// card with its normal characteristics in its new zone.
#[test]
fn a_prototyped_permanent_returned_to_hand_is_the_card_again() {
    let s = prototyped_golem(|sc| {
        sc.battlefield(P0, &[FOREST, FOREST])
            .hand(P1, &[UNSUMMON])
            .mana(P1, ManaType::Blue, 1)
    });
    let golem = golem_on_battlefield(&s);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &UNSUMMON,
        vec![Target::Object(golem)],
        Payment::from_pool(),
    ));
    let card = in_hand(&s);
    assert_eq!(stats(&s, card), (Some(5), Some(5), 6, vec![]));
    let obj = s.object(card).unwrap();
    assert!(!obj.card.is_prototyped);
    assert!(obj.original_card.is_none());
}

/// Rule 719.4: a prototyped spell that's countered goes to the graveyard
/// as the card with its normal characteristics.
#[test]
fn a_countered_prototyped_spell_is_the_card_in_the_graveyard() {
    let s = Scenario::new()
        .card_in_hand(P0, golem())
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast_prototyped(&s, in_hand(&s)).unwrap();
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    let card = s.player(P0).graveyard[0];
    assert_eq!(stats(&s, card), (Some(5), Some(5), 6, vec![]));
}

/// Rule 719.3d: a token copy of a prototyped permanent has the prototype's
/// mana cost, power, toughness and colors.
#[test]
fn a_token_copy_of_a_prototyped_permanent_is_prototyped() {
    let s = prototyped_golem(|sc| {
        sc.battlefield(P0, &[FOREST, FOREST])
            .hand(P0, &[RITE_OF_REPLICATION])
            .mana(P0, ManaType::Blue, 4)
    });
    let golem = golem_on_battlefield(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITE_OF_REPLICATION,
        vec![Target::Object(golem)],
        Payment::from_pool(),
    ));
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|id| *id != golem && s.object(*id).unwrap().card.name == "Test Prototype Golem")
        .expect("a token copy");
    assert_eq!(stats(&s, token), (Some(2), Some(3), 2, vec![Color::Green]));
    assert!(s.characteristics(token).unwrap().is_prototyped);
}

/// Rule 719.3d: a permanent entering as a copy of a prototyped permanent
/// (Clone) copies the prototype's values.
#[test]
fn a_clone_of_a_prototyped_permanent_is_prototyped() {
    let s = prototyped_golem(|sc| {
        sc.battlefield(P0, &[FOREST, FOREST])
            .hand(P0, &[CLONE])
            .mana(P0, ManaType::Blue, 4)
    });
    let golem = golem_on_battlefield(&s);
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![golem]);
    let copy = s
        .battlefield
        .iter()
        .copied()
        .find(|id| *id != golem && s.object(*id).unwrap().card.name == "Test Prototype Golem")
        .expect("Clone entered as a copy");
    assert_eq!(stats(&s, copy), (Some(2), Some(3), 2, vec![Color::Green]));
}

/// Rule 719.3c: a copy of a prototyped spell is a prototyped spell too,
/// and the token it becomes keeps the prototype's values.
#[test]
fn a_copy_of_a_prototyped_spell_is_prototyped() {
    let copier = CardDefinition::instant(
        OracleId::new("test-copy-creature-spell"),
        "Test Echo",
        "{U}",
    )
    .spell(vec![TargetSpec::creature_spell()], Effect::copy_spell(0));
    let s = Scenario::new()
        .card_in_hand(P0, golem())
        .card_in_hand(P0, copier)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast_prototyped(&s, in_hand(&s)).unwrap();
    let spell = spell_at(&s, 0);
    let echo = s.find_in_hand_named(P0, "Test Echo").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            echo,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let copy = spell_at(&s, 1);
    assert_ne!(copy, spell);
    assert!(s.object(copy).unwrap().is_copy);
    assert_eq!(stats(&s, copy), (Some(2), Some(3), 2, vec![Color::Green]));
    let s = resolve_top(&s);
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("the copy became a token");
    assert_eq!(stats(&s, token), (Some(2), Some(3), 2, vec![Color::Green]));
}

/// Rules 707.9b / 719.3b: "its power and toughness are equal
/// to this creature's power and toughness": entering as a copy, it keeps
/// its own power and toughness: 3/3 cast prototyped, 7/7 cast normally.
#[test]
fn a_copy_exception_keeps_its_own_power_and_toughness() {
    for (prototyped, pt) in [(true, 3), (false, 7)] {
        let s = Scenario::new()
            .card_in_hand(P0, metamorph())
            .battlefield(P0, &[ORNITHOPTER])
            .mana(P0, ManaType::Blue, 9)
            .build();
        let card = s.find_in_hand_named(P0, "Test Metamorph").unwrap();
        let original = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
        let action = GameAction::cast(P0, card).prototyped_if(prototyped).build();
        let s = resolve_top(&act(&s, action));
        let s = choose(&s, P0, vec![original]);
        let copy = s
            .battlefield
            .iter()
            .copied()
            .find(|id| *id != original)
            .unwrap();
        let c = s.characteristics(copy).unwrap();
        assert_eq!(c.name, s.object(original).unwrap().card.name);
        assert_eq!((c.power, c.toughness), (Some(pt), Some(pt)));
        assert!(c.has_type(CardType::Artifact) && c.is_creature());
    }
}

/// The client queries: a card castable only prototyped can be cast
/// (`can_cast`, `cast_action` builds the prototyped cast), `cast_info`
/// offers the prototype with its cost, power and toughness, and
/// `auto_payment` pays a prototyped cast from lands.
#[test]
fn queries_offer_casting_prototyped() {
    let s = Scenario::new()
        .card_in_hand(P0, golem())
        .battlefield(P0, &[FOREST, FOREST])
        .build();
    let card = in_hand(&s);
    assert!(queries::can_cast(&s, card, false, None));
    assert!(queries::can_cast_prototyped(&s, card));
    let action = queries::cast_action(&s, card, false, None).unwrap();
    assert!(matches!(
        action,
        GameAction::CastSpell {
            prototyped: true,
            ..
        }
    ));
    let info = queries::cast_info(&s, card, false).unwrap();
    let prototype = info.prototype.expect("prototype offered");
    assert_eq!(
        (
            prototype.cost.as_str(),
            prototype.power,
            prototype.toughness
        ),
        ("{1}{G}", 2, 3)
    );
    // The engine words the option.
    assert_eq!(prototype.label, "Cast prototyped, {1}{G} 2/3");
    assert!(prototype.castable);
    let paid = queries::auto_payment(&s, &GameAction::cast(P0, card).prototyped().build()).unwrap();
    let s = resolve_top(&act(&s, paid));
    assert_eq!(stats(&s, golem_on_battlefield(&s)).0, Some(2));

    // A card without prototype offers none.
    let s = Scenario::new().hand(P0, &[BEAR_CUB]).build();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        queries::cast_info(&s, bear, false)
            .unwrap()
            .prototype
            .is_none()
    );
    assert!(!queries::can_cast_prototyped(&s, bear));
}
