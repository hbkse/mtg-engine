//! Jumpstart 2022 (J22) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// +1/+1 counters on a permanent.
fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Ardoz, Cobbler of War: +2/+0 for itself and for each creature entering
/// under your control, the hasty Goblins it makes among them; not a land.
#[test]
fn ardoz_shoes_every_arrival() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARDOZ_COBBLER_OF_WAR, FOREST])
        .build();
    let s = resolve_top(&play(&s, P0, &ARDOZ_COBBLER_OF_WAR, vec![]));
    let ardoz = bf(&s, P0, &ARDOZ_COBBLER_OF_WAR);
    assert_eq!(pt(&s, ardoz), (3, 1));
    assert!(play_land(&s, P0, &FOREST).stack.is_empty());
    let s = use_ability(&s, P0, &ARDOZ_COBBLER_OF_WAR, "Create a 1/1", vec![]).unwrap();
    let s = resolve_top(&resolve_top(&s));
    let goblin = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != ardoz)
        .unwrap();
    assert_eq!(pt(&s, goblin), (3, 1));
    assert!(s.has_keyword(goblin, Keyword::Haste));
    assert_eq!(pt(&s, ardoz), (3, 1));
}

/// Ardoz makes Goblins only as a sorcery.
#[test]
fn ardoz_cobbles_at_sorcery_speed() {
    let s = plenty(Scenario::new(), P0)
        .step(Step::Upkeep)
        .battlefield(P0, &[ARDOZ_COBBLER_OF_WAR])
        .build();
    assert!(use_ability(&s, P0, &ARDOZ_COBBLER_OF_WAR, "Create a 1/1", vec![]).is_err());
}

/// Auntie Blyte: your own source's damage to you becomes counters; an
/// opponent's doesn't, and your damage to the opponent doesn't.
#[test]
fn auntie_blyte_learns_from_your_own_mistakes() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[AUNTIE_BLYTE_BAD_INFLUENCE])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let auntie = bf(&s, P0, &AUNTIE_BLYTE_BAD_INFLUENCE);
    let at_them = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(at_them.stack.is_empty());
    let theirs = act(&s, GameAction::pass(P0));
    let theirs = play(&theirs, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert!(theirs.stack.is_empty());
    let s = resolve_top(&play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(plus(&s, auntie), 3);
}

/// Auntie Blyte removes X counters for X damage to any target, no more than
/// it has.
#[test]
fn auntie_blyte_throws_her_counters() {
    let s = pool_for(Scenario::new(), P0, "{1}{R}")
        .battlefield(P0, &[AUNTIE_BLYTE_BAD_INFLUENCE])
        .counters(
            P0,
            &AUNTIE_BLYTE_BAD_INFLUENCE,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .build();
    let auntie = bf(&s, P0, &AUNTIE_BLYTE_BAD_INFLUENCE);
    let i = ability_index(&s, auntie, "Remove X");
    let throw = |x: u32| {
        activate_x(
            &s,
            P0,
            auntie,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            x,
        )
    };
    assert!(throw(4).is_err());
    let s = throw(2).unwrap();
    assert_eq!(plus(&s, auntie), 1);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// Coalborn Entity: a creature token, a player or a planeswalker, not a
/// nontoken creature or a noncreature token.
#[test]
fn coalborn_entity_scorches_tokens_players_and_planeswalkers() {
    let saproling =
        CardDefinition::creature_token("Saproling", &[Color::Green], &["Saproling"], 1, 1);
    let s = pool_for(Scenario::new(), P0, "{2}{R}")
        .battlefield(P0, &[COALBORN_ENTITY])
        .battlefield(P1, &[JACE_BELEREN, BEAR_CUB])
        .permanent(P1, saproling)
        .build();
    let token = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    let aim = |t: Target| use_ability(&s, P0, &COALBORN_ENTITY, "1 damage", vec![t]);
    assert!(aim(Target::Object(bf(&s, P1, &BEAR_CUB))).is_err());
    let hit = resolve_top(&aim(Target::Object(token)).unwrap());
    assert_eq!(hit.permanents_controlled_by(P1).len(), 2);
    let hit = resolve_top(&aim(Target::Player(P1)).unwrap());
    assert_eq!(hit.player(P1).life, 19);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let hit = resolve_top(&aim(Target::Object(jace)).unwrap());
    assert_eq!(hit.object(jace).unwrap().counter(&CounterKind::Loyalty), 2);
}

/// P0's Goblin Researcher has just exiled a Bear Cub; P0 has nine of each
/// mana this step and lands for later.
fn researched(top: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = pool_for(Scenario::new(), P0, "{3}{R}")
        .turn(2)
        .hand(P0, &[GOBLIN_RESEARCHER])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, BEAR_CUB])
        .library(P0, std::slice::from_ref(top))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &GOBLIN_RESEARCHER, vec![]));
    let card = exiled(&s, top);
    let goblin = bf(&s, P0, &GOBLIN_RESEARCHER);
    (s, goblin, card)
}

