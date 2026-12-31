//! Behaviour tests for the red Innistrad: Midnight Hunt (MID) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Tavern Ruffian // Tavern Smasher: daybound / nightbound (rule 702.145):
/// cast with neither, it makes it day; a turn with no spells makes it
/// night and it becomes a 6/5.
#[test]
fn tavern_ruffian_turns_into_tavern_smasher_at_night() {
    let s = Scenario::new()
        .hand(P0, &[TAVERN_RUFFIAN_TAVERN_SMASHER])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAVERN_RUFFIAN_TAVERN_SMASHER,
        vec![],
        Payment::from_pool(),
    ));
    let id = s
        .find_on_battlefield(P0, &TAVERN_RUFFIAN_TAVERN_SMASHER)
        .unwrap();
    assert_eq!(s.day_night, Some(DayNight::Day));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(5)));
    // P1's turn: P1 casts nothing, so as P0's turn 3 begins it stays day
    // (P0 cast a spell in turn 1: day stays day into turn 2).
    let s = advance_until(&s, |n| {
        n.turn.number == 2 && n.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.day_night, Some(DayNight::Day));
    let s = advance_until(&s, |n| {
        n.turn.number == 3 && n.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.day_night, Some(DayNight::Night));
    assert_eq!(face_name(&s, id), "Tavern Smasher");
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(5)));
}

fn mr_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn mr_counter(s: &GameState, id: ObjectId, name: &str) -> i32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(name.into())) as i32
}

/// Whether `player` may declare `blocker` blocking `attacker` (a pending block decision).
fn mr_can_block(s: &GameState, player: PlayerId, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(player, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// P0 attacks P1 with `attacker`, from P0's main phase, to P1's block decision.
fn mr_attack_to_blocks(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Abandon the Post ------------------------------------------------------------------

/// Abandon the Post: up to two target creatures can't block this turn.
#[test]
fn abandon_the_post_stops_up_to_two_creatures_blocking() {
    let s = Scenario::new()
        .hand(P0, &[ABANDON_THE_POST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let attacker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABANDON_THE_POST,
        vec![Target::Object(cub), Target::Object(elves)],
        Payment::from_pool(),
    ));
    let s = mr_attack_to_blocks(&s, attacker);
    assert!(!mr_can_block(&s, P1, cub, attacker));
    assert!(!mr_can_block(&s, P1, elves, attacker));
    assert!(mr_can_block(&s, P1, angel, attacker));
}

/// Abandon the Post: flashback {3}{R}, then it's exiled.
#[test]
fn abandon_the_post_has_flashback() {
    let s = Scenario::new()
        .graveyard(P0, &[ABANDON_THE_POST])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_graveyard(P0, &ABANDON_THE_POST).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(cub)], flashback).unwrap());
    exiled(&s, &ABANDON_THE_POST);
}

// ----- Ardent Elementalist ---------------------------------------------------------------

/// Ardent Elementalist: returns an instant or sorcery card from your graveyard to your hand.
#[test]
fn ardent_elementalist_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[ARDENT_ELEMENTALIST])
        .graveyard(P0, &[LIGHTNING_BOLT, DIVINATION, BEAR_CUB])
        .graveyard(P1, &[OPT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let opt = s.find_in_graveyard(P1, &OPT).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARDENT_ELEMENTALIST,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [cub, opt] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "an instant or sorcery card in your graveyard"
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Burn Down the House ---------------------------------------------------------------

/// Burn Down the House, first mode: 5 damage to each creature and each planeswalker.
#[test]
fn burn_down_the_house_damages_every_creature_and_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[BURN_DOWN_THE_HOUSE])
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, AJANI_GOLDMANE, GOLDEN_EGG])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BURN_DOWN_THE_HOUSE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &AJANI_GOLDMANE).is_some());
    assert!(s.find_on_battlefield(P1, &GOLDEN_EGG).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Burn Down the House, second mode: three Devils with haste.
#[test]
fn burn_down_the_house_makes_three_hasty_devils() {
    let s = Scenario::new()
        .hand(P0, &[BURN_DOWN_THE_HOUSE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BURN_DOWN_THE_HOUSE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let devils = mr_named(&s, P0, "Devil Token");
    assert_eq!(devils.len(), 3);
    for d in devils {
        assert!(s.has_keyword(d, Keyword::Haste));
    }
}

// ----- Burn the Accursed -----------------------------------------------------------------

/// Burn the Accursed: 5 damage to a creature, 2 to its controller, and it's exiled if it dies.
#[test]
fn burn_the_accursed_exiles_the_creature_and_hits_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[BURN_THE_ACCURSED])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURN_THE_ACCURSED,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Cathartic Pyre --------------------------------------------------------------------

/// Cathartic Pyre, first mode: 3 damage to a creature or planeswalker.
#[test]
fn cathartic_pyre_deals_three_damage() {
    let s = Scenario::new()
        .hand(P0, &[CATHARTIC_PYRE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &CATHARTIC_PYRE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Cathartic Pyre, second mode: discard up to two cards, then draw that many.
#[test]
fn cathartic_pyre_discards_up_to_two_then_draws_that_many() {
    for discarded in 0..=2usize {
        let s = Scenario::new()
            .hand(P0, &[CATHARTIC_PYRE, BEAR_CUB, GRIZZLY_BEARS, ISLAND])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &CATHARTIC_PYRE,
            vec![],
            Payment::from_pool(),
            Some(1),
        ));
        let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let chosen = [cub, bears][..discarded].to_vec();
        let s = choose(&s, P0, chosen);
        assert_eq!(
            s.player(P0).hand.len(),
            3,
            "discarded {discarded}, drew as many"
        );
        assert_eq!(s.player(P0).graveyard.len(), 1 + discarded);
    }
}

// ----- Curse of Shaken Faith -------------------------------------------------------------

/// Curse of Shaken Faith: enchanted player casting a spell other than their first, or
/// copying a spell, takes 2 damage.
#[test]
fn curse_of_shaken_faith_punishes_later_spells_and_copies() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_SHAKEN_FAITH, LIGHTNING_BOLT, FORK])
        .mana(P0, ManaType::Red, 5)
        .build();
    // The Curse is the enchanted player's first spell this turn.
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_SHAKEN_FAITH,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    // The second spell this turn: 2 damage.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    // The third spell, and its copy: 2 damage each.
    let bolt = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &FORK,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let mut s = s;
    while s.player(P0).life > 14 && !s.stack.is_empty() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            Some(other) => panic!("unexpected {other:?}"),
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P0).life, 14);
}

