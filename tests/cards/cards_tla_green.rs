//! Avatar: The Last Airbender (TLA) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The Earth King: entering, a 4/4 green Bear; when creatures with power 4
/// or greater attack (two of them, and a 2/2 beside them), it triggers once
/// and searches for up to two basic lands, put onto the battlefield tapped.
#[test]
fn the_earth_king_makes_a_bear_and_ramps_per_big_attacker() {
    let s = Scenario::new()
        .hand(P0, &[THE_EARTH_KING])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_EARTH_KING,
        vec![],
        Payment::from_pool(),
    )));
    let bear = s
        .permanents()
        .find(|o| o.card.name == "Bear Token")
        .unwrap()
        .id;
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));

    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(
            P0,
            &[THE_EARTH_KING, SIEGE_WURM, TAJURU_PATHWARDEN, BEAR_CUB],
        )
        .library(P0, &[FOREST, ISLAND, FOREST, BEAR_CUB])
        .build();
    let attackers: Vec<ObjectId> = [SIEGE_WURM, TAJURU_PATHWARDEN, BEAR_CUB]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &attackers, P1);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    let lands: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.is_land())
        .collect();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: lands.clone(),
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
    let s = choose(&s, P0, lands[..2].to_vec());
    let tapped_lands = s
        .permanents()
        .filter(|o| o.card.is_land() && o.tapped)
        .count();
    assert_eq!(tapped_lands, 2);
}

/// Allies at Last: costs {1} less for each Ally you control; up to two of
/// your creatures each deal damage equal to their power to the opponent's
/// creature (here one of them, the other target left unchosen; and both).
#[test]
fn allies_at_last_your_creatures_each_deal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TAJURU_PATHWARDEN, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SIEGE_WURM])
        .hand(P0, &[ALLIES_AT_LAST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ally = s.find_on_battlefield(P0, &TAJURU_PATHWARDEN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let one = resolve_top(&cast(
        &s,
        P0,
        &ALLIES_AT_LAST,
        vec![
            Target::Object(ally),
            Target::Unchosen,
            Target::Object(angel),
        ],
        Payment::from_pool(),
    ));
    assert!(
        one.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "5 damage"
    );
    assert_eq!(one.object(ally).unwrap().damage, 0, "not a fight");
    let both = resolve_top(&cast(
        &s,
        P0,
        &ALLIES_AT_LAST,
        vec![
            Target::Object(ally),
            Target::Object(bear),
            Target::Object(wurm),
        ],
        Payment::from_pool(),
    ));
    assert!(
        both.find_in_graveyard(P1, &SIEGE_WURM).is_some(),
        "5 + 2 damage to a 5/5"
    );
}

/// Rockalanche earthbends X, X being the number of Forests you control
/// (rule 701.66a with X computed as it resolves): the land becomes a 0/0
/// haste creature with X +1/+1 counters.
#[test]
fn rockalanche_earthbends_once_per_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, PLAINS])
        .hand(P0, &[ROCKALANCHE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROCKALANCHE,
        vec![Target::Object(plains)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(plains));
    assert_eq!((s.power(plains), s.toughness(plains)), (Some(3), Some(3)));
    assert!(s.has_keyword(plains, Keyword::Haste));
}

/// Diligent Zookeeper: "Each non-Human creature you control gets +1/+1 for
/// each of its creature types, to a maximum of 10."
#[test]
fn diligent_zookeeper_pumps_by_creature_types() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[DILIGENT_ZOOKEEPER])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DILIGENT_ZOOKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    let keeper = s.find_on_battlefield(P0, &DILIGENT_ZOOKEEPER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bear), Some(3), "a Bear");
    assert_eq!(s.power(lions), Some(3), "a Cat");
    assert_eq!(s.power(keeper), Some(4), "a Human");
}

/// Casts a green creature from P0's hand with a Forest on the battlefield,
/// resolves it and aims its entering earthbend trigger at the Forest.
fn tla_earthbend_on_entering(card: &OracleId, mana: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Green, mana)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    (resolve_top(&s), forest)
}

