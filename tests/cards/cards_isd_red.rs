//! Behaviour tests for the red Innistrad (ISD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Ancient Grudge: destroy target artifact; flashback {G}.
#[test]
fn ancient_grudge_destroys_an_artifact_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[ANCIENT_GRUDGE])
        .battlefield(P1, &[SOL_RING, SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ANCIENT_GRUDGE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let rings = s.find_all_on_battlefield(P1, &SOL_RING);
    let s = settle(&cast(
        &s,
        P0,
        &ANCIENT_GRUDGE,
        vec![Target::Object(rings[0])],
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P1, &SOL_RING).len(), 1);
    let card = s.find_in_graveyard(P0, &ANCIENT_GRUDGE).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(rings[1])], flashback()).unwrap());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_in_graveyard(P0, &ANCIENT_GRUDGE).is_none());
}

/// Ashmouth Hound: deals 1 damage to the creature that blocks it or that it
/// blocks.
#[test]
fn ashmouth_hound_pings_the_creature_it_fights() {
    // Blocked by Bears: the trigger resolves before damage.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASHMOUTH_HOUND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let hound = s.find_on_battlefield(P0, &ASHMOUTH_HOUND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[hound], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, hound);
    let s = settle(&s);
    assert_eq!(s.object(bears).unwrap().damage, 1);

    // The Hound blocks an attacker.
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASHMOUTH_HOUND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let hound = s.find_on_battlefield(P0, &ASHMOUTH_HOUND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, hound, bears);
    let s = settle(&s);
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Balefire Dragon: combat damage to a player is dealt to each creature
/// that player controls.
#[test]
fn balefire_dragon_burns_the_defenders_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BALEFIRE_DRAGON, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let dragon = s.find_on_battlefield(P0, &BALEFIRE_DRAGON).unwrap();
    let s = settle(&hit_unblocked(&s, dragon));
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(stats(&s, dragon), (Some(6), Some(6)));
}

/// Blasphemous Act: costs {1} less per creature; 13 damage to each creature.
#[test]
fn blasphemous_act_costs_less_and_wipes_the_board() {
    let s = Scenario::new()
        .hand(P0, &[BLASPHEMOUS_ACT])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .battlefield(
            P1,
            &[
                GRIZZLY_BEARS,
                BEAR_CUB,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BLASPHEMOUS_ACT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.permanents()
            .all(|o| !o.card.types.contains(&CardType::Creature))
    );
    // Without enough creatures it costs more.
    let s = Scenario::new()
        .hand(P0, &[BLASPHEMOUS_ACT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&s, P0, &BLASPHEMOUS_ACT, vec![], Payment::from_pool()).is_err());
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// P1's turn 2 at its end step, so the next upkeep is P0's (turn 3).
fn before_p0_upkeep() -> Scenario {
    Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// A turn-1 position with a werewolf (back face up when `back`) and bolts
/// for both players, libraries for both.
fn werewolf_position(card: &OracleId, back: bool) -> GameState {
    let sc = Scenario::new()
        .step(Step::End)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    if back {
        sc.battlefield_transformed(P0, std::slice::from_ref(card))
            .build()
    } else {
        sc.battlefield(P0, std::slice::from_ref(card)).build()
    }
}

fn bolt_face(s: &GameState, p: PlayerId) -> GameState {
    let other = if p == P0 { P1 } else { P0 };
    settle(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![Target::Player(other)],
        Payment::from_pool(),
    ))
}

/// Runs to the next turn's upkeep (resolving the werewolf trigger if it
/// triggered), stopping at the draw step.
fn next_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.number == 2 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
    });
    if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    }
}

/// The old-style werewolf pair: no spells transforms the front; two spells
/// by one player transform the back; one spell each (or none) doesn't.
fn check_werewolf(card: &OracleId, front_p: i32, back_p: i32) {
    let bf = |s: &GameState| s.find_on_battlefield(P0, card).unwrap();
    let s = werewolf_position(card, false);
    assert_eq!(s.power(bf(&s)), Some(front_p));
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s)), Some(back_p), "no spells");
    let s = bolt_face(&werewolf_position(card, false), P0);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s)), Some(front_p), "one spell");
    let s = bolt_face(&bolt_face(&werewolf_position(card, true), P0), P0);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s)), Some(front_p), "two spells");
    let mut s = bolt_face(&werewolf_position(card, true), P0);
    s.priority = Some(P1);
    let s = bolt_face(&s, P1);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s)), Some(back_p), "a spell each");
    let s = next_upkeep(&werewolf_position(card, true));
    assert_eq!(s.power(bf(&s)), Some(back_p), "no spells: stays");
}

