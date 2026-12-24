//! Behaviour tests for the red Teenage Mutant Ninja Turtles (TMT) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cool but Rude: "Whenever you attack, you may discard a card. If you do,
/// draw a card."
#[test]
fn cool_but_rude_loots_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[COOL_BUT_RUDE, BEAR_CUB])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&s, P0, vec![forest]);
    assert!(looted.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    assert!(kept.find_in_hand(P0, &MOUNTAIN).is_none());
}

/// Level 2 ({1}{R}): "Whenever you discard a card, this Class deals 2
/// damage to each opponent" (not at level 1).
#[test]
fn cool_but_rude_level_two_burns_on_each_discard() {
    for (level, damage) in [(None, 0), (Some(2), 2)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[COOL_BUT_RUDE, BEAR_CUB])
            .hand(P0, &[FOREST])
            .library(P0, &[MOUNTAIN])
            .step(Step::DeclareAttackers);
        if let Some(level) = level {
            sc = sc.class_level(P0, &COOL_BUT_RUDE, level);
        }
        let s = sc.build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&attack(&s, P0, &[bear], P1));
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let mut s = choose(&s, P0, vec![forest]);
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert_eq!(s.player(P1).life, 20 - damage);
    }
}

/// Level 3 ({1}{R}, from level 2): "When this Class becomes level 3,
/// search your library for a card, put it into your hand, shuffle, then
/// discard a card at random."
#[test]
fn cool_but_rude_level_three_tutors_then_discards_at_random() {
    let s = Scenario::new()
        .battlefield(P0, &[COOL_BUT_RUDE])
        .class_level(P0, &COOL_BUT_RUDE, 2)
        .library(P0, &[MOUNTAIN, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let class = s.find_on_battlefield(P0, &COOL_BUT_RUDE).unwrap();
    // Ability 3 is the level 3 bar (0: the attack trigger, 1: the level 2
    // bar, 2: its ability).
    let s = resolve_top(&activate(&s, P0, class, 3, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(class).unwrap().class_level, Some(3));
    let s = resolve_top(&s);
    let bear = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id.as_ref() == Some(&BEAR_CUB))
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    // The only card in hand is discarded (at random), which the level 2
    // ability sees: 2 damage to each opponent.
    assert!(s.player(P0).hand.is_empty());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Raphael, Most Attitude, Alliance: "Whenever another creature you
/// control enters, you may exile the top card of your library."
#[test]
fn raphael_may_exile_the_top_card_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPHAEL_MOST_ATTITUDE, FOREST])
        .hand(P0, &[LLANOWAR_ELVES])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LLANOWAR_ELVES,
        vec![],
        Payment::tap(&[forest]),
    ));
    let s = resolve_top(&s);

    let s = option(&s, P0, 1);

    let raphael = s.find_on_battlefield(P0, &RAPHAEL_MOST_ATTITUDE).unwrap();
    let bears = exiled(&s, &BEAR_CUB);
    assert!(s.object(raphael).unwrap().exiled_with.contains(&bears));
}

/// Raphael: "Whenever Raphael attacks, until end of turn, you may play a
/// card exiled with Raphael": one of them, chosen as it's played, even
/// after Raphael is gone.
#[test]
fn raphael_attacking_lets_you_play_one_card_exiled_with_him() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[RAPHAEL_MOST_ATTITUDE, FOREST, FOREST, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[LLANOWAR_ELVES, LLANOWAR_ELVES, LIGHTNING_BOLT])
        .library(P0, &[LIGHTNING_BOLT, GIANT_GROWTH, FOREST])
        .build();
    // Two Llanowar Elves enter: two cards are exiled with Raphael.
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let mut s = s;
    for forest in forests {
        s = resolve_top(&cast(
            &s,
            P0,
            &LLANOWAR_ELVES,
            vec![],
            Payment::tap(&[forest]),
        ));
        s = option(&resolve_top(&s), P0, 1);
    }
    assert_eq!(s.exile.len(), 2);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let raphael = s.find_on_battlefield(P0, &RAPHAEL_MOST_ATTITUDE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[raphael], P1));
    // Raphael dies; the permission lasts.
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let in_hand = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            in_hand,
            vec![Target::Object(raphael)],
            Payment::tap(&mountains[..1]),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &RAPHAEL_MOST_ATTITUDE).is_none());

    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[1..]),
        )
        .unwrap(),
    );

    assert_eq!(s.player(P1).life, 17);
    let growth = exiled(&s, &GIANT_GROWTH);
    assert!(
        cast_from(&s, P0, growth, vec![], Payment::default()).is_err(),
        "only one card"
    );
}

