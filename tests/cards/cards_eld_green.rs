//! Throne of Eldraine (ELD) green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::turn::Step;

use mtg_engine::*;

/// Questing Beast: its combat damage to an opponent is dealt again to a
/// planeswalker that player controls; creatures with power 2 or less can't
/// block it.
#[test]
fn questing_beast_hits_a_planeswalker_too() {
    let s = Scenario::new()
        .battlefield(P0, &[QUESTING_BEAST])
        .permanent(P1, test_jace())
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let beast = s.find_on_battlefield(P0, &QUESTING_BEAST).unwrap();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[beast], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(jace)]));
    assert!(s.object(jace).is_none(), "4 damage to a 3-loyalty Jace");
    assert!(
        !s.object(beast).unwrap().tapped,
        "vigilance: it attacked untapped"
    );
}

#[test]
fn questing_beast_cant_be_blocked_by_power_two_or_less() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[QUESTING_BEAST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let beast = s.find_on_battlefield(P0, &QUESTING_BEAST).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[beast], P1));
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: beast,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// "Combat damage that would be dealt by creatures you control can't be
/// prevented": another creature's combat damage gets through Fog Bank.
#[test]
fn questing_beast_makes_your_creatures_combat_damage_unpreventable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[QUESTING_BEAST, BEAR_CUB])
        .battlefield(P1, &[FOG_BANK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let fog = s.find_on_battlefield(P1, &FOG_BANK).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let s = resolve_top(&block(&s, P1, fog, bear));
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert!(s.object(fog).is_none(), "the Bear Cub's damage killed it");
}

/// Once Upon a Time: free as the first spell its caster casts this game,
/// and it finds a creature or land among the top five cards.
#[test]
fn once_upon_a_time_is_free_as_the_first_spell_this_game() {
    let free = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let s = Scenario::new()
        .hand(P0, &[ONCE_UPON_A_TIME, LIGHTNING_BOLT])
        .library(P0, &[SHOCK, GRIZZLY_BEARS, SHOCK, FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ONCE_UPON_A_TIME, vec![], free()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the Bears and the Forest");
    let bears = *candidates
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 5);

    // After another spell, it costs its mana cost.
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, ONCE_UPON_A_TIME])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(try_cast(&s, P0, &ONCE_UPON_A_TIME, vec![], free()).is_err());
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile.iter().any(|e| {
        s.object(*e)
            .is_some_and(|o| o.card.oracle_id == Some(card.clone()))
    })
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

fn settle_targets(mut s: GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Beanstalk Giant: "power and toughness are each equal to the number of
/// lands you control."
#[test]
fn beanstalk_giant_is_as_big_as_your_land_count() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BEANSTALK_GIANT_FERTILE_FOOTSTEPS, FOREST, FOREST, ISLAND],
        )
        .battlefield(P1, &[FOREST])
        .build();
    let giant = s
        .find_on_battlefield(P0, &BEANSTALK_GIANT_FERTILE_FOOTSTEPS)
        .unwrap();
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
}

/// Fertile Footsteps: "Search your library for a basic land card, put it
/// onto the battlefield, then shuffle."
#[test]
fn fertile_footsteps_fetches_a_basic_land_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[BEANSTALK_GIANT_FERTILE_FOOTSTEPS])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s
        .find_in_hand(P0, &BEANSTALK_GIANT_FERTILE_FOOTSTEPS)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let land = s.find_on_battlefield(P0, &ISLAND).expect("the Island");
    assert!(!s.object(land).unwrap().tapped);
    assert!(in_exile(&s, &BEANSTALK_GIANT_FERTILE_FOOTSTEPS));
}

/// Curious Pair // Treats to Share: "Create a Food token."
#[test]
fn treats_to_share_makes_a_food_then_the_pair_is_castable() {
    let s = Scenario::new()
        .hand(P0, &[CURIOUS_PAIR_TREATS_TO_SHARE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &CURIOUS_PAIR_TREATS_TO_SHARE).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    let exiled = exiled(&s, &CURIOUS_PAIR_TREATS_TO_SHARE);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let pair = s
        .find_on_battlefield(P0, &CURIOUS_PAIR_TREATS_TO_SHARE)
        .unwrap();
    assert_eq!((s.power(pair), s.toughness(pair)), (Some(1), Some(3)));
}

/// Edgewall Innkeeper: "Whenever you cast a creature spell that has an
/// Adventure, draw a card."
#[test]
fn edgewall_innkeeper_draws_for_adventure_creature_spells_only() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                CURIOUS_PAIR_TREATS_TO_SHARE,
                GRIZZLY_BEARS,
                GARENBRIG_CARVER_SHIELDS_MIGHT,
            ],
        )
        .battlefield(P0, &[EDGEWALL_INNKEEPER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 8)
        .build();
    // A creature with an Adventure, cast as a creature: draws.
    let s = cast(
        &s,
        P0,
        &CURIOUS_PAIR_TREATS_TO_SHARE,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    // A creature without one: nothing.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Cast as its Adventure the spell isn't a creature spell.
    let card = s.find_in_hand(P0, &GARENBRIG_CARVER_SHIELDS_MIGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = cast_adventure(
        &s,
        P0,
        card,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand - 1);
}

/// Feasting Troll King: "When this creature enters, if you cast it from
/// your hand, create three Food tokens."
#[test]
fn feasting_troll_king_makes_three_foods_when_cast_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[FEASTING_TROLL_KING])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEASTING_TROLL_KING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Food Token"), 3);
    let king = s.find_on_battlefield(P0, &FEASTING_TROLL_KING).unwrap();
    assert!(s.has_keyword(king, Keyword::Vigilance));
    assert!(s.has_keyword(king, Keyword::Trample));
    assert_eq!((s.power(king), s.toughness(king)), (Some(7), Some(6)));
}

