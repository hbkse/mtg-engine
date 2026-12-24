//! Behaviour tests for the white Tarkir: Dragonstorm Commander (TDC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The permanents `player` controls with this name ("Goblin Token").
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// A free 1/1 creature spell, for casting several spells in one turn.
fn turtle() -> OracleId {
    OracleId::new("test-tdc-white-turtle")
}

fn test_turtle() -> CardDefinition {
    CardDefinition::creature(turtle(), "Test Turtle", "{0}", &["Turtle"], 1, 1)
}

fn rally(s: &GameState, heart: ObjectId) -> u32 {
    s.object(heart)
        .unwrap()
        .counter(&CounterKind::Named("rally".into()))
}

// ----- Ainok Strike Leader ----------------------------------------------------

/// Ainok Strike Leader: attacking with it, alone or not, makes one Goblin
/// that's tapped and attacking; attacking without it makes none (there's no
/// commander).
#[test]
fn ainok_strike_leader_makes_an_attacking_goblin_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AINOK_STRIKE_LEADER, GRIZZLY_BEARS])
        .build();
    let ainok = bf(&s, P0, &AINOK_STRIKE_LEADER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[ainok, bears], P1);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    let goblins = named(&s, P0, "Goblin Token");
    assert_eq!(goblins.len(), 1);
    assert!(s.object(goblins[0]).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15, "2 + 2 + 1");
}

/// Its last ability protects creature tokens only.
#[test]
fn ainok_strike_leader_makes_creature_tokens_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[AINOK_STRIKE_LEADER, GRIZZLY_BEARS])
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &AINOK_STRIKE_LEADER,
            "Sacrifice this creature",
            vec![],
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &AINOK_STRIKE_LEADER).is_some());
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 2);
    for soldier in &soldiers {
        assert!(s.has_keyword(*soldier, Keyword::Indestructible));
    }
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.has_keyword(soldiers[0], Keyword::Indestructible));
    let s = Scenario::new().unknown_library(P1, 3).add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(!s.has_keyword(soldiers[0], Keyword::Indestructible));
}

// ----- Aligned Heart ----------------------------------------------------------

fn second_spell_with_heart(counters: u32) -> GameState {
    let mut setup = Scenario::new()
        .battlefield(P0, &[ALIGNED_HEART])
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::White, 2);
    if counters > 0 {
        setup = setup.counters(
            P0,
            &ALIGNED_HEART,
            CounterKind::Named("rally".into()),
            counters,
        );
    }
    let s = cast(&setup.build(), P0, &turtle(), vec![], Payment::default());
    assert_eq!(s.stack.len(), 1, "not for the first spell");
    let s = cast(&resolve_top(&s), P0, &turtle(), vec![], Payment::default());
    assert_eq!(s.stack.len(), 2, "the second spell and its trigger");
    s
}

/// Aligned Heart: a rally counter, then a Monk for each one on it.
#[test]
fn aligned_heart_makes_a_monk_for_each_rally_counter() {
    for before in [0, 2] {
        let s = resolve_top(&second_spell_with_heart(before));
        assert_eq!(rally(&s, bf(&s, P0, &ALIGNED_HEART)), before + 1);
        assert_eq!(named(&s, P0, "Monk Token").len(), before as usize + 1);
        let s = cast(&resolve_top(&s), P0, &turtle(), vec![], Payment::default());
        assert_eq!(s.stack.len(), 1, "nor for the third");
    }
}

/// Destroyed in response, it gets no counter, and the Monks are counted from
/// the counters it had (rule 608.2h).
#[test]
fn aligned_heart_counts_its_last_counters_if_its_gone() {
    let s = second_spell_with_heart(2);
    let heart = bf(&s, P0, &ALIGNED_HEART);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &DISENCHANT, vec![obj(heart)]);
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Monk Token").len(), 2);
}

// ----- Protector of the Wastes ------------------------------------------------

