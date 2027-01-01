//! Keywords whose alternative cost (rule 118.9) replaces the mana cost and
//! asks for more than mana: sneak (702.190), web-slinging (702.188), evoke
//! (702.74, with 601.2h "if {W}{W} was spent to cast it").

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn sneaker() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-sneaker"),
        "Test Sneaker",
        "{3}{W}{W}",
        &["Human", "Ninja"],
        3,
        3,
    )
    .with_ability(Ability::sneak("{W}"))
}

fn sneaky_sorcery() -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("test-sneak-sorcery"),
        "Test Sneak Sorcery",
        "{5}",
    )
    .with_ability(Ability::sneak("{0}"))
    .spell(vec![], Effect::draw(1))
}

/// P0 attacks P1 with Savannah Lions and Bear Cub; P1 blocks the Cub with
/// its own Bear Cub; P0 then has priority in the declare blockers step
/// (with a Plains).
fn declare_blockers_step(scenario: Scenario) -> GameState {
    let s = scenario
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB, PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST; 3])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[lions, cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, cub);
    let s = advance_until(&s, |s| s.priority == Some(P0) && s.pending.is_none());
    assert_eq!(s.turn.step, Step::DeclareBlockers);
    s
}

fn sneak_payment(s: &GameState, returned: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Return(returned)],
        alternative: Some(AlternativeCost::Sneak),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS))
    }
}

/// Rules 702.190 / 702.190a-b / 506.3a: during the declare blockers step, a sneak
/// creature is cast for its sneak cost by returning an unblocked attacker;
/// it enters tapped and attacking the same player (never declared as an
/// attacker, so it's unblocked).
#[test]
fn sneak_returns_an_unblocked_attacker_and_enters_attacking() {
    let s = declare_blockers_step(Scenario::new().card_in_hand(P0, sneaker()));
    let card = s.find_in_hand_named(P0, "Test Sneaker").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast_from(&s, P0, card, vec![], sneak_payment(&s, lions)).unwrap();
    assert!(
        s.find_in_hand(P0, &SAVANNAH_LIONS).is_some(),
        "the Lions return to hand"
    );
    let s = resolve_top(&s);
    let ninja = s.find_on_battlefield_named(P0, "Test Sneaker").unwrap();
    let o = s.object(ninja).unwrap();
    assert!(o.tapped, "enters tapped");
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    assert!(!o.blocked);
    let life = s.player(P1).life;
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, life - 3, "it deals its combat damage");
}

/// Rule 702.190a: only an unblocked attacker pays, only during your
/// declare blockers step, and only with a creature returned.
#[test]
fn sneak_needs_an_unblocked_attacker_during_declare_blockers() {
    let s = declare_blockers_step(Scenario::new().card_in_hand(P0, sneaker()));
    let card = s.find_in_hand_named(P0, "Test Sneaker").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], sneak_payment(&s, cub)).is_err(),
        "the Cub is blocked"
    );
    let mut none = sneak_payment(&s, cub);
    none.additional.clear();
    assert!(
        cast_from(&s, P0, card, vec![], none).is_err(),
        "nothing returned"
    );
    // In the main phase there is no unblocked attacker nor sneak window.
    let main = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS])
        .card_in_hand(P0, sneaker())
        .build();
    let card = main.find_in_hand_named(P0, "Test Sneaker").unwrap();
    let lions = main.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(cast_from(&main, P0, card, vec![], sneak_payment(&main, lions)).is_err());
}

/// Rule 702.190a: "any time you could cast an instant during your declare
/// blockers step": a sorcery with sneak can be cast then, but only for its
/// sneak cost.
#[test]
fn sneak_casts_a_sorcery_during_declare_blockers() {
    let s = declare_blockers_step(Scenario::new().card_in_hand(P0, sneaky_sorcery()));
    let card = s.find_in_hand_named(P0, "Test Sneak Sorcery").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let normal = Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS));
    assert!(
        cast_from(&s, P0, card, vec![], normal).is_err(),
        "sorcery timing"
    );
    let hand = s.player(P0).hand.len();
    let s = cast_from(&s, P0, card, vec![], sneak_payment(&s, lions)).unwrap();
    let s = resolve_top(&s);
    // -1 cast, +1 Lions returned, +1 drawn.
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// "If its sneak cost was paid" (702.190b) holds for the permanent it
/// became; not when it's cast normally.
#[test]
fn sneak_cost_paid_is_remembered_by_the_permanent() {
    let s = declare_blockers_step(Scenario::new().card_in_hand(P0, sneaker()));
    let card = s.find_in_hand_named(P0, "Test Sneaker").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], sneak_payment(&s, lions)).unwrap());
    let ninja = s.find_on_battlefield_named(P0, "Test Sneaker").unwrap();
    assert_eq!(
        s.object(ninja).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Sneak)
    );
}

/// Sneak granted to cards in a graveyard ("creature cards in your
/// graveyard have sneak {W}; you may cast creature spells from your
/// graveyard using their sneak abilities", rule 601.3,
/// `Ability::CastFromGraveyardUsing`): Serra Angel is cast from the
/// graveyard for the sneak cost; not normally.
#[test]
fn granted_sneak_casts_creature_cards_from_the_graveyard() {
    let creature_cards = ObjectFilter::card_in_graveyard()
        .with_type(CardType::Creature)
        .you_control();
    let teacher = CardDefinition::enchantment(
        OracleId::new("test-sneak-teacher"),
        "Test Sneak Teacher",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_cards.clone(),
        ability: Box::new(Ability::sneak("{W}")),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_cards,
        ability: Box::new(Ability::CastFromGraveyardUsing(AlternativeCost::Sneak)),
    }));
    let s = declare_blockers_step(
        Scenario::new()
            .permanent(P0, teacher)
            .graveyard(P0, &[SERRA_ANGEL]),
    );
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let normal = Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS));
    assert!(cast_from(&s, P0, angel, vec![], normal).is_err());
    let s = cast_from(&s, P0, angel, vec![], sneak_payment(&s, lions)).unwrap();
    let s = resolve_top(&s);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.object(angel).unwrap().is_attacking());
}

