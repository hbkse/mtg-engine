//! Behaviour tests for the black Exodus (EXO) cards: each test casts the
//! card and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn cursed_flesh_shrinks_and_gives_fear() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CURSED_FLESH])
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSED_FLESH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(2));
    assert_eq!(s.characteristics(giant).unwrap().toughness, Some(2));
    assert!(s.has_keyword(giant, Keyword::Fear));
}

/// Keeper of the Dead: two fewer creature cards in their graveyard; the creature must be that player's and nonblack.
#[test]
fn keeper_of_the_dead_asks_its_condition_as_it_is_activated() {
    let start = |mine: &[OracleId], victim: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[KEEPER_OF_THE_DEAD, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .graveyard(P0, mine)
            .graveyard(P1, &[FOREST])
            .mana(P0, ManaType::Black, 1)
            .build();
        let keeper = s.find_on_battlefield(P0, &KEEPER_OF_THE_DEAD).unwrap();
        let victim = [P0, P1]
            .iter()
            .find_map(|p| s.find_on_battlefield(*p, victim))
            .unwrap();
        let targets = vec![Target::Player(P1), Target::Object(victim)];
        activate(&s, P0, keeper, 0, targets, Payment::from_pool())
    };
    let two = [HILL_GIANT, HILL_GIANT];
    assert!(start(&[HILL_GIANT, FOREST], &GRIZZLY_BEARS).is_err());
    assert!(start(&two, &HILL_GIANT).is_err());
    let s = resolve_top(&start(&two, &GRIZZLY_BEARS).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Entropic Specter: as big as the chosen opponent's hand, which it empties.
#[test]
fn entropic_specter_is_the_size_of_a_hand() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ENTROPIC_SPECTER])
        .hand(P1, &[SHOCK, FOREST, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTROPIC_SPECTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending {
        Some(_) => option(&s, P0, 0),
        None => s,
    };
    let it = s.find_on_battlefield(P0, &ENTROPIC_SPECTER).unwrap();
    assert_eq!((s.power(it), s.toughness(it)), (Some(3), Some(3)));
}

/// Hatred: X life as it's cast, and X power.
#[test]
fn hatred_turns_life_into_power() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HATRED])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.battlefield[0];
    let on = vec![Target::Object(bears)];
    let s = cast_x(&s, P0, &HATRED, on, 19, Payment::from_pool());
    assert_eq!(s.player(P0).life, 1);
    assert_eq!(resolve_top(&s).power(bears), Some(21));
}

/// Mind Maggots: two counters for each creature card discarded, none for
/// none.
#[test]
fn mind_maggots_eats_creature_cards() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MIND_MAGGOTS, HILL_GIANT, GRIZZLY_BEARS, SHOCK])
        .build();
    let s = resolve_stack(&cast(&s, P0, &MIND_MAGGOTS, vec![], Payment::from_pool()));
    let it = s.battlefield[0];
    let food = [HILL_GIANT, GRIZZLY_BEARS].map(|c| s.find_in_hand(P0, &c).unwrap());
    assert_eq!(choose(&s, P0, food.to_vec()).power(it), Some(6));
    let none = choose(&s, P0, vec![]);
    assert_eq!((none.power(it), none.player(P0).hand.len()), (Some(2), 3));
}

/// Oath of Ghouls: the player with more creature cards in their graveyard
/// may return one.
#[test]
fn oath_of_ghouls_rewards_a_fuller_graveyard() {
    for (theirs, triggers) in [(vec![], true), (vec![HILL_GIANT], false)] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .turn(2)
            .battlefield(P1, &[OATH_OF_GHOULS])
            .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
            .graveyard(P1, &theirs)
            .unknown_library(P0, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.pending.is_some() || !s.stack.is_empty() || s.turn.step == Step::Draw
        });
        assert_eq!(s.turn.step == Step::Upkeep, triggers);
        if triggers {
            let s = match s.pending {
                Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
                None => s,
            };
            let s = resolve_top(&s);
            let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
            let s = choose(&s, P0, vec![bears]);
            assert_eq!(s.player(P0).hand.len(), 1);
        }
    }
}

/// Volrath's Dungeon: either player may pay 5 life on their own turn to
/// destroy it.
#[test]
fn volraths_dungeon_is_destroyed_by_anyone_on_their_turn() {
    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[VOLRATHS_DUNGEON])
            .build();
        let it = s.battlefield[0];
        let pay_life = |s: &GameState, p| activate(s, p, it, 0, vec![], Payment::default());
        let other = if active == P0 { P1 } else { P0 };
        assert!(pay_life(&act(&s, GameAction::pass(active)), other).is_err());
        let s = resolve_top(&pay_life(&s, active).unwrap());
        assert_eq!(s.player(active).life, 15);
        assert!(s.object(it).is_none());
    }
}

/// Plaguebearer: {X}{X}{B}, and exactly mana value X.
#[test]
fn plaguebearer_kills_an_exact_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUEBEARER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let on = |i: usize| vec![Target::Object(s.battlefield[i])];
    let it = s.battlefield[0];
    let kill = |i, x| activate_x(&s, P0, it, 0, on(i), Payment::from_pool(), x);
    assert!(kill(2, 2).is_err());
    let s = kill(1, 2).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(resolve_top(&s).battlefield.len(), 2);
}

/// Recurring Nightmare: a creature and itself for a creature card.
#[test]
fn recurring_nightmare_swaps_a_creature_for_another() {
    let s = Scenario::new()
        .battlefield(P0, &[RECURRING_NIGHTMARE, LLANOWAR_ELVES])
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(s.battlefield[1])],
        ..Payment::default()
    };
    let on = vec![Target::Object(s.player(P0).graveyard[0])];
    let s = activate(&s, P0, s.battlefield[0], 0, on, payment).unwrap();
    assert!(s.find_in_hand(P0, &RECURRING_NIGHTMARE).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}
