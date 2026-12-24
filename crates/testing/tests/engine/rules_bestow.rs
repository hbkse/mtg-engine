//! Bestow (rule 702.103): cast for its bestow cost, the spell is a
//! bestowed Aura spell with enchant creature (702.103b); with its target
//! gone it resolves as a creature (702.103e), and once unattached it stays
//! on the battlefield as a creature (702.103f).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 1/1 enchantment creature with "Bestow {2}{W}" and "Enchanted creature
/// gets +1/+1 and has flying."
fn eidolon() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-eidolon"),
        "Test Eidolon",
        "{W}",
        &["Spirit"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{2}{W}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}

fn bestowed() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Bestow),
        ..Payment::from_pool()
    }
}

fn position() -> GameState {
    Scenario::new()
        .card_in_hand(P0, eidolon())
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .card_in_hand(P0, bounce())
        .mana(P0, ManaType::White, 3)
        .build()
}

/// P0 casts Murder on `what` and it resolves.
fn destroy_now(s: &GameState, what: ObjectId) -> GameState {
    let mut s = s.clone();
    s.player_mut(P0).mana_pool.add(ManaType::Black, 3);
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    resolve_top(
        &cast_from(
            &s,
            P0,
            murder,
            vec![Target::Object(what)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// "Return target permanent to its owner's hand."
fn bounce() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-bounce"), "Test Bounce", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}

/// P0 casts Test Bounce on `what` and it resolves.
fn bounce_now(s: &GameState, what: ObjectId) -> GameState {
    let bounce = s.find_in_hand_named(P0, "Test Bounce").unwrap();
    resolve_top(
        &cast_from(
            s,
            P0,
            bounce,
            vec![Target::Object(what)],
            Payment::default(),
        )
        .unwrap(),
    )
}

fn cast_bestowed(s: &GameState) -> (GameState, ObjectId) {
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Eidolon").unwrap();
    (
        cast_from(s, P0, card, vec![Target::Object(bear)], bestowed()).unwrap(),
        bear,
    )
}

/// Rules 702.103a-b / 118.9c / 608.3c: cast for its bestow cost, it's an
/// Aura enchantment spell (not a creature spell, and without its creature
/// types, 205.1a) with enchant creature, targeting a creature, with its
/// mana value unchanged; it resolves attached to that creature, a bestowed
/// Aura that isn't a creature, and the creature gets its bonus.
#[test]
fn rule_702_103b_cast_bestowed_it_is_an_aura_spell_and_enters_attached() {
    let (s, bear) = cast_bestowed(&position());
    assert_eq!(s.player(P0).mana_pool.total(), 0, "paid {{2}}{{W}}");
    let spell = s.stack[0].source_object();
    let c = s.characteristics(spell).unwrap();
    assert!(!c.is_creature(), "an Aura spell, not a creature spell");
    assert!(c.types.contains(&CardType::Enchantment));
    assert_eq!(c.subtypes, vec!["Aura".to_string()]);
    assert_eq!(c.mana_value(), 1, "118.9c");
    let s = resolve_top(&s);
    let aura = s.find_on_battlefield_named(P0, "Test Eidolon").unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert!(s.object(aura).unwrap().bestowed);
    assert!(!s.is_creature(aura));
    let c = s.characteristics(bear).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Rule 702.103a: cast normally it's an enchantment creature spell that
/// needs no target and enters as a creature.
#[test]
fn rule_702_103a_cast_normally_it_is_a_creature() {
    let s = position();
    let card = s.find_in_hand_named(P0, "Test Eidolon").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let eidolon = s.find_on_battlefield_named(P0, "Test Eidolon").unwrap();
    assert!(s.is_creature(eidolon));
    assert!(!s.object(eidolon).unwrap().bestowed);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Rules 702.103e / 608.3b: its target gone as it begins to resolve, the
/// bestowed spell ceases to be bestowed and resolves as an enchantment
/// creature spell: it isn't countered, it enters as a creature.
#[test]
fn rule_702_103e_with_its_target_illegal_it_enters_as_a_creature() {
    let (s, bear) = cast_bestowed(&position());
    // The bear leaves before the Eidolon resolves.
    let s = destroy_now(&s, bear);
    let s = resolve_top(&s);
    let eidolon = s.find_on_battlefield_named(P0, "Test Eidolon").unwrap();
    assert!(s.is_creature(eidolon), "it entered as a creature");
    assert!(!s.object(eidolon).unwrap().bestowed);
    assert_eq!(s.object(eidolon).unwrap().attached_to, None);
}

/// Rules 702.103f / 704.5m: when the enchanted creature leaves, the
/// bestowed Aura isn't put into its owner's graveyard: it becomes
/// unattached, ceases to be bestowed, and is an enchantment creature.
#[test]
fn rule_702_103f_unattached_it_stays_as_a_creature() {
    let (s, bear) = cast_bestowed(&position());
    let s = resolve_top(&s);
    let aura = s.find_on_battlefield_named(P0, "Test Eidolon").unwrap();
    let s = destroy_now(&s, bear);
    assert!(s.object(aura).is_some(), "still on the battlefield");
    let o = s.object(aura).unwrap();
    assert!(!o.bestowed);
    assert_eq!(o.attached_to, None);
    assert!(s.is_creature(aura));
    let c = s.characteristics(aura).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
    assert!(c.subtypes.contains(&"Spirit".to_string()));
}

/// Rules 702.103d / 601.3: only its bestowed characteristics are checked
/// as it's cast: "creature spells can't be cast" doesn't stop it (it's an
/// Aura spell), though it stops a normal cast.
#[test]
fn rule_702_103d_cant_cast_creature_spells_doesnt_stop_a_bestowed_cast() {
    let forbid = CardDefinition::enchantment(OracleId::new("test-forbid"), "Test Forbid", "{0}")
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            casters: Who::Any,
        }));
    let s = Scenario::new()
        .card_in_hand(P0, eidolon())
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, forbid)
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Eidolon").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let (s, _) = cast_bestowed(&s);
    assert_eq!(s.stack.len(), 1);
}

/// Rules 702.103d / 601.2f: "Aura spells you cast cost {1} less" applies
/// to a bestowed spell.
#[test]
fn rule_702_103d_an_aura_cost_reduction_applies_to_a_bestowed_spell() {
    let hero = CardDefinition::enchantment(OracleId::new("test-hero"), "Test Hero", "{0}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().subtype("Aura"),
            amount: 1,
            per: None,
        }));
    let s = Scenario::new()
        .card_in_hand(P0, eidolon())
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, hero)
        .mana(P0, ManaType::White, 2)
        .build();
    let (s, _) = cast_bestowed(&s);
    assert_eq!(s.stack.len(), 1, "{{1}}{{W}} paid it");
}