#[test]
fn feasting_troll_king_returns_from_the_graveyard_for_three_foods() {
    let s = Scenario::new()
        .graveyard(P0, &[FEASTING_TROLL_KING])
        .permanent(P0, food())
        .permanent(P0, food())
        .permanent(P0, food())
        .build();
    let king = s.find_in_graveyard(P0, &FEASTING_TROLL_KING).unwrap();
    let i = ability_index(&s, king, "Return this card");
    let foods: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .collect();
    // Two Foods aren't enough.
    let two = Payment {
        additional: foods[..2]
            .iter()
            .map(|f| AdditionalCost::Sacrifice(*f))
            .collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, king, i, vec![], two).is_err());
    let three = Payment {
        additional: foods
            .iter()
            .map(|f| AdditionalCost::Sacrifice(*f))
            .collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, king, i, vec![], three).unwrap());
    assert!(s.find_on_battlefield(P0, &FEASTING_TROLL_KING).is_some());
    assert_eq!(count_named(&s, P0, "Food Token"), 0);
    // It was not cast, so no new Foods.
    assert!(s.stack.is_empty());
}

#[test]
fn feasting_troll_king_returns_only_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[FEASTING_TROLL_KING])
        .permanent(P0, food())
        .permanent(P0, food())
        .permanent(P0, food())
        .build();
    let s = act(&s, GameAction::pass(P1));
    let king = s.find_in_graveyard(P0, &FEASTING_TROLL_KING).unwrap();
    let i = ability_index(&s, king, "Return this card");
    let foods: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .collect();
    let three = Payment {
        additional: foods
            .iter()
            .map(|f| AdditionalCost::Sacrifice(*f))
            .collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, king, i, vec![], three).is_err());
}

/// Fell the Pheasant: "deals 5 damage to target creature with flying.
/// Create a Food token."
#[test]
fn fell_the_pheasant_hits_a_flyer_and_makes_food() {
    let s = Scenario::new()
        .hand(P0, &[FELL_THE_PHEASANT])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FELL_THE_PHEASANT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FELL_THE_PHEASANT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

/// Fierce Witchstalker: trample, and a Food on entering.
#[test]
fn fierce_witchstalker_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[FIERCE_WITCHSTALKER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIERCE_WITCHSTALKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    let w = s.find_on_battlefield(P0, &FIERCE_WITCHSTALKER).unwrap();
    assert!(s.has_keyword(w, Keyword::Trample));
}

/// Flaxen Intruder // Welcome Home.
#[test]
fn flaxen_intruder_may_sacrifice_itself_to_destroy_an_artifact_or_enchantment() {
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FLAXEN_INTRUDER_WELCOME_HOME])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
            .build();
        let intruder = s
            .find_on_battlefield(P0, &FLAXEN_INTRUDER_WELCOME_HOME)
            .unwrap();
        let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
        let s = attack(&s, P0, &[intruder], P1);
        let s = advance_until(&s, |s| s.player(P1).life < 20);
        assert_eq!(s.player(P1).life, 19);
        let s = resolve_top(&s);
        // "You may sacrifice it."
        let s = if sacrifice {
            pay_sacrifice(&s, intruder)
        } else {
            decline(&s)
        };
        let s = settle_targets(s, vec![Target::Object(ring)]);
        assert_eq!(
            s.find_on_battlefield(P0, &FLAXEN_INTRUDER_WELCOME_HOME)
                .is_none(),
            sacrifice
        );
        assert_eq!(s.find_on_battlefield(P1, &SOL_RING).is_none(), sacrifice);
    }
}

fn pay_sacrifice(s: &GameState, what: ObjectId) -> GameState {
    choose(s, P0, vec![what])
}

fn decline(s: &GameState) -> GameState {
    choose(s, P0, vec![])
}

#[test]
fn welcome_home_makes_three_bears() {
    let s = Scenario::new()
        .hand(P0, &[FLAXEN_INTRUDER_WELCOME_HOME])
        .mana(P0, ManaType::Green, 7)
        .build();
    let card = s.find_in_hand(P0, &FLAXEN_INTRUDER_WELCOME_HOME).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Bear Token"), 3);
}

