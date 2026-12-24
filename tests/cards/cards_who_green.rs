//! Behaviour tests for the green Doctor Who (WHO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn named_permanents(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

fn targeting(player: PlayerId, id: ObjectId) -> GameAction {
    GameAction::ChooseTargets {
        player,
        targets: obj(id),
    }
}

/// Runs to P0's next precombat main with a chapter ability on the stack (or
/// its targets asked for).
fn to_chapter(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == P0
            && s.turn.step == Step::PrecombatMain
            && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// P0's Saga about to get lore counter `chapter`.
fn saga_at(scenario: Scenario, saga: &OracleId, chapter: u32) -> GameState {
    let s = at_upkeep_of(
        scenario
            .battlefield(P0, std::slice::from_ref(saga))
            .counters(P0, saga, CounterKind::lore(), chapter - 2),
        P0,
    );
    to_chapter(&s)
}

/// Ace, attacking with Sol Ring to sacrifice.
fn ace_attacks() -> GameState {
    let s = plenty(Scenario::new().step(Step::DeclareAttackers), P0)
        .battlefield(P0, &[ACE_FEARLESS_REBEL, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[MURDER])
        .build();
    let ace = bf(&s, P0, &ACE_FEARLESS_REBEL);
    let s = resolve_top(&attack(&s, P0, &[ace], P1));
    assert!(s.pending.is_some(), "you may sacrifice an artifact");
    s
}

/// Ace, Fearless Rebel: sacrificing an artifact, a counter and then a
/// fight; no target, only the counter; declining, nothing.
#[test]
fn ace_fearless_rebel() {
    let s = ace_attacks();
    let ace = bf(&s, P0, &ACE_FEARLESS_REBEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let no = choose(&s, P0, vec![]);
    assert!(no.stack.is_empty() && plus(&no, ace) == 0);
    let s = choose(&s, P0, vec![bf(&s, P0, &SOL_RING)]);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(refused(&s, targeting(P0, ace)));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(pt(&none, ace), (3, 3));
    assert_eq!(none.object(ace).unwrap().damage, 0);
    let fought = resolve_top(&choose_targets(&s, P0, obj(bears)));
    assert!(fought.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(pt(&fought, ace), (3, 3));
    assert_eq!(fought.object(ace).unwrap().damage, 2);
    // The target gone: not even the counter.
    let s = choose_targets(&s, P0, obj(bears));
    let s = resolve_top(&cast(&s, P0, &MURDER, obj(bears), Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(plus(&s, ace), 0);
}

/// City of Death: a Treasure, then copies of a non-Saga token you control.
#[test]
fn city_of_death() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CITY_OF_DEATH])
        .permanent(
            P1,
            CardDefinition::creature_token("Theirs", &[], &["Beast"], 3, 3),
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_stack(&cast(&s, P0, &CITY_OF_DEATH, vec![], Payment::from_pool()));
    let treasure = named_permanents(&s, P0, "Treasure Token");
    assert_eq!(treasure.len(), 1);
    let s = to_chapter(&s);
    let s = if s.pending.is_some() {
        let theirs = named_permanents(&s, P1, "Theirs")[0];
        assert!(refused(&s, targeting(P0, theirs)));
        assert!(refused(&s, targeting(P0, bf(&s, P0, &GRIZZLY_BEARS))));
        assert!(refused(&s, targeting(P0, bf(&s, P0, &CITY_OF_DEATH))));
        choose_targets(&s, P0, obj(treasure[0]))
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(named_permanents(&s, P0, "Treasure Token").len(), 2);
}

/// City of Death: chapter VI is the last.
#[test]
fn city_of_death_ends_after_vi() {
    let beast = || CardDefinition::creature_token("Pet", &[], &["Beast"], 3, 3);
    for (chapter, stays) in [(5, true), (6, false)] {
        let s = saga_at(
            Scenario::new().permanent(P0, beast()),
            &CITY_OF_DEATH,
            chapter,
        );
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, obj(named_permanents(&s, P0, "Pet")[0]))
        } else {
            s
        };
        let s = resolve_stack(&s);
        assert_eq!(named_permanents(&s, P0, "Pet").len(), 2);
        assert_eq!(s.find_on_battlefield(P0, &CITY_OF_DEATH).is_some(), stays);
    }
}

/// Displaced Dinosaurs: a historic permanent of yours enters as a 7/7
/// Dinosaur creature, keeping its types and abilities, and stays one.
#[test]
fn displaced_dinosaurs() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DISPLACED_DINOSAURS, MIND_STONE])
        .hand(
            P0,
            &[
                SOL_RING,
                ROSE_TYLER,
                GRIZZLY_BEARS,
                HISTORY_OF_BENALIA,
                MURDER,
            ],
        )
        .build();
    let already = bf(&s, P0, &MIND_STONE);
    assert!(!s.characteristics(already).unwrap().is_creature());
    let s = play(&s, P0, &SOL_RING, vec![]);
    let ring = bf(&s, P0, &SOL_RING);
    assert_eq!(pt(&s, ring), (7, 7));
    let card = s.characteristics(ring).unwrap();
    assert!(card.has_subtype("Dinosaur") && card.types.contains(&CardType::Artifact));
    let s = play(&s, P0, &ROSE_TYLER, vec![]);
    let rose = bf(&s, P0, &ROSE_TYLER);
    assert_eq!(pt(&s, rose), (7, 7));
    assert!(s.characteristics(rose).unwrap().has_subtype("Human"));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &HISTORY_OF_BENALIA,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &HISTORY_OF_BENALIA)), (7, 7));
    let dinosaurs = bf(&s, P0, &DISPLACED_DINOSAURS);
    let s = play(&s, P0, &MURDER, obj(dinosaurs));
    assert_eq!(pt(&s, ring), (7, 7), "for good");
}

