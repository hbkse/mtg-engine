//! Behaviour tests for the red Reality Fracture (FRA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn cast0(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn in_hand(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn loyalty(s: &GameState, pw: ObjectId) -> u32 {
    s.object(pw).unwrap().counter(&CounterKind::Loyalty)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Resolves the top of the stack, answering the trigger-target decision
/// that follows with `targets`.
fn resolve_then_target(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = resolve_top(s);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    choose_targets(&s, P0, targets)
}

/// Resolves everything on the stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn to_attacks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn to_blocks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn after_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::EndOfCombat)
}

/// The only Jace planeswalker token `p` controls.
fn jace(s: &GameState, p: PlayerId) -> ObjectId {
    let jaces = tokens_named(s, p, "Jace Token");
    assert_eq!(jaces.len(), 1, "one Jace token");
    let j = jaces[0];
    let c = s.characteristics(j).unwrap();
    assert!(c.has_type(CardType::Planeswalker));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(c.subtypes, vec!["Jace".to_string()]);
    j
}

// ---------------------------------------------------------------------------

#[test]
fn ajanis_anguish() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AJANIS_ANGUISH])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(bear, Keyword::Trample));
    // X = 3: its enters trigger deals X damage (rule 107.3m).
    let s = cast_x(&s, P0, &AJANIS_ANGUISH, vec![], 3, Payment::from_pool());
    let s = resolve_then_target(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    // Creatures you control have trample.
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn artifist_acumen() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[ARTIFIST_ACUMEN])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast0(&s, &ARTIFIST_ACUMEN, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::FirstStrike));
    assert!(!s.has_keyword(bf(&s, P1, &LLANOWAR_ELVES), Keyword::FirstStrike));
    assert!(in_hand(&s, P0, &MOUNTAIN), "draws a card");
}

#[test]
fn awaken_the_inferno() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AWAKEN_THE_INFERNO])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    // Its first target must be an opponent's.
    assert!(
        try_cast(
            &s,
            P0,
            &AWAKEN_THE_INFERNO,
            vec![obj(bear), obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast0(&s, &AWAKEN_THE_INFERNO, vec![obj(angel), obj(bear)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(plus_counters(&s, bear), 1);
    // "Up to one": the second target may be left out.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[AWAKEN_THE_INFERNO])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &AWAKEN_THE_INFERNO, vec![obj(bear)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn awaken_the_inferno_basic_landcycling() {
    let s = Scenario::new()
        .hand(P0, &[AWAKEN_THE_INFERNO])
        .library(P0, &[SERRA_ANGEL, MOUNTAIN, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &AWAKEN_THE_INFERNO).unwrap();
    // Basic landcycling {2} is its second ability.
    let s = activate(&s, P0, card, 1, vec![], Payment::from_pool()).unwrap();
    assert!(in_graveyard(&s, P0, &AWAKEN_THE_INFERNO), "discarded");
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a search, got {:?}", s.pending);
    };
    // Only a basic land card can be found.
    let mountain = s.player(P0).library[1];
    assert_eq!(candidates, &vec![mountain]);
    let s = choose(&s, P0, vec![mountain]);
    assert!(in_hand(&s, P0, &MOUNTAIN));
}

#[test]
fn blazing_crescendo() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BLAZING_CRESCENDO])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &BLAZING_CRESCENDO, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (5, 3));
    // The exiled card may be played: here, as the turn's land.
    let mountain = exiled(&s, &MOUNTAIN);
    let s = apply(
        &s,
        GameAction::play_land(P0, mountain).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn chandras_emberling() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRAS_EMBERLING])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let ember = bf(&s, P0, &CHANDRAS_EMBERLING);
    assert!(s.has_keyword(ember, Keyword::Haste));
    let s = cast0(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = resolve_all(&s);
    assert_eq!(plus_counters(&s, ember), 1);
    // A creature spell doesn't count.
    let s = resolve_all(&cast0(&s, &BEAR_CUB, vec![]));
    assert_eq!(plus_counters(&s, ember), 1);
}

fn cadet_token() -> CardDefinition {
    CardDefinition::creature_token("Cadet", &[], &["Wizard", "Soldier"], 2, 2)
}