/// Garenbrig Carver // Shield's Might: "+2/+2 until end of turn."
#[test]
fn shields_might_pumps_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[GARENBRIG_CARVER_SHIELDS_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &GARENBRIG_CARVER_SHIELDS_MIGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(in_exile(&s, &GARENBRIG_CARVER_SHIELDS_MIGHT));
}

/// Garenbrig Paladin: adamant counter; can't be blocked by power 2 or less.
#[test]
fn garenbrig_paladin_adamant_enters_with_a_counter() {
    for (green, other, counters) in [(3, 2, 1), (5, 0, 1), (2, 3, 0)] {
        let s = Scenario::new()
            .hand(P0, &[GARENBRIG_PALADIN])
            .mana(P0, ManaType::Green, green)
            .mana(P0, ManaType::Colorless, other)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GARENBRIG_PALADIN,
            vec![],
            Payment::from_pool(),
        ));
        let p = s.find_on_battlefield(P0, &GARENBRIG_PALADIN).unwrap();
        assert_eq!(
            s.object(p).unwrap().counter(&CounterKind::PlusOnePlusOne),
            counters
        );
        assert_eq!(s.power(p), Some(4 + counters as i32));
    }
}

#[test]
fn garenbrig_paladin_can_be_blocked_only_by_power_three_or_more() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GARENBRIG_PALADIN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let paladin = s.find_on_battlefield(P0, &GARENBRIG_PALADIN).unwrap();
    let s = attack(&s, P0, &[paladin], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let blocked_by = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: paladin,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked_by(bears).is_err());
    assert!(blocked_by(giant).is_ok());
}

/// Garenbrig Squire: +1/+1 for each Adventure creature spell you cast.
#[test]
fn garenbrig_squire_grows_when_you_cast_an_adventure_creature() {
    let s = Scenario::new()
        .hand(P0, &[CURIOUS_PAIR_TREATS_TO_SHARE, GRIZZLY_BEARS])
        .battlefield(P0, &[GARENBRIG_SQUIRE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let squire = s.find_on_battlefield(P0, &GARENBRIG_SQUIRE).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.power(squire), Some(2));
    let s = cast(
        &s,
        P0,
        &CURIOUS_PAIR_TREATS_TO_SHARE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(squire), s.toughness(squire)), (Some(3), Some(3)));
}

/// Giant Opportunity.
#[test]
fn giant_opportunity_sacrifices_two_foods_for_a_giant() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_OPPORTUNITY])
        .permanent(P0, food())
        .permanent(P0, food())
        .permanent(P0, food())
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_OPPORTUNITY,
        vec![],
        Payment::from_pool(),
    ));
    let foods: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .collect();
    let s = choose(&s, P0, foods[..2].to_vec());
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    let giant = s
        .find_on_battlefield_named(P0, "Giant Token")
        .expect("a Giant");
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(7), Some(7)));
}

#[test]
fn giant_opportunity_otherwise_makes_three_foods() {
    // Declining, and having no Foods to sacrifice.
    let s = Scenario::new()
        .hand(P0, &[GIANT_OPPORTUNITY])
        .permanent(P0, food())
        .permanent(P0, food())
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_OPPORTUNITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(count_named(&s, P0, "Food Token"), 5);
    assert!(s.find_on_battlefield_named(P0, "Giant Token").is_none());
    let s = Scenario::new()
        .hand(P0, &[GIANT_OPPORTUNITY])
        .permanent(P0, food())
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_OPPORTUNITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        count_named(&s, P0, "Food Token"),
        4,
        "one Food can't pay for two"
    );
}

/// Gilded Goose.
#[test]
fn gilded_goose_makes_foods_and_turns_them_into_mana() {
    let s = Scenario::new()
        .hand(P0, &[GILDED_GOOSE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &GILDED_GOOSE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    let goose = s.find_on_battlefield(P0, &GILDED_GOOSE).unwrap();
    assert!(s.has_keyword(goose, Keyword::Flying));
    assert_eq!((s.power(goose), s.toughness(goose)), (Some(0), Some(2)));
}

#[test]
fn gilded_goose_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[GILDED_GOOSE])
        .permanent(P0, food())
        .mana(P0, ManaType::Green, 2)
        .build();
    let goose = s.find_on_battlefield(P0, &GILDED_GOOSE).unwrap();
    // {T}, Sacrifice a Food: one mana of any color.
    let mana_ability = s
        .abilities_of(goose)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let food_id = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let mana = activate_for_mana(
        &s,
        P0,
        goose,
        mana_ability,
        Payment {
            additional: vec![AdditionalCost::Sacrifice(food_id)],
            ..Payment::default()
        },
        ManaType::Red,
    )
    .unwrap();
    assert!(mana.find_on_battlefield_named(P0, "Food Token").is_none());
    assert_eq!(mana.player(P0).mana_pool.total(), 2 + 1);
    // {1}{G}, {T}: Create a Food token.
    let i = ability_index(&s, goose, "Create a Food");
    let s = resolve_top(&activate(&s, P0, goose, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 2);
}

/// The Great Henge.
#[test]
fn the_great_henge_costs_x_less_for_your_greatest_power() {
    // {7}{G}{G}, less the greatest power: 3 with a Hill Giant.
    for (field, total, castable) in [
        (vec![HILL_GIANT], 5, false),
        (vec![HILL_GIANT], 6, true),
        (vec![], 8, false),
        (vec![], 9, true),
    ] {
        let s = Scenario::new()
            .hand(P0, &[THE_GREAT_HENGE])
            .battlefield(P0, &field)
            .battlefield(P1, &[SHIVAN_DRAGON])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Colorless, total - 2)
            .build();
        let r = try_cast(&s, P0, &THE_GREAT_HENGE, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), castable, "{field:?} with {total}");
    }
}

