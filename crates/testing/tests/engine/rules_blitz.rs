//! Blitz (rule 702.152): an alternative cost (118.9) whose permanent has
//! haste and "When this creature dies, draw a card" and is sacrificed at the
//! beginning of the next end step (608.3g: the delayed trigger is created
//! as it enters).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn pay(sources: &[ObjectId], alternative: AlternativeCost) -> Payment {
    Payment {
        alternative: Some(alternative),
        ..Payment::tap(sources)
    }
}

/// A 3/3 for {3}{B} with "Blitz {1}{B}".
fn test_blitzer() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-blitzer"),
        "Test Blitzer",
        "{3}{B}",
        &["Ogre"],
        3,
        3,
    )
    .blitz("{1}{B}")
}

/// Rules 702.152 / 702.152a: cast for its blitz cost, the permanent has haste, it's
/// sacrificed at the beginning of the next end step (608.3g: the delayed
/// trigger is created as it enters), and dying it draws its controller a
/// card.
#[test]
fn a_blitzed_creature_has_haste_and_is_sacrificed_drawing_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 4])
        .card_in_hand(P0, test_blitzer())
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = s.find_in_hand_named(P0, "Test Blitzer").unwrap();
    // Two Swamps pay the blitz cost, not the mana cost.
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&swamps[..2])).is_err());
    let cast = cast_from(
        &s,
        P0,
        card,
        vec![],
        pay(&swamps[..2], AlternativeCost::Blitz),
    )
    .unwrap();
    let spell = spell_at(&cast, 0);
    assert_eq!(
        cast.object(spell).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Blitz)
    );
    // Rule 118.9c: its mana value is still its mana cost's.
    assert_eq!(cast.object(spell).unwrap().card.mana_value(), 4);
    assert!(cast.delayed_triggers.is_empty(), "rule 608.3g: not yet");
    let mut g = Game {
        s: resolve_top(&cast),
    };
    let blitzer = g.s.find_on_battlefield_named(P0, "Test Blitzer").unwrap();
    assert_eq!(g.s.delayed_triggers.len(), 1, "created as it entered");
    assert!(g.s.has_keyword(blitzer, Keyword::Haste));
    let hand = g.s.player(P0).hand.len();
    g.advance_to(1, Step::End);
    // The sacrifice, then the dies trigger it caused.
    g.resolve_top();
    assert!(g.s.find_on_battlefield_named(P0, "Test Blitzer").is_none());
    assert!(g.s.find_in_graveyard_named(P0, "Test Blitzer").is_some());
    g.resolve_top();
    assert_eq!(g.s.player(P0).hand.len(), hand + 1, "drew a card");
}

/// Rule 702.152a: cast for its mana cost, none of it applies.
#[test]
fn a_creature_cast_normally_isnt_blitzed() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 4])
        .card_in_hand(P0, test_blitzer())
        .library(P0, &[SWAMP; 5])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = s.find_in_hand_named(P0, "Test Blitzer").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&swamps)).unwrap();
    let s = resolve_top(&s);
    let blitzer = s.find_on_battlefield_named(P0, "Test Blitzer").unwrap();
    assert!(!s.has_keyword(blitzer, Keyword::Haste));
    assert!(s.delayed_triggers.is_empty());
}

/// Rule 702.152a: dying before the end step draws the card; the delayed
/// sacrifice then finds nothing (the card is a new object, 400.7).
#[test]
fn a_blitzed_creature_dying_early_draws_and_nothing_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 5])
        .card_in_hand(P0, test_blitzer())
        .hand(P0, &[MURDER])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = s.find_in_hand_named(P0, "Test Blitzer").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        pay(&swamps[..2], AlternativeCost::Blitz),
    )
    .unwrap();
    let s = resolve_top(&s);
    let blitzer = s.find_on_battlefield_named(P0, "Test Blitzer").unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(blitzer)],
        Payment::tap(&swamps[2..]),
    );
    let mut g = Game { s };
    g.resolve_top();
    assert!(g.s.find_in_graveyard_named(P0, "Test Blitzer").is_some());
    g.resolve_top();
    assert_eq!(g.s.player(P0).hand.len(), 1, "drew a card");
    g.advance_to(1, Step::End);
    if !g.s.stack.is_empty() {
        g.resolve_top();
    }
    assert!(g.s.find_in_graveyard_named(P0, "Test Blitzer").is_some());
    assert_eq!(g.s.player(P0).hand.len(), 1);
}

