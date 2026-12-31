//! Behaviour tests for the green Teenage Mutant Ninja Turtles (TMT) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P0's tokens named `name`.
fn tokens(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// The candidates of a pending `ChooseCards` choice.
fn offered_cards(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Casts `card` from P0's hand for its sneak cost during the declare
/// blockers step, returning the unblocked `attacker`; `lands` pay.
fn sneak(
    s: &GameState,
    card: &OracleId,
    attacker: ObjectId,
    lands: &[ObjectId],
    targets: Vec<Target>,
) -> GameState {
    let payment = Payment {
        additional: vec![AdditionalCost::Return(attacker)],
        alternative: Some(AlternativeCost::Sneak),
        ..Payment::tap(lands)
    };
    cast(s, P0, card, targets, payment)
}

/// Attacks P1 with P0's `attackers` and moves on to the declare blockers
/// step, with no blocks declared.
fn attack_unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.pending.is_none()
    })
}

/// Courier of Comestibles: entering, you may search for a Food card; if no
/// card goes to your hand this way, a Food token instead.
#[test]
fn courier_of_comestibles_finds_a_food_or_makes_one() {
    let s = Scenario::new()
        .hand(P0, &[COURIER_OF_COMESTIBLES])
        .library(P0, &[FOREST, GUAC_MARSHMALLOW_PIZZA])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COURIER_OF_COMESTIBLES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let unsearched = option(&s, P0, 0);
    assert_eq!(
        unsearched.player(P0).library,
        s.player(P0).library,
        "not searched, not shuffled"
    );
    assert_eq!(tokens(&unsearched, "Food Token").len(), 1);

    let s = option(&s, P0, 1);
    let pizza = s.player(P0).library[1];
    assert_eq!(offered_cards(&s), vec![pizza]);

    let found = choose(&s, P0, vec![pizza]);
    assert!(found.find_in_hand(P0, &GUAC_MARSHMALLOW_PIZZA).is_some());
    assert!(tokens(&found, "Food Token").is_empty());

    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &GUAC_MARSHMALLOW_PIZZA).is_none());
    assert_eq!(tokens(&declined, "Food Token").len(), 1);
}

/// Courier of Comestibles with no Food card in the library: a Food token.
#[test]
fn courier_of_comestibles_makes_a_food_when_none_is_found() {
    let s = Scenario::new()
        .hand(P0, &[COURIER_OF_COMESTIBLES])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COURIER_OF_COMESTIBLES,
        vec![],
        Payment::from_pool(),
    ));
    let mut s = option(&resolve_top(&s), P0, 1);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    assert_eq!(tokens(&s, "Food Token").len(), 1);
}

/// Cowabunga!: of the top four, a Mutant, Ninja, Turtle or land card may go
/// to hand; the rest go to the bottom.
#[test]
fn cowabunga_finds_a_turtle_or_a_land() {
    let s = Scenario::new()
        .hand(P0, &[COWABUNGA])
        .library(
            P0,
            &[
                SERRA_ANGEL,
                LEONARDO_LEADER_IN_BLUE,
                BEAR_CUB,
                FOREST,
                SAVANNAH_LIONS,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &COWABUNGA, vec![], Payment::from_pool()));
    let leonardo = s.player(P0).library[1];
    let forest = s.player(P0).library[3];
    assert_eq!(offered_cards(&s), vec![leonardo, forest]);
    let s = choose(&s, P0, vec![leonardo]);
    assert!(s.find_in_hand(P0, &LEONARDO_LEADER_IN_BLUE).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Savannah Lions");
}

/// Frog Butler: taps for any color; {2}: it gains reach.
#[test]
fn frog_butler_taps_for_any_color_and_gains_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[FROG_BUTLER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let butler = s.find_on_battlefield(P0, &FROG_BUTLER).unwrap();
    assert!(s.has_keyword(butler, Keyword::Deathtouch));
    let tapped = activate_for_mana(&s, P0, butler, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Blue), 1);

    assert!(!s.has_keyword(butler, Keyword::Reach));
    let index = ability_index(&s, butler, "gains reach");
    let s = resolve_top(&activate(&s, P0, butler, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(butler, Keyword::Reach));
}

/// Groundchuck & Dirtbag: whenever you tap a land for mana, add {G}.
#[test]
fn groundchuck_and_dirtbag_add_green_for_each_land_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GROUNDCHUCK_DIRTBAG, MOUNTAIN])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Guac & Marshmallow Pizza: entering, target creature gets +2/+2 and
/// untaps; as a Food, {2}, {T}, sacrifice: gain 3 life.
#[test]
fn guac_and_marshmallow_pizza_pumps_and_untaps_then_feeds() {
    let s = Scenario::new()
        .hand(P0, &[GUAC_MARSHMALLOW_PIZZA])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUAC_MARSHMALLOW_PIZZA,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));

    let pizza = s.find_on_battlefield(P0, &GUAC_MARSHMALLOW_PIZZA).unwrap();
    let index = ability_index(&s, pizza, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, pizza, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &GUAC_MARSHMALLOW_PIZZA).is_some());
}