/// Bloodcrazed Neonate: must attack; grows when it hits a player.
#[test]
fn bloodcrazed_neonate_attacks_each_combat_and_grows() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOODCRAZED_NEONATE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[BLOODCRAZED_NEONATE])
        .unknown_library(P0, 5)
        .build();
    let n = s.find_on_battlefield(P0, &BLOODCRAZED_NEONATE).unwrap();
    let s = settle(&hit_unblocked(&s, n));
    assert_eq!(stats(&s, n), (Some(3), Some(2)));
    assert_eq!(s.player(P1).life, 18);
}

/// Brimstone Volley: 3 damage, 5 with morbid.
#[test]
fn brimstone_volley_deals_five_with_morbid() {
    for (died, life) in [(false, 17), (true, 15)] {
        let s = Scenario::new()
            .hand(P0, &[BRIMSTONE_VOLLEY])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Red, 3)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &BRIMSTONE_VOLLEY,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).life, life, "morbid {died}");
    }
}

/// Burning Vengeance: casting a spell from the graveyard deals 2 damage.
#[test]
fn burning_vengeance_punishes_graveyard_casts_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BURNING_VENGEANCE])
        .graveyard(P0, &[GEISTFLAME])
        .hand(P0, &[GEISTFLAME])
        .mana(P0, ManaType::Red, 5)
        .build();
    // From hand: no trigger.
    let s = settle(&cast(
        &s,
        P0,
        &GEISTFLAME,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    // Flashback from the graveyard: the trigger asks for a target.
    let card = s.find_in_graveyard(P0, &GEISTFLAME).unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], flashback()).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Charmbreaker Devils: returns an instant or sorcery at your upkeep; +4/+0
/// when you cast one.
#[test]
fn charmbreaker_devils_recurs_spells_and_pumps() {
    let s = before_p0_upkeep()
        .battlefield(P0, &[CHARMBREAKER_DEVILS])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let d = s.find_on_battlefield(P0, &CHARMBREAKER_DEVILS).unwrap();
    assert_eq!(stats(&s, d), (Some(4), Some(4)));
    let s = Scenario::new()
        .battlefield(P0, &[CHARMBREAKER_DEVILS])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let d = s.find_on_battlefield(P0, &CHARMBREAKER_DEVILS).unwrap();
    assert_eq!(stats(&s, d), (Some(4), Some(4)), "a creature spell");
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, d), (Some(8), Some(4)));
}

/// Crossway Vampire: the target can't block this turn.
#[test]
fn crossway_vampire_stops_a_creature_from_blocking() {
    let s = Scenario::new()
        .hand(P0, &[CROSSWAY_VAMPIRE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CROSSWAY_VAMPIRE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mine], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(cub, mine)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs, mine)]).is_ok());
}

/// Curse of Stalked Prey: creatures dealing combat damage to the enchanted
/// player grow.
#[test]
fn curse_of_stalked_prey_grows_creatures_that_hit_the_player() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_STALKED_PREY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_STALKED_PREY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(plus(&s, bears), 1);
}

/// Curse of the Nightly Hunt: the enchanted player's creatures must attack.
#[test]
fn curse_of_the_nightly_hunt_forces_attacks() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_THE_NIGHTLY_HUNT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_THE_NIGHTLY_HUNT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

/// Desperate Ravings: draw two, discard one at random; flashback {2}{U}.
#[test]
fn desperate_ravings_draws_two_and_discards_at_random() {
    let s = Scenario::new()
        .hand(P0, &[DESPERATE_RAVINGS])
        .library(P0, &[FOREST, SHOCK, MURDER, MURDER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DESPERATE_RAVINGS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2, "Ravings and the discard");
    let card = s.find_in_graveyard(P0, &DESPERATE_RAVINGS).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &DESPERATE_RAVINGS).is_none());
}

/// Devil's Play: X damage; flashback {X}{R}{R}{R} with its own X.
#[test]
fn devils_play_deals_x_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[DEVILS_PLAY])
        .mana(P0, ManaType::Red, 9)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &DEVILS_PLAY,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let card = s.find_in_graveyard(P0, &DEVILS_PLAY).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .payment(flashback())
            .x(2)
            .build(),
    ));
    assert_eq!(s.player(P1).life, 15);
    assert!(s.find_in_graveyard(P0, &DEVILS_PLAY).is_none());
}

