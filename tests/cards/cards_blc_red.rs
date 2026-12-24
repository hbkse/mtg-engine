//! Behaviour tests for the red Bloomburrow Commander (BLC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The permanents with this name the player controls.
fn all_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn treasure() -> CardDefinition {
    cards::token(&cards::token_ids::TREASURE).unwrap()
}

fn with_offspring() -> Payment {
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    paid
}

/// A test sorcery of this cost that does nothing.
fn blank(cost: &str) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-blc-blank"), "Test Blank", cost)
        .spell(vec![], Effect::gain_life(0))
}

fn blank_id() -> OracleId {
    OracleId::new("test-blc-blank")
}

/// Agate Instigator: "Whenever another creature you control enters, this
/// creature deals 1 damage to each opponent." Its 1/1 offspring sets it off;
/// it doesn't set itself off.
#[test]
fn agate_instigator_pings_as_its_offspring_enters() {
    let s = Scenario::new()
        .hand(P0, &[AGATE_INSTIGATOR, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &AGATE_INSTIGATOR, vec![], with_offspring()));
    assert_eq!(s.player(P1).life, 19);
    let both = all_named(&s, P0, "Agate Instigator");
    assert_eq!(both.len(), 2);
    assert_eq!(both.iter().filter(|id| pt(&s, **id) == (1, 1)).count(), 1);
    // Both see the Cub.
    let s = resolve_stack(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn agate_instigator_ignores_opposing_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[AGATE_INSTIGATOR])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Alchemist's Talent: "When this Class enters, create two tapped Treasure
/// tokens."
#[test]
fn alchemists_talent_enters_with_two_tapped_treasures() {
    let (s, _) = cast_creature(&ALCHEMISTS_TALENT, "{3}{R}");
    let treasures = all_named(&s, P0, "Treasure Token");
    assert_eq!(treasures.len(), 2);
    assert!(treasures.iter().all(|t| s.object(*t).unwrap().tapped));
}

/// "{1}{R}: Level 2. Treasures you control have '{T}, Sacrifice this
/// artifact: Add two mana of any one color.'" Level 3 comes only after it.
#[test]
fn alchemists_talent_level_two_doubles_your_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[ALCHEMISTS_TALENT])
        .permanent(P0, treasure())
        .permanent(P1, treasure())
        .mana(P0, ManaType::Red, 7)
        .build();
    assert!(use_ability(&s, P0, &ALCHEMISTS_TALENT, "Level 3", vec![]).is_err());
    let token = all_named(&s, P0, "Treasure Token")[0];
    assert_eq!(s.abilities_of(token).len(), 1);
    let s = resolve_top(&use_ability(&s, P0, &ALCHEMISTS_TALENT, "Level 2", vec![]).unwrap());
    assert!(use_ability(&s, P0, &ALCHEMISTS_TALENT, "Level 2", vec![]).is_err());
    assert_eq!(s.abilities_of(token).len(), 2);
    let theirs = all_named(&s, P1, "Treasure Token")[0];
    assert_eq!(s.abilities_of(theirs).len(), 1);
    let s = activate_for_mana(&s, P0, token, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
    assert!(all_named(&s, P0, "Treasure Token").is_empty());
    let s = resolve_top(&use_ability(&s, P0, &ALCHEMISTS_TALENT, "Level 3", vec![]).unwrap());
    assert!(use_ability(&s, P0, &ALCHEMISTS_TALENT, "Level 3", vec![]).is_err());
}

/// Level 3: "Whenever you cast a spell, if mana from a Treasure was spent to
/// cast it, this Class deals damage equal to that spell's mana value to each
/// opponent." X counts as chosen.
#[test]
fn alchemists_talent_level_three_burns_for_the_spells_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[ALCHEMISTS_TALENT])
        .class_level(P0, &ALCHEMISTS_TALENT, 3)
        .permanent(P0, treasure())
        .card_in_hand(P0, blank("{X}{1}"))
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let token = all_named(&s, P0, "Treasure Token")[0];
    let plain = cast_x(&s, P0, &blank_id(), vec![], 5, Payment::from_pool());
    assert_eq!(plain.stack.len(), 1, "no Treasure mana spent");
    let s = activate_for_mana(&s, P0, token, 1, Payment::default(), ManaType::Red).unwrap();
    let s = cast_x(&s, P0, &blank_id(), vec![], 7, Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_top(&s).player(P1).life, 12);
}

