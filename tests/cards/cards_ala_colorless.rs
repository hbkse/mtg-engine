//! Behaviour tests for the colorless Shards of Alara (ALA) artifacts: the
//! Obelisks, Lich's Mirror, Minion Reflector, Quietus Spike, Relic of
//! Progenitus and Sigil of Distinction.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The Obelisks tap for one mana of each of their three colours, and no
/// other.
#[test]
fn obelisks_make_their_three_colors() {
    use ManaType::*;
    let obelisks = [
        (OBELISK_OF_BANT, [Green, White, Blue], Black),
        (OBELISK_OF_ESPER, [White, Blue, Black], Red),
        (OBELISK_OF_GRIXIS, [Blue, Black, Red], Green),
        (OBELISK_OF_JUND, [Black, Red, Green], White),
        (OBELISK_OF_NAYA, [Red, Green, White], Blue),
    ];
    for (card, colors, off) in obelisks {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = bf(&s, P0, &card);
        let i = s
            .abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        for c in colors {
            let t = activate_for_mana(&s, P0, id, i, Payment::default(), c)
                .unwrap_or_else(|e| panic!("{card} {c:?}: {e}"));
            assert_eq!(t.player(P0).mana_pool.total(), 1);
            assert!(t.object(id).unwrap().tapped);
        }
        assert!(activate_for_mana(&s, P0, id, i, Payment::default(), off).is_err());
    }
}

/// Lich's Mirror: if you would lose the game, instead shuffle your hand,
/// graveyard and every permanent you own (anyone controlling it, tokens
/// gone) into your library, draw seven and set your life to 20.
#[test]
fn lichs_mirror_resets_a_losing_player() {
    let s = Scenario::new()
        .battlefield(P0, &[LICHS_MIRROR, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, ISLAND])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .library(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .life(P0, 0)
        .unknown_library(P1, 10)
        .build();
    let t = act(&s, GameAction::pass(P0));
    assert_eq!(t.player(P0).life, 20);
    assert_eq!(t.player(P0).hand.len(), 7);
    assert!(t.player(P0).graveyard.is_empty());
    assert!(t.permanents().all(|o| o.controller != P0 || o.owner != P0));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // 8 + hand 2 + graveyard 1 + permanents 3 = 14 cards, 7 drawn.
    assert_eq!(t.player(P0).library.len(), 7);
    assert!(!t.players_in_game().all(|p| p != P0));
}

/// Lich's Mirror, ruling: a creature you own that would be put into your
/// graveyard as you'd lose the game is either shuffled into your library or
/// put into your graveyard, whichever its controller chooses; it dies only
/// if that's chosen, and then isn't shuffled in. Creatures of the opponent's,
/// and those that survive, aren't asked about.
#[test]
fn lichs_mirror_leaves_a_creature_dying_at_once_to_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[LICHS_MIRROR, GRIZZLY_BEARS, DOOMED_TRAVELER, FOREST])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EARTHQUAKE])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST; 8])
        .unknown_library(P1, 10)
        .life(P0, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let traveler = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    let quake = cast_x(&s, P0, &EARTHQUAKE, vec![], 3, Payment::from_pool());
    let s = resolve_top(&quake);
    let words = queries::pending_description(&s).unwrap().text;
    assert_eq!(
        words,
        "Choose any number of creatures to put into the graveyard"
    );
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChooseObjects { candidates, .. },
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates, &vec![bears, traveler]);
    for dies in [vec![], vec![traveler], vec![bears, traveler]] {
        let t = act(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: dies.clone(),
            },
        );
        assert_eq!((t.player(P0).life, t.player(P0).hand.len()), (20, 7));
        assert_eq!(t.player(P0).graveyard.len(), dies.len());
        // The rest of the 8 + Earthquake, the Lions and five permanents.
        assert_eq!(t.player(P0).library.len(), 15 - dies.len() - 7);
        // "When this creature dies".
        assert_eq!(t.stack.len(), usize::from(!dies.is_empty()));
        assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some());
        assert!(t.permanents().next().is_none());
    }
}

/// Lich's Mirror also replaces the loss for drawing from an empty library
/// (Esper Charm draws two from an empty library), and a second loss right
/// after can't be replaced again: the Mirror was shuffled away.
#[test]
fn lichs_mirror_replaces_drawing_from_an_empty_library() {
    let s = Scenario::new()
        .battlefield(P0, &[LICHS_MIRROR])
        .hand(P0, &[ESPER_CHARM, FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &ESPER_CHARM).unwrap();
    let t = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build(),
    );
    let t = resolve_top(&t);
    // Still in the game with a fresh seven-card hand and 20 life.
    assert!(
        t.players_in_game().any(|p| p == P0),
        "{:#?}",
        queries::log_text(&t)
    );
    assert_eq!(t.player(P0).life, 20);
    assert_eq!(t.player(P0).hand.len(), 7);
    assert_eq!(t.player(P0).library.len(), 0);
    assert!(t.find_on_battlefield(P0, &LICHS_MIRROR).is_none());
    // Now at 0 life again with no Mirror: P0 loses.
    let mut u = t.clone();
    u.players[0].life = 0;
    let u = act(&u, GameAction::pass(P0));
    assert!(!u.players_in_game().any(|p| p == P0));
}