fn tla_in_library(s: &GameState, p: PlayerId, card: &OracleId) -> Option<ObjectId> {
    s.player(p)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

fn tla_plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Badgermole: entering, earthbend 2; creatures P0 controls with +1/+1
/// counters (the land creature) have trample, others don't.
#[test]
fn badgermole_earthbends_and_gives_countered_creatures_trample() {
    let (s, forest) = tla_earthbend_on_entering(&BADGERMOLE, 5);
    let mole = s.find_on_battlefield(P0, &BADGERMOLE).unwrap();
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert!(s.has_keyword(forest, Keyword::Trample));
    assert!(!s.has_keyword(mole, Keyword::Trample), "no counters");
}

/// Badgermole Cub: entering, earthbend 1; tapping a creature for mana
/// adds an extra {G}, tapping a land doesn't.
#[test]
fn badgermole_cub_earthbends_and_doubles_creature_mana() {
    let (s, forest) = tla_earthbend_on_entering(&BADGERMOLE_CUB, 2);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(1), Some(1)));

    let s = Scenario::new()
        .battlefield(P0, &[BADGERMOLE_CUB, LLANOWAR_ELVES, FOREST])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, elves, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3, "a land");
}

/// The Boulder: attacking, earthbend X for the creatures P0 controls with
/// power 4 or greater (The Boulder and Serra Angel, not Bear Cub).
#[test]
fn the_boulder_earthbends_per_big_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[THE_BOULDER_READY_TO_RUMBLE, SERRA_ANGEL, BEAR_CUB, FOREST],
        )
        .build();
    let boulder = s
        .find_on_battlefield(P0, &THE_BOULDER_READY_TO_RUMBLE)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = attack(&s, P0, &[boulder], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert_eq!(tla_plus_counters(&s, forest), 2);
    assert_eq!(s.power(forest), Some(2));
}

/// Bumi, King of Three Trials: with two Lessons in the graveyard, two of
/// the modes (three +1/+1 counters on Bumi, earthbend 3); with one, a
/// target player scries 3; with none, nothing.
#[test]
fn bumi_king_of_three_trials_chooses_up_to_lessons() {
    let bumi_enters = |lessons: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST])
            .graveyard(P0, lessons)
            .hand(P0, &[BUMI_KING_OF_THREE_TRIALS])
            .library(P1, &[PLAINS, ISLAND, SWAMP])
            .mana(P0, ManaType::Green, 6)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &BUMI_KING_OF_THREE_TRIALS,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = bumi_enters(&[EARTHBENDING_LESSON, CYCLE_OF_RENEWAL]);
    let bumi = s
        .find_on_battlefield(P0, &BUMI_KING_OF_THREE_TRIALS)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = option(&option(&s, P0, 0), P0, 2);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.power(bumi), Some(7));
    assert_eq!(s.power(forest), Some(3));

    let s = bumi_enters(&[EARTHBENDING_LESSON]);
    let s = option(&s, P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::Scry { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a scry, got {:?}", s.pending);
    };
    assert_eq!((player, looked.len()), (P1, 3));

    let s = bumi_enters(&[]);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Cycle of Renewal: sacrifice a land, then two basic lands onto the
/// battlefield tapped.
#[test]
fn cycle_of_renewal_trades_a_land_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[CYCLE_OF_RENEWAL])
        .library(P0, &[PLAINS, BEAR_CUB, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CYCLE_OF_RENEWAL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "the only land");
    let plains = s.player(P0).library[0];
    let mountain = tla_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![plains, mountain]);
    for land in [PLAINS, MOUNTAIN] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(tla_in_library(&s, P0, &BEAR_CUB).is_some());
}

/// Earth Kingdom General: its earthbend puts two +1/+1 counters on the
/// land, so P0 may gain 2 life, only once each turn; declining leaves it
/// for the next counters.
#[test]
fn earth_kingdom_general_gains_life_once_per_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, PLAINS])
        .hand(P0, &[EARTH_KINGDOM_GENERAL, EARTHBENDING_LESSON])
        .mana(P0, ManaType::Green, 8)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTH_KINGDOM_GENERAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert_eq!(s.stack.len(), 1, "the General's trigger");
    let s = resolve_top(&s);
    let lesson = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &EARTHBENDING_LESSON,
            vec![Target::Object(plains)],
            Payment::from_pool(),
        ))
    };

    let gained = option(&s, P0, 1);
    assert_eq!(gained.player(P0).life, 22);
    let gained = lesson(&gained);
    assert!(gained.stack.is_empty(), "done once this turn");
    assert_eq!(gained.player(P0).life, 22);

    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).life, 20);
    let declined = resolve_top(&lesson(&declined));
    let declined = option(&declined, P0, 1);
    assert_eq!(declined.player(P0).life, 24, "four counters");
}