#[test]
fn command_the_stage() {
    let s = Scenario::new()
        .permanent(P0, cadet_token())
        .permanent(P1, cadet_token())
        .battlefield(P0, &[STINGCASTER_MAGE])
        .hand(P0, &[COMMAND_THE_STAGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let old = tokens_named(&s, P0, "Cadet")[0];
    let s = resolve_top(&cast0(&s, &COMMAND_THE_STAGE, vec![]));
    let cadets = tokens_named(&s, P0, "Cadet");
    assert_eq!(cadets.len(), 2);
    let new = *cadets.iter().find(|c| **c != old).unwrap();
    assert_eq!(pt(&s, new), (2, 2));
    assert!(s.characteristics(new).unwrap().colors.is_empty());
    // "Each other Wizard token you control": not the new one, not a
    // nontoken Wizard, not an opponent's.
    assert_eq!(plus_counters(&s, old), 1);
    assert_eq!(plus_counters(&s, new), 0);
    assert_eq!(plus_counters(&s, bf(&s, P0, &STINGCASTER_MAGE)), 0);
    assert_eq!(plus_counters(&s, tokens_named(&s, P1, "Cadet")[0]), 0);
}

#[test]
fn command_the_stage_returns_after_noncombat_damage_last_turn() {
    let base = || {
        Scenario::new()
            .graveyard(P0, &[COMMAND_THE_STAGE])
            .hand(P0, &[LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    // Turn 1: Lightning Bolt deals noncombat damage to the opponent; at the
    // beginning of the next upkeep, the card returns.
    let s = resolve_top(&cast0(&base(), &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.stack.len(), 1, "the graveyard trigger");
    let s = resolve_top(&s);
    assert!(in_hand(&s, P0, &COMMAND_THE_STAGE));
    // Without that damage, it stays in the graveyard.
    let s = advance_until(&base(), |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(in_graveyard(&s, P0, &COMMAND_THE_STAGE));
}

#[test]
fn craterclaw_colossus() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, DARKSTEEL_COLOSSUS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[CRATERCLAW_COLOSSUS])
        .mana(P0, ManaType::Red, 7)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_all(&cast0(&s, &CRATERCLAW_COLOSSUS, vec![]));
    let colossus = bf(&s, P0, &CRATERCLAW_COLOSSUS);
    assert!(s.has_keyword(colossus, Keyword::Haste));
    // X = 2 artifacts: Darksteel Colossus and Craterclaw Colossus itself.
    assert_eq!(pt(&s, bear), (4, 2));
    assert_eq!(pt(&s, colossus), (7, 5));
    assert!(s.has_keyword(bear, Keyword::Trample));
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    assert_eq!(pt(&s, elves), (1, 1));
    assert!(!s.has_keyword(elves, Keyword::Trample));
}

#[test]
fn curse_marred_demon() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_MARRED_DEMON, BEAR_CUB])
        .library(P0, &[MOUNTAIN, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast0(&s, &CURSE_MARRED_DEMON, vec![]));
    let demon = bf(&s, P0, &CURSE_MARRED_DEMON);
    assert!(s.has_keyword(demon, Keyword::Flying));
    assert!(s.has_keyword(demon, Keyword::Trample));
    let s = resolve_top(&s);
    let angel = s.player(P0).library[1];
    let s = choose(&s, P0, vec![angel]);
    // Searched, shuffled, then one card of the two in hand discarded at
    // random.
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(
        (in_hand(&s, P0, &SERRA_ANGEL) && in_graveyard(&s, P0, &BEAR_CUB))
            || (in_hand(&s, P0, &BEAR_CUB) && in_graveyard(&s, P0, &SERRA_ANGEL))
    );
    let discarded = s
        .history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::Discarded { player: P0, .. }))
        .count();
    assert_eq!(discarded, 1);
}

#[test]
fn draconic_visitor() {
    let s = Scenario::new()
        .battlefield(P0, &[DRACONIC_VISITOR])
        .hand(P0, &[PIA_DETERMINED_REBUILDER, HEARTSTRING_PULLER])
        .mana(P0, ManaType::Red, 7)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &DRACONIC_VISITOR), Keyword::Flying));
    // Pia's Thopter is an artifact token: a Dragon is created instead.
    let s = resolve_all(&cast0(&s, &PIA_DETERMINED_REBUILDER, vec![]));
    assert!(tokens_named(&s, P0, "Thopter Token").is_empty());
    let dragons = tokens_named(&s, P0, "Dragon Token");
    assert_eq!(dragons.len(), 1);
    assert_eq!(pt(&s, dragons[0]), (5, 5));
    assert!(s.has_keyword(dragons[0], Keyword::Flying));
    assert_eq!(
        s.characteristics(dragons[0]).unwrap().colors,
        vec![Color::Red]
    );
    // A Cadet isn't an artifact: created as usual.
    let s = resolve_all(&cast0(&s, &HEARTSTRING_PULLER, vec![]));
    assert_eq!(tokens_named(&s, P0, "Cadet").len(), 1);
    assert_eq!(tokens_named(&s, P0, "Dragon Token").len(), 1);
}

