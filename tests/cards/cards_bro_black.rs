//! The Brothers' War (BRO): black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A payment that sacrifices `ids` as additional costs, the rest from the pool.
fn sacrificing(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// The pending pile choice: who chooses, and the two piles.
fn pile_choice(s: &GameState) -> (PlayerId, Vec<Vec<ObjectId>>) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChoosePile { piles, .. },
            ..
        }) => (*player, piles.clone()),
        other => panic!("expected a pile choice, got {other:?}"),
    }
}

/// Hostile Negotiations: two face-down piles of three; the caster looks at
/// both and turns one face up (the opponent sees only that one); the
/// opponent picks a pile for the caster's hand, the other goes to the
/// graveyard; the caster loses 3 life.
#[test]
fn hostile_negotiations_piles() {
    let s = Scenario::new()
        .hand(P0, &[HOSTILE_NEGOTIATIONS])
        .library(
            P0,
            &[
                FOREST,
                ISLAND,
                SWAMP,
                MOUNTAIN,
                PLAINS,
                GRIZZLY_BEARS,
                LLANOWAR_ELVES,
            ],
        )
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOSTILE_NEGOTIATIONS,
        vec![],
        Payment::from_pool(),
    ));
    let (chooser, piles) = pile_choice(&s);
    assert_eq!(chooser, P0);
    assert_eq!((piles[0].len(), piles[1].len()), (3, 3));
    assert_eq!(s.exile.len(), 6);
    for id in piles.iter().flatten() {
        assert!(s.object(*id).unwrap().face_down);
        assert!(s.visible_to(*id, P0), "the caster looks at each pile");
        assert!(!s.visible_to(*id, P1));
    }
    // The second pile (Mountain, Plains, Grizzly Bears) face up.
    let s = option(&s, P0, 1);
    let (chooser, piles) = pile_choice(&s);
    assert_eq!(chooser, P1);
    for id in &piles[1] {
        assert!(!s.object(*id).unwrap().face_down);
        assert!(s.visible_to(*id, P1));
    }
    for id in &piles[0] {
        assert!(s.object(*id).unwrap().face_down);
        assert!(!s.visible_to(*id, P1));
    }
    // The opponent gives the caster the face-down pile.
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());
    for card in [&FOREST, &ISLAND, &SWAMP] {
        assert!(s.find_in_hand(P0, card).is_some());
    }
    for card in [&MOUNTAIN, &PLAINS, &GRIZZLY_BEARS] {
        assert!(s.find_in_graveyard(P0, card).is_some());
    }
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Hostile Negotiations with four cards in the library: the second pile has
/// one card; the opponent may give the caster either.
#[test]
fn hostile_negotiations_short_library() {
    let s = Scenario::new()
        .hand(P0, &[HOSTILE_NEGOTIATIONS])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOSTILE_NEGOTIATIONS,
        vec![],
        Payment::from_pool(),
    ));
    let (_, piles) = pile_choice(&s);
    assert_eq!((piles[0].len(), piles[1].len()), (3, 1));
    let s = option(&s, P0, 0);
    let s = option(&s, P1, 1);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 4, "three cards and the spell");
}

/// Gix's second ability: X = 2, two cards discarded; the top two cards of
/// the opponent's library are exiled; the land is played (as the land play)
/// and the spell cast free while the ability resolves (Gix's rulings).
#[test]
fn gix_discards_x_and_plays_the_exiled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GIX_YAWGMOTH_PRAETOR])
        .hand(P0, &[SWAMP, ISLAND, MOUNTAIN])
        .library(P1, &[FOREST, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 7)
        .build();
    let gix = s.find_on_battlefield(P0, &GIX_YAWGMOTH_PRAETOR).unwrap();
    let index = ability_index(&s, gix, "Discard X cards");
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let discard = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Discard(*id)).collect(),
        ..Payment::from_pool()
    };
    // X = 2 needs two cards named.
    assert!(
        activate_x(
            &s,
            P0,
            gix,
            index,
            vec![Target::Player(P1)],
            discard(&[swamp]),
            2
        )
        .is_err()
    );
    assert!(
        activate_x(
            &s,
            P0,
            gix,
            index,
            vec![Target::Player(P1)],
            discard(&[swamp, swamp]),
            2
        )
        .is_err()
    );
    let s = activate_x(
        &s,
        P0,
        gix,
        index,
        vec![Target::Player(P1)],
        discard(&[swamp, island]),
        2,
    )
    .unwrap();
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
    let forest = exiled(&s, &FOREST);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, lands, free, ..
            },
            ..
        }) => {
            assert_eq!(cards, &vec![bears]);
            assert_eq!(lands, &vec![forest]);
            assert!(*free);
        }
        other => panic!("expected the cast choice, got {other:?}"),
    }
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Gix's second ability: a land can be played only while a land play is
/// left (rule 305.2); X = 0 discards nothing and exiles nothing.
#[test]
fn gix_lands_need_a_land_play_and_x_can_be_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[GIX_YAWGMOTH_PRAETOR])
        .hand(P0, &[SWAMP, ISLAND])
        .library(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 14)
        .build();
    let gix = s.find_on_battlefield(P0, &GIX_YAWGMOTH_PRAETOR).unwrap();
    let index = ability_index(&s, gix, "Discard X cards");
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = play_land(&s, P0, &ISLAND);
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            gix,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            0,
        )
        .unwrap(),
    );
    assert!(s.exile.is_empty());
    assert!(s.pending.is_none());
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(swamp)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate_x(&s, P0, gix, index, vec![Target::Player(P1)], pay, 1).unwrap());
    let forest = exiled(&s, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.exile.contains(&forest), "it stays exiled");
}

