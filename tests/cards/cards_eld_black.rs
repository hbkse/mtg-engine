//! Behaviour tests for the black Throne of Eldraine (ELD) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------
// helpers

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Casts `card` from P0's hand with the pool and settles the stack.
fn cast_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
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

// ---------------------------------------------------------------------------
// Ayara, First of Locthwain

/// "Whenever Ayara or another black creature you control enters, each
/// opponent loses 1 life and you gain 1 life." Another black creature
/// triggers it, Ayara herself too; a green creature or an opponent's black
/// creature doesn't.
#[test]
fn ayara_drains_when_a_black_creature_you_control_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[AYARA_FIRST_OF_LOCTHWAIN])
        .hand(P0, &[EYE_COLLECTOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settle(&s, &EYE_COLLECTOR, vec![]);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    let s = cast_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(s.player(P1).life, 19, "a green creature doesn't trigger it");
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn ayara_drains_when_she_enters_herself() {
    let s = Scenario::new()
        .hand(P0, &[AYARA_FIRST_OF_LOCTHWAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_settle(&s, &AYARA_FIRST_OF_LOCTHWAIN, vec![]);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn ayara_ignores_an_opponents_black_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AYARA_FIRST_OF_LOCTHWAIN])
        .hand(P1, &[EYE_COLLECTOR])
        .mana(P1, ManaType::Black, 1)
        .build();
    let s = settle(&cast(&s, P1, &EYE_COLLECTOR, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// "{T}, Sacrifice another black creature: Draw a card." A green creature
/// and Ayara herself can't be sacrificed.
#[test]
fn ayara_sacrifices_another_black_creature_to_draw() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[AYARA_FIRST_OF_LOCTHWAIN, EYE_COLLECTOR, GRIZZLY_BEARS],
        )
        .unknown_library(P0, 3)
        .build();
    let ayara = s
        .find_on_battlefield(P0, &AYARA_FIRST_OF_LOCTHWAIN)
        .unwrap();
    let eye = s.find_on_battlefield(P0, &EYE_COLLECTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, ayara, "Draw a card");
    for bad in [bears, ayara] {
        assert!(
            activate(&s, P0, ayara, index, vec![], sac_payment(&[bad])).is_err(),
            "{bad:?} can't be sacrificed"
        );
    }
    let s = activate(&s, P0, ayara, index, vec![], sac_payment(&[eye])).unwrap();
    let s = settle(&s);
    assert!(s.object(eye).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ---------------------------------------------------------------------------
// Barrow Witches

/// "When this creature enters, return target Knight card from your
/// graveyard to your hand." Only a Knight card in your graveyard.
#[test]
fn barrow_witches_returns_a_knight_card() {
    let s = Scenario::new()
        .hand(P0, &[BARROW_WITCHES])
        .graveyard(P0, &[LOST_LEGION, GRIZZLY_BEARS])
        .graveyard(P1, &[BLACKLANCE_PARAGON])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let legion = s.find_in_graveyard(P0, &LOST_LEGION).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &BLACKLANCE_PARAGON).unwrap();
    let s = resolve_top(&cast(&s, P0, &BARROW_WITCHES, vec![], Payment::from_pool()));
    for bad in [bears, theirs] {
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
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(legion)]));
    assert!(s.find_in_hand(P0, &LOST_LEGION).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Belle of the Brawl

/// "Whenever this creature attacks, other Knights you control get +1/+0
/// until end of turn." Another Knight gets it, a non-Knight and Belle
/// herself don't.
#[test]
fn belle_of_the_brawl_pumps_other_knights() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BELLE_OF_THE_BRAWL, LOST_LEGION, GRIZZLY_BEARS])
        .battlefield(P1, &[BLACKLANCE_PARAGON])
        .build();
    let belle = s.find_on_battlefield(P0, &BELLE_OF_THE_BRAWL).unwrap();
    let legion = s.find_on_battlefield(P0, &LOST_LEGION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BLACKLANCE_PARAGON).unwrap();
    let s = attack(&s, P0, &[belle], P1);
    let s = settle(&s);
    assert_eq!(s.power(legion), Some(3));
    assert_eq!(s.power(belle), Some(3));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(3));
    assert!(s.has_keyword(belle, Keyword::Menace));
}

// ---------------------------------------------------------------------------
// Blacklance Paragon

/// "Flash. When this creature enters, target Knight gains deathtouch and
/// lifelink until end of turn." It can target itself; a non-Knight is
/// refused; the keywords end at end of turn.
#[test]
fn blacklance_paragon_gives_a_knight_deathtouch_and_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[BLACKLANCE_PARAGON])
        .battlefield(P0, &[LOST_LEGION, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let legion = s.find_on_battlefield(P0, &LOST_LEGION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLACKLANCE_PARAGON,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(legion)]));
    assert!(s.has_keyword(legion, Keyword::Deathtouch));
    assert!(s.has_keyword(legion, Keyword::Lifelink));
    assert!(!s.has_keyword(bears, Keyword::Deathtouch));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Upkeep);
    assert!(!s.has_keyword(legion, Keyword::Deathtouch));
}

// ---------------------------------------------------------------------------
// Bog Naughty