#[test]
fn eardrum_rattler() {
    let s = Scenario::new()
        .battlefield(P0, &[EARDRUM_RATTLER, BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 2)
        .build();
    let rattler = bf(&s, P0, &EARDRUM_RATTLER);
    let bear = bf(&s, P0, &BEAR_CUB);
    // Power 2 or less, and another creature.
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(activate(&s, P0, rattler, 0, vec![obj(angel)], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, rattler, 0, vec![obj(rattler)], Payment::from_pool()).is_err());
    let s = activate(&s, P0, rattler, 0, vec![obj(bear)], Payment::from_pool()).unwrap();
    assert!(s.object(rattler).unwrap().tapped);
    let s = resolve_top(&s);
    let s = attack(&to_attacks(&s), P0, &[bear], P1);
    let s = to_blocks(&s);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: elves,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "can't be blocked this turn");
}

#[test]
fn essence_burn() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, VAMPIRE_NEONATE])
        .hand(P0, &[ESSENCE_BURN])
        .mana(P0, ManaType::Red, 2)
        .build();
    // Only a black or green creature or planeswalker.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &ESSENCE_BURN,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let neonate = bf(&s, P1, &VAMPIRE_NEONATE);
    let s = resolve_top(&cast0(&s, &ESSENCE_BURN, vec![obj(neonate)]));
    // It would die: exiled instead.
    assert!(!in_graveyard(&s, P1, &VAMPIRE_NEONATE));
    exiled(&s, &VAMPIRE_NEONATE);
}

#[test]
fn face_yourself() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, MOUNTAIN])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[FACE_YOURSELF])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast0(&s, &FACE_YOURSELF, vec![Target::Player(P1)]));
    // A copy of each creature the target player controls, under your
    // control, with haste.
    let bear = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "Bear Cub")
        .map(|o| o.id)
        .expect("a Bear Cub copy");
    let angel = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "Serra Angel")
        .map(|o| o.id)
        .expect("a Serra Angel copy");
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 2);
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.has_keyword(angel, Keyword::Haste));
    assert!(s.has_keyword(angel, Keyword::Flying));
    // No planeswalker: sacrificed at the beginning of the end step.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 0);
}

#[test]
fn face_yourself_copies_stay_with_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE])
        .hand(P0, &[FACE_YOURSELF])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast0(&s, &FACE_YOURSELF, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "the intervening if doesn't hold");
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 1);
}