/// Rule 702.152a: a card without blitz can't be cast for a blitz cost.
#[test]
fn a_card_without_blitz_cant_use_it() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &BEAR_CUB,
            vec![],
            pay(&forests, AlternativeCost::Blitz)
        )
        .is_err()
    );
}

/// Rule 702.152a: "Blitz—{2}{B}{B}, Pay 2 life" (the parts that aren't mana
/// are paid with it); 601.3: "you may cast this card from your graveyard
/// using its blitz ability", and only with it.
#[test]
fn blitz_with_life_from_the_graveyard() {
    let underdog = CardDefinition::creature(
        OracleId::new("test-underdog"),
        "Test Underdog",
        "{1}{B}",
        &["Human"],
        3,
        2,
    )
    .blitz_with("{B}", vec![Cost::PayLife(2)])
    .with_ability(Ability::blitz_from_graveyard());
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 2])
        .card_in_graveyard(P0, underdog)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = s.find_in_graveyard_named(P0, "Test Underdog").unwrap();
    // From the graveyard only with its blitz cost.
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&swamps)).is_err());
    let info = queries::cast_info(&s, card, false).unwrap();
    let blitz = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Blitz)
        .unwrap_or_else(|| panic!("blitz offered: {:?}", info.keyword_costs));
    assert!(blitz.required, "from the graveyard only this way");
    assert!(queries::can_cast(&s, card, false, None));
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        pay(&swamps[..1], AlternativeCost::Blitz),
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 18, "paid 2 life");
    let s = resolve_top(&s);
    let dog = s.find_on_battlefield_named(P0, "Test Underdog").unwrap();
    assert!(s.has_keyword(dog, Keyword::Haste));
    assert_eq!(s.delayed_triggers.len(), 1);
}

/// The queries offer blitz from the hand, and `can_cast` finds a cast
/// when only the blitz cost can be paid.
#[test]
fn the_queries_offer_blitz_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 2])
        .card_in_hand(P0, test_blitzer())
        .build();
    let card = s.find_in_hand_named(P0, "Test Blitzer").unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    let blitz = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Blitz)
        .unwrap_or_else(|| panic!("blitz offered: {:?}", info.keyword_costs));
    assert!(!blitz.required);
    assert_eq!(blitz.cost, "{1}{B}");
    let action = queries::cast_action(&s, card, false, None).expect("castable by blitz");
    let s = apply(&s, action, &ApplyFlags::NONE).unwrap();
    let spell = spell_at(&s, 0);
    assert_eq!(
        s.object(spell).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Blitz)
    );
}

