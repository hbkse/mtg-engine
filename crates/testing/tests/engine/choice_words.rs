//! What a decision asks for is said as the card says it: "sacrifice a
//! creature" is never asked as "sacrifice a permanent". The choice keeps the
//! description the card gave (`Wanted`), and its words come from there.

use crate::cards::ids::*;
use crate::common::*;
use crate::queries_common::*;
use mtg_engine::ability::StaticAbility;
use mtg_engine::effect::{CardDestination, PlayerRef, ResolutionCost};
use mtg_engine::mana::ManaCost;
use mtg_engine::target::{ControllerFilter, FilterZone};
use mtg_engine::*;
use serde_json::Value;
use std::collections::BTreeSet;

/// A table with something of every kind to choose: both players control
/// creatures, lands and artifacts, and have cards in every other zone.
fn table() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, ISLAND, ISLAND, FOREST])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST, FOREST])
        .battlefield_tapped(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .hand(P1, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .library(P0, &[BEAR_CUB, ISLAND, FOREST, LIGHTNING_BOLT])
        .sideboard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 6)
}

/// What the player is asked.
fn asked(s: &GameState) -> String {
    queries::pending_description(s)
        .unwrap_or_else(|| panic!("a decision"))
        .text
}

/// The question a spell with this effect asks as it resolves, after the "you
/// may" if it has one.
fn asks(effect: Effect) -> String {
    let id = OracleId::new("test-asks");
    let spell = CardDefinition::sorcery(id.clone(), "Test Asks", "{0}").spell(vec![], effect);
    let s = table().card_in_hand(P0, spell).build();
    asked(&resolve_top(&cast(&s, P0, &id, vec![], Payment::default())))
}

/// The question a creature with this ability asks as it enters.
fn asks_as_it_enters(ability: Ability) -> String {
    let id = OracleId::new("test-enters");
    let creature =
        CardDefinition::creature(id.clone(), "Test Enters", "{0}", &[], 1, 1).with_ability(ability);
    let s = table().card_in_hand(P0, creature).build();
    asked(&resolve_top(&cast(&s, P0, &id, vec![], Payment::default())))
}

fn sacrifices(player: PlayerRef, filter: ObjectFilter, count: i32) -> Effect {
    Effect::PlayerSacrifices {
        player,
        filter,
        count: Amount::Fixed(count),
    }
}

/// "Pay this, or lose 1 life."
fn unless_paid(cost: ResolutionCost) -> Effect {
    Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost,
        then: None,
        otherwise: Some(Box::new(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(1),
        })),
    }
}

/// Rule 701.21a.
#[test]
fn a_sacrifice_says_what_is_sacrificed() {
    use PlayerRef::{Controller, EachOpponent};
    let creature = ObjectFilter::creature;
    assert_eq!(
        asks(sacrifices(Controller, creature(), 1)),
        "Sacrifice a creature"
    );
    assert_eq!(
        asks(sacrifices(Controller, creature().you_control(), 1)),
        "Sacrifice a creature"
    );
    assert_eq!(
        asks(sacrifices(EachOpponent, creature(), 1)),
        "Sacrifice a creature"
    );
    assert_eq!(
        asks(sacrifices(
            Controller,
            ObjectFilter::permanent().with_type(CardType::Land),
            2
        )),
        "Sacrifice 2 lands"
    );
    assert_eq!(
        asks(sacrifices(
            Controller,
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
            1
        )),
        "Sacrifice an artifact or creature"
    );
    // Only "permanent" on the card is "permanent" in the question.
    assert_eq!(
        asks(sacrifices(Controller, ObjectFilter::permanent(), 1)),
        "Sacrifice a permanent"
    );
}