/// Displaced Dinosaurs: an opponent's historic permanents are left alone.
#[test]
fn displaced_dinosaurs_only_yours() {
    let s = plenty(Scenario::new().active_player(P1), P1)
        .battlefield(P0, &[DISPLACED_DINOSAURS])
        .hand(P1, &[SOL_RING])
        .build();
    let s = play(&s, P1, &SOL_RING, vec![]);
    let ring = bf(&s, P1, &SOL_RING);
    assert!(!s.characteristics(ring).unwrap().is_creature());
}

/// The Five Doctors: up to five cards with the Doctor creature type from
/// library and/or graveyard, to hand, or onto the battlefield if kicked.
#[test]
fn the_five_doctors() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_FIVE_DOCTORS])
        .library(P0, &[THE_NINTH_DOCTOR, THE_NIGHT_OF_THE_DOCTOR])
        .graveyard(P0, &[THE_EIGHTH_DOCTOR, GRIZZLY_BEARS])
        .build();
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let cast_it = |payment: Payment| resolve_top(&cast(&s, P0, &THE_FIVE_DOCTORS, vec![], payment));
    let ninth = |s: &GameState| find_in_library(s, P0, &THE_NINTH_DOCTOR).unwrap();
    let eighth = |s: &GameState| s.find_in_graveyard(P0, &THE_EIGHTH_DOCTOR).unwrap();
    // Both zones.
    let both = option(&cast_it(Payment::from_pool()), P0, 2);
    for not in [
        find_in_library(&both, P0, &THE_NIGHT_OF_THE_DOCTOR).unwrap(),
        both.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
    ] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![not],
        };
        assert!(refused(&both, action));
    }
    let hand = choose(&both, P0, vec![ninth(&both), eighth(&both)]);
    assert!(hand.find_in_hand(P0, &THE_NINTH_DOCTOR).is_some());
    assert!(hand.find_in_hand(P0, &THE_EIGHTH_DOCTOR).is_some());
    // The graveyard alone, kicked.
    let grave = option(&cast_it(kicked), P0, 1);
    let grave = choose(&grave, P0, vec![eighth(&grave)]);
    assert!(grave.find_on_battlefield(P0, &THE_EIGHTH_DOCTOR).is_some());
    assert!(find_in_library(&grave, P0, &THE_NINTH_DOCTOR).is_some());
}

