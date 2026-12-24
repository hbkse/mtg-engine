//! Escape (rule 702.138): "Escape [cost]" means "You may cast this card from
//! your graveyard by paying [cost] rather than paying its mana cost"; a
//! spell or permanent "escaped" if it was cast from a graveyard with an
//! escape ability (702.138b); "escapes with [counters]" (702.138c).

use crate::common::*;
use mtg_engine::*;

const HYDRA: OracleId = OracleId::from_static("test-escape-hydra");
const RECALL: OracleId = OracleId::from_static("test-escape-recall");
const BREACH: OracleId = OracleId::from_static("test-escape-breach");
const TITAN: OracleId = OracleId::from_static("test-escape-titan");

/// "Test Hydra" {2}{G} 2/2: "Escape—{G}, Exile two other cards from your
/// graveyard. This creature escapes with two +1/+1 counters on it."
fn hydra() -> CardDefinition {
    CardDefinition::creature(HYDRA, "Test Hydra", "{2}{G}", &["Hydra"], 2, 2)
        .with_ability(Ability::escape("{G}", 2))
        .with_ability(Ability::escapes_with_counters(
            CounterKind::PlusOnePlusOne,
            2,
        ))
}

/// "Test Recall" {1}{U} sorcery: "Draw a card. Escape—{U}, Exile two other
/// cards from your graveyard."
fn recall() -> CardDefinition {
    CardDefinition::sorcery(RECALL, "Test Recall", "{1}{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::escape("{U}", 2))
}

/// "Test Titan" {1}{B} 4/4: "When this creature enters, sacrifice it unless
/// it escaped. Escape—{B}, Exile one other card from your graveyard."
fn titan() -> CardDefinition {
    CardDefinition::creature(TITAN, "Test Titan", "{1}{B}", &["Giant"], 4, 4)
        .with_ability(
            Ability::when_enters(Effect::when(
                Condition::Not(Box::new(Condition::escaped())),
                Effect::sacrifice(Objects::This),
            ))
            .with_text("When this creature enters, sacrifice it unless it escaped."),
        )
        .with_ability(Ability::escape("{B}", 1))
}

/// "Test Breach" {1}{R} enchantment: "Each nonland card in your graveyard
/// has escape. The escape cost is equal to the card's mana cost plus exile
/// three other cards from your graveyard."
fn breach() -> CardDefinition {
    CardDefinition::enchantment(BREACH, "Test Breach", "{1}{R}").with_ability(Ability::Static(
        StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .not_type(CardType::Land),
            ability: Box::new(Ability::escape_equal_to_mana_cost(3)),
        },
    ))
}

fn escape(exiled: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

fn others(s: &GameState, but: ObjectId) -> Vec<ObjectId> {
    s.player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != but)
        .collect()
}

const FILLER: [OracleId; 3] = [
    crate::cards::ids::BEAR_CUB,
    crate::cards::ids::FOREST,
    crate::cards::ids::ISLAND,
];

/// Rule 702.138a: escape works while the card is in its owner's graveyard:
/// it's cast from there for its escape cost rather than its mana cost.
#[test]
fn a_card_with_escape_is_cast_from_the_graveyard_exiling_other_cards() {
    let s = Scenario::new()
        .card_in_graveyard(P0, hydra())
        .graveyard(P0, &FILLER)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_graveyard(P0, &HYDRA).unwrap();
    let exiled: Vec<ObjectId> = others(&s, card)[..2].to_vec();
    let s = cast_from(&s, P0, card, vec![], escape(&exiled)).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{G}}");
    assert_eq!(s.exile.len(), 2, "two other cards exiled");
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let s = resolve_top(&s);
    // Rule 702.138c: it escaped, so it enters with two +1/+1 counters.
    let id = s.find_on_battlefield(P0, &HYDRA).unwrap();
    assert_eq!(s.power(id), Some(4));
}

#[test]
fn escape_needs_enough_other_cards_and_works_only_from_the_graveyard() {
    let s = Scenario::new()
        .card_in_graveyard(P0, hydra())
        .graveyard(P0, &FILLER[..1])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_graveyard(P0, &HYDRA).unwrap();
    let other = others(&s, card);
    assert!(
        cast_from(&s, P0, card, vec![], escape(&other)).is_err(),
        "one other card"
    );
    // The card itself is not one of the "other" cards.
    assert!(cast_from(&s, P0, card, vec![], escape(&[other[0], card])).is_err());
    let s = Scenario::new()
        .card_in_hand(P0, hydra())
        .graveyard(P0, &FILLER)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &HYDRA).unwrap();
    let other = others(&s, card)[..2].to_vec();
    assert!(
        cast_from(&s, P0, card, vec![], escape(&other)).is_err(),
        "from hand"
    );
}

