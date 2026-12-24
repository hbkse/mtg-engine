//! Commander 2017 (C17) green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::turn::Step;

use mtg_engine::*;

/// P1's Curse of Bounty enchants `player`; both players control a tapped
/// artifact and a tapped land. It's P0's declare attackers.
fn cursed(player: PlayerId) -> GameState {
    let s = pool_for(Scenario::new(), P1, "{1}{G}")
        .active_player(P1)
        .hand(P1, &[CURSE_OF_BOUNTY])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P0, &[SOL_RING, FOREST])
        .battlefield_tapped(P1, &[SOL_RING, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CURSE_OF_BOUNTY,
        vec![Target::Player(player)],
        Payment::from_pool(),
    ));
    // Tapped again for P0's turn: their untap step untaps their own.
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    for id in s.battlefield.clone() {
        if s.object(id).unwrap().card.name != "Savannah Lions" {
            s.objects.get_mut(&id).unwrap().tapped = true;
        }
    }
    s
}

fn is_tapped(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.object(bf(s, p, card)).unwrap().tapped
}

/// Curse of Bounty on its own controller: the opponent attacking them
/// untaps their nonland permanents too, the attacker included (it stays in
/// combat); lands stay tapped.
#[test]
fn curse_of_bounty_untaps_for_its_controller_and_an_attacking_opponent() {
    let s = cursed(P1);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[lions], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!is_tapped(&s, P1, &SOL_RING));
    assert!(!is_tapped(&s, P0, &SOL_RING));
    assert!(!is_tapped(&s, P0, &SAVANNAH_LIONS));
    assert!(s.object(lions).unwrap().is_attacking());
    assert!(is_tapped(&s, P1, &FOREST));
    assert!(is_tapped(&s, P0, &FOREST));
}

/// With no creature attacking any more, only its controller's untap.
#[test]
fn curse_of_bounty_only_untaps_yours_once_the_attackers_are_gone() {
    let s = cursed(P1);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[lions], P1);
    let mut s = Scenario::new()
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .mana(P0, ManaType::White, 1)
        .add_to(&s);
    s = resolve_top(&cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(!is_tapped(&s, P1, &SOL_RING));
    assert!(is_tapped(&s, P0, &SOL_RING));
}

/// Curse of Bounty on the attacking player: nobody attacks them.
#[test]
fn curse_of_bounty_ignores_an_attack_on_another_player() {
    let s = cursed(P0);
    let s = attack(&s, P0, &[bf(&s, P0, &SAVANNAH_LIONS)], P1);
    assert!(s.stack.is_empty());
}

/// Hungry Lynx: Cats you control (itself included) have protection from
/// Rats; the opponent gets a Rat; a Rat dying grows each Cat you control.
#[test]
fn hungry_lynx() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[HUNGRY_LYNX, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || s.turn.step == Step::End
    });
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let rat = s.permanents().find(|o| o.card.has_subtype("Rat")).unwrap();
    assert_eq!((rat.controller, rat.owner), (P1, P1));
    assert!(s.has_keyword(rat.id, Keyword::Deathtouch));
    let rat = rat.id;
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(rat)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &HUNGRY_LYNX)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &SAVANNAH_LIONS)), (3, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &SAVANNAH_LIONS)), (2, 1));
}

/// Hungry Lynx: a Rat can't block a Cat you control, but blocks others.
#[test]
fn hungry_lynx_cats_cant_be_blocked_by_rats() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HUNGRY_LYNX, GRIZZLY_BEARS])
        .battlefield(P1, &[PLAGUE_RATS])
        .build();
    let (lynx, bears) = (bf(&s, P0, &HUNGRY_LYNX), bf(&s, P0, &GRIZZLY_BEARS));
    let rats = bf(&s, P1, &PLAGUE_RATS);
    let s = to_declare_blockers(&attack(&s, P0, &[lynx, bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(rats, lynx)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(rats, bears)]).is_ok());
}

