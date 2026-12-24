//! Unearth (rule 702.84a): "[Cost]: Return this card from your graveyard to
//! the battlefield. It gains haste. Exile it at the beginning of the next
//! end step. If it would leave the battlefield, exile it instead of putting
//! it anywhere else. Activate only as a sorcery." Printed or granted
//! (613.1f), and "if it has unearth" (`KeywordAbility::Unearth`).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 3/2 creature card with "Unearth {1}{R}".
fn digger() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-digger"),
        "Digger",
        "{3}{R}",
        &["Construct"],
        3,
        2,
    )
    .with_ability(Ability::unearth("{1}{R}"))
}

/// An artifact card with no unearth of its own.
fn trinket() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-trinket"), "Trinket", "{2}")
}

fn in_exile(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

fn unearth(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, card, "Unearth");
    activate(s, P0, card, i, vec![], Payment::from_pool())
}

/// Rules 702.84 / 702.84a: the card returns with haste, and is exiled at the
/// beginning of the next end step.
#[test]
fn unearth_returns_the_card_with_haste_until_the_next_end_step() {
    let s = Scenario::new()
        .card_in_graveyard(P0, digger())
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard_named(P0, "Digger").unwrap();

    let s = resolve_top(&unearth(&s, card).unwrap());
    let digger = s.find_on_battlefield_named(P0, "Digger").unwrap();
    assert!(s.has_keyword(digger, Keyword::Haste));
    assert_eq!(s.object(digger).unwrap().controller, P0);

    // It can attack right away.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[digger], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.stack.len(), 1, "the delayed exile trigger");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Digger").is_none());
    assert!(in_exile(&s, "Digger"));
    assert!(s.find_in_graveyard_named(P0, "Digger").is_none());
}

/// Rules 702.84a / 614.1a: if the unearthed permanent would leave the
/// battlefield, it's exiled instead (here: destroyed by lethal damage).
#[test]
fn an_unearthed_permanent_that_would_die_is_exiled_instead() {
    let s = Scenario::new()
        .card_in_graveyard(P0, digger())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_graveyard_named(P0, "Digger").unwrap();
    let s = resolve_top(&unearth(&s, card).unwrap());
    let digger = s.find_on_battlefield_named(P0, "Digger").unwrap();

    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(digger)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Digger").is_none());
    assert!(in_exile(&s, "Digger"));
    assert!(s.find_in_graveyard_named(P0, "Digger").is_none());
}

/// Rule 702.84a: a sorcery-speed ability that works only from its owner's
/// graveyard.
#[test]
fn unearth_only_from_your_graveyard_as_a_sorcery() {
    let s = Scenario::new()
        .permanent(P0, digger())
        .card_in_graveyard(P0, digger())
        .mana(P0, ManaType::Red, 2)
        .build();
    let on_battlefield = s.find_on_battlefield_named(P0, "Digger").unwrap();
    let in_graveyard = s.find_in_graveyard_named(P0, "Digger").unwrap();
    let i = ability_index(&s, in_graveyard, "Unearth");
    assert!(
        activate(&s, P0, on_battlefield, i, vec![], Payment::from_pool()).is_err(),
        "not from the battlefield"
    );
    assert!(
        activate(&s, P1, in_graveyard, i, vec![], Payment::default()).is_err(),
        "not from another player's graveyard"
    );
    // With a spell on the stack: not as a sorcery.
    let busy = Scenario::new()
        .card_in_graveyard(P0, digger())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = busy.find_in_graveyard_named(P0, "Digger").unwrap();
    let busy = cast(
        &busy,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(unearth(&busy, card).is_err());
    assert!(unearth(&s, in_graveyard).is_ok());
}

/// Rules 702.84a / 613.1f: "Each artifact card in your graveyard has
/// unearth {1}{B}{R}" grants the ability to cards in the graveyard, which
/// then use it; and "if it has unearth" sees the granted ability.
#[test]
fn granted_unearth_works_from_the_graveyard() {
    let granter = CardDefinition::enchantment(OracleId::new("test-granter"), "Granter", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Artifact),
            ability: Box::new(Ability::unearth("{1}{R}")),
        }));
    let s = Scenario::new()
        .permanent(P0, granter)
        .card_in_graveyard(P0, trinket())
        .card_in_graveyard(P1, trinket())
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_in_graveyard_named(P0, "Trinket").unwrap();
    let theirs = s.find_in_graveyard_named(P1, "Trinket").unwrap();

    let with_unearth =
        ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Unearth, true);
    assert_eq!(s.objects_matching(&with_unearth, P0, None), vec![mine]);
    assert!(
        s.abilities_of(theirs)
            .iter()
            .all(|a| !matches!(a, Ability::Unearth(_)))
    );

    let s = resolve_top(&unearth(&s, mine).unwrap());
    let trinket = s.find_on_battlefield_named(P0, "Trinket").unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_top(&s);
    assert!(s.object(trinket).is_none());
    assert!(in_exile(&s, "Trinket"));
}

/// Rule 702.84a: a card without unearth doesn't match "with unearth", and
/// one with it printed does.
#[test]
fn a_card_with_unearth() {
    let s = Scenario::new()
        .card_in_graveyard(P0, digger())
        .card_in_graveyard(P0, trinket())
        .build();
    let digger = s.find_in_graveyard_named(P0, "Digger").unwrap();
    let with =
        ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Unearth, true);
    assert_eq!(s.objects_matching(&with, P0, None), vec![digger]);
    let without =
        ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Unearth, false);
    assert_eq!(s.objects_matching(&without, P0, None).len(), 1);
}

/// Rules 702.84a / 107.14: "Unearth—Pay eight {E}": the same ability with a
/// cost that isn't mana, and the card has unearth.
#[test]
fn unearth_with_a_cost_that_isnt_mana() {
    let colossus = CardDefinition::creature(
        OracleId::new("test-colossus"),
        "Colossus",
        "{8}",
        &["Construct"],
        9,
        9,
    )
    .with_ability(Ability::unearth_with(vec![Cost::PayEnergy(8)]));
    let with_energy = |n| {
        let mut s = Scenario::new()
            .card_in_graveyard(P0, colossus.clone())
            .build();
        s.players[0].set_energy(n);
        s
    };
    let s = with_energy(7);
    let card = s.find_in_graveyard_named(P0, "Colossus").unwrap();
    assert!(unearth(&s, card).is_err());
    let s = with_energy(9);
    let card = s.find_in_graveyard_named(P0, "Colossus").unwrap();
    let with =
        ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Unearth, true);
    assert_eq!(s.objects_matching(&with, P0, None), vec![card]);
    let s = resolve_top(&unearth(&s, card).unwrap());
    let colossus = s.find_on_battlefield_named(P0, "Colossus").unwrap();
    assert!(s.has_keyword(colossus, Keyword::Haste));
    assert_eq!(s.player(P0).energy(), 1);
}