/// Earth Rumble: earthbend 2, then P0's creature fights the opponent's;
/// with no creature of P0's chosen, nothing fights.
#[test]
fn earth_rumble_earthbends_then_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EARTH_RUMBLE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTH_RUMBLE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(forest), Some(2));
    let fought = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Object(bear)],
    ));
    assert!(fought.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(fought.object(angel).unwrap().damage, 2);

    let alone = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Unchosen, Target::Object(bear)],
    ));
    assert!(alone.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(alone.object(angel).unwrap().damage, 0);
}

/// Earthbender Ascension: entering, earthbend 2 and fetch a basic land
/// tapped (its landfall adds a quest counter); at four quest counters, a
/// land entering puts a +1/+1 counter and trample on a creature.
#[test]
fn earthbender_ascension_quests_toward_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[EARTHBENDER_ASCENSION])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTHBENDER_ASCENSION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    let plains = s.player(P0).library[0];
    let s = choose(&s, P0, vec![plains]);
    assert_eq!(s.power(forest), Some(2));
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(s.object(plains).unwrap().tapped);
    let s = resolve_top(&s);
    let ascension = s.find_on_battlefield(P0, &EARTHBENDER_ASCENSION).unwrap();
    assert_eq!(
        s.object(ascension)
            .unwrap()
            .counter(&CounterKind::Named("quest".into())),
        1
    );
    assert!(s.stack.is_empty(), "fewer than four: no reflexive trigger");

    let s = Scenario::new()
        .battlefield(P0, &[EARTHBENDER_ASCENSION, BEAR_CUB])
        .counters(
            P0,
            &EARTHBENDER_ASCENSION,
            CounterKind::Named("quest".into()),
            3,
        )
        .hand(P0, &[MOUNTAIN])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(tla_plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Trample));
}

/// Earthbending Lesson: earthbend 4.
#[test]
fn earthbending_lesson_earthbends_four() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[EARTHBENDING_LESSON])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTHBENDING_LESSON,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(4), Some(4)));
}

/// Earthen Ally: +1/+0 per color among P0's Allies (green alone; green
/// and white with an Ally token; Bear Cub isn't an Ally), and its
/// five-color ability earthbends 5.
#[test]
fn earthen_ally_counts_ally_colors_and_earthbends_five() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTHEN_ALLY, BEAR_CUB, FOREST])
        .build();
    let ally = s.find_on_battlefield(P0, &EARTHEN_ALLY).unwrap();
    assert_eq!(s.power(ally), Some(1));
    let s = Scenario::new()
        .battlefield(P0, &[EARTHEN_ALLY, FOREST])
        .permanent(P0, cards::token(&cards::token_ids::ALLY).unwrap())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let ally = s.find_on_battlefield(P0, &EARTHEN_ALLY).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert_eq!(s.power(ally), Some(2));
    let index = ability_index(&s, ally, "Earthbend 5");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ally,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(5), Some(5)));
}

/// Elemental Teachings: up to four lands with different names (two
/// Forests are refused); the opponent picks two for the graveyard, the
/// rest enter tapped.
#[test]
fn elemental_teachings_opponent_splits_the_lands() {
    let s = Scenario::new()
        .hand(P0, &[ELEMENTAL_TEACHINGS])
        .library(P0, &[FOREST, FOREST, PLAINS, ISLAND, MOUNTAIN, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELEMENTAL_TEACHINGS,
        vec![],
        Payment::from_pool(),
    ));
    let lib = s.player(P0).library.clone();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lib[0], lib[1]],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "two Forests"
    );
    let s = choose(&s, P0, vec![lib[0], lib[2], lib[3], lib[4]]);
    let plains = tla_in_library(&s, P0, &PLAINS).unwrap();
    let island = tla_in_library(&s, P0, &ISLAND).unwrap();
    assert!(
        s.visible_to(plains, P1) && s.visible_to(island, P1),
        "the found cards are revealed"
    );
    let s = choose(&s, P1, vec![plains, island]);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    for land in [FOREST, MOUNTAIN] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(
        tla_in_library(&s, P0, &FOREST).is_some(),
        "the other Forest"
    );
    assert!(tla_in_library(&s, P0, &BEAR_CUB).is_some());
}