/// Rules 118.9a / 601.2b / 702.190a: a card with its own sneak and one
/// granted to it has two alternative costs; its caster announces which one
/// (`Payment::alternative_instance`, in the order of its abilities as it's
/// cast: its own first). Neither is chosen for them: the first by default.
#[test]
fn a_spell_with_two_sneak_abilities_is_cast_with_either() {
    let creature_cards = ObjectFilter::card_in_graveyard()
        .with_type(CardType::Creature)
        .you_control();
    let teacher = CardDefinition::enchantment(
        OracleId::new("test-sneak-teacher"),
        "Test Sneak Teacher",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_cards.clone(),
        ability: Box::new(Ability::sneak("{W}")),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_cards,
        ability: Box::new(Ability::CastFromGraveyardUsing(AlternativeCost::Sneak)),
    }));
    let pricey = CardDefinition::creature(
        OracleId::new("test-pricey-sneaker"),
        "Test Pricey Sneaker",
        "{5}{W}",
        &["Human", "Ninja"],
        3,
        3,
    )
    .with_ability(Ability::sneak("{W}{W}"));
    let s = declare_blockers_step(
        Scenario::new()
            .permanent(P0, teacher)
            .card_in_graveyard(P0, pricey),
    );
    let card = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Pricey Sneaker")
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], sneak_payment(&s, lions)).is_err(),
        "its own {{W}}{{W}} needs two Plains"
    );
    let granted = Payment {
        alternative_instance: Some(1),
        ..sneak_payment(&s, lions)
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], granted).unwrap());
    let ninja = s
        .find_on_battlefield_named(P0, "Test Pricey Sneaker")
        .unwrap();
    assert!(s.object(ninja).unwrap().is_attacking());
}

/// Rules 118.9a / 601.2b / 702.34a: a card with its own flashback that gains
/// another ("the flashback cost is equal to its mana cost") is cast for
/// either: each is offered, and the rest of its own cost ("discard a card")
/// goes with its own only.
#[test]
fn a_card_with_two_flashback_abilities_is_cast_for_either() {
    let recall = CardDefinition::instant(OracleId::new("test-recall"), "Recall", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Instant),
        )],
        Effect::GainFlashbackForManaCost {
            what: Objects::Target(0),
        },
    );
    let cheap = CardDefinition::instant(OracleId::new("test-cheap"), "Cheap Instant", "{W}")
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_ability(Ability::flashback("{W}{W}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::DiscardCard));
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .card_in_hand(P0, recall)
        .hand(P0, &[FOREST])
        .card_in_graveyard(P0, cheap)
        .build();
    let card = s.player(P0).graveyard[0];
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let recall = s.find_in_hand_named(P0, "Recall").unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.flashback.as_deref(), Some("{W}{W}"));
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            recall,
            vec![Target::Object(card)],
            Payment::default(),
        )
        .unwrap(),
    );

    let info = queries::cast_info(&s, card, false).unwrap();
    let offered: Vec<_> = info
        .keyword_costs
        .iter()
        .map(|k| (k.alternative, k.instance, k.cost.as_str(), k.costs.len()))
        .collect();
    assert_eq!(
        offered,
        [
            (
                AlternativeCost::Flashback,
                Some(0),
                "{W}{W}, Discard a card",
                1
            ),
            (AlternativeCost::Flashback, Some(1), "{W}", 0),
        ]
    );
    assert!(info.flashback.is_none() && info.costs.is_empty());

    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let pay = |n: usize, instance, additional| Payment {
        alternative: Some(AlternativeCost::Flashback),
        alternative_instance: instance,
        additional,
        ..Payment::tap(&plains[..n])
    };
    let discard = vec![AdditionalCost::Discard(forest)];
    let cast = |payment| cast_from(&s, P0, card, vec![], payment);
    assert!(cast(pay(1, None, vec![])).is_err());
    assert!(cast(pay(2, Some(0), vec![])).is_err());
    assert!(cast(pay(1, Some(2), vec![])).is_err());
    let own = cast(pay(2, Some(0), discard)).unwrap();
    assert!(own.player(P0).hand.is_empty());
    let granted = cast(pay(1, Some(1), vec![])).unwrap();
    assert_eq!(granted.player(P0).hand, [forest]);
    // Exiled as it leaves the stack, whichever it was.
    for s in [own, granted] {
        assert_eq!(resolve_top(&s).exile.len(), 1);
    }

    // With mana for that one alone, it can still be played.
    let mut poor = s.clone();
    poor.object_mut(plains[0]).unwrap().tapped = true;
    let playable = queries::playable_cards(&poor, P0).cards;
    assert!(playable.iter().any(|c| c.object == card));
}

fn web_slinger() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-web-slinger"),
        "Test Web-Slinger",
        "{4}{G}",
        &["Spider", "Hero"],
        4,
        4,
    )
    .with_ability(Ability::web_slinging("{G}"))
}

fn web_slinging_payment(s: &GameState, returned: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Return(returned)],
        alternative: Some(AlternativeCost::WebSlinging),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &FOREST))
    }
}

/// Rules 702.188 / 702.188a: cast for its web-slinging cost by returning a tapped
/// creature you control to its owner's hand; an untapped one can't pay,
/// nor can nothing.
#[test]
fn web_slinging_returns_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SAVANNAH_LIONS])
        .battlefield_tapped(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, web_slinger())
        .build();
    let card = s.find_in_hand_named(P0, "Test Web-Slinger").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], web_slinging_payment(&s, lions)).is_err(),
        "the Lions are untapped"
    );
    let mut nothing = web_slinging_payment(&s, angel);
    nothing.additional.clear();
    assert!(cast_from(&s, P0, card, vec![], nothing).is_err());
    let s = cast_from(&s, P0, card, vec![], web_slinging_payment(&s, angel)).unwrap();
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let s = resolve_top(&s);
    let spider = s.find_on_battlefield_named(P0, "Test Web-Slinger").unwrap();
    assert_eq!(
        s.object(spider).unwrap().alternative_cost_paid,
        Some(AlternativeCost::WebSlinging),
        "cast using web-slinging"
    );
    assert!(!s.object(spider).unwrap().tapped);
}

