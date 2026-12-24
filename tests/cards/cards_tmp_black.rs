//! Behaviour tests for the black Tempest (TMP) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn reckless_spite_destroys_two_nonblack_creatures_and_costs_five_life() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, PHYREXIAN_SLAYER])
        .hand(P0, &[RECKLESS_SPITE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let slayer = s.find_on_battlefield(P1, &PHYREXIAN_SLAYER).unwrap();
    for bad in [vec![bears], vec![bears, slayer], vec![bears, bears]] {
        let targets = bad.into_iter().map(Target::Object).collect();
        assert!(try_cast(&s, P0, &RECKLESS_SPITE, targets, Payment::from_pool()).is_err());
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECKLESS_SPITE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 15);
}

/// Ruling: the life lost is the mana value of the card in the graveyard,
/// not the creature's once it's on the battlefield.
#[test]
fn reanimate_costs_the_mana_value_of_the_card_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[REANIMATE])
        .battlefield(P0, &[ESSENCE_OF_THE_WILD])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = vec![Target::Object(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap(),
    )];
    let s = resolve_top(&cast(&s, P0, &REANIMATE, bears, Payment::from_pool()));
    assert_eq!(s.find_all_on_battlefield(P0, &ESSENCE_OF_THE_WILD).len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Abandon Hope: X cards discarded to cast it, X chosen from the hand you
/// look at.
#[test]
fn abandon_hope_trades_x_cards_for_x_of_theirs() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ABANDON_HOPE, FOREST, ISLAND])
        .hand(P1, &[SHOCK, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let hand = |p, c: &OracleId| s.find_in_hand(p, c).unwrap();
    let discards = [hand(P0, &FOREST), hand(P0, &ISLAND)];
    let try_x = |x, n: usize| {
        let mut payment = Payment::from_pool();
        payment.additional = discards[..n]
            .iter()
            .map(|id| AdditionalCost::Discard(*id))
            .collect();
        let action = GameAction::cast(P0, hand(P0, &ABANDON_HOPE))
            .targets(vec![Target::Player(P1)])
            .payment(payment)
            .x(x)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(try_x(2, 1).is_err());
    let done = resolve_top(&try_x(2, 2).unwrap());
    let done = choose(&done, P0, vec![hand(P1, &SHOCK), hand(P1, &GRIZZLY_BEARS)]);
    assert_eq!(done.player(P1).hand, vec![hand(P1, &HILL_GIANT)]);
    assert_eq!(done.player(P1).graveyard.len(), 2);
}

/// Carrionette, only from the graveyard: it and the creature are exiled
/// unless that creature's controller pays {2}.
#[test]
fn carrionette_exiles_itself_and_a_creature_unless_they_pay() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[CARRIONETTE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_graveyard(P0, &CARRIONETTE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let on = vec![Target::Object(giant)];
    let i = ability_index(&s, card, "Exile this card");
    let s = resolve_top(&activate(&s, P0, card, i, on, Payment::from_pool()).unwrap());
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert!(paid.exile.is_empty() && paid.object(giant).is_some());
    let exiled = pay(&s, P1, None);
    assert_eq!(exiled.exile.len(), 2);
    assert!(exiled.battlefield.is_empty());
}

/// P0's Coffin Queen having put P1's Hill Giant onto the battlefield.
fn queen_with_a_giant() -> (GameState, ObjectId, ObjectId) {
    let s = plenty(Scenario::new().turn(2), P0)
        .battlefield(P0, &[COFFIN_QUEEN])
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK, HARMLESS_OFFERING, TWIDDLE])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let queen = s.find_on_battlefield(P0, &COFFIN_QUEEN).unwrap();
    let on = vec![Target::Object(s.player(P1).graveyard[0])];
    let i = ability_index(&s, queen, "Put target creature card");
    let s = resolve_top(&activate(&s, P0, queen, i, on, Payment::from_pool()).unwrap());
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    (s, queen, giant)
}

/// Coffin Queen: the creature is exiled once when the Queen untaps, changes
/// controller or dies.
#[test]
fn coffin_queens_creature_is_exiled_when_she_untaps_or_is_lost() {
    let (s, queen, giant) = queen_with_a_giant();
    let gone = |s: &GameState| {
        assert!(s.object(giant).is_none());
        assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
        assert_eq!(exiled_owned_by(s, P1).len(), 1);
        assert!(s.stack.is_empty());
    };
    let on = || vec![Target::Object(queen)];
    let died = cast(&s, P0, &SHOCK, on(), Payment::from_pool());
    gone(&resolve_stack(&died));
    gone(&resolve_stack(&give_away(&s, P0, queen)));
    let untapped = resolve_top(&cast(&s, P0, &TWIDDLE, on(), Payment::from_pool()));
    let untapped = option(&untapped, P0, 1);
    let untapped = match untapped.pending {
        Some(_) => option(&untapped, P0, 1),
        None => untapped,
    };
    assert!(!untapped.object(queen).unwrap().tapped);
    gone(&resolve_stack(&untapped));
}

/// Coffin Queen: kept tapped through your untap step, the creature stays.
#[test]
fn coffin_queen_may_stay_tapped() {
    let (s, queen, giant) = queen_with_a_giant();
    let s = advance_until(&s, |s| s.pending.is_some() && s.turn.step == Step::Untap);
    let s = choose(&s, P0, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(s.object(queen).unwrap().tapped);
    assert!(s.object(giant).is_some());
}

/// Corpse Dance: the top creature card, whatever lies above it, hasty and
/// exiled at the next end step.
#[test]
fn corpse_dance_returns_the_top_creature_card_for_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CORPSE_DANCE])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CORPSE_DANCE, vec![], Payment::from_pool()));
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = through_end_step(&s);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(s.battlefield.is_empty());
}

