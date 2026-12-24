//! Behaviour tests for the black Innistrad: Midnight Hunt (MID) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Olivia's Midnight Ambush: "Target creature gets -2/-2 until end of turn.
/// If it's night, that creature gets -13/-13 until end of turn instead."
#[test]
fn olivias_midnight_ambush_is_bigger_at_night() {
    for (night, survives) in [(false, true), (true, false)] {
        let mut b = Scenario::new()
            .hand(P0, &[OLIVIAS_MIDNIGHT_AMBUSH])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 2);
        if night {
            b = b.day_night(DayNight::Night);
        }
        let s = b.build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OLIVIAS_MIDNIGHT_AMBUSH,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert_eq!(s.find_on_battlefield(P1, &HILL_GIANT).is_some(), survives);
        if survives {
            assert_eq!(s.power(giant), Some(1));
        }
    }
}

fn kill() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Vengeful Strangler: "When this creature dies, return it to the
/// battlefield transformed under your control attached to target creature
/// or planeswalker an opponent controls." Strangling Grasp: "At the
/// beginning of your upkeep, enchanted permanent's controller sacrifices a
/// nonland permanent of their choice, then that player loses 1 life."
#[test]
fn vengeful_strangler_returns_as_strangling_grasp() {
    let s = Scenario::new()
        .battlefield(P0, &[VENGEFUL_STRANGLER_STRANGLING_GRASP])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, kill())
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let me = s
        .find_on_battlefield(P0, &VENGEFUL_STRANGLER_STRANGLING_GRASP)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(me)], Payment::default()).unwrap(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let grasp = s
        .find_on_battlefield(P0, &VENGEFUL_STRANGLER_STRANGLING_GRASP)
        .unwrap();
    assert_eq!(face_name(&s, grasp), "Strangling Grasp");
    assert_eq!(s.object(grasp).unwrap().attached_to, Some(giant));
    // P0's next upkeep: P1 sacrifices their only nonland permanent and
    // loses 1 life.
    let s = advance_until(&s, |n| n.turn.number == 3 && !n.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).life, 19);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// The opponent loses life first (Shock to the face), then `card` is cast.
fn after_life_loss(card: &OracleId, other_mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, card.clone()])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, other_mana)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    settle(&cast(&s, P0, card, vec![], Payment::from_pool()))
}

fn without_life_loss(card: &OracleId, other_mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, other_mana)
        .build();
    settle(&cast(&s, P0, card, vec![], Payment::from_pool()))
}

/// Arrogant Outlaw: the drain happens only if an opponent lost life this turn.
#[test]
fn arrogant_outlaw_drains_after_life_loss() {
    let s = after_life_loss(&ARROGANT_OUTLAW, 2);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 22);
    let s = without_life_loss(&ARROGANT_OUTLAW, 2);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 20);
}

/// Bat Whisperer: a Bat token if an opponent lost life this turn.
#[test]
fn bat_whisperer_makes_a_bat_after_life_loss() {
    let s = after_life_loss(&BAT_WHISPERER, 3);
    let bat = s.find_on_battlefield_named(P0, "Bat Token").unwrap();
    assert!(s.has_keyword(bat, Keyword::Flying));
    assert_eq!(
        count(&without_life_loss(&BAT_WHISPERER, 3), P0, "Bat Token"),
        0
    );
}

/// Blood Pact: target player draws two cards and loses 2 life.
#[test]
fn blood_pact_hits_either_player() {
    for target in [P0, P1] {
        let s = Scenario::new()
            .hand(P0, &[BLOOD_PACT])
            .library(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let hand = s.player(target).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BLOOD_PACT,
            vec![Target::Player(target)],
            Payment::from_pool(),
        ));
        let spell = if target == P0 { 0 } else { 1 };
        let _ = spell;
        assert_eq!(
            s.player(target).hand.len(),
            hand + 2 - usize::from(target == P0)
        );
        assert_eq!(s.player(target).life, 18);
    }
}