/// Curse of Shaken Faith: other players' spells don't hurt the enchanted player.
#[test]
fn curse_of_shaken_faith_only_watches_the_enchanted_player() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_SHAKEN_FAITH, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_SHAKEN_FAITH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Electric Revelation ---------------------------------------------------------------

/// Electric Revelation: discard a card as you cast it, draw two; flashback pays the discard too.
#[test]
fn electric_revelation_discards_draws_two_and_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[ELECTRIC_REVELATION, BEAR_CUB, GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Red, 7)
        .build();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(&s, P0, &ELECTRIC_REVELATION, vec![], Payment::from_pool()).is_err(),
        "a discard is required"
    );
    let pay = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &ELECTRIC_REVELATION, vec![], pay(cub)));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
    let card = s.find_in_graveyard(P0, &ELECTRIC_REVELATION).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 4);
    exiled(&s, &ELECTRIC_REVELATION);
}

// ----- Falkenrath Perforator -------------------------------------------------------------

/// Falkenrath Perforator: deals 1 damage to defending player when it attacks.
#[test]
fn falkenrath_perforator_pings_the_defending_player() {
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_PERFORATOR])
        .step(Step::DeclareAttackers)
        .build();
    let perforator = s.find_on_battlefield(P0, &FALKENRATH_PERFORATOR).unwrap();
    let s = attack(&s, P0, &[perforator], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Falkenrath Pit Fighter ------------------------------------------------------------

/// Falkenrath Pit Fighter: only after an opponent lost life this turn.
#[test]
fn falkenrath_pit_fighter_needs_an_opponent_to_have_lost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_PIT_FIGHTER])
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let fighter = s.find_on_battlefield(P0, &FALKENRATH_PIT_FIGHTER).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, fighter, "Draw two cards");
    let pay = Payment {
        additional: vec![
            AdditionalCost::Discard(cub),
            AdditionalCost::Sacrifice(fighter),
        ],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, fighter, index, vec![], pay.clone()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&activate(&s, P0, fighter, index, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &FALKENRATH_PIT_FIGHTER).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Famished Foragers -----------------------------------------------------------------

fn mr_foragers(opponent_lost_life: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[FAMISHED_FORAGERS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = if opponent_lost_life {
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    } else {
        s
    };
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &FAMISHED_FORAGERS,
        vec![],
        Payment::from_pool(),
    ));
    // Whatever the creature's trigger put on the stack.
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Famished Foragers: adds {R}{R}{R} if an opponent lost life this turn.
#[test]
fn famished_foragers_adds_mana_after_an_opponent_lost_life() {
    let s = mr_foragers(true);
    // 5 red, 1 for the Bolt, 4 for Foragers, then {R}{R}{R}.
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    let s = mr_foragers(false);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Famished Foragers: {2}{R}, discard a card: draw a card.
#[test]
fn famished_foragers_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[FAMISHED_FORAGERS])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let foragers = s.find_on_battlefield(P0, &FAMISHED_FORAGERS).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, foragers, "Draw a card");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(cub)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, foragers, index, vec![], pay).unwrap());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Festival Crasher ------------------------------------------------------------------

/// Festival Crasher: +2/+0 whenever you cast an instant or sorcery spell, not a creature spell.
#[test]
fn festival_crasher_gets_bigger_with_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[FESTIVAL_CRASHER])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let crasher = s.find_on_battlefield(P0, &FESTIVAL_CRASHER).unwrap();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.power(crasher), Some(1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(crasher), s.toughness(crasher)), (Some(3), Some(3)));
}

// ----- Flame Channeler // Embodiment of Flame --------------------------------------------

/// Flame Channeler: transforms when a spell you control deals damage; Embodiment of Flame
/// collects flame counters and spends them to exile and play the top card.
#[test]
fn flame_channeler_transforms_and_collects_flame_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAME_CHANNELER_EMBODIMENT_OF_FLAME])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let channeler = s
        .find_on_battlefield(P0, &FLAME_CHANNELER_EMBODIMENT_OF_FLAME)
        .unwrap();
    let bolt = |s: &GameState| {
        let mut s = cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    let s = bolt(&s);
    assert_eq!(face_name(&s, channeler), "Embodiment of Flame");
    assert_eq!(
        (s.power(channeler), s.toughness(channeler)),
        (Some(3), Some(3))
    );
    assert_eq!(mr_counter(&s, channeler, "flame"), 0);
    let s = bolt(&s);
    assert_eq!(mr_counter(&s, channeler, "flame"), 1);
    // {1}, remove a flame counter: exile the top card, you may play it this turn.
    let index = ability_index(&s, channeler, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, channeler, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(mr_counter(&s, channeler, "flame"), 0);
    exiled(&s, &ISLAND);
}

/// Flame Channeler: damage from a spell you don't control doesn't count.
#[test]
fn flame_channeler_ignores_spells_you_dont_control() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAME_CHANNELER_EMBODIMENT_OF_FLAME])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let channeler = s
        .find_on_battlefield(P0, &FLAME_CHANNELER_EMBODIMENT_OF_FLAME)
        .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(face_name(&s, channeler), "Flame Channeler");
}

// ----- Geistflame Reservoir --------------------------------------------------------------

/// Geistflame Reservoir: charge counters from instants and sorceries, spent for damage.
#[test]
fn geistflame_reservoir_deals_damage_for_counters_removed() {
    let s = Scenario::new()
        .battlefield(P0, &[GEISTFLAME_RESERVOIR])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let reservoir = s.find_on_battlefield(P0, &GEISTFLAME_RESERVOIR).unwrap();
    // A creature spell doesn't add a counter.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(mr_counter(&s, reservoir, "charge"), 0);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(mr_counter(&s, reservoir, "charge"), 1);
    let index = ability_index(&s, reservoir, "It deals that much damage");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            reservoir,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            1,
        )
        .unwrap(),
    );
    assert_eq!(
        s.player(P1).life,
        16,
        "3 from the Bolt, 1 from the Reservoir"
    );
    assert_eq!(mr_counter(&s, reservoir, "charge"), 0);
}

