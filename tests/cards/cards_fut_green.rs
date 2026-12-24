//! Behaviour tests for the green Future Sight (FUT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Virulent Sliver: "All Sliver creatures have poisonous 1" (rule
/// 702.70a): each Sliver dealing combat damage to a player gives a poison
/// counter — an opponent's Sliver too.
#[test]
fn virulent_sliver_gives_every_sliver_poisonous_1() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VIRULENT_SLIVER, FRENZY_SLIVER])
        .battlefield(P1, &[VIRULENT_SLIVER])
        .build();
    let ours = s.find_all_on_battlefield(P0, &VIRULENT_SLIVER);
    let frenzy = s.find_on_battlefield(P0, &FRENZY_SLIVER).unwrap();
    let s = attack(&s, P0, &[ours[0], frenzy], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // The opponent's Virulent Sliver gives each a second instance.
    assert_eq!(s.player(P1).poison(), 4);
}

/// Imperiosaur: only basic lands' mana pays for it (Llanowar Elves'
/// can't).
#[test]
fn imperiosaur_spends_only_basic_land_mana() {
    let s = Scenario::new()
        .hand(P0, &[IMPERIOSAUR])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, LLANOWAR_ELVES])
        .build();
    let dino = s.find_in_hand(P0, &IMPERIOSAUR).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            dino,
            vec![],
            Payment::tap(&[forests[0], forests[1], forests[2], elves])
        )
        .is_err()
    );
    assert!(cast_from(&s, P0, dino, vec![], Payment::tap(&forests)).is_ok());
}

/// Sprout Swarm: convoked with a tapped creature, it makes a Saproling.
#[test]
fn sprout_swarm_convoked_makes_a_saproling() {
    let s = Scenario::new()
        .hand(P0, &[SPROUT_SWARM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut p = Payment::from_pool();
    p.additional.push(AdditionalCost::Convoke(vec![bears]));
    let s = resolve_top(&cast(&s, P0, &SPROUT_SWARM, vec![], p));
    assert!(s.permanents().any(|o| o.card.name == "Saproling Token"));
    assert!(s.object(bears).unwrap().tapped);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Cyclical Evolution: +3/+3 until end of turn; exile it with three time
/// counters; suspend 3—{2}{G}.
#[test]
fn cyclical_evolution_pumps_and_goes_to_exile() {
    let s = Scenario::new()
        .hand(P0, &[CYCLICAL_EVOLUTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &CYCLICAL_EVOLUTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert_eq!(
        s.object(exiled(&s, &CYCLICAL_EVOLUTION))
            .unwrap()
            .counter(&CounterKind::time()),
        3
    );
}

/// Force of Savagery: an 8/0 trampler that dies at once unless something
/// raises its toughness.
#[test]
fn force_of_savagery_dies_without_help() {
    let s = Scenario::new()
        .hand(P0, &[FORCE_OF_SAVAGERY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FORCE_OF_SAVAGERY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &FORCE_OF_SAVAGERY).is_some());
    let s = Scenario::new()
        .battlefield(P0, &[FORCE_OF_SAVAGERY, GAEAS_ANTHEM])
        .build();
    let f = bf(&s, P0, &FORCE_OF_SAVAGERY);
    assert_eq!((s.power(f), s.toughness(f)), (Some(9), Some(1)));
}

/// Heartwood Storyteller: whenever a player casts a noncreature spell, each of
/// that player's opponents may draw a card.
#[test]
fn heartwood_storyteller_lets_the_opponent_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[HEARTWOOD_STORYTELLER])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let mut s = s;
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice { .. }) => option(&s, P0, 1),
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert_eq!(
        s.player(P0).hand.len(),
        1,
        "P0 (the caster's opponent) drew"
    );
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// Kavu Primarch: kicker {4}; convoke; kicked, it enters with four +1/+1
/// counters.
#[test]
fn kavu_primarch_kicked_is_a_seven_seven() {
    let s = Scenario::new()
        .hand(P0, &[KAVU_PRIMARCH])
        .mana(P0, ManaType::Green, 8)
        .build();
    let card = s.find_in_hand(P0, &KAVU_PRIMARCH).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            })
            .build(),
    ));
    let k = bf(&s, P0, &KAVU_PRIMARCH);
    assert_eq!((s.power(k), s.toughness(k)), (Some(7), Some(7)));
}

#[test]
fn kavu_primarch_unkicked_is_a_three_three() {
    let s = Scenario::new()
        .hand(P0, &[KAVU_PRIMARCH])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(&s, P0, &KAVU_PRIMARCH, vec![], Payment::from_pool()));
    let k = bf(&s, P0, &KAVU_PRIMARCH);
    assert_eq!((s.power(k), s.toughness(k)), (Some(3), Some(3)));
}