#[test]
fn fulminous_forte() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(
            P1,
            &[LLANOWAR_ELVES, SERRA_ANGEL, CHANDRA_TORCH_OF_DEFIANCE],
        )
        .hand(P0, &[FULMINOUS_FORTE])
        .mana(P0, ManaType::Red, 3)
        .build();
    // Mode one: 1 damage to each creature and planeswalker your opponents
    // control.
    let s1 = resolve_top(&cast_mode(
        &s,
        P0,
        &FULMINOUS_FORTE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(in_graveyard(&s1, P1, &LLANOWAR_ELVES));
    assert_eq!(s1.object(bf(&s1, P1, &SERRA_ANGEL)).unwrap().damage, 1);
    assert_eq!(loyalty(&s1, bf(&s1, P1, &CHANDRA_TORCH_OF_DEFIANCE)), 3);
    assert_eq!(s1.object(bf(&s1, P0, &BEAR_CUB)).unwrap().damage, 0);
    // Mode two: 5 damage to target creature or planeswalker.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s2 = resolve_top(&cast_mode(
        &s,
        P0,
        &FULMINOUS_FORTE,
        vec![obj(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(in_graveyard(&s2, P1, &SERRA_ANGEL));
    assert!(s2.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
}

#[test]
fn hallway_heckler_loots_and_vicious_verse_pings_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[HALLWAY_HECKLER_VICIOUS_VERSE])
        .prepared(P0, &HALLWAY_HECKLER_VICIOUS_VERSE)
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let heckler = s
        .find_on_battlefield(P0, &HALLWAY_HECKLER_VICIOUS_VERSE)
        .unwrap();
    assert!(
        cast_prepared(
            &s,
            P0,
            heckler,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            heckler,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, heckler, 1, vec![], payment).unwrap());
    assert!(s.object(heckler).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn heartstring_puller() {
    let s = Scenario::new()
        .hand(P0, &[HEARTSTRING_PULLER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_all(&cast0(&s, &HEARTSTRING_PULLER, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &HEARTSTRING_PULLER), Keyword::Trample));
    let cadets = tokens_named(&s, P0, "Cadet");
    assert_eq!(cadets.len(), 1);
    let c = s.characteristics(cadets[0]).unwrap();
    assert_eq!(pt(&s, cadets[0]), (2, 2));
    assert!(c.colors.is_empty());
    assert_eq!(
        c.subtypes,
        vec!["Wizard".to_string(), "Soldier".to_string()]
    );
}

#[test]
fn identity_echo() {
    let s = Scenario::new()
        .battlefield(P0, &[IDENTITY_ECHO, BEAR_CUB])
        .library(P0, &[MOUNTAIN, FOREST, SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let echo = bf(&s, P0, &IDENTITY_ECHO);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&activate(&s, P0, echo, 0, vec![obj(bear)], Payment::from_pool()).unwrap());
    exiled(&s, &BEAR_CUB);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // The revealed lands go to the bottom, under the unrevealed card.
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 3);
    assert_eq!(
        s.object(lib[0]).unwrap().card.oracle_id.as_ref(),
        Some(&LIGHTNING_BOLT)
    );
}

#[test]
fn identity_echo_is_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[IDENTITY_ECHO, BEAR_CUB])
        .library(P0, &[SERRA_ANGEL])
        .step(Step::Upkeep)
        .mana(P0, ManaType::Red, 4)
        .build();
    let echo = bf(&s, P0, &IDENTITY_ECHO);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(activate(&s, P0, echo, 0, vec![obj(bear)], Payment::from_pool()).is_err());
}

#[test]
fn master_of_barbs() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_BARBS, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let master = bf(&s, P0, &MASTER_OF_BARBS);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(master, Keyword::Menace));
    // Damage to an opponent's creature isn't damage to an opponent.
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_all(&cast0(&s, &LIGHTNING_BOLT, vec![obj(elves)]));
    assert_eq!(pt(&s, bear), (2, 2));
    // Noncombat damage to an opponent: creatures you control get +1/+0.
    let s = resolve_all(&cast0(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(pt(&s, bear), (3, 2));
    assert_eq!(pt(&s, master), (3, 1));
}

#[test]
fn no_admittance() {
    let s = Scenario::new()
        .hand(P0, &[NO_ADMITTANCE, NO_ADMITTANCE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast0(&s, &NO_ADMITTANCE, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    // Empower Jace 1: a Jace token is created, with one loyalty counter.
    let j = jace(&s, P0);
    assert_eq!(loyalty(&s, j), 1);
    // The second time, the same Jace gets another.
    let s = resolve_top(&cast0(&s, &NO_ADMITTANCE, vec![Target::Player(P1)]));
    assert_eq!(jace(&s, P0), j);
    assert_eq!(loyalty(&s, j), 2);
}

#[test]
fn empowered_jace_token_abilities() {
    let s = Scenario::new()
        .hand(P0, &[WAY_OF_THE_WARLORD])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_all(&cast0(&s, &WAY_OF_THE_WARLORD, vec![]));
    let j = jace(&s, P0);
    assert_eq!(loyalty(&s, j), 5);
    // [−3]: Draw a card.
    let s = resolve_top(&activate(&s, P0, j, 1, vec![], Payment::default()).unwrap());
    assert!(in_hand(&s, P0, &MOUNTAIN));
    assert_eq!(loyalty(&s, j), 2);
}

#[test]
fn pompous_battlemage_improvised_act_may_rummage() {
    let s = Scenario::new()
        .battlefield(P0, &[POMPOUS_BATTLEMAGE_IMPROVISED_ACT])
        .prepared(P0, &POMPOUS_BATTLEMAGE_IMPROVISED_ACT)
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = s
        .find_on_battlefield(P0, &POMPOUS_BATTLEMAGE_IMPROVISED_ACT)
        .unwrap();
    let s = cast_prepared(&s, P0, mage, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s); // prowess
    assert_eq!(s.power(mage), Some(2));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "discarded, so drew");
}

#[test]
fn pyre_rhymer_molten_tide_adds_an_extra_red_per_mountain_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PYRE_RHYMER_MOLTEN_TIDE, MOUNTAIN, MOUNTAIN, FOREST])
        .prepared(P0, &PYRE_RHYMER_MOLTEN_TIDE)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rhymer = s.find_on_battlefield(P0, &PYRE_RHYMER_MOLTEN_TIDE).unwrap();
    let s = cast_prepared(&s, P0, rhymer, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s)); // prowess, then Molten Tide
    assert_eq!(s.power(rhymer), Some(4), "prowess");
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, mountains[0], 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        3,
        "a Forest gets nothing extra"
    );
    // Only until end of turn.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = activate(&s, P0, mountains[1], 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

#[test]
fn skilled_battlecarver() {
    let s = Scenario::new()
        .battlefield(P0, &[SKILLED_BATTLECARVER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let carver = bf(&s, P0, &SKILLED_BATTLECARVER);
    assert!(
        s.has_keyword(carver, Keyword::FirstStrike),
        "during your turn"
    );
    let s = resolve_top(&activate(&s, P0, carver, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, carver), (3, 1));
    // Not during an opponent's turn.
    let s = Scenario::new()
        .battlefield(P0, &[SKILLED_BATTLECARVER])
        .active_player(P1)
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &SKILLED_BATTLECARVER), Keyword::FirstStrike));
}

