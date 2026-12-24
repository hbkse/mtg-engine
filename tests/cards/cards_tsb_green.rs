//! Behaviour tests for the green Time Spiral "Timeshifted" (TSB) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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

fn spore_counter() -> CounterKind {
    CounterKind::Named("spore".into())
}

/// Avoid Fate: counter target instant or Aura spell that targets a permanent
/// you control (not a sorcery, not a spell aimed elsewhere).
#[test]
fn avoid_fate_counters_an_instant_aimed_at_your_permanent() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK, SHOCK])
        .hand(P0, &[AVOID_FATE])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let at_theirs = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let at_mine = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &AVOID_FATE,
            vec![Target::Object(at_theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "that Shock targets a permanent P0 doesn't control"
    );
    let s = settle(&cast(
        &s,
        P0,
        &AVOID_FATE,
        vec![Target::Object(at_mine)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
}

/// Call of the Herd: a 3/3 Elephant; flashback {3}{G}.
#[test]
fn call_of_the_herd_makes_elephants_twice() {
    let s = Scenario::new()
        .hand(P0, &[CALL_OF_THE_HERD])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CALL_OF_THE_HERD,
        vec![],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard(P0, &CALL_OF_THE_HERD).unwrap();
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let elephants: Vec<_> = s
        .battlefield
        .iter()
        .copied()
        .filter(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Elephant Token")
        })
        .collect();
    assert_eq!(elephants.len(), 2);
    assert_eq!(
        (s.power(elephants[0]), s.toughness(elephants[0])),
        (Some(3), Some(3))
    );
    exiled(&s, &CALL_OF_THE_HERD);
}

/// Hail Storm: 2 damage to each attacking creature and 1 damage to you and
/// each creature you control.
#[test]
fn hail_storm_hits_attackers_and_your_side() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[HAIL_STORM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mine = bf(&s, P0, &HILL_GIANT);
    let theirs_giant = s.find_all_on_battlefield(P1, &HILL_GIANT)[0];
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[theirs_giant, bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &HAIL_STORM, vec![], Payment::from_pool()));
    assert!(
        s.object(bears).is_none(),
        "2 damage kills the attacking Bears"
    );
    assert_eq!(s.object(theirs_giant).unwrap().damage, 2);
    assert_eq!(s.object(mine).unwrap().damage, 1);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 20);
}

/// Hunting Moa: echo {2}{G}; when it enters or dies, put a +1/+1 counter on
/// target creature.
#[test]
fn hunting_moa_pumps_when_it_enters_and_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HUNTING_MOA, SHOCK, SHOCK])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &HUNTING_MOA, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(3));
    let moa = bf(&s, P0, &HUNTING_MOA);
    let mut s = s;
    s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(moa)],
        Payment::from_pool(),
    );
    s = resolve_top(&s);
    s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    s = settle(&s);
    assert!(s.find_in_graveyard(P0, &HUNTING_MOA).is_some());
    assert_eq!(s.power(bears), Some(4), "a second counter when it died");
}

/// Jolrael, Empress of Beasts: "{2}{G}, {T}, Discard two cards: All lands
/// target player controls become 3/3 creatures until end of turn."
#[test]
fn jolrael_animates_a_players_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[JOLRAEL_EMPRESS_OF_BEASTS])
        .battlefield(P1, &[FOREST, ISLAND])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let jolrael = bf(&s, P0, &JOLRAEL_EMPRESS_OF_BEASTS);
    let i = ability_index(&s, jolrael, "All lands target player controls");
    let hand = s.player(P0).hand.clone();
    let pay = Payment {
        additional: hand.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, jolrael, i, vec![Target::Player(P1)], pay).unwrap());
    let forest = bf(&s, P1, &FOREST);
    let island = bf(&s, P1, &ISLAND);
    let mountain = bf(&s, P0, &MOUNTAIN);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert_eq!(s.power(island), Some(3));
    assert_eq!(s.power(mountain), None, "only the target player's lands");
    assert!(
        s.characteristics(forest)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

fn cloudscraper(pay_gg: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[KROSAN_CLOUDSCRAPER, FOREST, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    if pay_gg {
        let forests = s.find_all_on_battlefield(P0, &FOREST);
        pay(&s, P0, Some(Payment::tap(&forests)))
    } else {
        pay(&s, P0, None)
    }
}

/// Krosan Cloudscraper: at your upkeep, sacrifice it unless you pay {G}{G}.
#[test]
fn krosan_cloudscraper_needs_gg_each_upkeep() {
    let paid = cloudscraper(true);
    assert!(paid.find_on_battlefield(P0, &KROSAN_CLOUDSCRAPER).is_some());
    let unpaid = cloudscraper(false);
    assert!(
        unpaid
            .find_on_battlefield(P0, &KROSAN_CLOUDSCRAPER)
            .is_none()
    );
}

/// Krosan Cloudscraper: a 13/13 with morph {7}{G}{G}.
#[test]
fn krosan_cloudscraper_is_huge_and_morphs() {
    let s = Scenario::new()
        .hand(P0, &[KROSAN_CLOUDSCRAPER])
        .mana(P0, ManaType::Green, 12)
        .build();
    let card = s.find_in_hand(P0, &KROSAN_CLOUDSCRAPER).unwrap();
    let morph = || Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = act(&s, GameAction::cast(P0, card).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(13), Some(13)));
}

/// Scragnoth: this spell can't be countered; protection from blue.
#[test]
fn scragnoth_resists_counterspells_and_blue() {
    let s = Scenario::new()
        .hand(P0, &[SCRAGNOTH])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 5)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &SCRAGNOTH, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    let scragnoth = bf(&s, P0, &SCRAGNOTH);
    assert_eq!(
        (s.power(scragnoth), s.toughness(scragnoth)),
        (Some(3), Some(4))
    );
}

