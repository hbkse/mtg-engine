//! Judgment (JUD): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// `player` takes their one special action, paying `additional`.
fn ignore(s: &GameState, player: PlayerId, additional: Vec<AdditionalCost>) -> GameState {
    let offers = queries::special_actions(s, player);
    assert_eq!(offers.len(), 1);
    act(
        s,
        GameAction::TakeSpecialAction {
            player,
            index: offers[0].index,
            payment: Payment {
                additional,
                ..Payment::default()
            },
        },
    )
}

#[test]
fn lost_in_thought_can_be_ignored_for_three_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &LOST_IN_THOUGHT, P0, &BEAR_CUB)
        .graveyard(P0, &[FOREST, SWAMP, ISLAND])
        .build();
    let id = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.cant_attack(id));
    let cards = s
        .player(P0)
        .graveyard
        .iter()
        .map(|c| AdditionalCost::Exile(*c))
        .collect();
    let s = ignore(&s, P0, cards);
    assert!(!s.cant_attack(id));
    assert!(s.player(P0).graveyard.is_empty());
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Mirror Wall attacks once {W} is paid.
#[test]
fn mirror_wall_may_attack_for_white() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRROR_WALL])
        .mana(P0, ManaType::White, 1)
        .build();
    let it = s.find_on_battlefield(P0, &MIRROR_WALL).unwrap();
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[it], P1).is_err());
    let i = ability_index(&s, it, "can attack this turn");
    let s = activate(&s, P0, it, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[it], P1).is_ok());
}

/// Flash of Insight: flashback exiles exactly X blue cards.
#[test]
fn flash_of_insight_flashes_back_with_blue_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[FLASH_OF_INSIGHT, OPT, PONDER, SHOCK])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let at = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let card = at(&FLASH_OF_INSIGHT);
    let go = |exiled: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment {
                    alternative: Some(AlternativeCost::Flashback),
                    additional: exiled.into_iter().map(AdditionalCost::Exile).collect(),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(vec![at(&OPT)]).is_err());
    assert!(go(vec![at(&OPT), at(&SHOCK)]).is_err());
    let s = resolve_top(&go(vec![at(&OPT), at(&PONDER)]).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let names: Vec<_> = s
        .player(P0)
        .library
        .iter()
        .map(|c| s.object(*c).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, ["Island", "Forest"]);
}

/// Grip of Amnesia's ruling: an empty graveyard may be exiled too.
#[test]
fn grip_of_amnesia_takes_even_an_empty_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[GRIP_OF_AMNESIA])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &GRIP_OF_AMNESIA,
        vec![obj(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let paid = option(&s, P0, 0);
    assert_eq!((paid.stack.len(), paid.player(P1).hand.len()), (1, 1));
    let refused = option(&s, P0, 1);
    assert!(refused.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Mist of Stagnation: a permanent for each card in that player's
/// graveyard, whoever's it is.
#[test]
fn mist_of_stagnation_untaps_by_the_graveyard() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[MIST_OF_STAGNATION])
        .battlefield_tapped(P1, &[FOREST, ISLAND, SWAMP])
        .graveyard(P1, &[SHOCK, OPT])
        .unknown_library(P1, 3)
        .build();
    let lands: Vec<_> = [FOREST, ISLAND, SWAMP]
        .iter()
        .map(|c| s.find_on_battlefield(P1, c).unwrap())
        .collect();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert!(lands.iter().all(|l| s.object(*l).unwrap().tapped));
    let s = choose(&resolve_top(&s), P1, lands[..2].to_vec());
    let tapped: Vec<_> = lands.iter().map(|l| s.object(*l).unwrap().tapped).collect();
    assert_eq!(tapped, [false, false, true]);
}

/// Spelljack: the countered spell is yours to cast for nothing while it
/// stays exiled, and goes to its owner's graveyard.
#[test]
fn spelljack_steals_the_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SPELLJACK])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 6)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SPELLJACK, vec![obj(bolt)], Payment::from_pool());
    let s = resolve_top(&s);
    let bolt = exiled_owned_by(&s, P1)[0];
    let s = act(&s, GameAction::pass(P1));
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Web of Inertia: the attacker exiles a card or stays home.
#[test]
fn web_of_inertia_charges_for_attacking() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WEB_OF_INERTIA])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[SHOCK])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let attack = |s: &GameState| {
        let declaration = AttackDeclaration {
            attacker: giant,
            target: AttackTarget::Player(P0),
        };
        apply(
            &to_declare_attackers(s),
            GameAction::declare_attackers(P1, vec![declaration]).build(),
            &ApplyFlags::NONE,
        )
    };
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let paid = choose(&option(&s, P1, 0), P1, vec![shock]);
    assert_eq!(paid.exile.len(), 1);
    assert!(attack(&paid).is_ok());
    let refused = option(&s, P1, 1);
    let refused = advance_until(&refused, |s| {
        s.turn.step == Step::PostcombatMain
            || matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    if refused.pending.is_some() {
        assert!(attack(&refused).is_err());
    }
}

/// Wonder: from the graveyard, with an Island.
#[test]
fn wonder_gives_flying_from_the_graveyard() {
    for (land, flies) in [(ISLAND, true), (FOREST, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, land])
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P0, &[WONDER])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        assert_eq!(s.has_keyword(bears, Keyword::Flying), flies);
        assert!(!s.has_keyword(giant, Keyword::Flying));
    }
}

/// Wormfang Crab: the opponent chooses, never the Crab.
#[test]
fn wormfang_crab_lets_the_opponent_choose() {
    let s = Scenario::new()
        .hand(P0, &[WORMFANG_CRAB, MURDER])
        .battlefield(P0, &[ISLAND, HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let blue = Payment::from_pool().with_pool(vec![0, 1, 2, 3]);
    let s = resolve_stack(&cast(&s, P0, &WORMFANG_CRAB, vec![], blue));
    let Some(Decision::EffectChoice {
        player: P1,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let it = s.find_on_battlefield(P0, &WORMFANG_CRAB).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_some()
    );
}

/// Wormfang Drake: another creature exiled, or the Drake goes.
#[test]
fn wormfang_drake_exiles_a_creature_or_goes() {
    let s = Scenario::new()
        .hand(P0, &[WORMFANG_DRAKE, MURDER])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let blue = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = resolve_stack(&cast(&s, P0, &WORMFANG_DRAKE, vec![], blue));
    let gone = option(&s, P0, 1);
    assert!(gone.find_in_graveyard(P0, &WORMFANG_DRAKE).is_some());
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let it = s.find_on_battlefield(P0, &WORMFANG_DRAKE).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_some()
    );
}

/// Wormfang Manta: the next turn is skipped; leaving, an extra turn.
#[test]
fn wormfang_manta_borrows_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[WORMFANG_MANTA])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Blue, 7)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = cast(&s, P0, &WORMFANG_MANTA, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    let first = s.turn.number;
    let after = |s: &GameState, n: u32| {
        advance_until(s, |s| {
            s.turn.number == n && s.turn.step == Step::PrecombatMain
        })
    };
    let s = after(&s, first + 1);
    assert_eq!(s.turn.active_player, P1);
    assert_eq!(
        after(&s, first + 2).turn.active_player,
        P1,
        "P0's is skipped"
    );
    let manta = s.find_on_battlefield(P0, &WORMFANG_MANTA).unwrap();
    let land = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = cast(&s, P1, &SHOCK, vec![obj(manta)], Payment::tap(&[land]));
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &WORMFANG_MANTA).is_some());
}