/// Flopsie, Bumi's Buddy: entering, a +1/+1 counter on each of P0's
/// creatures; a creature with power 4 or greater can't be blocked by two
/// creatures, a smaller one can.
#[test]
fn flopsie_grows_the_team_and_limits_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FLOPSIE_BUMIS_BUDDY])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FLOPSIE_BUMIS_BUDDY,
        vec![],
        Payment::from_pool(),
    )));
    let flopsie = s.find_on_battlefield(P0, &FLOPSIE_BUMIS_BUDDY).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(flopsie), Some(5));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FLOPSIE_BUMIS_BUDDY, SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blockers = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = attack(&s, P0, &[angel, bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let double = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                blockers
                    .iter()
                    .map(|&blocker| BlockDeclaration { blocker, attacker })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(double(angel).is_err(), "power 4");
    assert!(double(bear).is_ok(), "power 2");
}

/// Avatar Destiny: the enchanted creature gets +1/+1 per creature card in
/// P0's graveyard and is an Avatar; when it dies, P0 mills cards equal to
/// its last known power (3), returns the Aura to hand and may put a
/// creature card milled this way onto the battlefield.
#[test]
fn avatar_destiny_returns_with_a_milled_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[AVATAR_DESTINY, LIGHTNING_BOLT])
        .library(P0, &[FOREST, SAVANNAH_LIONS, ISLAND, PLAINS])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVATAR_DESTINY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(
        s.characteristics(bear)
            .unwrap()
            .subtypes
            .contains(&"Avatar".to_string())
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    for milled in [FOREST, SAVANNAH_LIONS, ISLAND] {
        assert!(s.find_in_graveyard(P0, &milled).is_some(), "{milled}");
    }
    assert!(tla_in_library(&s, P0, &PLAINS).is_some());
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &AVATAR_DESTINY).is_some());
    assert!(declined.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P0, &AVATAR_DESTINY).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(
        s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(),
        "not milled"
    );
}

// ----- Collector numbers 180–202 -------------------------------------------

fn waterbend(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Waterbend(ids)],
        ..Payment::from_pool()
    }
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The index of `id`'s last activated ability (a granted or back-face mana
/// ability, which has no text to find it by).
fn last_activated(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(_)))
        .unwrap()
}

/// Advances until something is on the stack or a trigger asks for targets.
fn until_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        !s.stack.is_empty() || matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

fn library_lands(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.player(p)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.is_land())
        .collect()
}

/// Foggy Swamp Vinebender: creatures with power 2 or less can't block it;
/// waterbend {5} puts a +1/+1 counter on it, only during your turn.
#[test]
fn foggy_swamp_vinebender_evades_small_blockers_and_grows_on_your_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FOGGY_SWAMP_VINEBENDER])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let vine = s.find_on_battlefield(P0, &FOGGY_SWAMP_VINEBENDER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&attack(&s, P0, &[vine], P1));
    let small = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: bear,
            attacker: vine,
        }],
    )
    .build();
    assert!(apply(&s, small, &ApplyFlags::NONE).is_err());
    let s = block(&s, P1, angel, vine);
    assert_eq!(s.turn.step, Step::DeclareBlockers);

    let build = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[FOGGY_SWAMP_VINEBENDER, BEAR_CUB])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = build(P0);
    let vine = s.find_on_battlefield(P0, &FOGGY_SWAMP_VINEBENDER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, vine, "Waterbend {5}");
    let grown = resolve_top(&activate(&s, P0, vine, i, vec![], waterbend(vec![bear])).unwrap());
    assert_eq!(plus(&grown, vine), 1);
    assert_eq!(grown.power(vine), Some(5));

    let s = build(P1);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    let vine = s.find_on_battlefield(P0, &FOGGY_SWAMP_VINEBENDER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(&s, P0, vine, i, vec![], waterbend(vec![bear])).is_err(),
        "only during your turn"
    );
}

/// Great Divide Guide: lands and Allies you control (the Guide too) tap
/// for any color; other creatures don't.
#[test]
fn great_divide_guide_gives_lands_and_allies_any_color() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GREAT_DIVIDE_GUIDE, FOREST, TAJURU_PATHWARDEN, BEAR_CUB],
        )
        .battlefield(P1, &[ISLAND])
        .build();
    let guide = s.find_on_battlefield(P0, &GREAT_DIVIDE_GUIDE).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let ally = s.find_on_battlefield(P0, &TAJURU_PATHWARDEN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    for (source, color) in [
        (forest, ManaType::Blue),
        (ally, ManaType::Red),
        (guide, ManaType::Black),
    ] {
        let i = last_activated(&s, source);
        let after = activate_for_mana(&s, P0, source, i, Payment::default(), color).unwrap();
        assert_eq!(after.player(P0).mana_pool.get(color), 1);
    }
    assert!(
        !s.abilities_of(bear)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_))),
        "not an Ally"
    );
    assert_eq!(
        s.abilities_of(island)
            .iter()
            .filter(|a| matches!(a, Ability::Activated(_)))
            .count(),
        1,
        "only lands you control"
    );
}