/// Rule 118.12: costs paid as an effect resolves.
#[test]
fn a_cost_paid_on_resolution_says_what_it_takes() {
    let creature_card = || ObjectFilter::card_in_hand().with_type(CardType::Creature);
    assert_eq!(
        asks(unless_paid(ResolutionCost::Sacrifice {
            filter: ObjectFilter::creature(),
        })),
        "Sacrifice a creature"
    );
    assert_eq!(
        asks(unless_paid(ResolutionCost::DiscardMatching {
            filter: creature_card(),
        })),
        "Discard a creature card"
    );
    assert_eq!(
        asks(unless_paid(ResolutionCost::SacrificeOrDiscard {
            sacrifice: ObjectFilter::permanent().with_type(CardType::Artifact),
            discard: creature_card(),
        })),
        "Sacrifice an artifact or discard a creature card"
    );
    assert_eq!(
        asks(unless_paid(ResolutionCost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Bear"),
        })),
        "Behold a Bear"
    );
    assert_eq!(
        asks(unless_paid(ResolutionCost::ManaAndSacrifice {
            mana: ManaCost::parse("{1}").unwrap(),
            filter: ObjectFilter::creature(),
        })),
        "Pay {1} and sacrifice a creature"
    );
}

/// Rule 608.2d.
#[test]
fn an_object_chosen_on_resolution_is_said_as_the_card_says_it() {
    let creature = ObjectFilter::creature;
    let me = PlayerRef::Controller;
    let them = PlayerRef::EachOpponent;
    assert_eq!(
        asks(Effect::choose_objects(me, creature().you_control(), 1)),
        "Choose a creature you control"
    );
    assert_eq!(
        asks(Effect::choose_objects(
            me,
            creature().opponent_controls(),
            2
        )),
        "Choose 2 creatures your opponents control"
    );
    assert_eq!(
        asks(Effect::choose_any_number(me, creature())),
        "Choose any number of creatures"
    );
    // Rule 109.5: "you" is the spell's controller; the opponent choosing
    // reads it from their side.
    assert_eq!(
        asks(Effect::choose_objects(them, creature().you_control(), 1)),
        "Choose a creature an opponent controls"
    );
    assert_eq!(
        asks(Effect::choose_objects(
            them,
            creature().opponent_controls(),
            1
        )),
        "Choose a creature you control"
    );
    assert_eq!(
        asks(Effect::UntapUpTo {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            max: 2,
        }),
        "Untap up to 2 lands"
    );
    assert_eq!(
        asks(Effect::TapAnyNumber {
            filter: creature().you_control().tapped(false),
        }),
        "Choose any number of untapped creatures you control to tap"
    );
    assert_eq!(
        asks(Effect::DistributeCounters {
            among: creature().you_control(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
        }),
        "Distribute 2 +1/+1 counters among any number of creatures you control"
    );
}

/// Rules 701.23a, 400.11b.
#[test]
fn a_card_looked_for_is_said_as_the_card_says_it() {
    assert_eq!(
        asks(Effect::Search {
            filter: ObjectFilter::basic_land_card_in_library(),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::Hand,
            shuffle: true,
        }),
        "Choose up to one basic land card to put into your hand"
    );
    assert_eq!(
        asks(Effect::from_outside_game_to_hand(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Instant)
        )),
        "Choose an instant card you own from outside the game to put into your hand"
    );
}

/// Rules 614.1c, 614.12a, 707.5, 702.82a.
#[test]
fn a_choice_as_it_enters_says_what_is_chosen() {
    let creature = ObjectFilter::creature;
    assert_eq!(
        asks_as_it_enters(Ability::as_enters_choose_object(
            creature().opponent_controls(),
            None
        )),
        "Choose a creature an opponent controls for Test Enters as it enters"
    );
    assert_eq!(
        asks_as_it_enters(Ability::Static(StaticAbility::Devour {
            filter: creature(),
            per: 1,
        })),
        "Choose creatures to sacrifice as Test Enters enters"
    );
    assert_eq!(
        asks_as_it_enters(Ability::Static(StaticAbility::EntersOnlyIf {
            action: mtg_engine::ability::EntryAction::Sacrifice,
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            count: Amount::Fixed(1),
            optional: false,
        })),
        "Choose a land to sacrifice for Test Enters to enter"
    );
}