/// Llanowar Augur: sacrifice: +3/+3 and trample; only during your upkeep.
#[test]
fn llanowar_augur_pumps_in_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_AUGUR, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let a = bf(&s, P0, &LLANOWAR_AUGUR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, a, "+3/+3");
    assert!(
        activate(
            &s,
            P0,
            a,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let a = bf(&s, P0, &LLANOWAR_AUGUR);
    let s = settle(
        &activate(
            &s,
            P0,
            a,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Llanowar Mentor: makes a Llanowar Elves token that taps for {G}.
#[test]
fn llanowar_mentor_makes_an_elf_that_taps_for_green() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_MENTOR])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let m = bf(&s, P0, &LLANOWAR_MENTOR);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, m, "Llanowar Elves");
    let s = settle(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let elf = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Llanowar Elves")
        .map(|o| o.id)
        .expect("an elf");
    assert_eq!((s.power(elf), s.toughness(elf)), (Some(1), Some(1)));
}

/// Magus of the Vineyard: at the beginning of each player's first main phase,
/// that player adds {G}{G}.
#[test]
fn magus_of_the_vineyard_adds_green_for_the_active_player() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_VINEYARD])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && s.turn.number > turn
            && (!s.stack.is_empty() || s.turn.step == Step::PrecombatMain)
    });
    let s = settle(&s);
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Green), 2);
}

/// Petrified Plating: enchanted creature gets +2/+2; suspend 2—{G}.
#[test]
fn petrified_plating_pumps_and_suspends() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &PETRIFIED_PLATING, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let s = Scenario::new()
        .hand(P0, &[PETRIFIED_PLATING])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &PETRIFIED_PLATING).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(
        s.object(exiled(&s, &PETRIFIED_PLATING))
            .unwrap()
            .counter(&CounterKind::time()),
        2
    );
}

/// Quiet Disrepair: at your upkeep choose: destroy the enchanted permanent or
/// gain 2 life.
#[test]
fn quiet_disrepair_destroys_or_gains_life() {
    let run = |mode: usize| {
        let s = Scenario::new()
            .battlefield(P1, &[SOL_RING])
            .attached(P0, &QUIET_DISREPAIR, P1, &SOL_RING)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let turn = s.turn.number;
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0
                && s.turn.number > turn
                && matches!(s.pending, Some(Decision::TriggerMode { .. }))
        });
        let s = option(&s, P0, mode);
        settle(&s)
    };
    let a = run(0);
    assert!(a.find_in_graveyard(P1, &SOL_RING).is_some());
    let b = run(1);
    assert_eq!(b.player(P0).life, 22);
    assert!(b.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Ravaging Riftwurm: a 6/6 with vanishing 2; kicked, three additional time
/// counters.
#[test]
fn ravaging_riftwurm_kicked_has_five_time_counters() {
    let build = || {
        Scenario::new()
            .hand(P0, &[RAVAGING_RIFTWURM])
            .mana(P0, ManaType::Green, 7)
            .build()
    };
    let s = settle(&cast(
        &build(),
        P0,
        &RAVAGING_RIFTWURM,
        vec![],
        Payment::from_pool(),
    ));
    let w = bf(&s, P0, &RAVAGING_RIFTWURM);
    assert_eq!(s.object(w).unwrap().counter(&CounterKind::time()), 2);
    let s = build();
    let card = s.find_in_hand(P0, &RAVAGING_RIFTWURM).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            })
            .build(),
    ));
    let w = bf(&s, P0, &RAVAGING_RIFTWURM);
    assert_eq!(s.object(w).unwrap().counter(&CounterKind::time()), 5);
    assert_eq!((s.power(w), s.toughness(w)), (Some(6), Some(6)));
}

/// Riftsweeper: when it enters, target face-up exiled card is shuffled into
/// its owner's library (a suspended card loses its counters).
#[test]
fn riftsweeper_shuffles_a_face_up_exiled_card_away() {
    let s = Scenario::new()
        .hand(P0, &[RIFTSWEEPER])
        .exile(P1, &[VEILING_ODDITY])
        .counters(P1, &VEILING_ODDITY, CounterKind::time(), 3)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P1, 5)
        .build();
    let odd = exiled(&s, &VEILING_ODDITY);
    let s = resolve_top(&cast(&s, P0, &RIFTSWEEPER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(odd)]);
    let s = settle(&s);
    assert!(find_in_library(&s, P1, &VEILING_ODDITY).is_some());
}

