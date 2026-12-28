//! The words the queries give a client for each choice it offers: cast
//! options (`CastInfo::labels`), costs (`CostChoice` labels), abilities
//! (`AbilityInfo::label`), targets (`TargetOptions` labels), and the
//! turn's phases (`turn_view`), so a client words nothing itself.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries::{self, PhaseWhen, TargetQuery};
use mtg_engine::*;

/// Rule 702.33: a kicker is offered as "Kicker {1}{U}".
/// Rules 118.8 / 601.2b: an optional life payment a permanent offers
/// (Defiler of Faith) comes with its words.
#[test]
fn cast_info_labels_a_life_payment_for_a_reduction() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILER_OF_FAITH])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let id = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let info = queries::cast_info(&s, id, false).unwrap();
    let labels: Vec<&str> = info
        .life_for_reduction
        .iter()
        .map(|l| l.label.as_str())
        .collect();
    assert_eq!(labels, ["Pay 2 life (Defiler of Faith): {W} less"]);
}

#[test]
fn cast_info_labels_a_kicker() {
    let s = Scenario::new().hand(P0, &[CONSULT_THE_STAR_CHARTS]).build();
    let id = s.find_in_hand(P0, &CONSULT_THE_STAR_CHARTS).unwrap();
    let info = queries::cast_info(&s, id, false).unwrap();
    assert_eq!(info.labels.kickers, ["Kicker {1}{U}"]);
    assert!(info.labels.x.is_none());
}

/// Rule 118.9: an alternative cost no keyword names is named by what it
/// asks, several of the same thing as one ("exiling four other cards from
/// your graveyard"), and so is the cost of an ability.
#[test]
fn a_cost_of_several_of_one_thing_is_told_as_one() {
    let exile = || Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own().other());
    let sacrifice = || Cost::SacrificeMatching(ObjectFilter::creature());
    let card = CardDefinition::creature(
        OracleId::new("monarch"),
        "Monarch",
        "{2}{R}",
        &["Noble"],
        2,
        2,
    )
    .with_ability(Ability::AlternativeCost {
        cost: ManaCost::parse("{3}{R}").unwrap(),
        condition: None,
        additional: vec![exile(), exile(), exile(), exile()],
        spend_only_mana_from: None,
    })
    .with_ability(Ability::CastFromGraveyardUsing(AlternativeCost::Printed))
    .with_ability(Ability::activated(
        vec![
            sacrifice(),
            Cost::DiscardCard,
            Cost::PayLife(1),
            sacrifice(),
            Cost::DiscardCard,
            Cost::PayLife(1),
        ],
        vec![],
        Effect::gain_life(9),
    ));
    let s = Scenario::new()
        .permanent(P0, card.clone())
        .card_in_graveyard(P0, card)
        .graveyard(P0, &[MOUNTAIN; 4])
        .build();
    let id = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Monarch")
        .unwrap();
    let info = queries::cast_info(&s, id, false).unwrap();
    assert_eq!(
        info.keyword_costs[0].label,
        "Casting it for its alternative cost: {3}{R}, Exile 4 other cards in your graveyard"
    );
    let monarch = s.find_on_battlefield_named(P0, "Monarch").unwrap();
    let abilities = queries::abilities(&s, monarch, None);
    assert_eq!(
        abilities.iter().find_map(|a| a.cost_label.as_deref()),
        Some("Sacrifice 2 creatures, Discard 2 cards, Pay 1 life, Pay 1 life")
    );
}

/// Rules 702.33a / 702.27a: every part of a kicker or buyback cost is named,
/// one that asks for no choice too ("Kicker—Pay 3 life").
#[test]
fn cast_info_names_every_part_of_a_kicker_and_a_buyback() {
    let card = CardDefinition::instant(OracleId::new("costly"), "Costly", "{B}")
        .with_ability(Ability::kicker_with(vec![Cost::PayLife(3)]))
        .with_ability(Ability::kicker_with(vec![
            Cost::Mana(ManaCost::parse("{2}{B}").unwrap()),
            Cost::PayLife(1),
            Cost::SacrificeMatching(ObjectFilter::creature()),
        ]))
        .with_ability(Ability::Buyback(vec![Cost::PayLife(2)]));
    let s = Scenario::new().card_in_hand(P0, card).build();
    let id = s.find_in_hand_named(P0, "Costly").unwrap();
    let info = queries::cast_info(&s, id, false).unwrap();
    assert_eq!(
        info.kickers,
        ["Pay 3 life", "{2}{B}, Pay 1 life, Sacrifice a creature"]
    );
    assert_eq!(info.buyback.as_deref(), Some("Pay 2 life"));
}

