//! Moving and playing cards between zones: tokens and copies (111, 707),
//! copies of spells, abilities that work from the graveyard, exile until
//! leaves, playing cards from exile, the graveyard and the top of the
//! library, casting without paying the mana cost, and emblems in the
//! command zone.

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn token_copies_and_end_step_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, SERRA_ANGEL])
        .hand(P0, &[ELECTRODUPLICATE])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELECTRODUPLICATE,
        vec![Target::Object(angel)],
        Payment::tap(&mountains),
    ));
    let copies: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &SERRA_ANGEL)
        .into_iter()
        .filter(|id| *id != angel)
        .collect();
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert!(s.object(copy).unwrap().card.is_token);
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(4), Some(4)));
    assert!(s.has_keyword(copy, Keyword::Flying) && s.has_keyword(copy, Keyword::Haste));
    // At the beginning of the end step it's sacrificed.
    let mut s = s;
    while s.turn.step != Step::End {
        s = match s.pending.clone() {
            Some(Decision::DeclareAttackers { player }) => apply(
                &s,
                GameAction::declare_attackers(player, vec![]).build(),
                &ApplyFlags::NONE,
            )
            .unwrap(),
            _ => apply(&s, GameAction::pass(s.priority.unwrap()), &ApplyFlags::NONE).unwrap(),
        };
    }
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.object(copy).is_none());
    assert!(s.object(angel).is_some());

    // Rite of Replication kicked: five copies.
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 9])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[RITE_OF_REPLICATION])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::tap(&islands)
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITE_OF_REPLICATION,
        vec![Target::Object(bear)],
        payment,
    ));
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 5);
}

#[test]
fn thousand_year_storm_copies_per_earlier_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUSAND_YEAR_STORM])
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[BURST_LIGHTNING, BURST_LIGHTNING, BURST_LIGHTNING])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    // First spell: the trigger makes zero copies.
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    );
    assert_eq!(s.stack.len(), 2, "spell + Storm trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 18);
    // Second spell: one copy, with new targets offered.
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..2]),
    );
    let s = resolve_top(&s); // the trigger: copy once
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 2);
    assert!(s.object(s.stack[1].source_object()).unwrap().is_copy);
    let s = resolve_top(&s); // the copy hits P0
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s); // the original hits P1
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.stack.len(), 0);
    // Copies cease to exist: only the two cards are in the graveyard.
    assert_eq!(s.player(P0).graveyard.len(), 2);
    // Third spell: two copies.
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[2..]),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P1).life, 10);
}

#[test]
fn teach_by_example_copies_the_next_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[TEACH_BY_EXAMPLE, BURST_LIGHTNING])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEACH_BY_EXAMPLE,
        vec![],
        Payment::tap(&islands),
    ));
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 2, "spell + delayed trigger");
    assert!(s.delayed_triggers.is_empty(), "it triggers once");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn abilities_that_work_from_the_graveyard() {
    // Rule 113.6: Reassembling Skeleton's ability functions from the graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 2])
        .graveyard(P0, &[REASSEMBLING_SKELETON])
        .build();
    let skeleton = s.find_in_graveyard(P0, &REASSEMBLING_SKELETON).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&activate(&s, P0, skeleton, 0, vec![], Payment::tap(&swamps)).unwrap());
    let skeleton = s.find_on_battlefield(P0, &REASSEMBLING_SKELETON).unwrap();
    assert!(s.object(skeleton).unwrap().tapped, "returns tapped");

    // Suspicious Shambler: exiling itself from the graveyard is a cost.
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 6])
        .graveyard(P0, &[SUSPICIOUS_SHAMBLER])
        .build();
    let shambler = s.find_in_graveyard(P0, &SUSPICIOUS_SHAMBLER).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = activate(&s, P0, shambler, 0, vec![], Payment::tap(&swamps)).unwrap();
    assert!(
        s.find_in_graveyard(P0, &SUSPICIOUS_SHAMBLER).is_none(),
        "exiled as a cost"
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Zombie Token")
            .count(),
        2
    );
}

#[test]
fn exile_until_this_leaves_the_battlefield() {
    // Banishing Light (rule 610.3); Cathar Commando destroys it.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P0, &[CATHAR_COMMANDO])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BANISHING_LIGHT])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BANISHING_LIGHT,
        vec![],
        Payment::tap(&plains[..3]),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(BEAR_CUB))
    );
    let light = s.find_on_battlefield(P0, &BANISHING_LIGHT).unwrap();
    let commando = s.find_on_battlefield(P0, &CATHAR_COMMANDO).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            commando,
            1,
            vec![Target::Object(light)],
            Payment::tap(&plains[3..]),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BANISHING_LIGHT).is_some());
    let bear = s
        .find_on_battlefield(P1, &BEAR_CUB)
        .expect("returned to its owner");
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