#[test]
fn a_permanent_cast_normally_did_not_escape() {
    let s = Scenario::new()
        .card_in_hand(P0, hydra())
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &HYDRA).unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let id = s.find_on_battlefield(P0, &HYDRA).unwrap();
    assert_eq!(s.power(id), Some(2), "no counters");
}

#[test]
fn an_escaped_instant_or_sorcery_goes_to_the_graveyard() {
    // Unlike flashback, escape doesn't exile the card as it resolves: it
    // may escape again.
    let s = Scenario::new()
        .card_in_graveyard(P0, recall())
        .graveyard(P0, &FILLER)
        .library(P0, &[crate::cards::ids::FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_graveyard(P0, &RECALL).unwrap();
    let exiled = others(&s, card)[..2].to_vec();
    let s = cast_from(&s, P0, card, vec![], escape(&exiled)).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew");
    assert!(s.find_in_graveyard(P0, &RECALL).is_some());
}

#[test]
fn escaped_is_known_to_the_permanent() {
    // Rule 702.138b: "sacrifice it unless it escaped".
    let s = Scenario::new()
        .card_in_graveyard(P0, titan())
        .graveyard(P0, &FILLER[..1])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_graveyard(P0, &TITAN).unwrap();
    let other = others(&s, card);
    let s = cast_from(&s, P0, card, vec![], escape(&other)).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &TITAN).is_some(), "escaped: kept");

    let s = Scenario::new()
        .card_in_hand(P0, titan())
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &TITAN).unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &TITAN).is_none(), "sacrificed");
}

#[test]
fn granted_escape_costs_the_card_s_mana_cost() {
    // Rule 613.1f: a granted escape, its cost equal to the mana cost.
    let s = Scenario::new()
        .permanent(P0, breach())
        .card_in_graveyard(P0, recall())
        .graveyard(P0, &FILLER)
        .library(P0, &[crate::cards::ids::FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_graveyard(P0, &RECALL).unwrap();
    let other = others(&s, card);
    // Its own escape ({U} and two others) comes first; the granted one
    // ({1}{U} and three others) is announced as the second instance
    // (118.9a).
    let own = cast_from(&s, P0, card, vec![], escape(&other[..2])).unwrap();
    assert_eq!(own.player(P0).mana_pool.total(), 1, "paid {{U}}");
    assert!(cast_from(&s, P0, card, vec![], escape(&other)).is_err());
    let granted = Payment {
        alternative_instance: Some(1),
        ..escape(&other)
    };
    let s2 = cast_from(&s, P0, card, vec![], granted).unwrap();
    assert!(s2.player(P0).mana_pool.is_empty(), "paid {{1}}{{U}}");
    assert_eq!(s2.exile.len(), 3);
    // A card with only the granted escape.
    let s = Scenario::new()
        .permanent(P0, breach())
        .graveyard(P0, &[crate::cards::ids::BEAR_CUB])
        .graveyard(P0, &FILLER)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .unwrap();
    let other = others(&s, cub)[..3].to_vec();
    let s = cast_from(&s, P0, cub, vec![], escape(&other)).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{1}}{{G}}");
    assert_eq!(s.exile.len(), 3);
}

#[test]
fn a_card_with_escape_is_found_by_its_keyword() {
    let s = Scenario::new()
        .card_in_graveyard(P0, hydra())
        .graveyard(P0, &FILLER)
        .build();
    let with = ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Escape, true);
    assert_eq!(
        s.objects_matching(&with, P0, None),
        vec![s.find_in_graveyard(P0, &HYDRA).unwrap()]
    );
}

#[test]
fn the_playable_query_offers_casting_with_escape() {
    let s = Scenario::new()
        .card_in_graveyard(P0, hydra())
        .graveyard(P0, &FILLER)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_graveyard(P0, &HYDRA).unwrap();
    let playable = queries::playable_cards(&s, P0);
    let offer = playable
        .cards
        .iter()
        .find(|c| c.object == card)
        .expect("offered");
    let s = apply(&s, offer.action.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.exile.len(), 2);
}

/// Rules 702.138 / 702.138d: "escapes with [ability]": it has the ability only if it
/// escaped.
#[test]
fn a_permanent_escapes_with_an_ability() {
    let flier = || {
        CardDefinition::creature(
            OracleId::new("test-escape-flier"),
            "Test Flier",
            "{1}{U}",
            &["Bird"],
            1,
            1,
        )
        .with_ability(Ability::escape("{U}", 1))
        .with_ability(Ability::escapes_with_ability(Ability::Keyword(
            Keyword::Flying,
        )))
    };
    let s = Scenario::new()
        .card_in_graveyard(P0, flier())
        .graveyard(P0, &FILLER[..1])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Flier")
        .unwrap();
    let other = others(&s, card);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], escape(&other)).unwrap());
    let id = s.find_on_battlefield_named(P0, "Test Flier").unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = Scenario::new()
        .card_in_hand(P0, flier())
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Flier").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, "Test Flier").unwrap();
    assert!(!s.has_keyword(id, Keyword::Flying));
}