/// Protector of the Wastes: up to two artifacts and/or enchantments, each
/// controlled by a different player.
#[test]
fn protector_of_the_wastes_exiles_one_of_each_players() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING, PROPAGANDA, GRIZZLY_BEARS])
        .hand(P0, &[PROTECTOR_OF_THE_WASTES])
        .build();
    let mine = bf(&s, P0, &SOL_RING);
    let theirs = bf(&s, P1, &SOL_RING);
    let propaganda = bf(&s, P1, &PROPAGANDA);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &PROTECTOR_OF_THE_WASTES, vec![]);
    let refused = |targets| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(vec![obj(theirs), obj(propaganda)]), "both P1's");
    assert!(refused(vec![obj(bears)]));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.exile.is_empty());
    let both = resolve_top(&choose_targets(&s, P0, vec![obj(mine), obj(propaganda)]));
    assert_eq!(both.exile.len(), 2);
    exiled(&both, &PROPAGANDA);
    assert!(both.object(theirs).is_some());
}

/// It triggers again as it becomes monstrous, and only once: a second
/// activation does nothing.
#[test]
fn protector_of_the_wastes_exiles_again_as_it_becomes_monstrous() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PROTECTOR_OF_THE_WASTES])
        .battlefield(P1, &[SOL_RING, PROPAGANDA])
        .build();
    let dragon = bf(&s, P0, &PROTECTOR_OF_THE_WASTES);
    let ring = bf(&s, P1, &SOL_RING);
    let s =
        resolve_top(&use_ability(&s, P0, &PROTECTOR_OF_THE_WASTES, "Monstrosity", vec![]).unwrap());
    assert!(is_monstrous(&s, dragon));
    assert_eq!(pt(&s, dragon), (8, 8));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(ring)]));
    exiled(&s, &SOL_RING);
    let s =
        resolve_top(&use_ability(&s, P0, &PROTECTOR_OF_THE_WASTES, "Monstrosity", vec![]).unwrap());
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(pt(&s, dragon), (8, 8));
}

// ----- Reunion of the House ---------------------------------------------------

/// Reunion of the House: total power 10 or less; it exiles itself, even with
/// no targets.
#[test]
fn reunion_of_the_house_returns_creatures_with_total_power_ten() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REUNION_OF_THE_HOUSE])
        .graveyard(
            P0,
            &[CRAW_WURM, HILL_GIANT, GRIZZLY_BEARS, MEMNITE, ORNITHOPTER],
        )
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let card = |id: &OracleId| obj(s.find_in_graveyard(P0, id).unwrap());
    let cast_with = |targets: Vec<Target>| {
        try_cast(&s, P0, &REUNION_OF_THE_HOUSE, targets, Payment::from_pool())
    };
    assert!(
        cast_with(vec![
            card(&CRAW_WURM),
            card(&HILL_GIANT),
            card(&GRIZZLY_BEARS)
        ])
        .is_err()
    );
    let theirs = obj(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap());
    assert!(cast_with(vec![theirs]).is_err());
    let ten = resolve_top(
        &cast_with(vec![
            card(&CRAW_WURM),
            card(&HILL_GIANT),
            card(&MEMNITE),
            card(&ORNITHOPTER),
        ])
        .unwrap(),
    );
    for returned in [CRAW_WURM, HILL_GIANT, MEMNITE, ORNITHOPTER] {
        assert!(ten.find_on_battlefield(P0, &returned).is_some());
    }
    exiled(&ten, &REUNION_OF_THE_HOUSE);
    let none = resolve_top(&cast_with(vec![]).unwrap());
    exiled(&none, &REUNION_OF_THE_HOUSE);
}

