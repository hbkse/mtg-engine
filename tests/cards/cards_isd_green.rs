//! Behaviour tests for the green Innistrad (ISD) cards: each test casts,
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

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A turn-1 End-step position with a werewolf (back face up when `back`)
/// and bolts for both players, libraries for both.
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

/// Ambush Viper: flash, deathtouch. Avacyn's Pilgrim: {T}: add {W}.
#[test]
fn ambush_viper_and_avacyns_pilgrim() {
    let s = Scenario::new()
        .battlefield(P0, &[AMBUSH_VIPER, AVACYNS_PILGRIM])
        .hand(P0, &[DOOMED_TRAVELER])
        .build();
    let v = s.find_on_battlefield(P0, &AMBUSH_VIPER).unwrap();
    let p = s.find_on_battlefield(P0, &AVACYNS_PILGRIM).unwrap();
    assert!(s.has_keyword(v, Keyword::Flash) && s.has_keyword(v, Keyword::Deathtouch));
    let s = activate(&s, P0, p, 0, vec![], Payment::default()).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DOOMED_TRAVELER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &DOOMED_TRAVELER).is_some(),
        "paid with {{W}}"
    );
}

/// Boneyard Wurm: the number of creature cards in your graveyard.
#[test]
fn boneyard_wurm_counts_creature_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BONEYARD_WURM])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    let w = s.find_on_battlefield(P0, &BONEYARD_WURM).unwrap();
    assert_eq!(stats(&s, w), (Some(2), Some(2)));
}

/// Caravan Vigil: a basic land to hand; with morbid, optionally onto the
/// battlefield.
#[test]
fn caravan_vigil_fetches_a_basic_land() {
    let build = |died: bool| {
        Scenario::new()
            .hand(P0, &[CARAVAN_VIGIL])
            .library(P0, &[GRIZZLY_BEARS, FOREST, SHOCK])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = settle(&cast(
        &build(false),
        P0,
        &CARAVAN_VIGIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let f = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![f])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "no morbid: hand");
    // Morbid: asks where to put it.
    let s = settle(&cast(
        &build(true),
        P0,
        &CARAVAN_VIGIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ) {
        let f = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![f])
    } else {
        s
    };
    let s = option(&s, P0, 0);
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_some(),
        "morbid: battlefield"
    );
}

/// Darkthicket Wolf: +2/+2 once each turn.
#[test]
fn darkthicket_wolf_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKTHICKET_WOLF])
        .mana(P0, ManaType::Green, 6)
        .build();
    let w = s.find_on_battlefield(P0, &DARKTHICKET_WOLF).unwrap();
    let i = ability_index(&s, w, "+2/+2");
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, w), (Some(4), Some(4)));
    assert!(activate(&s, P0, w, i, vec![], Payment::from_pool()).is_err());
}

/// Elder of Laurels: +X/+X, X = creatures you control.
#[test]
fn elder_of_laurels_pumps_by_the_creature_count() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDER_OF_LAURELS, GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let e = s.find_on_battlefield(P0, &ELDER_OF_LAURELS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, e, "Target creature gets");
    let s = settle(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, bears), (Some(5), Some(5)));
}

/// Festerhide Boar: two counters with morbid.
#[test]
fn festerhide_boar_enters_with_counters_with_morbid() {
    for (died, counters) in [(false, 0), (true, 2)] {
        let s = Scenario::new()
            .hand(P0, &[FESTERHIDE_BOAR])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Green, 4)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &FESTERHIDE_BOAR,
            vec![],
            Payment::from_pool(),
        ));
        let b = s.find_on_battlefield(P0, &FESTERHIDE_BOAR).unwrap();
        assert_eq!(plus(&s, b), counters, "morbid {died}");
    }
}

/// Full Moon's Rise: Werewolves get +1/+0 and trample; sacrifice to
/// regenerate them.
#[test]
fn full_moons_rise_helps_werewolves() {
    let s = Scenario::new()
        .battlefield(P0, &[FULL_MOONS_RISE, GRIZZLY_BEARS])
        .battlefield(P0, &[GATSTAF_SHEPHERD_GATSTAF_HOWLER])
        .build();
    let w = s
        .find_on_battlefield(P0, &GATSTAF_SHEPHERD_GATSTAF_HOWLER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, w), (Some(3), Some(2)));
    assert!(s.has_keyword(w, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Trample));
    let rise = s.find_on_battlefield(P0, &FULL_MOONS_RISE).unwrap();
    let i = ability_index(&s, rise, "Regenerate all Werewolf");
    let s = settle(&activate(&s, P0, rise, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &FULL_MOONS_RISE).is_none());
}

