//! Keyword abilities that are activated abilities written as a builder:
//! transmute (702.53), forecast (702.57), aura swap (702.65), fortify
//! (702.67), transfigure (702.71) and reinforce (702.77).

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::*;

fn creature_card(name: &str, cost: &str, ability: Ability) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        cost,
        &["Wizard"],
        1,
        1,
    )
    .with_ability(ability)
}

fn library_card(s: &GameState, oracle: &OracleId) -> ObjectId {
    find_in_library(s, P0, oracle).unwrap()
}

/// Rules 702.53a-b: "Transmute {1}{U}{U}": from hand, as a sorcery,
/// discarding it finds a card with the discarded card's mana value (2:
/// the Bears, not the Hill Giant); not from the battlefield.
#[test]
fn rule_702_53a_transmute_finds_a_card_of_the_same_mana_value() {
    let card = creature_card("Transmuter", "{1}{U}", Ability::transmute("{1}{U}{U}"));
    let s = Scenario::new()
        .card_in_hand(P0, card.clone())
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let me = s.find_in_hand_named(P0, "Transmuter").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::from_pool()).unwrap());
    let giant = library_card(&s, &HILL_GIANT);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 4 isn't 2"
    );
    let bears = library_card(&s, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard_named(P0, "Transmuter").is_some());

    // Rule 702.53a: only as a sorcery (not with a spell on the stack);
    // 702.53b: it exists on the battlefield but can't be activated there.
    let s = Scenario::new()
        .card_in_hand(P0, card.clone())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let s = Scenario::new().mana(P0, ManaType::Blue, 3).add_to(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let me = s.find_in_hand_named(P0, "Transmuter").unwrap();
    assert!(activate(&s, P0, me, 0, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .permanent(P0, card)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let me = s.find_on_battlefield_named(P0, "Transmuter").unwrap();
    assert!(activate(&s, P0, me, 0, vec![], Payment::from_pool()).is_err());
}

/// Rule 702.71a: "Transfigure {1}{B}{B}": sacrificing it (mana value 2)
/// puts a creature card with mana value 2 from the library onto the
/// battlefield.
#[test]
fn rule_702_71a_transfigure_finds_a_creature_of_the_same_mana_value() {
    let card = creature_card("Transfigurer", "{1}{B}", Ability::transfigure("{1}{B}{B}"));
    let s = Scenario::new()
        .permanent(P0, card)
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let me = s.find_on_battlefield_named(P0, "Transfigurer").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::from_pool()).unwrap());
    let bears = library_card(&s, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard_named(P0, "Transfigurer").is_some());
}