/// Ruling: if the targets' total power has become greater than 10, none of
/// it happens, and it's put into the graveyard. Tarmogoyf grows as an
/// instant joins the creature cards.
#[test]
fn reunion_of_the_house_does_nothing_if_the_powers_have_grown_past_ten() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[REUNION_OF_THE_HOUSE])
        .hand(P1, &[SHOCK])
        .graveyard(P0, &[TARMOGOYF, CRAW_WURM, HILL_GIANT])
        .build();
    let targets = [TARMOGOYF, CRAW_WURM, HILL_GIANT]
        .map(|c| obj(s.find_in_graveyard(P0, &c).unwrap()))
        .to_vec();
    let s = cast(&s, P0, &REUNION_OF_THE_HOUSE, targets, Payment::from_pool());
    // Unanswered, they're 1 + 6 + 3.
    let fine = resolve_top(&s);
    assert!(fine.find_on_battlefield(P0, &TARMOGOYF).is_some());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&play(&s, P1, &SHOCK, vec![Target::Player(P0)]));
    assert!(s.stack.is_empty());
    assert!(s.creatures_controlled_by(P0).is_empty());
    assert!(s.find_in_graveyard(P0, &REUNION_OF_THE_HOUSE).is_some());
    assert!(s.exile.is_empty());
}

// ----- Tempest Technique ------------------------------------------------------

/// Tempest Technique: storm copies become Aura tokens, each giving +1/+1 for
/// each enchantment you control, itself and its copies included.
#[test]
fn tempest_technique_storms_into_aura_tokens() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, PROPAGANDA])
        .card_in_hand(P0, test_turtle())
        .hand(P0, &[TEMPEST_TECHNIQUE])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &turtle(), vec![], Payment::default()));
    assert!(
        try_cast(
            &s,
            P0,
            &TEMPEST_TECHNIQUE,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = cast(
        &s,
        P0,
        &TEMPEST_TECHNIQUE,
        vec![obj(bears)],
        Payment::from_pool(),
    );
    // The storm trigger: one copy, for the Turtle.
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_stack(&s);
    let auras = s.find_all_on_battlefield(P0, &TEMPEST_TECHNIQUE);
    assert_eq!(auras.len(), 2);
    assert_eq!(
        auras
            .iter()
            .filter(|a| s.object(**a).unwrap().card.is_token)
            .count(),
        1
    );
    assert_eq!(pt(&s, bears), (6, 6), "two Auras, +2/+2 each");
}

// ----- Will of the Mardu ------------------------------------------------------

/// Will of the Mardu: a Warrior for each creature target player controls, or
/// damage for each creature you control; not both without a commander.
#[test]
fn will_of_the_mardu_counts_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, MEMNITE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, CRAW_WURM, SOL_RING])
        .hand(P0, &[WILL_OF_THE_MARDU])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let with_mode = |mode, target| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &WILL_OF_THE_MARDU,
            vec![target],
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let made = with_mode(0, Target::Player(P1));
    assert_eq!(named(&made, P0, "Warrior Token").len(), 3);
    let made = with_mode(0, Target::Player(P0));
    assert_eq!(named(&made, P0, "Warrior Token").len(), 2);
    let burned = with_mode(1, obj(bears));
    assert!(burned.object(bears).is_none(), "2 damage");
    let card = s.find_in_hand(P0, &WILL_OF_THE_MARDU).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1])
                .targets(vec![Target::Player(P1), obj(bears)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "no commander"
    );
}

/// Ironwill Forger: with your commander, a nonlegendary creature you
/// control has myriad this turn; without one, nothing triggers.
#[test]
fn ironwill_forger_gives_myriad_with_your_commander() {
    let start = |forger: CardDefinition| {
        let s = Scenario::new()
            .permanent(P0, forger)
            .battlefield(P0, &[SERRA_ANGEL, ISAMARU_HOUND_OF_KONDA])
            .build();
        advance_until(&s, |s| {
            s.pending.is_some() || !s.stack.is_empty() || s.turn.step == Step::DeclareAttackers
        })
    };
    let s = start(registry::card(&IRONWILL_FORGER).unwrap());
    assert!(s.stack.is_empty());
    assert!(matches!(s.pending, Some(Decision::DeclareAttackers { .. })));
    let s = start(with_commanders(&IRONWILL_FORGER));
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &ISAMARU_HOUND_OF_KONDA))],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    ability_index(&s, angel, "Myriad");
    let s = attack(&to_declare_attackers(&s), P0, &[angel], P1);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).battlefield.len(), 3);
}
