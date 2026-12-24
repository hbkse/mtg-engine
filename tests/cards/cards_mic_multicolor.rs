//! Midnight Hunt Commander (MIC): multicolor cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The state with plenty of mana in this player's pool.
fn full(s: &GameState, p: PlayerId) -> GameState {
    let mut s = s.clone();
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ] {
        s.player_mut(p).mana_pool.add(m, 12);
    }
    s
}

/// Casts a card from hand with plenty of mana and lets it resolve.
fn spell(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(&full(s, p), p, card, targets, Payment::from_pool()))
}

/// The permanents with this name a player controls (rule 111.4: a token's
/// name ends in "Token").
fn named_all(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            s.characteristics(*id)
                .unwrap()
                .name
                .trim_end_matches(" Token")
                == name
        })
        .collect()
}

fn rejects(s: &GameState, p: PlayerId, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects { player: p, objects },
        &ApplyFlags::NONE,
    )
    .is_err()
}

// ----- Eloise, Nephalia Sleuth ---------------------------------------------------------------------------------

#[test]
fn eloise_investigates_deaths_and_surveils_for_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ELOISE_NEPHALIA_SLEUTH, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER, MURDER])
        .library(P0, &[HILL_GIANT, FOREST])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = spell(&s, P0, &MURDER, vec![Target::Object(bears)]);
    assert!(s.stack.is_empty());
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = resolve_stack(&spell(&s, P0, &MURDER, vec![Target::Object(elves)]));
    let clue = named_all(&s, P0, "Clue")[0];
    let i = ability_index(&s, clue, "Draw a card");
    let s = activate(&full(&s, P0), P0, clue, i, vec![], Payment::from_pool()).unwrap();
    // Ruling: you surveil before drawing the card.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = resolve_stack(&choose(&s, P0, vec![giant]));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn eloise_doesnt_surveil_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ELOISE_NEPHALIA_SLEUTH, ASHNODS_ALTAR, LLANOWAR_ELVES])
        .unknown_library(P0, 3)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let altar = bf(&s, P0, &ASHNODS_ALTAR);
    let s = activate(&s, P0, altar, 0, vec![], sacrificing(elves)).unwrap();
    assert_eq!(s.stack.len(), 1, "only the investigating trigger");
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(named_all(&s, P0, "Clue").len(), 1);
}

// ----- Kyler, Sigardian Emissary ---------------------------------------------------------------------------------

#[test]
fn kyler_grows_and_leads_by_every_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[KYLER_SIGARDIAN_EMISSARY, GRIZZLY_BEARS])
        .battlefield(P1, &[ELITE_VANGUARD])
        // Ruling: counters of any kind count.
        .counters(
            P0,
            &KYLER_SIGARDIAN_EMISSARY,
            CounterKind::Named("charge".into()),
            1,
        )
        .hand(P0, &[ELITE_VANGUARD])
        .build();
    let kyler = bf(&s, P0, &KYLER_SIGARDIAN_EMISSARY);
    let s = spell(&s, P0, &ELITE_VANGUARD, vec![]);
    let mine = bf(&s, P0, &ELITE_VANGUARD);
    assert_eq!(pt(&s, mine), (3, 2));
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, kyler), (3, 3), "its own ability doesn't pump it");
    assert_eq!(pt(&s, mine), (4, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &ELITE_VANGUARD)), (2, 1));
}

// ----- Leinore, Autumn Sovereign -----------------------------------------------------------------------------------

#[test]
fn leinore_checks_the_powers_after_the_counter() {
    let build = |target: Option<OracleId>| {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[LEINORE_AUTUMN_SOVEREIGN, LLANOWAR_ELVES, GRIZZLY_BEARS],
            )
            .unknown_library(P0, 3)
            .build();
        let targets = target
            .map(|c| Target::Object(bf(&s, P0, &c)))
            .into_iter()
            .collect();
        let mut s = s;
        while s.pending.is_none() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        }
        resolve_top(&choose_targets(&s, P0, targets))
    };
    // Powers 0, 1, 3.
    let s = build(Some(GRIZZLY_BEARS));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(s.player(P0).hand.len(), 1);
    // Powers 0, 2, 2.
    assert_eq!(build(Some(LLANOWAR_ELVES)).player(P0).hand.len(), 0);
    // No target: powers 0, 1, 2.
    assert_eq!(build(None).player(P0).hand.len(), 1);
}

