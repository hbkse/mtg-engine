//! Behaviour tests for the red Commander 2019 (C19) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The tokens `p` controls with that name.
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Paying the flashback cost from the pool.
fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

/// Anje's Ravager: it must attack; attacking discards the hand, then draws
/// three, also with no hand. A discarded card with madness can be cast after
/// the draw.
#[test]
fn anjes_ravager_wheels_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[ANJES_RAVAGER])
        .hand(P0, &[FOREST, ANJES_RAVAGER])
        .unknown_library(P0, 5)
        .build();
    let ravager = bf(&s, P0, &ANJES_RAVAGER);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = resolve_top(&attack(&s, P0, &[ravager], P1));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let s = resolve_top(&s);
    let card = exiled(&s, &ANJES_RAVAGER);
    let madness = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    let s = settle(&cast_from(&s, P0, card, vec![], madness).unwrap());
    assert_eq!(s.find_all_on_battlefield(P0, &ANJES_RAVAGER).len(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[ANJES_RAVAGER])
        .unknown_library(P0, 5)
        .build();
    let ravager = bf(&s, P0, &ANJES_RAVAGER);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[ravager], P1));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Backdraft Hellkite: attacking gives the instant and sorcery cards in your
/// graveyard then flashback for their mana cost, not later ones or others.
#[test]
fn backdraft_hellkite_gives_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[BACKDRAFT_HELLKITE])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let dragon = bf(&s, P0, &BACKDRAFT_HELLKITE);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[dragon], P1));
    let s = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
    let face = vec![Target::Player(P1)];
    let s = play(&s, P0, &LIGHTNING_BOLT, face.clone());
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, bolt, face.clone(), flashback()).is_err());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], flashback()).is_err());
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(&cast_from(&s, P0, shock, face, flashback()).unwrap());
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(s.exile.len(), 1);
}

/// Dockside Extortionist: a Treasure for each artifact and enchantment the
/// opponent controls, one that's both counting once; not your own.
#[test]
fn dockside_extortionist_counts_what_opponents_have() {
    let both = CardDefinition::enchantment(OracleId::new("test-both"), "Both", "{0}")
        .also_type(CardType::Artifact);
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER, GLORIOUS_ANTHEM, FOREST])
        .permanent(P1, both)
        .hand(P0, &[DOCKSIDE_EXTORTIONIST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&play(&s, P0, &DOCKSIDE_EXTORTIONIST, vec![]));
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 3);
}

/// Ghired's Belligerence: X divided among targets; each of the damaged
/// creatures that dies this turn, for whatever reason, populates.
#[test]
fn ghireds_belligerence_populates_for_each_death() {
    let token = CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2);
    let s = Scenario::new()
        .permanent(P0, token)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .hand(P0, &[GHIREDS_BELLIGERENCE, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 7)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let populated = |s: &GameState| {
        let mut s = s.clone();
        while !s.stack.is_empty() || s.pending.is_some() {
            s = match tokens_named(&s, P0, "Bear Token").first() {
                Some(bear) if s.pending.is_some() => choose(&s, P0, vec![*bear]),
                _ => resolve_top(&s),
            };
        }
        tokens_named(&s, P0, "Bear Token").len()
    };
    let card = s.find_in_hand(P0, &GHIREDS_BELLIGERENCE).unwrap();
    let action = GameAction::cast(P0, card)
        .targets([bears, bears, giant].map(Target::Object).to_vec())
        .payment(Payment::from_pool())
        .x(3)
        .build();
    let s = resolve_top(&act(&s, action));
    assert!(s.object(bears).is_none());
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert_eq!(s.stack.len(), 1, "the Bears died");
    let s = resolve_top(&s);
    assert_eq!(populated(&s), 2);
    // A creature it didn't damage dies: nothing.
    let other = play(&s, P0, &SHOCK, vec![Target::Object(elves)]);
    assert!(other.stack.is_empty());
    // The Giant dies later this turn, to a Shock.
    let s = play(&s, P0, &SHOCK, vec![Target::Object(giant)]);
    assert_eq!(populated(&s), 3);
}