/// Leatherhead, Swamp Stalker: dealing combat damage to a player, you may
/// remove a counter from her (her hexproof counter); when you do, destroy
/// an artifact or enchantment that player controls. Declining, nothing.
#[test]
fn leatherhead_trades_a_counter_for_an_artifact() {
    let hexproof = CounterKind::Named("hexproof".to_string());
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[LEATHERHEAD_SWAMP_STALKER])
        .counters(P0, &LEATHERHEAD_SWAMP_STALKER, hexproof.clone(), 1)
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .build();
    let leatherhead = s
        .find_on_battlefield(P0, &LEATHERHEAD_SWAMP_STALKER)
        .unwrap();
    assert!(s.has_keyword(leatherhead, Keyword::Hexproof));
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[leatherhead], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 15);
    let asked = resolve_top(&s);

    let declined = option(&asked, P0, 0);
    assert_eq!(declined.object(leatherhead).unwrap().counter(&hexproof), 1);
    assert!(declined.stack.is_empty());

    let s = option(&asked, P0, 1);
    assert_eq!(s.object(leatherhead).unwrap().counter(&hexproof), 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sphere)]));
    assert!(s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_none());
}

/// Michelangelo, Game Master: Disappear — at your end step, a +1/+1
/// counter if a permanent left the battlefield under your control this
/// turn (here a Food sacrificed); otherwise nothing.
#[test]
fn michelangelo_game_master_grows_when_a_permanent_left() {
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[MICHELANGELO_GAME_MASTER, GUAC_MARSHMALLOW_PIZZA])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let mikey = s
            .find_on_battlefield(P0, &MICHELANGELO_GAME_MASTER)
            .unwrap();
        let mut s = s;
        if sacrifice {
            let pizza = s.find_on_battlefield(P0, &GUAC_MARSHMALLOW_PIZZA).unwrap();
            let index = ability_index(&s, pizza, "You gain 3 life");
            s = resolve_top(&activate(&s, P0, pizza, index, vec![], Payment::from_pool()).unwrap());
        }
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        assert_eq!(s.stack.len(), usize::from(sacrifice));
        let s = if sacrifice { resolve_top(&s) } else { s };
        let counters = s
            .object(mikey)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne);
        assert_eq!(counters, u32::from(sacrifice));
    }
}

/// Michelangelo, Improviser: dealing combat damage to a player, you may put
/// a creature card and/or a land card from your hand onto the battlefield
/// (not two creatures).
#[test]
fn michelangelo_improviser_drops_a_creature_and_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MICHELANGELO_IMPROVISER])
        .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let mikey = s.find_on_battlefield(P0, &MICHELANGELO_IMPROVISER).unwrap();
    let s = attack(&s, P0, &[mikey], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&s);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear, lions],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );

    let put = choose(&s, P0, vec![bear, forest]);
    assert!(put.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(put.find_on_battlefield(P0, &FOREST).is_some());
    assert!(put.find_in_hand(P0, &SAVANNAH_LIONS).is_some());

    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 3);
}