/// Spike Feeder: enters with two +1/+1 counters; "{2}, Remove a counter:
/// put a +1/+1 counter on target creature"; "Remove a counter: gain 2 life".
#[test]
fn spike_feeder_shares_counters_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[SPIKE_FEEDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &SPIKE_FEEDER, vec![], Payment::from_pool()));
    let feeder = bf(&s, P0, &SPIKE_FEEDER);
    assert_eq!((s.power(feeder), s.toughness(feeder)), (Some(2), Some(2)));
    let give = ability_index(&s, feeder, "Put a +1/+1 counter");
    let gain = ability_index(&s, feeder, "You gain 2 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            feeder,
            give,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    let s = resolve_top(&activate(&s, P0, feeder, gain, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(
        s.find_in_graveyard(P0, &SPIKE_FEEDER).is_some(),
        "no counters left: it dies"
    );
}

fn slug_position(pay_it: bool) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPITTING_SLUG, FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let slug = bf(&s, P0, &SPITTING_SLUG);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    let s = try_declare_blocks(&s, P0, &[(slug, bears)]).unwrap();
    let s = resolve_top(&s);
    if pay_it {
        let forests = s.find_all_on_battlefield(P0, &FOREST);
        pay(&s, P0, Some(Payment::tap(&forests)))
    } else {
        pay(&s, P0, None)
    }
}

/// Spitting Slug: when it blocks or becomes blocked, you may pay {1}{G}: it
/// gains first strike; otherwise each creature blocking or blocked by it
/// does.
#[test]
fn spitting_slug_chooses_who_gets_first_strike() {
    let s = slug_position(true);
    let slug = bf(&s, P0, &SPITTING_SLUG);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(slug, Keyword::FirstStrike));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let s = slug_position(false);
    let slug = bf(&s, P0, &SPITTING_SLUG);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(slug, Keyword::FirstStrike));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Thallid: a spore counter at each of your upkeeps; three make a Saproling.
#[test]
fn thallid_grows_spores_into_a_saproling() {
    let s = Scenario::new()
        .battlefield(P0, &[THALLID])
        .counters(P0, &THALLID, spore_counter(), 3)
        .build();
    let thallid = bf(&s, P0, &THALLID);
    let i = ability_index(&s, thallid, "Create a 1/1 green Saproling");
    let s = resolve_top(&activate(&s, P0, thallid, i, vec![], Payment::default()).unwrap());
    assert!(s.battlefield.iter().any(|b| {
        s.object(*b)
            .is_some_and(|o| o.card.name == "Saproling Token")
    }));
    let s = Scenario::new()
        .battlefield(P0, &[THALLID])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = settle(&s);
    let thallid = bf(&s, P0, &THALLID);
    assert_eq!(s.object(thallid).unwrap().counter(&spore_counter()), 1);
}

