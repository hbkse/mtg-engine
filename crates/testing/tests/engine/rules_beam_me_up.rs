//! Beam me up (rule 702.196): cast an instant or sorcery card from your
//! graveyard for its beam me up cost by also returning a creature you
//! control to its owner's hand; the card is exiled whenever it would leave
//! the stack. A creature that can't be beamed up can't be returned
//! (702.196b).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A sorcery for {U}: "Draw a card", with "Beam me up {2}{U}".
fn transporter_sorcery() -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("test-beam-sorcery"),
        "Test Beam Sorcery",
        "{U}",
    )
    .spell(vec![], Effect::draw(1))
    .with_ability(Ability::beam_me_up("{2}{U}"))
}

/// A sorcery for {1}{U} with no beam me up of its own.
fn plain_sorcery() -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("test-plain-sorcery"),
        "Test Plain Sorcery",
        "{1}{U}",
    )
    .spell(vec![], Effect::draw(1))
}

/// "During your main phase, each card in your graveyard has beam me up. The
/// beam me up cost is equal to that spell's mana cost. [This] can't be
/// beamed up to cast a spell this way."
fn chief_engineer() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-chief-engineer"),
        "Test Chief Engineer",
        "{1}{U}{U}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::All(vec![
            Condition::YourTurn,
            Condition::Any(vec![
                Condition::DuringStep(Step::PrecombatMain),
                Condition::DuringStep(Step::PostcombatMain),
            ]),
        ]),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard().you_own(),
            ability: Box::new(
                Ability::beam_me_up_equal_to_mana_cost()
                    .except_beaming_up(ObjectFilter::permanent().granting_source()),
            ),
        },
    ))
}

/// A creature "can't be beamed up".
fn stranded() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-stranded"),
        "Test Stranded",
        "{1}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBeamedUp,
    }))
}

/// Beaming up, returning `returned`, from the pool.
fn beaming(returned: Option<ObjectId>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::BeamMeUp),
        additional: returned.into_iter().map(AdditionalCost::Return).collect(),
        ..Payment::from_pool()
    }
}

fn position(blue: u32) -> GameState {
    Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_graveyard(P0, transporter_sorcery())
        .card_in_hand(P0, transporter_sorcery())
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, blue)
        .build()
}

fn exiled_named(s: &GameState, name: &str) -> usize {
    s.exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == name)
        .count()
}

/// Rules 702.196 / 702.196a: cast from the graveyard for the beam me up
/// cost rather than its mana cost, returning a creature you control to its
/// owner's hand; the card is exiled as it leaves the stack (here, as it
/// resolves).
#[test]
fn rule_702_196a_beam_me_up_casts_from_the_graveyard_returning_a_creature() {
    let s = position(3);
    let card = s.find_in_graveyard_named(P0, "Test Beam Sorcery").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "not for its mana cost from the graveyard"
    );
    let cast = cast_from(&s, P0, card, vec![], beaming(Some(giant))).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{2}}{{U}} paid");
    assert!(cast.find_in_hand(P0, &HILL_GIANT).is_some(), "returned");
    let spell = spell_at(&cast, 0);
    assert_eq!(
        cast.object(spell).unwrap().alternative_cost_paid,
        Some(AlternativeCost::BeamMeUp)
    );
    let s = resolve_top(&cast);
    assert!(s.find_in_graveyard_named(P0, "Test Beam Sorcery").is_none());
    assert_eq!(exiled_named(&s, "Test Beam Sorcery"), 1);
}

/// Rule 702.196a: the cost includes returning a creature: none, or an
/// opponent's, doesn't pay it; and it's cast from the graveyard only.
#[test]
fn rule_702_196a_beam_me_up_needs_a_creature_you_control_and_the_graveyard() {
    let s = position(3);
    let card = s.find_in_graveyard_named(P0, "Test Beam Sorcery").unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P0, card, vec![], beaming(None)).is_err());
    assert!(cast_from(&s, P0, card, vec![], beaming(Some(theirs))).is_err());
    let in_hand = s.find_in_hand_named(P0, "Test Beam Sorcery").unwrap();
    assert!(cast_from(&s, P0, in_hand, vec![], beaming(Some(giant))).is_err());
}