/// Minion Reflector: pay {2} when a nontoken creature enters to make a
/// hasty token copy that is sacrificed at the next end step; tokens don't
/// trigger it; declining makes nothing.
#[test]
fn minion_reflector_copies_nontoken_creatures() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[MINION_REFLECTOR])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Colorless, 2)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = setup();
    let t = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    // The trigger resolves; pay {2}.
    let t = resolve_top(&t);
    let t = pay(&t, P0, Some(Payment::from_pool()));
    let t = settle(&t);
    let bears: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
        .map(|o| o.id)
        .collect();
    assert_eq!(bears.len(), 2);
    let token = *bears
        .iter()
        .find(|id| t.object(**id).unwrap().card.is_token)
        .unwrap();
    assert!(t.has_keyword(token, Keyword::Haste));
    // At the end step it's sacrificed; the real one stays.
    let t = advance_until(&t, |s| s.turn.step == Step::End);
    let t = settle(&t);
    assert!(t.object(token).is_none() || t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let left = t
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
        .count();
    assert_eq!(left, 1);
    // Declined: no token.
    let t = resolve_top(&cast(
        &setup(),
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    ));
    let t = resolve_top(&t);
    let t = settle(&pay(&t, P0, None));
    assert_eq!(
        t.permanents()
            .filter(|o| o.card.name == "Grizzly Bears")
            .count(),
        1
    );
}

/// Quietus Spike: deathtouch to the equipped creature; combat damage to a
/// player makes them lose half their remaining life, rounded up.
#[test]
fn quietus_spike_halves_the_life_total() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &QUIETUS_SPIKE, P0, &GRIZZLY_BEARS)
        .life(P1, 19)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let t = attack(&s, P0, &[bears], P1);
    let t = advance_until(&t, |s| !s.stack.is_empty());
    let t = settle(&t);
    // 19 - 2 = 17; half of 17 rounded up is 9; 17 - 9 = 8.
    assert_eq!(t.player(P1).life, 8);
}

/// Quietus Spike equips for {3}; an unequipped creature has no deathtouch.
#[test]
fn quietus_spike_equips() {
    let s = Scenario::new()
        .battlefield(P0, &[QUIETUS_SPIKE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let spike = bf(&s, P0, &QUIETUS_SPIKE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(bears, Keyword::Deathtouch));
    let i = ability_index(&s, spike, "Equip");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            spike,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.has_keyword(bears, Keyword::Deathtouch));
}

/// Relic of Progenitus: {T}: the target player exiles a card from their
/// graveyard (their choice); {1}, exile it: exile all graveyards and draw,
/// even with no cards in them.
#[test]
fn relic_of_progenitus_exiles_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_OF_PROGENITUS])
        .graveyard(P1, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P0, &[ISLAND])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let r = bf(&s, P0, &RELIC_OF_PROGENITUS);
    let first = ability_index(&s, r, "exiles a card");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            r,
            first,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    // P1 chooses which card to exile.
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected P1's choice, got {:?}", t.pending);
    };
    assert_eq!(player, P1);
    assert_eq!(candidates.len(), 2);
    let forest = t.find_in_graveyard(P1, &FOREST).unwrap();
    let t = choose(&t, P1, vec![forest]);
    assert!(t.find_in_graveyard(P1, &FOREST).is_none());
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // The second ability.
    let second = ability_index(&s, r, "Exile all graveyards");
    let t = settle(&activate(&s, P0, r, second, vec![], Payment::from_pool()).unwrap());
    assert!(t.player(P0).graveyard.is_empty() && t.player(P1).graveyard.is_empty());
    assert!(t.find_on_battlefield(P0, &RELIC_OF_PROGENITUS).is_none());
    assert!(t.find_in_hand(P0, &SWAMP).is_some());
    // No cards anywhere: still draws.
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_OF_PROGENITUS])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let r = bf(&s, P0, &RELIC_OF_PROGENITUS);
    let second = ability_index(&s, r, "Exile all graveyards");
    let t = settle(&activate(&s, P0, r, second, vec![], Payment::from_pool()).unwrap());
    assert!(t.find_in_hand(P0, &SWAMP).is_some());
}

/// Sigil of Distinction: enters with X charge counters, +1/+1 per counter
/// for the equipped creature; equip removes a counter, and can't be
/// activated with none.
#[test]
fn sigil_of_distinction_scales_with_charge_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SIGIL_OF_DISTINCTION])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast_x(
        &s,
        P0,
        &SIGIL_OF_DISTINCTION,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let sigil = bf(&t, P0, &SIGIL_OF_DISTINCTION);
    let charge = named_counter("charge");
    assert_eq!(t.object(sigil).unwrap().counter(&charge), 2);
    let i = ability_index(&t, sigil, "Equip");
    let t = resolve_top(
        &activate(
            &t,
            P0,
            sigil,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    // One counter paid for the equip, one left: +1/+1.
    assert_eq!(t.object(sigil).unwrap().counter(&charge), 1);
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
    // X = 0: no counters, can't equip.
    let t = resolve_top(&cast_x(
        &s,
        P0,
        &SIGIL_OF_DISTINCTION,
        vec![],
        0,
        Payment::from_pool(),
    ));
    let sigil = bf(&t, P0, &SIGIL_OF_DISTINCTION);
    let i = ability_index(&t, sigil, "Equip");
    assert!(
        activate(
            &t,
            P0,
            sigil,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
}

fn named_counter(name: &str) -> CounterKind {
    CounterKind::Named(name.to_string())
}