/// "{2}{B}, Sacrifice a Food: Target creature gets -3/-3 until end of
/// turn." Without a Food it can't be activated.
#[test]
fn bog_naughty_sacrifices_a_food_for_minus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_NAUGHTY])
        .permanent(P0, food())
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let naughty = s.find_on_battlefield(P0, &BOG_NAUGHTY).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let food_id = s
        .permanents()
        .find(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .unwrap();
    let index = ability_index(&s, naughty, "Sacrifice a Food");
    assert!(
        activate(
            &s,
            P0,
            naughty,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "the Food must be named"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            naughty,
            index,
            vec![Target::Object(angel)],
            sac_payment(&[food_id]),
        )
        .unwrap(),
    );
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(1));
    assert!(s.object(food_id).is_none());
}

// ---------------------------------------------------------------------------
// Cauldron Familiar

/// "When this creature enters, each opponent loses 1 life and you gain 1
/// life."
#[test]
fn cauldron_familiar_drains_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[CAULDRON_FAMILIAR])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast_settle(&s, &CAULDRON_FAMILIAR, vec![]);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// "Sacrifice a Food: Return this card from your graveyard to the
/// battlefield." It enters, so its drain triggers again; with no Food the
/// ability can't be paid.
#[test]
fn cauldron_familiar_returns_from_the_graveyard_by_sacrificing_a_food() {
    let s = Scenario::new()
        .graveyard(P0, &[CAULDRON_FAMILIAR])
        .permanent(P0, food())
        .build();
    let familiar = s.find_in_graveyard(P0, &CAULDRON_FAMILIAR).unwrap();
    let food_id = s
        .permanents()
        .find(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .unwrap();
    let index = ability_index(&s, familiar, "Return this card");
    assert!(activate(&s, P0, familiar, index, vec![], Payment::default()).is_err());
    let s = settle(&activate(&s, P0, familiar, index, vec![], sac_payment(&[food_id])).unwrap());
    assert!(s.find_on_battlefield(P0, &CAULDRON_FAMILIAR).is_some());
    assert!(s.find_in_graveyard(P0, &CAULDRON_FAMILIAR).is_none());
    assert!(s.object(food_id).is_none());
    assert_eq!(s.player(P1).life, 19);
}

// ---------------------------------------------------------------------------
// The Cauldron of Eternity

/// "This spell costs {2} less to cast for each creature card in your
/// graveyard." Three creature cards: {4}{B}{B}. A creature card in the
/// opponent's graveyard and a noncreature card in yours don't count.
#[test]
fn the_cauldron_of_eternity_costs_less_per_creature_card() {
    let build = |creatures: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[THE_CAULDRON_OF_ETERNITY])
            .graveyard(P0, creatures)
            .graveyard(P0, &[ISLAND])
            .graveyard(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let three = build(&[GRIZZLY_BEARS, SAVANNAH_LIONS, SERRA_ANGEL]);
    let s = cast_settle(&three, &THE_CAULDRON_OF_ETERNITY, vec![]);
    assert!(
        s.find_on_battlefield(P0, &THE_CAULDRON_OF_ETERNITY)
            .is_some()
    );
    let two = build(&[GRIZZLY_BEARS, SAVANNAH_LIONS]);
    assert!(
        try_cast(
            &two,
            P0,
            &THE_CAULDRON_OF_ETERNITY,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "Whenever a creature you control dies, put it on the bottom of its
/// owner's library." Only your creatures.
#[test]
fn the_cauldron_of_eternity_bottoms_your_dying_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CAULDRON_OF_ETERNITY, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[BAKE_INTO_A_PIE, BAKE_INTO_A_PIE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_settle(&s, &BAKE_INTO_A_PIE, vec![Target::Object(lions)]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let s = cast_settle(&s, &BAKE_INTO_A_PIE, vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Grizzly Bears");
}

/// "{2}{B}, {T}, Pay 2 life: Return target creature card from your
/// graveyard to the battlefield. Activate only as a sorcery."
#[test]
fn the_cauldron_of_eternity_reanimates_for_two_life() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CAULDRON_OF_ETERNITY])
        .graveyard(P0, &[GRIZZLY_BEARS, ISLAND])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cauldron = s
        .find_on_battlefield(P0, &THE_CAULDRON_OF_ETERNITY)
        .unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, cauldron, "Return target creature card");
    for bad in [island, lions] {
        assert!(
            activate(
                &s,
                P0,
                cauldron,
                index,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = settle(
        &activate(
            &s,
            P0,
            cauldron,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 18);
}

// ---------------------------------------------------------------------------
// Cauldron's Gift

/// "Adamant — If at least three black mana was spent to cast this spell,
/// mill four cards. You may choose a creature card in your graveyard. If
/// you do, return it to the battlefield with an additional +1/+1 counter on
/// it." With five black mana: mills four.
#[test]
fn cauldrons_gift_adamant_mills_and_reanimates_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[CAULDRONS_GIFT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &CAULDRONS_GIFT, vec![]);
    assert_eq!(s.player(P0).library.len(), 6);
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus_counters(&s, back), 1);
    assert_eq!(s.power(back), Some(3));
}

/// Without three black mana nothing is milled; the creature may be
/// declined.
#[test]
fn cauldrons_gift_without_adamant_does_not_mill_and_may_decline() {
    let s = Scenario::new()
        .hand(P0, &[CAULDRONS_GIFT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_settle(&s, &CAULDRONS_GIFT, vec![]);
    assert_eq!(s.player(P0).library.len(), 10);
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Clackbridge Troll

/// "When this creature enters, target opponent creates three 0/1 white Goat
/// creature tokens."
#[test]
fn clackbridge_troll_gives_the_opponent_three_goats() {
    let s = Scenario::new()
        .hand(P0, &[CLACKBRIDGE_TROLL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLACKBRIDGE_TROLL,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(count_named(&s, P1, "Goat Token"), 3);
    assert_eq!(count_named(&s, P0, "Goat Token"), 0);
}

fn troll_at_combat(opponent_turn: bool) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P0, &[CLACKBRIDGE_TROLL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::PrecombatMain);
    if opponent_turn {
        sc = sc.active_player(P1);
    }
    let s = sc.build();
    advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.priority.is_some() || s.pending.is_some())
    })
}

/// "At the beginning of combat on your turn, any opponent may sacrifice a
/// creature of their choice. If a player does, tap this creature, you gain
/// 3 life, and you draw a card."
#[test]
fn clackbridge_troll_taps_and_pays_off_when_a_creature_is_sacrificed() {
    let s = troll_at_combat(false);
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&choose(&s, P1, vec![bears]));
    let troll = s.find_on_battlefield(P0, &CLACKBRIDGE_TROLL).unwrap();
    assert!(s.object(troll).unwrap().tapped);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn clackbridge_troll_does_nothing_when_the_sacrifice_is_declined() {
    let s = troll_at_combat(false);
    let s = resolve_top(&s);
    let s = settle(&choose(&s, P1, vec![]));
    let troll = s.find_on_battlefield(P0, &CLACKBRIDGE_TROLL).unwrap();
    assert!(!s.object(troll).unwrap().tapped);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.player(P0).hand.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn clackbridge_troll_does_not_trigger_on_the_opponents_turn() {
    let s = troll_at_combat(true);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

// ---------------------------------------------------------------------------
// Eye Collector

/// "Flying. Whenever this creature deals combat damage to a player, each
/// player mills a card."
#[test]
fn eye_collector_mills_each_player_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_COLLECTOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let eye = s.find_on_battlefield(P0, &EYE_COLLECTOR).unwrap();
    let s = hit_unblocked(&s, eye);
    let s = settle(&s);
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P1).library.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn eye_collector_does_not_mill_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EYE_COLLECTOR])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let eye = s.find_on_battlefield(P0, &EYE_COLLECTOR).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[eye], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, eye);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P1).library.len(), 5);
}