/// Rule 610.5: "each legendary spell you cast has web-slinging {G}": the
/// spell has it as it's cast, so it may be cast for that cost; a
/// nonlegendary one doesn't.
#[test]
fn granted_web_slinging_can_be_paid() {
    let granter =
        CardDefinition::enchantment(OracleId::new("test-web-granter"), "Test Web Granter", "{0}")
            .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
                spells: ObjectFilter::spell().supertype(Supertype::Legendary),
                ability: Box::new(Ability::web_slinging("{G}")),
            }));
    let legend = CardDefinition::creature(
        OracleId::new("test-legend"),
        "Test Legend",
        "{5}{G}{G}",
        &["Human"],
        6,
        6,
    )
    .legendary();
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .permanent(P0, granter)
        .card_in_hand(P0, legend)
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert!(cast_from(&s, P0, angel, vec![], web_slinging_payment(&s, lions)).is_err());
    let card = s.find_in_hand_named(P0, "Test Legend").unwrap();
    let s = cast_from(&s, P0, card, vec![], web_slinging_payment(&s, lions)).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

fn evoker() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-evoker"),
        "Test Evoker",
        "{3}{W}{W}",
        &["Elemental"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .evoke("{W}")
}

/// Rules 702.74 / 702.74a: cast for its evoke cost, the creature enters, its own
/// "enters" ability triggers along with the evoke sacrifice, and it's
/// sacrificed; cast for its mana cost, it stays.
#[test]
fn evoke_casts_for_the_evoke_cost_and_sacrifices_it() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .card_in_hand(P0, evoker())
        .build();
    let card = s.find_in_hand_named(P0, "Test Evoker").unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let evoked = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::tap(&plains[..1])
    };
    let life = s.player(P0).life;
    let e = resolve_top(&cast_from(&s, P0, card, vec![], evoked).unwrap());
    assert_eq!(
        e.stack.len(),
        2,
        "its enters ability and the evoke sacrifice"
    );
    let e = resolve_top(&resolve_top(&e));
    assert!(e.find_on_battlefield_named(P0, "Test Evoker").is_none());
    assert!(e.find_in_graveyard_named(P0, "Test Evoker").is_some());
    assert_eq!(e.player(P0).life, life + 3);
    assert_eq!(e.permanents_controlled_by(P0).len(), 5, "only the Plains");

    let n = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&plains)).unwrap());
    assert_eq!(n.stack.len(), 1, "no sacrifice");
    let n = resolve_top(&n);
    assert!(n.find_on_battlefield_named(P0, "Test Evoker").is_some());
}

/// Rule 601.2h: "if {W}{W} was spent to cast it" counts the white mana
/// that paid the total cost: two Plains and a Forest paying {1}{W/G}{W/G}
/// spend two white; a Plains and two Forests spend one.
#[test]
fn mana_of_a_type_spent_to_cast_counts_what_paid() {
    let card = CardDefinition::creature(
        OracleId::new("test-two-white"),
        "Test Two White",
        "{1}{W/G}{W/G}",
        &["Elemental"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaOfTypeSpentToCast(ManaType::White),
                },
                n: 2,
            },
            vec![],
            Effect::gain_life(5),
        )
        .with_text("When this creature enters, if {W}{W} was spent to cast it, you gain 5 life."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, FOREST])
        .card_in_hand(P0, card)
        .build();
    let id = s.find_in_hand_named(P0, "Test Two White").unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let white = resolve_top(
        &cast_from(
            &s,
            P0,
            id,
            vec![],
            Payment::tap(&[plains[0], plains[1], forest]),
        )
        .unwrap(),
    );
    assert_eq!(white.stack.len(), 1, "two white mana were spent");
    let s2 = Scenario::new()
        .battlefield(P0, &[PLAINS, FOREST, FOREST])
        .card_in_hand(P0, CardDefinition::clone(&s.object(id).unwrap().card))
        .build();
    let id = s2.find_in_hand_named(P0, "Test Two White").unwrap();
    let lands: Vec<ObjectId> = s2.permanents_controlled_by(P0);
    let green = resolve_top(&cast_from(&s2, P0, id, vec![], Payment::tap(&lands)).unwrap());
    assert!(green.stack.is_empty(), "one white mana");
}

/// Rule 118.9: a printed alternative cost with parts that aren't mana
/// ("pay 6 life and sacrifice three black creatures rather than pay this
/// spell's mana cost"): the objects are named in the payment and paid only
/// with that cost.
#[test]
fn a_printed_alternative_cost_with_life_and_sacrifices() {
    let sac = || Cost::SacrificeMatching(ObjectFilter::creature().color(Color::Black));
    let demon = CardDefinition::creature(OracleId::new("test-demon"), "Demon", "{9}", &[], 9, 9)
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::PayLife(6), sac(), sac(), sac()],
            spend_only_mana_from: None,
        });
    let rat = || CardDefinition::creature(OracleId::new("test-rat"), "Rat", "{B}", &[], 1, 1);
    let s = Scenario::new()
        .card_in_hand(P0, demon)
        .permanent(P0, rat())
        .permanent(P0, rat())
        .permanent(P0, rat())
        .build();
    let card = s.find_in_hand_named(P0, "Demon").unwrap();
    let rats: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Rat")
        .collect();
    let pay = |ids: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, card, vec![], pay(&rats[..2])).is_err());
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "its mana cost can't be paid"
    );
    let s = cast_from(&s, P0, card, vec![], pay(&rats)).unwrap();
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Rule 118.9: "you may pay {W} and tap four untapped creatures you control
/// with flying rather than pay this spell's mana cost".
#[test]
fn a_printed_alternative_cost_with_mana_and_tapping() {
    let angel = CardDefinition::creature(OracleId::new("test-angel"), "Angel", "{7}", &[], 7, 7)
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::parse("{W}").unwrap(),
            condition: None,
            additional: vec![Cost::tap_matching(
                ObjectFilter::creature()
                    .with_keyword(Keyword::Flying)
                    .you_control(),
                4,
            )],
            spend_only_mana_from: None,
        });
    let bird = || {
        CardDefinition::creature(OracleId::new("test-bird"), "Bird", "{W}", &[], 1, 1)
            .with_keywords(&[Keyword::Flying])
    };
    let mut scenario = Scenario::new()
        .card_in_hand(P0, angel)
        .mana(P0, ManaType::White, 1);
    for _ in 0..4 {
        scenario = scenario.permanent(P0, bird());
    }
    let s = scenario.build();
    let card = s.find_in_hand_named(P0, "Angel").unwrap();
    let birds: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Bird")
        .collect();
    let pay = |ids: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, card, vec![], pay(&birds[..3])).is_err());
    let s = cast_from(&s, P0, card, vec![], pay(&birds)).unwrap();
    assert!(birds.iter().all(|b| s.object(*b).unwrap().tapped));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// "You may cast this card from your graveyard by paying {3}{R} and