/// Gix's first ability: the creature's controller may pay 1 life to draw.
#[test]
fn gix_combat_damage_pay_life_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[GIX_YAWGMOTH_PRAETOR, GRIZZLY_BEARS])
        .library(P0, &[FOREST, SWAMP])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 18);
}

/// Casts a "choose two" spell from P0's hand with the modes given (printed
/// order) and no targets, paying from the pool.
fn cast_modes(s: &GameState, card: &OracleId, modes: Vec<usize>) -> GameState {
    let card = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
    )
}

// ----- Go for the Throat ----------------------------------------------------------

/// Destroys a nonartifact creature; an artifact creature is not a legal target.
#[test]
fn go_for_the_throat_refuses_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, STONE_GOLEM])
        .hand(P0, &[GO_FOR_THE_THROAT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let golem = bf(&s, P1, &STONE_GOLEM);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &GO_FOR_THE_THROAT,
            vec![obj(golem)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_THE_THROAT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &STONE_GOLEM).is_some());
}

// ----- Moment of Defiance ---------------------------------------------------------

/// +2/+1 and lifelink until end of turn, and a card drawn.
#[test]
fn moment_of_defiance_pumps_grants_lifelink_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MOMENT_OF_DEFIANCE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_DEFIANCE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Powerstone Fracture --------------------------------------------------------