/// A number the card counts ("mana value X or less") is said as the number it
/// is when the question is asked (rule 608.2i).
#[test]
fn an_amount_in_what_is_asked_for_is_said_as_its_number() {
    let lands = Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: mtg_engine::effect::Aggregate::Count,
    };
    assert_eq!(
        asks(Effect::choose_objects(
            PlayerRef::Controller,
            ObjectFilter::creature().max_mana_value_amount(lands),
            1
        )),
        "Choose a creature with mana value 6 or less"
    );
}

/// A game saved before the choice kept its description is still asked, by
/// what the candidates are.
#[test]
fn a_choice_saved_without_its_description_is_asked_by_its_candidates() {
    let id = OracleId::new("test-asks");
    let spell = CardDefinition::sorcery(id.clone(), "Test Asks", "{0}").spell(
        vec![],
        sacrifices(PlayerRef::Controller, ObjectFilter::creature(), 1),
    );
    let s = table().card_in_hand(P0, spell).build();
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::default()));
    let mut saved = serde_json::to_value(&s).unwrap();
    let choice = &mut saved["pending"]["EffectChoice"]["choice"]["Sacrifice"];
    assert!(choice.as_object_mut().unwrap().remove("wanted").is_some());
    let old: GameState = serde_json::from_value(saved).unwrap();
    assert_eq!(asked(&old), "Sacrifice a permanent");
}

/// What a description asks for is said, not left out: how big, what color,
/// whose, one of what.
#[test]
fn a_description_says_its_qualities() {
    let said = queries::describe::describe_filter_a;
    let creature = ObjectFilter::creature;
    let card = |zone| ObjectFilter::in_zone(zone);
    let either = |of: Vec<ObjectFilter>, filter: ObjectFilter| filter.any_of(of);
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    for (filter, words) in [
        (creature().max_power(2), "a creature with power 2 or less"),
        (
            creature().you_control().min_toughness(4),
            "a creature you control with toughness 4 or greater",
        ),
        (creature().multicolored(), "a multicolored creature"),
        (creature().face_down(true), "a face-down creature"),
        (
            creature().controlled_by_that_player(),
            "a creature that player controls",
        ),
        (
            creature()
                .you_control()
                .except(ObjectFilter::permanent().you_own()),
            "a creature you control that you don't own",
        ),
        // Rule 109.2.
        (ObjectFilter::permanent().subtype("Goblin"), "a Goblin"),
        (card(FilterZone::Exile).you_own(), "a card you own in exile"),
        (
            card(FilterZone::Graveyard).owned_by(ControllerFilter::Opponent),
            "a card in an opponent's graveyard",
        ),
        // Rule 110.4.
        (
            card(FilterZone::Hand)
                .you_own()
                .any_type(&CardType::PERMANENT_TYPES),
            "a permanent card in your hand",
        ),
        (
            either(
                vec![any().subtype("Rogue"), any().subtype("Wizard")],
                creature(),
            ),
            "a Rogue or Wizard creature",
        ),
        (
            either(
                vec![
                    any().supertype(Supertype::Legendary),
                    any().with_type(CardType::Artifact),
                    any().subtype("Saga"),
                ],
                card(FilterZone::Hand).you_own(),
            ),
            "a legendary card, artifact card or Saga card in your hand",
        ),
        // Rule 609.7a.
        (
            any()
                .color(Color::Red)
                .with(mtg_engine::target::Predicate::ChoosableDamageSource),
            "a red source",
        ),
    ] {
        assert_eq!(said(&filter), words);
    }
    assert_eq!(
        queries::describe::describe_filter_plural(&ObjectFilter::permanent().subtype("Elf")),
        "Elves"
    );
}