/// Rule 702.51a: convoke offers a skip label ("Pay with mana") and a done
/// label.
#[test]
fn convoke_cost_is_labelled() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[REFEREE_SQUAD])
        .build();
    let id = s.find_in_hand(P0, &REFEREE_SQUAD).unwrap();
    let info = queries::cast_info(&s, id, false).unwrap();
    let convoke = info
        .costs
        .iter()
        .find(|c| c.kind == queries::CostChoiceKind::Convoke)
        .expect("convoke is offered");
    assert_eq!(convoke.skip_label.as_deref(), Some("Pay with mana"));
    assert_eq!(convoke.done_label.as_deref(), Some("Done"));
    assert!(!convoke.prompt.is_empty());
}

/// An activated ability is labelled by its text, its cost the part before
/// the colon.
#[test]
fn ability_label_and_cost_label_come_from_its_text() {
    let pinger = CardDefinition::creature(
        OracleId::new("test-pinger-label"),
        "Test Pinger",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target. (Reminder.)"),
    );
    let s = Scenario::new().permanent(P0, pinger).build();
    let id = s.find_on_battlefield_named(P0, "Test Pinger").unwrap();
    let info = &queries::abilities(&s, id, None)[0];
    assert_eq!(
        info.label,
        "{T}: This creature deals 1 damage to any target."
    );
    assert_eq!(info.cost_label.as_deref(), Some("{T}"));
}

/// Rule 602.1a: the colon in an ability that another one quotes ends no
/// cost of its own.
#[test]
fn a_quoted_ability_is_no_cost() {
    let text = "When this creature enters, target artifact you control gains \"{T}: Add {C}.\"";
    let teacher = CardDefinition::creature(
        OracleId::new("test-teacher"),
        "Test Teacher",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(1),
        })
        .with_text(text),
    );
    let s = Scenario::new().permanent(P0, teacher).build();
    let id = s.find_on_battlefield_named(P0, "Test Teacher").unwrap();
    let info = &queries::abilities(&s, id, None)[0];
    assert_eq!(info.label, text);
    assert_eq!(info.cost_label, None);
}

/// Rules 601.2c-d: choosing no target is offered, and labelled, just where
/// the spell can be cast without one: not for a required target, "two target
/// creatures" or damage "divided among one or two"; and a warning says that
/// nothing is there for one that's required.
#[test]
fn choosing_no_target_is_offered_where_it_can_be_cast_without() {
    let creature = TargetSpec::creature;
    let none_legal = || TargetSpec::object(ObjectFilter::creature().subtype("Elf"));
    let two = || Amount::Fixed(2);
    let cases = [
        (creature(), None),
        (creature().optional(), Some("No target")),
        (creature().any_number(), Some("No targets")),
        (creature().up_to(two()), Some("No targets")),
        (creature().exactly(two()), None),
        (creature().exactly(Amount::Fixed(0)), Some("No targets")),
        (creature().divided(2), Some("No targets")),
        (creature().divided_among_up_to(2, 2), Some("No targets")),
        (creature().divided_among_at_most(2, 2), None),
        (creature().if_able(), None),
        (none_legal(), None),
        (none_legal().optional(), Some("No target")),
        (none_legal().if_able(), Some("No target")),
    ];
    for (spec, none) in cases {
        let case = format!("{spec:?}");
        let legal = !case.contains("Elf");
        let spell = CardDefinition::instant(OracleId::new("test-aim"), "Aim", "{0}")
            .spell(vec![spec], Effect::damage(1, 0));
        let s = Scenario::new()
            .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
            .card_in_hand(P0, spell)
            .build();
        let aim = s.player(P0).hand[0];
        let options = queries::target_options(&s, P0, &TargetQuery::spell(aim)).unwrap();
        assert_eq!(options[0].none_label.as_deref(), none, "{case}");
        assert_eq!(options[0].optional, none.is_some(), "{case}");
        let cast = cast_from(&s, P0, aim, vec![], Payment::default());
        assert_eq!(cast.is_ok(), none.is_some(), "{case}");
        let warning = (!legal && none.is_none()).then_some("no legal targets");
        assert_eq!(options[0].warning.as_deref(), warning, "{case}");
    }
}

