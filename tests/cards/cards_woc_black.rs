//! Behaviour tests for the black Wilds of Eldraine Commander (WOC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P1's main phase, P0 with a Blightwing Bandit and two Opts, `top` on top of
/// P1's library: P0 has cast one Opt and the Bandit's trigger has resolved.
fn bandit_took(top: OracleId) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[BLIGHTWING_BANDIT, PLAINS, PLAINS])
        .hand(P0, &[OPT, OPT])
        .mana(P0, ManaType::Blue, 2)
        .library(P1, &[top, SERRA_ANGEL, SERRA_ANGEL])
        .unknown_library(P0, 8)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger above the first spell");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    s
}

/// Finishes P0's Opt (scry 1, draw) and goes on to P0's next main phase.
fn to_my_main(s: &GameState) -> GameState {
    let mut s = resolve_top(s);
    if s.pending.is_some() {
        s = keep_all(&s);
    }
    advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    })
}

/// Blightwing Bandit: "Whenever you cast your first spell during each
/// opponent's turn, look at the top card of that player's library, then exile
/// it face down. You may play that card for as long as it remains exiled, and
/// mana of any type can be spent to cast it."
#[test]
fn blightwing_bandit_steals_the_top_card() {
    let s = bandit_took(GRIZZLY_BEARS);
    let card = exiled(&s, &GRIZZLY_BEARS);
    assert!(s.object(card).unwrap().face_down);
    assert!(s.visible_to(card, P0) && !s.visible_to(card, P1));
    assert_eq!(s.player(P1).library.len(), 2);
    // Ruling: it doesn't change when the card can be cast.
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&plains)).is_err());

    let s = to_my_main(&s);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&plains)).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// "You may play that card": a land is played.
#[test]
fn blightwing_bandit_plays_a_land() {
    let s = bandit_took(FOREST);
    let s = to_my_main(&s);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Only the first spell, and only during an opponent's turn.
#[test]
fn blightwing_bandit_only_first_spell_on_opponents_turn() {
    let s = act(&bandit_took(GRIZZLY_BEARS), GameAction::pass(P1));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "two Opts, no trigger");

    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTWING_BANDIT])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P1, &[GRIZZLY_BEARS])
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "your own turn");
}

/// Ruling: the card stays playable once the Bandit has left.
#[test]
fn blightwing_bandit_gone_the_card_is_still_yours() {
    let s = bandit_took(GRIZZLY_BEARS);
    let mut s = to_my_main(&s);
    s.players[0].mana_pool.add(ManaType::Black, 3);
    s.players[0].mana_pool.add(ManaType::Colorless, 2);
    let bandit = bf(&s, P0, &BLIGHTWING_BANDIT);
    let s = Scenario::new().hand(P0, &[MURDER]).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bandit)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BLIGHTWING_BANDIT).is_none());
    let card = exiled(&s, &GRIZZLY_BEARS);
    assert!(s.visible_to(card, P0));
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Faerie Bladecrafter: "Whenever one or more Faeries you control deal combat
/// damage to a player, put a +1/+1 counter on this creature. When this
/// creature dies, each opponent loses X life and you gain X life, where X is
/// its power."
#[test]
fn faerie_bladecrafter_grows_once_and_drains_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FAERIE_BLADECRAFTER, FAERIE_MISCREANT])
        .hand(P0, &[MURDER])
        .step(Step::DeclareAttackers)
        .build();
    let crafter = bf(&s, P0, &FAERIE_BLADECRAFTER);
    let miscreant = bf(&s, P0, &FAERIE_MISCREANT);
    let s = attack(&s, P0, &[crafter, miscreant], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "one trigger for both");
    let mut s = resolve_top(&s);
    assert_eq!(pt(&s, crafter), (3, 3));
    assert_eq!(s.player(P1).life, 17);

    s.players[0].mana_pool.add(ManaType::Black, 3);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(crafter)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 14, "its power was 3");
    assert_eq!(s.player(P0).life, 23);
}