/// Falkenrath Marauders: flying, haste, two counters on combat damage.
#[test]
fn falkenrath_marauders_gets_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[FALKENRATH_MARAUDERS])
        .mana(P0, ManaType::Red, 5)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FALKENRATH_MARAUDERS,
        vec![],
        Payment::from_pool(),
    ));
    let m = s.find_on_battlefield(P0, &FALKENRATH_MARAUDERS).unwrap();
    assert!(s.has_keyword(m, Keyword::Flying) && s.has_keyword(m, Keyword::Haste));
    let s = settle(&hit_unblocked(&s, m));
    assert_eq!(plus(&s, m), 2);
    assert_eq!(stats(&s, m), (Some(4), Some(4)));
}

/// Feral Ridgewolf and Kessig Wolf: pump and first strike abilities.
#[test]
fn feral_ridgewolf_and_kessig_wolf_use_their_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[FERAL_RIDGEWOLF, KESSIG_WOLF])
        .mana(P0, ManaType::Red, 4)
        .build();
    let r = s.find_on_battlefield(P0, &FERAL_RIDGEWOLF).unwrap();
    let k = s.find_on_battlefield(P0, &KESSIG_WOLF).unwrap();
    assert!(s.has_keyword(r, Keyword::Trample));
    assert!(!s.has_keyword(k, Keyword::FirstStrike));
    let i = ability_index(&s, r, "+2/+0");
    let s = settle(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, r), (Some(3), Some(2)));
    let j = ability_index(&s, k, "first strike");
    let s = settle(&activate(&s, P0, k, j, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(k, Keyword::FirstStrike));
}

/// Geistflame: 1 damage; flashback {3}{R}.
#[test]
fn geistflame_pings_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[GEISTFLAME])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GEISTFLAME,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard(P0, &GEISTFLAME).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Player(P1)], flashback()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &GEISTFLAME).is_none());
}

/// Harvest Pyre: exile X cards from your graveyard, X damage (X may be 0).
#[test]
fn harvest_pyre_deals_damage_equal_to_the_cards_exiled() {
    let s = Scenario::new()
        .hand(P0, &[HARVEST_PYRE])
        .graveyard(P0, &[SHOCK, FOREST, MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ids: Vec<ObjectId> = [SHOCK, FOREST]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let s0 = settle(&cast(
        &s,
        P0,
        &HARVEST_PYRE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s0.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "X = 0"
    );
    let s2 = settle(&cast(
        &s,
        P0,
        &HARVEST_PYRE,
        vec![Target::Object(bears)],
        Payment {
            additional: ids.iter().map(|i| AdditionalCost::Exile(*i)).collect(),
            ..Payment::from_pool()
        },
    ));
    assert!(
        s2.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "X = 2"
    );
    assert_eq!(exiled_owned_by(&s2, P0).len(), 2);
}

/// Heretic's Punishment: damage equal to the greatest mana value milled.
#[test]
fn heretics_punishment_deals_the_greatest_milled_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[HERETICS_PUNISHMENT])
        .library(P0, &[SHOCK, SERRA_ANGEL, FOREST, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let h = s.find_on_battlefield(P0, &HERETICS_PUNISHMENT).unwrap();
    let i = ability_index(&s, h, "Choose any target");
    let s =
        settle(&activate(&s, P0, h, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).life, 15, "Serra Angel's mana value");
}

/// Infernal Plunge: sacrifice a creature, add {R}{R}{R}.
#[test]
fn infernal_plunge_sacrifices_a_creature_for_three_red() {
    let s = Scenario::new()
        .hand(P0, &[INFERNAL_PLUNGE, BRIMSTONE_VOLLEY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(&s, P0, &INFERNAL_PLUNGE, vec![], Payment::from_pool()).is_err(),
        "no creature sacrificed"
    );
    let s = settle(&cast(
        &s,
        P0,
        &INFERNAL_PLUNGE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = settle(&cast(
        &s,
        P0,
        &BRIMSTONE_VOLLEY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15, "morbid Volley, paid with RRR");
}

/// Into the Maw of Hell: destroy a land and deal 13 to a creature.
#[test]
fn into_the_maw_of_hell_hits_a_land_and_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[INTO_THE_MAW_OF_HELL])
        .battlefield(P1, &[FOREST, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &INTO_THE_MAW_OF_HELL,
        vec![Target::Object(forest), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Night Revelers: haste while an opponent controls a Human.
#[test]
fn night_revelers_has_haste_while_an_opponent_controls_a_human() {
    let check = |theirs: &[OracleId], mine: &[OracleId], haste: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[NIGHT_REVELERS])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        let n = s.find_on_battlefield(P0, &NIGHT_REVELERS).unwrap();
        assert_eq!(s.has_keyword(n, Keyword::Haste), haste);
    };
    check(&[DOOMED_TRAVELER], &[], true);
    check(&[GRIZZLY_BEARS], &[DOOMED_TRAVELER], false);
    check(&[], &[], false);
}

/// Nightbird's Clutches: up to two creatures can't block; flashback.
#[test]
fn nightbirds_clutches_stops_up_to_two_blockers() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTBIRDS_CLUTCHES])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &NIGHTBIRDS_CLUTCHES,
        vec![Target::Object(bears[0]), Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears[0], angel)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(cub, angel)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears[1], angel)]).is_ok());
}

