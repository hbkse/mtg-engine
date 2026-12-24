//! Behaviour tests for the multicolored Visions (VIS) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Simoon damages only the targeted opponent's creatures, and only an
/// opponent can be targeted.
#[test]
fn simoon_damages_each_creature_of_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[SIMOON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES, HILL_GIANT]);
    let s = pool_for(s, P0, "{R}{G}").build();
    assert!(
        try_cast(
            &s,
            P0,
            &SIMOON,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &SIMOON,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.object(giant).unwrap().damage, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Squandered Resources: "Sacrifice a land: Add one mana of any type the
/// sacrificed land could produce." A tapped land will do; ruling: a land
/// that can't produce mana gives none.
#[test]
fn squandered_resources_adds_a_type_the_land_could_produce() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUANDERED_RESOURCES, EVOLVING_WILDS])
        .battlefield_tapped(P0, &[STEAM_VENTS])
        .build();
    let id = s.find_on_battlefield(P0, &SQUANDERED_RESOURCES).unwrap();
    let paying = |card: &OracleId| Payment {
        additional: vec![AdditionalCost::Sacrifice(
            s.find_on_battlefield(P0, card).unwrap(),
        )],
        ..Payment::default()
    };
    let red = activate_for_mana(&s, P0, id, 0, paying(&STEAM_VENTS), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(red.find_in_graveyard(P0, &STEAM_VENTS).is_some());
    assert!(activate_for_mana(&s, P0, id, 0, paying(&STEAM_VENTS), ManaType::Green).is_err());
    let none = activate(&s, P0, id, 0, vec![], paying(&EVOLVING_WILDS)).unwrap();
    assert_eq!(none.player(P0).mana_pool.total(), 0);
    assert!(none.find_in_graveyard(P0, &EVOLVING_WILDS).is_some());
}

/// Pygmy Hippo: "Whenever this creature attacks and isn't blocked, you may
/// have defending player activate a mana ability of each land they control
/// and lose all unspent mana. If you do, this creature assigns no combat
/// damage this turn and at the beginning of your next main phase this turn,
/// you add an amount of {C} equal to the amount of mana that player lost
/// this way."
#[test]
fn pygmy_hippo_takes_the_defending_players_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[PYGMY_HIPPO])
        .battlefield(P1, &[FOREST, STEAM_VENTS])
        .battlefield_tapped(P1, &[MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let hippo = s.find_on_battlefield(P0, &PYGMY_HIPPO).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[hippo], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    // Declined: it deals its damage.
    let declined = option(&s, P0, 0);
    let declined = advance_until(&declined, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(declined.player(P1).life, 18);
    assert_eq!(declined.player(P0).mana_pool.total(), 0);
    assert!(declined.stack.is_empty());
    let s = option(&s, P0, 1);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let vents = s.find_on_battlefield(P1, &STEAM_VENTS).unwrap();
    let s = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    let s = activate_for_mana(&s, P1, vents, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 20);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Squandered Resources: the land is judged as it last existed (608.2h): the
/// creature type it had chosen, and Chaos Moon making Mountains colorless
/// (106.12b); with no such creature that ability adds nothing (106.7).
#[test]
fn squandered_resources_judges_the_land_as_it_was() {
    let go = |s: &GameState, card: &OracleId, kind| {
        let id = s.find_on_battlefield(P0, &SQUANDERED_RESOURCES).unwrap();
        let land = s.find_on_battlefield(P0, card).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(land)],
            ..Payment::default()
        };
        activate_for_mana(s, P0, id, 0, payment, kind)
    };
    for (creature, green) in [(GRIZZLY_BEARS, true), (RAGING_GOBLIN, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SQUANDERED_RESOURCES, creature])
            .hand(P0, &[THREE_TREE_CITY])
            .build();
        let s = name(&play_land(&s, P0, &THREE_TREE_CITY), P0, "Bear");
        let colorless = go(&s, &THREE_TREE_CITY, ManaType::Colorless).unwrap();
        assert_eq!(colorless.player(P0).mana_pool.total(), 1);
        let done = go(&s, &THREE_TREE_CITY, ManaType::Green);
        assert_eq!(done.is_ok(), green);
        if let Ok(done) = done {
            assert_eq!(done.player(P0).mana_pool.get(ManaType::Green), 1);
        }
    }
    // Four permanents: even.
    let s = Scenario::new()
        .battlefield(P0, &[SQUANDERED_RESOURCES, CHAOS_MOON, MOUNTAIN, FOREST])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    assert!(go(&s, &MOUNTAIN, ManaType::Red).is_err());
    let s = go(&s, &MOUNTAIN, ManaType::Colorless).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Breathstealer's Crypt: each drawn card is revealed, and a creature card
/// is discarded unless its player pays 3 life.
#[test]
fn breathstealers_crypt_taxes_creature_cards() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .battlefield(P0, &[BREATHSTEALERS_CRYPT])
        .library(P1, &[HILL_GIANT, SHOCK])
        .library(P0, &[SHOCK, SHOCK])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::Draw);
    let paid = pay(&s, P1, Some(Payment::default()));
    assert_eq!((paid.player(P1).life, paid.player(P1).hand.len()), (17, 1));
    let not = pay(&s, P1, None);
    assert_eq!((not.player(P1).life, not.player(P1).hand.len()), (20, 0));
    assert_eq!(not.player(P1).graveyard.len(), 1);
    let next = advance_until(&not, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!((next.player(P0).life, next.player(P0).hand.len()), (20, 1));
}