// ----- Wilhelt, the Rotcleaver ---------------------------------------------------------------------------------------

#[test]
fn wilhelt_replaces_zombies_that_werent_decayed() {
    let s = Scenario::new()
        .battlefield(P0, &[WILHELT_THE_ROTCLEAVER, WALKING_CORPSE, GRIZZLY_BEARS])
        .hand(P0, &[MURDER, MURDER, MURDER])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = spell(&s, P0, &MURDER, vec![Target::Object(bears)]);
    assert!(s.stack.is_empty());
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let s = resolve_stack(&spell(&s, P0, &MURDER, vec![Target::Object(corpse)]));
    let zombie = named_all(&s, P0, "Zombie")[0];
    assert!(s.has_keyword(zombie, Keyword::Decayed));
    let s = resolve_stack(&spell(&s, P0, &MURDER, vec![Target::Object(zombie)]));
    assert!(named_all(&s, P0, "Zombie").is_empty(), "it had decayed");
}

#[test]
fn wilhelt_may_trade_a_zombie_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[WILHELT_THE_ROTCLEAVER, WALKING_CORPSE, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 0);
    assert_eq!(declined.permanents_controlled_by(P0).len(), 3);
    assert!(rejects(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]));
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let s = choose(&s, P0, vec![corpse]);
    assert_eq!(s.player(P0).hand.len(), 1);
    // The corpse died too: a decayed Zombie comes.
    assert_eq!(named_all(&resolve_stack(&s), P0, "Zombie").len(), 1);
}

// ----- Lynde, Cheerful Tormentor

/// Lynde and a Curse of P0's on `on`, in P0's upkeep with her trigger
/// resolving.
fn lynde_upkeep(on: PlayerId) -> (GameState, ObjectId) {
    let mut s = Scenario::new()
        .turn(2)
        .step(Step::Untap)
        .battlefield(P0, &[LYNDE_CHEERFUL_TORMENTOR, CURSE_OF_DEATHS_HOLD])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let curse = bf(&s, P0, &CURSE_OF_DEATHS_HOLD);
    s.object_mut(curse).unwrap().attached_to_player = Some(on);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    (resolve_top(&s), curse)
}

/// The Curse on you may move to your opponent, for two cards.
#[test]
fn lynde_passes_a_curse_on_for_two_cards() {
    let (s, curse) = lynde_upkeep(P0);
    let moved = choose(&s, P0, vec![curse]);
    assert_eq!(moved.object(curse).unwrap().attached_to_player, Some(P1));
    assert_eq!(moved.player(P0).hand.len(), 2);
    let kept = choose(&s, P0, vec![]);
    assert_eq!(kept.object(curse).unwrap().attached_to_player, Some(P0));
    assert!(kept.player(P0).hand.is_empty());
    // One already on your opponent can't be chosen.
    let (s, curse) = lynde_upkeep(P1);
    assert!(s.pending.is_none() && s.player(P0).hand.is_empty());
    assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
}

/// A Curse put into your graveyard comes back on you at the next end step.
#[test]
fn lynde_brings_your_curses_back_onto_you() {
    let mut s = Scenario::new()
        .battlefield(P0, &[LYNDE_CHEERFUL_TORMENTOR, CURSE_OF_DEATHS_HOLD])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P1, 3)
        .build();
    let curse = bf(&s, P0, &CURSE_OF_DEATHS_HOLD);
    s.object_mut(curse).unwrap().attached_to_player = Some(P1);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(curse)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &CURSE_OF_DEATHS_HOLD).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let back = resolve_top(&s);
    let curse = bf(&back, P0, &CURSE_OF_DEATHS_HOLD);
    assert_eq!(back.object(curse).unwrap().attached_to_player, Some(P0));
}