/// How many permanents named `name` `player` controls (tokens included).
fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Casts `card` from P0's hand for its sneak cost during the declare
/// blockers step, returning the unblocked `attacker`; `lands` pay.
fn sneak(
    s: &GameState,
    card: &OracleId,
    attacker: ObjectId,
    lands: &[ObjectId],
    targets: Vec<Target>,
) -> GameState {
    let payment = Payment {
        additional: vec![AdditionalCost::Return(attacker)],
        alternative: Some(AlternativeCost::Sneak),
        ..Payment::tap(lands)
    };
    cast(s, P0, card, targets, payment)
}

/// Attacks P1 with P0's `attackers` and moves on to the declare blockers
/// step, with no blocks declared.
fn attack_unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.pending.is_none()
    })
}

/// Bot Bashing Time: "deals 6 damage to target creature. If that creature
/// would die this turn, exile it instead."
#[test]
fn bot_bashing_time_exiles_the_creature_it_kills() {
    let s = Scenario::new()
        .hand(P0, &[BOT_BASHING_TIME])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOT_BASHING_TIME,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

/// Broadcast Takeover: "Gain control of all artifacts your opponents
/// control until end of turn. Untap them. They gain haste until end of
/// turn." A non-artifact stays.
#[test]
fn broadcast_takeover_borrows_every_opposing_artifact() {
    let s = Scenario::new()
        .hand(P0, &[BROADCAST_TAKEOVER])
        .battlefield_tapped(P1, &[RAVENOUS_ROBOTS, HARD_WON_JITTE])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let robots = s.find_on_battlefield(P1, &RAVENOUS_ROBOTS).unwrap();
    let jitte = s.find_on_battlefield(P1, &HARD_WON_JITTE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BROADCAST_TAKEOVER,
        vec![],
        Payment::from_pool(),
    ));
    for id in [robots, jitte] {
        assert_eq!(s.object(id).unwrap().controller, P0);
        assert!(!s.object(id).unwrap().tapped);
    }
    assert!(s.has_keyword(robots, Keyword::Haste));
    assert_eq!(s.object(bear).unwrap().controller, P1);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(
        s.object(robots).unwrap().controller,
        P1,
        "until end of turn"
    );
}

/// Casey Jones, Jury-Rig Justiciar: "Haste"; "When Casey Jones enters, look
/// at the top four cards of your library. You may reveal an artifact card
/// from among them and put it into your hand. Put the rest on the bottom."
#[test]
fn casey_jones_jury_rig_justiciar_finds_an_artifact() {
    for take in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[CASEY_JONES_JURY_RIG_JUSTICIAR])
            .library(P0, &[MOUNTAIN, HARD_WON_JITTE, FOREST, SWAMP, PLAINS])
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CASEY_JONES_JURY_RIG_JUSTICIAR,
            vec![],
            Payment::from_pool(),
        ));
        let casey = s
            .find_on_battlefield(P0, &CASEY_JONES_JURY_RIG_JUSTICIAR)
            .unwrap();
        assert!(s.has_keyword(casey, Keyword::Haste));
        let s = resolve_top(&s);
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a choice, got {:?}", s.pending);
        };
        let jitte = s.player(P0).library[1];
        assert_eq!(candidates, &vec![jitte], "only the artifact");
        let s = choose(&s, P0, if take { vec![jitte] } else { vec![] });
        assert_eq!(s.find_in_hand(P0, &HARD_WON_JITTE).is_some(), take);
        let top = s.player(P0).library[0];
        assert_eq!(
            s.object(top).unwrap().card.oracle_id.as_ref(),
            Some(&PLAINS),
            "the rest went to the bottom"
        );
    }
}