/// Corrosion: a rust counter on each of the opponent's artifacts, then every
/// artifact with mana value no greater is destroyed, yours and the ones with
/// none too; its counters go when it does.
#[test]
fn corrosion_rusts_artifacts_away() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CORROSION, ORNITHOPTER, SOL_RING, SWAMP])
        .battlefield(P1, &[SOL_RING, ICY_MANIPULATOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let icy = s.find_on_battlefield(P1, &ICY_MANIPULATOR).unwrap();
    let rust = |s: &GameState| {
        s.object(icy)
            .unwrap()
            .counters
            .get(&CounterKind::Named("rust".into()))
            .copied()
            .unwrap_or(0)
    };
    let s = advance_until(&s, |s| s.pending.is_some());
    let mut s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    // Cumulative upkeep goes unpaid, which removes the counters again.
    let mut most = 0;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
        most = most.max(rust(&s));
        if s.pending.is_some() {
            s = pay(&s, P0, None);
        }
    }
    assert_eq!((most, rust(&s)), (1, 0));
    assert!(s.find_on_battlefield(P0, &CORROSION).is_none());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some(), "0 counters");
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Mundungu: the spell is countered unless {1} and 1 life are paid.
#[test]
fn mundungu_asks_for_one_and_a_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MUNDUNGU])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let it = s.find_on_battlefield(P0, &MUNDUNGU).unwrap();
    let land = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = activate(
        &s,
        P0,
        it,
        0,
        vec![Target::Object(shock)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let paid = resolve_top(&pay(&s, P1, Some(Payment::tap(&[land]))));
    assert_eq!((paid.player(P0).life, paid.player(P1).life), (18, 19));
    let not = pay(&s, P1, None);
    assert!(not.stack.is_empty());
    assert_eq!((not.player(P0).life, not.player(P1).life), (20, 20));
}

/// Guiding Spirit: the graveyard's top card goes on the library only if it's
/// a creature card.
#[test]
fn guiding_spirit_returns_only_a_creature_on_top() {
    let go = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[GUIDING_SPIRIT])
            .graveyard(P1, graveyard)
            .build();
        let it = s.find_on_battlefield(P0, &GUIDING_SPIRIT).unwrap();
        let i = ability_index(&s, it, "If the top card");
        let s = activate(&s, P0, it, i, vec![Target::Player(P1)], Payment::default()).unwrap();
        resolve_top(&s).player(P1).library.len()
    };
    assert_eq!(go(&[SHOCK, HILL_GIANT]), 1);
    assert_eq!(go(&[HILL_GIANT, SHOCK]), 0);
}

/// Suleiman's Legacy: every Djinn and every Efreet, now and later.
#[test]
fn suleimans_legacy_hunts_djinns_and_efreets() {
    let s = pool_for(Scenario::new(), P0, "{R}{W}")
        .mana(P0, ManaType::Blue, 4)
        .hand(P0, &[SULEIMANS_LEGACY, BREEZEKEEPER])
        .battlefield(P1, &[AKU_DJINN, RAINBOW_EFREET, HILL_GIANT])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SULEIMANS_LEGACY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
    let s = resolve_stack(&cast(&s, P0, &BREEZEKEEPER, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BREEZEKEEPER).is_none());
}