/// Geistflame Reservoir: {1}{R}, {T}: exile the top card; you may play it this turn.
#[test]
fn geistflame_reservoir_exiles_the_top_card_to_play() {
    let s = Scenario::new()
        .battlefield(P0, &[GEISTFLAME_RESERVOIR])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let reservoir = s.find_on_battlefield(P0, &GEISTFLAME_RESERVOIR).unwrap();
    let index = ability_index(&s, reservoir, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, reservoir, index, vec![], Payment::from_pool()).unwrap());
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

// ----- Lambholt Harrier ------------------------------------------------------------------

/// Lambholt Harrier: {3}{R}: target creature can't block this turn.
#[test]
fn lambholt_harrier_stops_a_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[LAMBHOLT_HARRIER, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let harrier = s.find_on_battlefield(P0, &LAMBHOLT_HARRIER).unwrap();
    let attacker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, harrier, "can't block");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            harrier,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = mr_attack_to_blocks(&s, attacker);
    assert!(!mr_can_block(&s, P1, cub, attacker));
    assert!(mr_can_block(&s, P1, angel, attacker));
}

// ----- Lunar Frenzy ----------------------------------------------------------------------

/// Lunar Frenzy: +X/+0, first strike and trample, on a creature you control.
#[test]
fn lunar_frenzy_pumps_and_grants_keywords() {
    let s = Scenario::new()
        .hand(P0, &[LUNAR_FRENZY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LUNAR_FRENZY,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &LUNAR_FRENZY,
        vec![Target::Object(cub)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(2)));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert!(s.has_keyword(cub, Keyword::Trample));
}

// ----- Moonveil Regent -------------------------------------------------------------------

/// Moonveil Regent: casting a spell, you may discard your hand to draw a card for each of the
/// spell's colors.
#[test]
fn moonveil_regent_draws_for_the_spells_colors() {
    for (spell, colors, mana) in [
        (LIGHTNING_BOLT, 1usize, vec![(ManaType::Red, 1)]),
        (
            DINA_SOUL_STEEPER,
            2,
            vec![(ManaType::Black, 1), (ManaType::Green, 1)],
        ),
    ] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[MOONVEIL_REGENT])
            .hand(P0, &[spell.clone(), BEAR_CUB, GRIZZLY_BEARS])
            .unknown_library(P0, 6);
        for (m, n) in &mana {
            sc = sc.mana(P0, *m, *n);
        }
        let s = sc.build();
        let targets = if spell == LIGHTNING_BOLT {
            vec![Target::Player(P1)]
        } else {
            vec![]
        };
        let s = cast(&s, P0, &spell, targets, Payment::from_pool());
        let s = resolve_top(&s);
        let s = option(&s, P0, 1);
        assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
        assert_eq!(s.player(P0).hand.len(), colors, "{colors} colors");
    }
}

/// Moonveil Regent: you may decline to discard.
#[test]
fn moonveil_regent_may_keep_its_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONVEIL_REGENT])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Moonveil Regent: when it dies, X damage where X is the number of colors among your permanents.
#[test]
fn moonveil_regent_deals_damage_for_colors_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONVEIL_REGENT, DRAMATIC_FINALE, FOREST])
        .hand(P0, &[BURN_DOWN_THE_HOUSE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &BURN_DOWN_THE_HOUSE,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    // Casting triggers the Regent's discard.
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // White and black (Dramatic Finale): its Inkling token adds no new color.
    assert_eq!(s.player(P1).life, 18);
}

// ----- Mounted Dreadknight ---------------------------------------------------------------

/// Mounted Dreadknight: enters with a +1/+1 counter if an opponent lost life this turn.
#[test]
fn mounted_dreadknight_gets_a_counter_after_life_loss() {
    for lost in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[MOUNTED_DREADKNIGHT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 6)
            .build();
        let s = if lost {
            resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &MOUNTED_DREADKNIGHT,
            vec![],
            Payment::from_pool(),
        ));
        let knight = s.find_on_battlefield(P0, &MOUNTED_DREADKNIGHT).unwrap();
        assert_eq!(s.power(knight), Some(if lost { 6 } else { 5 }));
    }
}

// ----- Neonate's Rush --------------------------------------------------------------------

/// Neonate's Rush: costs {1} less with a Vampire; 1 damage to a creature and its controller.
#[test]
fn neonates_rush_costs_less_with_a_vampire_and_draws() {
    let build = |vampire: bool, red: u32| {
        let mut battlefield = vec![GRIZZLY_BEARS];
        if vampire {
            battlefield.push(FALKENRATH_PERFORATOR);
        }
        Scenario::new()
            .hand(P0, &[NEONATES_RUSH])
            .battlefield(P0, &battlefield)
            .battlefield(P1, &[SERRA_ANGEL])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Red, red)
            .build()
    };
    let s = build(false, 2);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &NEONATES_RUSH,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "no Vampire: full price"
    );
    let s = build(true, 2);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEONATES_RUSH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = build(false, 3);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEONATES_RUSH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
}

// ----- Pack's Betrayal -------------------------------------------------------------------

/// Pack's Betrayal: gain control until end of turn, untap, haste; scry 2 with a Wolf.
#[test]
fn packs_betrayal_steals_a_creature_for_the_turn() {
    for wolf in [false, true] {
        let mut mine = vec![GRIZZLY_BEARS];
        if wolf {
            mine.push(LAMBHOLT_HARRIER);
        }
        let s = Scenario::new()
            .hand(P0, &[PACKS_BETRAYAL])
            .battlefield(P0, &mine)
            .battlefield_tapped(P1, &[SERRA_ANGEL])
            .library(P0, &[ISLAND, FOREST, SWAMP])
            .mana(P0, ManaType::Red, 3)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &PACKS_BETRAYAL,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert_eq!(s.object(angel).unwrap().controller, P0);
        assert!(!s.object(angel).unwrap().tapped);
        assert!(s.has_keyword(angel, Keyword::Haste));
        assert_eq!(
            s.pending.is_some(),
            wolf,
            "scry 2 only with a Wolf or Werewolf"
        );
        if wolf {
            keep_all(&s);
        }
    }
}

// ----- Play with Fire --------------------------------------------------------------------