#[test]
fn strongbox_raider_lets_you_play_an_exiled_card_until_your_next_turn_ends() {
    let s = Scenario::new()
        .attacked_this_turn(true)
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[STRONGBOX_RAIDER])
        .library(P0, &[FOREST, BEAR_CUB, PLAINS, PLAINS])
        .library(P1, &[PLAINS; 4])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STRONGBOX_RAIDER,
        vec![],
        Payment::tap(&mountains),
    )));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::GrantPlay { max: 1, .. },
            ..
        })
    ));
    let forest = exiled(&s, &FOREST);
    let bear = exiled(&s, &BEAR_CUB);
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.play_permissions.len(), 1);
    // The unchosen card stays unplayable; the chosen land can be played now...
    assert!(matches!(
        apply(
            &s,
            GameAction::play_land(P0, bear).build(),
            &ApplyFlags::NONE
        ),
        Err(InvalidAction::NotALand { .. }) | Err(InvalidAction::WrongZone { .. })
    ));
    // ...or on P0's next turn (rule: "until the end of your next turn").
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_all_on_battlefield(P0, &FOREST).len() == 1);
    assert!(s.play_permissions.is_empty(), "used up");
}

#[test]
fn chandra_adds_mana_and_exiles_three() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMESHAPER])
        .library(P0, &[FANATICAL_FIREBRAND, PLAINS, PLAINS, ISLAND])
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_FLAMESHAPER).unwrap();
    let s = resolve_top(&activate(&s, P0, chandra, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let firebrand = exiled(&s, &FANATICAL_FIREBRAND);
    let s = choose(&s, P0, vec![firebrand]);
    let s = cast_from(&s, P0, firebrand, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "cast from exile with the red mana");
    assert_eq!(s.object(chandra).unwrap().counter(&CounterKind::Loyalty), 8);
}

#[test]
fn etali_casts_exiled_spells_for_free() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ETALI_PRIMAL_STORM])
        .library(P0, &[RUNE_SCARRED_DEMON])
        .library(P1, &[BEAR_CUB])
        .build();
    let etali = s.find_on_battlefield(P0, &ETALI_PRIMAL_STORM).unwrap();
    let s = resolve_top(&attack(&s, P0, &[etali], P1));
    let demon = exiled(&s, &RUNE_SCARRED_DEMON);
    let bear = exiled(&s, &BEAR_CUB);
    // Rule 608.2g: both are cast while the trigger resolves, their types
    // no limit on when, an opponent's card included.
    let s = cast_from(&s, P0, demon, vec![], free()).unwrap();
    let s = cast_from(&s, P0, bear, vec![], free()).unwrap();
    assert_eq!(s.turn.step, Step::DeclareAttackers);
    assert_eq!(s.stack.len(), 2);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &RUNE_SCARRED_DEMON).is_some());
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "an opponent's card, cast by you"
    );
    // Without an effect allowing it, "free" is refused.
    let s2 = Scenario::new().hand(P0, &[BEAR_CUB]).build();
    let bear2 = s2.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s2, P0, bear2, vec![], free()).is_err());
}

#[test]
fn omniscience_and_zul_ashur_and_muldrotha() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNISCIENCE])
        .hand(P0, &[RUNE_SCARRED_DEMON])
        .build();
    let s = cast(&s, P0, &RUNE_SCARRED_DEMON, vec![], free());
    assert_eq!(s.stack.len(), 1);

    // Zul Ashur: a Zombie creature card may be cast from the graveyard this turn.
    let s = Scenario::new()
        .battlefield(P0, &[ZUL_ASHUR_LICH_LORD, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[DIREGRAF_GHOUL, BEAR_CUB])
        .build();
    let zul = s.find_on_battlefield(P0, &ZUL_ASHUR_LICH_LORD).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let ghoul = s.find_in_graveyard(P0, &DIREGRAF_GHOUL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            zul,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not a Zombie"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            zul,
            1,
            vec![Target::Object(ghoul)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast_from(&s, P0, ghoul, vec![], Payment::tap(&swamps[..1])).unwrap());
    assert!(s.find_on_battlefield(P0, &DIREGRAF_GHOUL).is_some());

    // Muldrotha: one permanent spell of each type, and a land, from the graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[MULDROTHA_THE_GRAVETIDE])
        .battlefield(P0, &[FOREST; 4])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, PLAINS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bear, vec![], Payment::tap(&forests[..2])).unwrap());
    assert!(
        matches!(
            cast_from(&s, P0, lions, vec![], Payment::tap(&forests[2..3])),
            Err(InvalidAction::WrongZone { .. })
        ),
        "one creature per turn"
    );
    let s = apply(
        &s,
        GameAction::play_land(P0, plains).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
}

