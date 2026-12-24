//! Tempest (TMP): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn licid_on(s: &GameState, licid: &OracleId, host: ObjectId) -> GameState {
    let id = s.find_on_battlefield(P0, licid).unwrap();
    resolve_top(
        &activate(
            s,
            P0,
            id,
            0,
            vec![Target::Object(host)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

fn end_it(s: &GameState) -> GameState {
    let index = queries::special_actions(s, P0)[0].index;
    act(
        s,
        GameAction::TakeSpecialAction {
            player: P0,
            index,
            payment: Payment::from_pool(),
        },
    )
}

#[test]
fn quickening_licid_gives_first_strike_until_paid_off() {
    let s = Scenario::new()
        .battlefield(P0, &[QUICKENING_LICID, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let id = s.find_on_battlefield(P0, &QUICKENING_LICID).unwrap();
    let s = licid_on(&s, &QUICKENING_LICID, bear);
    assert!(s.has_keyword(bear, Keyword::FirstStrike) && !s.is_creature(id));
    let s = end_it(&s);
    assert!(!s.has_keyword(bear, Keyword::FirstStrike) && s.is_creature(id));
}

/// Flickering Ward: protection from the chosen color, which doesn't remove
/// this white Aura though it takes the others of that color off; {W}
/// returns it.
#[test]
fn flickering_ward_stays_attached_despite_its_protection() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HOLY_STRENGTH, FLICKERING_WARD])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let on_bears = vec![Target::Object(bears)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOLY_STRENGTH,
        on_bears.clone(),
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLICKERING_WARD,
        on_bears,
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EnterChoice { .. })));
    let s = option(&s, P0, 0); // White.
    let ward = s.find_on_battlefield(P0, &FLICKERING_WARD).unwrap();
    assert_eq!(s.object(ward).unwrap().attached_to, Some(bears));
    assert!(s.find_on_battlefield(P0, &HOLY_STRENGTH).is_none());
    assert_eq!(s.power(bears), Some(2));
    let i = ability_index(&s, ward, "Return this Aura");
    let s = resolve_top(&activate(&s, P0, ward, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FLICKERING_WARD).is_some());
}

/// Oracle en-Vec on the opponent's next turn: the chosen creatures attack if
/// able, the others (one that arrives that turn too) can't, and a chosen one
/// that didn't attack is destroyed at that turn's end step.
#[test]
fn oracle_en_vec_decides_who_attacks_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ORACLE_EN_VEC])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .hand(P1, &[RAGING_GOBLIN])
        .battlefield(P1, &[MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let oracle = s.find_on_battlefield(P0, &ORACLE_EN_VEC).unwrap();
    let find = |c: &OracleId| s.find_on_battlefield(P1, c).unwrap();
    let (bears, giant, angel) = (find(&GRIZZLY_BEARS), find(&HILL_GIANT), find(&SERRA_ANGEL));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oracle,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = choose(&s, P1, vec![bears]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &RAGING_GOBLIN,
        vec![],
        Payment::tap(&[mountain]),
    ));
    let goblin = s.find_on_battlefield(P1, &RAGING_GOBLIN).unwrap();
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "must attack");
    for other in [giant, angel, goblin] {
        assert!(try_declare_attack(&s, P1, &[bears, other], P0).is_err());
    }
    let s = through_end_step(&attack(&s, P1, &[bears], P0));
    assert_eq!(s.player(P0).life, 18);
    assert!(s.object(bears).is_some());
}

/// Oracle en-Vec: a chosen creature that can't attack (tapped) is destroyed
/// at the end step; one not chosen isn't. It works only on your turn.
#[test]
fn oracle_en_vec_destroys_a_chosen_creature_that_didnt_attack() {
    let position = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[ORACLE_EN_VEC])
            .battlefield(P1, &[WALL_OF_STONE, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let use_it = |s: &GameState| {
        let oracle = s.find_on_battlefield(P0, &ORACLE_EN_VEC).unwrap();
        let on = vec![Target::Player(P1)];
        activate(s, P0, oracle, 0, on, Payment::default())
    };
    assert!(use_it(&act(&position(P1), GameAction::pass(P1))).is_err());
    let s = resolve_top(&use_it(&position(P0)).unwrap());
    let wall = s.find_on_battlefield(P1, &WALL_OF_STONE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P1, vec![wall]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End && s.stack.is_empty()
    });
    assert!(s.object(wall).is_none());
    assert!(s.object(giant).is_some());
}

/// Orim's Prayer: one trigger for the attack, a life for each attacker.
#[test]
fn orims_prayer_gains_a_life_for_each_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORIMS_PRAYER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = attack(&s, P1, &s.battlefield[1..], P0);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 22);
}

/// Spirit Mirror: a Reflection only when there's no Reflection token as the
/// trigger would happen and as it resolves; {0} destroys any Reflection.
#[test]
fn spirit_mirror_makes_one_reflection_at_a_time() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[SPIRIT_MIRROR])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_top(&to_upkeep_trigger(&s));
    let token = *s.battlefield.last().unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(2), Some(2)));
    let next = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    assert_eq!(next.battlefield.len(), 2, "no second one");
    let mirror = s.find_on_battlefield(P0, &SPIRIT_MIRROR).unwrap();
    let i = ability_index(&s, mirror, "Destroy target Reflection");
    let on = vec![Target::Object(token)];
    let s = resolve_top(&activate(&s, P0, mirror, i, on, Payment::default()).unwrap());
    assert_eq!(s.battlefield, vec![mirror]);
}

/// Knight of Dawn: protection from the one color chosen, until end of turn.
#[test]
fn knight_of_dawn_gains_protection_from_the_color_chosen() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KNIGHT_OF_DAWN])
        .hand(P0, &[SHOCK, TERROR])
        .build();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_DAWN).unwrap();
    let i = ability_index(&s, knight, "protection from the color");
    let s = resolve_top(&activate(&s, P0, knight, i, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 3); // Red.
    let on = || vec![Target::Object(knight)];
    assert!(try_cast(&s, P0, &SHOCK, on(), Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &TERROR, on(), Payment::from_pool()).is_ok());
}

/// Humility: a creature with an ability and counters is a 1/1 with the
/// counters on top (613.4b-c), and lands and their mana are untouched.
#[test]
fn humility_makes_every_creature_a_plain_1_1() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMILITY, SERRA_ANGEL])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(s.characteristics(elves).unwrap().abilities.is_empty());
}