/// Goblin Researcher: the card can be played during any turn you attacked
/// with it, on a later turn too, in the postcombat main phase.
#[test]
fn goblin_researcher_plays_the_card_once_it_attacked() {
    let (s, goblin, card) = researched(&BEAR_CUB);
    let green = |s: &GameState| -> Payment {
        let forests: Vec<ObjectId> = s
            .permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
            .collect();
        Payment::tap(&forests)
    };
    assert!(cast_from(&s, P0, card, vec![], green(&s)).is_err());
    let my_attack = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.number > 2
                && s.turn.active_player == P0
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let main2 = |s: &GameState| advance_until(s, |s| s.turn.step == Step::PostcombatMain);
    let s = my_attack(&s);
    // Another creature attacking isn't enough.
    let other = main2(&attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1));
    assert!(cast_from(&other, P0, card, vec![], green(&other)).is_err());
    let s = main2(&attack(&s, P0, &[goblin], P1));
    let played = resolve_top(&cast_from(&s, P0, card, vec![], green(&s)).unwrap());
    assert!(played.exile.is_empty());
    // Not on a turn it didn't attack.
    let next = advance_until(&s, |now| {
        now.turn.number > s.turn.number + 1 && now.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&next, P0, card, vec![], green(&next)).is_err());
}

/// Goblin Researcher's ruling: the card (a land here) can be played even
/// after the Researcher that attacked has died.
#[test]
fn goblin_researcher_works_from_the_grave() {
    let (s, goblin, card) = researched(&MUTAVAULT);
    let s = advance_until(&s, |s| {
        s.turn.number > 2
            && s.turn.active_player == P0
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[goblin], P1);
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LIGHTNING_BOLT])
        .add_to(&s);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(goblin)]);
    assert!(s.find_in_graveyard(P0, &GOBLIN_RESEARCHER).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = act(&s, GameAction::play_land(P0, card).build());
    assert!(s.find_on_battlefield(P0, &MUTAVAULT).is_some());
}

/// Goblin Researcher: an opponent attacking with it isn't you attacking.
#[test]
fn goblin_researcher_asks_that_you_attacked() {
    let (s, goblin, card) = researched(&SHOCK);
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HARMLESS_OFFERING])
        .add_to(&s);
    let s = give_away(&s, P0, goblin);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[goblin], P0);
    let s = act(&s, GameAction::pass(P1));
    let shock = |s: &GameState| {
        let mountain = Payment::tap(&[bf(s, P0, &MOUNTAIN)]);
        cast_from(s, P0, card, vec![Target::Player(P1)], mountain)
    };
    assert!(shock(&s).is_err());
}

/// Mizzix, Replica Rider: a spell cast from the graveyard may be copied for
/// {1}{U/R}, with new targets; one from the hand triggers nothing.
#[test]
fn mizzix_copies_a_spell_from_the_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MIZZIX_REPLICA_RIDER])
        .hand(P0, &[THINK_TWICE])
        .graveyard(P0, &[THINK_TWICE])
        .unknown_library(P0, 9)
        .build();
    let from_hand = cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool());
    assert_eq!(from_hand.stack.len(), 1);
    let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![], flashback).unwrap();
    let asked = resolve_top(&s);
    let declined = pay(&asked, P0, None);
    assert_eq!(resolve_stack(&declined).player(P0).hand.len(), 2);
    let before = asked.player(P0).mana_pool.total();
    let paid = pay(&asked, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).mana_pool.total(), before - 2);
    assert_eq!(paid.stack.len(), 2);
    assert_eq!(resolve_stack(&paid).player(P0).hand.len(), 3);
}