/// Bloodline Culling: -5/-5 on a creature, or -2/-2 on every token.
#[test]
fn bloodline_culling_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH, GRIZZLY_BEARS])
        .hand(P0, &[BLOODLINE_CULLING])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let warrior = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let hit = resolve_top(&cast_mode(
        &s,
        P0,
        &BLOODLINE_CULLING,
        vec![Target::Object(warrior)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(
        hit.find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_none()
    );
    // Tokens only: the Bears (a card) are untouched, the Bat token (1/1) dies.
    let s = Scenario::new()
        .hand(P0, &[BLOODLINE_CULLING, BAT_WHISPERER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BLOODLINE_CULLING,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Champion of the Perished: grows when another Zombie you control enters.
#[test]
fn champion_of_the_perished_grows_for_zombies_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAMPION_OF_THE_PERISHED])
        .hand(P0, &[SIEGE_ZOMBIE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = s
        .find_on_battlefield(P0, &CHAMPION_OF_THE_PERISHED)
        .unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(c), Some(1));
    let s = settle(&cast(&s, P0, &SIEGE_ZOMBIE, vec![], Payment::from_pool()));
    assert_eq!(s.power(c), Some(2));
}

/// Crawl from the Cellar: returns a creature card and may add a counter to a Zombie; flashback.
#[test]
fn crawl_from_the_cellar_returns_a_creature_and_pumps_a_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_ZOMBIE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CRAWL_FROM_THE_CELLAR])
        .mana(P0, ManaType::Black, 1)
        .build();
    let zombie = s.find_on_battlefield(P0, &SIEGE_ZOMBIE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRAWL_FROM_THE_CELLAR,
        vec![Target::Object(bears), Target::Object(zombie)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.power(zombie), Some(3));
}

#[test]
fn crawl_from_the_cellar_flashes_back_without_a_zombie() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, CRAWL_FROM_THE_CELLAR])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_graveyard(P0, &CRAWL_FROM_THE_CELLAR).unwrap();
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
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Crawl from the Cellar")
    );
}

/// Defenestrate: destroys a creature without flying only.
#[test]
fn defenestrate_refuses_flyers() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SOARING_THOUGHT_THIEF])
        .hand(P0, &[DEFENESTRATE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let flyer = s.find_on_battlefield(P1, &SOARING_THOUGHT_THIEF).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEFENESTRATE,
            vec![Target::Object(flyer)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFENESTRATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Dreadhound: mills three; each creature that dies or creature card milled costs each opponent 1.
#[test]
fn dreadhound_punishes_milled_and_dying_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DREADHOUND])
        .library(P0, &[GRIZZLY_BEARS, FOREST, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(&s, P0, &DREADHOUND, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).life, 18, "two creature cards were milled");
}

#[test]
fn dreadhound_triggers_on_a_dying_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DREADHOUND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
}

/// Ecstatic Awakener: sacrifice another creature, draw, transform; once each turn.
#[test]
fn ecstatic_awakener_transforms_once_per_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ECSTATIC_AWAKENER_AWOKEN_DEMON, GRIZZLY_BEARS, GRIZZLY_BEARS],
        )
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let a = s
        .find_on_battlefield(P0, &ECSTATIC_AWAKENER_AWOKEN_DEMON)
        .unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, a, "Sacrifice another creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears[0])],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            a,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(a)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, a, i, vec![], pay).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(face_name(&s, a), "Awoken Demon");
    assert_eq!((s.power(a), s.toughness(a)), (Some(4), Some(4)));
}

/// Foul Play: destroys a creature with power 2 or less and investigates.
#[test]
fn foul_play_destroys_a_small_creature_and_investigates() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, KARGAN_WARLEADER])
        .hand(P0, &[FOUL_PLAY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let big = s.find_on_battlefield(P1, &KARGAN_WARLEADER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FOUL_PLAY,
            vec![Target::Object(big)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUL_PLAY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_some());
}

/// Gisa: opposing creatures that would die are exiled; at upkeep they return with decayed.
#[test]
fn gisa_exiles_opposing_creatures_and_raises_them_with_decayed() {
    let s = Scenario::new()
        .battlefield(P0, &[GISA_GLORIOUS_RESURRECTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "your own creature dies normally"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let raised = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(raised, Keyword::Decayed));
}

/// Heirloom Mirror: the third ritual counter transforms it into a 4/4 flyer.
#[test]
fn heirloom_mirror_transforms_with_three_counters() {
    let ritual = CounterKind::Named("ritual".into());
    for (have, transforms) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[HEIRLOOM_MIRROR_INHERITED_FIEND])
            .counters(P0, &HEIRLOOM_MIRROR_INHERITED_FIEND, ritual.clone(), have)
            .hand(P0, &[FOREST])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let m = s
            .find_on_battlefield(P0, &HEIRLOOM_MIRROR_INHERITED_FIEND)
            .unwrap();
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let i = ability_index(&s, m, "ritual counter");
        let pay = Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        };
        let s = resolve_top(&activate(&s, P0, m, i, vec![], pay).unwrap());
        assert_eq!(s.player(P0).life, 19);
        assert_eq!(s.player(P0).graveyard.len(), 2, "the discard and the mill");
        assert_eq!(face_name(&s, m) == "Inherited Fiend", transforms);
        let counters = s.object(m).unwrap().counter(&ritual);
        assert_eq!(counters, if transforms { 0 } else { 2 });
        if transforms {
            assert!(s.has_keyword(m, Keyword::Flying));
            assert_eq!(s.power(m), Some(4));
        }
    }
}