fn summons(library: &[OracleId], mine: &[OracleId]) -> GameState {
    let s = pool_for(Scenario::new(), P0, "{5}{G}{G}")
        .hand(P0, &[KINDRED_SUMMONS])
        .battlefield(P0, mine)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, library)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &KINDRED_SUMMONS,
        vec![],
        Payment::from_pool(),
    ))
}

/// Kindred Summons: as many creature cards of the type as creatures of the
/// type you control; the other revealed cards are shuffled back.
#[test]
fn kindred_summons() {
    let library = [
        GRIZZLY_BEARS,
        SAVANNAH_LIONS,
        FOREST,
        QASALI_SLINGERS,
        HUNGRY_LYNX,
    ];
    let s = name(
        &summons(&library, &[SAVANNAH_LIONS, SAVANNAH_LIONS]),
        P0,
        "Cat",
    );
    assert_eq!(s.find_all_on_battlefield(P0, &SAVANNAH_LIONS).len(), 3);
    assert!(s.find_on_battlefield(P0, &QASALI_SLINGERS).is_some());
    assert!(s.find_on_battlefield(P0, &HUNGRY_LYNX).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Kindred Summons with no creature of the type puts nothing; with too few
/// in the library, those there are.
#[test]
fn kindred_summons_with_none_or_too_few() {
    let library = [GRIZZLY_BEARS, FOREST, SAVANNAH_LIONS, FOREST];
    let s = name(
        &summons(&library, &[SAVANNAH_LIONS, SAVANNAH_LIONS]),
        P0,
        "Dragon",
    );
    assert_eq!(s.player(P0).library.len(), 4);
    let s = name(
        &summons(&library, &[SAVANNAH_LIONS, SAVANNAH_LIONS]),
        P0,
        "Cat",
    );
    assert_eq!(s.find_all_on_battlefield(P0, &SAVANNAH_LIONS).len(), 3);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Qasali Slingers: itself or another Cat you control entering, not
/// another creature; destroying is optional.
#[test]
fn qasali_slingers() {
    let s = pool_for(Scenario::new(), P0, "{4}{G}{W}{1}{G}")
        .hand(P0, &[QASALI_SLINGERS, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING, CRUSADE])
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let s = resolve_top(&cast(
        &s,
        P0,
        &QASALI_SLINGERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bf(&s, P0, &QASALI_SLINGERS), Keyword::Reach));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    // Another Cat.
    let s = pool_for(Scenario::new(), P0, "{W}")
        .hand(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[FOREST])
        .add_to(&s);
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bf(&s, P1, &CRUSADE))])
    } else {
        s
    };
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.find_on_battlefield(P1, &CRUSADE).is_some(), "declined");
    // Not a Bear.
    let s = pool_for(Scenario::new(), P0, "{1}{G}")
        .hand(P0, &[GRIZZLY_BEARS])
        .add_to(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Traverse the Outlands: up to as many basic lands as your greatest power,
/// tapped; an opponent's creature doesn't count.
#[test]
fn traverse_the_outlands() {
    let at = |mine: &[OracleId]| {
        let s = pool_for(Scenario::new(), P0, "{4}{G}")
            .hand(P0, &[TRAVERSE_THE_OUTLANDS])
            .battlefield(P0, mine)
            .battlefield(P1, &[SHIVAN_DRAGON])
            .library(P0, &[FOREST, FOREST, TAIGA, PLAINS, FOREST])
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &TRAVERSE_THE_OUTLANDS,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = at(&[LLANOWAR_ELVES, GRIZZLY_BEARS]);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let answer = |cards: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cards,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(answer(forests.clone()).is_err(), "at most two");
    let s = choose(&s, P0, forests[..2].to_vec());
    let found = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|id| s.object(*id).unwrap().tapped));
    // No creatures: nothing to find.
    let s = at(&[]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}