/// Gnaw to the Bone: 2 life per creature card in your graveyard; flashback.
#[test]
fn gnaw_to_the_bone_gains_life_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[GNAW_TO_THE_BONE])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GNAW_TO_THE_BONE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    let card = s.find_in_graveyard(P0, &GNAW_TO_THE_BONE).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(s.player(P0).life, 28);
}

/// Grave Bramble: defender; protection from Zombies prevents their damage.
#[test]
fn grave_bramble_takes_no_damage_from_zombies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ABATTOIR_GHOUL, GRIZZLY_BEARS])
        .battlefield(P1, &[GRAVE_BRAMBLE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ghoul = s.find_on_battlefield(P0, &ABATTOIR_GHOUL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bramble = s.find_on_battlefield(P1, &GRAVE_BRAMBLE).unwrap();
    assert!(s.has_keyword(bramble, Keyword::Defender));
    let s = attack(&s, P0, &[ghoul, bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bramble, ghoul);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(bramble).unwrap().damage, 0, "prevented");
    // Damage from a non-Zombie isn't.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRAVE_BRAMBLE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bramble = s.find_on_battlefield(P1, &GRAVE_BRAMBLE).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bramble, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(bramble).unwrap().damage, 2);
}

/// Hollowhenge Scavenger: morbid, gain 5 life.
#[test]
fn hollowhenge_scavenger_gains_life_with_morbid() {
    for (died, life) in [(false, 20), (true, 25)] {
        let s = Scenario::new()
            .hand(P0, &[HOLLOWHENGE_SCAVENGER])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Green, 5)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &HOLLOWHENGE_SCAVENGER,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, life, "morbid {died}");
    }
}

#[test]
fn green_werewolves_transform_with_the_spell_count() {
    check_werewolf(&GATSTAF_SHEPHERD_GATSTAF_HOWLER, 2, 3);
    check_werewolf(&GRIZZLED_OUTCASTS_KRALLENHORDE_WANTONS, 4, 7);
    let s = Scenario::new()
        .battlefield_transformed(P0, &[GATSTAF_SHEPHERD_GATSTAF_HOWLER])
        .build();
    let h = s
        .find_on_battlefield(P0, &GATSTAF_SHEPHERD_GATSTAF_HOWLER)
        .unwrap();
    assert!(s.has_keyword(h, Keyword::Intimidate));
}

/// Daybreak Ranger: shoots fliers; as Nightfall Predator it fights.
#[test]
fn daybreak_ranger_shoots_fliers_and_fights_when_transformed() {
    check_werewolf(&DAYBREAK_RANGER_NIGHTFALL_PREDATOR, 2, 4);
    let s = Scenario::new()
        .battlefield(P0, &[DAYBREAK_RANGER_NIGHTFALL_PREDATOR])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let r = s
        .find_on_battlefield(P0, &DAYBREAK_RANGER_NIGHTFALL_PREDATOR)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, r, "2 damage to target creature with flying");
    assert!(
        activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(angel).unwrap().damage, 2);

    let s = Scenario::new()
        .battlefield_transformed(P0, &[DAYBREAK_RANGER_NIGHTFALL_PREDATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let r = s
        .find_on_battlefield(P0, &DAYBREAK_RANGER_NIGHTFALL_PREDATOR)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, r, "fights target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(r).unwrap().damage, 2);
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Kessig Cagebreakers: a tapped, attacking Wolf per creature card in your
/// graveyard.
#[test]
fn kessig_cagebreakers_makes_attacking_wolves() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KESSIG_CAGEBREAKERS])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = s.find_on_battlefield(P0, &KESSIG_CAGEBREAKERS).unwrap();
    let s = attack(&s, P0, &[c], P1);
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Wolf Token"), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 13, "3 + 2 + 2");
}