#[test]
fn quilled_greatwurm_from_the_graveyard_by_removing_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 12])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BIOGENIC_UPGRADE])
        .graveyard(P0, &[QUILLED_GREATWURM])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Three counters on the bear (listed three times), then doubled: six.
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIOGENIC_UPGRADE,
        vec![Target::Object(bear); 3],
        Payment::tap(&forests[..6]),
    ));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        6
    );
    let wurm = s.find_in_graveyard(P0, &QUILLED_GREATWURM).unwrap();
    assert!(
        cast_from(&s, P0, wurm, vec![], Payment::tap(&forests[6..])).is_err(),
        "needs the counters"
    );
    let mut payment = Payment::tap(&forests[6..]);
    payment.additional = vec![AdditionalCost::RemoveCountersOfKind(vec![(
        bear,
        CounterKind::PlusOnePlusOne,
        6,
    )])];
    let s = resolve_top(&cast_from(&s, P0, wurm, vec![], payment).unwrap());
    assert!(s.find_on_battlefield(P0, &QUILLED_GREATWURM).is_some());
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

#[test]
fn tinybones_stashes_discarded_cards_and_lets_you_cast_them() {
    let s = Scenario::new()
        .battlefield(P0, &[TINYBONES_BAUBLE_BURGLAR, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BEAR_CUB])
        .build();
    let tinybones = s
        .find_on_battlefield(P0, &TINYBONES_BAUBLE_BURGLAR)
        .unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&activate(&s, P0, tinybones, 3, vec![], Payment::tap(&swamps)).unwrap());
    // P1 discarded their only card; Tinybones' trigger exiles it with a counter.
    let s = resolve_top(&s);
    let bear = *s.exile.first().expect("the bear is in exile");
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::Named("stash".into())),
        1
    );
    assert_eq!(s.object(bear).unwrap().owner, P1);
    // Cast it from exile with red mana (any type may be spent).
    let s = resolve_top(&cast_from(&s, P0, bear, vec![], Payment::tap(&mountains)).unwrap());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).expect("cast by P0");
    assert_eq!(s.object(bear).unwrap().owner, P1);
}

#[test]
fn tinybones_only_during_your_turn() {
    // A stashed card owned by P1 in exile.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TINYBONES_BAUBLE_BURGLAR, FOREST, FOREST])
        .battlefield(P1, &[FOREST, FOREST])
        .exile(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::Named("stash".into()), 1)
        .build();
    let bear = exiled(&s, &BEAR_CUB);
    assert_eq!(s.priority, Some(P1));
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    // Not P0's turn (and P0 doesn't have priority anyway).
    assert!(cast_from(&s, P0, bear, vec![], Payment::tap(&forests)).is_err());
}

#[test]
fn vizier_casts_creatures_from_the_top_with_any_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[VIZIER_OF_THE_MENAGERIE, MOUNTAIN, MOUNTAIN])
        .library(P0, &[BEAR_CUB, DISENCHANT, SAVANNAH_LIONS])
        .build();
    assert!(s.may_look_at_top_of_library(P0));
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let top = s.player(P0).library[0];
    let second = s.player(P0).library[1];
    assert!(matches!(
        cast_from(&s, P0, second, vec![], Payment::tap(&mountains)),
        Err(InvalidAction::WrongZone { .. })
    ));
    let s = resolve_top(&cast_from(&s, P0, top, vec![], Payment::tap(&mountains)).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // A noncreature on top can't be cast this way.
    let disenchant = s.player(P0).library[0];
    assert!(cast_from(&s, P0, disenchant, vec![], Payment::from_pool()).is_err());
}

#[test]
fn emblems_work_from_the_command_zone() {
    // Vivien Reid with enough loyalty for her ultimate.
    let vivien = cards::card(&VIVIEN_REID).unwrap().clone();
    let mut boosted = vivien;
    boosted.loyalty = Some(8);
    let s = Scenario::new()
        .permanent(P0, boosted)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[FOREST; 2])
        .hand(P1, &[BEAR_CUB])
        .build();
    let vivien = s.find_on_battlefield(P0, &VIVIEN_REID).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&activate(&s, P0, vivien, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.command.len(), 1);
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Trample) && s.has_keyword(bear, Keyword::Indestructible));

    // Kaito's emblem makes a Ninja whenever any player casts a spell.
    let mut kaito = cards::card(&KAITO_CUNNING_INFILTRATOR).unwrap().clone();
    kaito.loyalty = Some(9);
    let s = Scenario::new()
        .permanent(P0, kaito)
        .battlefield(P1, &[FOREST; 2])
        .hand(P1, &[BEAR_CUB])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let kaito = s
        .find_on_battlefield(P0, &KAITO_CUNNING_INFILTRATOR)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, kaito, 3, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests)));
    let s = resolve_top(&s);
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Ninja Token" && o.controller == P0)
    );
}

/// Rule 107.3n: Storm King's Thunder's delayed trigger says "copy that spell
/// X times" without defining X: it's the X paid for Storm King's Thunder.
#[test]
fn storm_kings_thunder_delayed_trigger_uses_the_spells_x() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[STORM_KINGS_THUNDER, BURST_LIGHTNING])
        .build();
    let m = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &STORM_KINGS_THUNDER,
        vec![],
        2,
        Payment::tap(&m[..5]),
    ));
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&m[5..]),
    ));
    while matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 20 - 3 * 2, "the spell and two copies");
}