/// Rules 702.103c / 707.10: a copy of a bestowed Aura spell is bestowed:
/// it targets a creature too, and resolves into an Aura (a token).
#[test]
fn rule_702_103c_a_copy_of_a_bestowed_spell_is_bestowed() {
    let copier = CardDefinition::instant(OracleId::new("test-copy-spell"), "Test Echo", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let s = Scenario::new()
        .card_in_hand(P0, eidolon())
        .card_in_hand(P0, copier)
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let (s, bear) = cast_bestowed(&s);
    let spell = s.stack[0].source_object();
    let echo = s.find_in_hand_named(P0, "Test Echo").unwrap();
    let s = cast_from(
        &s,
        P0,
        echo,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    // Rule 707.10c: its controller may choose new targets: creatures.
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Object(bear)]);
    let copy = s.stack[0].source_object();
    assert!(s.object(copy).unwrap().bestowed);
    assert!(!s.characteristics(copy).unwrap().is_creature());
    assert_eq!(s.stack[0].targets, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Test Eidolon")
        .map(|o| o.id)
        .unwrap();
    assert!(
        s.object(token).unwrap().bestowed,
        "a bestowed Aura (702.103c)"
    );
    let s = resolve_top(&s);
    let c = s.characteristics(bear).unwrap();
    assert_eq!((c.power, c.toughness), (Some(4), Some(4)), "two Auras");
}

/// Rule 702.103a (rulings): a bestow card put onto the battlefield other
/// than by being cast bestowed is an enchantment creature; leaving the
/// battlefield, the bestowed Aura is a new object that isn't (400.7).
#[test]
fn rule_702_103a_a_bestow_card_put_onto_the_battlefield_is_a_creature() {
    let (s, _) = cast_bestowed(&position());
    let s = resolve_top(&s);
    let aura = s.find_on_battlefield_named(P0, "Test Eidolon").unwrap();
    let s = bounce_now(&s, aura);
    let card = s.find_in_hand_named(P0, "Test Eidolon").unwrap();
    assert!(!s.object(card).unwrap().bestowed);
    let s = Scenario::new().permanent(P0, eidolon()).build();
    let eidolon = s.find_on_battlefield_named(P0, "Test Eidolon").unwrap();
    assert!(s.is_creature(eidolon));
}

/// Rules 702.103b / 601.2c: a bestowed spell targets the creature it will
/// enchant, so "whenever you cast a spell that targets this creature"
/// (heroic) triggers.
#[test]
fn rule_702_103b_a_bestowed_spell_targets_its_creature() {
    let hero = CardDefinition::creature(
        OracleId::new("test-heroic"),
        "Test Heroic",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever you cast a spell that targets this creature, you gain 2 life."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, eidolon())
        .permanent(P0, hero)
        .mana(P0, ManaType::White, 3)
        .build();
    let target = s.find_on_battlefield_named(P0, "Test Heroic").unwrap();
    let card = s.find_in_hand_named(P0, "Test Eidolon").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Object(target)], bestowed()).unwrap();
    assert_eq!(s.stack.len(), 2, "heroic triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 702.103a: a client is offered the bestowed cast (an action `apply`
/// accepts, targeting a creature) beside the normal one, and the target
/// options of a bestowed cast are the creatures it could enchant.
#[test]
fn rule_702_103a_the_queries_offer_a_bestowed_cast() {
    let s = position();
    let card = s.find_in_hand_named(P0, "Test Eidolon").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plays: Vec<_> = queries::playable_cards(&s, P0)
        .cards
        .into_iter()
        .filter(|p| p.object == card)
        .collect();
    assert_eq!(plays.len(), 2, "cast normally and bestowed");
    let bestowed_play = plays
        .iter()
        .find(|p| p.label.contains("bestowed"))
        .expect("the bestowed cast is offered");
    let after = apply(&s, bestowed_play.action.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(after.stack[0].targets, vec![Target::Object(bear)]);
    let options =
        queries::target_options(&s, P0, &queries::TargetQuery::spell(card).bestowed(true)).unwrap();
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].legal, vec![Target::Object(bear)]);
    assert!(
        queries::target_options(&s, P0, &queries::TargetQuery::spell(card))
            .unwrap()
            .is_empty(),
        "cast normally it has no target"
    );
}

/// Rules 601.3b / 702.103b / 702.5a: "you may cast Aura spells with enchant
/// creature as though they had flash" lets a card with bestow be cast then
/// for its bestow cost, as the Aura spell it would be, and not as a
/// creature.
#[test]
fn rule_601_3b_an_aura_flash_permission_covers_a_bestowed_spell() {
    let shaman = CardDefinition::enchantment(OracleId::new("test-shaman"), "Shaman", "{0}")
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell()
                .subtype("Aura")
                .with_enchant(ObjectFilter::creature()),
        }));
    let on_their_turn = |permission: bool| {
        let mut s = Scenario::new()
            .active_player(P1)
            .card_in_hand(P0, eidolon())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 3);
        if permission {
            s = s.permanent(P0, shaman.clone());
        }
        act(&s.build(), GameAction::pass(P1))
    };
    let cast = |s: &GameState, bestow: bool| {
        let card = s.player(P0).hand[0];
        let bear = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        if bestow {
            cast_from(s, P0, card, vec![Target::Object(bear)], bestowed())
        } else {
            cast_from(s, P0, card, vec![], Payment::from_pool())
        }
    };
    assert!(cast(&on_their_turn(false), true).is_err());
    assert!(cast(&on_their_turn(true), true).is_ok());
    assert!(cast(&on_their_turn(true), false).is_err());
}