/// Mizzix: a copied creature spell becomes a hasty token that's sacrificed
/// at your end step, while the card itself has neither.
#[test]
fn mizzix_makes_a_hasty_token_for_the_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MIZZIX_REPLICA_RIDER, ZASK_SKITTERING_SWARMLORD])
        .graveyard(P0, &[SWAMP_MOSQUITO])
        .build();
    let card = s.find_in_graveyard(P0, &SWAMP_MOSQUITO).unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&pay(&resolve_top(&s), P0, Some(Payment::from_pool())));
    let bugs = |s: &GameState, token: bool| -> Vec<ObjectId> {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| {
                let c = &s.object(*id).unwrap().card;
                c.name == "Swamp Mosquito" && c.is_token == token
            })
            .collect()
    };
    let (token, card) = (bugs(&s, true)[0], bugs(&s, false)[0]);
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(!s.has_keyword(card, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(bugs(&s, true).is_empty());
    assert_eq!(bugs(&s, false).len(), 1);
}

/// Plundering Predator: discard to draw, or keep your hand.
#[test]
fn plundering_predator_rummages() {
    let s = pool_for(Scenario::new(), P0, "{4}{R}")
        .hand(P0, &[PLUNDERING_PREDATOR, FOREST, ISLAND])
        .unknown_library(P0, 3)
        .build();
    let asked = resolve_top(&play(&s, P0, &PLUNDERING_PREDATOR, vec![]));
    let forest = asked.find_in_hand(P0, &FOREST).unwrap();
    let kept = choose(&asked, P0, vec![]);
    assert_eq!(kept.player(P0).library.len(), 3);
    let s = choose(&asked, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Daring Piracy: a 1/1 red Pirate with menace and haste each combat, exiled
/// at the beginning of the next end step.
#[test]
fn daring_piracy_hires_a_pirate_for_the_turn() {
    let s = Scenario::new().battlefield(P0, &[DARING_PIRACY]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let pirate = s.find_on_battlefield_named(P0, "Pirate Token").unwrap();
    assert_eq!(pt(&s, pirate), (1, 1));
    assert!(s.has_keyword(pirate, Keyword::Menace) && s.has_keyword(pirate, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.object(pirate).is_none());
}

/// Brazen Cannonade: 2 damage for each attacking creature of yours that
/// dies; after an attack, the top card is playable until the end of combat
/// on your next turn.
#[test]
fn brazen_cannonade_fires_and_reloads() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRAZEN_CANNONADE, GRIZZLY_BEARS, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[SHOCK, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = block(&s, P1, bf(&s, P1, &HILL_GIANT), bears);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    let shock = exiled(&s, &SHOCK);
    let may = |s: &GameState| {
        let mana = Payment::tap(&[bf(s, P0, &MOUNTAIN)]);
        cast_from(s, P0, shock, vec![Target::Player(P1)], mana).is_ok()
    };
    assert!(may(&s));
    let turn = s.turn.number;
    let at = |s: &GameState, step: Step| {
        advance_until(s, |s| {
            s.turn.number == turn + 2 && s.turn.step == step && s.priority == Some(P0)
        })
    };
    let s = at(&s, Step::EndOfCombat);
    assert!(may(&s));
    let s = at(&s, Step::PostcombatMain);
    assert!(!may(&s));
    // It didn't attack this turn: no second card.
    assert!(s.stack.is_empty());
}

/// Ogre Battlecaster: "you may cast target instant or sorcery card from your
/// graveyard by paying {R}{R} in addition to its other costs", exiled
/// instead of a graveyard; "when you cast that spell, this creature gets
/// +X/+0 until end of turn, where X is that spell's mana value".
#[test]
fn ogre_battlecaster_recasts_a_spell_for_more() {
    let attacking = |red: u32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[OGRE_BATTLECASTER])
            .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
            .mana(P0, ManaType::Red, red)
            .build();
        let ogre = bf(&s, P0, &OGRE_BATTLECASTER);
        let s = attack(&s, P0, &[ogre], P1);
        let card = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
        let bolt = card(&LIGHTNING_BOLT);
        let cub = GameAction::ChooseTargets {
            player: P0,
            targets: vec![card(&BEAR_CUB)],
        };
        assert!(apply(&s, cub, &ApplyFlags::NONE).is_err());
        let s = resolve_top(&choose_targets(&s, P0, vec![bolt]));
        (s, ogre)
    };
    let bolted = |s: &GameState| {
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        cast_from(s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool())
    };
    let (s, ogre) = attacking(3);
    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty());
    assert_eq!(pt(&declined, ogre), (3, 3));
    let s = bolted(&s).unwrap();
    assert_eq!(
        s.stack.len(),
        2,
        "the spell, and \"when you cast that spell\""
    );
    let s = resolve_top(&s);
    assert_eq!(pt(&s, ogre), (4, 3));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &LIGHTNING_BOLT);
    let (s, _) = attacking(2);
    assert!(bolted(&s).is_err(), "not enough for {{R}}{{R}} too");
}