// ---------------------------------------------------------------------------
// Festive Funeral

/// "Target creature gets -X/-X until end of turn, where X is the number of
/// cards in your graveyard." Three cards leave a 4/4 alive; four kill it.
#[test]
fn festive_funeral_counts_your_graveyard() {
    let build = |n: usize| {
        let yard = vec![GRIZZLY_BEARS; n];
        Scenario::new()
            .hand(P0, &[FESTIVE_FUNERAL])
            .graveyard(P0, &yard)
            .graveyard(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = build(3);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_settle(&s, &FESTIVE_FUNERAL, vec![Target::Object(angel)]);
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(1));
    let s = build(4);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_settle(&s, &FESTIVE_FUNERAL, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

// ---------------------------------------------------------------------------
// Foreboding Fruit

/// "Target player draws two cards and loses 2 life. Adamant — If at least
/// three black mana was spent to cast this spell, create a Food token."
#[test]
fn foreboding_fruit_adamant_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[FOREBODING_FRUIT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_settle(&s, &FOREBODING_FRUIT, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

#[test]
fn foreboding_fruit_without_adamant_targets_another_player_and_makes_no_food() {
    let s = Scenario::new()
        .hand(P0, &[FOREBODING_FRUIT])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settle(&s, &FOREBODING_FRUIT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(count_named(&s, P0, "Food Token"), 0);
}

// ---------------------------------------------------------------------------
// Forever Young

/// "Put any number of target creature cards from your graveyard on top of
/// your library. Draw a card." Two creature cards go on top, then the top
/// card is drawn; a noncreature card and the opponent's card are illegal
/// targets.
#[test]
fn forever_young_puts_creature_cards_on_top_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[FOREVER_YOUNG])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, ISLAND])
        .graveyard(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    for bad in [island, angel] {
        assert!(
            try_cast(
                &s,
                P0,
                &FOREVER_YOUNG,
                vec![Target::Object(bears), Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let mut s = cast(
        &s,
        P0,
        &FOREVER_YOUNG,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    );
    s = resolve_top(&s);
    // The owner orders the two cards if asked.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards {
            cards,
            bottom: false,
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the order of the cards, got {:?}", s.pending);
    };
    assert_eq!(cards.len(), 2);
    let s = settle(&choose(&s, P0, cards));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 6);
    let drawn = s.player(P0).hand[0];
    let name = s.object(drawn).unwrap().card.name.clone();
    assert!(
        name == "Grizzly Bears" || name == "Savannah Lions",
        "{name}"
    );
    let next = s.player(P0).library[0];
    let next_name = s.object(next).unwrap().card.name.clone();
    assert!(
        next_name == "Grizzly Bears" || next_name == "Savannah Lions",
        "{next_name}"
    );
    assert_ne!(name, next_name);
}

/// With no targets it still draws a card.
#[test]
fn forever_young_with_no_targets_just_draws() {
    let s = Scenario::new()
        .hand(P0, &[FOREVER_YOUNG])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settle(&s, &FOREVER_YOUNG, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 4);
}

// ---------------------------------------------------------------------------
// Foulmire Knight // Profane Insight

#[test]
fn foulmire_knight_has_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[FOULMIRE_KNIGHT_PROFANE_INSIGHT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast_settle(&s, &FOULMIRE_KNIGHT_PROFANE_INSIGHT, vec![]);
    let knight = s
        .find_on_battlefield(P0, &FOULMIRE_KNIGHT_PROFANE_INSIGHT)
        .unwrap();
    assert!(s.has_keyword(knight, Keyword::Deathtouch));
    assert_eq!(s.power(knight), Some(1));
}

/// "You draw a card and you lose 1 life." Then the card is exiled, and the
/// creature can be cast from exile.
#[test]
fn profane_insight_draws_loses_life_and_the_knight_is_castable_from_exile() {
    let s = Scenario::new()
        .hand(P0, &[FOULMIRE_KNIGHT_PROFANE_INSIGHT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s
        .find_in_hand(P0, &FOULMIRE_KNIGHT_PROFANE_INSIGHT)
        .unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
    let on_adventure = exiled(&s, &FOULMIRE_KNIGHT_PROFANE_INSIGHT);
    let s = settle(&cast_from(&s, P0, on_adventure, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &FOULMIRE_KNIGHT_PROFANE_INSIGHT)
            .is_some()
    );
}

// ---------------------------------------------------------------------------
// Giant's Skewer

/// "Equipped creature gets +2/+1. Whenever equipped creature deals combat
/// damage to a creature, create a Food token." Blocked by a creature: a
/// Food.
#[test]
fn giants_skewer_makes_a_food_when_the_equipped_creature_damages_a_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GIANTS_SKEWER, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(3));
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, lions, bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

/// Damage to a player isn't damage to a creature.
#[test]
fn giants_skewer_makes_no_food_for_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GIANTS_SKEWER, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(count_named(&s, P0, "Food Token"), 0);
}

// ---------------------------------------------------------------------------
// Lash of Thorns

#[test]
fn lash_of_thorns_pumps_and_gives_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[LASH_OF_THORNS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &LASH_OF_THORNS, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

// ---------------------------------------------------------------------------
// Locthwain Paladin

/// "Menace. Adamant — If at least three black mana was spent to cast this
/// spell, this creature enters with a +1/+1 counter on it."
#[test]
fn locthwain_paladin_enters_with_a_counter_with_adamant() {
    let s = Scenario::new()
        .hand(P0, &[LOCTHWAIN_PALADIN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_settle(&s, &LOCTHWAIN_PALADIN, vec![]);
    let paladin = s.find_on_battlefield(P0, &LOCTHWAIN_PALADIN).unwrap();
    assert_eq!(plus_counters(&s, paladin), 1);
    assert_eq!(s.power(paladin), Some(4));
    assert!(s.has_keyword(paladin, Keyword::Menace));
}

#[test]
fn locthwain_paladin_enters_plain_without_adamant() {
    let s = Scenario::new()
        .hand(P0, &[LOCTHWAIN_PALADIN])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settle(&s, &LOCTHWAIN_PALADIN, vec![]);
    let paladin = s.find_on_battlefield(P0, &LOCTHWAIN_PALADIN).unwrap();
    assert_eq!(plus_counters(&s, paladin), 0);
    assert_eq!(s.power(paladin), Some(3));
}

// ---------------------------------------------------------------------------
// Lost Legion

/// "When this creature enters, scry 2."
#[test]
fn lost_legion_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[LOST_LEGION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(&s, P0, &LOST_LEGION, vec![], Payment::from_pool()));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        }) => {}
        other => panic!("expected a scry, got {other:?}"),
    }
    let s = keep_all(&s);
    assert!(s.find_on_battlefield(P0, &LOST_LEGION).is_some());
}

// ---------------------------------------------------------------------------
// Malevolent Noble

/// "{2}, Sacrifice an artifact or another creature: Put a +1/+1 counter on
/// this creature." An artifact, another creature; not itself, not an
/// opponent's permanent.
#[test]
fn malevolent_noble_sacrifices_an_artifact_or_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MALEVOLENT_NOBLE, HERALDIC_BANNER, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let noble = s.find_on_battlefield(P0, &MALEVOLENT_NOBLE).unwrap();
    let banner = s.find_on_battlefield(P0, &HERALDIC_BANNER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, noble, "Sacrifice an artifact");
    for bad in [noble, lions] {
        assert!(activate(&s, P0, noble, index, vec![], sac_payment(&[bad])).is_err());
    }
    let s = settle(&activate(&s, P0, noble, index, vec![], sac_payment(&[banner])).unwrap());
    assert_eq!(plus_counters(&s, noble), 1);
    assert!(s.object(banner).is_none());
    let s = settle(&activate(&s, P0, noble, index, vec![], sac_payment(&[bears])).unwrap());
    assert_eq!(plus_counters(&s, noble), 2);
    assert!(s.object(bears).is_none());
}

// ---------------------------------------------------------------------------
// Memory Theft

fn memory_theft_position() -> GameState {
    Scenario::new()
        .hand(P0, &[MEMORY_THEFT])
        .card_in_hand(P1, cards::card(&LIGHTNING_BOLT).unwrap())
        .hand(P1, &[ISLAND, GRIZZLY_BEARS])
        .on_adventure(P1, &[FOULMIRE_KNIGHT_PROFANE_INSIGHT])
        .exile(P1, &[SAVANNAH_LIONS])
        .on_adventure(P0, &[MURDEROUS_RIDER_SWIFT_END])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

/// "Target opponent reveals their hand. You choose a nonland card from it.
/// That player discards that card. You may put a card that has an Adventure
/// that player owns from exile into that player's graveyard." A land can't
/// be chosen; only that player's Adventure card qualifies.
#[test]
fn memory_theft_discards_a_nonland_card_and_buries_an_adventure_card() {
    let s = memory_theft_position();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let knight = exiled(&s, &FOULMIRE_KNIGHT_PROFANE_INSIGHT);
    let lions = exiled(&s, &SAVANNAH_LIONS);
    let rider = exiled(&s, &MURDEROUS_RIDER_SWIFT_END);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORY_THEFT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land can't be chosen"
    );
    let s = choose(&s, P0, vec![bears]);
    for bad in [lions, rider] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose(&s, P0, vec![knight]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P1, &FOULMIRE_KNIGHT_PROFANE_INSIGHT)
            .is_some()
    );
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
}

/// The exile step is optional.
#[test]
fn memory_theft_may_leave_the_adventure_card_in_exile() {
    let s = memory_theft_position();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORY_THEFT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P1, &FOULMIRE_KNIGHT_PROFANE_INSIGHT)
            .is_none()
    );
}