/// Only Faeries count.
#[test]
fn faerie_bladecrafter_ignores_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FAERIE_BLADECRAFTER, GRIZZLY_BEARS])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.stack.is_empty());
}

/// Tegwyll's Scouring: "You may cast this spell as though it had flash by
/// tapping three untapped creatures you control with flying in addition to
/// paying its other costs. Destroy all creatures. Create three 1/1 black
/// Faerie Rogue creature tokens with flying."
#[test]
fn tegwylls_scouring_with_flash_taps_three_flyers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(
            P0,
            &[
                FAERIE_MISCREANT,
                FAERIE_MISCREANT,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TEGWYLLS_SCOURING])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let flyers = s.find_all_on_battlefield(P0, &FAERIE_MISCREANT);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let by_tapping = |creatures: &[ObjectId]| {
        try_cast(
            &s,
            P0,
            &TEGWYLLS_SCOURING,
            vec![],
            Payment {
                additional: vec![
                    AdditionalCost::OptionalCost,
                    AdditionalCost::Tap(creatures.to_vec()),
                ],
                ..Payment::from_pool()
            },
        )
    };
    assert!(
        try_cast(&s, P0, &TEGWYLLS_SCOURING, vec![], Payment::from_pool()).is_err(),
        "a sorcery on the opponent's turn"
    );
    assert!(by_tapping(&flyers).is_err(), "only two");
    assert!(
        by_tapping(&[flyers[0], flyers[1], bears]).is_err(),
        "Grizzly Bears don't fly"
    );
    let cast = by_tapping(&[flyers[0], flyers[1], angel]).unwrap();
    assert!(cast.object(angel).unwrap().tapped);
    assert!(!cast.object(bears).unwrap().tapped);
    let s = resolve_top(&cast);
    let creatures: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.is_creature(*id))
        .collect();
    assert_eq!(creatures.len(), 3, "everything else was destroyed");
    for id in creatures {
        assert_eq!(s.object(id).unwrap().controller, P0);
        assert_eq!(pt(&s, id), (1, 1));
        assert!(s.has_keyword(id, Keyword::Flying));
        assert!(s.characteristics(id).unwrap().has_subtype("Faerie"));
    }
}

/// On your own turn it needs no creatures.
#[test]
fn tegwylls_scouring_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TEGWYLLS_SCOURING])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = play(&s, P0, &TEGWYLLS_SCOURING, vec![]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
}

/// Nettling Nuisance: "Whenever one or more Faeries you control deal combat
/// damage to a player, that player creates a 4/2 red Pirate creature token
/// with 'This token can't block.' The token is goaded for the rest of the
/// game."
#[test]
fn nettling_nuisance_gives_a_pirate_goaded_for_good() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[NETTLING_NUISANCE, FAERIE_MISCREANT, GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let nuisance = bf(&s, P0, &NETTLING_NUISANCE);
    let miscreant = bf(&s, P0, &FAERIE_MISCREANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let other = hit_unblocked(&s, bears);
    assert!(other.stack.is_empty(), "no Faerie");
    let s = attack(&to_declare_attackers(&s), P0, &[nuisance, miscreant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.stack.len(), 1, "once for both");
    let s = resolve_top(&s);
    let pirate = s.find_on_battlefield_named(P1, "Pirate Token").unwrap();
    assert_eq!(pt(&s, pirate), (4, 2));
    assert_eq!(s.characteristics(pirate).unwrap().colors, vec![Color::Red]);
    assert_eq!(s.goaders(pirate), vec![P0]);
    let to_attackers = |s: &GameState, player: PlayerId| {
        advance_until(s, |s| {
            s.turn.active_player == player
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    // It attacks if able.
    let s = to_attackers(&s, P1);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = attack(&s, P1, &[pirate], P0);
    // Without the Nuisance, and after its controller's next turn began.
    let lands = s.find_all_on_battlefield(P1, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(nuisance)],
        Payment::tap(&lands),
    ));
    let s = to_attackers(&s, P0);
    assert_eq!(s.goaders(pirate), vec![P0], "for the rest of the game");
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(pirate, bears)]).is_err());
    let s = to_attackers(
        &act(&s, GameAction::declare_blockers(P1, vec![]).build()),
        P1,
    );
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
}