/// Casey Jones, Vigilante: "When Casey Jones enters, draw three cards. At
/// the beginning of your next upkeep, discard three cards at random" (not
/// the opponent's upkeep in between).
#[test]
fn casey_jones_vigilante_draws_three_then_discards_three_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[CASEY_JONES_VIGILANTE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CASEY_JONES_VIGILANTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).hand.len(), 3, "not on the opponent's upkeep");
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// General Traag, Heart of Stone: "Trample"; "When General Traag enters,
/// you may sacrifice another artifact. When you do, General Traag deals 4
/// damage to target creature."
#[test]
fn general_traag_sacrifices_an_artifact_to_deal_four() {
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[GENERAL_TRAAG_HEART_OF_STONE])
            .battlefield(P0, &[HARD_WON_JITTE, MOUSER_FOUNDRY])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GENERAL_TRAAG_HEART_OF_STONE,
            vec![],
            Payment::from_pool(),
        ));
        let traag = s
            .find_on_battlefield(P0, &GENERAL_TRAAG_HEART_OF_STONE)
            .unwrap();
        assert!(s.has_keyword(traag, Keyword::Trample));
        let s = resolve_top(&s);
        let Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { candidates, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a sacrifice, got {:?}", s.pending);
        };
        assert!(!candidates.contains(&traag), "another artifact");
        let jitte = s.find_on_battlefield(P0, &HARD_WON_JITTE).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        if sacrifice {
            let s = choose(&s, P0, vec![jitte]);
            assert!(s.find_in_graveyard(P0, &HARD_WON_JITTE).is_some());
            let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
            assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
        } else {
            let s = choose(&s, P0, vec![]);
            assert!(s.find_on_battlefield(P0, &HARD_WON_JITTE).is_some());
            assert!(s.stack.is_empty() && s.pending.is_none());
        }
    }
}

/// Hard-Won Jitte: "Equipped creature has double strike"; "Equip {2}".
#[test]
fn hard_won_jitte_gives_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[HARD_WON_JITTE, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let jitte = s.find_on_battlefield(P0, &HARD_WON_JITTE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
    let equip = s
        .abilities_of(jitte)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jitte,
            equip,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 16);
}