/// Hate Mirage: a hasty copy of each of up to two creatures you don't
/// control, exiled at the next end step; an illegal target is left out.
#[test]
fn hate_mirage_copies_enemies_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[HATE_MIRAGE])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 4)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P1, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let ours = vec![Target::Object(bf(&s, P0, &SERRA_ANGEL))];
    assert!(try_cast(&s, P0, &HATE_MIRAGE, ours, Payment::from_pool()).is_err());
    let both = vec![Target::Object(bears), Target::Object(giant)];
    let s = cast(&s, P0, &HATE_MIRAGE, both, Payment::from_pool());
    let done = resolve_top(&s);
    let copy = tokens_named(&done, P0, "Hill Giant");
    assert_eq!(copy.len(), 1);
    assert_eq!(tokens_named(&done, P0, "Grizzly Bears").len(), 1);
    assert!(done.has_keyword(copy[0], Keyword::Haste));
    let combat = attack(&to_declare_attackers(&done), P0, &copy, P1);
    assert!(combat.object(copy[0]).unwrap().is_attacking());
    let end = settle(&advance_until(&done, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    assert_eq!(end.permanents_controlled_by(P0).len(), 1);
    assert_eq!(end.permanents_controlled_by(P1).len(), 2);
    // The Bears die in response: one copy.
    let s = play(
        &act(&s, GameAction::pass(P0)),
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
    );
    let s = resolve_top(&s);
    assert!(tokens_named(&s, P0, "Grizzly Bears").is_empty());
    assert_eq!(tokens_named(&s, P0, "Hill Giant").len(), 1);
}

/// Ignite the Future: three cards to play until the end of your next turn,
/// paying for them when it was cast from your hand; from your graveyard
/// they may be cast without paying, or paying.
#[test]
fn ignite_the_future_plays_the_top_three() {
    let library = [LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST, HILL_GIANT];
    let s = Scenario::new()
        .hand(P0, &[IGNITE_THE_FUTURE])
        .library(P0, &library)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = play(&s, P0, &IGNITE_THE_FUTURE, vec![]);
    assert_eq!(s.exile.len(), 3);
    let face = || vec![Target::Player(P1)];
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, bolt, face(), free()).is_err());
    assert!(cast_from(&s, P0, bolt, face(), Payment::from_pool()).is_ok());
    let land = GameAction::play_land(P0, exiled(&s, &FOREST)).build();
    assert!(apply(&s, land, &ApplyFlags::NONE).is_ok());
    // Your next turn, not the one after.
    let red = |s: &GameState| Scenario::new().mana(P0, ManaType::Red, 1).add_to(s);
    let main = |s: &GameState, turn| {
        red(&advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        }))
    };
    let s = main(&s, 3);
    assert!(cast_from(&s, P0, bolt, face(), Payment::from_pool()).is_ok());
    let s = main(&s, 5);
    assert!(cast_from(&s, P0, bolt, face(), Payment::from_pool()).is_err());

    let s = Scenario::new()
        .graveyard(P0, &[IGNITE_THE_FUTURE])
        .library(P0, &library)
        .mana(P0, ManaType::Red, 9)
        .build();
    let card = s.find_in_graveyard(P0, &IGNITE_THE_FUTURE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, bolt, face(), Payment::from_pool()).is_ok());
    let s = resolve_top(&cast_from(&s, P0, bolt, face(), free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Tectonic Hellion attacks with these many lands on each side: how many
/// each has left.
fn hellion(ours: usize, theirs: usize) -> (usize, usize) {
    let s = Scenario::new()
        .battlefield(P0, &[TECTONIC_HELLION])
        .battlefield(P0, &vec![MOUNTAIN; ours])
        .battlefield(P1, &vec![FOREST; theirs])
        .build();
    let beast = bf(&s, P0, &TECTONIC_HELLION);
    let mut s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[beast], P1));
    let lands = |s: &GameState, p, card: &OracleId| s.find_all_on_battlefield(p, card);
    // Each chooses knowing the choices before, then all go at once.
    while let Some(Decision::EffectChoice { player, .. }) = s.pending {
        let card = if player == P0 { MOUNTAIN } else { FOREST };
        let mine = lands(&s, player, &card);
        assert_eq!(lands(&s, P0, &MOUNTAIN).len(), ours);
        s = choose(&s, player, mine[..2].to_vec());
    }
    (lands(&s, P0, &MOUNTAIN).len(), lands(&s, P1, &FOREST).len())
}