/// Fugitive of the Judoon I: a Human with ward {2} and a 4/4 Alien Rhino.
#[test]
fn fugitive_of_the_judoon() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FUGITIVE_OF_THE_JUDOON])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &FUGITIVE_OF_THE_JUDOON,
        vec![],
        Payment::from_pool(),
    ));
    let human = named_permanents(&s, P0, "Human Token")[0];
    let rhino = named_permanents(&s, P0, "Alien Rhino Token")[0];
    assert_eq!((pt(&s, human), pt(&s, rhino)), ((1, 1), (4, 4)));
    let ward = |id| {
        s.ability_list(id)
            .iter()
            .any(|a| format!("{a:?}").contains("Ward"))
    };
    assert!(ward(human) && !ward(rhino));
    let s = resolve_top(&to_chapter(&s));
    assert_eq!(named_permanents(&s, P0, "Clue Token").len(), 1);
}

/// Fugitive of the Judoon III: exiling a Human and an artifact finds a
/// Doctor; an artifact Human can't be both, and with one missing there's
/// nothing to exile.
#[test]
fn fugitive_of_the_judoon_finds_a_doctor() {
    let android = || {
        let mut card = CardDefinition::creature_token("Android", &[], &["Human"], 1, 1);
        card.types.push(CardType::Artifact);
        card
    };
    let position = |cards: &[OracleId]| {
        let s = saga_at(
            Scenario::new()
                .battlefield(P0, cards)
                .permanent(P0, android())
                .library(P0, &[THE_NINTH_DOCTOR, THE_NINTH_DOCTOR, GRIZZLY_BEARS]),
            &FUGITIVE_OF_THE_JUDOON,
            3,
        );
        resolve_top(&s)
    };
    let s = position(&[]);
    assert!(s.pending.is_none(), "one permanent isn't two");
    let s = position(&[SOL_RING, MIND_STONE]);
    let no = option(&s, P0, 1);
    assert!(no.pending.is_none() && no.find_on_battlefield(P0, &SOL_RING).is_some());
    let s = option(&s, P0, 0);
    let (ring, stone) = (bf(&s, P0, &SOL_RING), bf(&s, P0, &MIND_STONE));
    let android = named_permanents(&s, P0, "Android")[0];
    let two = |objects| GameAction::ChooseObjects {
        player: P0,
        objects,
    };
    assert!(refused(&s, two(vec![ring, stone])), "no Human");
    let s = act(&s, two(vec![android, ring]));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(named_permanents(&s, P0, "Android").is_empty());
    let doctor = find_in_library(&s, P0, &THE_NINTH_DOCTOR).unwrap();
    let s = choose(&s, P0, vec![doctor]);
    assert!(s.find_on_battlefield(P0, &THE_NINTH_DOCTOR).is_some());
}

/// Graham O'Brien: a Food for a spell cast from anywhere but your hand.
#[test]
fn graham_obrien() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRAHAM_OBRIEN])
        .hand(P0, &[THINK_TWICE])
        .graveyard(P0, &[THINK_TWICE])
        .unknown_library(P0, 5)
        .build();
    let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let from_hand = cast(&s, P0, &THINK_TWICE, vec![], Payment::from_pool());
    assert_eq!(from_hand.stack.len(), 1);
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![], flashback).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(named_permanents(&s, P0, "Food Token").len(), 1);
}

/// Jamie McCrimmon: +X/+X, X the historic spell's mana value.
#[test]
fn jamie_mccrimmon() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[JAMIE_MCCRIMMON])
        .hand(P0, &[HISTORY_OF_BENALIA, GRIZZLY_BEARS])
        .build();
    let jamie = bf(&s, P0, &JAMIE_MCCRIMMON);
    assert!(s.has_keyword(jamie, Keyword::Trample));
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1);
    let s = cast(&s, P0, &HISTORY_OF_BENALIA, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(pt(&s, jamie), (5, 5));
    let s = through_end_step(&s);
    assert_eq!(pt(&s, jamie), (5, 5));
}