#[test]
fn the_great_henge_taps_for_mana_and_life() {
    let s = Scenario::new().battlefield(P0, &[THE_GREAT_HENGE]).build();
    let henge = s.find_on_battlefield(P0, &THE_GREAT_HENGE).unwrap();
    let i = s
        .abilities_of(henge)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = act(&s, GameAction::activate(P0, henge, i).build());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn the_great_henge_counters_and_draws_for_nontoken_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, RALLY_FOR_THE_THRONE])
        .battlefield(P0, &[THE_GREAT_HENGE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.player(P0).hand.len(), 2);
    // Tokens: nothing.
    let hand = s.player(P0).hand.len();
    let s = cast(&s, P0, &RALLY_FOR_THE_THRONE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), hand - 1);
    let human = s.find_on_battlefield_named(P0, "Human Token").unwrap();
    assert_eq!(s.power(human), Some(1));
}

/// Insatiable Appetite.
#[test]
fn insatiable_appetite_pumps_by_five_with_a_food_else_three() {
    for (foods, sacrifice, power) in [(1, true, 7), (1, false, 5), (0, false, 5)] {
        let mut sc = Scenario::new()
            .hand(P0, &[INSATIABLE_APPETITE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2);
        for _ in 0..foods {
            sc = sc.permanent(P0, food());
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &INSATIABLE_APPETITE,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = if s.pending.is_some() {
            if sacrifice {
                let f = s.find_on_battlefield_named(P0, "Food Token").unwrap();
                choose(&s, P0, vec![f])
            } else {
                choose(&s, P0, vec![])
            }
        } else {
            s
        };
        assert_eq!(
            s.power(bears),
            Some(power),
            "{foods} Foods, sacrifice {sacrifice}"
        );
        assert_eq!(
            count_named(&s, P0, "Food Token"),
            if sacrifice { 0 } else { foods }
        );
    }
}

/// Keeper of Fables.
#[test]
fn keeper_of_fables_draws_for_non_human_damage_once() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KEEPER_OF_FABLES, GRIZZLY_BEARS, YOUTHFUL_KNIGHT])
        .unknown_library(P0, 5)
        .build();
    let keeper = s.find_on_battlefield(P0, &KEEPER_OF_FABLES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    // Only the Human Knight: no draw.
    let human_only = {
        let s = attack(&s, P0, &[knight], P1);
        let s = advance_until(&s, |s| s.player(P1).life < 20);
        advance_until(&s, |s| s.stack.is_empty())
    };
    assert_eq!(human_only.player(P0).hand.len(), 0);
    // Two non-Humans together: one draw.
    let s = attack(&s, P0, &[keeper, bears], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.stack.is_empty());
}

/// Kenrith's Transformation.
#[test]
fn kenriths_transformation_makes_a_vanilla_green_elk_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[KENRITHS_TRANSFORMATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KENRITHS_TRANSFORMATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_subtype("Elk"));
    assert!(!c.has_subtype("Angel"));
    assert_eq!(c.colors, vec![Color::Green]);
}

/// Lovestruck Beast // Heart's Desire.
#[test]
fn lovestruck_beast_attacks_only_with_a_one_one_creature() {
    let attacks = |others: &[OracleId], tokens: usize| {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LOVESTRUCK_BEAST_HEARTS_DESIRE])
            .battlefield(P0, others);
        for _ in 0..tokens {
            sc = sc.permanent(
                P0,
                cards::token(&cards::token_ids::HUMAN_1_1_WHITE).unwrap(),
            );
        }
        let s = sc.build();
        let beast = s
            .find_on_battlefield(P0, &LOVESTRUCK_BEAST_HEARTS_DESIRE)
            .unwrap();
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: beast,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!attacks(&[], 0));
    assert!(!attacks(&[GRIZZLY_BEARS], 0));
    assert!(attacks(&[], 1), "a 1/1 Human token");
}

#[test]
fn heart_s_desire_makes_a_human_then_the_beast_is_castable() {
    let s = Scenario::new()
        .hand(P0, &[LOVESTRUCK_BEAST_HEARTS_DESIRE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand(P0, &LOVESTRUCK_BEAST_HEARTS_DESIRE).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Human Token"), 1);
    let exiled = exiled(&s, &LOVESTRUCK_BEAST_HEARTS_DESIRE);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let beast = s
        .find_on_battlefield(P0, &LOVESTRUCK_BEAST_HEARTS_DESIRE)
        .unwrap();
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(5), Some(5)));
}