/// Tectonic Hellion: only the player with the most lands sacrifices two, or
/// everyone tied for the most.
#[test]
fn tectonic_hellion_evens_the_lands() {
    assert_eq!(hellion(5, 4), (3, 4));
    assert_eq!(hellion(3, 6), (3, 4));
    assert_eq!(hellion(4, 4), (2, 2));
    assert_eq!(hellion(1, 1), (0, 0));
}

/// Wildfire Devils: a player at random exiles an instant or sorcery card
/// from their graveyard, and you may cast a copy for free. It happens as it
/// enters and at the beginning of your upkeep.
#[test]
fn wildfire_devils_cast_a_copy() {
    let mut whose = [0, 0];
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[WILDFIRE_DEVILS])
            .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
            .graveyard(P1, &[LIGHTNING_BOLT, FOREST])
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = resolve_top(&play(&s, P0, &WILDFIRE_DEVILS, vec![]));
        // The player chosen at random picks from their own graveyard.
        let s = match &s.pending {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseCards { candidates, .. },
            }) => choose(&s, *player, candidates.clone()),
            other => panic!("expected to exile a card, got {other:?}"),
        };
        let copy = match &s.pending {
            Some(Decision::EffectChoice {
                player: P0,
                choice: EffectChoice::CastCopy { copy, .. },
            }) => *copy,
            other => panic!("expected to cast the copy, got {other:?}"),
        };
        let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
        let s = resolve_top(&s);
        match s.player(P1).life {
            18 => {
                whose[0] += 1;
                assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
            }
            17 => {
                whose[1] += 1;
                assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
            }
            life => panic!("{life}"),
        }
        assert_eq!(s.exile.len(), 1, "the card stays exiled");
    }
    assert!(whose[0] > 0 && whose[1] > 0, "{whose:?}");
}

/// Wildfire Devils: the chosen player chooses which card; with none in that
/// graveyard nothing happens; at your upkeep it happens again.
#[test]
fn wildfire_devils_at_your_upkeep() {
    let cards = [SHOCK, LIGHTNING_BOLT];
    let s = Scenario::new()
        .battlefield(P0, &[WILDFIRE_DEVILS])
        .graveyard(P0, &cards)
        .graveyard(P1, &cards)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!((s.turn.number, s.turn.step), (3, Step::Upkeep));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player, .. }) = s.pending else {
        panic!("{:?}", s.pending)
    };
    let bolt = s.find_in_graveyard(player, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, player, vec![bolt]);
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::CastCopy { copy, .. },
        }) => *copy,
        other => panic!("expected to cast the copy, got {other:?}"),
    };
    let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 17);

    let s = Scenario::new()
        .hand(P0, &[WILDFIRE_DEVILS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &WILDFIRE_DEVILS, vec![]));
    assert!(s.pending.is_none() && s.exile.is_empty());
}

/// Skyfire Phoenix: a hasty flyer; casting a spell that isn't your commander
/// (rule 903.3) leaves it in the graveyard.
#[test]
fn skyfire_phoenix_waits_for_a_commander() {
    let s = Scenario::new()
        .graveyard(P0, &[SKYFIRE_PHOENIX])
        .hand(P0, &[SKYFIRE_PHOENIX])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &SKYFIRE_PHOENIX, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let phoenix = bf(&s, P0, &SKYFIRE_PHOENIX);
    assert!(s.has_keyword(phoenix, Keyword::Haste) && s.has_keyword(phoenix, Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &SKYFIRE_PHOENIX).is_some());
}