/// exiling two other cards from your graveyard rather than paying its mana
/// cost."
fn graveyard_caster() -> CardDefinition {
    let exile_other = || Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own().other());
    CardDefinition::creature(
        OracleId::new("test-grave-goblin"),
        "Grave Goblin",
        "{2}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(Ability::AlternativeCost {
        cost: ManaCost::parse("{3}{R}").unwrap(),
        condition: Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_graveyard().you_own(),
        }),
        additional: vec![exile_other(), exile_other()],
        spend_only_mana_from: None,
    })
    .with_ability(Ability::CastFromGraveyardUsing(AlternativeCost::Printed))
}

/// Rules 601.3 / 118.9: an alternative cost to cast the card from its
/// owner's graveyard: from there only with that cost (exiling other cards,
/// not itself), never for its mana cost; from the hand only for its mana
/// cost. A client is offered it there (`CastInfo::keyword_costs`).
#[test]
fn an_alternative_cost_to_cast_it_from_the_graveyard() {
    let s = Scenario::new()
        .card_in_graveyard(P0, graveyard_caster())
        .graveyard(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_graveyard_named(P0, "Grave Goblin").unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let info = mtg_engine::queries::cast_info(&s, card, false).unwrap();
    let offer = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Printed)
        .unwrap();
    assert!(offer.required, "the only way to cast it from there");
    assert_eq!(offer.costs.len(), 2);
    for cost in &offer.costs {
        assert_eq!(cost.candidates, [forest, island]);
    }
    assert!(mtg_engine::queries::can_cast(&s, card, false, None));
    let pay = |exiled: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "not for its mana cost from the graveyard"
    );
    assert!(
        cast_from(&s, P0, card, vec![], pay(&[forest])).is_err(),
        "two cards"
    );
    assert!(
        cast_from(&s, P0, card, vec![], pay(&[forest, card])).is_err(),
        "other cards"
    );
    let cast = cast_from(&s, P0, card, vec![], pay(&[forest, island])).unwrap();
    assert_eq!(cast.stack.len(), 1);
    assert_eq!(cast.exile.len(), 2);
    assert_eq!(cast.player(P0).mana_pool.total(), 0);

    // From the hand, the alternative cost isn't there.
    let s = Scenario::new()
        .card_in_hand(P0, graveyard_caster())
        .graveyard(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Grave Goblin").unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    assert!(cast_from(&s, P0, card, vec![], pay(&[forest, island])).is_err());
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}

fn cruel_exile() -> CardDefinition {
    let that_card = || {
        ObjectFilter::card_in_exile()
            .among(Objects::named("exiled"))
            .not_type(CardType::Land)
    };
    CardDefinition::sorcery(OracleId::new("test-cruel-exile"), "Test Cruel Exile", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ExileFromTopUntil {
                player: PlayerRef::Controller,
                until: mtg_engine::effect::ExileUntil::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                ),
                with_source: false,
            }
            .named("exiled"),
            Effect::CastIfAble {
                less: 0,
                what: Objects::Matching(that_card()),
                player: PlayerRef::Controller,
                free: false,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: Some(mtg_engine::effect::OfferedCost::rather_than_mana_cost(
                    vec![Cost::DiscardCard],
                )),
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
        ]),
    )
}

fn offered_discard(card: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Offered),
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    }
}

/// Rules 118.9 / 608.2g / 701.9a: "You may cast that card by discarding a
/// card rather than paying its mana cost": cast as the effect resolves,
/// with the discarded card named in the payment and no mana; only that way,
/// and only then.
#[test]
fn an_effect_may_offer_casting_by_discarding_rather_than_paying_mana() {
    let s = Scenario::new()
        .card_in_hand(P0, cruel_exile())
        .hand(P0, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Cruel Exile").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { cost: Some(_), .. },
            ..
        })
    ));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let at = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, bolt, at.clone(), Payment::from_pool()).is_err(),
        "not for its mana cost"
    );
    let no_discard = Payment {
        alternative: Some(AlternativeCost::Offered),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, bolt, at.clone(), no_discard).is_err());
    let cast = cast_from(&s, P0, bolt, at.clone(), offered_discard(lions)).unwrap();
    assert!(
        cast.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some(),
        "discarded"
    );
    assert_eq!(cast.player(P0).mana_pool.total(), 1, "no mana spent");
    let cast = resolve_top(&cast);
    assert_eq!(cast.player(P1).life, 17);
    // Declined, it stays in exile.
    let declined = option(&s, P0, 0);
    assert_eq!(declined.object(bolt).map(|o| o.zone), Some(Zone::Exile));
}

/// Rule 118.9: an offered alternative cost exists only as the effect
/// offering it resolves.
#[test]
fn an_offered_cost_is_not_available_otherwise() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SAVANNAH_LIONS])
        .build();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            offered_discard(lions)
        )
        .is_err()
    );
}

/// "[Once each turn,] you may pay {G} rather than pay the mana cost for
/// spells you cast."
fn alternative_cost_static(name: &str, once_each_turn: bool) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(name), name, "{0}").with_ability(Ability::Static(
        StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::in_zone(FilterZone::Any),
            cost: ManaCost::parse("{G}").unwrap(),
            once_each_turn,
            casters: mtg_engine::ability::Who::You,
            x_is: None,
            other: vec![],
            as_though_flash: false,
        },
    ))
}