/// Rule 500.1: a turn's phases in order, labelled, with the current one and
/// where passing goes next.
#[test]
fn turn_view_lists_the_phases() {
    let s = Scenario::new().step(Step::PrecombatMain).build();
    let t = queries::turn_view(&s);
    let labels: Vec<&str> = t.phases.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["Beginning", "Main 1", "Combat", "Main 2", "End"]);
    assert_eq!(t.phases[1].when, PhaseWhen::Now);
    assert_eq!(t.step_label, "Main 1");
    assert_eq!(t.next.as_ref().map(|n| n.label.as_str()), Some("Combat"));
    assert!(t.marks.is_empty());
}

/// Rules 601.2b / 118.3 / 118.8: the costs that name any number of objects
/// (the Marches' "exile any number of white cards from your hand",
/// Explosive Singularity's "tap any number of untapped creatures") and
/// "tap an untapped artifact or pay {1}" are worded, with what declining
/// them does.
#[test]
fn any_number_and_tap_or_pay_costs_are_labelled() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, ORNITHOPTER])
        .hand(
            P0,
            &[
                MARCH_OF_OTHERWORLDLY_LIGHT,
                SAVANNAH_LIONS,
                EXPLOSIVE_SINGULARITY,
                DISRUPTION_PROTOCOL,
            ],
        )
        .build();
    let cost = |card: &OracleId| {
        let id = s.find_in_hand(P0, card).unwrap();
        let info = queries::cast_info(&s, id, false).unwrap();
        assert_eq!(info.costs.len(), 1, "{:?}", info.costs);
        info.costs[0].clone()
    };
    let march = cost(&MARCH_OF_OTHERWORLDLY_LIGHT);
    assert_eq!(march.kind, queries::CostChoiceKind::ExileAny);
    assert_eq!(march.candidates.len(), 1, "the Lions, not the March");
    assert_eq!(march.skip_label.as_deref(), Some("Don't exile any"));
    let singularity = cost(&EXPLOSIVE_SINGULARITY);
    assert_eq!(singularity.kind, queries::CostChoiceKind::TapAny);
    assert_eq!(singularity.done_label.as_deref(), Some("Tap"));
    assert_eq!(singularity.skip_label.as_deref(), Some("Don't tap any"));
    let protocol = cost(&DISRUPTION_PROTOCOL);
    assert_eq!(protocol.kind, queries::CostChoiceKind::TapOrPay);
    assert_eq!(protocol.skip_label.as_deref(), Some("Pay {1} instead"));
    assert_eq!(march.prompt, "Exile any number of white cards in your hand");
    assert_eq!(
        singularity.prompt,
        "Tap any number of untapped creatures you control"
    );
    assert_eq!(
        protocol.prompt,
        "Tap an untapped artifact you control or pay {1}"
    );
    for c in [&march, &singularity, &protocol] {
        assert_readable("cost prompt", &c.prompt);
    }
}

/// A filter of several types that all hold reads as a type line
/// ("artifact creatures"), and one whose objects may each be either of two
/// kinds reads "X and/or Y" when several are chosen (Mechtitan Core:
/// "Exile four other artifact creatures and/or Vehicles you control").
#[test]
fn an_and_or_filter_is_worded_as_the_card_says() {
    let s = Scenario::new()
        .battlefield(P0, &[MECHTITAN_CORE, ORNITHOPTER])
        .build();
    let core = s.find_on_battlefield(P0, &MECHTITAN_CORE).unwrap();
    let info = queries::abilities(&s, core, None);
    let exile = info
        .iter()
        .flat_map(|a| &a.costs)
        .find(|c| c.kind == queries::CostChoiceKind::ExileAny)
        .expect("the exile cost");
    assert_eq!(
        exile.description,
        "exile 4 other artifact creatures and/or Vehicles you control"
    );
    assert_readable("cost description", &exile.description);
    assert_readable("cost prompt", &exile.prompt);
}