/// Calamity of Cinders: "Convoke. Calamity of Cinders deals 6 damage to each
/// untapped creature": the creatures tapped to convoke it are spared.
#[test]
fn calamity_of_cinders_spares_tapped_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CALAMITY_OF_CINDERS])
        .battlefield(P0, &[GRAY_OGRE, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let ogre = bf(&s, P0, &GRAY_OGRE);
    let convoking = Payment {
        additional: vec![AdditionalCost::Convoke(vec![ogre])],
        ..Payment::from_pool()
    };
    let s = play_paying(&s, &CALAMITY_OF_CINDERS, convoking);
    assert!(s.find_on_battlefield(P0, &GRAY_OGRE).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().damage, 0);
}

fn play_paying(s: &GameState, card: &OracleId, payment: Payment) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], payment))
}

fn goblin() -> CardDefinition {
    CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1)
}

/// Echoing Assault: "Creature tokens you control have menace. Whenever you
/// attack a player, choose target nontoken creature that's attacking that
/// player. Create a token that's a copy of that creature, except it's 1/1.
/// The token enters tapped and attacking that player. Sacrifice it at the
/// beginning of the next end step."
#[test]
fn echoing_assault_copies_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ECHOING_ASSAULT, HILL_GIANT, BEAR_CUB])
        .permanent(P0, goblin())
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let cub = bf(&s, P0, &BEAR_CUB);
    let token = all_named(&s, P0, "Goblin Token")[0];
    assert!(s.has_keyword(token, Keyword::Menace));
    assert!(!s.has_keyword(giant, Keyword::Menace));
    let s = attack(&s, P0, &[giant, token], P1);
    for bad in [cub, token] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let copy = all_named(&s, P0, "Hill Giant")
        .into_iter()
        .find(|id| *id != giant)
        .unwrap();
    assert_eq!(pt(&s, copy), (1, 1));
    assert!(s.object(copy).unwrap().tapped);
    assert!(s.has_keyword(copy, Keyword::Menace));
    assert!(s.stack.is_empty(), "it never attacked, so nothing triggers");
    let hit = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(hit.player(P1).life, 20 - 3 - 1 - 1);
    let end = through_end_step(&hit);
    assert_eq!(all_named(&end, P0, "Hill Giant"), vec![giant]);
}

/// Attacking only a planeswalker isn't attacking a player (508.3e).
#[test]
fn echoing_assault_needs_a_player_attacked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ECHOING_ASSAULT, HILL_GIANT])
        .permanent(P1, test_jace())
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let jace = all_named(&s, P1, "Test Jace")[0];
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: giant,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Prosperous Bandit: "Whenever this creature deals combat damage to a
/// player, create that many tapped Treasure tokens."
#[test]
fn prosperous_bandit_steals_tapped_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[PROSPEROUS_BANDIT])
        .counters(P0, &PROSPEROUS_BANDIT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bandit = bf(&s, P0, &PROSPEROUS_BANDIT);
    assert!(s.has_keyword(bandit, Keyword::FirstStrike));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bandit], P1);
    let s = resolve_top(&advance_until(&s, |s| {
        s.player(P1).life == 17 && !s.stack.is_empty()
    }));
    let treasures = all_named(&s, P0, "Treasure Token");
    assert_eq!(treasures.len(), 3);
    assert!(treasures.iter().all(|t| s.object(*t).unwrap().tapped));
}

/// "Offspring {1}".
#[test]
fn prosperous_bandit_has_an_offspring() {
    let s = Scenario::new()
        .hand(P0, &[PROSPEROUS_BANDIT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &PROSPEROUS_BANDIT, vec![], with_offspring()));
    let both = all_named(&s, P0, "Prosperous Bandit");
    assert_eq!(both.len(), 2);
    assert_eq!(both.iter().filter(|id| pt(&s, **id) == (1, 1)).count(), 1);
}