/// Haru: another Ally entering earthbends 1; a non-Ally doesn't.
#[test]
fn haru_earthbends_when_another_ally_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[HARU_HIDDEN_TALENT, FOREST])
        .hand(P0, &[TAJURU_PATHWARDEN, BEAR_CUB])
        .mana(P0, ManaType::Green, 7)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.pending.is_none() && s.stack.is_empty(), "not an Ally");
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAJURU_PATHWARDEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.is_creature(forest));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(1), Some(1)));
}

/// Invasion Tactics: entering, creatures you control get +2/+2; Allies
/// dealing combat damage to a player draw one card (once for two Allies);
/// a non-Ally doesn't.
#[test]
fn invasion_tactics_pumps_the_team_and_draws_on_ally_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[INVASION_TACTICS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INVASION_TACTICS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));

    let combat = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INVASION_TACTICS, TAJURU_PATHWARDEN, BEAR_CUB])
        .permanent(P0, cards::token(&cards::token_ids::ALLY).unwrap())
        .unknown_library(P0, 5)
        .build();
    let ally = combat.find_on_battlefield(P0, &TAJURU_PATHWARDEN).unwrap();
    let token = combat
        .find_on_battlefield(P0, &cards::token_ids::ALLY)
        .unwrap();
    let bear = combat.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&combat, P0, &[ally, token, bear], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "once for both Allies");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = attack(&combat, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 0, "not an Ally");
}

/// Kyoshi Island Plaza: entering, up to X basic lands (X = Shrines you
/// control, two here) onto the battlefield tapped; another Shrine entering
/// fetches one more.
#[test]
fn kyoshi_island_plaza_fetches_lands_per_shrine() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUTHERN_AIR_TEMPLE])
        .hand(P0, &[KYOSHI_ISLAND_PLAZA])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, PLAINS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KYOSHI_ISLAND_PLAZA,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.pending.is_some());
    let lands = library_lands(&s, P0);
    assert_eq!(lands.len(), 3);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: lands.clone(),
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
    let s = choose(&s, P0, lands[..2].to_vec());
    let tapped_lands = s
        .permanents()
        .filter(|o| o.card.is_land() && o.tapped)
        .count();
    assert_eq!(tapped_lands, 2);

    let s = Scenario::new()
        .battlefield(P0, &[KYOSHI_ISLAND_PLAZA])
        .hand(P0, &[NORTHERN_AIR_TEMPLE])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NORTHERN_AIR_TEMPLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.pending.is_some());
    let forest = library_lands(&s, P0)[0];
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

/// Leaves from the Vine: I mills three and makes a Food; II puts a +1/+1
/// counter on each of two creatures.
#[test]
fn leaves_from_the_vine_mills_makes_food_then_grows_two() {
    let s = Scenario::new()
        .hand(P0, &[LEAVES_FROM_THE_VINE])
        .library(P0, &[FOREST, BEAR_CUB, ROCKALANCHE, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEAVES_FROM_THE_VINE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "chapter I");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert!(s.find_on_battlefield(P0, &cards::token_ids::FOOD).is_some());

    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[LEAVES_FROM_THE_VINE, BEAR_CUB, SIEGE_WURM])
        .library(P0, &[ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let s = until_trigger(&s);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(wurm)],
    ));
    assert_eq!((plus(&s, bear), plus(&s, wurm)), (1, 1));
}

/// Leaves from the Vine III draws only with a creature or Lesson card in
/// your graveyard.
#[test]
fn leaves_from_the_vine_draws_with_a_creature_or_lesson_in_graveyard() {
    let hand_after_three = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Upkeep)
            .battlefield(P0, &[LEAVES_FROM_THE_VINE])
            .counters(P0, &LEAVES_FROM_THE_VINE, CounterKind::lore(), 1)
            .graveyard(P0, graveyard)
            .library(P0, &[ISLAND, FOREST])
            .build();
        let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
        s.player(P0).hand.len()
    };
    assert_eq!(hand_after_three(&[ROCKALANCHE]), 2, "a Lesson");
    assert_eq!(hand_after_three(&[BEAR_CUB]), 2, "a creature");
    assert_eq!(hand_after_three(&[FOREST]), 1, "neither");
}