/// Summoner's Pact: search for a green creature card; at your next upkeep pay
/// {2}{G}{G} or lose the game.
#[test]
fn summoners_pact_tutors_and_demands_payment() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .hand(P0, &[SUMMONERS_PACT])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
            .library(P0, &[SHOCK, GRIZZLY_BEARS, SQUIRE])
            .unknown_library(P1, 10)
            .build();
        let forests = s.find_all_on_battlefield(P0, &FOREST);
        let mut s = resolve_top(&cast(&s, P0, &SUMMONERS_PACT, vec![], Payment::default()));
        for _ in 0..4 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseCards { candidates, .. },
                    ..
                }) => {
                    assert_eq!(candidates.len(), 1, "only the green creature");
                    choose(&s, P0, candidates.clone())
                }
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
        assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
        let turn = s.turn.number;
        let mut s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(
                    &s,
                    P0,
                    if pay_it {
                        Some(Payment::tap(&forests))
                    } else {
                        None
                    },
                ),
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
        s
    };
    assert_eq!(run(false).status, GameStatus::Finished { winner: Some(P1) });
    assert_eq!(run(true).status, GameStatus::InProgress);
}

fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn spore() -> CounterKind {
    CounterKind::Named("spore".into())
}

/// Utopia Mycon: a spore counter each upkeep; three spore counters make a
/// Saproling (two are not enough); sacrificing a Saproling adds one mana of
/// any color, and only a Saproling can be sacrificed.
#[test]
fn utopia_mycon_spores_saprolings_and_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[UTOPIA_MYCON])
        .counters(P0, &UTOPIA_MYCON, spore(), 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let m = bf(&s, P0, &UTOPIA_MYCON);
    let make = ability_index(&s, m, "Create a 1/1 green Saproling");
    assert!(activate(&s, P0, m, make, vec![], Payment::default()).is_err());
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = settle(&s);
    let m = bf(&s, P0, &UTOPIA_MYCON);
    assert_eq!(s.object(m).unwrap().counter(&spore()), 3);
    let s = settle(&activate(&s, P0, m, make, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(m).unwrap().counter(&spore()), 0);
    let sap = named(&s, "Saproling Token");
    assert_eq!(sap.len(), 1);
    // The mana ability: only a Saproling pays, and the color is chosen.
    let mana_ab = 2;
    let bad = Payment {
        additional: vec![AdditionalCost::Sacrifice(m)],
        ..Payment::default()
    };
    assert!(activate_for_mana(&s, P0, m, mana_ab, bad, ManaType::Blue).is_err());
    let good = Payment {
        additional: vec![AdditionalCost::Sacrifice(sap[0])],
        ..Payment::default()
    };
    let s = activate_for_mana(&s, P0, m, mana_ab, good, ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(named(&s, "Saproling Token").is_empty());
}

/// Wrap in Vigor: a separate regeneration shield on each creature you
/// control as it resolves; the opponent's creatures get none.
#[test]
fn wrap_in_vigor_regenerates_each_of_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WRAP_IN_VIGOR, DAY_OF_JUDGMENT])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRAP_IN_VIGOR, vec![], Payment::from_pool()));
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Baru, Fist of Krosa: whenever a Forest enters (yours or an opponent's),
/// your green creatures get +1/+1 and trample until end of turn; other
/// creatures and the opponent's don't.
#[test]
fn baru_pumps_green_creatures_when_any_forest_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BARU_FIST_OF_KROSA, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .build();
    let baru = bf(&s, P0, &BARU_FIST_OF_KROSA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!((s.power(baru), s.toughness(baru)), (Some(5), Some(5)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
    assert!(!s.has_keyword(giant, Keyword::Trample));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
    // The opponent's Forest triggers it too.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[BARU_FIST_OF_KROSA])
        .hand(P1, &[FOREST])
        .build();
    let s = settle(&play_land(&s, P1, &FOREST));
    let baru = bf(&s, P0, &BARU_FIST_OF_KROSA);
    assert_eq!(s.power(baru), Some(5));
}

/// Baru's grandeur: discarding another Baru makes an X/X Wurm, X the lands
/// you control as it resolves.
#[test]
fn baru_grandeur_makes_a_wurm_as_big_as_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[BARU_FIST_OF_KROSA, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[BARU_FIST_OF_KROSA])
        .build();
    let baru = bf(&s, P0, &BARU_FIST_OF_KROSA);
    let g = ability_index(&s, baru, "Grandeur");
    let copy = s.find_in_hand(P0, &BARU_FIST_OF_KROSA).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(copy)],
        ..Payment::default()
    };
    let s = settle(&activate(&s, P0, baru, g, vec![], pay).unwrap());
    let wurm = named(&s, "Wurm Token");
    assert_eq!(wurm.len(), 1);
    assert_eq!((s.power(wurm[0]), s.toughness(wurm[0])), (Some(3), Some(3)));
    assert!(s.find_in_graveyard(P0, &BARU_FIST_OF_KROSA).is_some());
    // No other Baru in hand: nothing to discard.
    assert!(activate(&s, P0, baru, g, vec![], Payment::default()).is_err());
}

