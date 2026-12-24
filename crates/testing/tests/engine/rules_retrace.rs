//! Retrace (rule 702.81): Flame Jab.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn rule_702_81a_retrace_casts_from_the_graveyard_by_discarding_a_land_card() {
    // Rule 702.81a: cast from the graveyard with a land card discarded as an
    // additional cost; a nonland card won't do, nor no card at all.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .graveyard(P0, &[FLAME_JAB])
        .hand(P0, &[FOREST, BEAR_CUB])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let jab = s.find_in_graveyard(P0, &FLAME_JAB).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let target = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, jab, target.clone(), Payment::tap(&[mountain])).is_err(),
        "a land card must be discarded"
    );
    let with_discard = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::tap(&[mountain])
    };
    assert!(
        cast_from(&s, P0, jab, target.clone(), with_discard(bear)).is_err(),
        "a nonland card isn't a land card"
    );
    let s = cast_from(&s, P0, jab, target, with_discard(forest)).unwrap();
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    // Not exiled as it resolves (unlike flashback): back in the graveyard,
    // ready to be retraced again.
    assert!(s.find_in_graveyard(P0, &FLAME_JAB).is_some());
}

#[test]
fn rule_702_81a_retrace_costs_nothing_extra_from_the_hand() {
    // Rule 702.81a: the discard is a cost only of casting it from the
    // graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[FLAME_JAB, FOREST])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &FLAME_JAB,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Rules 601.3 / 613.1f: retrace a static ability grants is offered to a
/// client as a printed one is: the card can be cast, and its cost says to
/// discard a land card.
#[test]
fn rule_601_3_a_granted_retrace_is_offered() {
    let grant = CardDefinition::enchantment(OracleId::new("test-grant"), "Grant", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Instant),
            ability: Box::new(Ability::retrace()),
        }));
    let board = |hand: &[OracleId]| {
        Scenario::new()
            .permanent(P0, grant.clone())
            .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .hand(P0, hand)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = board(&[FOREST]);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(queries::can_cast(&s, bolt, false, None));
    let info = queries::cast_info(&s, bolt, false).unwrap();
    assert_eq!(info.costs.len(), 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!queries::can_cast(&s, bears, false, None));
    // No land card to discard.
    let s = board(&[GRIZZLY_BEARS]);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(!queries::can_cast(&s, bolt, false, None));
}

/// Rules 601.2h / 702.51a: "you can't spend mana to cast this spell": mana
/// is refused, creatures tapped for convoke pay, and the client is told.
#[test]
fn rule_601_2h_a_spell_no_mana_can_be_spent_on() {
    let spell = CardDefinition::sorcery(OracleId::new("test-unpaid"), "Unpaid", "{1}{G}")
        .with_ability(Ability::cant_spend_mana_to_cast())
        .with_keywords(&[Keyword::Convoke])
        .spell(vec![], Effect::gain_life(1));
    let board = |bears: &[OracleId]| {
        Scenario::new()
            .card_in_hand(P0, spell.clone())
            .battlefield(P0, bears)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = board(&[GRIZZLY_BEARS]);
    let card = s.find_in_hand_named(P0, "Unpaid").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    assert!(!queries::can_cast(&s, card, false, None));
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(
        info.labels.mana_from.as_deref(),
        Some("You can't spend mana to cast it")
    );
    let s = board(&[GRIZZLY_BEARS, GRIZZLY_BEARS]);
    let card = s.find_in_hand_named(P0, "Unpaid").unwrap();
    assert!(queries::can_cast(&s, card, false, None));
}