/// Play with Fire: 2 damage to any target; scry 1 only if a player was dealt damage.
#[test]
fn play_with_fire_scries_only_when_a_player_is_dealt_damage() {
    for (at_player, scry) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .hand(P0, &[PLAY_WITH_FIRE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[ISLAND, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let target = if at_player {
            Target::Player(P1)
        } else {
            Target::Object(bears)
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &PLAY_WITH_FIRE,
            vec![target],
            Payment::from_pool(),
        ));
        assert_eq!(s.pending.is_some(), scry);
        if at_player {
            assert_eq!(s.player(P1).life, 18);
            keep_all(&s);
        } else {
            assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
        }
    }
}

// ----- Purifying Dragon ------------------------------------------------------------------

/// Purifying Dragon: 1 damage to a creature defending player controls, 2 to a Zombie.
#[test]
fn purifying_dragon_deals_extra_damage_to_zombies() {
    for (victim, dies) in [(BEAR_CUB, false), (BOG_RAIDERS, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[PURIFYING_DRAGON])
            .battlefield(P1, std::slice::from_ref(&victim))
            .step(Step::DeclareAttackers)
            .build();
        let dragon = s.find_on_battlefield(P0, &PURIFYING_DRAGON).unwrap();
        let target = s.find_on_battlefield(P1, &victim).unwrap();
        let s = attack(&s, P0, &[dragon], P1);
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(target)])
        } else {
            s
        };
        let s = resolve_top(&s);
        assert_eq!(s.find_in_graveyard(P1, &victim).is_some(), dies);
        if !dies {
            assert_eq!(s.object(target).unwrap().damage, 1);
        }
    }
}

// ----- Raze the Effigy -------------------------------------------------------------------

/// Raze the Effigy: destroy target artifact.
#[test]
fn raze_the_effigy_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[RAZE_THE_EFFIGY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GOLDEN_EGG])
        .mana(P0, ManaType::Red, 2)
        .build();
    let egg = s.find_on_battlefield(P1, &GOLDEN_EGG).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RAZE_THE_EFFIGY,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RAZE_THE_EFFIGY,
        vec![Target::Object(egg)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &GOLDEN_EGG).is_some());
}

/// Raze the Effigy: +2/+2 to an attacking creature only.
#[test]
fn raze_the_effigy_pumps_an_attacking_creature() {
    let s = Scenario::new()
        .hand(P0, &[RAZE_THE_EFFIGY])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    assert!(
        mr_try_cast_pump(&s, cub).is_err(),
        "a creature that isn't attacking"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RAZE_THE_EFFIGY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

fn mr_try_cast_pump(s: &GameState, target: ObjectId) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &RAZE_THE_EFFIGY).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build(),
        &ApplyFlags::NONE,
    )
}

// ----- Smoldering Egg // Ashmouth Dragon -------------------------------------------------

/// Smoldering Egg: ember counters equal to the mana spent; at seven it transforms into
/// Ashmouth Dragon, which deals 2 damage whenever you cast an instant or sorcery.
#[test]
fn smoldering_egg_transforms_into_ashmouth_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[SMOLDERING_EGG_ASHMOUTH_DRAGON])
        .counters(
            P0,
            &SMOLDERING_EGG_ASHMOUTH_DRAGON,
            CounterKind::Named("ember".into()),
            4,
        )
        .hand(P0, &[LIGHTNING_BOLT, DIVINATION, LIGHTNING_BOLT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let egg = s
        .find_on_battlefield(P0, &SMOLDERING_EGG_ASHMOUTH_DRAGON)
        .unwrap();
    // One mana: five counters, no transformation.
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(mr_counter(&s, egg, "ember"), 5);
    assert_eq!(face_name(&s, egg), "Smoldering Egg");
    // Divination: three mana, eight counters: remove them and transform.
    let mut s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(face_name(&s, egg), "Ashmouth Dragon");
    assert_eq!(mr_counter(&s, egg, "ember"), 0);
    assert_eq!((s.power(egg), s.toughness(egg)), (Some(4), Some(4)));
    // Ashmouth Dragon: 2 damage to any target whenever you cast an instant or sorcery.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 20 - 3 - 3 - 2);
}

// ----- Stolen Vitality -------------------------------------------------------------------

/// Stolen Vitality: +3/+1; trample on your turn, first strike on another turn.
#[test]
fn stolen_vitality_grants_trample_or_first_strike() {
    for mine in [true, false] {
        let mut sc = Scenario::new()
            .hand(P0, &[STOLEN_VITALITY])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Red, 2);
        if !mine {
            sc = sc.active_player(P1);
        }
        let s = sc.build();
        let s = if mine {
            s
        } else {
            act(&s, GameAction::pass(P1))
        };
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &STOLEN_VITALITY,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        ));
        assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(3)));
        assert_eq!(s.has_keyword(cub, Keyword::Trample), mine);
        assert_eq!(s.has_keyword(cub, Keyword::FirstStrike), !mine);
    }
}

// ----- Thermo-Alchemist ------------------------------------------------------------------

/// Thermo-Alchemist: {T}: 1 damage to each opponent; casting an instant or sorcery untaps it.
#[test]
fn thermo_alchemist_pings_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[THERMO_ALCHEMIST])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let alchemist = s.find_on_battlefield(P0, &THERMO_ALCHEMIST).unwrap();
    let index = ability_index(&s, alchemist, "1 damage to each opponent");
    let s = resolve_top(&activate(&s, P0, alchemist, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(alchemist).unwrap().tapped);
    // A creature spell doesn't untap it.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.object(alchemist).unwrap().tapped);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(!s.object(alchemist).unwrap().tapped);
}

// ----- Voldaren Ambusher -----------------------------------------------------------------