/// Centaur Omenreader: only while it is tapped do creature spells cost {2}
/// less.
#[test]
fn centaur_omenreader_discounts_creatures_while_tapped() {
    for tapped in [false, true] {
        let sc = Scenario::new().hand(P0, &[HILL_GIANT]);
        let sc = if tapped {
            sc.battlefield_tapped(P0, &[CENTAUR_OMENREADER])
        } else {
            sc.battlefield(P0, &[CENTAUR_OMENREADER])
        };
        let s = sc
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let card = s.find_in_hand(P0, &HILL_GIANT).unwrap();
        let r = cast_from(&s, P0, card, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), tapped, "Hill Giant for {{1}}{{R}}");
    }
}

/// Edge of Autumn: with four or fewer lands, fetch a basic land tapped;
/// with five or more it does nothing as it resolves. Cycling by
/// sacrificing a land.
#[test]
fn edge_of_autumn_checks_lands_as_it_resolves() {
    for (lands, fetches) in [(4usize, true), (5, false)] {
        let s = Scenario::new()
            .hand(P0, &[EDGE_OF_AUTUMN])
            .battlefield(P0, &vec![MOUNTAIN; lands])
            .library(P0, &[FOREST, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &EDGE_OF_AUTUMN, vec![], Payment::from_pool()));
        let s = match find_in_library(&s, P0, &FOREST) {
            Some(f) if s.pending.is_some() => choose(&s, P0, vec![f]),
            _ => s,
        };
        match s.find_on_battlefield(P0, &FOREST) {
            Some(f) => {
                assert!(fetches);
                assert!(s.object(f).unwrap().tapped);
            }
            None => assert!(!fetches),
        }
    }
    let s = Scenario::new()
        .hand(P0, &[EDGE_OF_AUTUMN])
        .battlefield(P0, &[MOUNTAIN])
        .library(P0, &[FOREST])
        .build();
    let card = s.find_in_hand(P0, &EDGE_OF_AUTUMN).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let mountain = bf(&s, P0, &MOUNTAIN);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(mountain)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, card, i, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Muraganda Petroglyphs: creatures with no abilities get +2/+2; a creature
/// with an ability (Llanowar Elves) or that gained one (Sporoloth Ancient
/// gives every creature an activated ability) doesn't.
#[test]
fn muraganda_petroglyphs_only_helps_creatures_without_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[MURAGANDA_PETROGLYPHS, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(1), Some(1)));
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MURAGANDA_PETROGLYPHS, GRIZZLY_BEARS, SPOROLOTH_ANCIENT],
        )
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

/// Nacatl War-Pride: must be blocked by exactly one creature if able
/// (not two, not zero); when it attacks, a tapped and attacking copy per
/// creature the defending player controls, exiled at the next end step.
#[test]
fn nacatl_war_pride_needs_exactly_one_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NACATL_WAR_PRIDE])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let n = bf(&s, P0, &NACATL_WAR_PRIDE);
    let s = settle(&attack(&s, P0, &[n], P1));
    // Two copies (one per creature P1 controls), tapped and attacking; they
    // don't trigger again as they enter.
    let all = named(&s, "Nacatl War-Pride");
    assert_eq!(all.len(), 3);
    for id in &all {
        assert!(s.object(*id).unwrap().is_attacking());
    }
    assert_eq!(
        all.iter()
            .filter(|id| s.object(**id).unwrap().tapped)
            .count(),
        3
    );
    let s = to_declare_blockers(&s);
    let theirs = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    // Nobody blocking, or two on one attacker, is illegal; one each is fine.
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs[0], n), (theirs[1], n)]).is_err());
    let blocked = try_declare_blocks(&s, P1, &[(theirs[0], n), (theirs[1], all[1])]);
    assert!(blocked.is_ok(), "{blocked:?}");
    // The copies are exiled at the next end step.
    let s = advance_until(&blocked.unwrap(), |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert_eq!(named(&s, "Nacatl War-Pride").len(), 1);
}