const KYOSHI: OracleId = THE_LEGEND_OF_KYOSHI_AVATAR_KYOSHI;

/// The Legend of Kyoshi I: draw cards equal to the greatest power among
/// your creatures.
#[test]
fn the_legend_of_kyoshi_draws_by_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_WURM, BEAR_CUB])
        .hand(P0, &[KYOSHI])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KYOSHI,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 5);
}

/// The Legend of Kyoshi II: earthbend X (cards in hand), and the land is
/// an Island too.
#[test]
fn the_legend_of_kyoshi_earthbends_by_hand_size_into_an_island() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[KYOSHI, FOREST])
        .hand(P0, &[PLAINS, PLAINS])
        .library(P0, &[ISLAND])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = until_trigger(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert_eq!(s.power(forest), Some(3), "three cards in hand");
    let subtypes = s.characteristics(forest).unwrap().subtypes;
    assert!(subtypes.contains(&"Island".to_string()));
    assert!(subtypes.contains(&"Forest".to_string()));
}

/// The Legend of Kyoshi III returns it as Avatar Kyoshi: lands you
/// control have trample and hexproof.
#[test]
fn the_legend_of_kyoshi_becomes_avatar_kyoshi() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[KYOSHI, FOREST])
        .battlefield(P1, &[PLAINS])
        .counters(P0, &KYOSHI, CounterKind::lore(), 1)
        .library(P0, &[ISLAND])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let kyoshi = s.find_on_battlefield(P0, &KYOSHI).unwrap();
    assert_eq!(face_name(&s, kyoshi), "Avatar Kyoshi");
    assert_eq!((s.power(kyoshi), s.toughness(kyoshi)), (Some(5), Some(4)));
    assert!(s.has_keyword(forest, Keyword::Trample));
    assert!(s.has_keyword(forest, Keyword::Hexproof));
    assert!(!s.has_keyword(plains, Keyword::Hexproof));
}

/// Avatar Kyoshi taps for X mana of one color, X the greatest power among
/// your creatures.
#[test]
fn avatar_kyoshi_taps_for_the_greatest_power() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KYOSHI])
        .battlefield(P0, &[SABER_TOOTH_MOOSE_LION])
        .build();
    let kyoshi = s.find_on_battlefield(P0, &KYOSHI).unwrap();
    let i = last_activated(&s, kyoshi);
    let s = activate_for_mana(&s, P0, kyoshi, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 7);
}

/// Origin of Metalbending: destroy an artifact or enchantment, or put a
/// +1/+1 counter on your creature and make it indestructible.
#[test]
fn origin_of_metalbending_destroys_or_protects() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[JUGGERNAUT, SERRA_ANGEL])
        .hand(P0, &[ORIGIN_OF_METALBENDING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let juggernaut = s.find_on_battlefield(P1, &JUGGERNAUT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &ORIGIN_OF_METALBENDING).unwrap();
    let try_mode = |mode: usize, target: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_mode(0, angel).is_err(), "not an artifact");
    assert!(try_mode(1, juggernaut).is_err(), "not yours");
    let destroyed = resolve_top(&try_mode(0, juggernaut).unwrap());
    assert!(destroyed.find_in_graveyard(P1, &JUGGERNAUT).is_some());
    let protected = resolve_top(&try_mode(1, bear).unwrap());
    assert_eq!(plus(&protected, bear), 1);
    assert!(protected.has_keyword(bear, Keyword::Indestructible));
}

/// Ostrich-Horse: mill three; take a land from among them, or else a
/// +1/+1 counter (declined, or no land milled).
#[test]
fn ostrich_horse_takes_a_milled_land_or_grows() {
    let enter = |library: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[OSTRICH_HORSE])
            .library(P0, library)
            .mana(P0, ManaType::Green, 3)
            .build();
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &OSTRICH_HORSE,
            vec![],
            Payment::from_pool(),
        )))
    };
    let horse = |s: &GameState| s.find_on_battlefield(P0, &OSTRICH_HORSE).unwrap();

    let s = enter(&[BEAR_CUB, FOREST, ISLAND]);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let took = choose(&s, P0, vec![forest]);
    assert!(took.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(plus(&took, horse(&took)), 0);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).graveyard.len(), 3);
    assert_eq!(plus(&declined, horse(&declined)), 1);

    let s = enter(&[BEAR_CUB, ROCKALANCHE, BEAR_CUB]);
    assert!(s.pending.is_none(), "no land to take");
    assert_eq!(plus(&s, horse(&s)), 1);
}

