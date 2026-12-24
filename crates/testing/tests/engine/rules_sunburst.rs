//! Sunburst (rule 702.44): a permanent enters with a counter for each color
//! of mana spent to cast it — +1/+1 counters if it's entering as a
//! creature (ignoring type-changing effects), charge counters otherwise.

use crate::common::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

/// Rule 702.44a: "ignoring any type-changing effects": a noncreature
/// artifact entering while March of the Machines makes artifacts creatures
/// still gets charge counters.
#[test]
fn rule_702_44a_type_changing_effects_are_ignored() {
    let s = Scenario::new()
        .battlefield(P0, &[crate::cards::ids::MARCH_OF_THE_MACHINES])
        .card_in_hand(P0, sun_relic())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let (s, relic) = cast_and_resolve(&s, "Sun Relic");
    assert!(
        s.characteristics(relic).unwrap().is_creature(),
        "a creature now"
    );
    assert_eq!(counters(&s, relic, &charge()), 3);
    assert_eq!(counters(&s, relic, &CounterKind::PlusOnePlusOne), 0);
}

/// "Sunburst" on a noncreature artifact costing {3}.
fn sun_relic() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("Sun Relic"), "Sun Relic", "{3}").sunburst()
}

/// "Sunburst" on a 0/0 artifact creature costing {3}.
fn sun_golem() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Sun Golem"),
        "Sun Golem",
        "{3}",
        &["Golem"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .sunburst()
}

/// "Return target artifact card from your graveyard to the battlefield."
fn salvage() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("Salvage"), "Salvage", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Artifact)
                .you_own(),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}

fn counters(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id)
        .and_then(|o| o.counters.get(kind).copied())
        .unwrap_or(0)
}

fn cast_and_resolve(s: &GameState, name: &str) -> (GameState, ObjectId) {
    let card = s.find_in_hand_named(P0, name).unwrap();
    let s = resolve_top(&act(
        s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    ));
    let id = s.find_on_battlefield_named(P0, name).unwrap();
    (s, id)
}

/// Rule 702.44a: a noncreature enters with a charge counter for each color
/// of mana spent to cast it (two colors and a colorless: two).
#[test]
fn rule_702_44a_charge_counters_for_each_color_spent() {
    let s = Scenario::new()
        .card_in_hand(P0, sun_relic())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let (s, relic) = cast_and_resolve(&s, "Sun Relic");
    assert_eq!(counters(&s, relic, &charge()), 2);
    assert_eq!(counters(&s, relic, &CounterKind::PlusOnePlusOne), 0);
}

/// Rule 702.44a: a creature enters with +1/+1 counters instead; the same
/// color twice counts once.
#[test]
fn rule_702_44a_a_creature_gets_plus_one_counters() {
    let s = Scenario::new()
        .card_in_hand(P0, sun_golem())
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let (s, golem) = cast_and_resolve(&s, "Sun Golem");
    assert_eq!(counters(&s, golem, &CounterKind::PlusOnePlusOne), 2);
    assert_eq!(counters(&s, golem, &charge()), 0);
    assert_eq!(s.power(golem), Some(2));
}

/// Rule 702.44b: no colored mana spent, no counters; and a permanent put
/// onto the battlefield without being cast gets none.
#[test]
fn rule_702_44b_only_colored_mana_spent_casting_it() {
    let colorless = Scenario::new()
        .card_in_hand(P0, sun_relic())
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (s, relic) = cast_and_resolve(&colorless, "Sun Relic");
    assert_eq!(counters(&s, relic, &charge()), 0);

    let returned = Scenario::new()
        .card_in_graveyard(P0, sun_relic())
        .card_in_hand(P0, salvage())
        .mana(P0, ManaType::Black, 1)
        .build();
    let relic = returned.find_in_graveyard_named(P0, "Sun Relic").unwrap();
    let spell = returned.find_in_hand_named(P0, "Salvage").unwrap();
    let s = resolve_top(&act(
        &returned,
        GameAction::cast(P0, spell)
            .targets(vec![Target::Object(relic)])
            .payment(Payment::from_pool())
            .build(),
    ));
    let relic = s.find_on_battlefield_named(P0, "Sun Relic").unwrap();
    assert_eq!(counters(&s, relic, &charge()), 0, "not cast: no counters");
}

/// Rule 702.44d: "when you next cast an artifact spell this turn, that spell
/// gains sunburst", twice: each instance works separately, by what the spell
/// is (702.44a), and only for that spell.
#[test]
fn rule_702_44d_a_spell_given_sunburst_twice() {
    let array = || {
        CardDefinition::instant(OracleId::new("Array"), "Array", "{0}").spell(
            vec![],
            Effect::Delayed {
                at: mtg_engine::state::DelayedAt::YouNextCast(
                    ObjectFilter::spell().with_type(CardType::Artifact),
                ),
                effect: Box::new(Effect::seq(
                    Ability::sunburst()
                        .map(|a| Effect::gain_ability(Objects::Triggering, a))
                        .to_vec(),
                )),
                targets: vec![],
                this_turn: true,
            },
        )
    };
    let relic = CardDefinition::artifact(OracleId::new("Relic"), "Relic", "{2}");
    let golem = CardDefinition::creature(OracleId::new("Golem"), "Golem", "{2}", &["Golem"], 1, 1)
        .also_type(CardType::Artifact);
    for (first, second, counter) in [
        (relic.clone(), golem.clone(), charge()),
        (golem, relic, CounterKind::PlusOnePlusOne),
    ] {
        let (first_name, second_name) = (first.name.clone(), second.name.clone());
        let mut s = Scenario::new()
            .card_in_hand(P0, array())
            .card_in_hand(P0, array())
            .card_in_hand(P0, first)
            .card_in_hand(P0, second)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let cast = |s: &GameState, name: &str| {
            let card = s.find_in_hand_named(P0, name).unwrap();
            cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap()
        };
        for _ in 0..2 {
            s = resolve_top(&cast(&s, "Array"));
        }
        let s = cast(&s, &first_name);
        assert_eq!(s.stack.len(), 3, "both triggers");
        let s = resolve_stack(&s);
        let got = s.find_on_battlefield_named(P0, &first_name).unwrap();
        assert_eq!(counters(&s, got, &counter), 4, "two colors, twice");
        let s = resolve_stack(&cast(&s, &second_name));
        let got = s.find_on_battlefield_named(P0, &second_name).unwrap();
        assert!(s.object(got).unwrap().counters.is_empty());
    }
}