/// Voldaren Ambusher: with an opponent having lost life, X damage where X is the Vampires
/// you control.
#[test]
fn voldaren_ambusher_deals_damage_for_each_vampire() {
    let s = Scenario::new()
        .hand(P0, &[VOLDAREN_AMBUSHER, LIGHTNING_BOLT])
        .battlefield(P0, &[FALKENRATH_PERFORATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLDAREN_AMBUSHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    // Two Vampires (the Perforator and the Ambusher): 2 damage kills the Cub.
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Voldaren Ambusher: no trigger unless an opponent lost life this turn.
#[test]
fn voldaren_ambusher_needs_an_opponent_to_have_lost_life() {
    let s = Scenario::new()
        .hand(P0, &[VOLDAREN_AMBUSHER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLDAREN_AMBUSHER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Voldaren Stinger ------------------------------------------------------------------

/// Voldaren Stinger: first strike only while attacking; {2}{R}: +2/+0.
#[test]
fn voldaren_stinger_has_first_strike_while_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLDAREN_STINGER])
        .mana(P0, ManaType::Red, 3)
        .step(Step::DeclareAttackers)
        .build();
    let stinger = s.find_on_battlefield(P0, &VOLDAREN_STINGER).unwrap();
    assert!(!s.has_keyword(stinger, Keyword::FirstStrike));
    let index = ability_index(&s, stinger, "+2/+0");
    let s = attack(&s, P0, &[stinger], P1);
    assert!(s.has_keyword(stinger, Keyword::FirstStrike));
    let s = resolve_top(&activate(&s, P0, stinger, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(stinger), Some(3));
}

// ----- Day and night cards ---------------------------------------------------------------

/// A game at day with `mine` on P0's battlefield, at the start of P0's first turn; nobody
/// casts anything, so it becomes night as turn 2 begins.
fn mr_day(mine: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, mine)
        .day_night(DayNight::Day)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

fn mr_to_turn_two_main(s: &GameState) -> GameState {
    advance_until(s, |n| {
        n.turn.number == 2 && n.turn.step == Step::PrecombatMain
    })
}

/// Brimstone Vandal: becomes day as it enters if neither; hits each opponent when it changes.
#[test]
fn brimstone_vandal_pings_when_day_becomes_night() {
    let s = Scenario::new()
        .hand(P0, &[BRIMSTONE_VANDAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRIMSTONE_VANDAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.day_night, Some(DayNight::Day));
    let vandal = s.find_on_battlefield(P0, &BRIMSTONE_VANDAL).unwrap();
    assert!(s.has_keyword(vandal, Keyword::Menace));
    // Entering at night leaves it night.
    let s = Scenario::new()
        .hand(P0, &[BRIMSTONE_VANDAL])
        .day_night(DayNight::Night)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRIMSTONE_VANDAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.day_night, Some(DayNight::Night));
    // The change itself: day to night.
    let s = mr_day(&[BRIMSTONE_VANDAL]);
    let s = mr_to_turn_two_main(&s);
    assert_eq!(s.day_night, Some(DayNight::Night));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Fangblade Brigand: {1}{R}: +1/+0 and first strike.
#[test]
fn fangblade_brigand_pumps_and_transforms_at_night() {
    let s = Scenario::new()
        .battlefield(P0, &[FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR])
        .day_night(DayNight::Day)
        .mana(P0, ManaType::Red, 2)
        .build();
    let brigand = s
        .find_on_battlefield(P0, &FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR)
        .unwrap();
    let index = ability_index(&s, brigand, "gains first strike");
    let s = resolve_top(&activate(&s, P0, brigand, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(brigand), s.toughness(brigand)), (Some(4), Some(4)));
    assert!(s.has_keyword(brigand, Keyword::FirstStrike));
    let s = mr_day(&[FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR]);
    let brigand = s
        .find_on_battlefield(P0, &FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR)
        .unwrap();
    let s = mr_to_turn_two_main(&s);
    assert_eq!(face_name(&s, brigand), "Fangblade Eviscerator");
    assert_eq!((s.power(brigand), s.toughness(brigand)), (Some(4), Some(5)));
}

/// Fangblade Eviscerator: {4}{R}: creatures you control get +2/+0.
#[test]
fn fangblade_eviscerator_pumps_the_team() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .day_night(DayNight::Night)
        .mana(P0, ManaType::Red, 5)
        .build();
    let eviscerator = s
        .find_on_battlefield(P0, &FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, eviscerator, "Creatures you control get +2/+0");
    let s =
        resolve_top(&activate(&s, P0, eviscerator, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(4));
    assert_eq!(s.power(eviscerator), Some(6));
    assert_eq!(s.power(theirs), Some(2));
}

/// Harvesttide Infiltrator: a 3/2 trampler that becomes a 4/4 at night.
#[test]
fn harvesttide_infiltrator_becomes_a_bigger_trampler_at_night() {
    let s = mr_day(&[HARVESTTIDE_INFILTRATOR_HARVESTTIDE_ASSAILANT]);
    let id = s
        .find_on_battlefield(P0, &HARVESTTIDE_INFILTRATOR_HARVESTTIDE_ASSAILANT)
        .unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
    assert!(s.has_keyword(id, Keyword::Trample));
    let s = mr_to_turn_two_main(&s);
    assert_eq!(face_name(&s, id), "Harvesttide Assailant");
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    assert!(s.has_keyword(id, Keyword::Trample));
}

/// Moonrager's Slash: costs {2} less at night.
#[test]
fn moonragers_slash_costs_two_less_at_night() {
    for (state, red) in [
        (None, 1),
        (Some(DayNight::Day), 1),
        (Some(DayNight::Night), 1),
    ] {
        let mut sc = Scenario::new()
            .hand(P0, &[MOONRAGERS_SLASH])
            .mana(P0, ManaType::Red, red);
        if let Some(state) = state {
            sc = sc.day_night(state);
        }
        let s = sc.build();
        let result = try_cast(
            &s,
            P0,
            &MOONRAGERS_SLASH,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        assert_eq!(result.is_ok(), state == Some(DayNight::Night), "{state:?}");
        if let Ok(s) = result {
            let s = resolve_top(&s);
            assert_eq!(s.player(P1).life, 17);
        }
    }
}

/// Obsessive Astronomer: becomes day on entering; when it changes, discard up to two, draw that many.
#[test]
fn obsessive_astronomer_loots_when_day_changes() {
    let s = Scenario::new()
        .hand(P0, &[OBSESSIVE_ASTRONOMER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OBSESSIVE_ASTRONOMER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.day_night, Some(DayNight::Day));
    let s = Scenario::new()
        .battlefield(P0, &[OBSESSIVE_ASTRONOMER])
        .hand(P0, &[BEAR_CUB, GRIZZLY_BEARS, ISLAND])
        .day_night(DayNight::Day)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| n.turn.number == 2 && n.pending.is_some());
    let s = choose(&s, P0, vec![cub, bears]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Reckless Stormseeker and Storm-Charged Slasher: a creature gets a bonus and haste at the
/// beginning of combat on your turn.
#[test]
fn reckless_stormseeker_boosts_a_creature_at_combat() {
    for night in [false, true] {
        let mut sc = Scenario::new().battlefield(P0, &[BEAR_CUB]);
        sc = if night {
            sc.battlefield_transformed(P0, &[RECKLESS_STORMSEEKER_STORM_CHARGED_SLASHER])
                .day_night(DayNight::Night)
        } else {
            sc.battlefield(P0, &[RECKLESS_STORMSEEKER_STORM_CHARGED_SLASHER])
                .day_night(DayNight::Day)
        };
        let s = sc.build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = advance_until(&s, |n| n.pending.is_some() || !n.stack.is_empty());
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(cub)])
        } else {
            s
        };
        let s = resolve_top(&s);
        assert_eq!(s.power(cub), Some(if night { 4 } else { 3 }));
        assert!(s.has_keyword(cub, Keyword::Haste));
        assert_eq!(s.has_keyword(cub, Keyword::Trample), night);
    }
}

/// Spellrune Painter and Spellrune Howler: a bonus whenever you cast an instant or sorcery.
#[test]
fn spellrune_painter_grows_with_instants_and_sorceries() {
    for night in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 2);
        sc = if night {
            sc.battlefield_transformed(P0, &[SPELLRUNE_PAINTER_SPELLRUNE_HOWLER])
                .day_night(DayNight::Night)
        } else {
            sc.battlefield(P0, &[SPELLRUNE_PAINTER_SPELLRUNE_HOWLER])
                .day_night(DayNight::Day)
        };
        let s = sc.build();
        let id = s
            .find_on_battlefield(P0, &SPELLRUNE_PAINTER_SPELLRUNE_HOWLER)
            .unwrap();
        let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
        let base = s.power(id).unwrap();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        assert_eq!(s.power(id), Some(base + if night { 2 } else { 1 }));
    }
}

/// Sunstreak Phoenix: becomes day on entering; from the graveyard, you may pay {1}{R} to
/// return it tapped when day changes to night.
#[test]
fn sunstreak_phoenix_returns_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SUNSTREAK_PHOENIX])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUNSTREAK_PHOENIX,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.day_night, Some(DayNight::Day));
    for pay_it in [true, false] {
        let s = Scenario::new()
            .graveyard(P0, &[SUNSTREAK_PHOENIX])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .day_night(DayNight::Day)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let lands: Vec<ObjectId> = s.find_all_on_battlefield(P0, &MOUNTAIN);
        let s = advance_until(&s, |n| n.turn.number == 2 && n.pending.is_some());
        let s = if pay_it {
            pay(&s, P0, Some(Payment::tap(&lands)))
        } else {
            pay(&s, P0, None)
        };
        assert_eq!(
            s.find_on_battlefield(P0, &SUNSTREAK_PHOENIX).is_some(),
            pay_it
        );
        if pay_it {
            let phoenix = s.find_on_battlefield(P0, &SUNSTREAK_PHOENIX).unwrap();
            assert!(s.object(phoenix).unwrap().tapped);
        }
    }
}