/// Maraleaf Rider: "Sacrifice a Food: Target creature blocks this creature
/// this turn if able."
#[test]
fn maraleaf_rider_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[MARALEAF_RIDER])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .permanent(P0, food())
        .build();
    let rider = s.find_on_battlefield(P0, &MARALEAF_RIDER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let food_id = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let i = ability_index(&s, rider, "blocks this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rider,
            i,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(food_id)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_none());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[rider], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // Not blocking with the forced creature is refused.
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err());
    let wrong = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: rider,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(wrong.is_err(), "the Bears must block");
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: rider,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    );
}

/// Oakhame Adversary.
#[test]
fn oakhame_adversary_costs_two_less_against_a_green_permanent() {
    for (theirs, mine, castable) in [
        (vec![GRIZZLY_BEARS], vec![], true),
        (vec![HILL_GIANT], vec![], false),
        (vec![], vec![GRIZZLY_BEARS], false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[OAKHAME_ADVERSARY])
            .battlefield(P0, &mine)
            .battlefield(P1, &theirs)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        assert_eq!(
            try_cast(&s, P0, &OAKHAME_ADVERSARY, vec![], Payment::from_pool()).is_ok(),
            castable,
            "{theirs:?} / {mine:?}"
        );
    }
}

#[test]
fn oakhame_adversary_draws_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OAKHAME_ADVERSARY])
        .unknown_library(P0, 3)
        .build();
    let adv = s.find_on_battlefield(P0, &OAKHAME_ADVERSARY).unwrap();
    assert!(s.has_keyword(adv, Keyword::Deathtouch));
    let s = attack(&s, P0, &[adv], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Once and Future.
fn once_and_future(green: u32, other: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ONCE_AND_FUTURE])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Green, green)
        .mana(P0, ManaType::Colorless, other)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    resolve_top(&cast(
        &s,
        P0,
        &ONCE_AND_FUTURE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ))
}

#[test]
fn once_and_future_returns_one_and_tops_the_other() {
    let s = once_and_future(2, 2);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant");
    assert!(in_exile(&s, &ONCE_AND_FUTURE));
}