/// Rule 702.196a: "exile this card instead of putting it anywhere else any
/// time it would leave the stack": countered, it's exiled.
#[test]
fn rule_702_196a_a_beamed_up_spell_countered_is_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .card_in_graveyard(P0, transporter_sorcery())
        .mana(P0, ManaType::Blue, 3)
        .hand(P1, &[CANCEL])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard_named(P0, "Test Beam Sorcery").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast_from(&s, P0, card, vec![], beaming(Some(giant))).unwrap();
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let cancel = s.find_in_hand(P1, &CANCEL).unwrap();
    let s = cast_from(
        &s,
        P1,
        cancel,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard_named(P0, "Test Beam Sorcery").is_none());
    assert_eq!(exiled_named(&s, "Test Beam Sorcery"), 1);
}

/// Rule 702.196b: a creature that can't be beamed up can't be returned to
/// pay a beam me up cost; another creature still can.
#[test]
fn rule_702_196b_a_creature_that_cant_be_beamed_up_cant_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .permanent(P0, stranded())
        .card_in_graveyard(P0, transporter_sorcery())
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard_named(P0, "Test Beam Sorcery").unwrap();
    let stuck = s.find_on_battlefield_named(P0, "Test Stranded").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P0, card, vec![], beaming(Some(stuck))).is_err());
    let info = queries::cast_info(&s, card, false).unwrap();
    let option = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::BeamMeUp)
        .expect("beam me up offered");
    assert_eq!(option.costs[0].candidates, vec![giant]);
    assert!(cast_from(&s, P0, card, vec![], beaming(Some(giant))).is_ok());
}

/// Rule 702.196a with 613.1f / 201.5a: a granted beam me up whose cost is
/// the card's mana cost; the granting creature can't be returned for that
/// granted cost ("can't be beamed up to cast a spell this way"), another
/// creature can. Only while the grant's condition holds (its controller's
/// main phase).
#[test]
fn rule_702_196a_granted_beam_me_up_cant_return_its_granter() {
    let build = |step: Step| {
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .permanent(P0, chief_engineer())
            .card_in_graveyard(P0, plain_sorcery())
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Blue, 2)
            .step(step)
            .build()
    };
    let s = build(Step::PrecombatMain);
    let card = s.find_in_graveyard_named(P0, "Test Plain Sorcery").unwrap();
    let engineer = s
        .find_on_battlefield_named(P0, "Test Chief Engineer")
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], beaming(Some(engineer))).is_err(),
        "not the granter"
    );
    let info = queries::cast_info(&s, card, false).unwrap();
    let option = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::BeamMeUp)
        .expect("beam me up offered");
    assert_eq!(option.costs[0].candidates, vec![giant]);
    assert!(queries::can_cast(&s, card, false, None));
    let cast = cast_from(&s, P0, card, vec![], beaming(Some(giant))).unwrap();
    assert!(
        cast.player(P0).mana_pool.is_empty(),
        "{{1}}{{U}}, its mana cost"
    );
    let s = resolve_top(&cast);
    assert_eq!(exiled_named(&s, "Test Plain Sorcery"), 1);
    // Not outside its controller's main phase.
    let s = build(Step::BeginningOfCombat);
    let card = s.find_in_graveyard_named(P0, "Test Plain Sorcery").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P0, card, vec![], beaming(Some(giant))).is_err());
}

/// Rules 702.196a / 118.9a: a card with its own beam me up and a granted
/// one: its own may return the granter (the restriction is only the
/// granted ability's); the granted one is the second instance.
#[test]
fn rule_702_196a_printed_beam_me_up_may_return_the_granter() {
    let s = Scenario::new()
        .permanent(P0, chief_engineer())
        .card_in_graveyard(P0, transporter_sorcery())
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard_named(P0, "Test Beam Sorcery").unwrap();
    let engineer = s
        .find_on_battlefield_named(P0, "Test Chief Engineer")
        .unwrap();
    let mut granted = beaming(Some(engineer));
    granted.alternative_instance = Some(1);
    assert!(cast_from(&s, P0, card, vec![], granted).is_err());
    let cast = cast_from(&s, P0, card, vec![], beaming(Some(engineer))).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{2}}{{U}} printed");
    assert!(cast.find_in_hand_named(P0, "Test Chief Engineer").is_some());
}

/// Rule 702.196a: "if the resulting spell is an instant or sorcery spell":
/// a granted beam me up doesn't cast a creature card.
#[test]
fn rule_702_196a_beam_me_up_casts_only_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .permanent(P0, chief_engineer())
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P0, cub, vec![], beaming(Some(giant))).is_err());
    assert!(!queries::can_cast(&s, cub, false, None));
}