fn allowed() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::from_pool()
    }
}

/// Rules 709.3a / 716.3a: "you may pay {0} rather than pay the mana cost for
/// a spell you cast with mana value 1 or less" (As Foretold) goes by the half
/// or the Adventure that's cast, not by the card in hand: it's offered for
/// those exactly when `apply` takes it.
#[test]
fn an_allowed_cost_goes_by_the_half_or_adventure_cast() {
    let foretold = CardDefinition::enchantment(OracleId::new("test-foretold"), "Foretold", "{3}")
        .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(1),
            cost: ManaCost::parse("{0}").unwrap(),
            once_each_turn: true,
            casters: mtg_engine::ability::Who::You,
            x_is: None,
            other: vec![],
            as_though_flash: false,
        }));
    let s = Scenario::new()
        .permanent(P0, foretold)
        .hand(
            P0,
            &crate::queries_common::named_all(&[
                "Reason // Believe",
                "Fire // Ice",
                "Bilbo Baggins, Burglar",
                "Bofur, Reliable Guardian",
            ]),
        )
        .build();
    let in_hand = |name: &str| s.find_in_hand_named(P0, name).unwrap();
    // {U} of {U} // {4}{G}; {1}{R} // {1}{U}.
    let (reason, fire) = (in_hand("Reason // Believe"), in_hand("Fire // Ice"));
    for (card, half, offered) in [
        (reason, SplitHalf::Left, true),
        (fire, SplitHalf::Left, false),
        (fire, SplitHalf::Right, false),
    ] {
        let found = queries::cast_action(&s, card, false, Some(half));
        assert_eq!(found.is_some(), offered, "{card:?} as its {half:?} half");
        if let Some(found) = found {
            assert!(apply(&s, found, &ApplyFlags::NONE).is_ok());
        }
    }
    // A {2}{U} creature with a {U} Adventure, and a {W} one with a {1}{W}.
    let (bilbo, bofur) = (
        in_hand("Bilbo Baggins, Burglar"),
        in_hand("Bofur, Reliable Guardian"),
    );
    assert!(queries::can_cast_as_adventure(&s, bilbo));
    let as_adventure = |card| match queries::cast_action(&s, card, false, None) {
        Some(GameAction::CastSpell { adventure, .. }) => Some(adventure),
        _ => None,
    };
    assert_eq!(as_adventure(bilbo), Some(true));
    assert_eq!(as_adventure(bofur), Some(false));
    assert!(!queries::can_cast_as_adventure(&s, bofur));
    let listed = queries::playable_cards(&s, P0).cards;
    let listed: Vec<ObjectId> = listed.iter().map(|c| c.object).collect();
    for card in [reason, bilbo, bofur] {
        assert!(listed.contains(&card), "{card:?} isn't listed");
    }
    assert!(!listed.contains(&fire));
}

/// Rules 118.9 / 601.2b / 601.2f: a static ability of a permanent you
/// control lets you pay another cost rather than a spell's mana cost; the
/// spell's mana value doesn't change (118.9c). Without such a permanent,
/// there's no such cost; an opponent's doesn't let you.
#[test]
fn a_static_ability_allows_an_alternative_cost_for_spells() {
    let s = Scenario::new()
        .permanent(P0, alternative_cost_static("Test Mutation", false))
        .hand(P0, &[CRAW_WURM, CRAW_WURM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &CRAW_WURM, vec![], allowed());
    let spell = s.stack[0].source_object();
    assert_eq!(s.characteristics(spell).unwrap().mana_value(), 6);
    let s = resolve_top(&s);
    let s = resolve_top(&cast(&s, P0, &CRAW_WURM, vec![], allowed()));
    assert_eq!(
        s.find_all_on_battlefield(P0, &CRAW_WURM).len(),
        2,
        "any number"
    );

    let theirs = Scenario::new()
        .permanent(P1, alternative_cost_static("Test Mutation", false))
        .hand(P0, &[CRAW_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&theirs, P0, &CRAW_WURM, vec![], allowed()).is_err());
}

/// Rules 118.9 / 118.9a: "once each turn, you may pay ...": each such
/// permanent allows it once each turn, and a spell has one alternative
/// cost at most.
#[test]
fn an_alternative_cost_allowed_once_each_turn() {
    let s = Scenario::new()
        .permanent(P0, alternative_cost_static("Test Once", true))
        .hand(P0, &[CRAW_WURM, CRAW_WURM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRAW_WURM, vec![], allowed()));
    assert!(
        try_cast(&s, P0, &CRAW_WURM, vec![], allowed()).is_err(),
        "once each turn"
    );
    // A second such permanent allows one more.
    let s = Scenario::new()
        .permanent(P0, alternative_cost_static("Test Once", true))
        .permanent(P0, alternative_cost_static("Other Once", true))
        .hand(P0, &[CRAW_WURM, CRAW_WURM, CRAW_WURM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRAW_WURM, vec![], allowed()));
    let s = resolve_top(&cast(&s, P0, &CRAW_WURM, vec![], allowed()));
    assert!(try_cast(&s, P0, &CRAW_WURM, vec![], allowed()).is_err());
}

/// Rules 118.9 / 601.3c / 107.14: "you may cast creature spells with mana
/// value 3 or less by paying {E} rather than paying their mana costs. If you
/// cast a spell this way, you may cast it as though it had flash": only for
/// that cost, which needs the energy; beside another such permission, each
/// is named by its instance.
#[test]
fn rule_601_3c_an_allowed_cost_that_lets_it_be_cast_as_though_it_had_flash() {
    let prayers =
        CardDefinition::enchantment(OracleId::new("test-prayers"), "Test Prayers", "{2}{G}{G}")
            .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
                spells: ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Creature)
                    .max_mana_value(3),
                cost: ManaCost::default(),
                once_each_turn: false,
                casters: mtg_engine::ability::Who::You,
                x_is: None,
                other: vec![Cost::PayEnergy(1)],
                as_though_flash: true,
            }));
    let mut s = Scenario::new()
        .permanent(P0, alternative_cost_static("Test Mutation", false))
        .permanent(P0, prayers)
        .hand(P0, &[BEAR_CUB, CRAW_WURM])
        .mana(P0, ManaType::Green, 6)
        .active_player(P1)
        .build();
    s.priority = Some(P0);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_in_hand(P0, &CRAW_WURM).unwrap();
    let by = |instance| Payment {
        alternative_instance: Some(instance),
        ..allowed()
    };
    // P1's turn, no energy: nothing.
    assert!(cast_from(&s, P0, cub, vec![], by(1)).is_err());
    assert!(!queries::can_cast(&s, cub, false, None));
    s.player_mut(P0).set_energy(1);
    // Its mana cost and the other permission's {G} don't change when.
    assert_eq!(
        cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    assert_eq!(
        cast_from(&s, P0, cub, vec![], by(0)).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    let cast = cast_from(&s, P0, cub, vec![], by(1)).unwrap();
    assert_eq!(cast.player(P0).energy(), 0);
    assert_eq!(cast.player(P0).mana_pool.total(), 6);
    assert!(queries::can_cast(&s, cub, false, None));
    let info = queries::cast_info(&s, cub, false).unwrap();
    assert_eq!(info.keyword_costs[1].cost, "Pay {E}");
    assert!(
        !queries::can_cast(&s, wurm, false, None),
        "mana value 6: no permission"
    );
}

/// "You may pay {R}{G} rather than pay this spell's mana cost. Spend only
/// mana produced by Treasures to cast it this way."
fn treasure_rhino() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-treasure-rhino"),
        "Test Treasure Rhino",
        "{2}{R}{G}",
        &["Rhino"],
        5,
        4,
    )
    .with_ability(
        Ability::alternative_cost(ManaCost::parse("{R}{G}").unwrap())
            .spending_only_mana_from(ObjectFilter::permanent().subtype("Treasure")),
    )
}