/// Rules 702.77a-b: "Reinforce 2—{1}{W}" from hand puts two +1/+1
/// counters on target creature at instant speed (here with a spell on the
/// stack); "Reinforce X—{X}{W}" puts X.
#[test]
fn rule_702_77a_reinforce_puts_counters_from_hand() {
    let two = creature_card(
        "Reinforcer",
        "{2}{W}",
        Ability::reinforce(Amount::Fixed(2), "{1}{W}"),
    );
    let x = creature_card("Swell", "{3}{W}", Ability::reinforce(Amount::X, "{X}{W}"));
    let s = Scenario::new()
        .card_in_hand(P0, two)
        .card_in_hand(P0, x)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = Scenario::new().mana(P0, ManaType::White, 6).add_to(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let me = s.find_in_hand_named(P0, "Reinforcer").unwrap();
    let s = activate(
        &s,
        P0,
        me,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(4));
    let swell = s.find_in_hand_named(P0, "Swell").unwrap();
    let s = activate_x(
        &s,
        P0,
        swell,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        3,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(7));
}

/// Rules 702.57a-b: "Forecast — {1}{W}, Reveal this card from your hand:
/// You gain 2 life": only from hand, only during its owner's upkeep, and
/// only once each turn.
#[test]
fn rule_702_57b_forecast_only_in_your_upkeep_once_each_turn() {
    let text = "Forecast — {1}{W}, Reveal this card from your hand: You gain 2 life.";
    let card = creature_card(
        "Forecaster",
        "{3}{W}",
        Ability::forecast(
            vec![Cost::Mana(ManaCost::parse("{1}{W}").unwrap())],
            vec![],
            Effect::gain_life(2),
            text,
        ),
    );
    let main = Scenario::new()
        .card_in_hand(P0, card.clone())
        .mana(P0, ManaType::White, 4)
        .build();
    let me = main.find_in_hand_named(P0, "Forecaster").unwrap();
    assert!(
        activate(&main, P0, me, 0, vec![], Payment::from_pool()).is_err(),
        "not in the main phase"
    );
    let upkeep = Scenario::new()
        .card_in_hand(P0, card)
        .step(Step::Upkeep)
        .mana(P0, ManaType::White, 4)
        .build();
    let me = upkeep.find_in_hand_named(P0, "Forecaster").unwrap();
    let s = resolve_top(&activate(&upkeep, P0, me, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.player(P0).hand.contains(&me), "it stays in hand");
    assert!(
        activate(&s, P0, me, 0, vec![], Payment::from_pool()).is_err(),
        "only once each turn"
    );
}

fn fortification() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-fort"), "Fort", "{2}")
        .with_subtypes(&["Fortification"])
        .with_ability(Ability::fortify("{1}"))
}

/// Rules 702.67a / 301.6: "Fortify {1}" attaches it to target land you
/// control, as a sorcery; a creature or an opponent's land can't be
/// targeted.
#[test]
fn rule_702_67a_fortify_attaches_to_a_land_you_control() {
    let s = Scenario::new()
        .permanent(P0, fortification())
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let fort = s.find_on_battlefield_named(P0, "Fort").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    for bad in [bears, mountain] {
        assert!(
            activate(
                &s,
                P0,
                fort,
                0,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = activate(
        &s,
        P0,
        fort,
        0,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(fort).unwrap().attached_to, Some(forest));
}

/// Rules 301.6 / 704.5n: a Fortification attached to a permanent that
/// isn't a land becomes unattached.
#[test]
fn rule_301_6_a_fortification_on_a_nonland_becomes_unattached() {
    let s = Scenario::new()
        .permanent(P0, fortification())
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let fort = s.find_on_battlefield_named(P0, "Fort").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    s.object_mut(fort).unwrap().attached_to = Some(bears);
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.object(fort).unwrap().attached_to, None);
}

fn swapper() -> CardDefinition {
    CardDefinition::aura(
        OracleId::new("test-swapper"),
        "Swapper",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::aura_swap("{1}"))
}

/// Rules 702.65a-b: "Aura swap {1}": the Aura card from hand enters
/// attached to the same creature (not cast, no target) and this Aura
/// returns to hand; with an Aura card that can't enchant that creature,
/// nothing happens.
#[test]
fn rule_702_65a_aura_swap_exchanges_with_an_aura_in_hand() {
    let plating = CardDefinition::aura(
        OracleId::new("test-plating"),
        "Plating",
        "{5}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3));
    let land_aura = CardDefinition::aura(
        OracleId::new("test-land-aura"),
        "Land Aura",
        "{1}",
        ObjectFilter::permanent().with_type(CardType::Land),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, swapper())
        .card_in_hand(P0, plating)
        .card_in_hand(P0, land_aura)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let swap = s.find_on_battlefield_named(P0, "Swapper").unwrap();
    let mut s = s;
    s.object_mut(swap).unwrap().attached_to = Some(bears);
    // The Aura that can't enchant a creature: nothing happens.
    let land_aura = s.find_in_hand_named(P0, "Land Aura").unwrap();
    let idx = ability_index(&s, swap, "Aura swap");
    let t = resolve_top(&activate(&s, P0, swap, idx, vec![], Payment::from_pool()).unwrap());
    let t = option(&t, P0, 1);
    let t = choose(&t, P0, vec![land_aura]);
    assert!(t.object(swap).is_some_and(|o| o.is_on_battlefield()));
    assert!(t.player(P0).hand.contains(&land_aura));
    // The Plating swaps in.
    let plating = s.find_in_hand_named(P0, "Plating").unwrap();
    let s = resolve_top(&activate(&s, P0, swap, idx, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![plating]);
    assert_eq!(s.power(bears), Some(5));
    assert!(s.find_in_hand_named(P0, "Swapper").is_some());
}
