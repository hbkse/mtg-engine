//! Urza's Destiny (UDS): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

/// Everything with exactly that mana value, tokens and artifacts alike.
#[test]
fn powder_keg_destroys_one_mana_value() {
    let fuse = || CounterKind::Named("fuse".into());
    let s = |n: u32| {
        let s = Scenario::new().battlefield(P0, &[POWDER_KEG]);
        let s = if n > 0 {
            s.counters(P0, &POWDER_KEG, fuse(), n)
        } else {
            s
        };
        let s = s
            .battlefield(P1, &[MEMNITE, SOL_RING, BEAR_CUB, FOREST])
            .attached(P1, &ARCHERY_TRAINING, P1, &BEAR_CUB)
            .build();
        let keg = on(&s, P0, &POWDER_KEG);
        let index = ability_index(&s, keg, "Destroy");
        resolve_top(&activate(&s, P0, keg, index, vec![], Payment::default()).unwrap())
    };
    for (n, gone) in [(0, MEMNITE), (1, SOL_RING), (2, BEAR_CUB)] {
        let s = s(n);
        for card in [&MEMNITE, &SOL_RING, &BEAR_CUB] {
            assert_eq!(s.find_on_battlefield(P1, card).is_none(), *card == gone);
        }
        on(&s, P1, &FOREST);
    }
}

/// Two mana for each artifact card revealed; it doesn't use the stack.
#[test]
fn metalworker_makes_two_for_each_card() {
    let s = Scenario::new()
        .battlefield(P0, &[METALWORKER])
        .hand(P0, &[SOL_RING, MEMNITE, FOREST])
        .build();
    let it = on(&s, P0, &METALWORKER);
    let hand = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let made = |objects: Vec<ObjectId>| {
        let payment = Payment {
            additional: vec![AdditionalCost::ManaAbilityChoice {
                source: it,
                ability: 0,
                objects,
            }],
            ..Payment::default()
        };
        activate(&s, P0, it, 0, vec![], payment).map(|s| {
            assert!(s.stack.is_empty() && s.pending.is_none());
            s.player(P0).mana_pool.get(ManaType::Colorless)
        })
    };
    assert_eq!(made(vec![hand(&SOL_RING), hand(&MEMNITE)]), Ok(4));
    assert_eq!(made(vec![]), Ok(0));
    assert!(made(vec![hand(&FOREST)]).is_err());
}

/// Every player's creature spells of the type cost less.
#[test]
fn urzas_incubator_serves_both_players() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[URZAS_INCUBATOR, SERRA_ANGEL])
        .hand(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &URZAS_INCUBATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Angel");
    let angel = |s: &GameState, p| {
        let plains: Vec<ObjectId> = s
            .permanents_controlled_by(p)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(PLAINS))
            .collect();
        let s = plains.into_iter().fold(s.clone(), |s, land| {
            activate(&s, p, land, 0, vec![], Payment::default()).unwrap()
        });
        try_cast(&s, p, &SERRA_ANGEL, vec![], Payment::from_pool()).is_ok()
    };
    assert!(angel(&s, P0));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(angel(&s, P1));
}

/// Exactly the number of cards of the color; the choices come before the
/// hand is seen.
#[test]
fn scrying_glass_draws_for_the_exact_number() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SCRYING_GLASS])
        .hand(P1, &[BEAR_CUB, BEAR_CUB, HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let it = on(&s, P0, &SCRYING_GLASS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            it,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let guess = |n: usize, color: usize| {
        let s = option(&s, P0, n);
        option(&s, P0, color).player(P0).hand.len()
    };
    // Colors in WUBRG order.
    assert_eq!(guess(2, 4), 1);
    assert_eq!(guess(1, 4), 0);
    assert_eq!(guess(1, 3), 1);
}