#[test]
fn stingcaster_mage() {
    let s = Scenario::new()
        .hand(P0, &[STINGCASTER_MAGE])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast0(&s, &STINGCASTER_MAGE, vec![]);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_then_target(&s, vec![obj(bolt)]);
    assert!(s.has_keyword(bf(&s, P0, &STINGCASTER_MAGE), Keyword::Haste));
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::default()
    };
    // Not castable from the graveyard before the trigger resolves.
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], flashback.clone()).is_err());
    let s = resolve_top(&s);
    // Flashback for its mana cost, {R}; exiled afterwards.
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], flashback).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &LIGHTNING_BOLT);
}

#[test]
fn tether_technician() {
    let base = Scenario::new()
        .hand(P0, &[TETHER_TECHNICIAN, MOUNTAIN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast0(&base, &TETHER_TECHNICIAN, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &TETHER_TECHNICIAN), Keyword::Reach));
    let s = resolve_top(&s);
    // You may discard a card. When you do, 2 damage to any target.
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    // Declining: no discard, no damage.
    let s = resolve_top(&resolve_top(&cast0(&base, &TETHER_TECHNICIAN, vec![])));
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(in_hand(&s, P0, &MOUNTAIN));
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn violent_echoes() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, AGGRESSIVE_MAMMOTH])
        .hand(P0, &[VIOLENT_ECHOES])
        .mana(P0, ManaType::Red, 4)
        .build();
    // 6 damage to a 2/2: 4 excess, so empower Jace 4.
    let bear = bf(&s, P1, &BEAR_CUB);
    let s1 = resolve_top(&cast0(&s, &VIOLENT_ECHOES, vec![obj(bear)]));
    assert!(in_graveyard(&s1, P1, &BEAR_CUB));
    assert_eq!(loyalty(&s1, jace(&s1, P0)), 4);
    // No excess damage to an 8/8: no Jace.
    let mammoth = bf(&s, P1, &AGGRESSIVE_MAMMOTH);
    let s2 = resolve_top(&cast0(&s, &VIOLENT_ECHOES, vec![obj(mammoth)]));
    assert!(tokens_named(&s2, P0, "Jace Token").is_empty());
}

#[test]
fn violent_echoes_excess_over_loyalty() {
    // Rule 120.4a: for a planeswalker, the excess is beyond its loyalty.
    let s = Scenario::new()
        .battlefield(P1, &[CHANDRA_TORCH_OF_DEFIANCE])
        .hand(P0, &[VIOLENT_ECHOES])
        .mana(P0, ManaType::Red, 4)
        .build();
    let chandra = bf(&s, P1, &CHANDRA_TORCH_OF_DEFIANCE);
    let s = resolve_top(&cast0(&s, &VIOLENT_ECHOES, vec![obj(chandra)]));
    assert_eq!(loyalty(&s, jace(&s, P0)), 2);
}

#[test]
fn wrath_of_the_bloodmane() {
    let with_legend = Scenario::new()
        .battlefield(P0, &[SAMUT_HAZORETS_CHAMPION])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WRATH_OF_THE_BLOODMANE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&with_legend, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast0(
        &with_legend,
        &WRATH_OF_THE_BLOODMANE,
        vec![obj(angel)],
    ));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    // Without a legendary creature it costs {2}{R}.
    let without = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WRATH_OF_THE_BLOODMANE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&without, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &without,
            P0,
            &WRATH_OF_THE_BLOODMANE,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn ajani_unrelenting_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_UNRELENTING, BEAR_CUB])
        .build();
    let ajani = bf(&s, P0, &AJANI_UNRELENTING);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(loyalty(&s, ajani), 5);
    let s = activate(&s, P0, ajani, 1, vec![], Payment::default()).unwrap();
    // Activating a loyalty ability triggers: the Cadet is created first.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(loyalty(&s, ajani), 6);
    let cadet = tokens_named(&s, P0, "Cadet")[0];
    for c in [bear, cadet] {
        assert_eq!(s.power(c), Some(3));
        assert!(s.has_keyword(c, Keyword::Haste));
    }
}