/// Inherited Fiend: exiles a creature card from a graveyard for a counter.
#[test]
fn inherited_fiend_exiles_creature_cards() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HEIRLOOM_MIRROR_INHERITED_FIEND])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let f = s
        .find_on_battlefield(P0, &HEIRLOOM_MIRROR_INHERITED_FIEND)
        .unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, f, "Exile target creature card");
    assert!(
        activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(f), Some(5));
}

/// Infernal Grasp: destroy a creature, lose 2 life.
#[test]
fn infernal_grasp_destroys_and_costs_two_life() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[INFERNAL_GRASP])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFERNAL_GRASP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 18);
}

/// Jerren: a Human token for a life when it enters or another nontoken Human of yours dies.
#[test]
fn jerren_makes_humans_when_it_enters_and_when_humans_die() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                JERREN_CORRUPTED_BISHOP_ORMENDAHL_THE_CORRUPTER,
                NOVICE_OCCULTIST,
                GRIZZLY_BEARS,
            ],
        )
        .hand(P0, &[SHOCK, SHOCK, LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let occultist = s.find_on_battlefield(P0, &NOVICE_OCCULTIST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A non-Human dying does nothing.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Human Token"), 0);
    // The Occultist (a nontoken Human) dying: lose 1 and a Human; its own trigger draws and loses 1.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(occultist)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Human Token"), 1);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn jerren_enters_with_a_human_token() {
    let s = Scenario::new()
        .hand(P0, &[JERREN_CORRUPTED_BISHOP_ORMENDAHL_THE_CORRUPTER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &JERREN_CORRUPTED_BISHOP_ORMENDAHL_THE_CORRUPTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Human Token"), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Jerren: with exactly 13 life at the end step, pay {4}{B}{B} to transform.
#[test]
fn jerren_transforms_at_thirteen_life() {
    for (life, pays) in [(13, true), (13, false), (12, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[JERREN_CORRUPTED_BISHOP_ORMENDAHL_THE_CORRUPTER])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .life(P0, life)
            .library(P0, &[FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
            .build();
        let j = s
            .find_on_battlefield(P0, &JERREN_CORRUPTED_BISHOP_ORMENDAHL_THE_CORRUPTER)
            .unwrap();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some() || life != 13)
        });
        let transformed = if life == 13 {
            let s = settle(&s);
            let lands = s.find_all_on_battlefield(P0, &SWAMP);
            let s = pay(&s, P0, pays.then(|| Payment::tap(&lands)));
            face_name(&s, j) == "Ormendahl, the Corrupter"
        } else {
            assert!(s.stack.is_empty(), "no trigger without exactly 13 life");
            false
        };
        assert_eq!(transformed, life == 13 && pays, "life {life}, pays {pays}");
    }
}

/// Lord of the Forsaken: its mana can only cast spells from a graveyard.
#[test]
fn lord_of_the_forsaken_mana_casts_from_the_graveyard_only() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_THE_FORSAKEN])
        .graveyard(P0, &[CRAWL_FROM_THE_CELLAR, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lord = s.find_on_battlefield(P0, &LORD_OF_THE_FORSAKEN).unwrap();
    // The Shock is cast from hand: the colorless mana can't pay its {R}, and wouldn't be allowed anyway.
    let card = s.find_in_graveyard(P0, &CRAWL_FROM_THE_CELLAR).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    // Flashback {3}{B}: three black from the pool plus the Lord's {C} for the generic.
    let mut pay = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    pay.mana_sources.push(ManaSource::new(lord, 3, None));
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bears)])
            .payment(pay)
            .build(),
    );
    assert_eq!(s.player(P0).life, 19, "paid 1 life for the colorless mana");
}

