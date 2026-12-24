//! Behaviour tests for the colorless Outlaws of Thunder Junction Commander
//! (OTC) cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn main_of(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player
            && matches!(s.turn.step, Step::PrecombatMain | Step::PostcombatMain)
            && s.priority == Some(player)
    })
}

/// Bounty Board: "{T}: Add one mana of any color."
#[test]
fn bounty_board_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[BOUNTY_BOARD]).build();
    let board = bf(&s, P0, &BOUNTY_BOARD);
    for color in [ManaType::White, ManaType::Black] {
        let s = activate_for_mana(&s, P0, board, 0, Payment::default(), color).unwrap();
        assert_eq!(s.player(P0).mana_pool.total(), 1);
    }
    assert!(activate_for_mana(&s, P0, board, 0, Payment::default(), ManaType::Colorless).is_err());
}

/// "{1}, {T}: Put a bounty counter on target creature. Activate only as a
/// sorcery." An opponent's marked creature dying gives you the reward.
#[test]
fn bounty_board_pays_you_for_an_opponents_marked_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BOUNTY_BOARD])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = use_ability(&s, P0, &BOUNTY_BOARD, "bounty", vec![Target::Object(bears)]).unwrap();
    let s = resolve_top(&s);
    // An unmarked creature: nothing.
    let unmarked = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    assert!(unmarked.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(unmarked.stack.is_empty());
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 20));
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

/// "Each of its controller's opponents": your own marked creature pays your
/// opponent, and any bounty counter counts, whatever put it there (ruling).
#[test]
fn bounty_board_pays_the_opponent_for_your_own_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BOUNTY_BOARD, BOUNTY_BOARD, BOUNTY_HUNTER, GRIZZLY_BEARS],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &BOUNTY_HUNTER,
            "Put a bounty",
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 2, "each Board");
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 24));
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
}

#[test]
fn bounty_board_marks_only_at_sorcery_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BOUNTY_BOARD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(use_ability(&s, P0, &BOUNTY_BOARD, "bounty", vec![Target::Object(bears)]).is_err());
}

/// P0's Dream-Thief's Bandana on a Grizzly Bears that has hit P1, whose
/// library had `top` on top: the trigger has resolved.
fn bandana_took(top: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .attached(P0, &DREAM_THIEFS_BANDANA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[NATURALIZE])
        .library(P1, &[top, SERRA_ANGEL, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.stack.len(), 1);
    resolve_top(&s)
}

/// Dream-Thief's Bandana: the card is face down, only you may look at it, and
/// you may cast it for as long as it's exiled with mana of any type.
#[test]
fn dream_thiefs_bandana_exiles_a_card_you_may_cast_with_any_mana() {
    let s = bandana_took(SHOCK);
    let card = exiled(&s, &SHOCK);
    assert!(s.object(card).unwrap().face_down);
    assert!(s.visible_to(card, P0) && !s.visible_to(card, P1));
    assert_eq!(s.player(P1).library.len(), 2);
    // Turns later, once the Equipment has left the battlefield (the ruling).
    let s = main_of(&main_of(&s, P1), P0);
    let mut s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let bandana = bf(&s, P0, &DREAM_THIEFS_BANDANA);
    s = play(&s, P0, &NATURALIZE, vec![Target::Object(bandana)]);
    assert!(s.find_on_battlefield(P0, &DREAM_THIEFS_BANDANA).is_none());
    assert!(s.visible_to(card, P0));
    let plains = bf(&s, P0, &PLAINS);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Player(P1)],
        Payment::tap(&[plains]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// An exiled land card can be played, on your turn's main phase only; the
/// opponent can't play it.
#[test]
fn dream_thiefs_bandana_lets_you_play_a_land() {
    let s = bandana_took(MOUNTAIN);
    let card = exiled(&s, &MOUNTAIN);
    let land =
        |s: &GameState, p| apply(s, GameAction::play_land(p, card).build(), &ApplyFlags::NONE);
    assert!(land(&s, P0).is_err(), "still in combat");
    let main = main_of(&s, P0);
    let played = land(&main, P0).unwrap();
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let theirs = main_of(&s, P1);
    assert!(land(&theirs, P1).is_err());
}

/// Leyline Dowser: "{1}, {T}: Mill a card. You may put an instant or sorcery
/// card milled this way into your hand."
#[test]
fn leyline_dowser_mills_and_may_keep_an_instant_or_sorcery() {
    let dowse = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[LEYLINE_DOWSER])
            .library(P0, &[top, FOREST])
            // An instant that wasn't milled this way.
            .graveyard(P0, &[OPT])
            .mana(P0, ManaType::Red, 1)
            .build();
        resolve_top(&use_ability(&s, P0, &LEYLINE_DOWSER, "Mill", vec![]).unwrap())
    };
    let s = dowse(SHOCK);
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let kept = choose(&s, P0, vec![shock]);
    assert!(kept.find_in_hand(P0, &SHOCK).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P0, &SHOCK).is_some());
    let s = dowse(GRIZZLY_BEARS);
    assert!(s.pending.is_none(), "not an instant or sorcery");
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// "Tap an untapped legendary creature you control: Untap this artifact.":
/// even one that just came under your control (the ruling), never a
/// nonlegendary one, a tapped one or a legendary noncreature.
#[test]
fn leyline_dowser_untaps_with_a_legendary_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[LEYLINE_DOWSER])
        .battlefield(P0, &[GRIZZLY_BEARS, HONOR_WORN_SHAKU, LITHOFORM_ENGINE])
        .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = play(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![]);
    let dowser = bf(&s, P0, &LEYLINE_DOWSER);
    let i = ability_index(&s, dowser, "Untap");
    for bad in [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &LITHOFORM_ENGINE),
        bf(&s, P1, &ISAMARU_HOUND_OF_KONDA),
    ] {
        assert!(activate(&s, P0, dowser, i, vec![], tapping(&[bad])).is_err());
    }
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let s = activate(&s, P0, dowser, i, vec![], tapping(&[isamaru])).unwrap();
    assert!(s.object(isamaru).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!s.object(dowser).unwrap().tapped);
    assert!(activate(&s, P0, dowser, i, vec![], tapping(&[isamaru])).is_err());
}