#[test]
fn ajani_unrelenting_minus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_UNRELENTING, BEAR_CUB])
        .hand(P0, &[MOUNTAIN, FOREST, SERRA_ANGEL])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let ajani = bf(&s, P0, &AJANI_UNRELENTING);
    let s = resolve_all(&activate(&s, P0, ajani, 2, vec![], Payment::default()).unwrap());
    // Discard the hand, then draw one per creature: the bear and the Cadet.
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(loyalty(&s, ajani), 3);
}

#[test]
fn ajani_unrelenting_minus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_UNRELENTING, BEAR_CUB])
        .permanent(P0, cadet_token())
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P1, cadet_token())
        .build();
    let ajani = bf(&s, P0, &AJANI_UNRELENTING);
    let s = resolve_all(&activate(&s, P0, ajani, 3, vec![], Payment::default()).unwrap());
    // Each creature except tokens you control: both your Cadets survive
    // (one from the trigger), the rest are dealt 4.
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert!(tokens_named(&s, P1, "Cadet").is_empty());
    assert_eq!(tokens_named(&s, P0, "Cadet").len(), 2);
    assert_eq!(loyalty(&s, ajani), 2);
}

#[test]
fn ajani_unrelenting_sees_other_loyalty_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_UNRELENTING, CHANDRA_TORCH_OF_DEFIANCE])
        .battlefield(P1, &[AJANI_UNRELENTING])
        .build();
    let chandra = bf(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE);
    let s = resolve_all(&activate(&s, P0, chandra, 1, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Cadet").len(), 1);
    assert!(tokens_named(&s, P1, "Cadet").is_empty(), "only yours");
}

#[test]
fn arni_renowned_champion() {
    let s = Scenario::new()
        .battlefield(P0, &[ARNI_RENOWNED_CHAMPION])
        .battlefield(P1, &[])
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let arni = bf(&s, P0, &ARNI_RENOWNED_CHAMPION);
    assert!(s.has_keyword(arni, Keyword::Trample));
    let s = resolve_all(&cast0(&s, &SERRA_ANGEL, vec![]));
    assert_eq!(pt(&s, arni), (5, 5));
}

#[test]
fn chandra_plus_one_cast_the_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE])
        .library(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let chandra = bf(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE);
    let s = resolve_top(&activate(&s, P0, chandra, 0, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { optional: true, .. },
            ..
        })
    ));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    // Cast it (paying its cost): no damage from Chandra.
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P1).life, 20);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(loyalty(&s, chandra), 5);
}

#[test]
fn chandra_plus_one_declined() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE])
        .library(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let chandra = bf(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE);
    let s = resolve_top(&activate(&s, P0, chandra, 0, vec![], Payment::default()).unwrap());
    // It could be cast, but "you may": declining deals 2 to each opponent.
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P1).life, 18);
    exiled(&s, &LIGHTNING_BOLT);
}

#[test]
fn chandra_plus_one_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE])
        .build();
    let chandra = bf(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE);
    let s = activate(&s, P0, chandra, 1, vec![], Payment::default()).unwrap();
    // A loyalty ability uses the stack (rule 605.1a).
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(loyalty(&s, chandra), 5);
}

#[test]
fn chandra_minus_three_and_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let chandra = bf(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s =
        resolve_top(&activate(&s, P0, chandra, 2, vec![obj(angel)], Payment::default()).unwrap());
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(loyalty(&s, chandra), 1);

    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE])
        .counters(P0, &CHANDRA_TORCH_OF_DEFIANCE, CounterKind::Loyalty, 3)
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let chandra = bf(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE);
    assert_eq!(loyalty(&s, chandra), 7);
    let s = resolve_top(&activate(&s, P0, chandra, 3, vec![], Payment::default()).unwrap());
    // The emblem: whenever you cast a spell, 5 damage to any target.
    let s = cast0(&s, &BEAR_CUB, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn gallia_the_merrymaker() {
    let s = Scenario::new()
        .battlefield(P0, &[GALLIA_THE_MERRYMAKER, BEAR_CUB, LLANOWAR_ELVES])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let gallia = bf(&s, P0, &GALLIA_THE_MERRYMAKER);
    assert!(s.has_keyword(gallia, Keyword::Haste));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Haste));
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert!(!s.has_keyword(elves, Keyword::Haste));
    // Only a creature that entered this turn.
    assert!(activate(&s, P0, gallia, 2, vec![obj(elves)], Payment::from_pool()).is_err());
    let s = resolve_all(&cast0(&s, &SERRA_ANGEL, vec![]));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(!s.has_keyword(angel, Keyword::Haste));
    let s =
        resolve_top(&activate(&s, P0, gallia, 2, vec![obj(angel)], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, angel), 1);
    // Now it has a +1/+1 counter: haste.
    assert!(s.has_keyword(angel, Keyword::Haste));
}