/// Dauthi Mindripper: unblocked, you may sacrifice it, and the player it
/// was attacking discards three cards.
#[test]
fn dauthi_mindripper_trades_itself_for_three_cards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DAUTHI_MINDRIPPER])
        .hand(P1, &[SHOCK, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let it = s.find_on_battlefield(P0, &DAUTHI_MINDRIPPER).unwrap();
    let s = attack(&s, P0, &[it], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let kept = choose(&s, P0, vec![]);
    assert_eq!(kept.player(P1).hand.len(), 3);
    let s = choose(&s, P0, vec![it]);
    assert!(s.object(it).is_none());
    assert!(s.player(P1).hand.is_empty());
}

/// Endless Scream: X counters, +1/+0 for each.
#[test]
fn endless_scream_enters_with_x_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ENDLESS_SCREAM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let on = vec![Target::Object(bears)];
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ENDLESS_SCREAM,
        on,
        3,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(2)));
}

/// Living Death swaps each player's graveyard creatures with the ones they
/// control: those sacrificed aren't returned, and each card comes back under
/// its owner's control.
#[test]
fn living_death_swaps_graveyards_and_battlefields() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LIVING_DEATH])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    let s = resolve_top(&cast(&s, P0, &LIVING_DEATH, vec![], Payment::from_pool()));
    for (p, alive, dead) in [
        (P0, SERRA_ANGEL, GRIZZLY_BEARS),
        (P1, LLANOWAR_ELVES, HILL_GIANT),
    ] {
        assert!(s.find_on_battlefield(p, &alive).is_some());
        assert!(s.find_on_battlefield(p, &dead).is_none());
        assert!(s.find_in_graveyard(p, &dead).is_some());
    }
    assert!(s.exile.is_empty());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Maddening Imp: on the opponent's turn before combat, their non-Wall
/// creatures attack if able; at the end step those that didn't attack are
/// destroyed, a tapped one included, the Walls and yours not.
#[test]
fn maddening_imp_forces_attacks_and_destroys_the_rest() {
    let position = |step| {
        Scenario::new()
            .active_player(P1)
            .step(step)
            .battlefield(P0, &[MADDENING_IMP, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, WALL_OF_STONE])
            .battlefield_tapped(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 3)
            .build()
    };
    let use_it = |s: &GameState| {
        let imp = s.find_on_battlefield(P0, &MADDENING_IMP).unwrap();
        let i = ability_index(s, imp, "Non-Wall");
        let s = act(s, GameAction::pass(P1));
        activate(&s, P0, imp, i, vec![], Payment::default())
    };
    assert!(use_it(&position(Step::PostcombatMain)).is_err());
    let s = resolve_top(&use_it(&position(Step::PrecombatMain)).unwrap());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = through_end_step(&attack(&s, P1, &[giant], P0));
    assert!(s.object(giant).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &WALL_OF_STONE).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Minion of the Wastes: as big as the life paid as it enters, none for 0.
#[test]
fn minion_of_the_wastes_is_as_big_as_the_life_paid() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MINION_OF_THE_WASTES])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MINION_OF_THE_WASTES,
        vec![],
        Payment::from_pool(),
    ));
    let paid = option(&s, P0, 7);
    let it = paid.find_on_battlefield(P0, &MINION_OF_THE_WASTES).unwrap();
    assert_eq!((paid.power(it), paid.toughness(it)), (Some(7), Some(7)));
    assert_eq!(paid.player(P0).life, 13);
    assert!(option(&s, P0, 0).battlefield.is_empty());
}

/// Pit Imp: twice each turn, no more.
#[test]
fn pit_imp_pumps_twice_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PIT_IMP])
        .build();
    let imp = s.find_on_battlefield(P0, &PIT_IMP).unwrap();
    let i = ability_index(&s, imp, "+1/+0");
    let pump = |s: &GameState| activate(s, P0, imp, i, vec![], Payment::from_pool());
    let s = pump(&pump(&s).unwrap()).unwrap();
    assert!(pump(&s).is_err());
    let s = resolve_stack(&s);
    assert!(pump(&s).is_err());
    assert_eq!(s.power(imp), Some(2));
}

/// Spinal Graft: +3/+3, and gone without regeneration once targeted, before
/// what targeted it resolves.
#[test]
fn spinal_graft_destroys_a_targeted_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DARKLING_STALKER])
        .hand(P0, &[SPINAL_GRAFT, GIANT_GROWTH])
        .build();
    let it = s.find_on_battlefield(P0, &DARKLING_STALKER).unwrap();
    let on = || vec![Target::Object(it)];
    let s = resolve_top(&cast(&s, P0, &SPINAL_GRAFT, on(), Payment::from_pool()));
    assert_eq!(s.power(it), Some(4), "entering doesn't trigger it");
    let i = ability_index(&s, it, "Regenerate");
    let s = resolve_top(&activate(&s, P0, it, i, vec![], Payment::from_pool()).unwrap());
    let s = cast(&s, P0, &GIANT_GROWTH, on(), Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.object(it).is_none());
}

/// Sarcomancy: a Zombie as it enters; 1 damage in an upkeep without any
/// Zombie, whoever's.
#[test]
fn sarcomancy_hurts_without_a_zombie() {
    let upkeep = |zombie: bool| {
        let mut s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .turn(2)
            .battlefield(P0, &[SARCOMANCY])
            .unknown_library(P0, 3);
        if zombie {
            s = s.battlefield(P1, &[CARNOPHAGE]);
        }
        let s = advance_until(&s.build(), |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Draw
        });
        s.player(P0).life
    };
    assert_eq!((upkeep(false), upkeep(true)), (19, 20));
}