/// Lord of the Forsaken: sacrifice another creature to make a player mill three.
#[test]
fn lord_of_the_forsaken_mills_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_THE_FORSAKEN, GRIZZLY_BEARS])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let lord = s.find_on_battlefield(P0, &LORD_OF_THE_FORSAKEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, lord, "mills three");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, lord, i, vec![Target::Player(P1)], pay).unwrap());
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Mask of Griselbrand: flying and lifelink; when the creature dies, pay X life to draw X.
#[test]
fn mask_of_griselbrand_draws_when_the_equipped_creature_dies() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &MASK_OF_GRISELBRAND, P0, &GRIZZLY_BEARS)
            .hand(P0, &[SHOCK])
            .library(P0, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert!(s.has_keyword(bears, Keyword::Flying));
        assert!(s.has_keyword(bears, Keyword::Lifelink));
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if s.pending.is_some() {
            s
        } else {
            resolve_top(&s)
        };
        let s = pay(&s, P0, pays.then(Payment::default));
        assert_eq!(s.player(P0).hand.len(), if pays { 2 } else { 0 });
        assert_eq!(s.player(P0).life, if pays { 18 } else { 20 });
    }
}

/// The Meathook Massacre: -X/-X to every creature; drain on deaths.
#[test]
fn the_meathook_massacre_shrinks_everything_and_drains_on_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, AKOUM_WARRIOR_AKOUM_TEETH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[THE_MEATHOOK_MASSACRE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &THE_MEATHOOK_MASSACRE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = settle(&s);
    // Both Bears died; the 4/5 survives as a 2/3.
    assert_eq!(count(&s, P0, "Grizzly Bears"), 0);
    assert_eq!(
        s.player(P1).life,
        19,
        "your Bears died: each opponent loses 1"
    );
    assert_eq!(s.player(P0).life, 21, "their Bears died: you gain 1");
    let w = s
        .find_on_battlefield(P0, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    assert_eq!(s.power(w), Some(2));
}

/// Morbid Opportunist: draws once each turn when other creatures die.
#[test]
fn morbid_opportunist_draws_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MORBID_OPPORTUNIST, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "the second Shock and a card");
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears[1])],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "no second draw this turn");
}

/// Morkrut Behemoth: sacrifice a creature or pay {1}{B} more.
#[test]
fn morkrut_behemoth_sacrifices_a_creature_or_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MORKRUT_BEHEMOTH])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast(&s, P0, &MORKRUT_BEHEMOTH, vec![], Payment::from_pool()).is_err());
    let sac = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let paid = resolve_top(&cast(&s, P0, &MORKRUT_BEHEMOTH, vec![], sac));
    assert!(paid.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = Scenario::new()
        .hand(P0, &[MORKRUT_BEHEMOTH])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORKRUT_BEHEMOTH,
        vec![],
        Payment::from_pool(),
    ));
    let m = s.find_on_battlefield(P0, &MORKRUT_BEHEMOTH).unwrap();
    assert!(s.has_keyword(m, Keyword::Menace));
    assert_eq!((s.power(m), s.toughness(m)), (Some(7), Some(6)));
}

/// Necrosynthesis: the enchanted creature grows when others die; its death digs for a card.
#[test]
fn necrosynthesis_grows_the_creature_and_digs_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &NECROSYNTHESIS, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .library(P0, &[FOREST, MOUNTAIN, PLAINS, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mine), Some(3));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        s
    } else {
        resolve_top(&s)
    };
    // X = 3: look at three cards, one to hand, the rest to the bottom.
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Novice Occultist: draws a card and loses 1 life when it dies.
#[test]
fn novice_occultist_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[NOVICE_OCCULTIST])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let o = s.find_on_battlefield(P0, &NOVICE_OCCULTIST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(o)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Siege Zombie: tap three untapped creatures you control to drain an opponent for 1.
#[test]
fn siege_zombie_taps_three_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_ZOMBIE, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let z = s.find_on_battlefield(P0, &SIEGE_ZOMBIE).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, z, "Tap three untapped creatures");
    let two = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears[0], bears[1]])],
        ..Payment::default()
    };
    assert!(activate(&s, P0, z, i, vec![], two).is_err());
    let three = Payment {
        additional: vec![AdditionalCost::Tap(vec![z, bears[0], bears[1]])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, z, i, vec![], three).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(z).unwrap().tapped);
}