#[test]
fn jiang_yanggu_alone() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[JIANG_YANGGU_ALONE, BEAR_CUB])
            .hand(P0, &[MOUNTAIN])
            .library(P0, &[FOREST])
            .build()
    };
    let s = base();
    assert!(s.has_keyword(bf(&s, P0, &JIANG_YANGGU_ALONE), Keyword::Menace));
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&to_attacks(&s), P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_all(&s);
    // Discard (the only card: no choice), draw, then a counter for each
    // card discarded this turn.
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
    assert!(in_hand(&s, P0, &FOREST));
    assert_eq!(plus_counters(&s, bear), 1);
    // Two attackers: not alone.
    let s = base();
    let jiang = bf(&s, P0, &JIANG_YANGGU_ALONE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&to_attacks(&s), P0, &[bear, jiang], P1);
    assert!(s.stack.is_empty());
}

#[test]
fn kiora_of_fire_and_ashes() {
    let s = Scenario::new()
        .hand(P0, &[KIORA_OF_FIRE_AND_ASHES])
        .mana(P0, ManaType::Red, 14)
        .build();
    let s = resolve_all(&cast0(&s, &KIORA_OF_FIRE_AND_ASHES, vec![]));
    let dragons = tokens_named(&s, P0, "Dragon Token");
    assert_eq!(dragons.len(), 1);
    assert_eq!(pt(&s, dragons[0]), (5, 5));
    assert!(s.has_keyword(dragons[0], Keyword::Flying));
    let kiora = bf(&s, P0, &KIORA_OF_FIRE_AND_ASHES);
    let s = resolve_top(&activate(&s, P0, kiora, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Dragon Token").len(), 2);
}

#[test]
fn koth_the_geomancer() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_THE_GEOMANCER])
        .hand(P0, &[MOUNTAIN])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &KOTH_THE_GEOMANCER), Keyword::Reach));
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    // Not a Mountain: damage, no mana.
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_THE_GEOMANCER])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
}

#[test]
fn marwyn_the_clearcutter() {
    let s = Scenario::new()
        .battlefield(P0, &[MARWYN_THE_CLEARCUTTER, MOUNTAIN, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let marwyn = bf(&s, P0, &MARWYN_THE_CLEARCUTTER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    // Only an artifact or land.
    assert!(activate(&s, P0, marwyn, 0, vec![], pay(bear)).is_err());
    let s = resolve_top(&activate(&s, P0, marwyn, 0, vec![], pay(mountain)).unwrap());
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
    assert!(in_hand(&s, P0, &FOREST));
}

#[test]
fn pia_determined_rebuilder() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[PIA_DETERMINED_REBUILDER])
        .mana(P0, ManaType::Red, 9)
        .build();
    let s = resolve_all(&cast0(&s, &PIA_DETERMINED_REBUILDER, vec![]));
    let thopters = tokens_named(&s, P0, "Thopter Token");
    assert_eq!(thopters.len(), 1);
    let t = s.characteristics(thopters[0]).unwrap();
    assert!(t.has_type(CardType::Artifact) && t.has_type(CardType::Creature));
    assert!(t.colors.is_empty());
    assert_eq!(pt(&s, thopters[0]), (1, 1));
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
    // {5}{R}: +X/+0, X = artifacts you control (the Thopter).
    let pia = bf(&s, P0, &PIA_DETERMINED_REBUILDER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&activate(&s, P0, pia, 1, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bear), (3, 2));
}

#[test]
fn samut_hazorets_champion() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_HAZORETS_CHAMPION])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast0(&s, &BEAR_CUB, vec![]));
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.has_keyword(bf(&s, P0, &SAMUT_HAZORETS_CHAMPION), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &LLANOWAR_ELVES), Keyword::Haste));
    // The new creature attacks this turn.
    let s = attack(&to_attacks(&s), P0, &[bear], P1);
    assert!(s.object(bear).unwrap().attacking.is_some());
}