// ---------------------------------------------------------------------------
// Murderous Rider // Swift End

/// "Swift End: Destroy target creature or planeswalker. You lose 2 life."
/// A noncreature artifact is an illegal target; the Rider can then be cast
/// from exile.
#[test]
fn swift_end_destroys_a_creature_and_costs_two_life() {
    let s = Scenario::new()
        .hand(P0, &[MURDEROUS_RIDER_SWIFT_END])
        .battlefield(P1, &[SERRA_ANGEL, HERALDIC_BANNER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let banner = s.find_on_battlefield(P1, &HERALDIC_BANNER).unwrap();
    let card = s.find_in_hand(P0, &MURDEROUS_RIDER_SWIFT_END).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(banner)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).life, 18);
    let on_adventure = exiled(&s, &MURDEROUS_RIDER_SWIFT_END);
    let s = settle(&cast_from(&s, P0, on_adventure, vec![], Payment::from_pool()).unwrap());
    let rider = s
        .find_on_battlefield(P0, &MURDEROUS_RIDER_SWIFT_END)
        .unwrap();
    assert!(s.has_keyword(rider, Keyword::Lifelink));
}

/// "When this creature dies, put it on the bottom of its owner's library."
#[test]
fn murderous_rider_goes_to_the_bottom_of_the_library_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MURDEROUS_RIDER_SWIFT_END])
        .hand(P0, &[BAKE_INTO_A_PIE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let rider = s
        .find_on_battlefield(P0, &MURDEROUS_RIDER_SWIFT_END)
        .unwrap();
    let s = cast_settle(&s, &BAKE_INTO_A_PIE, vec![Target::Object(rider)]);
    assert!(
        s.find_in_graveyard(P0, &MURDEROUS_RIDER_SWIFT_END)
            .is_none()
    );
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Murderous Rider");
}

// ---------------------------------------------------------------------------
// Oathsworn Knight

/// "Enters with four +1/+1 counters. If damage would be dealt to this
/// creature while it has a +1/+1 counter on it, prevent that damage and
/// remove a +1/+1 counter from it."
#[test]
fn oathsworn_knight_enters_with_four_counters_and_trades_counters_for_damage() {
    let s = Scenario::new()
        .hand(P0, &[OATHSWORN_KNIGHT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_settle(&s, &OATHSWORN_KNIGHT, vec![]);
    let knight = s.find_on_battlefield(P0, &OATHSWORN_KNIGHT).unwrap();
    assert_eq!(plus_counters(&s, knight), 4);
    assert_eq!(s.power(knight), Some(4));
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(knight)]);
    assert_eq!(plus_counters(&s, knight), 3);
    assert_eq!(s.object(knight).unwrap().damage, 0);
    assert_eq!(s.toughness(knight), Some(3));
}

/// "This creature attacks each combat if able."
#[test]
fn oathsworn_knight_must_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OATHSWORN_KNIGHT])
        .counters(P0, &OATHSWORN_KNIGHT, CounterKind::PlusOnePlusOne, 4)
        .build();
    let knight = s.find_on_battlefield(P0, &OATHSWORN_KNIGHT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[knight], P1);
    assert!(s.object(knight).unwrap().attacking.is_some());
}