/// Pillar Launch: +2/+2 and reach until end of turn, and untap it.
#[test]
fn pillar_launch_pumps_grants_reach_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[PILLAR_LAUNCH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILLAR_LAUNCH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Reach));
    assert!(!s.object(bear).unwrap().tapped);
}

/// Raucous Audience: {G}, or {G}{G} with a creature with power 4 or greater.
#[test]
fn raucous_audience_adds_more_green_with_a_big_creature() {
    let green = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[RAUCOUS_AUDIENCE])
            .battlefield(P0, others)
            .build();
        let audience = s.find_on_battlefield(P0, &RAUCOUS_AUDIENCE).unwrap();
        let s =
            activate_for_mana(&s, P0, audience, 0, Payment::default(), ManaType::Green).unwrap();
        s.player(P0).mana_pool.get(ManaType::Green)
    };
    assert_eq!(green(&[BEAR_CUB]), 1);
    assert_eq!(green(&[SIEGE_WURM]), 2);
}

/// Rebellious Captives: exhaust {6}, two +1/+1 counters on it then
/// earthbend 2, once.
#[test]
fn rebellious_captives_exhausts_to_grow_and_earthbend() {
    let s = Scenario::new()
        .battlefield(P0, &[REBELLIOUS_CAPTIVES, FOREST])
        .mana(P0, ManaType::Colorless, 12)
        .build();
    let captives = s.find_on_battlefield(P0, &REBELLIOUS_CAPTIVES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, captives, "Exhaust");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            captives,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus(&s, captives), 2);
    assert!(s.is_creature(forest));
    assert_eq!(s.power(forest), Some(2));
    assert!(
        activate(
            &s,
            P0,
            captives,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rocky Rebuke: your creature deals damage equal to its power to an
/// opponent's creature (one-sided).
#[test]
fn rocky_rebuke_your_creature_deals_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_WURM])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[ROCKY_REBUKE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ROCKY_REBUKE,
            vec![Target::Object(bear), Target::Object(angel)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROCKY_REBUKE,
        vec![Target::Object(wurm), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.object(wurm).unwrap().damage, 0);
}

/// Saber-Tooth Moose-Lion: reach; forestcycling {2} finds a Forest.
#[test]
fn saber_tooth_moose_lion_forestcycles() {
    let s = Scenario::new()
        .battlefield(P0, &[SABER_TOOTH_MOOSE_LION])
        .build();
    let lion = s.find_on_battlefield(P0, &SABER_TOOTH_MOOSE_LION).unwrap();
    assert!(s.has_keyword(lion, Keyword::Reach));

    let s = Scenario::new()
        .hand(P0, &[SABER_TOOTH_MOOSE_LION])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lion = s.find_in_hand(P0, &SABER_TOOTH_MOOSE_LION).unwrap();
    let i = s
        .abilities_of(lion)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, lion, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SABER_TOOTH_MOOSE_LION).is_some());
}

/// Seismic Sense: look at the top X (lands you control), take a creature or
/// land, the rest to the bottom.
#[test]
fn seismic_sense_looks_at_one_card_per_land() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .hand(P0, &[SEISMIC_SENSE])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, PLAINS, SIEGE_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SEISMIC_SENSE, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let library = &s.player(P0).library;
    assert_eq!(candidates, &vec![library[1], library[2]], "not the Bolt");
    let bear = library[1];
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Siege Wurm");
}

/// Shared Roots: a basic land onto the battlefield tapped.
#[test]
fn shared_roots_fetches_a_tapped_basic() {
    let s = Scenario::new()
        .hand(P0, &[SHARED_ROOTS])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SHARED_ROOTS, vec![], Payment::from_pool()));
    let forest = library_lands(&s, P0)[0];
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

/// Sparring Dummy: {T}: mill one; a milled land may go to hand; a milled
/// Lesson gains 2 life.
#[test]
fn sparring_dummy_mills_for_a_land_or_life() {
    let tap = |library: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SPARRING_DUMMY])
            .library(P0, library)
            .build();
        let dummy = s.find_on_battlefield(P0, &SPARRING_DUMMY).unwrap();
        assert!(s.has_keyword(dummy, Keyword::Defender));
        let i = ability_index(&s, dummy, "Mill a card");
        resolve_top(&activate(&s, P0, dummy, i, vec![], Payment::default()).unwrap())
    };
    let s = tap(&[FOREST]);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let took = choose(&s, P0, vec![forest]);
    assert!(took.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(took.player(P0).life, 20);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P0, &FOREST).is_some());

    let s = tap(&[ROCKALANCHE]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 22);
    let s = tap(&[BEAR_CUB]);
    assert_eq!(s.player(P0).life, 20);
}