/// Nacatl War-Pride: its attack trigger copies it as it last existed even
/// if it left the battlefield first (it was killed in response).
#[test]
fn nacatl_war_pride_copies_still_enter_if_it_left() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NACATL_WAR_PRIDE])
        .battlefield(P1, &[GRIZZLY_BEARS, SWAMP, SWAMP])
        .hand(P1, &[DOOM_BLADE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let n = bf(&s, P0, &NACATL_WAR_PRIDE);
    let s = attack(&s, P0, &[n], P1);
    assert_eq!(s.stack.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(n)],
        Payment::tap(&swamps),
    ));
    assert!(s.find_on_battlefield(P0, &NACATL_WAR_PRIDE).is_none());
    let s = settle(&s);
    assert_eq!(named(&s, "Nacatl War-Pride").len(), 1);
}

/// Quagnoth: returned to hand when an opponent's spell makes you discard
/// it, not when you discard it yourself.
#[test]
fn quagnoth_returns_when_an_opponent_makes_you_discard_it() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .hand(P0, &[QUAGNOTH, GRIZZLY_BEARS])
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &QUAGNOTH).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Discarded by its own controller's spell: it stays in the graveyard.
    let s = Scenario::new()
        .hand(P0, &[QUAGNOTH, GRIZZLY_BEARS, MIND_ROT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &QUAGNOTH).is_some());
    assert!(s.find_in_hand(P0, &QUAGNOTH).is_none());
}

/// Quagnoth: split second (nothing can be cast in response) and shroud.
#[test]
fn quagnoth_has_shroud_and_split_second() {
    let s = Scenario::new()
        .hand(P0, &[QUAGNOTH, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &QUAGNOTH, vec![], Payment::from_pool());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err());
    let s = resolve_top(&s);
    let q = bf(&s, P0, &QUAGNOTH);
    assert!(s.has_keyword(q, Keyword::Shroud));
    assert!(cast_from(&s, P0, bolt, vec![Target::Object(q)], Payment::from_pool()).is_err());
}

/// Spellwild Ouphe: spells that target it cost {2} less, whoever casts
/// them; spells that target something else don't.
#[test]
fn spellwild_ouphe_discounts_spells_targeting_it() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[SPELLWILD_OUPHE, GRIZZLY_BEARS])
        .hand(P1, &[DOOM_BLADE, DOOM_BLADE])
        .mana(P1, ManaType::Black, 1)
        .build();
    let ouphe = bf(&s, P0, &SPELLWILD_OUPHE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cards = s.player(P1).hand.clone();
    let on_bears = cast_from(
        &s,
        P1,
        cards[0],
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert!(on_bears.is_err(), "{{1}}{{B}} with one mana");
    let on_ouphe = cast_from(
        &s,
        P1,
        cards[0],
        vec![Target::Object(ouphe)],
        Payment::from_pool(),
    );
    assert!(on_ouphe.is_ok(), "{{B}} with one mana: {on_ouphe:?}");
}

/// Sporoloth Ancient: every creature you control gets the ability (a
/// creature with two spore counters makes a Saproling; one without can't);
/// a Thallid can use either its own or the Ancient's.
#[test]
fn sporoloth_ancient_gives_every_creature_the_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[SPOROLOTH_ANCIENT, GRIZZLY_BEARS, THALLID])
        .counters(P0, &GRIZZLY_BEARS, spore(), 2)
        .counters(P0, &THALLID, spore(), 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let ancient = bf(&s, P0, &SPOROLOTH_ANCIENT);
    let thallid = bf(&s, P0, &THALLID);
    let i = ability_index(&s, bears, "Remove two spore counters");
    assert!(activate(&s, P0, ancient, i, vec![], Payment::default()).is_err());
    let s2 = settle(&activate(&s, P0, bears, i, vec![], Payment::default()).unwrap());
    assert_eq!(s2.object(bears).unwrap().counter(&spore()), 0);
    assert_eq!(named(&s2, "Saproling Token").len(), 1);
    let j = ability_index(&s, thallid, "Remove two spore counters");
    let s3 = settle(&activate(&s, P0, thallid, j, vec![], Payment::default()).unwrap());
    assert_eq!(named(&s3, "Saproling Token").len(), 1);
}

/// Quagnoth: if the opponent's Leyline of the Void sends it to exile
/// instead of the graveyard, the trigger fires from exile and returns it.
#[test]
fn quagnoth_returns_from_exile_when_discarded_under_a_leyline() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_THE_VOID])
        .hand(P0, &[MIND_ROT])
        .hand(P1, &[QUAGNOTH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &QUAGNOTH).is_some());
}