/// Rule 118.9: a card is castable when only its bestow cost can be paid, and
/// a client is offered that cast alone.
#[test]
fn a_card_castable_only_for_its_bestow_cost() {
    let dear = CardDefinition::creature(
        OracleId::new("test-dear-eidolon"),
        "Dear Eidolon",
        "{6}{W}",
        &["Spirit"],
        1,
        1,
    )
    .bestow("{0}");
    let s = Scenario::new()
        .card_in_hand(P0, dear)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Dear Eidolon").unwrap();
    assert!(queries::can_cast(&s, card, false, None));
    let plays = queries::playable_cards(&s, P0).cards;
    assert_eq!(plays.len(), 1, "{plays:?}");
    let GameAction::CastSpell { payment, .. } = &plays[0].action else {
        panic!("a cast")
    };
    assert_eq!(payment.alternative, Some(AlternativeCost::Bestow));
}

/// Rules 702.103a / 701.59a / 601.3: "Bestow—{R}, Collect evidence 6" and
/// "You may cast this card from your graveyard using its bestow ability":
/// from there only bestowed, for {R} and six or more mana value of other
/// cards from the graveyard; from the hand either way.
#[test]
fn bestowed_from_the_graveyard_by_collecting_evidence() {
    let phoenix = CardDefinition::creature(
        OracleId::new("test-phoenix"),
        "Test Phoenix",
        "{2}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow_with("{R}", vec![Cost::CollectEvidence(Amount::Fixed(6))])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::bestow_from_graveyard());
    let position = |from_hand: bool, evidence: &[OracleId], red: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .graveyard(P0, evidence)
            .mana(P0, ManaType::Red, red);
        match from_hand {
            true => s.card_in_hand(P0, phoenix.clone()),
            false => s.card_in_graveyard(P0, phoenix.clone()),
        }
        .build()
    };
    let evidence_of = |cards: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::CollectEvidence(cards)],
        ..bestowed()
    };
    let s = position(false, &[SERRA_ANGEL, SAVANNAH_LIONS], 3);
    let card = s.find_in_graveyard_named(P0, "Test Phoenix").unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bear = bf(&s, P0, &BEAR_CUB);
    let on = |s: &GameState, payment| cast_from(s, P0, card, vec![Target::Object(bear)], payment);
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "not for its mana cost from the graveyard"
    );
    assert!(on(&s, bestowed()).is_err(), "no evidence");
    assert!(on(&s, evidence_of(vec![angel])).is_err(), "five isn't six");
    assert!(
        on(&s, evidence_of(vec![angel, card])).is_err(),
        "not itself"
    );
    let cast = on(&s, evidence_of(vec![angel, lions])).unwrap();
    assert_eq!(cast.player(P0).mana_pool.total(), 2, "{{R}}");
    assert_eq!(cast.exile.len(), 2);
    let done = resolve_top(&cast);
    assert_eq!(pt(&done, bear), (4, 4));

    // What a client is offered: only bestowed, with the evidence to name.
    let info = queries::cast_info(&s, card, false).unwrap();
    let [option] = info.keyword_costs.as_slice() else {
        panic!("only bestow: {:?}", info.keyword_costs);
    };
    assert_eq!(option.alternative, AlternativeCost::Bestow);
    assert!(option.required);
    assert_eq!(
        option.costs[0].kind,
        queries::CostChoiceKind::CollectEvidence
    );
    assert_eq!(option.costs[0].candidates.len(), 2);
    assert_eq!(option.cost, "{R}, Collect evidence 6");
    assert!(queries::can_cast(&s, card, false, None));
    assert_eq!(
        queries::playable_cards(&s, P0)
            .cards
            .iter()
            .filter(|c| c.object == card)
            .count(),
        1,
        "once, bestowed"
    );
    let few = position(false, &[SERRA_ANGEL], 3);
    let card = few.find_in_graveyard_named(P0, "Test Phoenix").unwrap();
    assert!(!queries::can_cast(&few, card, false, None));

    // From the hand, for either cost.
    let s = position(true, &[SERRA_ANGEL, SAVANNAH_LIONS], 3);
    let card = s.find_in_hand_named(P0, "Test Phoenix").unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    assert!(!info.keyword_costs[0].required);
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}