/// Karvanista attacks: a +1/+1 counter on each Human you control. Lupari
/// Shield: they're indestructible until your next turn, and Karvanista may
/// be cast from exile.
#[test]
fn karvanista_loyal_lupari() {
    let card = &KARVANISTA_LOYAL_LUPARI_LUPARI_SHIELD;
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[card.clone(), ROSE_TYLER, GRIZZLY_BEARS])
        .battlefield(P1, &[SARAH_JANE_SMITH])
        .build();
    let karvanista = bf(&s, P0, card);
    for k in [Keyword::Vigilance, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(karvanista, k), "{k:?}");
    }
    let s = resolve_top(&attack(&s, P0, &[karvanista], P1));
    let with: Vec<&str> = s
        .permanents()
        .filter(|o| plus(&s, o.id) == 1)
        .map(|o| o.card.name.as_str())
        .collect();
    assert_eq!(with, ["Rose Tyler"]);

    let s = plenty(Scenario::new(), P0)
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[ROSE_TYLER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = s.find_in_hand(P0, card).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    let rose = bf(&s, P0, &ROSE_TYLER);
    let has = |s: &GameState| s.has_keyword(rose, Keyword::Indestructible);
    assert!(has(&s));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Indestructible));
    let whole = cast_from(&s, P0, exiled(&s, card), vec![], Payment::from_pool());
    assert!(whole.is_ok());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert!(has(&s));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert!(!has(&s));
}

/// Leela, Sevateem Warrior: each card an opponent draws but the first in
/// their draw step.
#[test]
fn leela_sevateem_warrior() {
    let s = plenty(plenty(Scenario::new(), P1), P0)
        .battlefield(P0, &[LEELA_SEVATEEM_WARRIOR])
        .hand(P0, &[ANCESTRAL_RECALL, ANCESTRAL_RECALL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let leela = bf(&s, P0, &LEELA_SEVATEEM_WARRIOR);
    let own = play(&s, P0, &ANCESTRAL_RECALL, vec![Target::Player(P0)]);
    assert_eq!(plus(&resolve_stack(&own), leela), 0, "your own draws");
    let s = play(&s, P0, &ANCESTRAL_RECALL, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 3, "each of three, on your turn");
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, leela), 3);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(plus(&s, leela), 3, "the draw step's first");
}

/// Leela: more cards drawn in the draw step do count.
#[test]
fn leela_sevateem_warrior_in_the_draw_step() {
    let s = plenty(
        Scenario::new().active_player(P1).step(Step::Upkeep).turn(2),
        P1,
    )
    .battlefield(P0, &[LEELA_SEVATEEM_WARRIOR])
    .battlefield(P1, &[ISLAND])
    .hand(P1, &[ANCESTRAL_RECALL, ANCESTRAL_RECALL])
    .unknown_library(P0, 10)
    .unknown_library(P1, 10)
    .mana(P1, ManaType::Blue, 1)
    .build();
    let leela = bf(&s, P0, &LEELA_SEVATEEM_WARRIOR);
    // In the upkeep: all three count.
    let s = resolve_stack(&play(&s, P1, &ANCESTRAL_RECALL, vec![Target::Player(P1)]));
    assert_eq!(plus(&s, leela), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && s.priority.is_some());
    assert!(s.stack.is_empty(), "the first in the draw step");
    let island = bf(&s, P1, &ISLAND);
    let pay = Payment::tap(&[island]);
    let s = cast(&s, P1, &ANCESTRAL_RECALL, vec![Target::Player(P1)], pay);
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 3);
}

/// The Sea Devils I: a 2/2 Alien Salamander with islandwalk.
#[test]
fn the_sea_devils() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_SEA_DEVILS])
        .build();
    let s = resolve_stack(&cast(&s, P0, &THE_SEA_DEVILS, vec![], Payment::from_pool()));
    let token = named_permanents(&s, P0, "Alien Salamander Token")[0];
    assert_eq!(pt(&s, token), (2, 2));
    assert!(s.has_keyword(token, Keyword::Islandwalk));
}

