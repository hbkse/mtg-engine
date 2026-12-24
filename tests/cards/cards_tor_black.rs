//! Behaviour tests for the black Torment (TOR) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Carrion Rats: either player may exile a card; then no combat damage.
#[test]
fn carrion_rats_deal_nothing_once_a_card_is_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_RATS])
        .graveyard(P1, &[SHOCK])
        .build();
    let rats = s.find_on_battlefield(P0, &CARRION_RATS).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[rats], P1);
    let s = resolve_top(&s);
    let to_end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::PostcombatMain);
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let paid = to_end(&choose(&option(&s, P1, 0), P1, vec![shock]));
    assert_eq!((paid.player(P1).life, paid.exile.len()), (20, 1));
    assert_eq!(to_end(&option(&s, P1, 1)).player(P1).life, 18);
}

/// Chainer: the creature enters black and a Nightmare; Chainer gone, they
/// all go.
#[test]
fn chainer_brings_nightmares_and_takes_them_along() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAINER_DEMENTIA_MASTER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let chainer = s.find_on_battlefield(P0, &CHAINER_DEMENTIA_MASTER).unwrap();
    let card = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, chainer, "from a graveyard");
    let s = activate(&s, P0, chainer, i, vec![obj(card)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = s.characteristics(bears).unwrap();
    assert_eq!(c.colors, vec![Color::Black]);
    assert!(c.has_subtype("Nightmare") && c.has_subtype("Bear"));
    assert_eq!(s.power(bears), Some(3));
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = cast(&s, P0, &MURDER, vec![obj(chainer)], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Dawn of the Dead: the creature is exiled at the next end step only if
/// it's still there.
#[test]
fn dawn_of_the_dead_borrows_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DAWN_OF_THE_DEAD])
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 3)
        .build();
    let card = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let mut s = choose_targets(&s, P0, vec![obj(card)]);
    while !s.stack.is_empty() {
        s = match &s.pending {
            Some(_) => option(&s, P0, 1),
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P0).life, 19);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let stays = through_end_step(&s);
    assert_eq!(exiled_owned_by(&stays, P0).len(), 1);
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = cast(&s, P0, &MURDER, vec![obj(giant)], Payment::from_pool());
    let s = through_end_step(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Gravegouger: the cards go back to the graveyard they came from.
#[test]
fn gravegouger_gives_the_cards_back() {
    let s = Scenario::new()
        .hand(P0, &[GRAVEGOUGER, MURDER])
        .graveyard(P1, &[SHOCK, OPT])
        .graveyard(P0, &[PONDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let theirs: Vec<_> = s.player(P1).graveyard.iter().map(|c| obj(*c)).collect();
    let mine = obj(s.find_in_graveyard(P0, &PONDER).unwrap());
    let s = cast(&s, P0, &GRAVEGOUGER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let mixed = GameAction::ChooseTargets {
        player: P0,
        targets: vec![theirs[0], mine],
    };
    assert!(apply(&s, mixed, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, theirs));
    assert_eq!(s.exile.len(), 2);
    let it = s.find_on_battlefield(P0, &GRAVEGOUGER).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
    assert_eq!(resolve_stack(&s).player(P1).graveyard.len(), 2);
}

/// Hypnox: only when cast from your hand; the cards return with it gone.
#[test]
fn hypnox_takes_the_hand_when_cast_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[HYPNOX, MURDER])
        .hand(P1, &[SHOCK, OPT])
        .mana(P0, ManaType::Black, 14)
        .build();
    let s = resolve_top(&cast(&s, P0, &HYPNOX, vec![], Payment::from_pool()));
    let s = match &s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    };
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    let it = s.find_on_battlefield(P0, &HYPNOX).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
    assert_eq!(resolve_stack(&s).player(P1).hand.len(), 2);
}

/// Ichorid: another black creature card pays for its return, itself never.
#[test]
fn ichorid_returns_for_another_black_creature_card() {
    let upkeep = |other: &OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .graveyard(P0, &[ICHORID, other.clone()])
            .unknown_library(P0, 3)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = upkeep(&ZOMBIE_CANNIBAL);
    let zombie = s.find_in_graveyard(P0, &ZOMBIE_CANNIBAL).unwrap();
    let s = choose(&option(&s, P0, 0), P0, vec![zombie]);
    assert!(s.find_on_battlefield(P0, &ICHORID).is_some());
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &ICHORID).is_some());
    let s = upkeep(&GRIZZLY_BEARS);
    let s = if s.pending.is_some() {
        assert!(
            apply(
                &s,
                GameAction::PayCost {
                    player: P0,
                    payment: Some(Payment::default())
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        pay(&s, P0, None)
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &ICHORID).is_some());
}

/// Insidious Dreams: the found cards on top in the order chosen.
#[test]
fn insidious_dreams_stacks_the_library() {
    let s = Scenario::new()
        .hand(P0, &[INSIDIOUS_DREAMS, FOREST, FOREST])
        .library(P0, &[ISLAND, SHOCK, ISLAND, OPT, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_hand(P0, &INSIDIOUS_DREAMS).unwrap();
    let (shock, opt) = (
        find_in_library(&s, P0, &SHOCK).unwrap(),
        find_in_library(&s, P0, &OPT).unwrap(),
    );
    let discards = s.player(P0).hand.iter().filter(|c| **c != card);
    let paid = Payment {
        additional: discards.map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::from_pool()
    };
    let s = act(&s, GameAction::cast(P0, card).x(2).payment(paid).build());
    let s = choose(&resolve_top(&s), P0, vec![shock, opt]);
    let s = choose(&s, P0, vec![opt, shock]);
    assert_eq!(s.player(P0).library[..2], [opt, shock]);
}

/// Laquatus's Champion's ruling: "that player" is the target even while the
/// first ability is still on the stack.
#[test]
fn laquatuss_champion_repays_the_player_it_targeted() {
    let s = Scenario::new()
        .hand(P0, &[LAQUATUSS_CHAMPION, MURDER])
        .mana(P0, ManaType::Black, 9)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAQUATUSS_CHAMPION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let it = s.find_on_battlefield(P0, &LAQUATUSS_CHAMPION).unwrap();
    let after = resolve_top(&s);
    assert_eq!(after.player(P1).life, 14);
    for s in [s, after] {
        let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
        let s = resolve_top(&resolve_top(&s));
        assert!(matches!(s.player(P1).life, 26 | 20), "gained 6");
        assert_eq!(resolve_stack(&s).player(P1).life, 20);
    }
}

/// Last Laugh: a point for each permanent that goes; no creatures left, it
/// goes too.
#[test]
fn last_laugh_burns_until_nothing_is_left() {
    let s = Scenario::new()
        .battlefield(P0, &[LAST_LAUGH, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &LAST_LAUGH).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

/// Mesmeric Fiend's ruling: gone before its first ability resolves, the card
/// is exiled for good.
#[test]
fn mesmeric_fiend_gone_early_keeps_the_card() {
    let s = Scenario::new()
        .hand(P0, &[MESMERIC_FIEND, SHOCK])
        .hand(P1, &[OPT, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let opt = s.find_in_hand(P1, &OPT).unwrap();
    let black = s.clone();
    let s = resolve_top(&cast(
        &black,
        P0,
        &MESMERIC_FIEND,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    let s = match &s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    };
    let it = s.find_on_battlefield(P0, &MESMERIC_FIEND).unwrap();
    let burn = |s: &GameState| cast(s, P0, &SHOCK, vec![obj(it)], Payment::from_pool());
    let taken = choose(&resolve_top(&s), P0, vec![opt]);
    assert_eq!(taken.player(P1).hand.len(), 1);
    assert_eq!(resolve_stack(&burn(&taken)).player(P1).hand.len(), 2);
    let early = resolve_top(&resolve_top(&burn(&s)));
    let early = choose(&resolve_top(&early), P0, vec![opt]);
    assert!(early.stack.is_empty());
    assert_eq!(early.player(P1).hand.len(), 1);
}

/// Shade's Form: the creature comes back to the Aura's controller.
#[test]
fn shades_form_takes_the_dead_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &SHADES_FORM, P1, &HILL_GIANT)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(giant)], Payment::from_pool());
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_some()
    );
}

/// Shambling Swarm: the counters come off at the next end step, as many as
/// each creature got.
#[test]
fn shambling_swarm_lends_its_counters() {
    let minus = CounterKind::MinusOneMinusOne;
    let s = Scenario::new()
        .battlefield(P0, &[SHAMBLING_SWARM])
        .battlefield(P1, &[AIR_ELEMENTAL, HILL_GIANT])
        .counters(P1, &AIR_ELEMENTAL, minus.clone(), 1)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let swarm = s.find_on_battlefield(P0, &SHAMBLING_SWARM).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(swarm)], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![obj(air), obj(air), obj(giant)]);
    let s = resolve_top(&s);
    let on = |s: &GameState, id| s.object(id).unwrap().counter(&minus);
    assert_eq!((on(&s, air), on(&s, giant)), (3, 1));
    let s = through_end_step(&s);
    assert_eq!((on(&s, air), on(&s, giant)), (1, 0));
}

/// Slithery Stalker: the creature returns to its owner.
#[test]
fn slithery_stalker_holds_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[SLITHERY_STALKER, MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &SLITHERY_STALKER, vec![], Payment::from_pool());
    let s = choose_targets(&resolve_top(&s), P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let it = s.find_on_battlefield(P0, &SLITHERY_STALKER).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_some()
    );
}
