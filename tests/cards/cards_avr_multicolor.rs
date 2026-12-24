//! Behaviour tests for the multicoloured Avacyn Restored (AVR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Gisela, Blade of Goldnight: damage to an opponent or their permanents is
/// doubled; damage to you or your permanents has half of it, rounded up,
/// prevented.
#[test]
fn gisela_doubles_and_halves() {
    let s = Scenario::new()
        .battlefield(P0, &[GISELA_BLADE_OF_GOLDNIGHT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 14, "3 doubled");

    let s = Scenario::new()
        .battlefield(P0, &[GISELA_BLADE_OF_GOLDNIGHT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let gisela = s
        .find_on_battlefield(P0, &GISELA_BLADE_OF_GOLDNIGHT)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 19, "3 damage, 2 prevented");
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(gisela)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(gisela).unwrap().damage, 1);
}

/// Sigarda, Host of Herons: flying, hexproof; opponents can't make you sacrifice.
#[test]
fn sigarda_host_of_herons_protects_from_sacrifice_effects() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGARDA_HOST_OF_HERONS, GRIZZLY_BEARS])
        .build();
    let sg = s.find_on_battlefield(P0, &SIGARDA_HOST_OF_HERONS).unwrap();
    assert!(s.has_keyword(sg, Keyword::Flying) && s.has_keyword(sg, Keyword::Hexproof));
    // Barter in Blood makes each player sacrifice two creatures: the
    // opponent's spell can't make Sigarda's controller sacrifice.
    let s = Scenario::new()
        .battlefield(P0, &[SIGARDA_HOST_OF_HERONS, GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P1, &[BARTER_IN_BLOOD])
        .active_player(P1)
        .mana(P1, ManaType::Black, 4)
        .build();
    let s = {
        let mut s = cast(&s, P1, &BARTER_IN_BLOOD, vec![], Payment::from_pool());
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    player,
                    choice:
                        EffectChoice::Sacrifice {
                            candidates, count, ..
                        },
                    ..
                }) => {
                    let (p, c) = (
                        *player,
                        candidates.iter().take(*count).cloned().collect::<Vec<_>>(),
                    );
                    choose(&s, p, c)
                }
                None if !s.stack.is_empty() => resolve_top(&s),
                _ => break,
            };
        }
        s
    };
    assert!(s.find_on_battlefield(P0, &SIGARDA_HOST_OF_HERONS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ----- Bruna, Light of Alabaster ------------------------------------------------

fn bruna_position() -> GameState {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRUNA_LIGHT_OF_ALABASTER, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &GRYFFS_BOON, P1, &GRIZZLY_BEARS)
        .attached(P0, &WILD_GROWTH, P0, &FOREST)
        .hand(P0, &[HOPE_AGAINST_HOPE])
        .graveyard(P0, &[GRYFFS_BOON])
        .build()
}

/// Bruna, Light of Alabaster: when it attacks, attach any number of Auras on
/// the battlefield to it (only ones that can enchant it move), and put Aura
/// cards from your graveyard and hand onto the battlefield attached to it.
#[test]
fn bruna_gathers_auras_when_attacking() {
    let s = bruna_position();
    let bruna = s
        .find_on_battlefield(P0, &BRUNA_LIGHT_OF_ALABASTER)
        .unwrap();
    let boon = s.find_on_battlefield(P1, &GRYFFS_BOON).unwrap();
    let growth = s.find_on_battlefield(P0, &WILD_GROWTH).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = attack(&s, P0, &[bruna], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![boon, growth]);
    let in_hand = s.find_in_hand(P0, &HOPE_AGAINST_HOPE).unwrap();
    let in_gy = s.find_in_graveyard(P0, &GRYFFS_BOON).unwrap();
    let s = choose(&s, P0, vec![in_hand, in_gy]);
    // Rule 613.7d: two Auras entering at once are ordered by their controller.
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderTimestamps { objects, .. },
            ..
        }) => choose(&s, P0, objects),
        _ => s,
    };
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.object(boon).unwrap().attached_to, Some(bruna));
    assert_eq!(
        s.object(growth).unwrap().attached_to,
        Some(forest),
        "Wild Growth can't enchant a creature, so it stays"
    );
    let hope = s.find_on_battlefield(P0, &HOPE_AGAINST_HOPE).unwrap();
    assert_eq!(s.object(hope).unwrap().attached_to, Some(bruna));
    let second_boon = s
        .find_all_on_battlefield(P0, &GRYFFS_BOON)
        .into_iter()
        .find(|id| *id != boon)
        .expect("the graveyard Boon entered");
    assert_eq!(s.object(second_boon).unwrap().attached_to, Some(bruna));
    // 5/5 + two Boons (+1/+0 each) + Hope Against Hope (+1/+1: one creature).
    assert_eq!(s.power(bruna), Some(5 + 2 + 1));
    assert!(s.find_in_hand(P0, &HOPE_AGAINST_HOPE).is_none());
}

/// Bruna: an Aura card that can't enchant it stays in hand or graveyard
/// (ruling); choosing nothing is allowed.
#[test]
fn bruna_leaves_auras_that_cannot_enchant_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRUNA_LIGHT_OF_ALABASTER])
        .hand(P0, &[WILD_GROWTH])
        .build();
    let bruna = s
        .find_on_battlefield(P0, &BRUNA_LIGHT_OF_ALABASTER)
        .unwrap();
    let s = attack(&s, P0, &[bruna], P1);
    let s = resolve_top(&s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        choose(&s, P0, vec![])
    } else {
        s
    };
    let growth = s.find_in_hand(P0, &WILD_GROWTH).unwrap();
    let s = choose(&s, P0, vec![growth]);
    assert!(s.find_in_hand(P0, &WILD_GROWTH).is_some());
    assert!(s.find_on_battlefield(P0, &WILD_GROWTH).is_none());
}

/// Bruna: it also triggers when it blocks.
#[test]
fn bruna_triggers_when_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRUNA_LIGHT_OF_ALABASTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bruna = s
        .find_on_battlefield(P0, &BRUNA_LIGHT_OF_ALABASTER)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, bruna, bears);
    assert_eq!(s.stack.len(), 1);
}