/// Improvised Arsenal: "Equipped creature gets +1/+0 for each artifact you
/// control"; "{4}{R}: Create a token that's a copy of this Equipment."
#[test]
fn improvised_arsenal_counts_artifacts_and_copies_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HARD_WON_JITTE])
        .attached(P0, &IMPROVISED_ARSENAL, P0, &BEAR_CUB)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
    let arsenal = s.find_on_battlefield(P0, &IMPROVISED_ARSENAL).unwrap();
    let index = ability_index(&s, arsenal, "Create a token");
    let s = resolve_top(&activate(&s, P0, arsenal, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Improvised Arsenal"), 2);
    assert_eq!(s.power(bear), Some(5), "the copy is one more artifact");
}

/// Jennika's Technique: "deals 2 damage to each creature", cast normally.
#[test]
fn jennikas_technique_damages_each_creature() {
    let s = Scenario::new()
        .hand(P0, &[JENNIKAS_TECHNIQUE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JENNIKAS_TECHNIQUE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Jennika's Technique: "Sneak {R}": cast for {R}, returning an unblocked
/// attacker, it still hits every creature.
#[test]
fn jennikas_technique_sneaks_for_one_red() {
    let s = Scenario::new()
        .hand(P0, &[JENNIKAS_TECHNIQUE])
        .battlefield(P0, &[SERRA_ANGEL, MOUNTAIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = attack_unblocked(&s, &[angel]);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&sneak(&s, &JENNIKAS_TECHNIQUE, angel, &[mountain], vec![]));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Manhole Missile: "deals 3 damage to target creature. You may put a card
/// from your hand on the bottom of your library. If you do, draw a card."
#[test]
fn manhole_missile_burns_and_may_cycle_a_card() {
    for put in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[MANHOLE_MISSILE, FOREST])
            .library(P0, &[MOUNTAIN])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MANHOLE_MISSILE,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = choose(&s, P0, if put { vec![forest] } else { vec![] });
        assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
        assert_eq!(s.find_in_hand(P0, &MOUNTAIN).is_some(), put);
        assert_eq!(s.find_in_hand(P0, &FOREST).is_some(), !put);
        assert_eq!(s.player(P0).library.len(), 1);
    }
}

/// Mouser Attack!: "Choose one — Create a 1/1 colorless Robot artifact
/// creature token; or target creature gets +3/+0 and gains first strike
/// until end of turn."
#[test]
fn mouser_attack_makes_a_robot_or_pumps() {
    let s = Scenario::new()
        .hand(P0, &[MOUSER_ATTACK])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let robot = resolve_top(&cast_mode(
        &s,
        P0,
        &MOUSER_ATTACK,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(count_named(&robot, P0, "Robot Token"), 1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pumped = resolve_top(&cast_mode(
        &s,
        P0,
        &MOUSER_ATTACK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(pumped.power(bear), Some(5));
    assert!(pumped.has_keyword(bear, Keyword::FirstStrike));
    assert_eq!(count_named(&pumped, P0, "Robot Token"), 0);
}

/// Mouser Foundry: "When this artifact enters or leaves the battlefield,
/// create a 1/1 colorless Robot artifact creature token"; "{4}{R},
/// Sacrifice this artifact: It deals 3 damage to target creature."
#[test]
fn mouser_foundry_makes_robots_coming_and_going() {
    let s = Scenario::new()
        .hand(P0, &[MOUSER_FOUNDRY])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MOUSER_FOUNDRY,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Robot Token"), 1);
    let foundry = s.find_on_battlefield(P0, &MOUSER_FOUNDRY).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, foundry, "It deals 3 damage");
    let s = activate(
        &s,
        P0,
        foundry,
        index,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(count_named(&s, P0, "Robot Token"), 2);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Mutant Town Musicians: "Trample"; Alliance: "+1/+0 until end of turn"
/// whenever another creature you control enters.
#[test]
fn mutant_town_musicians_pumps_on_alliance() {
    let s = Scenario::new()
        .battlefield(P0, &[MUTANT_TOWN_MUSICIANS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let musicians = s.find_on_battlefield(P0, &MUTANT_TOWN_MUSICIANS).unwrap();
    assert!(s.has_keyword(musicians, Keyword::Trample));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.power(musicians), Some(3));
    assert_eq!(s.toughness(musicians), Some(4));
}

/// Null Group Biological Assets: "During your turn, this creature has
/// first strike."
#[test]
fn null_group_has_first_strike_only_on_your_turn() {
    for (active, first_strike) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[NULL_GROUP_BIOLOGICAL_ASSETS])
            .active_player(active)
            .build();
        let id = s
            .find_on_battlefield(P0, &NULL_GROUP_BIOLOGICAL_ASSETS)
            .unwrap();
        assert_eq!(s.has_keyword(id, Keyword::FirstStrike), first_strike);
    }
}

/// Null Group Biological Assets: "Whenever this creature attacks, you may
/// discard a card. If you do, draw a card."
#[test]
fn null_group_loots_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[NULL_GROUP_BIOLOGICAL_ASSETS])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN])
        .step(Step::DeclareAttackers)
        .build();
    let id = s
        .find_on_battlefield(P0, &NULL_GROUP_BIOLOGICAL_ASSETS)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[id], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&s, P0, vec![forest]);
    assert!(looted.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    assert!(kept.find_in_hand(P0, &MOUNTAIN).is_none());
}

/// Old Hob, Alleycat Blues: "At the beginning of combat on your turn,
/// create a 2/2 red Mutant creature token. It gains haste until end of
/// turn. Destroy it at the beginning of the next end step."
#[test]
fn old_hob_makes_a_hasty_mutant_that_is_destroyed_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[OLD_HOB_ALLEYCAT_BLUES])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let mutant = s.find_on_battlefield_named(P0, "Mutant Token").unwrap();
    assert!(s.has_keyword(mutant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Mutant Token").is_none());
}

/// Old Hob: "{1}{W}: Target attacking creature token gains indestructible
/// until end of turn", which outlasts the end step's destroy.
#[test]
fn old_hob_keeps_an_attacking_token_alive() {
    let s = Scenario::new()
        .battlefield(P0, &[OLD_HOB_ALLEYCAT_BLUES, PLAINS, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mutant = s.find_on_battlefield_named(P0, "Mutant Token").unwrap();
    let hob = s.find_on_battlefield(P0, &OLD_HOB_ALLEYCAT_BLUES).unwrap();
    let s = attack(&s, P0, &[mutant], P1);
    let index = ability_index(&s, hob, "gains indestructible");
    let lands = [
        s.find_on_battlefield(P0, &PLAINS).unwrap(),
        s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
    ];
    assert!(
        activate(
            &s,
            P0,
            hob,
            index,
            vec![Target::Object(hob)],
            Payment::tap(&lands)
        )
        .is_err(),
        "not a token"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hob,
            index,
            vec![Target::Object(mutant)],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(mutant, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Mutant Token").is_some());
}

/// Purple Dragon Punks: "{T}: Add {R}. Spend this mana only to cast an
/// artifact spell or to activate an ability."
#[test]
fn purple_dragon_punks_mana_only_for_artifacts_and_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[PURPLE_DRAGON_PUNKS])
        .hand(P0, &[MOUSER_FOUNDRY, RAPHAEL_TOUGH_TURTLE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let punks = s.find_on_battlefield(P0, &PURPLE_DRAGON_PUNKS).unwrap();
    let s = activate(&s, P0, punks, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(
        try_cast(&s, P0, &RAPHAEL_TOUGH_TURTLE, vec![], Payment::from_pool()).is_err(),
        "not an artifact spell"
    );
    let s = cast(&s, P0, &MOUSER_FOUNDRY, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Raphael, Ninja Destroyer: "Raphael must be blocked if able."
#[test]
fn raphael_ninja_destroyer_must_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPHAEL_NINJA_DESTROYER])
        .battlefield(P1, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let raphael = s.find_on_battlefield(P0, &RAPHAEL_NINJA_DESTROYER).unwrap();
    let s = attack(&s, P0, &[raphael], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "must be blocked"
    );
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    block(&s, P1, bear, raphael);
}

/// Raphael, Ninja Destroyer, Enrage: "Whenever Raphael is dealt damage, add
/// that much {R}. Until end of turn, you don't lose this mana."
#[test]
fn raphael_ninja_destroyer_turns_damage_into_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPHAEL_NINJA_DESTROYER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .build();
    let raphael = s.find_on_battlefield(P0, &RAPHAEL_NINJA_DESTROYER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(raphael)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3, "kept");
}

/// Raphael, the Nightwatcher: "Attacking creatures you control have double
/// strike."
#[test]
fn raphael_the_nightwatcher_gives_attackers_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPHAEL_THE_NIGHTWATCHER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let raphael = s
        .find_on_battlefield(P0, &RAPHAEL_THE_NIGHTWATCHER)
        .unwrap();
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    assert!(
        !s.has_keyword(raphael, Keyword::DoubleStrike),
        "not attacking"
    );
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(!s.has_keyword(lions, Keyword::DoubleStrike));
}

/// Raphael, the Nightwatcher: "Sneak {1}{R}{R}": he enters tapped and
/// attacking, and has double strike himself.
#[test]
fn raphael_the_nightwatcher_sneaks_in_attacking() {
    let s = Scenario::new()
        .hand(P0, &[RAPHAEL_THE_NIGHTWATCHER])
        .battlefield(P0, &[SAVANNAH_LIONS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&sneak(
        &s,
        &RAPHAEL_THE_NIGHTWATCHER,
        lions,
        &mountains,
        vec![],
    ));
    let raphael = s
        .find_on_battlefield(P0, &RAPHAEL_THE_NIGHTWATCHER)
        .unwrap();
    assert!(s.object(raphael).unwrap().tapped);
    assert!(s.object(raphael).unwrap().is_attacking());
    assert!(s.has_keyword(raphael, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 16);
}

/// Raphael, Tough Turtle, Alliance: "Whenever another creature you control
/// enters, Raphael deals 1 damage to target opponent."
#[test]
fn raphael_tough_turtle_pings_on_alliance() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPHAEL_TOUGH_TURTLE])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}

/// Raphael's Technique: "Each player may discard their hand and draw seven
/// cards": P0 does, P1 declines.
#[test]
fn raphaels_technique_offers_each_player_a_new_hand() {
    let s = Scenario::new()
        .hand(P0, &[RAPHAELS_TECHNIQUE, FOREST, MOUNTAIN])
        .hand(P1, &[PLAINS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAPHAELS_TECHNIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P1, &PLAINS).is_some());
}

/// Raphael's Technique: "Sneak {2}{R}".
#[test]
fn raphaels_technique_sneaks_for_three() {
    let s = Scenario::new()
        .hand(P0, &[RAPHAELS_TECHNIQUE])
        .battlefield(P0, &[SAVANNAH_LIONS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&sneak(&s, &RAPHAELS_TECHNIQUE, lions, &mountains, vec![]));
    let s = option(&option(&s, P0, 1), P1, 0);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

/// Ravenous Robots: "Whenever you cast an artifact spell, create a 1/1
/// colorless Robot artifact creature token" (not for other spells).
#[test]
fn ravenous_robots_makes_a_robot_per_artifact_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_ROBOTS])
        .hand(P0, &[HARD_WON_JITTE, RAPHAEL_TOUGH_TURTLE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P0, &RAPHAEL_TOUGH_TURTLE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a creature spell");
    let s = resolve_top(&s);
    let s = cast(&s, P0, &HARD_WON_JITTE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    // Resolve everything (the Robot entering triggers Raphael's alliance,
    // which targets P1).
    let mut s = resolve_top(&s);
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(count_named(&s, P0, "Robot Token"), 1);
    assert!(s.find_on_battlefield(P0, &HARD_WON_JITTE).is_some());
}

/// Ravenous Robots: "{R}, {T}: Creature tokens you control gain haste
/// until end of turn."
#[test]
fn ravenous_robots_hastes_creature_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_ROBOTS])
        .hand(P0, &[MOUSER_ATTACK])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    // Mouser Attack! is an instant, not an artifact: one Robot.
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MOUSER_ATTACK,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let robot = s.find_on_battlefield_named(P0, "Robot Token").unwrap();
    let robots = s.find_on_battlefield(P0, &RAVENOUS_ROBOTS).unwrap();
    assert!(!s.has_keyword(robot, Keyword::Haste));
    let index = ability_index(&s, robots, "gain haste");
    let s = resolve_top(&activate(&s, P0, robots, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(robot, Keyword::Haste));
    assert!(!s.has_keyword(robots, Keyword::Haste), "not a token");
}

/// Rock Soldiers: "When this creature enters, destroy up to one target
/// noncreature artifact."
#[test]
fn rock_soldiers_destroys_up_to_one_noncreature_artifact() {
    let s = Scenario::new()
        .hand(P0, &[ROCK_SOLDIERS])
        .battlefield(P1, &[HARD_WON_JITTE, RAVENOUS_ROBOTS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ROCK_SOLDIERS, vec![], Payment::from_pool()));
    let jitte = s.find_on_battlefield(P1, &HARD_WON_JITTE).unwrap();
    let robots = s.find_on_battlefield(P1, &RAVENOUS_ROBOTS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(robots)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an artifact creature isn't a noncreature artifact"
    );
    let none = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.find_on_battlefield(P1, &HARD_WON_JITTE).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(jitte)]));
    assert!(s.find_in_graveyard(P1, &HARD_WON_JITTE).is_some());
}

/// Slash, Reptile Rampager, Alliance: "deals 2 damage to each opponent";
/// "Whenever Slash attacks, create a 2/2 red Mutant creature token."
#[test]
fn slash_burns_on_alliance_and_makes_mutants_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[SLASH_REPTILE_RAMPAGER])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 18);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let slash = s.find_on_battlefield(P0, &SLASH_REPTILE_RAMPAGER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[slash], P1));
    let mutant = s.find_on_battlefield_named(P0, "Mutant Token").unwrap();
    assert!(!s.object(mutant).unwrap().is_attacking());
    // The Mutant entering is another creature: alliance again.
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Spicy Oatmeal Pizza: "When this artifact enters, it deals 4 damage to
/// any target and 3 damage to you"; "{2}, {T}, Sacrifice this artifact: You
/// gain 3 life."
#[test]
fn spicy_oatmeal_pizza_burns_both_then_feeds() {
    let s = Scenario::new()
        .hand(P0, &[SPICY_OATMEAL_PIZZA])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPICY_OATMEAL_PIZZA,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 17);
    let pizza = s.find_on_battlefield(P0, &SPICY_OATMEAL_PIZZA).unwrap();
    let index = ability_index(&s, pizza, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, pizza, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P0, &SPICY_OATMEAL_PIZZA).is_some());
}