/// Lumberknot and Kindercatch: Lumberknot grows when any creature dies.
#[test]
fn lumberknot_grows_when_a_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMBERKNOT, KINDERCATCH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let l = s.find_on_battlefield(P0, &LUMBERKNOT).unwrap();
    let k = s.find_on_battlefield(P0, &KINDERCATCH).unwrap();
    assert!(s.has_keyword(l, Keyword::Hexproof));
    assert_eq!(stats(&s, k), (Some(6), Some(6)));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, l), 1);
}

/// Make a Wish: two cards at random from the graveyard to hand.
#[test]
fn make_a_wish_returns_two_cards() {
    let s = Scenario::new()
        .hand(P0, &[MAKE_A_WISH])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(&s, P0, &MAKE_A_WISH, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "one left, plus Make a Wish"
    );
}

/// Mayor of Avabruck: other Humans +1/+1; Howlpack Alpha makes Wolves.
#[test]
fn mayor_of_avabruck_pumps_humans_and_transforms_into_a_wolf_maker() {
    check_werewolf(&MAYOR_OF_AVABRUCK_HOWLPACK_ALPHA, 1, 3);
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MAYOR_OF_AVABRUCK_HOWLPACK_ALPHA,
                DOOMED_TRAVELER,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let h = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, h), (Some(2), Some(2)));
    assert_eq!(stats(&s, b), (Some(2), Some(2)));
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield_transformed(P0, &[MAYOR_OF_AVABRUCK_HOWLPACK_ALPHA])
        .battlefield(P0, &[GRIZZLY_BEARS, DOOMED_TRAVELER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let h = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    assert_eq!(stats(&s, b), (Some(2), Some(2)), "not a Werewolf or Wolf");
    assert_eq!(stats(&s, h), (Some(1), Some(1)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Wolf Token"), 1);
    let wolf = s
        .permanents()
        .find(|o| o.card.name == "Wolf Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(
        stats(&s, wolf),
        (Some(3), Some(3)),
        "other Wolves get +1/+1"
    );
}

/// Moldgraf Monstrosity: dies, exiles itself, returns two creature cards at
/// random from the graveyard to the battlefield.
#[test]
fn moldgraf_monstrosity_returns_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLDGRAF_MONSTROSITY])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL, SHOCK])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let m = s.find_on_battlefield(P0, &MOLDGRAF_MONSTROSITY).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(m)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &MOLDGRAF_MONSTROSITY).is_none(),
        "exiled"
    );
    let back = ["Grizzly Bears", "Bear Cub", "Serra Angel"]
        .iter()
        .filter(|n| named(&s, P0, n) == 1)
        .count();
    assert_eq!(back, 2);
}

/// Moonmist: transforms Humans; only Werewolves and Wolves deal combat damage.
#[test]
fn moonmist_transforms_humans_and_stops_combat_damage() {
    let s = Scenario::new()
        .hand(P0, &[MOONMIST])
        .battlefield(
            P0,
            &[
                MAYOR_OF_AVABRUCK_HOWLPACK_ALPHA,
                GRIZZLY_BEARS,
                DOOMED_TRAVELER,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mayor = s
        .find_on_battlefield(P0, &MAYOR_OF_AVABRUCK_HOWLPACK_ALPHA)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(&s, P0, &MOONMIST, vec![], Payment::from_pool()));
    assert_eq!(face_name(&s, mayor), "Howlpack Alpha");
    assert!(
        s.find_on_battlefield(P0, &DOOMED_TRAVELER).is_some(),
        "not double-faced"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, mayor], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17, "only the Werewolf's 3");
}

/// Parallel Lives: twice as many tokens.
#[test]
fn parallel_lives_doubles_your_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[PARALLEL_LIVES])
        .hand(P0, &[MIDNIGHT_HAUNTING])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MIDNIGHT_HAUNTING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Spirit Token"), 4);
}

/// Somberwald Spider: reach; counters with morbid.
#[test]
fn somberwald_spider_gets_counters_with_morbid() {
    for (died, counters) in [(false, 0), (true, 2)] {
        let s = Scenario::new()
            .hand(P0, &[SOMBERWALD_SPIDER])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Green, 5)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &SOMBERWALD_SPIDER,
            vec![],
            Payment::from_pool(),
        ));
        let sp = s.find_on_battlefield(P0, &SOMBERWALD_SPIDER).unwrap();
        assert!(s.has_keyword(sp, Keyword::Reach));
        assert_eq!(plus(&s, sp), counters);
    }
}