// ---------------------------------------------------------------------------
// Order of Midnight // Alter Fate

/// "Flying. This creature can't block."
#[test]
fn order_of_midnight_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORDER_OF_MIDNIGHT_ALTER_FATE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let order = s
        .find_on_battlefield(P0, &ORDER_OF_MIDNIGHT_ALTER_FATE)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(order, Keyword::Flying));
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: order,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// "Alter Fate: Return target creature card from your graveyard to your
/// hand." Then the creature can be cast from exile.
#[test]
fn alter_fate_returns_a_creature_card_and_the_knight_is_castable_later() {
    let s = Scenario::new()
        .hand(P0, &[ORDER_OF_MIDNIGHT_ALTER_FATE])
        .graveyard(P0, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let card = s.find_in_hand(P0, &ORDER_OF_MIDNIGHT_ALTER_FATE).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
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
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let on_adventure = exiled(&s, &ORDER_OF_MIDNIGHT_ALTER_FATE);
    let s = settle(&cast_from(&s, P0, on_adventure, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &ORDER_OF_MIDNIGHT_ALTER_FATE)
            .is_some()
    );
}

// ---------------------------------------------------------------------------
// Piper of the Swarm

fn rat() -> CardDefinition {
    cards::token(&cards::token_ids::RAT_1_1_BLACK).unwrap()
}

/// "Rats you control have menace. {1}{B}, {T}: Create a 1/1 black Rat
/// creature token."
#[test]
fn piper_of_the_swarm_makes_rats_and_gives_your_rats_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[PIPER_OF_THE_SWARM, GRIZZLY_BEARS])
        .permanent(P1, rat())
        .mana(P0, ManaType::Black, 2)
        .build();
    let piper = s.find_on_battlefield(P0, &PIPER_OF_THE_SWARM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Rat Token")
        .map(|o| o.id)
        .unwrap();
    let index = ability_index(&s, piper, "Create a 1/1");
    let s = settle(&activate(&s, P0, piper, index, vec![], Payment::from_pool()).unwrap());
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Rat Token")
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(mine, Keyword::Menace));
    assert!(!s.has_keyword(theirs, Keyword::Menace));
    assert!(!s.has_keyword(bears, Keyword::Menace));
}

