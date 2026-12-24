//! Disturb (rule 702.146): "You may cast this card transformed from your
//! graveyard by paying [cost] rather than its mana cost"; the spell has only
//! its back face's characteristics (712.6b) and enters back face up
//! (702.146b).

use crate::common::*;
use mtg_engine::*;

const PEASANT: OracleId = OracleId::from_static("test-disturb-peasant");

/// "Test Peasant" {1}{W} 1/1 Human, disturb {2}{W} // "Test Haunt" 2/2
/// flying Spirit: "If this would be put into a graveyard from anywhere,
/// exile it instead."
fn peasant() -> CardDefinition {
    CardDefinition::creature(PEASANT, "Test Peasant", "{1}{W}", &["Human"], 1, 1)
        .with_ability(Ability::disturb("{2}{W}"))
        .with_back_face(
            CardDefinition::creature(PEASANT, "Test Haunt", "", &["Spirit"], 2, 2)
                .with_color_indicator(&[Color::White])
                .with_keywords(&[Keyword::Flying])
                .with_ability(Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::PutIntoGraveyard {
                        what: ObjectFilter::in_zone(FilterZone::Any).this(),
                    },
                    instead: Instead::Exile,
                })),
        )
}

fn disturb() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disturb),
        ..Payment::from_pool()
    }
}

/// Rules 702.146a-b: cast from the graveyard for its disturb cost, the card
/// is cast transformed, and as it resolves it enters with its back face up.
#[test]
fn a_card_with_disturb_is_cast_transformed_from_the_graveyard() {
    let s = Scenario::new()
        .card_in_graveyard(P0, peasant())
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_graveyard(P0, &PEASANT).unwrap();
    let s = cast_from(&s, P0, card, vec![], disturb()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{2}}{{W}}");
    // Rules 712.6b / 712.6d: the back face's characteristics, the front
    // face's mana value.
    let spell = spell_at(&s, 0);
    let c = s.characteristics(spell).unwrap();
    assert_eq!(c.name, "Test Haunt");
    assert_eq!(c.mana_value(), 2);
    let s = resolve_top(&s);
    let id = s.find_on_battlefield(P0, &PEASANT).unwrap();
    assert_eq!(face_name(&s, id), "Test Haunt");
    assert!(s.has_keyword(id, Keyword::Flying));
}

#[test]
fn disturb_works_only_from_the_graveyard() {
    let s = Scenario::new()
        .card_in_hand(P0, peasant())
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand(P0, &PEASANT).unwrap();
    assert!(cast_from(&s, P0, card, vec![], disturb()).is_err());
    // Its mana cost from the graveyard isn't allowed either.
    let s = Scenario::new()
        .card_in_graveyard(P0, peasant())
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_graveyard(P0, &PEASANT).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
}

#[test]
fn the_back_face_is_exiled_rather_than_put_into_a_graveyard() {
    // Rule 614.1a: "from anywhere": countered on the stack, and dying.
    let counter = CardDefinition::instant(OracleId::new("test-no"), "Test No", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::Counter {
            target: Objects::Target(0),
            exile_instead: None,
        },
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, peasant())
        .card_in_hand(P0, counter)
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_graveyard(P0, &PEASANT).unwrap();
    let s = cast_from(&s, P0, card, vec![], disturb()).unwrap();
    let spell = spell_at(&s, 0);
    let no = s.find_in_hand_named(P0, "Test No").unwrap();
    let s = cast_from(&s, P0, no, vec![Target::Object(spell)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &PEASANT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(PEASANT))
    );
}

#[test]
fn a_card_with_disturb_is_found_by_its_keyword() {
    // Rule 702.146a: "a creature with disturb", "a card with disturb".
    let s = Scenario::new()
        .card_in_graveyard(P0, peasant())
        .graveyard(P0, &[crate::cards::ids::BEAR_CUB])
        .build();
    let with =
        ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Disturb, true);
    assert_eq!(
        s.objects_matching(&with, P0, None),
        vec![s.find_in_graveyard(P0, &PEASANT).unwrap()]
    );
}

#[test]
fn the_playable_query_offers_casting_the_back_face_with_disturb() {
    let s = Scenario::new()
        .card_in_graveyard(P0, peasant())
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_graveyard(P0, &PEASANT).unwrap();
    let playable = queries::playable_cards(&s, P0);
    let offer = playable
        .cards
        .iter()
        .find(|c| c.object == card)
        .expect("offered");
    assert!(offer.transformed);
    assert_eq!(offer.label, "Cast Test Haunt (disturb)");
    apply(&s, offer.action.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(
        playable.cards.iter().filter(|c| c.object == card).count(),
        1
    );
}

/// "{T}: Add {W}. Spend this mana only to pay a disturb cost."
fn observer() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-observer"), "Test Observer", "{0}").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::White]),
                restriction: Some(mtg_engine::mana::ManaRestriction {
                    spells: Some(
                        ObjectFilter::spell().alternative_cost_paid(AlternativeCost::Disturb),
                    ),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ),
    )
}

/// Rules 106.6 / 601.2h / 702.146 / 702.146a: "spend this mana only to pay a disturb
/// cost" is judged by the alternative cost chosen for the spell being cast.
#[test]
fn mana_only_for_a_disturb_cost() {
    // Cast normally ({1}{W}): the restricted mana can't pay the {1}.
    let s = Scenario::new()
        .permanent(P0, observer())
        .card_in_hand(P0, peasant())
        .mana(P0, ManaType::White, 1)
        .build();
    let tap = s.find_on_battlefield_named(P0, "Test Observer").unwrap();
    let card = s.find_in_hand(P0, &PEASANT).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&[tap])).is_err());
    // With disturb ({2}{W}): it can.
    let s = Scenario::new()
        .permanent(P0, observer())
        .card_in_graveyard(P0, peasant())
        .mana(P0, ManaType::White, 2)
        .build();
    let tap = s.find_on_battlefield_named(P0, "Test Observer").unwrap();
    let card = s.find_in_graveyard(P0, &PEASANT).unwrap();
    let cast = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Disturb),
            ..Payment::tap(&[tap])
        },
    );
    assert!(cast.is_ok(), "{cast:?}");
}