/// Wingnut, Bat on the Belfry, Alliance: "gains your choice of flying,
/// menace, or haste until end of turn."
#[test]
fn wingnut_gains_the_chosen_keyword_on_alliance() {
    for (choice, keyword) in [
        (0, Keyword::Flying),
        (1, Keyword::Menace),
        (2, Keyword::Haste),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[WINGNUT_BAT_ON_THE_BELFRY])
            .hand(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &BEAR_CUB,
            vec![],
            Payment::from_pool(),
        )));
        let s = option(&s, P0, choice);
        let wingnut = s
            .find_on_battlefield(P0, &WINGNUT_BAT_ON_THE_BELFRY)
            .unwrap();
        for k in [Keyword::Flying, Keyword::Menace, Keyword::Haste] {
            assert_eq!(s.has_keyword(wingnut, k), k == keyword);
        }
    }
}

/// Wingnut: "Whenever Wingnut attacks, each other attacking creature gets
/// +1/+0 until end of turn."
#[test]
fn wingnut_pumps_the_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[WINGNUT_BAT_ON_THE_BELFRY, BEAR_CUB, SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let wingnut = s
        .find_on_battlefield(P0, &WINGNUT_BAT_ON_THE_BELFRY)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[wingnut, bear], P1));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(wingnut), Some(1));
    assert_eq!(s.power(lions), Some(2), "not attacking");
}

