//! Madness (rule 702.35): a card with madness discarded from a hand is
//! discarded into exile (702.35a: still a discard), and its trigger lets
//! its owner cast it for the madness cost (702.35b: an alternative cost) as
//! the trigger resolves, or else puts it into their graveyard.

use crate::common::*;
use mtg_engine::effect::OfferedCost;
use mtg_engine::*;

/// A sorcery with madness: "Test Frenzy {4}{R}: Draw two cards. Madness
/// {R}".
fn test_frenzy() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-frenzy"), "Test Frenzy", "{4}{R}")
        .spell(vec![], Effect::draw(2))
        .with_ability(Ability::madness("{R}"))
}

/// P0 with the discarder, Test Frenzy in hand and one red mana, having
/// discarded Test Frenzy with the discarder: the madness trigger is on the
/// stack.
fn discarded_frenzy() -> GameState {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .card_in_hand(P0, test_frenzy())
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let frenzy = s.find_in_hand_named(P0, "Test Frenzy").unwrap();
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    activate(
        &s,
        P0,
        discarder,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(frenzy)],
            ..Payment::default()
        },
    )
    .unwrap()
}

fn frenzy_in(s: &GameState, ids: impl IntoIterator<Item = ObjectId>) -> Option<ObjectId> {
    ids.into_iter()
        .find(|&id| s.object(id).is_some_and(|o| o.card.name == "Test Frenzy"))
}

/// Rules 702.35 / 702.35a: discarded into exile, still a discard; the trigger offers
/// the cast for the madness cost (an alternative cost, 702.35b), which is
/// cast as it resolves (608.2g: a sorcery, with the discarder's ability on
/// the stack).
#[test]
fn madness_discards_into_exile_and_casts_for_the_madness_cost() {
    let s = discarded_frenzy();
    let exiled = frenzy_in(&s, s.exile.clone()).expect("discarded into exile");
    assert_eq!(
        s.stack.len(),
        2,
        "the madness trigger above the discarder's ability"
    );
    let s = resolve_top(&s);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble {
                card,
                optional: true,
                cost: Some(OfferedCost { alternative: AlternativeCost::Madness, .. }),
                ..
            },
            ..
        }) if *card == exiled
    ));
    // The queries offer it: castable, optional, for {R} with madness.
    let offer = queries::pending_cast(&s).expect("a cast is offered");
    assert_eq!(offer.castable, vec![exiled]);
    assert!(!offer.required);
    assert_eq!(offer.alternative, Some(AlternativeCost::Madness));
    assert_eq!(offer.mana.as_deref(), Some("{R}"));
    // Not for its mana cost.
    assert!(cast_from(&s, P0, exiled, vec![], Payment::from_pool()).is_err());
    let madness = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, exiled, vec![], madness).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{R}}");
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
    assert!(frenzy_in(&s, s.player(P0).graveyard.clone()).is_some());
}

/// Rule 702.35a: "If that player doesn't, they put this card into their
/// graveyard."
#[test]
fn madness_declined_puts_the_card_into_the_graveyard() {
    let s = resolve_top(&discarded_frenzy());
    let s = option(&s, P0, 0);
    assert!(frenzy_in(&s, s.exile.clone()).is_none());
    assert!(frenzy_in(&s, s.player(P0).graveyard.clone()).is_some());
}

/// Rule 702.35b: the madness cost is available only as the trigger
/// resolves: not from exile before it, and a card exiled otherwise isn't
/// offered.
#[test]
fn madness_cost_only_through_its_trigger() {
    let s = discarded_frenzy();
    let exiled = frenzy_in(&s, s.exile.clone()).unwrap();
    let madness = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, exiled, vec![], madness).is_err());
}

/// Rule 702.35a: discarding it into exile is still discarding it:
/// "whenever you discard a card" triggers.
#[test]
fn madness_is_still_a_discard() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(Trigger::discards(Who::You), vec![], Effect::gain_life(5))
                .with_text("Whenever you discard a card, you gain 5 life."),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, discarder())
        .card_in_hand(P0, test_frenzy())
        .build();
    let frenzy = s.find_in_hand_named(P0, "Test Frenzy").unwrap();
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let mut s = activate(
        &s,
        P0,
        discarder,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(frenzy)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(frenzy_in(&s, s.exile.clone()).is_some());
    assert_eq!(s.stack.len(), 3, "the discarder, madness and the watcher");
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            option(&s, P0, 0)
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P0).life, 20 + 1 + 5);
    assert!(frenzy_in(&s, s.player(P0).graveyard.clone()).is_some());
}