/// Past in Flames: instants and sorceries in your graveyard gain flashback.
#[test]
fn past_in_flames_gives_flashback_to_instants_and_sorceries() {
    let s = Scenario::new()
        .hand(P0, &[PAST_IN_FLAMES])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(&s, P0, &PAST_IN_FLAMES, vec![], Payment::from_pool()));
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(&s, P0, bears, vec![], flashback()).is_err(),
        "creature cards don't gain flashback"
    );
    let s = settle(&cast_from(&s, P0, shock, vec![Target::Player(P1)], flashback()).unwrap());
    assert_eq!(s.player(P1).life, 18);
}

/// Rage Thrower: another creature dying deals 2 to target player.
#[test]
fn rage_thrower_pings_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGE_THROWER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    // It doesn't trigger on its own death.
    let s = Scenario::new()
        .battlefield(P0, &[RAGE_THROWER])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let r = s.find_on_battlefield(P0, &RAGE_THROWER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(r)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Rakish Heir: a Vampire you control hitting a player gets a counter.
#[test]
fn rakish_heir_grows_vampires_that_hit_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKISH_HEIR, ADANTO_VANGUARD])
        .unknown_library(P0, 5)
        .build();
    let v = s.find_on_battlefield(P0, &ADANTO_VANGUARD).unwrap();
    let s = settle(&hit_unblocked(&s, v));
    assert_eq!(plus(&s, v), 1);
    // A non-Vampire doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[RAKISH_HEIR, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&hit_unblocked(&s, b));
    assert_eq!(plus(&s, b), 0);
}

#[test]
fn hanweir_watchkeep_transforms_and_must_attack() {
    check_werewolf(&HANWEIR_WATCHKEEP_BANE_OF_HANWEIR, 1, 5);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[HANWEIR_WATCHKEEP_BANE_OF_HANWEIR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[HANWEIR_WATCHKEEP_BANE_OF_HANWEIR])
        .build();
    let w = s
        .find_on_battlefield(P0, &HANWEIR_WATCHKEEP_BANE_OF_HANWEIR)
        .unwrap();
    assert!(s.has_keyword(w, Keyword::Defender));
}

#[test]
fn instigator_gang_pumps_attackers() {
    check_werewolf(&INSTIGATOR_GANG_WILDBLOOD_PACK, 2, 5);
    for (back, bonus) in [(false, 1), (true, 3)] {
        let sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        let s = if back {
            sc.battlefield_transformed(P0, &[INSTIGATOR_GANG_WILDBLOOD_PACK])
        } else {
            sc.battlefield(P0, &[INSTIGATOR_GANG_WILDBLOOD_PACK])
        }
        .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert_eq!(s.power(bears), Some(2), "not attacking");
        let s = attack(&s, P0, &[bears], P1);
        assert_eq!(s.power(bears), Some(2 + bonus));
    }
}

#[test]
fn kruin_outlaw_transforms_into_a_double_striker() {
    check_werewolf(&KRUIN_OUTLAW_TERROR_OF_KRUIN_PASS, 2, 3);
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KRUIN_OUTLAW_TERROR_OF_KRUIN_PASS])
        .battlefield(P0, &[KRUIN_OUTLAW_TERROR_OF_KRUIN_PASS, GRIZZLY_BEARS])
        .build();
    let ids = s.find_all_on_battlefield(P0, &KRUIN_OUTLAW_TERROR_OF_KRUIN_PASS);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        ids.iter().all(|i| s.has_keyword(*i, Keyword::Menace)),
        "werewolves have menace"
    );
    assert!(!s.has_keyword(bears, Keyword::Menace));
    assert!(ids.iter().any(|i| s.has_keyword(*i, Keyword::DoubleStrike)));
    assert!(ids.iter().any(|i| s.has_keyword(*i, Keyword::FirstStrike)));
}

