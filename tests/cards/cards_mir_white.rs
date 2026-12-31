//! Behaviour tests for the white Mirage (MIR) cards: each test puts the card
//! in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Celestial Dawn: lands you control are only Plains, your nonland
/// permanents, spells and cards elsewhere are white (a land card isn't),
/// white mana pays for any color and other mana only for generic costs. The
/// opponent's things are left alone.
#[test]
fn celestial_dawn_turns_lands_to_plains_and_the_rest_white() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_DAWN, ISLAND, CITY_OF_BRASS, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, HILL_GIANT])
        .hand(P0, &[SHOCK, FOREST])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let city = s.find_on_battlefield(P0, &CITY_OF_BRASS).unwrap();
    for land in [island, city] {
        assert_eq!(s.characteristics(land).unwrap().subtypes, ["Plains"]);
        assert_eq!(s.abilities_of(land).len(), 1, "only the Plains' own");
    }
    let colors = |id| s.characteristics(id).unwrap().colors.clone();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(colors(bears), [Color::White]);
    assert_eq!(colors(s.player(P0).graveyard[0]), [Color::White]);
    assert_eq!(colors(s.find_in_hand(P0, &SHOCK).unwrap()), [Color::White]);
    assert!(colors(s.find_in_hand(P0, &FOREST).unwrap()).is_empty());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(colors(giant), [Color::Red]);
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert_eq!(s.characteristics(theirs).unwrap().subtypes, ["Forest"]);
    // {R} paid with the Island's white mana.
    let s = activate(&s, P0, island, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(colors_of_top(&s), [Color::White]);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

fn colors_of_top(s: &GameState) -> Vec<Color> {
    s.characteristics(spell_at(s, 0)).unwrap().colors.clone()
}

/// Celestial Dawn: red mana doesn't pay for {R}.
#[test]
fn celestial_dawn_makes_other_mana_pay_only_generic_costs() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_DAWN])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1);
    let red = s.clone().build();
    let at = vec![Target::Player(P1)];
    assert!(try_cast(&red, P0, &SHOCK, at.clone(), Payment::from_pool()).is_err());
    let both = s.mana(P0, ManaType::White, 1).build();
    assert!(try_cast(&both, P0, &SHOCK, at, Payment::from_pool()).is_ok());
    assert!(try_cast(&both, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Jabari's Influence: refused before and during combat; after it, takes a
/// creature that attacked its caster this turn, with a -1/-0 counter.
#[test]
fn jabaris_influence_takes_an_attacker_after_combat() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[JABARIS_INFLUENCE])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lands = s.permanents_controlled_by(P0);
    let go = |s: &GameState, target| {
        let s = act(s, GameAction::pass(P1));
        try_cast(
            &s,
            P0,
            &JABARIS_INFLUENCE,
            vec![Target::Object(target)],
            Payment::tap(&lands),
        )
    };
    let s = attack(&s, P1, &[giant], P0);
    assert!(go(&s, giant).is_err(), "during combat");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(go(&s, bears).is_err(), "it didn't attack");
    let s = resolve_top(&go(&s, giant).unwrap());
    let giant = s.object(giant).unwrap();
    assert_eq!(giant.controller, P0);
    assert_eq!(
        (s.power(giant.id), s.toughness(giant.id)),
        (Some(2), Some(3))
    );
}

/// Null Chamber: you name a card, then the opponent does; neither can be
/// cast (or played, for a land) by anyone. A basic land's name is refused.
#[test]
fn null_chamber_bans_both_players_names() {
    let s = Scenario::new()
        .hand(P0, &[NULL_CHAMBER, CITY_OF_BRASS, GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1);
    let s = s.build();
    let s = resolve_top(&cast(&s, P0, &NULL_CHAMBER, vec![], Payment::from_pool()));
    let basic = GameAction::ChooseName {
        player: P0,
        name: "Forest".into(),
    };
    assert!(
        card_table::apply_with_cards(&s, basic, &ApplyFlags::NONE, &card_table::Registry).is_err()
    );
    let s = name(&s, P0, "Shock");
    let s = name(&s, P1, "City of Brass");
    let bolt = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &SHOCK, bolt, Payment::from_pool()).is_err());
    let city = s.find_in_hand(P0, &CITY_OF_BRASS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, city).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Soul Echo: at 0 life you stay in the game; the opponent may have damage
/// remove echo counters instead until your next upkeep, even once there are
/// none left; without counters it's sacrificed at your upkeep.
#[test]
fn soul_echo_turns_damage_into_lost_counters_if_the_opponent_says_so() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .life(P0, 1)
        .battlefield(P0, &[SOUL_ECHO])
        .counters(P0, &SOUL_ECHO, CounterKind::Named("echo".into()), 3)
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let echo = s.find_on_battlefield(P0, &SOUL_ECHO).unwrap();
    let left = |s: &GameState| {
        s.object(echo).map(|o| {
            o.counters
                .get(&CounterKind::Named("echo".into()))
                .copied()
                .unwrap_or(0)
        })
    };
    let shock = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let land = s
            .permanents_controlled_by(P1)
            .into_iter()
            .find(|id| !s.object(*id).unwrap().tapped)
            .unwrap();
        resolve_top(&cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::tap(&[land]),
        ))
    };
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let yes = option(&s, P1, 1);
    let s1 = shock(&yes);
    assert_eq!((s1.player(P0).life, left(&s1)), (1, Some(1)));
    let s2 = shock(&s1);
    assert_eq!((s2.player(P0).life, left(&s2)), (1, Some(0)));
    let s3 = shock(&s2);
    assert_eq!(s3.player(P0).life, 1, "still replaced with none left");
    let no = shock(&option(&s, P1, 0));
    assert_eq!((no.player(P0).life, left(&no)), (-1, Some(3)));
    assert!(!no.is_finished());
    // Next upkeep, with no counters: sacrificed, and the effect has ended.
    let s = to_upkeep_target(&s3);
    let s = resolve_top(&s);
    assert_eq!(left(&s), None);
}