/// Every choice among `candidates` keeps what the card asks for: a kind of
/// choice that doesn't can only be asked in words that guess. A new one gets
/// `wanted`, or a line here with why its words need none.
#[test]
fn every_choice_among_candidates_knows_what_it_asks_for() {
    // Their words say all there is to say, or name what they're about.
    let says_it_itself = BTreeSet::from([
        "Blight",
        "ChooseAttackers",
        "ChooseEnchanted",
        "ChoosePlayer",
        "ChooseTargetOfOpponentsChoice",
        "EnterRevealing",
        "Fight",
        "LegendRule",
        "OpeningHand",
        "RevealFromOutsideGame",
        "UntapStep",
    ]);
    let schema: Value =
        serde_json::from_str(include_str!("../../../../schema/engine.schema.json")).unwrap();
    let mut without = BTreeSet::new();
    for of in ["Decision", "EffectChoice"] {
        for variant in schema["$defs"][of]["oneOf"].as_array().unwrap() {
            let Some(variants) = variant["properties"].as_object() else {
                continue;
            };
            for (name, fields) in variants {
                let has = |field: &str| fields["properties"].get(field).is_some();
                if has("candidates") && !["wanted", "sacrifice"].into_iter().any(has) {
                    without.insert(name.as_str());
                }
            }
        }
    }
    assert_eq!(without, says_it_itself);
}

/// What the targets `query` asks for are asked for as, and described as.
fn target_words(s: &GameState, query: &queries::TargetQuery) -> Vec<(String, String)> {
    queries::target_options(s, P0, query)
        .expect("targets")
        .into_iter()
        .map(|o| (o.prompt, o.description))
        .collect()
}

/// Rule 601.2d: a prompt to divide something says what.
#[test]
fn what_is_divided_is_named() {
    let spell = |name: &str, x: Option<u32>| {
        let s = Scenario::new()
            .hand(P0, &named_all(&[name]))
            .battlefield(P0, &[BEAR_CUB, FOREST])
            .build();
        let card = in_hand(&s, name);
        target_words(&s, &queries::TargetQuery::spell(card).x(x)).remove(0)
    };
    let said = |prompt: &str, description: &str| (prompt.to_string(), description.to_string());
    // "Arc Lightning deals 3 damage divided as you choose among one, two, or
    // three targets."
    assert_eq!(
        spell("Arc Lightning", None),
        said(
            "Divide 3 damage among up to 3 targets",
            "3 damage divided among up to 3 targets"
        )
    );
    // "Hail of Arrows deals X damage divided as you choose among any number of
    // target attacking creatures."
    assert_eq!(
        spell("Hail of Arrows", None).0,
        "Divide X damage among any number of target attacking creatures"
    );
    assert_eq!(
        spell("Hail of Arrows", Some(3)).0,
        "Divide 3 damage among any number of target attacking creatures"
    );
    // "Prevent the next 4 damage that would be dealt this turn to any number of
    // targets, divided as you choose."
    assert_eq!(
        spell("Embolden", None),
        said(
            "Divide the next 4 damage to prevent among any number of targets",
            "the next 4 damage to prevent divided among any number of targets"
        )
    );
    // "Distribute three +1/+1 counters among one, two, or three target
    // creatures. For each +1/+1 counter you put on a creature this way, remove
    // a +1/+1 counter from that creature at the beginning of the next cleanup
    // step."
    assert_eq!(
        spell("Bounty of the Hunt", None),
        said(
            "Distribute 3 +1/+1 counters among up to 3 target creatures",
            "3 +1/+1 counters distributed among up to 3 target creatures"
        )
    );
    // "Jaws of Stone deals X damage divided as you choose among any number of
    // targets, where X is the number of Mountains you control as you cast this
    // spell."
    assert_eq!(
        spell("Jaws of Stone", None),
        said(
            "Divide 0 damage among any number of targets",
            "X damage divided among any number of targets"
        )
    );
}