/// Spider Spawning: a Spider per creature card; flashback {6}{B}.
#[test]
fn spider_spawning_makes_spiders_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[SPIDER_SPAWNING])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SPIDER_SPAWNING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Spider Token"), 2);
    let card = s.find_in_graveyard(P0, &SPIDER_SPAWNING).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(named(&s, P0, "Spider Token"), 4);
}

/// Splinterfright: P/T from the graveyard; mills two each upkeep.
#[test]
fn splinterfright_counts_creature_cards_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[SPLINTERFRIGHT])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .build();
    let sf = s.find_on_battlefield(P0, &SPLINTERFRIGHT).unwrap();
    assert_eq!(stats(&s, sf), (Some(2), Some(2)));
    assert!(s.has_keyword(sf, Keyword::Trample));
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .battlefield(P0, &[SPLINTERFRIGHT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Travel Preparations: counters on up to two creatures; flashback {1}{W}.
#[test]
fn travel_preparations_puts_counters_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[TRAVEL_PREPARATIONS])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TRAVEL_PREPARATIONS,
        vec![Target::Object(bears), Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((plus(&s, bears), plus(&s, cub)), (1, 1));
    let card = s.find_in_graveyard(P0, &TRAVEL_PREPARATIONS).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(bears)], flashback()).unwrap());
    assert_eq!(plus(&s, bears), 2);
}

#[test]
fn green_werewolves_ulvenwald_and_villagers() {
    check_werewolf(&ULVENWALD_MYSTICS_ULVENWALD_PRIMORDIALS, 3, 5);
    check_werewolf(&VILLAGERS_OF_ESTWALD_HOWLPACK_OF_ESTWALD, 2, 4);
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ULVENWALD_MYSTICS_ULVENWALD_PRIMORDIALS])
        .mana(P0, ManaType::Green, 1)
        .hand(P1, &[MURDER])
        .build();
    let p = s
        .find_on_battlefield(P0, &ULVENWALD_MYSTICS_ULVENWALD_PRIMORDIALS)
        .unwrap();
    let i = ability_index(&s, p, "Regenerate");
    assert!(activate(&s, P0, p, i, vec![], Payment::from_pool()).is_ok());
}

/// Woodland Sleuth: morbid, a creature card at random from the graveyard.
#[test]
fn woodland_sleuth_returns_a_creature_with_morbid() {
    for (died, hand) in [(false, 0), (true, 1)] {
        let s = Scenario::new()
            .hand(P0, &[WOODLAND_SLEUTH])
            .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Green, 4)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &WOODLAND_SLEUTH,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), hand, "morbid {died}");
        if died {
            assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
        }
    }
}

/// Wreath of Geists: +X/+X for creature cards in your graveyard.
#[test]
fn wreath_of_geists_counts_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &WREATH_OF_GEISTS, P0, &GRIZZLY_BEARS)
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SHOCK])
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, b), (Some(4), Some(4)));
}