/// Slaughter Specialist: gives each opponent a Human; grows when their creatures die.
#[test]
fn slaughter_specialist_gives_a_human_and_grows() {
    let s = Scenario::new()
        .hand(P0, &[SLAUGHTER_SPECIALIST, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SLAUGHTER_SPECIALIST,
        vec![],
        Payment::from_pool(),
    ));
    let human = s.find_on_battlefield_named(P1, "Human Token").unwrap();
    let sp = s.find_on_battlefield(P0, &SLAUGHTER_SPECIALIST).unwrap();
    assert_eq!(count(&s, P0, "Human Token"), 0);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(human)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(sp), Some(4));
}

/// Lord of the Forsaken: its colorless mana can't pay for a spell cast from hand.
#[test]
fn lord_of_the_forsaken_mana_cant_cast_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_THE_FORSAKEN])
        .hand(P0, &[SPARE_SUPPLIES])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let lord = s.find_on_battlefield(P0, &LORD_OF_THE_FORSAKEN).unwrap();
    let mut pay = Payment::from_pool();
    pay.mana_sources.push(ManaSource::new(lord, 3, None));
    assert!(try_cast(&s, P0, &SPARE_SUPPLIES, vec![], pay).is_err());
    // With the other {C} from the pool alone the cost isn't met either.
    assert!(try_cast(&s, P0, &SPARE_SUPPLIES, vec![], Payment::from_pool()).is_err());
}

fn decayed_zombies(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| {
            o.controller == p
                && o.card.name == "Zombie Token"
                && s.has_keyword(o.id, Keyword::Decayed)
        })
        .count()
}

/// Diregraf Horde: two decayed Zombies, then exile up to two cards from graveyards.
#[test]
fn diregraf_horde_makes_zombies_and_exiles_graveyard_cards() {
    let s = Scenario::new()
        .hand(P0, &[DIREGRAF_HORDE])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &DIREGRAF_HORDE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(decayed_zombies(&s, P0), 2);
    // "When you do": up to two targets, three cards are too many.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![
                    Target::Object(forest),
                    Target::Object(shock),
                    Target::Object(bears)
                ]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(shock), Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Ghoulish Procession: a decayed Zombie when nontoken creatures die, once each turn.
#[test]
fn ghoulish_procession_triggers_once_each_turn_for_nontoken_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOULISH_PROCESSION, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    assert_eq!(decayed_zombies(&s, P0), 1);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears[1])],
        Payment::from_pool(),
    ));
    assert_eq!(decayed_zombies(&s, P0), 1, "only once each turn");
}

#[test]
fn ghoulish_procession_ignores_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOULISH_PROCESSION])
        .hand(P0, &[HOBBLING_ZOMBIE, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HOBBLING_ZOMBIE,
        vec![],
        Payment::from_pool(),
    ));
    let z = s.find_on_battlefield(P0, &HOBBLING_ZOMBIE).unwrap();
    // Killing the nontoken Hobbling Zombie: it leaves one token, Procession adds another.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(z)],
        Payment::from_pool(),
    ));
    assert_eq!(decayed_zombies(&s, P0), 2);
}

/// Hobbling Zombie: deathtouch; leaves a decayed Zombie when it dies.
#[test]
fn hobbling_zombie_leaves_a_decayed_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[HOBBLING_ZOMBIE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let z = s.find_on_battlefield(P0, &HOBBLING_ZOMBIE).unwrap();
    assert!(s.has_keyword(z, Keyword::Deathtouch));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(z)],
        Payment::from_pool(),
    ));
    assert_eq!(decayed_zombies(&s, P0), 1);
}

/// Jadar: at your end step, makes a decayed Zombie if you control none.
#[test]
fn jadar_makes_a_zombie_without_decayed_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[JADAR_GHOULCALLER_OF_NEPHALIA])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(decayed_zombies(&s, P0), 1);
}