/// Rules 118.9 / 601.2h: an alternative cost payable only with mana from
/// certain sources: Treasures pay it (sacrificed for the mana, judged as
/// they last existed), a land's mana doesn't; the mana cost is paid with
/// any mana.
#[test]
fn an_alternative_cost_payable_only_with_mana_from_treasures() {
    let treasure = || cards::token(&cards::token_ids::TREASURE).unwrap();
    let s = Scenario::new()
        .card_in_hand(P0, treasure_rhino())
        .permanent(P0, treasure())
        .permanent(P0, treasure())
        .battlefield(P0, &[MOUNTAIN, FOREST, FOREST, MOUNTAIN])
        .build();
    let rhino = s.find_in_hand_named(P0, "Test Treasure Rhino").unwrap();
    let treasures: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Treasure Token")
        .collect();
    let lands: Vec<ObjectId> = [MOUNTAIN, FOREST]
        .iter()
        .flat_map(|c| s.find_all_on_battlefield(P0, c))
        .collect();
    let source = |id: ObjectId, mana: ManaType| ManaSource::new(id, 0, Some(mana));
    let alt = |sources: Vec<ManaSource>| Payment {
        mana_sources: sources,
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let paid = cast_from(
        &s,
        P0,
        rhino,
        vec![],
        alt(vec![
            source(treasures[0], ManaType::Red),
            source(treasures[1], ManaType::Green),
        ]),
    )
    .unwrap();
    assert_eq!(paid.stack.len(), 1);
    let land_mana = alt(vec![
        source(treasures[0], ManaType::Red),
        ManaSource::new(s.find_on_battlefield(P0, &FOREST).unwrap(), 0, None),
    ]);
    assert!(
        cast_from(&s, P0, rhino, vec![], land_mana).is_err(),
        "a Forest's mana can't pay it"
    );
    // The mana cost may be paid with any mana.
    assert!(cast_from(&s, P0, rhino, vec![], Payment::tap(&lands)).is_ok());

    // The client is told, and auto-payment taps the Treasures, not lands.
    let info = mtg_engine::queries::cast_info(&s, rhino, false).unwrap();
    assert_eq!(info.alternative_mana_from.as_deref(), Some("Treasures"));
    assert_eq!(
        info.labels.alternative.as_deref(),
        Some("Pay {R}{G} instead of its mana cost, with mana from Treasures only")
    );
    let action = GameAction::cast(P0, rhino)
        .payment(Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::default()
        })
        .build();
    let GameAction::CastSpell { payment, .. } =
        mtg_engine::queries::auto_payment(&s, &action).unwrap()
    else {
        panic!("a cast");
    };
    let mut used: Vec<ObjectId> = payment.mana_sources.iter().map(|m| m.source).collect();
    used.sort();
    let mut expected = treasures.clone();
    expected.sort();
    assert_eq!(used, expected);
}

/// Rules 118.9 / 601.2h: "you may exile two blue cards from your hand
/// rather than pay this spell's mana cost": two different blue cards from
/// the caster's hand, named in the payment; a nonblue one doesn't pay it.
#[test]
fn rule_118_9_exiling_cards_from_hand_as_an_alternative_cost() {
    let blue = || Cost::ExileMatching(ObjectFilter::card_in_hand().color(Color::Blue));
    let draw = CardDefinition::instant(OracleId::new("test-free-draw"), "Free Draw", "{5}{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::parse("{0}").unwrap(),
            condition: None,
            additional: vec![blue(), blue()],
            spend_only_mana_from: None,
        });
    let s = Scenario::new()
        .card_in_hand(P0, draw)
        .hand(P0, &[COUNTERSPELL, DIVINATION, LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Free Draw").unwrap();
    let id = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let pay = |exiled: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: exiled.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
        ..Payment::default()
    };
    let bolt = id(&LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, card, vec![], pay(&[id(&COUNTERSPELL), bolt])).is_err());
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            pay(&[id(&COUNTERSPELL), id(&DIVINATION)]),
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rules 118.9 / 119.3: "If you control a Forest, rather than pay this
/// spell's mana cost, you may have each other player gain 6 life": only
/// while the condition holds; the gain is an event effects modify; rule
/// 119.7: it can't be paid while that player can't gain life.
#[test]
fn rule_119_7_having_an_opponent_gain_life_as_a_cost() {
    let silence = || {
        CardDefinition::sorcery(OracleId::new("test-silence"), "Silence", "{3}{G}")
            .with_ability(Ability::AlternativeCost {
                cost: ManaCost::default(),
                condition: Some(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent().subtype("Forest").you_control(),
                        ),
                        what: Aggregate::Count,
                    },
                    n: 1,
                }),
                additional: vec![Cost::OpponentGainsLife(6)],
                spend_only_mana_from: None,
            })
            .spell(vec![], Effect::draw(1))
    };
    let pay = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let attempt = |scenario: Scenario| {
        let s = scenario.card_in_hand(P0, silence()).build();
        let card = s.find_in_hand_named(P0, "Silence").unwrap();
        cast_from(&s, P0, card, vec![], pay())
    };
    let s = attempt(Scenario::new().battlefield(P0, &[FOREST])).unwrap();
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 26));
    assert!(attempt(Scenario::new()).is_err(), "no Forest");
    let statics = |ability: StaticAbility| {
        CardDefinition::enchantment(OracleId::new("test-static"), "Static", "{1}")
            .with_ability(Ability::Static(ability))
    };
    let s = attempt(Scenario::new().battlefield(P0, &[FOREST]).permanent(
        P1,
        statics(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Double,
        }),
    ))
    .unwrap();
    assert_eq!(s.player(P1).life, 32);
    let cant = attempt(
        Scenario::new()
            .battlefield(P0, &[FOREST])
            .permanent(P0, statics(StaticAbility::cant_gain_life(Who::Any))),
    );
    assert!(cant.is_err(), "rule 119.7");
}