#[test]
fn once_and_future_adamant_returns_both() {
    let s = once_and_future(3, 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(in_exile(&s, &ONCE_AND_FUTURE));
}

#[test]
fn once_and_future_second_target_is_optional_and_other() {
    let s = Scenario::new()
        .hand(P0, &[ONCE_AND_FUTURE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    // The same card can't be both targets.
    assert!(
        try_cast(
            &s,
            P0,
            &ONCE_AND_FUTURE,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ONCE_AND_FUTURE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Outmuscle.
#[test]
fn outmuscle_counters_then_fights() {
    let s = Scenario::new()
        .hand(P0, &[OUTMUSCLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUTMUSCLE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    // 3/3 Bears fight a 3/3 Giant: both die without adamant.
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn outmuscle_adamant_makes_the_creature_survive() {
    let s = Scenario::new()
        .hand(P0, &[OUTMUSCLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUTMUSCLE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn outmuscle_needs_a_creature_you_don_t_control() {
    let s = Scenario::new()
        .hand(P0, &[OUTMUSCLE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &OUTMUSCLE,
            vec![Target::Object(bears), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ---------------------------------------------------------------------------
// helpers

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn sac_payment(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::from_pool()
    }
}

fn food_id(s: &GameState) -> ObjectId {
    s.permanents()
        .find(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .unwrap()
}

// ---------------------------------------------------------------------------
// Return of the Wildspeaker

fn wildspeaker_position() -> GameState {
    Scenario::new()
        .hand(P0, &[RETURN_OF_THE_WILDSPEAKER])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, YOUTHFUL_KNIGHT])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build()
}

/// "Draw cards equal to the greatest power among non-Human creatures you
/// control." The Human Knight doesn't count.
#[test]
fn return_of_the_wildspeaker_draws_for_the_greatest_non_human_power() {
    let s = wildspeaker_position();
    let s = settle(&cast_mode(
        &s,
        P0,
        &RETURN_OF_THE_WILDSPEAKER,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// "Non-Human creatures you control get +3/+3 until end of turn."
#[test]
fn return_of_the_wildspeaker_pumps_non_humans() {
    let s = wildspeaker_position();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &RETURN_OF_THE_WILDSPEAKER,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.toughness(bears), Some(5));
    assert_eq!(s.power(knight), Some(2));
}

// ---------------------------------------------------------------------------
// Rosethorn Acolyte // Seasonal Ritual

#[test]
fn rosethorn_acolyte_taps_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ROSETHORN_ACOLYTE_SEASONAL_RITUAL])
        .build();
    let acolyte = s
        .find_on_battlefield(P0, &ROSETHORN_ACOLYTE_SEASONAL_RITUAL)
        .unwrap();
    let index = s
        .abilities_of(acolyte)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, acolyte, index, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// "Seasonal Ritual: Add one mana of any color." Then the creature can be
/// cast from exile.
#[test]
fn seasonal_ritual_adds_mana_and_the_acolyte_is_castable_later() {
    let s = Scenario::new()
        .hand(P0, &[ROSETHORN_ACOLYTE_SEASONAL_RITUAL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s
        .find_in_hand(P0, &ROSETHORN_ACOLYTE_SEASONAL_RITUAL)
        .unwrap();
    let mut s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    s = resolve_top(&s);
    if s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    let s = settle(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let on_adventure = exiled(&s, &ROSETHORN_ACOLYTE_SEASONAL_RITUAL);
    let s = settle(&cast_from(&s, P0, on_adventure, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &ROSETHORN_ACOLYTE_SEASONAL_RITUAL)
            .is_some()
    );
}

// ---------------------------------------------------------------------------
// Rosethorn Halberd

/// "When this Equipment enters, attach it to target non-Human creature you
/// control. Equipped creature gets +2/+1."
#[test]
fn rosethorn_halberd_attaches_to_a_non_human() {
    let s = Scenario::new()
        .hand(P0, &[ROSETHORN_HALBERD])
        .battlefield(P0, &[GRIZZLY_BEARS, YOUTHFUL_KNIGHT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROSETHORN_HALBERD,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [knight, lions] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(3));
}

// ---------------------------------------------------------------------------
// Sporecap Spider

#[test]
fn sporecap_spider_has_reach() {
    let s = Scenario::new().battlefield(P0, &[SPORECAP_SPIDER]).build();
    let spider = s.find_on_battlefield(P0, &SPORECAP_SPIDER).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert_eq!(s.toughness(spider), Some(5));
}

// ---------------------------------------------------------------------------
// Syr Faren, the Hengehammer

/// "Whenever Syr Faren attacks, another target attacking creature gets +X/+X
/// until end of turn, where X is Syr Faren's power."
#[test]
fn syr_faren_pumps_another_attacker_by_his_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SYR_FAREN_THE_HENGEHAMMER, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let faren = s
        .find_on_battlefield(P0, &SYR_FAREN_THE_HENGEHAMMER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[faren, bears], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not attacking"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(4));
    assert_eq!(s.power(faren), Some(2));
}

/// Ruling (rule 107.1b): "If Syr Faren's power is negative as its triggered
/// ability resolves, X is considered to be 0."
#[test]
fn syr_faren_with_negative_power_gives_nothing() {
    let weakness = CardDefinition::enchantment(
        OracleId::new("test-faren-weakness"),
        "Faren's Weakness",
        "{0}",
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Knight"),
        -4,
        0,
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SYR_FAREN_THE_HENGEHAMMER, GRIZZLY_BEARS])
        .permanent(P1, weakness)
        .build();
    let faren = s
        .find_on_battlefield(P0, &SYR_FAREN_THE_HENGEHAMMER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(faren), Some(-2));
    let s = attack(&s, P0, &[faren, bears], P1);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

// ---------------------------------------------------------------------------
// Tall as a Beanstalk

#[test]
fn tall_as_a_beanstalk_pumps_and_makes_a_giant_with_reach() {
    let s = Scenario::new()
        .hand(P0, &[TALL_AS_A_BEANSTALK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &TALL_AS_A_BEANSTALK, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.toughness(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::Reach));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Giant"));
    assert!(c.has_subtype("Bear"));
}

// ---------------------------------------------------------------------------
// Trail of Crumbs

#[test]
fn trail_of_crumbs_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[TRAIL_OF_CRUMBS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_settle(&s, &TRAIL_OF_CRUMBS, vec![]);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

fn trail_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[TRAIL_OF_CRUMBS])
        .permanent(P0, food())
        .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .build()
}

fn sacrifice_the_food(s: &GameState) -> GameState {
    let food = food_id(s);
    let index = ability_index(s, food, "Sacrifice this");
    let s = activate(s, P0, food, index, vec![], Payment::from_pool()).unwrap();
    // The sacrifice trigger sits above the Food's ability.
    resolve_top(&s)
}

/// "Whenever you sacrifice a Food, you may pay {1}. If you do, look at the
/// top two cards of your library. You may reveal a permanent card from among
/// them and put it into your hand. Put the rest on the bottom."
#[test]
fn trail_of_crumbs_digs_for_a_permanent_when_you_pay() {
    let s = sacrifice_the_food(&trail_position());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(*s.player(P0).library.last().unwrap(), bolt);
}

/// A nonpermanent card can't be taken.
#[test]
fn trail_of_crumbs_cannot_take_a_nonpermanent_card() {
    let s = sacrifice_the_food(&trail_position());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn trail_of_crumbs_does_nothing_if_you_do_not_pay() {
    let s = sacrifice_the_food(&trail_position());
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

// ---------------------------------------------------------------------------
// Tuinvale Treefolk // Oaken Boon

#[test]
fn oaken_boon_puts_two_counters_and_the_treefolk_is_castable_later() {
    let s = Scenario::new()
        .hand(P0, &[TUINVALE_TREEFOLK_OAKEN_BOON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &TUINVALE_TREEFOLK_OAKEN_BOON).unwrap();
    let s = settle(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 2);
    assert_eq!(s.power(bears), Some(4));
    let on_adventure = exiled(&s, &TUINVALE_TREEFOLK_OAKEN_BOON);
    let s = settle(&cast_from(&s, P0, on_adventure, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &TUINVALE_TREEFOLK_OAKEN_BOON)
            .is_some()
    );
}

// ---------------------------------------------------------------------------
// Wicked Wolf

/// "When this creature enters, it fights up to one target creature you don't
/// control."
#[test]
fn wicked_wolf_fights_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[WICKED_WOLF])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &WICKED_WOLF, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let wolf = s.find_on_battlefield(P0, &WICKED_WOLF).unwrap();
    assert_eq!(s.object(wolf).unwrap().damage, 2);
}

#[test]
fn wicked_wolf_may_fight_nothing() {
    let s = Scenario::new()
        .hand(P0, &[WICKED_WOLF])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WICKED_WOLF, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    let wolf = s.find_on_battlefield(P0, &WICKED_WOLF).unwrap();
    assert_eq!(s.object(wolf).unwrap().damage, 0);
}

/// "Sacrifice a Food: Put a +1/+1 counter on this creature. It gains
/// indestructible until end of turn. Tap it."
#[test]
fn wicked_wolf_sacrifices_a_food_for_a_counter_and_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[WICKED_WOLF])
        .permanent(P0, food())
        .build();
    let wolf = s.find_on_battlefield(P0, &WICKED_WOLF).unwrap();
    let index = ability_index(&s, wolf, "Sacrifice a Food");
    assert!(activate(&s, P0, wolf, index, vec![], Payment::default()).is_err());
    let s = settle(&activate(&s, P0, wolf, index, vec![], sac_payment(&[food_id(&s)])).unwrap());
    assert_eq!(plus_counters(&s, wolf), 1);
    assert!(s.has_keyword(wolf, Keyword::Indestructible));
    assert!(s.object(wolf).unwrap().tapped);
}

// ---------------------------------------------------------------------------
// Wildwood Tracker

fn tracker_attack(others: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WILDWOOD_TRACKER])
        .battlefield(P0, others)
        .build();
    let tracker = s.find_on_battlefield(P0, &WILDWOOD_TRACKER).unwrap();
    (settle(&attack(&s, P0, &[tracker], P1)), tracker)
}

/// "Whenever this creature attacks or blocks, if you control another
/// non-Human creature, this creature gets +1/+1 until end of turn."
#[test]
fn wildwood_tracker_grows_when_attacking_with_a_non_human_ally() {
    let (s, tracker) = tracker_attack(&[GRIZZLY_BEARS]);
    assert_eq!(s.power(tracker), Some(2));
    let (s, tracker) = tracker_attack(&[YOUTHFUL_KNIGHT]);
    assert_eq!(s.power(tracker), Some(1));
    let (s, tracker) = tracker_attack(&[]);
    assert_eq!(s.power(tracker), Some(1));
}

#[test]
fn wildwood_tracker_grows_when_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WILDWOOD_TRACKER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let tracker = s.find_on_battlefield(P0, &WILDWOOD_TRACKER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, tracker, giant);
    let s = settle(&s);
    assert_eq!(s.power(tracker), Some(2));
}

// ---------------------------------------------------------------------------
// Wolf's Quarry

#[test]
fn wolfs_quarry_makes_three_boars_that_leave_food() {
    let s = Scenario::new()
        .hand(P0, &[WOLFS_QUARRY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_settle(&s, &WOLFS_QUARRY, vec![]);
    assert_eq!(count_named(&s, P0, "Boar Token"), 3);
    let boar = s
        .permanents()
        .find(|o| o.card.name == "Boar Token")
        .map(|o| o.id)
        .unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(boar)]);
    assert_eq!(count_named(&s, P0, "Boar Token"), 2);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

// ---------------------------------------------------------------------------
// Yorvo, Lord of Garenbrig

#[test]
fn yorvo_enters_with_four_counters() {
    let s = Scenario::new()
        .hand(P0, &[YORVO_LORD_OF_GARENBRIG])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_settle(&s, &YORVO_LORD_OF_GARENBRIG, vec![]);
    let yorvo = s.find_on_battlefield(P0, &YORVO_LORD_OF_GARENBRIG).unwrap();
    assert_eq!(plus_counters(&s, yorvo), 4);
    assert_eq!(s.power(yorvo), Some(4));
}

/// "Whenever another green creature you control enters, put a +1/+1 counter
/// on Yorvo. Then if that creature's power is greater than Yorvo's power,
/// put another +1/+1 counter on Yorvo."
#[test]
fn yorvo_gets_a_second_counter_for_a_bigger_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[YORVO_LORD_OF_GARENBRIG])
        .counters(P0, &YORVO_LORD_OF_GARENBRIG, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[TUINVALE_TREEFOLK_OAKEN_BOON])
        .mana(P0, ManaType::Green, 6)
        .build();
    let yorvo = s.find_on_battlefield(P0, &YORVO_LORD_OF_GARENBRIG).unwrap();
    let s = cast_settle(&s, &TUINVALE_TREEFOLK_OAKEN_BOON, vec![]);
    assert_eq!(plus_counters(&s, yorvo), 3, "6 power beats Yorvo's 2");
}

#[test]
fn yorvo_gets_one_counter_for_a_smaller_creature_and_ignores_other_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[YORVO_LORD_OF_GARENBRIG])
        .counters(P0, &YORVO_LORD_OF_GARENBRIG, CounterKind::PlusOnePlusOne, 4)
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let yorvo = s.find_on_battlefield(P0, &YORVO_LORD_OF_GARENBRIG).unwrap();
    let s = cast_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(plus_counters(&s, yorvo), 5);
    let s = cast_settle(&s, &HILL_GIANT, vec![]);
    assert_eq!(plus_counters(&s, yorvo), 5, "a red creature");
}

// ---------------------------------------------------------------------------
// Bramblefort Fink

fn test_oko() -> CardDefinition {
    CardDefinition::planeswalker(OracleId::new("test-oko"), "Test Oko", "{2}{G}", "Oko", 4)
}

/// "{8}: This creature has base power and toughness 10/10 until end of turn.
/// Activate only if you control an Oko planeswalker."
#[test]
fn bramblefort_fink_needs_an_oko() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEFORT_FINK])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let fink = s.find_on_battlefield(P0, &BRAMBLEFORT_FINK).unwrap();
    let index = ability_index(&s, fink, "10/10");
    assert!(activate(&s, P0, fink, index, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEFORT_FINK])
        .permanent(P0, test_oko())
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let fink = s.find_on_battlefield(P0, &BRAMBLEFORT_FINK).unwrap();
    let s = settle(&activate(&s, P0, fink, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(fink), Some(10));
    assert_eq!(s.toughness(fink), Some(10));
}

#[test]
fn bramblefort_fink_ignores_another_planeswalker() {
    let other =
        CardDefinition::planeswalker(OracleId::new("test-gar"), "Test Garruk", "{3}", "Garruk", 4);
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEFORT_FINK])
        .permanent(P0, other)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let fink = s.find_on_battlefield(P0, &BRAMBLEFORT_FINK).unwrap();
    let index = ability_index(&s, fink, "10/10");
    assert!(activate(&s, P0, fink, index, vec![], Payment::from_pool()).is_err());
}

// ---------------------------------------------------------------------------
// Steelbane Hydra

/// "Enters with X +1/+1 counters. {2}{G}, Remove a +1/+1 counter from this
/// creature: Destroy target artifact or enchantment."
#[test]
fn steelbane_hydra_enters_with_x_counters_and_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[STEELBANE_HYDRA])
        .battlefield(P1, &[HERALDIC_BANNER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let banner = s.find_on_battlefield(P1, &HERALDIC_BANNER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast_x(
        &s,
        P0,
        &STEELBANE_HYDRA,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let hydra = s.find_on_battlefield(P0, &STEELBANE_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 2);
    let index = ability_index(&s, hydra, "Destroy target artifact");
    assert!(
        activate(
            &s,
            P0,
            hydra,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .battlefield(P0, &[STEELBANE_HYDRA])
        .counters(P0, &STEELBANE_HYDRA, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[HERALDIC_BANNER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let hydra = s.find_on_battlefield(P0, &STEELBANE_HYDRA).unwrap();
    let banner2 = s.find_on_battlefield(P1, &HERALDIC_BANNER).unwrap();
    let _ = banner;
    let s = settle(
        &activate(
            &s,
            P0,
            hydra,
            index,
            vec![Target::Object(banner2)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HERALDIC_BANNER).is_none());
    assert_eq!(plus_counters(&s, hydra), 1);
}

// ---------------------------------------------------------------------------
// Thorn Mammoth

/// "Trample. Whenever this creature or another creature you control enters,
/// this creature fights up to one target creature you don't control."
#[test]
fn thorn_mammoth_fights_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[THORN_MAMMOTH])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mammoth = s.find_on_battlefield(P0, &THORN_MAMMOTH).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.object(mammoth).unwrap().damage, 2);
    assert!(s.has_keyword(mammoth, Keyword::Trample));
}

#[test]
fn thorn_mammoth_fights_when_it_enters_and_may_pick_nothing() {
    let s = Scenario::new()
        .hand(P0, &[THORN_MAMMOTH])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &THORN_MAMMOTH, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn thorn_mammoth_ignores_the_opponents_creatures_entering() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THORN_MAMMOTH])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Exact wording and rulings -------------------------------------------------------------

/// Questing Beast: the planeswalker must be one the damaged player controls.
#[test]
fn fx_questing_beast_can_t_hit_a_planeswalker_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[QUESTING_BEAST])
        .permanent(P0, test_jace())
        .permanent(P1, test_jace())
        .build();
    let beast = s.find_on_battlefield(P0, &QUESTING_BEAST).unwrap();
    let mine = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[beast], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}