/// Rules 702.35a / 613.1f / 118.9: madness granted to cards in a hand by a
/// static ability ("each Vampire creature card you own [in your hand] has
/// madness; the madness cost is equal to its mana cost"):
/// the discarded Vampire is exiled and may be cast for its mana cost as an
/// alternative cost; a card the ability doesn't cover is discarded as
/// usual.
#[test]
fn rule_702_35a_granted_madness_with_a_cost_equal_to_its_mana_cost() {
    let gorger = CardDefinition::creature(
        OracleId::new("test-gorger"),
        "Test Gorger",
        "{R}",
        &["Vampire"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            .subtype("Vampire")
            .you_own(),
        ability: Box::new(Ability::madness_equal_to_mana_cost()),
    }));
    let vampire = CardDefinition::creature(
        OracleId::new("test-vampire"),
        "Test Vampire",
        "{1}{B}",
        &["Vampire"],
        2,
        2,
    );
    let human = CardDefinition::creature(
        OracleId::new("test-human"),
        "Test Human",
        "{1}{W}",
        &["Human"],
        2,
        2,
    );
    let s = Scenario::new()
        .permanent(P0, discarder())
        .permanent(P0, gorger)
        .card_in_hand(P0, vampire)
        .card_in_hand(P0, human)
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 3)
        .build();
    let discard = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
        activate(
            s,
            P0,
            discarder,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(card)],
                ..Payment::default()
            },
        )
        .unwrap()
    };
    let h = discard(&s, "Test Human");
    assert!(h.find_in_graveyard_named(P0, "Test Human").is_some());
    let v = discard(&s, "Test Vampire");
    let exiled = v
        .exile
        .iter()
        .copied()
        .find(|id| v.object(*id).unwrap().card.name == "Test Vampire")
        .expect("discarded into exile");
    let v = resolve_top(&v);
    let offer = queries::pending_cast(&v).expect("a cast is offered");
    assert_eq!(offer.alternative, Some(AlternativeCost::Madness));
    assert_eq!(offer.mana.as_deref(), Some("{1}{B}"));
    let madness = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    let v = cast_from(&v, P0, exiled, vec![], madness).unwrap();
    assert!(v.player(P0).mana_pool.is_empty(), "paid {{1}}{{B}}");
}

/// Rules 702.35a / 118.9 / 119.4: "Madness—{R}, Pay 3 life": the madness
/// cost includes both, and a player without the life can't cast it. Cast
/// any other way, it costs no life.
#[test]
fn rule_702_35a_a_madness_cost_that_is_not_only_mana() {
    let bargain = CardDefinition::sorcery(OracleId::new("test-bargain"), "Test Bargain", "{4}{R}")
        .spell(vec![], Effect::draw(2))
        .with_madness_costs("{R}", vec![Cost::PayLife(3)]);
    let at = |life: i32| {
        Scenario::new()
            .permanent(P0, discarder())
            .card_in_hand(P0, bargain.clone())
            .mana(P0, ManaType::Red, 5)
            .life(P0, life)
            .unknown_library(P0, 3)
            .build()
    };
    let discarded = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Bargain").unwrap();
        let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::default()
        };
        let s = resolve_top(&activate(s, P0, discarder, 0, vec![], payment).unwrap());
        (s.exile[0], s)
    };
    let madness = || Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    let (card, s) = discarded(&at(10));
    let offer = queries::pending_cast(&s).expect("a cast is offered");
    assert_eq!(offer.castable, vec![card]);
    assert_eq!(offer.alternative, Some(AlternativeCost::Madness));
    let s = cast_from(&s, P0, card, vec![], madness()).unwrap();
    assert_eq!(s.player(P0).life, 7);
    assert_eq!(s.player(P0).mana_pool.total(), 4, "{{R}} and the life");

    // Not with less life than that.
    let (card, s) = discarded(&at(2));
    assert!(cast_from(&s, P0, card, vec![], madness()).is_err());
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard_named(P0, "Test Bargain").is_some());

    // From the hand for its mana cost, no life is paid.
    let s = at(10);
    let card = s.find_in_hand_named(P0, "Test Bargain").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).life, 10);
}