#[test]
fn tetsuko_umezawa_pursuer() {
    let setup = |blocker: OracleId| {
        Scenario::new()
            .battlefield(P0, &[TETSUKO_UMEZAWA_PURSUER])
            .battlefield(P1, &[blocker])
            .build()
    };
    for (blocker, triggers) in [
        (VAMPIRE_NEONATE, true), // power 0
        (LLANOWAR_ELVES, true),  // 1/1
        (BEAR_CUB, false),       // 2/2
    ] {
        let s = setup(blocker.clone());
        let tetsuko = bf(&s, P0, &TETSUKO_UMEZAWA_PURSUER);
        assert!(s.has_keyword(tetsuko, Keyword::DoubleStrike));
        let s = attack(&to_attacks(&s), P0, &[tetsuko], P1);
        let b = bf(&s, P1, &blocker);
        let s = block(&to_blocks(&s), P1, b, tetsuko);
        assert_eq!(s.stack.len(), usize::from(triggers), "{blocker}");
        let s = resolve_all(&s);
        assert_eq!(s.player(P1).life, if triggers { 19 } else { 20 });
    }
}

#[test]
fn tetsuko_umezawa_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[TETSUKO_UMEZAWA_PURSUER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let tetsuko = bf(&s, P0, &TETSUKO_UMEZAWA_PURSUER);
    let s = resolve_all(&cast0(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(pt(&s, tetsuko), (3, 5));
}

#[test]
fn tomik_izzet_sparkmage() {
    let s = Scenario::new()
        .battlefield(P0, &[TOMIK_IZZET_SPARKMAGE])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let tomik = bf(&s, P0, &TOMIK_IZZET_SPARKMAGE);
    // Noncombat damage to an opponent: plus 1 (and prowess).
    let s = resolve_all(&cast0(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(pt(&s, tomik), (2, 3));
    // To a permanent an opponent controls: plus 1, so the 4-toughness
    // Angel dies.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_all(&cast0(&s, &LIGHTNING_BOLT, vec![obj(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    // Not to you.
    let s = resolve_all(&cast0(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn tomik_doesnt_add_to_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TOMIK_IZZET_SPARKMAGE, BEAR_CUB])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = after_combat(&attack(&to_attacks(&s), P0, &[bear], P1));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn way_of_the_pyromancer() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE])
        .hand(P0, &[WAY_OF_THE_PYROMANCER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_all(&cast0(&s, &WAY_OF_THE_PYROMANCER, vec![]));
    let j = jace(&s, P0);
    assert_eq!(loyalty(&s, j), 2);
    // Planeswalkers you control have "[+1]: Add {R}." (after the Jace
    // token's own two abilities).
    let s = resolve_top(&activate(&s, P0, j, 2, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(loyalty(&s, j), 3);
    // Chandra has it too, after her four.
    let chandra = bf(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE);
    let s = resolve_top(&activate(&s, P0, chandra, 4, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

#[test]
fn way_of_the_warlord() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WAY_OF_THE_WARLORD])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_all(&cast0(&s, &WAY_OF_THE_WARLORD, vec![]));
    assert!(s.find_on_battlefield(P0, &WAY_OF_THE_WARLORD).is_some());
    let j = jace(&s, P0);
    assert_eq!(loyalty(&s, j), 5);
    // [−4]: 2 damage to up to one target creature or planeswalker and 2
    // damage to target player.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            j,
            2,
            vec![obj(angel), Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(loyalty(&s, j), 1);
}

#[test]
fn winter_team_player() {
    let s = Scenario::new()
        .battlefield(P0, &[WINTER_TEAM_PLAYER, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 5)
        .build();
    let winter = bf(&s, P0, &WINTER_TEAM_PLAYER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_all(&cast0(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(pt(&s, bear), (3, 2));
    assert_eq!(pt(&s, winter), (4, 3));
    // Not for a creature spell.
    let s = resolve_all(&cast0(&s, &SERRA_ANGEL, vec![]));
    assert_eq!(pt(&s, bear), (3, 2));
}

#[test]
fn winter_team_player_convoke() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[WINTER_TEAM_PLAYER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = cast(
        &s,
        P0,
        &WINTER_TEAM_PLAYER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bear, elves])],
            ..Payment::default()
        },
    );
    assert!(s.object(bear).unwrap().tapped && s.object(elves).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &WINTER_TEAM_PLAYER).is_some());
}