/// Pyreswipe Hawk: "Whenever this creature attacks, it gets +X/+0 until end
/// of turn, where X is the greatest mana value among artifacts you control."
#[test]
fn pyreswipe_hawk_attacks_with_your_greatest_artifact() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PYRESWIPE_HAWK, MIND_STONE, SOL_RING])
        .battlefield(P1, &[HEDRON_ARCHIVE])
        .build();
    let hawk = bf(&s, P0, &PYRESWIPE_HAWK);
    let s = resolve_top(&attack(&s, P0, &[hawk], P1));
    assert_eq!(pt(&s, hawk), (6, 4));
}

fn hawk_expending_six() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[PYRESWIPE_HAWK])
        .battlefield(P1, &[HEDRON_ARCHIVE])
        .card_in_hand(P0, blank("{6}"))
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 9)
        .build();
    cast(&s, P0, &blank_id(), vec![], Payment::from_pool())
}

fn murder_the_hawk(s: &GameState) -> GameState {
    let hawk = bf(s, P0, &PYRESWIPE_HAWK);
    resolve_top(&cast(
        s,
        P0,
        &MURDER,
        vec![Target::Object(hawk)],
        Payment::from_pool(),
    ))
}

/// "Whenever you expend 6, gain control of up to one target artifact for as
/// long as you control this creature."
#[test]
fn pyreswipe_hawk_holds_an_artifact_while_you_control_it() {
    let s = hawk_expending_six();
    let archive = bf(&s, P1, &HEDRON_ARCHIVE);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &HEDRON_ARCHIVE).is_some());
    let s = choose_targets(&s, P0, vec![Target::Object(archive)]);
    let held = resolve_top(&s);
    assert_eq!(held.object(archive).unwrap().controller, P0);
    let freed = murder_the_hawk(&held);
    assert_eq!(freed.object(archive).unwrap().controller, P1);
    // Gone before the ability resolves: control doesn't change at all.
    let late = resolve_top(&murder_the_hawk(&s));
    assert_eq!(late.object(archive).unwrap().controller, P1);
}

#[test]
fn pyreswipe_hawk_needs_the_sixth_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[PYRESWIPE_HAWK])
        .card_in_hand(P0, blank("{5}"))
        .mana(P0, ManaType::Red, 9)
        .build();
    let s = cast(&s, P0, &blank_id(), vec![], Payment::from_pool());
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(plus_counters(&s, bf(&s, P0, &PYRESWIPE_HAWK)), 0);
}

/// Two tokens instead of one: both enter attacking that player, and both are
/// sacrificed.
#[test]
fn echoing_assault_doubled_attacks_twice() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ECHOING_ASSAULT, ANOINTED_PROCESSION, HILL_GIANT])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[giant], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(all_named(&s, P0, "Hill Giant").len(), 3);
    let hit = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(hit.player(P1).life, 20 - 3 - 1 - 1);
    let end = through_end_step(&hit);
    assert_eq!(all_named(&end, P0, "Hill Giant"), vec![giant]);
}

/// The spell countered in response still had its mana value and the Treasure
/// mana spent on it (608.2h).
#[test]
fn alchemists_talent_burns_for_a_countered_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ALCHEMISTS_TALENT])
        .class_level(P0, &ALCHEMISTS_TALENT, 3)
        .permanent(P0, treasure())
        .card_in_hand(P0, blank("{X}{1}"))
        .hand(P0, &[COUNTERSPELL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let token = all_named(&s, P0, "Treasure Token")[0];
    let s = activate_for_mana(&s, P0, token, 1, Payment::default(), ManaType::Red).unwrap();
    let s = cast_x(&s, P0, &blank_id(), vec![], 3, Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let spell = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Stack && o.card.name == blank("{1}").name)
        .unwrap()
        .id;
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = cast(
        &s,
        P0,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the trigger");
    assert_eq!(resolve_top(&s).player(P1).life, 16);
}