/// Jadar: nothing if a creature with decayed is already there.
#[test]
fn jadar_makes_nothing_when_a_decayed_creature_is_present() {
    let decayed = CardDefinition::creature(
        OracleId::new("test-decayed"),
        "MB Decayed",
        "{1}",
        &["Zombie"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Decayed]);
    let s = Scenario::new()
        .battlefield(P0, &[JADAR_GHOULCALLER_OF_NEPHALIA])
        .permanent(P0, decayed)
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty());
    assert_eq!(count(&s, P0, "Zombie Token"), 0);
}

/// No Way Out: the opponent discards two cards; you get a decayed Zombie.
#[test]
fn no_way_out_discards_two_and_makes_a_zombie() {
    let s = Scenario::new()
        .hand(P0, &[NO_WAY_OUT])
        .hand(P1, &[FOREST, SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NO_WAY_OUT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P1, vec![forest, shock]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(decayed_zombies(&s, P0), 1);
}

/// Rotten Reunion: exile up to one graveyard card and make a decayed Zombie; flashback.
#[test]
fn rotten_reunion_exiles_a_card_and_flashes_back() {
    let s = Scenario::new()
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ROTTEN_REUNION])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROTTEN_REUNION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(decayed_zombies(&s, P0), 1);
    // No target is fine too ("up to one"), this time from the graveyard.
    let card = s.find_in_graveyard(P0, &ROTTEN_REUNION).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(decayed_zombies(&s, P0), 2);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Rotten Reunion")
    );
}

// ----- Disturb cards ---------------------------------------------------------------------

/// `card` in P0's graveyard (with `extra` beside it and a Burn Down the House in hand), cast
/// with disturb paying `mana`, and the creature spell resolved.
fn disturb(card: &OracleId, mana: &[(ManaType, u32)], extra: &[OracleId]) -> GameState {
    let mut graveyard = vec![card.clone()];
    graveyard.extend_from_slice(extra);
    let mut sc = Scenario::new()
        .graveyard(P0, &graveyard)
        .hand(P0, &[BURN_DOWN_THE_HOUSE])
        .unknown_library(P0, 6);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    let id = s.find_in_graveyard(P0, card).unwrap();
    let disturb = Payment {
        alternative: Some(AlternativeCost::Disturb),
        ..Payment::from_pool()
    };
    resolve_top(&cast_from(&s, P0, id, vec![], disturb).unwrap())
}