/// Rules 118.8 / 601.2f / 608.2g: "you may cast target instant or sorcery
/// card from your graveyard by paying {R}{R} in addition to its other
/// costs": its mana cost and {R}{R}; the prompt says so.
#[test]
fn an_effect_may_offer_casting_by_paying_more_mana() {
    let caster = CardDefinition::sorcery(OracleId::new("test-caster"), "Caster", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::may_cast(Objects::Target(0), false)
            .cast_paying_also("{R}{R}")
            .exiled_instead_of_graveyard(),
    );
    let offered = |red: u32| {
        let s = Scenario::new()
            .card_in_hand(P0, caster.clone())
            .graveyard(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, red)
            .build();
        let card = s.find_in_hand_named(P0, "Caster").unwrap();
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        let s = cast_from(&s, P0, card, vec![Target::Object(bolt)], Payment::default()).unwrap();
        (resolve_top(&s), bolt)
    };
    let (s, bolt) = offered(3);
    let words = queries::pending_description(&s).unwrap();
    assert_eq!(
        words.text,
        "Cast Lightning Bolt by paying {R}{R} in addition to its other costs"
    );
    let at = vec![Target::Player(P1)];
    let s = resolve_stack(&cast_from(&s, P0, bolt, at.clone(), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).mana_pool.units.len(), 0);
    exiled(&s, &LIGHTNING_BOLT);
    let (s, bolt) = offered(2);
    assert!(cast_from(&s, P0, bolt, at, Payment::from_pool()).is_err());
}

/// The offer to cast `name`, in P0's hand, for `alternative`.
fn offered(
    s: &GameState,
    name: &str,
    alternative: AlternativeCost,
) -> Option<queries::KeywordCostOption> {
    let card = s.find_in_hand_named(P0, name).unwrap();
    queries::cast_info(s, card, false)
        .unwrap()
        .keyword_costs
        .into_iter()
        .find(|k| k.alternative == alternative)
}

/// Rules 118.9 / 601.2h: a printed alternative cost paid with cards from
/// hand is offered with the cards that pay it (never the spell itself),
/// with no land to cast it for its mana cost, and only while enough cards
/// are there.
#[test]
fn rule_118_9_a_cost_of_cards_from_hand_is_offered() {
    let blue = || Cost::ExileMatching(ObjectFilter::card_in_hand().color(Color::Blue));
    let draw = || {
        CardDefinition::instant(OracleId::new("test-free-draw"), "Free Draw", "{5}{U}")
            .spell(vec![], Effect::draw(1))
            .with_ability(Ability::AlternativeCost {
                cost: ManaCost::parse("{0}").unwrap(),
                condition: None,
                additional: vec![blue(), blue()],
                spend_only_mana_from: None,
            })
    };
    let s = Scenario::new()
        .card_in_hand(P0, draw())
        .hand(P0, &[COUNTERSPELL, DIVINATION, LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Free Draw").unwrap();
    assert!(queries::can_cast(&s, card, false, None));
    let info = queries::cast_info(&s, card, false).unwrap();
    assert!(info.alternative.is_none(), "it isn't a cost of mana alone");
    let offer = offered(&s, "Free Draw", AlternativeCost::Printed).unwrap();
    let blues = [
        s.find_in_hand(P0, &COUNTERSPELL).unwrap(),
        s.find_in_hand(P0, &DIVINATION).unwrap(),
    ];
    assert!(!offer.costs.is_empty());
    for cost in &offer.costs {
        assert_eq!(cost.candidates, blues);
    }
    let cast = queries::cast_action(&s, card, false, None).unwrap();
    let s = act(&s, cast);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.stack.len(), 1);

    let short = Scenario::new()
        .card_in_hand(P0, draw())
        .hand(P0, &[COUNTERSPELL, LIGHTNING_BOLT])
        .build();
    let card = short.find_in_hand_named(P0, "Free Draw").unwrap();
    assert!(!queries::can_cast(&short, card, false, None));
}

/// Rule 118.9: "If you control a Forest, rather than pay this spell's mana
/// cost, you may ...": offered only while the condition holds.
#[test]
fn rule_118_9_a_conditional_cost_without_mana_is_offered_while_it_holds() {
    let card = || {
        CardDefinition::sorcery(OracleId::new("test-silence"), "Silence", "{3}{G}")
            .with_ability(Ability::AlternativeCost {
                cost: ManaCost::default(),
                condition: Some(Condition::Matches {
                    what: Objects::Matching(
                        ObjectFilter::permanent().subtype("Forest").you_control(),
                    ),
                    filter: ObjectFilter::permanent(),
                }),
                additional: vec![Cost::OpponentGainsLife(6)],
                spend_only_mana_from: None,
            })
            .spell(vec![], Effect::draw(1))
    };
    let with = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, card())
        .build();
    assert!(offered(&with, "Silence", AlternativeCost::Printed).is_some());
    let id = with.find_in_hand_named(P0, "Silence").unwrap();
    let cast = queries::cast_action(&with, id, false, None).unwrap();
    assert_eq!(act(&with, cast).player(P1).life, 26);
    let without = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .card_in_hand(P0, card())
        .build();
    assert!(offered(&without, "Silence", AlternativeCost::Printed).is_none());
    let id = without.find_in_hand_named(P0, "Silence").unwrap();
    assert!(!queries::can_cast(&without, id, false, None));
}