/// Thornscape Battlemage: kicker {R} (2 damage to any target) and/or {W}
/// (destroy target artifact); each trigger needs its own kicker.
#[test]
fn thornscape_battlemage_has_two_kickers() {
    let cast_with = |kicks: &[usize]| {
        let s = Scenario::new()
            .hand(P0, &[THORNSCAPE_BATTLEMAGE])
            .battlefield(P1, &[SOL_RING])
            .mana(P0, ManaType::Green, 3)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .build();
        let card = s.find_in_hand(P0, &THORNSCAPE_BATTLEMAGE).unwrap();
        let mut pay = Payment::from_pool();
        pay.additional = kicks.iter().map(|k| AdditionalCost::KickerAt(*k)).collect();
        let ring = bf(&s, P1, &SOL_RING);
        let mut s = resolve_top(&act(&s, GameAction::cast(P0, card).payment(pay).build()));
        // Targets for each kicked trigger, in order: R then W.
        let mut targets = vec![];
        if kicks.contains(&0) {
            targets.push(Target::Player(P1));
        }
        if kicks.contains(&1) {
            targets.push(Target::Object(ring));
        }
        if s.pending.is_some() && !targets.is_empty() {
            for t in targets {
                s = choose_targets(&s, P0, vec![t]);
            }
        }
        (settle(&s), ring)
    };
    let (none, ring) = cast_with(&[]);
    assert!(none.object(ring).is_some());
    assert_eq!(none.player(P1).life, 20);
    let (red, _) = cast_with(&[0]);
    assert_eq!(red.player(P1).life, 18);
    let (white, ring) = cast_with(&[1]);
    assert!(white.object(ring).is_none());
    assert_eq!(white.player(P1).life, 20);
    let (both, ring) = cast_with(&[0, 1]);
    assert!(both.object(ring).is_none());
    assert_eq!(both.player(P1).life, 18);
}

/// Scragnoth: protection from blue (a blue creature can't block it).
#[test]
fn scragnoth_has_protection_from_blue() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCRAGNOTH])
        .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .build();
    let scragnoth = bf(&s, P0, &SCRAGNOTH);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[scragnoth], P1));
    assert!(try_declare_blocks(&s, P1, &[(air, scragnoth)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, scragnoth)]).is_ok());
}

/// Verdeloth the Ancient: Saproling creatures and other Treefolk creatures
/// get +1/+1; kicked with {X}, it makes X Saprolings (not itself pumped).
#[test]
fn verdeloth_pumps_saprolings_and_treefolk_and_kicks_for_x() {
    let s = Scenario::new()
        .hand(P0, &[VERDELOTH_THE_ANCIENT])
        .mana(P0, ManaType::Green, 8)
        .build();
    let card = s.find_in_hand(P0, &VERDELOTH_THE_ANCIENT).unwrap();
    let mut pay = Payment::from_pool();
    pay.additional = vec![AdditionalCost::Kicker { times: 1 }];
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card).x(2).payment(pay).build(),
    ));
    let verdeloth = bf(&s, P0, &VERDELOTH_THE_ANCIENT);
    assert_eq!(
        (s.power(verdeloth), s.toughness(verdeloth)),
        (Some(4), Some(7))
    );
    let saprolings: Vec<_> = s
        .battlefield
        .iter()
        .copied()
        .filter(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Saproling Token")
        })
        .collect();
    assert_eq!(saprolings.len(), 2);
    assert_eq!(
        (s.power(saprolings[0]), s.toughness(saprolings[0])),
        (Some(2), Some(2))
    );
    // Unkicked: no Saprolings.
    let s = Scenario::new()
        .hand(P0, &[VERDELOTH_THE_ANCIENT])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &VERDELOTH_THE_ANCIENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.battlefield.iter().any(|b| {
        s.object(*b)
            .is_some_and(|o| o.card.name == "Saproling Token")
    }));
}

/// Wall of Roots: defender; "Put a -0/-1 counter on this creature: Add {G}.
/// Activate only once each turn."
#[test]
fn wall_of_roots_makes_mana_once_per_turn() {
    let s = Scenario::new().battlefield(P0, &[WALL_OF_ROOTS]).build();
    let wall = bf(&s, P0, &WALL_OF_ROOTS);
    assert!(s.has_keyword(wall, Keyword::Defender));
    let i = (0..s.characteristics(wall).unwrap().abilities.len())
        .find(|i| {
            matches!(
                s.characteristics(wall).unwrap().abilities[*i],
                Ability::Activated(ActivatedAbility {
                    mana_ability: true,
                    ..
                })
            )
        })
        .unwrap();
    let s = activate(&s, P0, wall, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(0), Some(4)));
    assert!(
        activate(&s, P0, wall, i, vec![], Payment::default()).is_err(),
        "once each turn"
    );
}