/// Zog, Triceraton Castaway: "Reach, trample"; "When Zog enters, target
/// creature can't block this turn."
#[test]
fn zog_stops_a_blocker() {
    let s = Scenario::new()
        .hand(P0, &[ZOG_TRICERATON_CASTAWAY])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZOG_TRICERATON_CASTAWAY,
        vec![],
        Payment::from_pool(),
    ));
    let zog = s.find_on_battlefield(P0, &ZOG_TRICERATON_CASTAWAY).unwrap();
    assert!(s.has_keyword(zog, Keyword::Reach));
    assert!(s.has_keyword(zog, Keyword::Trample));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attacker = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(bear).is_err(), "can't block this turn");
    assert!(blocks(lions).is_ok());
}

/// Zog: "Mountaincycling {2}".
#[test]
fn zog_mountaincycles() {
    let s = Scenario::new()
        .hand(P0, &[ZOG_TRICERATON_CASTAWAY])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let zog = s.find_in_hand(P0, &ZOG_TRICERATON_CASTAWAY).unwrap();
    let index = s
        .abilities_of(zog)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, zog, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ZOG_TRICERATON_CASTAWAY).is_some());
    let mountain = s.player(P0).library[1];
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Rule 101.4: each player decides, the active player first, before anyone
/// discards, on either player's turn.
#[test]
fn raphaels_technique_is_decided_before_any_discard() {
    for active in [P0, P1] {
        let other = if active == P0 { P1 } else { P0 };
        let s = Scenario::new()
            .active_player(active)
            .hand(P0, &[RAPHAELS_TECHNIQUE, FOREST, MOUNTAIN])
            .hand(P1, &[PLAINS, PLAINS])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .mana(P0, ManaType::Red, 6)
            .build();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let s = play(&s, P0, &RAPHAELS_TECHNIQUE, vec![]);
        let s = option(&s, active, 1);
        assert_eq!(s.player(active).hand.len(), 2);
        let both = option(&s, other, 1);
        assert_eq!(both.player(P0).hand.len(), 7);
        assert_eq!(both.player(P1).hand.len(), 7);
        let one = option(&s, other, 0);
        assert_eq!(one.player(active).hand.len(), 7);
        assert_eq!(one.player(other).hand.len(), 2);
    }
}