/// Toph, the Blind Bandit: entering, earthbend 2; her power is the number
/// of +1/+1 counters on lands you control (not on other creatures).
#[test]
fn toph_the_blind_bandit_counts_counters_on_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[TOPH_THE_BLIND_BANDIT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOPH_THE_BLIND_BANDIT,
        vec![],
        Payment::from_pool(),
    ));
    let toph = s.find_on_battlefield(P0, &TOPH_THE_BLIND_BANDIT).unwrap();
    assert_eq!((s.power(toph), s.toughness(toph)), (Some(0), Some(3)));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert_eq!(s.power(forest), Some(2));
    assert_eq!(s.power(toph), Some(2));
}

/// True Ancestry: return up to one permanent card from your graveyard, and
/// create a Clue either way.
#[test]
fn true_ancestry_returns_a_permanent_card_and_makes_a_clue() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .hand(P0, &[TRUE_ANCESTRY])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRUE_ANCESTRY,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let back = resolve_top(&cast(
        &s,
        P0,
        &TRUE_ANCESTRY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(back.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(
        back.find_on_battlefield(P0, &cards::token_ids::CLUE)
            .is_some()
    );
    let none = resolve_top(&cast(
        &s,
        P0,
        &TRUE_ANCESTRY,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(none.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(
        none.find_on_battlefield(P0, &cards::token_ids::CLUE)
            .is_some()
    );
}

/// Turtle-Duck: {3}: base power 4 and trample until end of turn; a pump
/// still applies on top.
#[test]
fn turtle_duck_becomes_a_four_power_trampler() {
    let s = Scenario::new()
        .battlefield(P0, &[TURTLE_DUCK])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let duck = s.find_on_battlefield(P0, &TURTLE_DUCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(duck)],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, duck, "{3}: Until end of turn");
    let s = resolve_top(&activate(&s, P0, duck, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(duck), s.toughness(duck)), (Some(7), Some(7)));
    assert!(s.has_keyword(duck, Keyword::Trample));
}

/// Unlucky Cabbage Merchant: entering, a Food; sacrificing a Food may fetch
/// a tapped basic, and then the Merchant is shuffled into your library.
#[test]
fn unlucky_cabbage_merchant_trades_itself_for_a_land() {
    let s = Scenario::new()
        .hand(P0, &[UNLUCKY_CABBAGE_MERCHANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &UNLUCKY_CABBAGE_MERCHANT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &cards::token_ids::FOOD).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[UNLUCKY_CABBAGE_MERCHANT])
        .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let food = s.find_on_battlefield(P0, &cards::token_ids::FOOD).unwrap();
    let i = ability_index(&s, food, "Sacrifice this token");
    let s = activate(&s, P0, food, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the Food's ability and the trigger");
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(
        declined
            .find_on_battlefield(P0, &UNLUCKY_CABBAGE_MERCHANT)
            .is_some()
    );
    let s = option(&s, P0, 1);
    let forest = library_lands(&s, P0)[0];
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(
        s.find_on_battlefield(P0, &UNLUCKY_CABBAGE_MERCHANT)
            .is_none()
    );
    assert_eq!(s.player(P0).library.len(), 2, "shuffled in with the Bear");
}

/// Walltop Sentries: reach, deathtouch; dying with a Lesson card in your
/// graveyard gains 2 life.
#[test]
fn walltop_sentries_gains_life_with_a_lesson_in_graveyard() {
    let die = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[WALLTOP_SENTRIES])
            .graveyard(P0, graveyard)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let sentries = s.find_on_battlefield(P0, &WALLTOP_SENTRIES).unwrap();
        assert!(s.has_keyword(sentries, Keyword::Reach));
        assert!(s.has_keyword(sentries, Keyword::Deathtouch));
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(sentries)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P0, &WALLTOP_SENTRIES).is_some());
        advance_until(&s, |s| s.stack.is_empty())
    };
    assert_eq!(die(&[ROCKALANCHE]).player(P0).life, 22);
    assert_eq!(die(&[]).player(P0).life, 20);
}