/// Village Watch: haste. Village Reavers: Wolves and Werewolves you control have haste.
#[test]
fn village_reavers_give_wolves_and_werewolves_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[LAMBHOLT_HARRIER, BEAR_CUB])
        .battlefield_transformed(P0, &[VILLAGE_WATCH_VILLAGE_REAVERS])
        .day_night(DayNight::Night)
        .build();
    let harrier = s.find_on_battlefield(P0, &LAMBHOLT_HARRIER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let reavers = s
        .find_on_battlefield(P0, &VILLAGE_WATCH_VILLAGE_REAVERS)
        .unwrap();
    assert!(s.has_keyword(harrier, Keyword::Haste));
    assert!(s.has_keyword(reavers, Keyword::Haste));
    assert!(!s.has_keyword(cub, Keyword::Haste));
    assert_eq!((s.power(reavers), s.toughness(reavers)), (Some(5), Some(4)));
    let s = mr_day(&[VILLAGE_WATCH_VILLAGE_REAVERS]);
    let watch = s
        .find_on_battlefield(P0, &VILLAGE_WATCH_VILLAGE_REAVERS)
        .unwrap();
    assert!(s.has_keyword(watch, Keyword::Haste));
}

// ----- Seize the Storm -------------------------------------------------------------------

/// Seize the Storm: a trampling Elemental sized by your instants and sorceries in the graveyard
/// plus your cards with flashback in exile.
#[test]
fn seize_the_storm_makes_an_elemental_sized_by_your_graveyard_and_exile() {
    let s = Scenario::new()
        .hand(P0, &[SEIZE_THE_STORM])
        .graveyard(P0, &[LIGHTNING_BOLT, OPT, BEAR_CUB])
        .graveyard(P1, &[DIVINATION])
        .exile(P0, &[ABANDON_THE_POST])
        .exile(P1, &[ABANDON_THE_POST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEIZE_THE_STORM,
        vec![],
        Payment::from_pool(),
    ));
    let elemental = mr_named(&s, P0, "Elemental Token")[0];
    assert!(s.has_keyword(elemental, Keyword::Trample));
    // Bolt, Opt and Seize the Storm itself in your graveyard, and your own Abandon the Post.
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(4), Some(4))
    );
}

/// Seize the Storm: flashback {6}{R}, and the exiled card then has flashback to count.
#[test]
fn seize_the_storm_has_flashback() {
    let s = Scenario::new()
        .graveyard(P0, &[SEIZE_THE_STORM])
        .mana(P0, ManaType::Red, 7)
        .build();
    let card = s.find_in_graveyard(P0, &SEIZE_THE_STORM).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    let elemental = mr_named(&s, P0, "Elemental Token")[0];
    // Exiled with flashback: counts as a card with flashback you own in exile.
    exiled(&s, &SEIZE_THE_STORM);
    assert_eq!(s.power(elemental), Some(1));
}