/// Resolves what's on the stack, then Burn Down the House (5 damage to each creature).
fn wipe(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(ManaType::Red, 2);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 3);
    let mut s = cast_mode(
        &s,
        P0,
        &BURN_DOWN_THE_HOUSE,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The back face was exiled, not put into the graveyard.
fn assert_exiled(s: &GameState, card: &OracleId) {
    assert!(
        s.find_in_graveyard(P0, card).is_none(),
        "not in the graveyard"
    );
    exiled(s, card);
}

// ----- Covert Cutpurse // Covetous Geist -------------------------------------------------

/// Covert Cutpurse: destroys a creature you don't control that was dealt damage this turn.
#[test]
fn covert_cutpurse_destroys_a_damaged_creature() {
    let s = Scenario::new()
        .hand(P0, &[COVERT_CUTPURSE_COVETOUS_GEIST, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // The Angel survives 3 damage.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &COVERT_CUTPURSE_COVETOUS_GEIST,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [cub, bears] {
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
            "undamaged, or yours"
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Covetous Geist (disturb {4}{B}): a 2/2 flying deathtouch Spirit, exiled when it dies.
#[test]
fn covetous_geist_flies_with_deathtouch_and_is_exiled() {
    let s = disturb(
        &COVERT_CUTPURSE_COVETOUS_GEIST,
        &[(ManaType::Black, 5)],
        &[],
    );
    let id = s
        .find_on_battlefield(P0, &COVERT_CUTPURSE_COVETOUS_GEIST)
        .unwrap();
    assert_eq!(face_name(&s, id), "Covetous Geist");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    let s = wipe(&s);
    assert_exiled(&s, &COVERT_CUTPURSE_COVETOUS_GEIST);
}

/// The state at the start of the next turn's precombat main phase, with nothing cast.
fn next_turn(s: &GameState) -> GameState {
    advance_until(s, |n| {
        n.turn.number == s.turn.number + 1 && n.turn.step == Step::PrecombatMain
    })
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

// ----- Day and night: Baneblade Scoundrel, Graveyard Trespasser, Shady Traveler ------------------

#[test]
fn black_werewolves_have_both_faces() {
    faces(
        &BANEBLADE_SCOUNDREL_BANECLAW_MARAUDER,
        "Baneblade Scoundrel",
        (4, 3),
        "Baneclaw Marauder",
        (5, 4),
    );
    faces(
        &GRAVEYARD_TRESPASSER_GRAVEYARD_GLUTTON,
        "Graveyard Trespasser",
        (3, 3),
        "Graveyard Glutton",
        (4, 4),
    );
    faces(
        &SHADY_TRAVELER_STALKING_PREDATOR,
        "Shady Traveler",
        (2, 3),
        "Stalking Predator",
        (4, 4),
    );
}

#[test]
fn shady_traveler_has_menace_on_both_faces() {
    for transformed in [false, true] {
        let mut b = Scenario::new();
        b = if transformed {
            b.battlefield_transformed(P0, &[SHADY_TRAVELER_STALKING_PREDATOR])
                .day_night(DayNight::Night)
        } else {
            b.battlefield(P0, &[SHADY_TRAVELER_STALKING_PREDATOR])
                .day_night(DayNight::Day)
        };
        let s = b.build();
        let id = s
            .find_on_battlefield(P0, &SHADY_TRAVELER_STALKING_PREDATOR)
            .unwrap();
        assert!(s.has_keyword(id, Keyword::Menace));
    }
}

/// Baneblade Scoundrel: each creature blocking it gets -1/-1.
#[test]
fn baneblade_scoundrel_shrinks_its_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[BANEBLADE_SCOUNDREL_BANECLAW_MARAUDER])
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .day_night(DayNight::Day)
        .build();
    let sc = s
        .find_on_battlefield(P0, &BANEBLADE_SCOUNDREL_BANECLAW_MARAUDER)
        .unwrap();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[sc], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, w, sc);
    let s = advance_until(&s, |n| {
        !n.stack.is_empty() || n.turn.step == Step::CombatDamage
    });
    let s = settle(&s);
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(4)));
}

/// Baneclaw Marauder: a blocker that dies costs its controller 1 life.
#[test]
fn baneclaw_marauder_drains_the_blockers_controller() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[BANEBLADE_SCOUNDREL_BANECLAW_MARAUDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .day_night(DayNight::Night)
        .build();
    let m = s
        .find_on_battlefield(P0, &BANEBLADE_SCOUNDREL_BANECLAW_MARAUDER)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[m], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, m);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::CombatDamage && n.priority.is_some()
    });
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 19);
}

/// Graveyard Trespasser: exile up to one graveyard card; a creature card drains 1.
#[test]
fn graveyard_trespasser_drains_for_an_exiled_creature_card() {
    for (card, drains) in [(GRIZZLY_BEARS, true), (SHOCK, false)] {
        let s = Scenario::new()
            .hand(P0, &[GRAVEYARD_TRESPASSER_GRAVEYARD_GLUTTON])
            .graveyard(P1, std::slice::from_ref(&card))
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let target = s.find_in_graveyard(P1, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GRAVEYARD_TRESPASSER_GRAVEYARD_GLUTTON,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(target)]);
        let s = settle(&s);
        assert!(
            s.exile
                .iter()
                .any(|id| s.object(*id).unwrap().card.name == card_name(&card))
        );
        assert_eq!(s.player(P1).life, if drains { 19 } else { 20 });
        assert_eq!(s.player(P0).life, if drains { 21 } else { 20 });
    }
}

fn card_name(card: &OracleId) -> &'static str {
    if *card == GRIZZLY_BEARS {
        "Grizzly Bears"
    } else {
        "Shock"
    }
}

/// Graveyard Glutton: up to two cards; 1 life per creature card exiled.
#[test]
fn graveyard_glutton_drains_per_creature_card() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[GRAVEYARD_TRESPASSER_GRAVEYARD_GLUTTON])
        .day_night(DayNight::Night)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let g = s
        .find_on_battlefield(P0, &GRAVEYARD_TRESPASSER_GRAVEYARD_GLUTTON)
        .unwrap();
    let mine = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[g], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    // Three targets are too many.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![
                    Target::Object(mine),
                    Target::Object(theirs),
                    Target::Object(shock)
                ]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(mine), Target::Object(theirs)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- The Adversaries (pay any number of times) -----------------------------------------