/// The Sea Devils III: a Salamander's combat damage to a player is dealt
/// again to a creature that player controls; another creature's isn't.
#[test]
fn the_sea_devils_strike_a_creature() {
    let salamander = CardDefinition::creature_token("Newt", &[], &["Salamander"], 3, 3);
    let s = saga_at(
        Scenario::new()
            .permanent(P0, salamander)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[HILL_GIANT, BEAR_CUB]),
        &THE_SEA_DEVILS,
        3,
    );
    let s = resolve_stack(&s);
    let newt = named_permanents(&s, P0, "Newt")[0];
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[newt, bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 15);
    assert!(refused(&s, targeting(P0, bears)), "one of that player's");
    let s = choose_targets(&s, P0, obj(giant));
    assert_eq!(s.stack.len(), 1, "once, for the Salamander");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "3 damage");
}

/// Sisterhood of Karn: enters with a counter, doubled for each spell cast
/// from anywhere but your hand.
#[test]
fn sisterhood_of_karn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SISTERHOOD_OF_KARN, SHOCK])
        .graveyard(P0, &[THINK_TWICE, THINK_TWICE])
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &SISTERHOOD_OF_KARN, vec![]);
    let sisters = bf(&s, P0, &SISTERHOOD_OF_KARN);
    assert_eq!(pt(&s, sisters), (1, 1));
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(shock.stack.len(), 1);
    let mut s = s;
    for size in [2, 4] {
        let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
        let flashback = Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        };
        s = resolve_stack(&cast_from(&s, P0, card, vec![], flashback).unwrap());
        assert_eq!(pt(&s, sisters), (size, size));
    }
}

/// Susan Foreman taps for {G}.
#[test]
fn susan_foreman() {
    let s = Scenario::new().battlefield(P0, &[SUSAN_FOREMAN]).build();
    let susan = bf(&s, P0, &SUSAN_FOREMAN);
    let s = act(&s, GameAction::activate(P0, susan, 0).build());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert!(s.object(susan).unwrap().tapped);
}

/// The Foretold Soldier: unblocked, it deals damage, is exiled face down
/// and foretold: castable for {1}{G} on a later turn, not this one.
#[test]
fn the_foretold_soldier() {
    let s = plenty(Scenario::new().step(Step::DeclareAttackers), P0)
        .battlefield(P0, &[THE_FORETOLD_SOLDIER, FOREST, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let soldier = bf(&s, P0, &THE_FORETOLD_SOLDIER);
    let s = advance_until(&attack(&s, P0, &[soldier], P1), |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 14);
    let s = resolve_top(&s);
    let card = exiled(&s, &THE_FORETOLD_SOLDIER);
    assert!(s.object(card).unwrap().face_down);
    let cost = |s: &GameState| Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &FOREST))
    };
    let main2 = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(cast_from(&main2, P0, card, vec![], cost(&main2)).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], cost(&s)).unwrap());
    assert!(s.find_on_battlefield(P0, &THE_FORETOLD_SOLDIER).is_some());
}

/// Thijarian Witness: a creature that attacked or blocked alone and dies is
/// exiled, a Clue for each; of two attackers and two blockers dying at once,
/// none was alone (506.5, as they last existed on the battlefield).
#[test]
fn thijarian_witness() {
    let combat = |alone: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[THIJARIAN_WITNESS, GRIZZLY_BEARS, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
            .build();
        let pairs = [&GRIZZLY_BEARS, &BEAR_CUB].map(|c| (bf(&s, P0, c), bf(&s, P1, c)));
        let pairs = &pairs[..if alone { 1 } else { 2 }];
        let attackers: Vec<ObjectId> = pairs.iter().map(|p| p.0).collect();
        let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
        let blocks = pairs
            .iter()
            .map(|(attacker, blocker)| BlockDeclaration {
                blocker: *blocker,
                attacker: *attacker,
            })
            .collect();
        let s = act(
            &to_declare_blockers(&s),
            GameAction::declare_blockers(P1, blocks).build(),
        );
        advance_until(&s, |s| s.turn.step == Step::CombatDamage)
    };
    let s = combat(true);
    assert_eq!(s.stack.len(), 2, "the attacker and the blocker");
    let s = resolve_stack(&s);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(named_permanents(&s, P0, "Clue Token").len(), 2);
    let s = combat(false);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty());
}

/// Thijarian Witness: a creature that dies outside combat does nothing.
#[test]
fn thijarian_witness_out_of_combat() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THIJARIAN_WITNESS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &MURDER, obj(giant), Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.stack.is_empty());
}