/// The state at the start of the next turn's precombat main phase, with nothing cast.
fn next_turn(s: &GameState) -> GameState {
    advance_until(s, |n| {
        n.turn.number == s.turn.number + 1 && n.turn.step == Step::PrecombatMain
    })
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Checks a daybound card's two faces: the front by day, the back once it becomes night.
fn faces(card: &OracleId, front: &str, fpt: (i32, i32), back: &str, bpt: (i32, i32)) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .day_night(DayNight::Day)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, id), front);
    assert_eq!(
        (s.power(id), s.toughness(id)),
        (Some(fpt.0), Some(fpt.1)),
        "{front}"
    );
    // No spell was cast this turn, so it becomes night and the werewolf transforms.
    let n = next_turn(&s);
    assert_eq!(n.day_night, Some(DayNight::Night));
    assert_eq!(face_name(&n, id), back);
    assert_eq!(
        (n.power(id), n.toughness(id)),
        (Some(bpt.0), Some(bpt.1)),
        "{back}"
    );
    // Two spells in a turn at night make it day again, and it transforms back.
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(card))
        .day_night(DayNight::Night)
        .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, id), back);
}

// ----- Day and night: Sunrise Cavalier, Unnatural Moonrise, Arlinn, Kessig Naturalist, Tovolar ---

/// Sunrise Cavalier: becomes day on entering; puts a counter on a creature when day changes.
#[test]
fn sunrise_cavalier_adds_a_counter_when_day_changes() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNRISE_CAVALIER])
        .day_night(DayNight::Day)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let c = s.find_on_battlefield(P0, &SUNRISE_CAVALIER).unwrap();
    assert!(s.has_keyword(c, Keyword::Trample) && s.has_keyword(c, Keyword::Haste));
    let s = advance_until(&s, |n| {
        n.turn.number > 1 && (n.pending.is_some() || !n.stack.is_empty())
    });
    let s = choose_targets(&s, P0, vec![Target::Object(c)]);
    let s = settle(&s);
    assert_eq!(s.power(c), Some(4));
}

#[test]
fn sunrise_cavalier_makes_it_day_when_neither() {
    let s = Scenario::new()
        .hand(P0, &[SUNRISE_CAVALIER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert_eq!(s.day_night, None);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUNRISE_CAVALIER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.day_night, Some(DayNight::Day));
}

/// Unnatural Moonrise: it becomes night; the target gets +1/+0, trample and a card-draw trigger;
/// flashback.
#[test]
fn unnatural_moonrise_makes_night_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .day_night(DayNight::Day)
        .hand(P0, &[UNNATURAL_MOONRISE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNNATURAL_MOONRISE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.day_night, Some(DayNight::Night));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::CombatDamage && n.priority.is_some() || n.pending.is_some()
    });
    let s = if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        advance_until(
            &act(&s, GameAction::declare_blockers(P1, vec![]).build()),
            |n| n.turn.step == Step::CombatDamage && n.priority.is_some(),
        )
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn unnatural_moonrise_flashes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[UNNATURAL_MOONRISE])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_graveyard(P0, &UNNATURAL_MOONRISE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bears)])
            .payment(Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.day_night, Some(DayNight::Night));
}

/// Kessig Naturalist // Lord of the Ulvenwald.
#[test]
fn kessig_naturalist_faces_and_mana() {
    faces(
        &KESSIG_NATURALIST_LORD_OF_THE_ULVENWALD,
        "Kessig Naturalist",
        (2, 2),
        "Lord of the Ulvenwald",
        (3, 3),
    );
    let s = Scenario::new()
        .battlefield(P0, &[KESSIG_NATURALIST_LORD_OF_THE_ULVENWALD])
        .day_night(DayNight::Day)
        .build();
    let k = s
        .find_on_battlefield(P0, &KESSIG_NATURALIST_LORD_OF_THE_ULVENWALD)
        .unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[k], P1);
    let s = if s.pending.is_none() && !s.stack.is_empty() {
        resolve_top(&s)
    } else {
        s
    };
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = settle(&s);
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Red) + pool.get(ManaType::Green), 1);
}

#[test]
fn lord_of_the_ulvenwald_pumps_other_wolves_and_werewolves() {
    let s = Scenario::new()
        .battlefield_transformed(
            P0,
            &[
                KESSIG_NATURALIST_LORD_OF_THE_ULVENWALD,
                HOUND_TAMER_UNTAMED_PUP,
            ],
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .day_night(DayNight::Night)
        .build();
    let pup = s.find_on_battlefield(P0, &HOUND_TAMER_UNTAMED_PUP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lord = s
        .find_on_battlefield(P0, &KESSIG_NATURALIST_LORD_OF_THE_ULVENWALD)
        .unwrap();
    assert_eq!(s.power(pup), Some(5), "another Werewolf");
    assert_eq!(s.power(bears), Some(2), "a Bear");
    assert_eq!(s.power(lord), Some(3), "not itself");
}

/// Arlinn, the Pack's Hope: the faces and loyalty abilities.
#[test]
fn arlinn_the_packs_hope_makes_wolves() {
    let s = Scenario::new()
        .battlefield(P0, &[ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY])
        .day_night(DayNight::Day)
        .build();
    let a = s
        .find_on_battlefield(P0, &ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY)
        .unwrap();
    assert_eq!(face_name(&s, a), "Arlinn, the Pack's Hope");
    let i = ability_index(&s, a, "Create two 2/2 green Wolf");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    let wolves = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Wolf Token")
        .count();
    assert_eq!(wolves, 2);
    assert_eq!(s.object(a).unwrap().counter(&CounterKind::Loyalty), 1);
}

/// Arlinn, the Moon's Fury: "0: Until end of turn, Arlinn becomes a 5/5
/// Werewolf creature with trample, indestructible, and haste.": not a
/// planeswalker until then (rule 205.1a).
#[test]
fn arlinn_the_moons_fury_becomes_a_werewolf_and_no_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY])
        .day_night(DayNight::Night)
        .build();
    let a = s
        .find_on_battlefield(P0, &ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY)
        .unwrap();
    assert_eq!(face_name(&s, a), "Arlinn, the Moon's Fury");
    let i = ability_index(&s, a, "5/5 Werewolf");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(a), s.toughness(a)), (Some(5), Some(5)));
    let c = s.characteristics(a).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert_eq!(c.subtypes, vec!["Werewolf".to_string()]);
    assert!(s.has_keyword(a, Keyword::Indestructible));
}