/// P0's next upkeep, the opponent chosen as its trigger's target.
fn to_upkeep_target(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    choose_targets(&s, P0, vec![Target::Player(P1)])
}

/// Mangara's Equity: chosen between black and red; each upkeep it's
/// sacrificed unless {1}{W} is paid; a creature of that color that damages
/// its controller, or a white creature of theirs, is dealt as much back.
#[test]
fn mangaras_equity_hits_back_creatures_of_the_chosen_color() {
    let s = pool_for(Scenario::new(), P0, "{1}{W}{W}")
        .hand(P0, &[MANGARAS_EQUITY])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MANGARAS_EQUITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 3);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::DeclareAttackers
    });
    let s = attack(&s, P1, &[giant], P0);
    let hit = resolve_stack(&advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    }));
    assert_eq!(hit.player(P0).life, 17);
    assert!(hit.object(giant).is_none(), "dealt 3 back");
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, lions, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.object(giant).is_none(), "2 from the Lions and 3 back");
}

/// Benevolent Unicorn: a spell's damage is 1 less to each it's dealt to; an
/// ability's isn't.
#[test]
fn benevolent_unicorn_softens_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BENEVOLENT_UNICORN, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, PYROCLASM])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bolt = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(bolt.player(P1).life, 18);
    let all = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert_eq!(all.object(giant).unwrap().damage, 1);
    assert!(all.find_on_battlefield(P0, &BENEVOLENT_UNICORN).is_some());
}

/// Shadowbane: the chosen source's next damage to you and your creatures is
/// prevented, and gives life if it's black.
#[test]
fn shadowbane_gains_life_from_a_black_source() {
    let go = |attacker: &OracleId| {
        let s = pool_for(Scenario::new(), P0, "{1}{W}")
            .hand(P0, &[SHADOWBANE])
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, std::slice::from_ref(attacker))
            .build();
        let it = s.find_on_battlefield(P1, attacker).unwrap();
        let s = act(&attack(&s, P1, &[it], P0), GameAction::pass(P1));
        let s = resolve_top(&cast(&s, P0, &SHADOWBANE, vec![], Payment::from_pool()));
        let s = choose(&s, P0, vec![it]);
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
            .player(P0)
            .life
    };
    assert_eq!(go(&HILL_GIANT), 20);
    assert_eq!(go(&SENGIR_VAMPIRE), 24);
}

/// Prismatic Circle: a spell of the chosen color is a source it can stop.
#[test]
fn prismatic_circle_stops_a_spell_of_its_color() {
    let s = pool_for(Scenario::new(), P0, "{2}{W}")
        .hand(P0, &[PRISMATIC_CIRCLE])
        .battlefield(P0, &[PLAINS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRISMATIC_CIRCLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 3);
    let circle = s.find_on_battlefield(P0, &PRISMATIC_CIRCLE).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast(
        &act(&s, GameAction::pass(P0)),
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, circle, "next time a source");
    let s = activate(&s, P0, circle, i, vec![], Payment::tap(&[plains])).unwrap();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bolt])
    } else {
        s
    };
    assert_eq!(resolve_top(&s).player(P0).life, 20);
}

/// Mangara's Blessing: discarded to an opponent's spell, it gives 2 life
/// and comes back at the next end step.
#[test]
fn mangaras_blessing_comes_back_from_a_discard() {
    let s = Scenario::new()
        .hand(P0, &[MIND_ROT])
        .mana(P0, ManaType::Black, 3)
        .hand(P1, &[MANGARAS_BLESSING, PLAINS, PLAINS])
        .build();
    let blessing = s.find_in_hand(P1, &MANGARAS_BLESSING).unwrap();
    let plains = s.find_in_hand(P1, &PLAINS).unwrap();
    let to = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &MIND_ROT, to, Payment::from_pool()));
    let s = resolve_stack(&choose(&s, P1, vec![blessing, plains]));
    assert_eq!((s.player(P1).life, s.player(P1).hand.len()), (22, 1));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &MANGARAS_BLESSING).is_some());
}

/// Wall of Resistance: grows for damage it was dealt, not for damage it
/// dealt.
#[test]
fn wall_of_resistance_grows_as_it_is_hurt() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_RESISTANCE])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_RESISTANCE).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let shock = vec![Target::Object(wall)];
    let s = resolve_top(&cast(&s, P1, &SHOCK, shock, Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.len() == 1);
    assert_eq!(resolve_top(&s).toughness(wall), Some(4));
}