/// Sacrificing an artifact or a creature as the additional cost; destroys a
/// creature or planeswalker; refused without the sacrifice or for another
/// target.
#[test]
fn powerstone_fracture_sacrifices_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
        .hand(P0, &[POWERSTONE_FRACTURE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let stone = bf(&s, P0, &MIND_STONE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let ring = bf(&s, P1, &SOL_RING);
    let go = |targets, pay| try_cast(&s, P0, &POWERSTONE_FRACTURE, targets, pay);
    assert!(go(vec![obj(angel)], Payment::from_pool()).is_err());
    assert!(go(vec![obj(ring)], sacrificing(&[stone])).is_err());
    let after = resolve_top(&go(vec![obj(angel)], sacrificing(&[stone])).unwrap());
    assert!(after.find_in_graveyard(P0, &MIND_STONE).is_some());
    assert!(after.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let after = resolve_top(&go(vec![obj(angel)], sacrificing(&[bears])).unwrap());
    assert!(after.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(after.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Diabolic Intent ------------------------------------------------------------

/// Sacrifice a creature, then tutor any card to hand.
#[test]
fn diabolic_intent_sacrifices_a_creature_and_tutors() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, MIND_STONE])
        .hand(P0, &[DIABOLIC_INTENT])
        .library(P0, &[FOREST, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let stone = bf(&s, P0, &MIND_STONE);
    assert!(
        try_cast(&s, P0, &DIABOLIC_INTENT, vec![], sacrificing(&[stone])).is_err(),
        "an artifact that isn't a creature can't be sacrificed"
    );
    assert!(try_cast(&s, P0, &DIABOLIC_INTENT, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIABOLIC_INTENT,
        vec![],
        sacrificing(&[bears]),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Overwhelming Remorse -------------------------------------------------------

/// Costs {1} less for each creature card in your graveyard, and exiles a
/// creature or planeswalker.
#[test]
fn overwhelming_remorse_costs_less_and_exiles() {
    let build = |gy: &[OracleId], black: u32| {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[OVERWHELMING_REMORSE])
            .graveyard(P0, gy)
            .mana(P0, ManaType::Black, black)
            .build()
    };
    let s = build(&[], 4);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &OVERWHELMING_REMORSE,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "{{4}}{{B}} with no creature cards"
    );
    // Two creature cards and a noncreature card: {2}{B}.
    let s = build(&[GRIZZLY_BEARS, HILL_GIANT, SWAMP], 3);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERWHELMING_REMORSE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Serra Angel")
    );
    // Not at the reduced price with noncreature cards only.
    let s = build(&[SWAMP, MIND_STONE], 3);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &OVERWHELMING_REMORSE,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- No One Left Behind ---------------------------------------------------------

/// Costs {3} less only if it targets a creature card with mana value 3 or less.
#[test]
fn no_one_left_behind_costs_less_for_a_cheap_creature() {
    let s = Scenario::new()
        .hand(P0, &[NO_ONE_LEFT_BEHIND])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let cast_at = |t| {
        try_cast(
            &s,
            P0,
            &NO_ONE_LEFT_BEHIND,
            vec![obj(t)],
            Payment::from_pool(),
        )
    };
    assert!(cast_at(giant).is_err(), "mana value 4 pays full price");
    assert!(cast_at(swamp).is_err(), "not a creature card");
    let after = resolve_top(&cast_at(bears).unwrap());
    assert!(after.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Full price for the big one.
    let s = Scenario::new()
        .hand(P0, &[NO_ONE_LEFT_BEHIND])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NO_ONE_LEFT_BEHIND,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

// ----- Emergency Weld -------------------------------------------------------------

/// Returns an artifact or creature card to hand and makes a Soldier token.
#[test]
fn emergency_weld_returns_a_card_and_makes_a_soldier() {
    let s = Scenario::new()
        .hand(P0, &[EMERGENCY_WELD])
        .graveyard(P0, &[MIND_STONE, GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let stone = s.find_in_graveyard(P0, &MIND_STONE).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EMERGENCY_WELD,
            vec![obj(swamp)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_WELD,
        vec![obj(stone)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &MIND_STONE).is_some());
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    let soldier = s.object(soldiers[0]).unwrap();
    assert!(soldier.card.has_type(CardType::Artifact) && soldier.card.has_type(CardType::Creature));
}

// ----- Gix's Caress ---------------------------------------------------------------

/// The caster picks a nonland card from the opponent's hand, who discards it;
/// a tapped Powerstone is created either way.
#[test]
fn gixs_caress_discards_a_nonland_card_and_makes_a_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[GIXS_CARESS])
        .hand(P1, &[FOREST, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIXS_CARESS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let stones = tokens_named(&s, P0, "Powerstone Token");
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
    // Only lands in hand: nothing to discard, the token still comes.
    let s = Scenario::new()
        .hand(P0, &[GIXS_CARESS])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIXS_CARESS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert_eq!(tokens_named(&s, P0, "Powerstone Token").len(), 1);
}

// ----- Fateful Handoff ------------------------------------------------------------

/// Draw cards equal to the mana value of your artifact or creature, then an
/// opponent gains control of it.
#[test]
fn fateful_handoff_draws_then_gives_the_permanent_away() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, MIND_STONE, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FATEFUL_HANDOFF])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let stone = bf(&s, P0, &MIND_STONE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P0, &FOREST);
    for bad in [bears, forest] {
        assert!(
            try_cast(
                &s,
                P0,
                &FATEFUL_HANDOFF,
                vec![obj(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let after = resolve_top(&cast(
        &s,
        P0,
        &FATEFUL_HANDOFF,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(after.player(P0).hand.len(), 5);
    assert_eq!(after.object(angel).unwrap().controller, P1);
    // A mana value 2 artifact draws two.
    let after = resolve_top(&cast(
        &s,
        P0,
        &FATEFUL_HANDOFF,
        vec![obj(stone)],
        Payment::from_pool(),
    ));
    assert_eq!(after.player(P0).hand.len(), 2);
    assert_eq!(after.object(stone).unwrap().controller, P1);
}

// ----- Dreams of Steel and Oil ----------------------------------------------------

/// Chooses an artifact or creature card from the hand, then one from the
/// graveyard; exiles both.
#[test]
fn dreams_of_steel_and_oil_exiles_from_hand_and_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[DREAMS_OF_STEEL_AND_OIL])
        .hand(P1, &[GRIZZLY_BEARS, FOREST, MIND_STONE])
        .graveyard(P1, &[SERRA_ANGEL, SWAMP, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DREAMS_OF_STEEL_AND_OIL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let stone = s.find_in_hand(P1, &MIND_STONE).unwrap();
    let s = choose(&s, P0, vec![stone]);
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P1, &MIND_STONE).is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert_eq!(s.exile.len(), 2);
}

// ----- Gruesome Realization -------------------------------------------------------

/// Mode one: draw two and lose 2 life. Mode two: creatures your opponents
/// control get -1/-1 until end of turn.
#[test]
fn gruesome_realization_both_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GRUESOME_REALIZATION])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let draw = resolve_top(&cast_mode(
        &s,
        P0,
        &GRUESOME_REALIZATION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(draw.player(P0).hand.len(), 2);
    assert_eq!(draw.player(P0).life, 18);
    assert_eq!(draw.power(theirs), Some(2));
    let shrink = resolve_top(&cast_mode(
        &s,
        P0,
        &GRUESOME_REALIZATION,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(shrink.power(theirs), Some(1));
    assert_eq!(shrink.power(mine), Some(2));
    assert_eq!(shrink.player(P0).life, 20);
    assert_eq!(shrink.player(P0).hand.len(), 0);
}

// ----- Gix's Command --------------------------------------------------------------

fn command_position() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, STONE_GOLEM])
        .hand(P0, &[GIXS_COMMAND])
        .graveyard(P0, &[AIR_ELEMENTAL, SHIVAN_DRAGON, SWAMP])
        .mana(P0, ManaType::Black, 5)
}

/// Modes one and two: two counters and lifelink on up to one creature;
/// destroy each creature with power 2 or less (counters first: the bears
/// that got them survive).
#[test]
fn gixs_command_counters_and_sweep() {
    let s = command_position().build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_modes(&s, &GIXS_COMMAND, vec![0, 1]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![mine]);
    assert_eq!(plus_counters(&s, mine), 2);
    assert!(s.has_keyword(mine, Keyword::Lifelink));
    assert_eq!(s.power(mine), Some(4));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Counter mode declined ("up to one"), and the return mode: up to two
/// creature cards back to hand, never the land.
#[test]
fn gixs_command_returns_creatures_and_may_skip_the_counters() {
    let s = command_position().build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_modes(&s, &GIXS_COMMAND, vec![0, 2]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(plus_counters(&s, mine), 0);
    let air = s.find_in_graveyard(P0, &AIR_ELEMENTAL).unwrap();
    let dragon = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![air, dragon]);
    assert!(s.find_in_hand(P0, &AIR_ELEMENTAL).is_some());
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

/// Mode four: each opponent sacrifices a creature with the greatest power
/// among creatures they control.
#[test]
fn gixs_command_opponent_sacrifices_the_strongest() {
    let s = command_position().build();
    let s = cast_modes(&s, &GIXS_COMMAND, vec![1, 3]);
    let s = resolve_top(&s);
    // Power 2 or less died (bears); the Golem has the greatest power left.
    assert!(s.find_on_battlefield(P1, &STONE_GOLEM).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Ashnod's Intervention ------------------------------------------------------

/// +2/+0 and, until end of turn, a return-to-hand trigger on dying.
#[test]
fn ashnods_intervention_returns_the_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ASHNODS_INTERVENTION, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASHNODS_INTERVENTION,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::from_pool());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Ashnod, Flesh Mechanist ----------------------------------------------------

fn attack_position() -> Scenario {
    Scenario::new().step(Step::DeclareAttackers)
}

/// Attacking: sacrifice another creature (optional) for a tapped Powerstone.
#[test]
fn ashnod_attack_trigger_sacrifices_for_a_powerstone() {
    for sacrifice in [true, false] {
        let s = attack_position()
            .battlefield(P0, &[ASHNOD_FLESH_MECHANIST, GRIZZLY_BEARS])
            .build();
        let ashnod = bf(&s, P0, &ASHNOD_FLESH_MECHANIST);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert!(s.has_keyword(ashnod, Keyword::Deathtouch));
        let s = attack(&s, P0, &[ashnod], P1);
        let s = resolve_top(&s);
        let s = choose(&s, P0, if sacrifice { vec![bears] } else { vec![] });
        assert_eq!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(), sacrifice);
        let stones = tokens_named(&s, P0, "Powerstone Token");
        assert_eq!(stones.len(), usize::from(sacrifice));
        if sacrifice {
            assert!(s.object(stones[0]).unwrap().tapped);
        }
    }
}

/// {5}, exile a creature card from your graveyard: a tapped 3/3 Zombie
/// artifact creature token.
#[test]
fn ashnod_exiles_a_creature_card_for_a_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHNOD_FLESH_MECHANIST])
        .graveyard(P0, &[GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let ashnod = bf(&s, P0, &ASHNOD_FLESH_MECHANIST);
    let index = ability_index(&s, ashnod, "Exile a creature card");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let exile = |card| Payment {
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, ashnod, index, vec![], exile(swamp)).is_err());
    let s = resolve_top(&activate(&s, P0, ashnod, index, vec![], exile(bears)).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let zombies = tokens_named(&s, P0, "Zombie Token");
    assert_eq!(zombies.len(), 1);
    let zombie = s.object(zombies[0]).unwrap();
    assert!(zombie.tapped);
    assert_eq!(
        (s.power(zombie.id), s.toughness(zombie.id)),
        (Some(3), Some(3))
    );
    assert!(zombie.card.has_type(CardType::Artifact));
}

// ----- Battlefield Butcher --------------------------------------------------------

/// {5}, {T}: each opponent loses 2 life; {1} less per creature card in your
/// graveyard.
#[test]
fn battlefield_butcher_costs_less_per_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_BUTCHER])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let butcher = bf(&s, P0, &BATTLEFIELD_BUTCHER);
    let index = ability_index(&s, butcher, "opponent loses 2 life");
    let s = resolve_top(&activate(&s, P0, butcher, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(butcher).unwrap().tapped);
    // With no creature cards in the graveyard it costs the full {5}.
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_BUTCHER])
        .graveyard(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let butcher = bf(&s, P0, &BATTLEFIELD_BUTCHER);
    let index = ability_index(&s, butcher, "opponent loses 2 life");
    assert!(activate(&s, P0, butcher, index, vec![], Payment::from_pool()).is_err());
}

// ----- Carrion Locust -------------------------------------------------------------

/// Exiles a card from an opponent's graveyard; a creature card costs its
/// owner 1 life.
#[test]
fn carrion_locust_exiles_and_drains_for_a_creature_card() {
    for (card, life) in [(GRIZZLY_BEARS, 19), (SWAMP, 20)] {
        let s = Scenario::new()
            .hand(P0, &[CARRION_LOCUST])
            .graveyard(P1, std::slice::from_ref(&card))
            .graveyard(P0, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 3)
            .build();
        let own = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
        let theirs = s.find_in_graveyard(P1, &card).unwrap();
        let s = resolve_top(&cast(&s, P0, &CARRION_LOCUST, vec![], Payment::from_pool()));
        assert!(s.has_keyword(bf(&s, P0, &CARRION_LOCUST), Keyword::Flying));
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(own)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "your own graveyard isn't an opponent's"
        );
        let s = settle(&choose_targets(&s, P0, vec![obj(theirs)]));
        assert!(s.find_in_graveyard(P1, &card).is_none());
        assert_eq!(s.exile.len(), 1);
        assert_eq!(s.player(P1).life, life);
        assert_eq!(s.player(P0).life, 20);
    }
}

// ----- Disciples of Gix -----------------------------------------------------------

/// Up to three artifact cards from the library into the graveyard.
#[test]
fn disciples_of_gix_searches_up_to_three_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[DISCIPLES_OF_GIX])
        .library(
            P0,
            &[
                MIND_STONE,
                FOREST,
                SOL_RING,
                ORNITHOPTER,
                STONE_GOLEM,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISCIPLES_OF_GIX,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let pick = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    let forest = pick(&FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only artifact cards"
    );
    let four = vec![
        pick(&MIND_STONE),
        pick(&SOL_RING),
        pick(&ORNITHOPTER),
        pick(&STONE_GOLEM),
    ];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: four.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "at most three"
    );
    let s = choose(&s, P0, four[..3].to_vec());
    for card in [&MIND_STONE, &SOL_RING, &ORNITHOPTER] {
        assert!(s.find_in_graveyard(P0, card).is_some());
    }
    assert!(find_in_library(&s, P0, &STONE_GOLEM).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.pending.is_none());
}

// ----- Gixian Infiltrator ---------------------------------------------------------

/// Sacrificing another permanent you control (here a noncreature artifact)
/// adds a counter; an opponent's sacrifice doesn't.
#[test]
fn gixian_infiltrator_grows_when_you_sacrifice_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GIXIAN_INFILTRATOR, MIND_STONE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[POWERSTONE_FRACTURE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let infiltrator = bf(&s, P0, &GIXIAN_INFILTRATOR);
    let stone = bf(&s, P0, &MIND_STONE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &POWERSTONE_FRACTURE,
        vec![obj(giant)],
        sacrificing(&[stone]),
    ));
    assert_eq!(plus_counters(&s, infiltrator), 1);
    // Sacrificing itself isn't "another".
    let s = Scenario::new()
        .battlefield(P0, &[GIXIAN_INFILTRATOR])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[POWERSTONE_FRACTURE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let infiltrator = bf(&s, P0, &GIXIAN_INFILTRATOR);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &POWERSTONE_FRACTURE,
        vec![obj(giant)],
        sacrificing(&[infiltrator]),
    ));
    assert!(s.find_in_graveyard(P0, &GIXIAN_INFILTRATOR).is_some());
    // An opponent's sacrifice (Gix's Command) doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[GIXIAN_INFILTRATOR])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GIXS_COMMAND])
        .mana(P0, ManaType::Black, 5)
        .build();
    let infiltrator = bf(&s, P0, &GIXIAN_INFILTRATOR);
    let s = resolve_top(&cast_modes(&s, &GIXS_COMMAND, vec![0, 3]));
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(plus_counters(&s, infiltrator), 0);
}

// ----- Gixian Puppeteer -----------------------------------------------------------

/// The second card drawn each turn drains 2; a single draw doesn't.
#[test]
fn gixian_puppeteer_drains_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[GIXIAN_PUPPETEER, GRIZZLY_BEARS])
        .hand(P0, &[GRUESOME_REALIZATION, MOMENT_OF_DEFIANCE])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // One draw: nothing.
    let one = settle(&cast(
        &s,
        P0,
        &MOMENT_OF_DEFIANCE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(one.player(P1).life, 20);
    // Draw two with Gruesome Realization: the second draw drains, once.
    let two = settle(&cast_mode(
        &s,
        P0,
        &GRUESOME_REALIZATION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(two.player(P1).life, 18);
    assert_eq!(two.player(P0).life, 20, "lost 2, gained 2");
    // A third draw this turn doesn't.
    let three = settle(&cast(
        &two,
        P0,
        &MOMENT_OF_DEFIANCE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(three.player(P1).life, 18);
}

/// Dies: return another creature card with mana value 3 or less from your
/// graveyard to the battlefield.
#[test]
fn gixian_puppeteer_death_returns_a_cheap_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GIXIAN_PUPPETEER])
        .hand(P0, &[GO_FOR_THE_THROAT])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let puppeteer = bf(&s, P0, &GIXIAN_PUPPETEER);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_THE_THROAT,
        vec![obj(puppeteer)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let own = s.find_in_graveyard(P0, &GIXIAN_PUPPETEER).unwrap();
    for bad in [giant, swamp, own] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

// ----- Gixian Skullflayer ---------------------------------------------------------

/// Upkeep: a counter only with three or more creature cards in the graveyard.
#[test]
fn gixian_skullflayer_grows_with_three_creature_cards() {
    for (graveyard, counters) in [
        (vec![GRIZZLY_BEARS, HILL_GIANT, SWAMP], 0),
        (vec![GRIZZLY_BEARS, HILL_GIANT, AIR_ELEMENTAL], 1),
    ] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[GIXIAN_SKULLFLAYER])
            .graveyard(P0, &graveyard)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let skullflayer = bf(&s, P0, &GIXIAN_SKULLFLAYER);
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
        let s = settle(&s);
        assert_eq!(plus_counters(&s, skullflayer), counters);
    }
}

// ----- Gnawing Vermin -------------------------------------------------------------

/// Enters: target player mills two. Dies: target creature you don't control
/// gets -1/-1 until end of turn.
#[test]
fn gnawing_vermin_mills_and_shrinks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GNAWING_VERMIN, GO_FOR_THE_THROAT])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &GNAWING_VERMIN, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    let vermin = bf(&s, P0, &GNAWING_VERMIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_THE_THROAT,
        vec![obj(vermin)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control isn't a legal target"
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert_eq!(s.power(theirs), Some(1));
    assert_eq!(s.power(mine), Some(2));
}

// ----- Gurgling Anointer ----------------------------------------------------------

/// Second draw each turn: a +1/+1 counter; one draw isn't enough.
#[test]
fn gurgling_anointer_grows_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[GURGLING_ANOINTER, GRIZZLY_BEARS])
        .hand(P0, &[GRUESOME_REALIZATION, MOMENT_OF_DEFIANCE])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Black, 6)
        .build();
    let anointer = bf(&s, P0, &GURGLING_ANOINTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(anointer, Keyword::Flying));
    let one = settle(&cast(
        &s,
        P0,
        &MOMENT_OF_DEFIANCE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&one, anointer), 0);
    let two = settle(&cast_mode(
        &s,
        P0,
        &GRUESOME_REALIZATION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(plus_counters(&two, anointer), 1);
}

/// Dies: return another creature card with mana value at most its power (as
/// it last existed) from your graveyard to the battlefield.
#[test]
fn gurgling_anointer_death_returns_by_its_power() {
    // Power 1: only the mana value 1 creature qualifies.
    let s = Scenario::new()
        .battlefield(P0, &[GURGLING_ANOINTER])
        .hand(P0, &[GO_FOR_THE_THROAT])
        .graveyard(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 2)
        .build();
    let anointer = bf(&s, P0, &GURGLING_ANOINTER);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_THE_THROAT,
        vec![obj(anointer)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(elves)]));
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    // With a counter (power 2) the Bears qualify, a mana value 4 creature doesn't.
    let s = Scenario::new()
        .battlefield(P0, &[GURGLING_ANOINTER])
        .counters(P0, &GURGLING_ANOINTER, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[GO_FOR_THE_THROAT])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let anointer = bf(&s, P0, &GURGLING_ANOINTER);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_THE_THROAT,
        vec![obj(anointer)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Kill-Zone Acrobat ----------------------------------------------------------

/// Attacking: sacrifice another creature or artifact for flying until end of
/// turn; declining gives nothing.
#[test]
fn kill_zone_acrobat_sacrifices_for_flying() {
    for (fodder, sacrifice) in [
        (MIND_STONE, true),
        (GRIZZLY_BEARS, true),
        (MIND_STONE, false),
    ] {
        let s = attack_position()
            .battlefield(P0, &[KILL_ZONE_ACROBAT, fodder.clone(), FOREST])
            .build();
        let acrobat = bf(&s, P0, &KILL_ZONE_ACROBAT);
        let fodder_id = bf(&s, P0, &fodder);
        let forest = bf(&s, P0, &FOREST);
        assert!(!s.has_keyword(acrobat, Keyword::Flying));
        let s = attack(&s, P0, &[acrobat], P1);
        let s = resolve_top(&s);
        if sacrifice {
            assert!(
                apply(
                    &s,
                    GameAction::ChooseObjects {
                        player: P0,
                        objects: vec![forest]
                    },
                    &ApplyFlags::NONE
                )
                .is_err(),
                "a land isn't a creature or artifact"
            );
        }
        let s = choose(&s, P0, if sacrifice { vec![fodder_id] } else { vec![] });
        assert_eq!(s.has_keyword(acrobat, Keyword::Flying), sacrifice);
        assert_eq!(s.find_on_battlefield(P0, &fodder).is_none(), sacrifice);
    }
}

// ----- Misery's Shadow ------------------------------------------------------------

/// Opponents' creatures that would die are exiled instead; yours aren't;
/// {1}: +1/+1 until end of turn.
#[test]
fn miserys_shadow_exiles_opposing_creatures_that_die() {
    let s = Scenario::new()
        .battlefield(P0, &[MISERYS_SHADOW, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GO_FOR_THE_THROAT, GO_FOR_THE_THROAT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let shadow = bf(&s, P0, &MISERYS_SHADOW);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_THE_THROAT,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Hill Giant")
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_THE_THROAT,
        vec![obj(mine)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // The pump.
    let index = ability_index(&s, shadow, "+1/+1");
    let s = Scenario::new()
        .battlefield(P0, &[MISERYS_SHADOW])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shadow = bf(&s, P0, &MISERYS_SHADOW);
    let s = resolve_top(&activate(&s, P0, shadow, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(shadow), Some(3));
    let s = resolve_top(&activate(&s, P0, shadow, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(shadow), Some(4));
}

/// Without Misery's Shadow on your side, an opponent's Shadow doesn't exile
/// its own controller's creatures.
#[test]
fn miserys_shadow_only_affects_the_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[MISERYS_SHADOW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GO_FOR_THE_THROAT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let shadow = bf(&s, P1, &MISERYS_SHADOW);
    // P1's Shadow exiles P0's creature (an opponent of its controller).
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_THE_THROAT,
        vec![obj(mine)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.object(shadow).is_some());
}

// ----- Ravenous Gigamole ----------------------------------------------------------

/// Mill three; a creature card may go to hand, otherwise a +1/+1 counter.
#[test]
fn ravenous_gigamole_takes_a_creature_or_grows() {
    let build = |library: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[RAVENOUS_GIGAMOLE])
            .library(P0, library)
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let milled = [GRIZZLY_BEARS, FOREST, HILL_GIANT, ISLAND];
    // Take the Bears.
    let s = build(&milled);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_GIGAMOLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(plus_counters(&s, bf(&s, P0, &RAVENOUS_GIGAMOLE)), 0);
    // Decline: a counter.
    let s = build(&milled);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_GIGAMOLE,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![]);
    assert_eq!(plus_counters(&s, bf(&s, P0, &RAVENOUS_GIGAMOLE)), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    // No creature among them (the fourth card isn't milled): a counter.
    let s = build(&[FOREST, ISLAND, SWAMP, GRIZZLY_BEARS]);
    let s = settle(&cast(
        &s,
        P0,
        &RAVENOUS_GIGAMOLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(plus_counters(&s, bf(&s, P0, &RAVENOUS_GIGAMOLE)), 1);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Ravenous Gigamole with Rest in Peace out (ruling; rule 701.17c): the
/// milled cards were exiled instead; a creature card among them may still
/// be put into your hand.
#[test]
fn ravenous_gigamole_finds_milled_cards_in_exile() {
    let s = Scenario::new()
        .hand(P0, &[RAVENOUS_GIGAMOLE])
        .battlefield(P0, &[REST_IN_PEACE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_GIGAMOLE,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.player(P0).graveyard.is_empty(), "exiled instead");
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(plus_counters(&s, bf(&s, P0, &RAVENOUS_GIGAMOLE)), 0);
}

// ----- Thran Vigil ----------------------------------------------------------------

/// Artifact and/or creature cards leaving your graveyard during your turn:
/// one counter on a creature you control, once for several cards.
#[test]
fn thran_vigil_counts_cards_leaving_your_graveyard_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[THRAN_VIGIL, GRIZZLY_BEARS])
        .hand(P0, &[EMERGENCY_WELD, GIXS_COMMAND])
        .graveyard(P0, &[MIND_STONE, AIR_ELEMENTAL, SHIVAN_DRAGON])
        .mana(P0, ManaType::Black, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let stone = s.find_in_graveyard(P0, &MIND_STONE).unwrap();
    // An artifact card.
    let one = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_WELD,
        vec![obj(stone)],
        Payment::from_pool(),
    ));
    let one = settle(&if one.pending.is_some() {
        choose_targets(&one, P0, vec![obj(bears)])
    } else {
        one
    });
    assert_eq!(plus_counters(&one, bears), 1);
    // Two creature cards at once: a single trigger.
    let two = cast_modes(&s, &GIXS_COMMAND, vec![2, 3]);
    let two = resolve_top(&two);
    let air = two.find_in_graveyard(P0, &AIR_ELEMENTAL).unwrap();
    let dragon = two.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let two = choose(&two, P0, vec![air, dragon]);
    let two = if matches!(two.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&two, P0, vec![obj(bears)])
    } else {
        two
    };
    let two = settle(&two);
    assert_eq!(plus_counters(&two, bears), 1);
}

/// Not during an opponent's turn.
#[test]
fn thran_vigil_ignores_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THRAN_VIGIL, GRIZZLY_BEARS])
        .hand(P1, &[DREAMS_OF_STEEL_AND_OIL])
        .graveyard(P0, &[AIR_ELEMENTAL])
        .mana(P1, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P1,
        &DREAMS_OF_STEEL_AND_OIL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let air = s.find_in_graveyard(P0, &AIR_ELEMENTAL).unwrap();
    let s = choose(&s, P1, vec![air]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &AIR_ELEMENTAL).is_none());
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(plus_counters(&s, bears), 0);
}

// ----- Thraxodemon ----------------------------------------------------------------

/// {3}, {T}, sacrifice another creature or artifact: draw a card.
#[test]
fn thraxodemon_sacrifices_another_creature_or_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[THRAXODEMON, GRIZZLY_BEARS, MIND_STONE, FOREST])
        .library(P0, &[ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let demon = bf(&s, P0, &THRAXODEMON);
    let index = ability_index(&s, demon, "Draw a card");
    let go = |fodder| activate(&s, P0, demon, index, vec![], sacrificing(&[fodder]));
    assert!(go(demon).is_err(), "another");
    assert!(go(bf(&s, P0, &FOREST)).is_err(), "a creature or artifact");
    for fodder in [GRIZZLY_BEARS, MIND_STONE] {
        let after = resolve_top(&go(bf(&s, P0, &fodder)).unwrap());
        assert_eq!(after.player(P0).hand.len(), 1);
        assert!(after.find_on_battlefield(P0, &fodder).is_none());
        assert!(after.object(demon).unwrap().tapped);
    }
}

// ----- Trench Stalker -------------------------------------------------------------

/// Deathtouch and lifelink only once you've drawn two cards this turn.
#[test]
fn trench_stalker_gains_keywords_after_two_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[TRENCH_STALKER, GRIZZLY_BEARS])
        .hand(P0, &[GRUESOME_REALIZATION, MOMENT_OF_DEFIANCE])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 6)
        .build();
    let stalker = bf(&s, P0, &TRENCH_STALKER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(stalker, Keyword::Deathtouch));
    assert!(!s.has_keyword(stalker, Keyword::Lifelink));
    let one = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_DEFIANCE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(!one.has_keyword(stalker, Keyword::Deathtouch));
    let two = resolve_top(&cast_mode(
        &s,
        P0,
        &GRUESOME_REALIZATION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(two.has_keyword(stalker, Keyword::Deathtouch));
    assert!(two.has_keyword(stalker, Keyword::Lifelink));
}