#[test]
fn arlinn_the_packs_hope_gives_flash_and_an_extra_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY])
        .day_night(DayNight::Day)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let a = s
        .find_on_battlefield(P0, &ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY)
        .unwrap();
    let i = ability_index(&s, a, "Until your next turn");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    // Cast the Bears at instant speed (with Arlinn's ability on the stack nothing is pending).
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3), "an additional +1/+1 counter");
}

#[test]
fn arlinn_the_moons_fury_adds_mana_and_becomes_a_creature() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY])
        .day_night(DayNight::Night)
        .build();
    let a = s
        .find_on_battlefield(P0, &ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY)
        .unwrap();
    assert_eq!(face_name(&s, a), "Arlinn, the Moon's Fury");
    let i = ability_index(&s, a, "Add {R}{G}");
    let plus = resolve_top(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert_eq!(plus.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(plus.player(P0).mana_pool.get(ManaType::Green), 1);
    let j = ability_index(&s, a, "becomes a 5/5 Werewolf");
    let zero = resolve_top(&activate(&s, P0, a, j, vec![], Payment::default()).unwrap());
    assert_eq!((zero.power(a), zero.toughness(a)), (Some(5), Some(5)));
    assert!(zero.has_keyword(a, Keyword::Haste));
    assert!(zero.has_keyword(a, Keyword::Indestructible));
}

/// Tovolar, Dire Overlord // Tovolar, the Midnight Scourge.
#[test]
fn tovolar_faces() {
    faces(
        &TOVOLAR_DIRE_OVERLORD_TOVOLAR_THE_MIDNIGHT_SCOURGE,
        "Tovolar, Dire Overlord",
        (3, 3),
        "Tovolar, the Midnight Scourge",
        (4, 4),
    );
}

#[test]
fn tovolar_triggers_with_three_wolves_and_werewolves() {
    for (extra, night) in [(2, true), (1, false)] {
        // P1 casts a spell on their turn, so it stays day into P0's upkeep.
        let mut b = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[TOVOLAR_DIRE_OVERLORD_TOVOLAR_THE_MIDNIGHT_SCOURGE])
            .day_night(DayNight::Day)
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .library(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[FOREST, FOREST, FOREST]);
        for _ in 0..extra {
            b = b.battlefield(P0, &[HOUND_TAMER_UNTAMED_PUP]);
        }
        let s = b.build();
        let s = resolve_top(&cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |n| {
            n.turn.active_player == P0 && n.turn.step == Step::Upkeep && n.priority.is_some()
        });
        // The upkeep trigger exists only with three Wolves and/or Werewolves.
        assert_eq!(!s.stack.is_empty(), night, "{extra} others");
        let s = settle(&s);
        let expected = if night {
            DayNight::Night
        } else {
            DayNight::Day
        };
        assert_eq!(s.day_night, Some(expected));
    }
}

#[test]
fn tovolar_the_midnight_scourge_pumps_a_wolf() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TOVOLAR_DIRE_OVERLORD_TOVOLAR_THE_MIDNIGHT_SCOURGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .day_night(DayNight::Night)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = s
        .find_on_battlefield(P0, &TOVOLAR_DIRE_OVERLORD_TOVOLAR_THE_MIDNIGHT_SCOURGE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, t, "gets +X/+0");
    assert!(
        activate_x(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            2
        )
        .is_err(),
        "not a Wolf"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(t)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert_eq!(s.power(t), Some(6));
    assert!(s.has_keyword(t, Keyword::Trample));
}

#[test]
fn light_up_the_night_flashback_removes_x_loyalty_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHT_UP_THE_NIGHT])
        .battlefield(P0, &[LILIANA_OF_THE_VEIL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_graveyard(P0, &LIGHT_UP_THE_NIGHT).unwrap();
    let liliana = s.find_on_battlefield(P0, &LILIANA_OF_THE_VEIL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let loyalty = s.object(liliana).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty, 3);
    let flashback = |x: u32, n: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(giant)])
                .payment(Payment {
                    alternative: Some(AlternativeCost::Flashback),
                    additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                        liliana,
                        CounterKind::Loyalty,
                        n,
                    )])],
                    ..Payment::from_pool()
                })
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(flashback(0, 0).is_err(), "X can't be 0 with flashback");
    assert!(flashback(2, 1).is_err(), "exactly X counters");
    let s = resolve_top(&flashback(2, 2).unwrap());
    assert_eq!(s.object(liliana).unwrap().counter(&CounterKind::Loyalty), 1);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "X plus 1 = 3 damage to the 3/3"
    );
    assert!(
        s.find_in_graveyard(P0, &LIGHT_UP_THE_NIGHT).is_none(),
        "exiled"
    );
}

#[test]
fn light_up_the_night_deals_x_to_a_player() {
    let s = Scenario::new()
        .hand(P0, &[LIGHT_UP_THE_NIGHT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &LIGHT_UP_THE_NIGHT).unwrap();
    let life = s.player(P1).life;
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .x(2)
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, life - 2);
}

// ----- The Adversaries (pay any number of times) -----------------------------------------

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Pays the entering trigger's cost `times` times.
fn pay_times(s: &GameState, times: u32) -> GameState {
    pay(s, P0, Some(Payment::from_pool().times(times)))
}

#[test]
fn bloodthirsty_adversary_recasts_cheap_spells_for_free() {
    let s = Scenario::new()
        .hand(P0, &[BLOODTHIRSTY_ADVERSARY])
        .graveyard(P0, &[LIGHTNING_BOLT, DIVINE_RESILIENCE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOODTHIRSTY_ADVERSARY,
        vec![],
        Payment::from_pool(),
    ));
    let adv = s.find_on_battlefield(P0, &BLOODTHIRSTY_ADVERSARY).unwrap();
    assert!(s.has_keyword(adv, Keyword::Haste));
    let s = resolve_top(&s);
    let s = pay_times(&s, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    assert_eq!(counters_on(&s, adv), 1);
    assert!(s.pending.is_some(), "the copy may be cast");
}

/// Neonate's Rush: "if you control a Vampire" counts a noncreature
/// Vampire permanent (a changeling artifact).
#[test]
fn neonates_rush_costs_less_with_a_noncreature_vampire() {
    let s = Scenario::new()
        .hand(P0, &[NEONATES_RUSH])
        .battlefield(P0, &[FIRDOCH_CORE])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEONATES_RUSH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
}
