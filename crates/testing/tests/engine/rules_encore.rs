//! Encore (rule 702.141a): "[Cost], Exile this card from your graveyard: For
//! each opponent, create a token that's a copy of this card that attacks
//! that opponent this turn if able. The tokens gain haste. Sacrifice them at
//! the beginning of the next end step. Activate only as a sorcery." Partner
//! and its variants (702.124) as keywords.

use crate::common::*;
use mtg_engine::ability::KeywordCost;
use mtg_engine::*;

fn pirate(cost: Option<&str>) -> CardDefinition {
    let card = CardDefinition::creature(
        OracleId::new("test-pirate"),
        "Encore Pirate",
        "{2}{R}",
        &["Pirate"],
        3,
        2,
    );
    match cost {
        Some(cost) => card.with_ability(Ability::encore(cost)),
        None => card,
    }
}

fn encore(s: &GameState) -> Result<GameState, InvalidAction> {
    let card = s.find_in_graveyard_named(P0, "Encore Pirate").unwrap();
    let i = ability_index(s, card, "Encore");
    activate(s, P0, card, i, vec![], Payment::from_pool())
}

/// Rule 702.141a: the card is exiled as a cost; the token has haste, must
/// attack the opponent, and is sacrificed at the next end step.
#[test]
fn encore_makes_a_token_that_attacks_and_is_sacrificed() {
    let s = Scenario::new()
        .card_in_graveyard(P0, pirate(Some("{3}{R}")))
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = encore(&s).unwrap();
    assert!(s.find_in_graveyard_named(P0, "Encore Pirate").is_none());
    assert_eq!(s.exile.len(), 1, "exiled as a cost");
    let s = resolve_top(&s);
    let token = s.find_on_battlefield_named(P0, "Encore Pirate").unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&s, P0, &[], P1).is_err(),
        "it attacks if able"
    );
    let s = attack(&s, P0, &[token], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Encore Pirate").is_none());
}

/// Rule 702.141a: only from the graveyard, only as a sorcery.
#[test]
fn encore_only_as_a_sorcery() {
    let s = Scenario::new()
        .card_in_graveyard(P0, pirate(Some("{3}{R}")))
        .mana(P0, ManaType::Red, 4)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(encore(&s).is_err());
}

/// Granted, the encore cost may be the card's mana cost or its mana value
/// (rules 613.1f, 202.3).
#[test]
fn a_granted_encore_costs_what_it_says() {
    for (granted, mana) in [
        (Ability::encore_equal_to_mana_cost(), "{2}{R}"),
        (Ability::Encore(KeywordCost::ItsManaValue), "{3}"),
    ] {
        let lord = CardDefinition::enchantment(OracleId::new("test-stage"), "Stage", "{0}")
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::in_zone(FilterZone::Graveyard)
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::You),
                ability: Box::new(granted),
            }));
        let s = Scenario::new()
            .permanent(P0, lord)
            .card_in_graveyard(P0, pirate(None))
            .build();
        let card = s.find_in_graveyard_named(P0, "Encore Pirate").unwrap();
        assert!(encore(&s).is_err(), "no mana");
        let s = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
        let def = s.characteristics(card).unwrap();
        let form = def
            .abilities
            .iter()
            .find_map(|a| mechanics::activated_form(a, &def))
            .unwrap();
        assert!(
            form.costs
                .contains(&Cost::Mana(ManaCost::parse(mana).unwrap()))
        );
        let s = resolve_top(&encore(&s).unwrap());
        assert!(s.find_on_battlefield_named(P0, "Encore Pirate").is_some());
    }
}

/// Rules 702.124a / 702.124n: the partner abilities do nothing here, but an
/// effect can ask for "partner", which choose a Background isn't.
#[test]
fn partner_can_be_asked_for() {
    let hero = |name: &str, keyword| {
        CardDefinition::creature(OracleId::new(name), name, "{1}", &["Human"], 1, 1)
            .with_keywords(&[keyword])
    };
    let s = Scenario::new()
        .permanent(P0, hero("Partnered", Keyword::Partner))
        .permanent(P0, hero("Backed", Keyword::ChooseABackground))
        .build();
    let has = |name: &str, k| s.has_keyword(s.find_on_battlefield_named(P0, name).unwrap(), k);
    assert!(has("Partnered", Keyword::Partner));
    assert!(!has("Backed", Keyword::Partner));
    assert!(has("Backed", Keyword::ChooseABackground));
}