/// Rules 702.152a / 118.9a: "each creature spell you cast with mana value 4
/// or greater has blitz. The blitz cost is equal to its mana cost": the
/// permanent has haste, draws a card as it dies and is sacrificed; a spell
/// that has its own blitz too may be cast for either.
#[test]
fn blitz_a_spell_is_given_costs_its_mana_cost() {
    let host = CardDefinition::enchantment(OracleId::new("test-host"), "Host", "{0}").with_ability(
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .min_mana_value(4),
            ability: Box::new(Ability::blitz_equal_to_mana_cost()),
        }),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 4])
        .permanent(P0, host)
        .card_in_hand(P0, test_blitzer())
        .hand(P0, &[HILL_GIANT, BEAR_CUB])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .mana(P0, ManaType::Red, 1)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let blitz = |payment: Payment| Payment {
        alternative: Some(AlternativeCost::Blitz),
        ..payment
    };
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    // The {R} in the pool pays too.
    assert!(cast_from(&s, P0, giant, vec![], blitz(Payment::tap(&swamps[..2]))).is_err());
    let red = Payment::tap(&swamps[..3]);
    let blitzed = resolve_top(&cast_from(&s, P0, giant, vec![], blitz(red)).unwrap());
    let there = bf(&blitzed, P0, &HILL_GIANT);
    assert!(blitzed.has_keyword(there, Keyword::Haste));
    let next = advance_until(&blitzed, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(next.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(next.player(P0).hand.len(), 3, "it drew a card");
    // Its mana value is 2.
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, cub, vec![], blitz(Payment::tap(&swamps[..2]))).is_err());
    // Its own {1}{B}, or the {3}{B} it's given.
    let own = s.find_in_hand_named(P0, "Test Blitzer").unwrap();
    let info = queries::cast_info(&s, own, false).unwrap();
    let offered = info.keyword_costs.iter();
    let offered: Vec<_> = offered
        .filter(|o| o.alternative == AlternativeCost::Blitz)
        .map(|o| (o.cost.as_str(), o.instance))
        .collect();
    assert_eq!(offered, [("{1}{B}", Some(0)), ("{3}{B}", Some(1))]);
    for (instance, lands) in [(0, 1), (1, 3)] {
        let payment = |n: usize| Payment {
            alternative_instance: Some(instance),
            ..blitz(Payment::tap(&swamps[..n]))
        };
        assert!(cast_from(&s, P0, own, vec![], payment(lands - 1)).is_err());
        let cast = resolve_top(&cast_from(&s, P0, own, vec![], payment(lands)).unwrap());
        let next = advance_until(&cast, |s| s.turn.number == 2 && s.priority.is_some());
        assert_eq!(next.player(P0).hand.len(), 3, "one draw, not two");
    }
}

/// Rules 118.7a / 118.9: "blitz costs you pay cost {1} less for each
/// [...]": the generic mana of the blitz cost of the spells that player
/// casts, never below {0}, and nothing when they're cast for their mana
/// cost.
#[test]
fn blitz_costs_that_cost_less() {
    let cheaper = |artifacts: usize| {
        let host = CardDefinition::enchantment(OracleId::new("test-host"), "Host", "{0}")
            .with_ability(Ability::Static(StaticAbility::AlternativeCostReduction {
                cost: AlternativeCost::Blitz,
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    ),
                    what: Aggregate::Count,
                },
            }));
        (0..artifacts)
            .fold(Scenario::new(), |s, i| {
                let id = OracleId::new(format!("test-relic-{i}"));
                s.permanent(P1, CardDefinition::artifact(id, "Relic", "{0}"))
            })
            .battlefield(P0, &[SWAMP; 4])
            .battlefield(P1, &[SWAMP; 4])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .permanent(P0, host)
            .card_in_hand(P0, test_blitzer())
            .card_in_hand(P1, test_blitzer())
            .build()
    };
    // The lands its blitz cost, {1}{B}, takes, and its mana cost, {3}{B}.
    let lands = |s: &GameState, player, alternative| {
        let card = s.find_in_hand_named(player, "Test Blitzer").unwrap();
        let swamps = s.find_all_on_battlefield(player, &SWAMP);
        let payment = |n: usize| Payment {
            alternative,
            ..Payment::tap(&swamps[..n])
        };
        (0..=4).find(|n| cast_from(s, player, card, vec![], payment(*n)).is_ok())
    };
    let blitz = Some(AlternativeCost::Blitz);
    for (artifacts, cost) in [(0, 2), (1, 1), (3, 1)] {
        let s = cheaper(artifacts);
        assert_eq!(lands(&s, P0, blitz), Some(cost), "{artifacts} artifacts");
        assert_eq!(lands(&s, P0, None), Some(4));
        let theirs = advance_until(&s, |s| {
            s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
        });
        assert_eq!(lands(&theirs, P1, blitz), Some(2), "not another player's");
    }
}