/// Riot Devils is a vanilla 2/3; Scourge of Geier Reach grows with your
/// opponents' creatures.
#[test]
fn scourge_of_geier_reach_counts_opposing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOURGE_OF_GEIER_REACH, RIOT_DEVILS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .build();
    let sc = s.find_on_battlefield(P0, &SCOURGE_OF_GEIER_REACH).unwrap();
    let devils = s.find_on_battlefield(P0, &RIOT_DEVILS).unwrap();
    assert_eq!(stats(&s, sc), (Some(6), Some(6)), "3 opposing creatures");
    assert_eq!(stats(&s, devils), (Some(2), Some(3)));
}

/// Rolling Temblor: 2 damage to each creature without flying; flashback.
#[test]
fn rolling_temblor_spares_fliers_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[ROLLING_TEMBLOR])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 9)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ROLLING_TEMBLOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(mine).unwrap().damage, 0);
    let card = s.find_in_graveyard(P0, &ROLLING_TEMBLOR).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert!(s.find_in_graveyard(P0, &ROLLING_TEMBLOR).is_none());
}

/// Skirsdag Cultist: {R}, {T}, sacrifice a creature: 2 damage.
#[test]
fn skirsdag_cultist_sacrifices_a_creature_to_deal_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SKIRSDAG_CULTIST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = s.find_on_battlefield(P0, &SKIRSDAG_CULTIST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, c, "2 damage to any target");
    let s = settle(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Traitorous Blood: steal, untap, trample and haste until end of turn.
#[test]
fn traitorous_blood_steals_untaps_and_gives_haste() {
    let s = Scenario::new()
        .hand(P0, &[TRAITOROUS_BLOOD])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TRAITOROUS_BLOOD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste) && s.has_keyword(bears, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert!(!s.has_keyword(bears, Keyword::Haste));
}

/// Vampiric Fury: Vampires you control only.
#[test]
fn vampiric_fury_pumps_your_vampires() {
    let s = Scenario::new()
        .hand(P0, &[VAMPIRIC_FURY])
        .battlefield(P0, &[ADANTO_VANGUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[ADANTO_VANGUARD])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &ADANTO_VANGUARD).unwrap();
    let theirs = s.find_on_battlefield(P1, &ADANTO_VANGUARD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let before = s.power(mine).unwrap();
    let s = settle(&cast(&s, P0, &VAMPIRIC_FURY, vec![], Payment::from_pool()));
    assert_eq!(s.power(mine), Some(before + 2));
    assert!(s.has_keyword(mine, Keyword::FirstStrike));
    assert_eq!(s.power(theirs), Some(before));
    assert!(!s.has_keyword(theirs, Keyword::FirstStrike));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
}

#[test]
fn red_werewolves_transform_with_the_spell_count() {
    check_werewolf(&RECKLESS_WAIF_MERCILESS_PREDATOR, 1, 3);
    check_werewolf(&TORMENTED_PARIAH_RAMPAGING_WEREWOLF, 3, 6);
    check_werewolf(&VILLAGE_IRONSMITH_IRONFANG, 1, 3);
    let s = Scenario::new()
        .battlefield(P0, &[VILLAGE_IRONSMITH_IRONFANG])
        .battlefield_transformed(P0, &[VILLAGE_IRONSMITH_IRONFANG])
        .build();
    for id in s.find_all_on_battlefield(P0, &VILLAGE_IRONSMITH_IRONFANG) {
        assert!(s.has_keyword(id, Keyword::FirstStrike));
    }
}

/// Curse of the Pierced Heart: each upkeep of the enchanted player, 1
/// damage to them, or to a planeswalker they control (its controller's
/// choice, not a target).
#[test]
fn curse_of_the_pierced_heart_pings_the_player_or_a_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_THE_PIERCED_HEART])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let loyalty = s.object(ajani).unwrap().counters[&CounterKind::Loyalty];
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_THE_PIERCED_HEART,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::DamageRecipient { .. },
            ..
        })
    ));
    let s = option(&s, P0, 1);
    assert_eq!(
        s.object(ajani).unwrap().counters[&CounterKind::Loyalty],
        loyalty - 1
    );
    assert_eq!(s.player(P1).life, 20);
}

/// Curse of the Pierced Heart: with no planeswalker, the player is dealt
/// the damage and nobody is asked.
#[test]
fn curse_of_the_pierced_heart_without_a_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_THE_PIERCED_HEART])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_THE_PIERCED_HEART,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 19);
}