/// "{2}{B}{B}, {T}, Sacrifice three Rats: Gain control of target creature."
/// Two Rats aren't enough.
#[test]
fn piper_of_the_swarm_steals_a_creature_for_three_rats() {
    let s = Scenario::new()
        .battlefield(P0, &[PIPER_OF_THE_SWARM])
        .permanent(P0, rat())
        .permanent(P0, rat())
        .permanent(P0, rat())
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let piper = s.find_on_battlefield(P0, &PIPER_OF_THE_SWARM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let rats: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Rat Token")
        .map(|o| o.id)
        .collect();
    let index = ability_index(&s, piper, "Gain control");
    assert!(
        activate(
            &s,
            P0,
            piper,
            index,
            vec![Target::Object(angel)],
            sac_payment(&rats[..2])
        )
        .is_err()
    );
    // Rules 118.3 / 602.2b: one Rat named three times pays only once.
    assert!(
        activate(
            &s,
            P0,
            piper,
            index,
            vec![Target::Object(angel)],
            sac_payment(&[rats[0], rats[0], rats[0]])
        )
        .is_err(),
        "the same Rat three times"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            piper,
            index,
            vec![Target::Object(angel)],
            sac_payment(&rats),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(rats.iter().all(|r| s.object(*r).is_none()));
}

// ---------------------------------------------------------------------------
// Rankle, Master of Pranks

fn rankle_hit(s: &GameState) -> GameState {
    let rankle = s.find_on_battlefield(P0, &RANKLE_MASTER_OF_PRANKS).unwrap();
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[rankle], P1);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && !matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "{:?}",
        s.pending
    );
    s
}

fn rankle_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[RANKLE_MASTER_OF_PRANKS, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

/// All three modes: each player discards, loses 1 and draws, and
/// sacrifices a creature.
#[test]
fn rankle_all_three_modes() {
    let s = rankle_hit(&rankle_position());
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 2);
    // Done choosing (every mode is taken, so it may not ask).
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 3)
    } else {
        s
    };
    let s = resolve_top(&s);
    // P0's only choice is which creature to give up; P1 has just the Lions.
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&choose(&s, P0, vec![bears]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
    assert!(s.find_in_hand(P1, &ISLAND).is_none());
    // 3 damage from Rankle plus 1 life each, and a card each.
    assert_eq!(s.player(P1).life, 20 - 3 - 1);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(
        s.find_on_battlefield(P0, &RANKLE_MASTER_OF_PRANKS)
            .is_some()
    );
}

/// Any number: choosing only the second mode.
#[test]
fn rankle_may_choose_just_one_mode() {
    let s = rankle_hit(&rankle_position());
    let s = option(&s, P0, 1);
    // Done choosing: the option after the last mode, if asked.
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 3)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).life, 20 - 3 - 1);
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Reaper of Night // Harvest Fear

fn reaper_attack(opponent_hand: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[REAPER_OF_NIGHT_HARVEST_FEAR])
        .unknown_hand(P1, opponent_hand)
        .build();
    let reaper = s
        .find_on_battlefield(P0, &REAPER_OF_NIGHT_HARVEST_FEAR)
        .unwrap();
    let s = settle(&attack(&s, P0, &[reaper], P1));
    (s, reaper)
}