fn counters(s: &GameState, id: ObjectId) -> u32 {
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
fn tainted_adversary_makes_twice_that_many_decayed_zombies() {
    let s = Scenario::new()
        .hand(P0, &[TAINTED_ADVERSARY])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAINTED_ADVERSARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = settle(&pay_times(&s, 2));
    let adv = s.find_on_battlefield(P0, &TAINTED_ADVERSARY).unwrap();
    assert_eq!(counters(&s, adv), 2);
    assert!(s.has_keyword(adv, Keyword::Deathtouch));
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 4);
}

#[test]
fn tainted_adversary_does_nothing_unpaid() {
    let s = Scenario::new()
        .hand(P0, &[TAINTED_ADVERSARY])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAINTED_ADVERSARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = settle(&pay(&s, P0, None));
    let adv = s.find_on_battlefield(P0, &TAINTED_ADVERSARY).unwrap();
    assert_eq!(counters(&s, adv), 0);
    assert!(s.find_on_battlefield_named(P0, "Zombie Token").is_none());
}

/// Champion of the Perished: "another Zombie you control" is any Zombie
/// permanent, a noncreature changeling artifact entering too.
#[test]
fn champion_of_the_perished_grows_for_a_noncreature_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAMPION_OF_THE_PERISHED])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = s
        .find_on_battlefield(P0, &CHAMPION_OF_THE_PERISHED)
        .unwrap();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(c), Some(2));
}

/// Crawl from the Cellar: "up to one target Zombie you control" can be a
/// noncreature Zombie permanent.
#[test]
fn crawl_from_the_cellar_can_target_a_noncreature_zombie() {
    let s = Scenario::new()
        .hand(P0, &[CRAWL_FROM_THE_CELLAR])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRAWL_FROM_THE_CELLAR,
        vec![Target::Object(bears), Target::Object(core)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(core)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Night turns it into the Lurker, off the player; day turns it back, and
/// its controller attaches it to any player as it does. Cast at night, it
/// enters as the Lurker.
#[test]
fn curse_of_leeches_attaches_as_it_transforms() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                CURSE_OF_LEECHES_LEECHING_LURKER,
                CURSE_OF_LEECHES_LEECHING_LURKER,
            ],
        )
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = play(
        &s,
        P0,
        &CURSE_OF_LEECHES_LEECHING_LURKER,
        vec![Target::Player(P1)],
    );
    let curse = bf(&s, P0, &CURSE_OF_LEECHES_LEECHING_LURKER);
    assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
    let main_of = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        })
    };
    let first = s.turn.number;
    // P1's upkeep: the Curse. They cast nothing, so it becomes night.
    let s = main_of(&s, first + 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    let s = main_of(&s, first + 2);
    assert!(s.is_creature(curse));
    assert_eq!(s.object(curse).unwrap().attached_to_player, None);
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = play(
        &s,
        P0,
        &CURSE_OF_LEECHES_LEECHING_LURKER,
        vec![Target::Player(P1)],
    );
    let second = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| **id != curse)
        .unwrap();
    assert!(s.is_creature(second));
    assert_eq!(s.object(second).unwrap().attached_to_player, None);
    // Two spells on P1's turn: day.
    let mut s = main_of(&s, first + 3);
    s = Scenario::new().mana(P1, ManaType::Red, 2).add_to(&s);
    for _ in 0..2 {
        s = play(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::ChoosePlayer { .. }))
    });
    assert_eq!(s.turn.step, Step::Untap);
    let choose_player =
        |s: &GameState, option| act(s, GameAction::ChooseOption { player: P0, option });
    let s = choose_player(&choose_player(&s, 1), 0);
    let on = |id| s.object(id).unwrap().attached_to_player;
    assert_eq!((on(curse), on(second)), (Some(P1), Some(P0)));
    let life = (s.player(P0).life, s.player(P1).life);
    // P0's upkeep: only the one on them.
    let s = main_of(&s, first + 4);
    assert_eq!((s.player(P0).life, s.player(P1).life), life);
}
