//! Eternalize (rule 702.129) and embalm and eternalize as keywords cards
//! ask about ("a creature card with eternalize or embalm", 702.128a /
//! 702.129a; "whenever you activate an eternalize or embalm ability",
//! 602.2).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn eternal(eternalize: Ability) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-eternal"),
        "Eternal",
        "{1}{W}",
        &["Cat"],
        1,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(eternalize)
}

/// Rule 702.129a: "Eternalize [cost]": from the graveyard, as a sorcery,
/// pay and exile the card to create a token copy of it that's black, 4/4,
/// has no mana cost and is a Zombie in addition to its other types
/// (707.9b).
#[test]
fn rule_702_129a_eternalize_makes_a_black_four_four_zombie_copy() {
    let s = Scenario::new()
        .card_in_graveyard(P0, eternal(Ability::eternalize("{3}{W}")))
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_graveyard_named(P0, "Eternal").unwrap();
    let i = ability_index(&s, card, "Eternalize");
    let after = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.exile.len(), 1, "exiled as a cost");
    let s = resolve_top(&after);
    let token = s.find_on_battlefield_named(P0, "Eternal").unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token);
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(c.mana_cost, None);
    assert!(c.has_subtype("Zombie") && c.has_subtype("Cat"));
    assert!(s.has_keyword(token, Keyword::DoubleStrike));
    assert_eq!((s.power(token), s.toughness(token)), (Some(4), Some(4)));
}

/// Rules 702.129a / 602.5d: "Activate only as a sorcery": not while a
/// spell is on the stack.
#[test]
fn rule_702_129a_eternalize_only_as_a_sorcery() {
    let s = Scenario::new()
        .card_in_graveyard(P0, eternal(Ability::eternalize("{0}")))
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_graveyard_named(P0, "Eternal").unwrap();
    let i = ability_index(&s, card, "Eternalize");
    assert!(activate(&s, P0, card, i, vec![], Payment::default()).is_ok());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert!(activate(&s, P0, card, i, vec![], Payment::default()).is_err());
}

/// Rules 702.129a / 118.8: "Eternalize—{2}{W}{W}, Discard a card": the
/// discard is part of the cost.
#[test]
fn rule_702_129a_an_eternalize_cost_with_a_discard() {
    let s = Scenario::new()
        .card_in_graveyard(
            P0,
            eternal(Ability::eternalize_with(
                "{W}",
                vec![Cost::DiscardCard],
                "{W}, Discard a card",
            )),
        )
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_graveyard_named(P0, "Eternal").unwrap();
    let i = ability_index(&s, card, "Eternalize—{W}, Discard a card");
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, card, i, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let token = s.find_on_battlefield_named(P0, "Eternal").unwrap();
    assert_eq!(s.power(token), Some(4));
}

/// Rules 702.128a / 702.129a / 602.2: "a creature card with eternalize or
/// embalm" (`KeywordAbility`) and "whenever you activate an eternalize or
/// embalm ability" (`ActivatedKeyword`).
#[test]
fn rule_602_2_activating_an_eternalize_or_embalm_ability() {
    let watcher = CardDefinition::creature(
        OracleId::new("test-vizier"),
        "Vizier",
        "{3}{U}",
        &["Human"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::KeywordAbility(ActivatedKeyword::Eternalize)),
                ),
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::KeywordAbility(ActivatedKeyword::Embalm)),
                ),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you activate an eternalize or embalm ability, draw a card."),
    );
    let embalmer = CardDefinition::creature(
        OracleId::new("test-embalmer"),
        "Embalmer",
        "{1}{W}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::embalm("{0}"));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_graveyard(P0, eternal(Ability::eternalize("{0}")))
        .card_in_graveyard(P0, embalmer)
        .graveyard(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let with_either = ObjectFilter::card_in_graveyard().any_of(vec![
        ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Eternalize, true),
        ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Embalm, true),
    ]);
    let eternal = s.find_in_graveyard_named(P0, "Eternal").unwrap();
    let embalmer = s.find_in_graveyard_named(P0, "Embalmer").unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let mut matching = s.objects_matching(&with_either, P0, None);
    matching.sort();
    let mut expected = vec![eternal, embalmer];
    expected.sort();
    assert_eq!(matching, expected);
    assert!(!s.objects_matching(&with_either, P0, None).contains(&bear));
    let hand = s.player(P0).hand.len();
    let i = ability_index(&s, eternal, "Eternalize");
    let s = resolve_top(&activate(&s, P0, eternal, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    let s = resolve_top(&s);
    let i = ability_index(&s, embalmer, "Embalm");
    let s = resolve_top(&activate(&s, P0, embalmer, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}