/// Rule 701.21a: a cost to sacrifice one object names it with its article
/// ("Sacrifice a creature"), as an option of a cost with several too
/// (Dusk Mangler: "sacrifice a creature, discard a card, or pay 4 life").
#[test]
fn a_sacrifice_cost_names_a_creature_with_its_article() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DUSK_MANGLER])
        .build();
    let id = s.find_in_hand(P0, &DUSK_MANGLER).unwrap();
    let info = queries::cast_info(&s, id, false).unwrap();
    let one_of = info
        .costs
        .iter()
        .find(|c| c.kind == queries::CostChoiceKind::OneOf)
        .expect("the additional cost");
    let options: Vec<&str> = one_of
        .options
        .iter()
        .map(|o| o.description.as_str())
        .collect();
    assert_eq!(
        options,
        ["Sacrifice a creature", "Discard a card", "Pay 4 life"]
    );
    assert_eq!(
        one_of.description,
        "Sacrifice a creature, discard a card, or pay 4 life"
    );
    let sacrifice = &one_of.options[0].choices[0];
    assert_eq!(sacrifice.description, "sacrifice a creature");
    for o in &one_of.options {
        assert_readable("option", &o.description);
        assert_readable("option label", &o.label);
    }
}

/// The labels of the steps of the turn's (first) combat phase.
fn combat_steps(s: &GameState) -> Vec<String> {
    let t = queries::turn_view(s);
    let combat = t
        .phases
        .iter()
        .find(|p| p.label == "Combat")
        .expect("a combat phase");
    combat.steps.iter().map(|st| st.label.clone()).collect()
}

/// Rules 506.1 / 510.4: a combat with no first or double striker in it has
/// no first-strike combat damage step, so the turn's phases don't list one:
/// not before attackers are declared, not while plain creatures attack, and
/// not after combat damage.
#[test]
fn turn_view_lists_no_first_strike_step_without_first_strikers() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::PrecombatMain)
            .battlefield(P0, &[BEAR_CUB]),
    );
    let all = ["Combat", "Attack", "Block", "Damage", "End Combat"];
    assert_eq!(combat_steps(&g.s), all);
    g.advance_to(1, Step::DeclareAttackers);
    let bear = g.bf(P0, &BEAR_CUB);
    g.attack(P0, &[bear], P1);
    assert_eq!(combat_steps(&g.s), all);
    g.advance_to(1, Step::PostcombatMain);
    assert_eq!(combat_steps(&g.s), all);
}

/// Rule 510.4: with a first striker attacking, the current combat lists
/// its first-strike combat damage step, and still does once it has passed.
#[test]
fn turn_view_lists_the_first_strike_step_with_a_first_striker() {
    let knight = CardDefinition::creature(
        OracleId::new("test-view-knight"),
        "Test Knight",
        "{1}{W}",
        &["Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike]);
    let mut g = Game::from(
        Scenario::new()
            .step(Step::BeginningOfCombat)
            .permanent(P0, knight),
    );
    let without = ["Combat", "Attack", "Block", "Damage", "End Combat"];
    let with = [
        "Combat",
        "Attack",
        "Block",
        "1st Strike",
        "Damage",
        "End Combat",
    ];
    assert_eq!(combat_steps(&g.s), without, "before attackers are declared");
    g.advance_to(1, Step::DeclareAttackers);
    let knight = g.s.find_on_battlefield_named(P0, "Test Knight").unwrap();
    g.attack(P0, &[knight], P1);
    assert_eq!(combat_steps(&g.s), with);
    g.advance_to(1, Step::FirstStrikeCombatDamage);
    assert_eq!(combat_steps(&g.s), with);
    g.advance_to(1, Step::PostcombatMain);
    assert_eq!(combat_steps(&g.s), with, "a past first-strike step");
}

/// Rule 111.4: a token named by its subtypes ("Clue Token") is "a Clue
/// token" in words, one with a name of its own by that name, with the right
/// article.
#[test]
fn a_choice_between_tokens_is_worded_without_saying_token_twice() {
    let elf =
        || CardDefinition::creature_token("Elf Druid", &[Color::Green], &["Elf", "Druid"], 1, 1);
    let mowu = || CardDefinition::creature_token("Mowu", &[Color::Green], &["Dog"], 3, 3);
    let clue = || CardDefinition::artifact_token("Clue", &["Clue"]);
    let spell = CardDefinition::sorcery(OracleId::new("test-choice"), "Choice", "{0}").spell(
        vec![],
        Effect::ChoiceOf(vec![
            Effect::create_tokens(clue(), 1),
            Effect::create_tokens(elf(), 1),
            Effect::create_tokens(mowu(), 2),
        ]),
    );
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Choice").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(
        queries::choice_labels(&s),
        [
            "Create a Clue token",
            "Create an Elf Druid token",
            "Create 2 Mowu tokens"
        ]
    );
}