/// "Evoke—Exile a white card from your hand."
fn card_evoker() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-card-evoker"),
        "Card Evoker",
        "{3}{W}{W}",
        &["Elemental"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .evoke_with(
        "",
        vec![Cost::exile_cards(
            ObjectFilter::card_in_hand().you_own().color(Color::White),
            1,
        )],
        "Exile a white card from your hand",
    )
}

/// Rules 702.74a / 118.9 / 601.2h: an evoke cost that isn't mana: a white
/// card from hand (not the creature itself, nor a card of another colour)
/// is exiled as it's cast, and its controller sacrifices it as it enters.
#[test]
fn rule_702_74a_evoke_for_a_card_from_hand() {
    let s = Scenario::new()
        .card_in_hand(P0, card_evoker())
        .hand(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .build();
    let card = s.find_in_hand_named(P0, "Card Evoker").unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let pay = |exiled: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Evoke),
        additional: exiled.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
        ..Payment::default()
    };
    for wrong in [&[][..], &[bolt], &[card]] {
        assert!(cast_from(&s, P0, card, vec![], pay(wrong)).is_err());
    }
    let s = cast_from(&s, P0, card, vec![], pay(&[angel])).unwrap();
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "its enters ability and the sacrifice");
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard_named(P0, "Card Evoker").is_some());
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 702.74a: the queries offer an evoke cost that isn't mana, naming
/// what pays it, and cast it with no mana.
#[test]
fn rule_702_74a_evoke_for_a_card_from_hand_is_offered() {
    let s = Scenario::new()
        .card_in_hand(P0, card_evoker())
        .hand(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .build();
    let card = s.find_in_hand_named(P0, "Card Evoker").unwrap();
    assert!(queries::can_cast(&s, card, false, None));
    let offer = offered(&s, "Card Evoker", AlternativeCost::Evoke).unwrap();
    assert_eq!(offer.keyword, "Evoke");
    assert_eq!(
        offer.cost,
        "Exile a white card in your hand (it's sacrificed when it enters)"
    );
    assert_eq!(offer.costs.len(), 1);
    assert_eq!(offer.costs[0].count, 1);
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(offer.costs[0].candidates, [angel]);
    let cast = queries::cast_action(&s, card, false, None).unwrap();
    let s = act(&s, cast);
    assert_eq!(s.exile.len(), 1);

    let without = Scenario::new()
        .card_in_hand(P0, card_evoker())
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let card = without.find_in_hand_named(P0, "Card Evoker").unwrap();
    assert!(!queries::can_cast(&without, card, false, None));
}

/// Rules 702.74a / 610.5 / 118.9a: "Elemental spells you cast gain evoke
/// {2}": each of a spell's evoke costs is offered, whichever is paid it's
/// sacrificed once, and a permanent keeps it once the grant is gone.
#[test]
fn rule_702_74a_a_granted_evoke_beside_its_own() {
    let spells = || ObjectFilter::spell().subtype("Elemental").cast_from_hand();
    let gain = |spells, ability| {
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells,
            ability: Box::new(ability),
        })
    };
    let [evoke, sacrifice] = Ability::evoke("{2}");
    let giver = CardDefinition::creature(OracleId::new("giver"), "Giver", "{0}", &[], 2, 2)
        .with_ability(gain(spells(), evoke))
        .with_ability(gain(
            spells().with_keyword_ability(KeywordAbility::Evoke, false),
            sacrifice,
        ));
    let plain = CardDefinition::creature(
        OracleId::new("plain"),
        "Plain Elemental",
        "{6}",
        &["Elemental"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .permanent(P0, giver)
        .card_in_hand(P0, evoker())
        .card_in_hand(P0, plain)
        .hand(P0, &[BEAR_CUB])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let options = |name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let costs = queries::cast_info(&s, card, false).unwrap().keyword_costs;
        let costs = costs.into_iter();
        let costs = costs.filter(|k| k.alternative == AlternativeCost::Evoke);
        let costs = costs.map(|k| (k.cost.split(' ').next().unwrap().to_string(), k.instance));
        costs.collect::<Vec<_>>()
    };
    assert_eq!(options("Plain Elemental"), [("{2}".to_string(), None)]);
    assert!(options("Bear Cub").is_empty());
    assert_eq!(
        options("Test Evoker"),
        [("{W}".to_string(), Some(0)), ("{2}".to_string(), Some(1))]
    );
    let cast = |name: &str, lands: &[ObjectId], instance| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let payment = Payment {
            alternative: Some(AlternativeCost::Evoke),
            alternative_instance: instance,
            ..Payment::tap(lands)
        };
        cast_from(&s, P0, card, vec![], payment)
    };
    assert!(cast("Test Evoker", &plains[..1], Some(1)).is_err());
    // The enters ability and one sacrifice, whichever cost was paid.
    for (lands, instance) in [(&plains[..1], Some(0)), (&plains[..], Some(1))] {
        let s = resolve_top(&cast("Test Evoker", lands, instance).unwrap());
        assert_eq!(s.stack.len(), 2, "{instance:?}");
    }
    // The giver leaves before the spell resolves: it still has evoke.
    let mut s = cast("Plain Elemental", &plains, None).unwrap();
    let giver = s.find_on_battlefield_named(P0, "Giver").unwrap();
    s.object_mut(giver).unwrap().damage = 5;
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Giver").is_none());
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard_named(P0, "Plain Elemental").is_some());
}