/// Michelangelo, Improviser: "Sneak {2}{G}{G}": he enters tapped and
/// attacking.
#[test]
fn michelangelo_improviser_sneaks_in_attacking() {
    let s = Scenario::new()
        .hand(P0, &[MICHELANGELO_IMPROVISER])
        .battlefield(P0, &[SAVANNAH_LIONS, FOREST, FOREST, FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&sneak(
        &s,
        &MICHELANGELO_IMPROVISER,
        lions,
        &forests,
        vec![],
    ));
    let mikey = s.find_on_battlefield(P0, &MICHELANGELO_IMPROVISER).unwrap();
    assert!(s.object(mikey).unwrap().is_attacking());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Michelangelo, Mutant BFF: a Mutagen token as he enters and as he
/// attacks.
#[test]
fn michelangelo_mutant_bff_makes_mutagen_entering_and_attacking() {
    let s = Scenario::new()
        .hand(P0, &[MICHELANGELO_MUTANT_BFF])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MICHELANGELO_MUTANT_BFF,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(tokens(&s, "Mutagen Token").len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[MICHELANGELO_MUTANT_BFF])
        .step(Step::DeclareAttackers)
        .build();
    let mikey = s.find_on_battlefield(P0, &MICHELANGELO_MUTANT_BFF).unwrap();
    let s = resolve_top(&attack(&s, P0, &[mikey], P1));
    assert_eq!(tokens(&s, "Mutagen Token").len(), 1);
}

/// Michelangelo, Mutant BFF: each creature you control with a counter on it
/// can't be blocked by more than one creature; one without can.
#[test]
fn michelangelo_mutant_bff_limits_blockers_of_countered_creatures() {
    for with_counter in [true, false] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[MICHELANGELO_MUTANT_BFF, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
            .step(Step::DeclareAttackers);
        if with_counter {
            sc = sc.counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = attack(&s, P0, &[bear], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let lions = s.find_all_on_battlefield(P1, &SAVANNAH_LIONS);
        let blocks = vec![
            BlockDeclaration {
                blocker: lions[0],
                attacker: bear,
            },
            BlockDeclaration {
                blocker: lions[1],
                attacker: bear,
            },
        ];
        let result = apply(
            &s,
            GameAction::declare_blockers(P1, blocks).build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(result.is_err(), with_counter);
    }
}

/// Michelangelo, Weirdness to 11: entering, a Mutagen token; a +1/+1
/// counter put on a creature you control becomes two.
#[test]
fn michelangelo_weirdness_to_11_adds_an_extra_counter() {
    let s = Scenario::new()
        .hand(P0, &[MICHELANGELO_WEIRDNESS_TO_11])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MICHELANGELO_WEIRDNESS_TO_11,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mutagen = tokens(&s, "Mutagen Token");
    assert_eq!(mutagen.len(), 1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mutagen[0],
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let counters = s
        .object(bear)
        .unwrap()
        .counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters, 2);
}

/// Michelangelo's Technique: of the top eight, up to two creature cards
/// with total mana value 6 or less onto the battlefield; the rest to the
/// bottom.
#[test]
fn michelangelos_technique_puts_two_cheap_creatures_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[MICHELANGELOS_TECHNIQUE])
        .library(
            P0,
            &[
                SERRA_ANGEL,
                BEAR_CUB,
                SAVANNAH_LIONS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MICHELANGELOS_TECHNIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let library = s.player(P0).library.clone();
    assert_eq!(offered_cards(&s), library[..3].to_vec());
    // Serra Angel (5) and Bear Cub (2) total 7.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![library[0], library[1]],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![library[0], library[2]]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 7);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Mountain");
}

/// Michelangelo's Technique: "Sneak {3}{G}".
#[test]
fn michelangelos_technique_sneaks_for_four() {
    let s = Scenario::new()
        .hand(P0, &[MICHELANGELOS_TECHNIQUE])
        .library(P0, &[BEAR_CUB])
        .battlefield(P0, &[SAVANNAH_LIONS, FOREST, FOREST, FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&sneak(
        &s,
        &MICHELANGELOS_TECHNIQUE,
        lions,
        &forests,
        vec![],
    ));
    let bear = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Mona Lisa, Science Geek: taps for X mana of one color, X her power.
#[test]
fn mona_lisa_taps_for_mana_equal_to_her_power() {
    let s = Scenario::new()
        .battlefield(P0, &[MONA_LISA_SCIENCE_GEEK])
        .counters(P0, &MONA_LISA_SCIENCE_GEEK, CounterKind::PlusOnePlusOne, 2)
        .build();
    let mona = s.find_on_battlefield(P0, &MONA_LISA_SCIENCE_GEEK).unwrap();
    assert!(s.has_keyword(mona, Keyword::Reach));
    let s = activate_for_mana(&s, P0, mona, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
}

/// Mutagen Man, Living Ooze: entering, X Mutagen tokens; activated
/// abilities of your artifact tokens cost {1} less (a Mutagen for free).
#[test]
fn mutagen_man_makes_x_mutagens_that_cost_less() {
    let s = Scenario::new()
        .hand(P0, &[MUTAGEN_MAN_LIVING_OOZE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MUTAGEN_MAN_LIVING_OOZE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mutagens = tokens(&s, "Mutagen Token");
    assert_eq!(mutagens.len(), 2);
    assert!(s.player(P0).mana_pool.is_empty());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mutagens[0],
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let counters = s
        .object(bear)
        .unwrap()
        .counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters, 1);
}

/// Mutant Chain Reaction: destroy up to one artifact, enchantment or
/// creature with flying (not one without), and a Mutagen token.
#[test]
fn mutant_chain_reaction_destroys_a_flier_and_makes_mutagen() {
    let s = Scenario::new()
        .hand(P0, &[MUTANT_CHAIN_REACTION])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MUTANT_CHAIN_REACTION,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let hit = resolve_top(&cast(
        &s,
        P0,
        &MUTANT_CHAIN_REACTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(hit.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(tokens(&hit, "Mutagen Token").len(), 1);
    let none = resolve_top(&cast(
        &s,
        P0,
        &MUTANT_CHAIN_REACTION,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(none.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(tokens(&none, "Mutagen Token").len(), 1);
}

/// New Generation's Technique: up to two basic lands onto the battlefield
/// tapped.
#[test]
fn new_generations_technique_fetches_two_basics_tapped() {
    let s = Scenario::new()
        .hand(P0, &[NEW_GENERATIONS_TECHNIQUE])
        .library(P0, &[FOREST, BEAR_CUB, MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEW_GENERATIONS_TECHNIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.player(P0).library[0];
    let mountain = s.player(P0).library[2];
    let s = choose(&s, P0, vec![forest, mountain]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.object(mountain).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// New Generation's Technique: "Sneak {2}{G}".
#[test]
fn new_generations_technique_sneaks_for_three() {
    let s = Scenario::new()
        .hand(P0, &[NEW_GENERATIONS_TECHNIQUE])
        .library(P0, &[FOREST])
        .battlefield(P0, &[SAVANNAH_LIONS, FOREST, FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&sneak(
        &s,
        &NEW_GENERATIONS_TECHNIQUE,
        lions,
        &forests,
        vec![],
    ));
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 4);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Novel Nunchaku: entering, it attaches to your creature (+1/+1,
/// trample); when it does, that creature may fight an opponent's creature.
#[test]
fn novel_nunchaku_attaches_and_fights() {
    for fight in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[NOVEL_NUNCHAKU])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::Green, 3)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let s = resolve_top(&cast(&s, P0, &NOVEL_NUNCHAKU, vec![], Payment::from_pool()));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
        assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
        assert!(s.has_keyword(bear, Keyword::Trample));
        let target = if fight {
            Target::Object(lions)
        } else {
            Target::Unchosen
        };
        let s = resolve_top(&choose_targets(&s, P0, vec![target]));
        assert_eq!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(), fight);
        assert_eq!(s.object(bear).unwrap().damage, if fight { 2 } else { 0 });
    }
}

/// Party Dude: entering, each player creates a Food token.
#[test]
fn party_dude_feeds_every_player() {
    let s = Scenario::new()
        .hand(P0, &[PARTY_DUDE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &PARTY_DUDE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    for p in [P0, P1] {
        let foods = s
            .permanents()
            .filter(|o| o.controller == p && o.card.name == "Food Token")
            .count();
        assert_eq!(foods, 1);
    }
}

/// Party Dude level 2: an opponent's artifact put into a graveyard from the
/// battlefield draws a card (not at level 1).
#[test]
fn party_dude_level_two_draws_when_an_opponents_artifact_dies() {
    for level in [1, 2] {
        let s = Scenario::new()
            .battlefield(P0, &[PARTY_DUDE])
            .class_level(P0, &PARTY_DUDE, level)
            .hand(P0, &[MUTANT_CHAIN_REACTION])
            .library(P0, &[FOREST])
            .battlefield(P1, &[CHROMATIC_SPHERE])
            .mana(P0, ManaType::Green, 3)
            .build();
        let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
        let mut s = resolve_top(&cast(
            &s,
            P0,
            &MUTANT_CHAIN_REACTION,
            vec![Target::Object(sphere)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &CHROMATIC_SPHERE).is_some());
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert_eq!(s.find_in_hand(P0, &FOREST).is_some(), level == 2);
    }
}

/// Party Dude level 3: when an opponent is attacked, up to one attacking
/// creature gets +X/+X, X the cards in your hand.
#[test]
fn party_dude_level_three_pumps_an_attacker_by_hand_size() {
    let s = Scenario::new()
        .battlefield(P0, &[PARTY_DUDE, BEAR_CUB])
        .class_level(P0, &PARTY_DUDE, 3)
        .hand(P0, &[FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

/// Primordial Pachyderm: entering, you gain 2 life.
#[test]
fn primordial_pachyderm_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[PRIMORDIAL_PACHYDERM])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIMORDIAL_PACHYDERM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    let pachyderm = s.find_on_battlefield(P0, &PRIMORDIAL_PACHYDERM).unwrap();
    assert!(s.has_keyword(pachyderm, Keyword::Reach));
    assert!(s.has_keyword(pachyderm, Keyword::Trample));
}

/// Ragamuffin Raptor: entering, return up to one creature or Food card
/// from your graveyard to your hand (not a land).
#[test]
fn ragamuffin_raptor_returns_a_food_card() {
    let s = Scenario::new()
        .hand(P0, &[RAGAMUFFIN_RAPTOR])
        .graveyard(P0, &[GUAC_MARSHMALLOW_PIZZA, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAGAMUFFIN_RAPTOR,
        vec![],
        Payment::from_pool(),
    ));
    let pizza = s.find_in_graveyard(P0, &GUAC_MARSHMALLOW_PIZZA).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pizza)]));
    assert!(s.find_in_hand(P0, &GUAC_MARSHMALLOW_PIZZA).is_some());
}

/// Whether P1 may block P0's `attacker` with both of P1's Savannah Lions.
fn double_block_allowed(s: &GameState, attacker: ObjectId) -> bool {
    let s = attack(s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let lions = s.find_all_on_battlefield(P1, &SAVANNAH_LIONS);
    let blocks = lions
        .iter()
        .map(|&blocker| BlockDeclaration { blocker, attacker })
        .collect();
    apply(
        &s,
        GameAction::declare_blockers(P1, blocks).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Rocksteady, Crash Courser: neither he nor a Boar you control can be
/// blocked by more than one creature; a Boar can without him.
#[test]
fn rocksteady_and_boars_cant_be_double_blocked() {
    let scenario = |with_rocksteady: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[ZOO_ESCAPEES])
            .battlefield(P1, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
            .step(Step::DeclareAttackers);
        if with_rocksteady {
            sc = sc.battlefield(P0, &[ROCKSTEADY_CRASH_COURSER]);
        }
        sc.build()
    };
    let s = scenario(true);
    let rocksteady = s
        .find_on_battlefield(P0, &ROCKSTEADY_CRASH_COURSER)
        .unwrap();
    let boar = s.find_on_battlefield(P0, &ZOO_ESCAPEES).unwrap();
    assert!(!double_block_allowed(&s, rocksteady));
    assert!(!double_block_allowed(&s, boar));
    let s = scenario(false);
    let boar = s.find_on_battlefield(P0, &ZOO_ESCAPEES).unwrap();
    assert!(double_block_allowed(&s, boar));
}

/// Rocksteady, Crash Courser: "Forestcycling {2}".
#[test]
fn rocksteady_forestcycles() {
    let s = Scenario::new()
        .hand(P0, &[ROCKSTEADY_CRASH_COURSER])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let rocksteady = s.find_in_hand(P0, &ROCKSTEADY_CRASH_COURSER).unwrap();
    let index = s
        .abilities_of(rocksteady)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s =
        resolve_top(&activate(&s, P0, rocksteady, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ROCKSTEADY_CRASH_COURSER).is_some());
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Saved by the Shell: {1} less with a Turtle; a +1/+1 counter, trample,
/// hexproof and indestructible.
#[test]
fn saved_by_the_shell_protects_and_costs_less_with_a_turtle() {
    for turtle in [true, false] {
        let mut sc = Scenario::new()
            .hand(P0, &[SAVED_BY_THE_SHELL])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 1);
        if turtle {
            sc = sc.battlefield(P0, &[LEONARDO_LEADER_IN_BLUE]);
        }
        let s = sc.build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let cast = try_cast(
            &s,
            P0,
            &SAVED_BY_THE_SHELL,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        );
        assert_eq!(cast.is_ok(), turtle);
        if let Ok(s) = cast {
            let s = resolve_top(&s);
            let counters = s
                .object(bear)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne);
            assert_eq!(counters, 1);
            for k in [Keyword::Trample, Keyword::Hexproof, Keyword::Indestructible] {
                assert!(s.has_keyword(bear, k));
            }
        }
    }
}

/// Tenderize: your creature deals damage equal to its power to an
/// opponent's creature (one-sided).
#[test]
fn tenderize_bites() {
    let s = Scenario::new()
        .hand(P0, &[TENDERIZE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TENDERIZE,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

/// Transdimensional Bovine: a flier that taps for two mana of one color.
#[test]
fn transdimensional_bovine_taps_for_two_of_one_color() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSDIMENSIONAL_BOVINE])
        .build();
    let bovine = s.find_on_battlefield(P0, &TRANSDIMENSIONAL_BOVINE).unwrap();
    assert!(s.has_keyword(bovine, Keyword::Flying));
    let s = activate_for_mana(&s, P0, bovine, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Turtle Power!: Turtles you control get +2/+2 (others don't).
#[test]
fn turtle_power_pumps_turtles() {
    let s = Scenario::new()
        .hand(P0, &[TURTLE_POWER])
        .battlefield(P0, &[LEONARDO_LEADER_IN_BLUE, BEAR_CUB])
        .battlefield(P1, &[MICHELANGELO_GAME_MASTER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TURTLE_POWER, vec![], Payment::from_pool()));
    let leo = s.find_on_battlefield(P0, &LEONARDO_LEADER_IN_BLUE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mikey = s
        .find_on_battlefield(P1, &MICHELANGELO_GAME_MASTER)
        .unwrap();
    assert_eq!((s.power(leo), s.toughness(leo)), (Some(4), Some(3)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
    assert_eq!((s.power(mikey), s.toughness(mikey)), (Some(3), Some(3)));
}

/// Venus, Torn Between Worlds: dealt damage, that many +1/+1 counters.
#[test]
fn venus_grows_from_damage() {
    let s = Scenario::new()
        .hand(P0, &[TENDERIZE])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[VENUS_TORN_BETWEEN_WORLDS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let venus = s
        .find_on_battlefield(P1, &VENUS_TORN_BETWEEN_WORLDS)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TENDERIZE,
        vec![Target::Object(angel), Target::Object(venus)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let counters = s
        .object(venus)
        .unwrap()
        .counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters, 4);
}

/// Venus: a creature you control with a counter on it dealing combat damage
/// to a player, you may pay {U} to draw; one without a counter doesn't
/// trigger.
#[test]
fn venus_draws_for_countered_attackers() {
    for with_counter in [true, false] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[VENUS_TORN_BETWEEN_WORLDS, BEAR_CUB, ISLAND])
            .library(P0, &[FOREST])
            .step(Step::DeclareAttackers);
        if with_counter {
            sc = sc.counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
        let s = attack(&s, P0, &[bear], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
        if !with_counter {
            assert!(s.stack.is_empty());
            continue;
        }
        let asked = resolve_top(&s);
        let paid = pay(&asked, P0, Some(Payment::tap(&[island])));
        assert!(paid.find_in_hand(P0, &FOREST).is_some());
        let declined = pay(&asked, P0, None);
        assert!(declined.find_in_hand(P0, &FOREST).is_none());
    }
}

/// West Wind Avatar: entering, you may sacrifice a token or a land to gain
/// 3 life; then Disappear draws a card at your end step. Declining, neither.
#[test]
fn west_wind_avatar_sacrifices_a_land_for_life_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[WEST_WIND_AVATAR])
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WEST_WIND_AVATAR,
        vec![],
        Payment::from_pool(),
    ));
    let asked = resolve_top(&s);
    let bear = asked.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &asked,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let forest = asked.find_on_battlefield(P0, &FOREST).unwrap();
    let s = choose(&asked, P0, vec![forest]);
    assert_eq!(s.player(P0).life, 23);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());

    let s = choose(&asked, P0, vec![]);
    assert_eq!(s.player(P0).life, 20);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

/// West Wind Avatar: attacking, it may sacrifice a token.
#[test]
fn west_wind_avatar_sacrifices_a_token_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[WEST_WIND_AVATAR])
        .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
        .step(Step::DeclareAttackers)
        .build();
    let avatar = s.find_on_battlefield(P0, &WEST_WIND_AVATAR).unwrap();
    let food = tokens(&s, "Food Token")[0];
    let s = resolve_top(&attack(&s, P0, &[avatar], P1));
    let s = choose(&s, P0, vec![food]);
    assert_eq!(s.player(P0).life, 23);
    assert!(tokens(&s, "Food Token").is_empty());
}

/// Zoo Escapees: leaving the battlefield, its controller creates a Mutagen
/// token.
#[test]
fn zoo_escapees_leave_a_mutagen_behind() {
    let s = Scenario::new()
        .hand(P0, &[TENDERIZE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[ZOO_ESCAPEES])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let escapees = s.find_on_battlefield(P1, &ZOO_ESCAPEES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TENDERIZE,
        vec![Target::Object(bear), Target::Object(escapees)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &ZOO_ESCAPEES).is_some());
    assert!(s.find_on_battlefield_named(P1, "Mutagen Token").is_some());
}