/// P0's upkeep with a Court of Locthwain that has just exiled `top` from P1's
/// library, `monarch` being the monarch. (P1 as the monarch draws the card
/// above it at their end step.)
fn court_took(monarch: PlayerId, top: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .monarch(monarch)
        .battlefield(P0, &[COURT_OF_LOCTHWAIN, SWAMP, SWAMP, PLAINS, PLAINS])
        .hand(P0, &[DISENCHANT])
        .library(P1, top)
        .unknown_library(P0, 8)
        .build();
    next_court_trigger(&s)
}

fn next_court_trigger(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    resolve_top(&s)
}

fn to_main(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    })
}

fn free() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    }
}

/// Court of Locthwain: "exile the top card of target opponent's library. You
/// may play that card for as long as it remains exiled, and mana of any type
/// can be spent to cast it." Not the monarch, it's paid for.
#[test]
fn court_of_locthwain_lends_the_top_card() {
    let s = court_took(P1, &[FOREST, SAVANNAH_LIONS, FOREST]);
    let lions = exiled(&s, &SAVANNAH_LIONS);
    assert!(!s.object(lions).unwrap().face_down);
    let s = to_main(&s);
    assert!(cast_from(&s, P0, lions, vec![], free()).is_err());
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let cast = cast_from(&s, P0, lions, vec![], Payment::tap(&swamps[..1])).unwrap();
    assert!(
        resolve_top(&cast)
            .find_on_battlefield(P0, &SAVANNAH_LIONS)
            .is_some()
    );

    // Ruling: also once the Court has left, and on later turns.
    let court = bf(&s, P0, &COURT_OF_LOCTHWAIN);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let disenchant = s.find_in_hand(P0, &DISENCHANT).unwrap();
    let target = vec![Target::Object(court)];
    let gone = cast_from(&s, P0, disenchant, target, Payment::tap(&plains)).unwrap();
    let gone = resolve_top(&gone);
    assert!(gone.find_on_battlefield(P0, &COURT_OF_LOCTHWAIN).is_none());
    let swamps = gone.find_all_on_battlefield(P0, &SWAMP);
    assert!(cast_from(&gone, P0, lions, vec![], Payment::tap(&swamps[..1])).is_ok());
}

/// "If you're the monarch, until end of turn, you may cast a spell from among
/// cards exiled with this enchantment without paying its mana cost": one,
/// any of them, this turn alone.
#[test]
fn court_of_locthwain_lets_the_monarch_cast_one_free() {
    let s = court_took(P1, &[FOREST, SERRA_ANGEL, FOREST, GRIZZLY_BEARS, FOREST]);
    let angel = exiled(&s, &SERRA_ANGEL);
    let mut s = to_main(&s);
    assert!(cast_from(&s, P0, angel, vec![], free()).is_err());
    // P0 takes the crown before their next upkeep.
    s.monarch = Some(P0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    let s = to_main(&next_court_trigger(&s));
    let bears = exiled(&s, &GRIZZLY_BEARS);
    // An instant could be cast in the upkeep; a creature waits for the main.
    let first = resolve_top(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(first.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(cast_from(&first, P0, bears, vec![], free()).is_err(), "one");
    assert!(cast_from(&s, P0, bears, vec![], free()).is_ok());
    // The other one still for its cost.
    let swamps = first.find_all_on_battlefield(P0, &SWAMP);
    assert!(cast_from(&first, P0, bears, vec![], Payment::tap(&swamps)).is_ok());
}