/// "Whenever this creature attacks, if defending player has two or fewer
/// cards in hand, it gains flying until end of turn."
#[test]
fn reaper_of_night_flies_against_a_small_hand_only() {
    let (s, reaper) = reaper_attack(2);
    assert!(s.has_keyword(reaper, Keyword::Flying));
    let (s, reaper) = reaper_attack(3);
    assert!(!s.has_keyword(reaper, Keyword::Flying));
}

/// "Harvest Fear: Target opponent discards two cards."
#[test]
fn harvest_fear_makes_the_opponent_discard_two() {
    let s = Scenario::new()
        .hand(P0, &[REAPER_OF_NIGHT_HARVEST_FEAR])
        .unknown_hand(P1, 2)
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_hand(P0, &REAPER_OF_NIGHT_HARVEST_FEAR).unwrap();
    assert!(cast_adventure(&s, P0, card, vec![Target::Player(P0)], Payment::from_pool()).is_err());
    let s = settle(
        &cast_adventure(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

// ---------------------------------------------------------------------------
// Revenge of Ravens

/// "Whenever a creature attacks you or a planeswalker you control, that
/// creature's controller loses 1 life and you gain 1 life." Not when you
/// attack.
#[test]
fn revenge_of_ravens_punishes_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[REVENGE_OF_RAVENS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&attack(&s, P1, &[bears, lions], P0));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn revenge_of_ravens_ignores_your_own_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[REVENGE_OF_RAVENS, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&attack(&s, P0, &[bears], P1));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

// ---------------------------------------------------------------------------
// Smitten Swordmaster // Curry Favor

/// "Curry Favor: You gain X life and each opponent loses X life, where X is
/// the number of Knights you control."
#[test]
fn curry_favor_counts_knights() {
    let s = Scenario::new()
        .hand(P0, &[SMITTEN_SWORDMASTER_CURRY_FAVOR])
        .battlefield(P0, &[LOST_LEGION, BELLE_OF_THE_BRAWL, GRIZZLY_BEARS])
        .battlefield(P1, &[BLACKLANCE_PARAGON])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s
        .find_in_hand(P0, &SMITTEN_SWORDMASTER_CURRY_FAVOR)
        .unwrap();
    let s = settle(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn smitten_swordmaster_has_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[SMITTEN_SWORDMASTER_CURRY_FAVOR])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast_settle(&s, &SMITTEN_SWORDMASTER_CURRY_FAVOR, vec![]);
    let smitten = s
        .find_on_battlefield(P0, &SMITTEN_SWORDMASTER_CURRY_FAVOR)
        .unwrap();
    assert!(s.has_keyword(smitten, Keyword::Lifelink));
}

// ---------------------------------------------------------------------------
// Specter's Shriek

fn shriek_position() -> GameState {
    Scenario::new()
        .hand(P0, &[SPECTERS_SHRIEK, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P1, &[ISLAND, SERRA_ANGEL, EYE_COLLECTOR])
        .mana(P0, ManaType::Black, 1)
        .build()
}

/// A nonblack card exiled: you exile a card from your hand too. A land
/// can't be chosen.
#[test]
fn specters_shriek_exiles_a_nonblack_card_and_one_of_yours() {
    let s = shriek_position();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTERS_SHRIEK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![angel]);
    let s = settle(&choose(&s, P0, vec![bears]));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.exile.len(), 2);
}

/// A black card exiled: nothing more. Choosing none: nothing at all.
#[test]
fn specters_shriek_black_card_costs_you_nothing() {
    let s = shriek_position();
    let eye = s.find_in_hand(P1, &EYE_COLLECTOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTERS_SHRIEK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&choose(&s, P0, vec![eye]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn specters_shriek_may_choose_nothing() {
    let s = shriek_position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTERS_SHRIEK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ---------------------------------------------------------------------------
// Syr Konrad, the Grim

/// "Whenever another creature dies, ..., Syr Konrad deals 1 damage to each
/// opponent." Once for one creature; Konrad's own death isn't "another".
#[test]
fn syr_konrad_pings_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_KONRAD_THE_GRIM])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[BAKE_INTO_A_PIE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_settle(&s, &BAKE_INTO_A_PIE, vec![Target::Object(lions)]);
    assert_eq!(s.player(P1).life, 19);
}

/// "... or a creature card is put into a graveyard from anywhere other than
/// the battlefield": each player's milled creature card pings; a land
/// doesn't.
#[test]
fn syr_konrad_pings_for_milled_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_KONRAD_THE_GRIM])
        .library(P0, &[GRIZZLY_BEARS, ISLAND])
        .library(P1, &[SAVANNAH_LIONS, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let konrad = s.find_on_battlefield(P0, &SYR_KONRAD_THE_GRIM).unwrap();
    let index = ability_index(&s, konrad, "Each player mills");
    let s = settle(&activate(&s, P0, konrad, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18, "two creature cards milled");
    let s = settle(&activate(&s, P0, konrad, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18, "two lands milled");
}

/// "... or a creature card leaves your graveyard": your own, not the
/// opponent's.
#[test]
fn syr_konrad_pings_when_a_creature_card_leaves_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_KONRAD_THE_GRIM])
        .hand(P0, &[ORDER_OF_MIDNIGHT_ALTER_FATE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &ORDER_OF_MIDNIGHT_ALTER_FATE).unwrap();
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
    assert_eq!(s.player(P1).life, 19);
}

// ---------------------------------------------------------------------------
// Tempting Witch

#[test]
fn tempting_witch_makes_a_food_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[TEMPTING_WITCH])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settle(&s, &TEMPTING_WITCH, vec![]);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

/// "{2}, {T}, Sacrifice a Food: Target player loses 3 life."
#[test]
fn tempting_witch_sacrifices_a_food_for_three_life_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPTING_WITCH])
        .permanent(P0, food())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let witch = s.find_on_battlefield(P0, &TEMPTING_WITCH).unwrap();
    let food_id = s
        .permanents()
        .find(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .unwrap();
    let index = ability_index(&s, witch, "Target player loses 3");
    assert!(
        activate(
            &s,
            P0,
            witch,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            witch,
            index,
            vec![Target::Player(P1)],
            sac_payment(&[food_id]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

// ---------------------------------------------------------------------------
// Wicked Guardian

fn guardian_position(others: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, &[WICKED_GUARDIAN])
        .battlefield(P0, others)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build()
}

/// "You may have it deal 2 damage to another creature you control. If you
/// do, draw a card."
#[test]
fn wicked_guardian_damages_your_creature_and_draws() {
    let s = guardian_position(&[SERRA_ANGEL]);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WICKED_GUARDIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "stack {:?}", s.stack.len());
    // The only other creature is chosen at once.
    let s = settle(&option(&s, P0, 1));
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn wicked_guardian_may_decline() {
    let s = guardian_position(&[SERRA_ANGEL]);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WICKED_GUARDIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = settle(&option(&s, P0, 0));
    assert_eq!(s.object(angel).unwrap().damage, 0);
    assert!(s.player(P0).hand.is_empty());
}

/// With no other creature you control there is nothing to damage, so no
/// card: the opponent's creature isn't a choice.
#[test]
fn wicked_guardian_draws_nothing_without_another_creature() {
    let s = guardian_position(&[]);
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WICKED_GUARDIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        settle(&option(&s, P0, 1))
    } else {
        s
    };
    let s = if s.pending.is_some() {
        settle(&choose(&s, P0, vec![]))
    } else {
        s
    };
    assert_eq!(s.object(lions).unwrap().damage, 0);
    assert!(s.player(P0).hand.is_empty());
}

// ---------------------------------------------------------------------------
// Witch's Vengeance

/// "Creatures of the creature type of your choice get -3/-3 until end of
/// turn." Every creature of that type, any controller; others unaffected.
#[test]
fn witchs_vengeance_shrinks_one_creature_type() {
    let s = Scenario::new()
        .hand(P0, &[WITCHS_VENGEANCE])
        .battlefield(P0, &[LOST_LEGION, SERRA_ANGEL])
        .battlefield(P1, &[BLACKLANCE_PARAGON, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITCHS_VENGEANCE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&name(&s, P0, "Knight"));
    assert!(s.find_on_battlefield(P0, &LOST_LEGION).is_none());
    assert!(s.find_on_battlefield(P1, &BLACKLANCE_PARAGON).is_none());
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(angel), Some(4));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2));
}