/// Garruk Relentless: fights, transforms at two loyalty or less; the
/// Veil-Cursed side makes deathtouch Wolves, tutors and pumps.
#[test]
fn garruk_relentless_fights_transforms_and_flips_back_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_RELENTLESS_GARRUK_THE_VEIL_CURSED])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let g = s
        .find_on_battlefield(P0, &GARRUK_RELENTLESS_GARRUK_THE_VEIL_CURSED)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, g, "Garruk deals 3 damage");
    let s = settle(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "3 damage"
    );
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(face_name(&s, g), "Garruk, the Veil-Cursed");
    assert_eq!(
        s.object(g).unwrap().counter(&CounterKind::Loyalty),
        1,
        "the Bears dealt 2 to him"
    );

    // The Veil-Cursed side.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[GARRUK_RELENTLESS_GARRUK_THE_VEIL_CURSED])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[SHOCK, SERRA_ANGEL])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .counters(
            P0,
            &GARRUK_RELENTLESS_GARRUK_THE_VEIL_CURSED,
            CounterKind::Loyalty,
            3,
        )
        .build();
    let g = s
        .find_on_battlefield(P0, &GARRUK_RELENTLESS_GARRUK_THE_VEIL_CURSED)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let up = ability_index(&s, g, "1/1 black Wolf");
    let s1 = settle(&activate(&s, P0, g, up, vec![], Payment::default()).unwrap());
    assert_eq!(named(&s1, P0, "Wolf Token"), 1);
    let w = s1
        .permanents()
        .find(|o| o.card.name == "Wolf Token")
        .unwrap()
        .id;
    assert!(s1.has_keyword(w, Keyword::Deathtouch));
    let down = ability_index(&s, g, "Sacrifice a creature");
    let s2 = settle(&activate(&s, P0, g, down, vec![], Payment::default()).unwrap());
    let angel = find_in_library(&s2, P0, &SERRA_ANGEL);
    let s2 = if s2.pending.is_some() {
        choose(&s2, P0, vec![angel.unwrap()])
    } else {
        s2
    };
    assert!(
        s2.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "sacrificed"
    );
    assert!(s2.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let big = ability_index(&s, g, "gain trample");
    let s3 = settle(&activate(&s, P0, g, big, vec![], Payment::default()).unwrap());
    assert_eq!(stats(&s3, bears), (Some(4), Some(4)));
    assert!(s3.has_keyword(bears, Keyword::Trample));
}

/// Lumberknot: opponents can't target it.
#[test]
fn lumberknot_has_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMBERKNOT])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let l = s.find_on_battlefield(P0, &LUMBERKNOT).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(l)],
            Payment::from_pool()
        )
        .is_err()
    );
}

fn oozes(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Ooze Token")
        .collect()
}

/// Gutter Grime: each nontoken creature of yours that dies adds a slime
/// counter and makes an Ooze whose P/T are the slime counters on that
/// Gutter Grime; tokens dying don't count, and the Oozes die once Gutter
/// Grime is gone (they're 0/0).
#[test]
fn gutter_grime_makes_growing_oozes() {
    let s = Scenario::new()
        .battlefield(P0, &[GUTTER_GRIME, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, NATURALIZE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let grime = s.find_on_battlefield(P0, &GUTTER_GRIME).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let bolt = |s: &GameState, t: ObjectId| {
        let mut s = resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    let s = bolt(&s, bears[0]);
    assert_eq!(oozes(&s).len(), 1);
    assert_eq!(s.power(oozes(&s)[0]), Some(1));
    let s = bolt(&s, bears[1]);
    assert_eq!(oozes(&s).len(), 2);
    for o in oozes(&s) {
        assert_eq!(s.power(o), Some(2));
        assert_eq!(s.toughness(o), Some(2));
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(grime)],
        Payment::from_pool(),
    ));
    assert!(oozes(&s).is_empty(), "0/0 without their Gutter Grime");
}

/// Gutter Grime: a token creature dying doesn't trigger it.
#[test]
fn gutter_grime_ignores_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[GUTTER_GRIME, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let ooze = oozes(&s)[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ooze)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no trigger for a token");
    assert!(oozes(&s).is_empty());
}

/// Essence of the Wild: creatures you control enter as copies of it; the
/// entering creature's own "enters" ability isn't there to trigger
/// (ruling), and an opponent's creature enters as itself.
#[test]
fn essence_of_the_wild_creatures_enter_as_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_OF_THE_WILD])
        .hand(P0, &[ELVISH_VISIONARY])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELVISH_VISIONARY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P0, &ESSENCE_OF_THE_WILD).len(), 2);
    assert!(s.stack.is_empty(), "no Elvish Visionary trigger");
    assert_eq!(s.player(P0).hand.len(), hand - 1);

    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_OF_THE_WILD])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Creeping Renaissance: choose a permanent type (no instant or sorcery
/// offered); every card of that type in your graveyard returns to your
/// hand.
#[test]
fn creeping_renaissance_returns_the_chosen_permanent_type() {
    let s = Scenario::new()
        .hand(P0, &[CREEPING_RENAISSANCE])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, LIGHTNING_BOLT])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CREEPING_RENAISSANCE,
        vec![],
        Payment::from_pool(),
    ));
    let creature = CardType::PERMANENT_TYPES
        .iter()
        .position(|t| *t == CardType::Creature)
        .unwrap();
    let s = option(&s, P0, creature);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}