/// Rule 118.9a: a card that can escape only for its second escape cost is
/// found castable.
#[test]
fn the_playable_query_tries_every_escape_cost() {
    let costly = CardDefinition::sorcery(RECALL, "Test Recall", "{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::escape("{5}{U}", 1));
    let s = Scenario::new()
        .permanent(P0, breach())
        .card_in_graveyard(P0, costly)
        .graveyard(P0, &FILLER)
        .library(P0, &[crate::cards::ids::FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_graveyard(P0, &RECALL).unwrap();
    assert!(queries::can_cast(&s, card, false, None));
    let cast = queries::cast_action(&s, card, false, None).unwrap();
    let s = apply(&s, cast, &ApplyFlags::NONE).unwrap();
    assert_eq!(s.exile.len(), 3);
}

/// Rules 702.138a / 205.2a: "Escape—{B}, Exile any number of other cards
/// from your graveyard with four or more card types among them": any
/// number, their card types counted together (an artifact creature card has
/// two), the card itself not among them.
#[test]
fn escape_exiling_any_number_of_cards_with_card_types_among_them() {
    let goyf =
        CardDefinition::creature(HYDRA, "Test Goyf", "{B}", &["Lhurgoyf"], 1, 1).with_ability(
            Ability::escape_exiling_any_number("{B}", vec![Together::CardTypesAtLeast(4)]),
        );
    let card = |name: &str, types: &[CardType]| {
        let mut c = CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{1}");
        c.types = types.to_vec();
        c
    };
    let position = |golem: bool| {
        let mut s = Scenario::new()
            .card_in_graveyard(P0, goyf.clone())
            .card_in_graveyard(P0, card("Land", &[CardType::Land]))
            .card_in_graveyard(P0, card("Second Land", &[CardType::Land]))
            .card_in_graveyard(P0, card("Instant", &[CardType::Instant]))
            .mana(P0, ManaType::Black, 1);
        if golem {
            s = s.card_in_graveyard(P0, card("Golem", &[CardType::Artifact, CardType::Creature]));
        }
        s.build()
    };
    let s = position(true);
    let goyf_card = s.find_in_graveyard(P0, &HYDRA).unwrap();
    let named = |name: &str| s.find_in_graveyard_named(P0, name).unwrap();
    let (land, second, instant, golem) = (
        named("Land"),
        named("Second Land"),
        named("Instant"),
        named("Golem"),
    );
    let cast = |exiled: &[ObjectId]| cast_from(&s, P0, goyf_card, vec![], escape(exiled));
    assert!(cast(&[land, second, instant]).is_err(), "two card types");
    assert!(cast(&[golem, land]).is_err(), "three card types");
    assert!(cast(&[golem, land, goyf_card]).is_err(), "other cards only");
    assert_eq!(cast(&[golem, land, instant]).unwrap().exile.len(), 3);
    let all = cast(&[golem, land, second, instant]).unwrap();
    assert_eq!(all.exile.len(), 4, "more than it takes");
    // The client is told what to name, and that it can.
    assert!(queries::can_cast(&s, goyf_card, false, None));
    let info = queries::cast_info(&s, goyf_card, false).unwrap();
    let option = &info.keyword_costs[0];
    assert_eq!(option.alternative, AlternativeCost::Escape);
    let choice = &option.costs[0];
    assert_eq!(choice.kind, queries::CostChoiceKind::ExileAny);
    assert_eq!(choice.candidates.len(), 4);
    assert!(
        choice
            .description
            .ends_with("with 4 or more card types among them"),
        "{}",
        choice.description
    );
    // Without the Golem, there aren't four card types to exile.
    let s = position(false);
    let goyf_card = s.find_in_graveyard(P0, &HYDRA).unwrap();
    assert!(!queries::can_cast(&s, goyf_card, false, None));
}

/// Rules 607.2q / 702.138: "cards exiled with this creature" in an ability it
/// escapes with are those exiled to pay for its escape, and no others.
#[test]
fn an_escaped_permanent_knows_the_cards_exiled_for_it() {
    let robber = CardDefinition::creature(
        OracleId::new("test-escape-robber"),
        "Test Robber",
        "{1}{U}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::escape("{U}", 2))
    .with_ability(Ability::escapes_with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::exiled_with_escape())),
        )
        .with_text("Return the cards."),
    ));
    let s = Scenario::new()
        .card_in_graveyard(P0, robber)
        .graveyard(P0, &FILLER)
        .exile(P0, &FILLER[..1])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Robber")
        .unwrap();
    let other = others(&s, card);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], escape(&other[..2])).unwrap());
    let mut s = s;
    let id = s.find_on_battlefield_named(P0, "Test Robber").unwrap();
    s.object_mut(id).unwrap().summoning_sick = false;
    let back = ability_index(&s, id, "Return the cards");
    let s = resolve_top(&activate(&s, P0, id, back, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.exile.len(), 1);
}