// ---------------------------------------------------------------------------
// Chittering Witch

/// "When this creature enters, create a number of 1/1 black Rat creature
/// tokens equal to the number of opponents you have." (One, in two-player.)
#[test]
fn chittering_witch_makes_a_rat_per_opponent() {
    let s = Scenario::new()
        .hand(P0, &[CHITTERING_WITCH])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_settle(&s, &CHITTERING_WITCH, vec![]);
    assert_eq!(count_named(&s, P0, "Rat Token"), 1);
}

/// "{1}{B}, Sacrifice a creature: Target creature gets -2/-2 until end of
/// turn."
#[test]
fn chittering_witch_sacrifices_a_creature_for_minus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[CHITTERING_WITCH, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let witch = s.find_on_battlefield(P0, &CHITTERING_WITCH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, witch, "Sacrifice a creature");
    let s = settle(
        &activate(
            &s,
            P0,
            witch,
            index,
            vec![Target::Object(angel)],
            sac_payment(&[bears]),
        )
        .unwrap(),
    );
    assert_eq!(s.power(angel), Some(2));
    assert!(s.object(bears).is_none());
}

// ---------------------------------------------------------------------------
// Taste of Death

/// "Each player sacrifices three creatures of their choice. You create
/// three Food tokens." A player with fewer than three sacrifices all.
#[test]
fn taste_of_death_sacrifices_three_each_and_makes_foods() {
    let s = Scenario::new()
        .hand(P0, &[TASTE_OF_DEATH])
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, SAVANNAH_LIONS, SERRA_ANGEL, LOST_LEGION],
        )
        .battlefield(P1, &[BLACKLANCE_PARAGON, EYE_COLLECTOR])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &TASTE_OF_DEATH, vec![], Payment::from_pool()));
    let s = settle(&choose(&s, P0, vec![bears, lions, angel]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &LOST_LEGION).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BLACKLANCE_PARAGON).is_none());
    assert!(s.find_on_battlefield(P1, &EYE_COLLECTOR).is_none());
    assert_eq!(count_named(&s, P0, "Food Token"), 3);
    assert_eq!(count_named(&s, P1, "Food Token"), 0);
}
