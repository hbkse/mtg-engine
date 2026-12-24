//! Behaviour tests for the multicolored Teenage Mutant Ninja Turtles (TMT)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Krang & Shredder: "Whenever Krang & Shredder enter or attack, each
/// opponent exiles cards from the top of their library until they exile a
/// nonland card"; "Disappear — At the beginning of your end step, if a
/// permanent left the battlefield under your control this turn, you may
/// cast a card exiled with Krang & Shredder without paying its mana cost."
#[test]
fn krang_and_shredder_cast_a_card_they_exiled_after_a_permanent_left() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[KRANG_SHREDDER, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .library(P1, &[FOREST, LIGHTNING_BOLT, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(&s, P0, &KRANG_SHREDDER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 1, "a Forest, then a Bolt");
    // Your own Bear leaves the battlefield this turn.
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    // The only nonland card exiled with them: cast it for free.
    let theirs = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.object(theirs).unwrap().owner, P1);
    let s = resolve_top(&cast_from(&s, P0, theirs, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
}

/// Raph & Mikey, Troublemakers: "Whenever Raph & Mikey attack, reveal cards
/// from the top of your library until you reveal a creature card. Put that
/// card onto the battlefield tapped and attacking and the rest on the
/// bottom of your library in a random order."
#[test]
fn raph_and_mikey_put_the_revealed_creature_in_tapped_and_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAPH_MIKEY_TROUBLEMAKERS])
        .library(P0, &[FOREST, SERRA_ANGEL, BEAR_CUB])
        .build();
    let raph = s
        .find_on_battlefield(P0, &RAPH_MIKEY_TROUBLEMAKERS)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[raph], P1));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let angel = s.object(angel).unwrap();
    assert!(angel.tapped);
    assert_eq!(angel.attacking, Some(AttackTarget::Player(P1)));
    let library = &s.player(P0).library;
    assert_eq!(s.object(library[0]).unwrap().card.name, "Bear Cub");
    assert_eq!(s.object(library[1]).unwrap().card.name, "Forest");
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A noncreature artifact card with no abilities.
fn test_trinket() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-trinket"), "Test Trinket", "{1}")
}

fn token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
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

/// Answers a trigger's target choice if one is asked, then resolves it.
fn target_and_resolve(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    };
    resolve_top(&s)
}

/// Passes until something goes on the stack or a decision is asked.
fn until_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| !s.stack.is_empty() || s.pending.is_some())
}

/// Baxter Stockman: "When Baxter Stockman enters, create a 1/1 colorless
/// Robot artifact creature token."
#[test]
fn baxter_stockman_makes_a_robot() {
    let s = Scenario::new()
        .hand(P0, &[BAXTER_STOCKMAN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BAXTER_STOCKMAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Robot Token"), 1);
}

/// Baxter Stockman: "At the beginning of combat on your turn, target
/// artifact creature you control gets +3/+0 and gains first strike and
/// vigilance until end of turn."
#[test]
fn baxter_stockman_powers_up_an_artifact_creature_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[BAXTER_STOCKMAN, BEAR_CUB])
        .permanent(P0, token(&cards::token_ids::ROBOT_1_1_COLORLESS_ARTIFACT))
        .build();
    let robot = s.find_on_battlefield_named(P0, "Robot Token").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = until_trigger(&s);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            assert!(
                apply(
                    &s,
                    GameAction::ChooseTargets {
                        player: P0,
                        targets: vec![Target::Object(bear)]
                    },
                    &ApplyFlags::NONE
                )
                .is_err(),
                "Bear Cub isn't an artifact"
            );
            choose_targets(&s, P0, vec![Target::Object(robot)])
        }
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!(s.power(robot), Some(4));
    assert!(s.has_keyword(robot, Keyword::FirstStrike));
    assert!(s.has_keyword(robot, Keyword::Vigilance));
    assert_eq!(s.power(bear), Some(2));
}

/// Bebop & Rocksteady: "Whenever Bebop & Rocksteady attack or block,
/// sacrifice a permanent unless you discard a card": discarding keeps
/// the permanents; declining costs one.
#[test]
fn bebop_and_rocksteady_attack_for_a_discard_or_a_sacrifice() {
    for discard in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[BEBOP_ROCKSTEADY, FOREST])
            .hand(P0, &[MOUNTAIN])
            .step(Step::DeclareAttackers)
            .build();
        let bebop = s.find_on_battlefield(P0, &BEBOP_ROCKSTEADY).unwrap();
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        let card = s.find_in_hand(P0, &MOUNTAIN).unwrap();
        let s = resolve_top(&attack(&s, P0, &[bebop], P1));
        let s = choose(&s, P0, if discard { vec![card] } else { vec![] });
        if discard {
            assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
            assert!(s.find_on_battlefield(P0, &FOREST).is_some());
        } else {
            let s = choose(&s, P0, vec![forest]);
            assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
            assert!(s.find_in_graveyard(P0, &FOREST).is_some());
            assert!(s.find_on_battlefield(P0, &BEBOP_ROCKSTEADY).is_some());
        }
    }
}

/// Bebop & Rocksteady blocking with no card in hand: the only permanent,
/// themselves, is sacrificed.
#[test]
fn bebop_and_rocksteady_block_with_an_empty_hand() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEBOP_ROCKSTEADY])
        .battlefield(P1, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let bebop = s.find_on_battlefield(P0, &BEBOP_ROCKSTEADY).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act_attack(&s, P1, bear);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, bebop, bear);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEBOP_ROCKSTEADY).is_none());
    assert!(s.find_in_graveyard(P0, &BEBOP_ROCKSTEADY).is_some());
}

fn act_attack(s: &GameState, player: PlayerId, attacker: ObjectId) -> GameState {
    let defender = if player == P0 { P1 } else { P0 };
    attack(s, player, &[attacker], defender)
}

/// Brilliance Unleashed, both modes: 5 damage to a creature and an
/// artifact creature card returned as itself.
#[test]
fn brilliance_unleashed_both_modes() {
    let s = Scenario::new()
        .hand(P0, &[BRILLIANCE_UNLEASHED])
        .graveyard(P0, &[MOUSER_MARK_III])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mouser = s.find_in_graveyard(P0, &MOUSER_MARK_III).unwrap();
    let card = s.find_in_hand(P0, &BRILLIANCE_UNLEASHED).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(angel), Target::Object(mouser)])
            .modes(vec![0, 1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let mouser = s.find_on_battlefield(P0, &MOUSER_MARK_III).unwrap();
    assert_eq!((s.power(mouser), s.toughness(mouser)), (Some(2), Some(3)));
    assert!(!s.has_keyword(mouser, Keyword::Flying));
}

/// Brilliance Unleashed, the second mode alone on a noncreature artifact:
/// "it's a 3/3 Robot artifact creature with flying".
#[test]
fn brilliance_unleashed_animates_a_noncreature_artifact() {
    let s = Scenario::new()
        .hand(P0, &[BRILLIANCE_UNLEASHED])
        .card_in_graveyard(P0, test_trinket())
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let trinket = s.find_in_graveyard_named(P0, "Test Trinket").unwrap();
    let card = s.find_in_hand(P0, &BRILLIANCE_UNLEASHED).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(trinket)])
            .modes(vec![1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let trinket = s.find_on_battlefield_named(P0, "Test Trinket").unwrap();
    let c = s.characteristics(trinket).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.types.contains(&CardType::Creature));
    assert_eq!(c.subtypes, vec!["Robot".to_string()]);
    assert_eq!((s.power(trinket), s.toughness(trinket)), (Some(3), Some(3)));
    assert!(s.has_keyword(trinket, Keyword::Flying));
}

/// Brilliance Unleashed, rule 205.1b: "it's a 3/3 Robot artifact
/// creature" keeps the returned card's other types: Darksteel Citadel
/// comes back still a land.
#[test]
fn brilliance_unleashed_keeps_an_artifact_lands_land_type() {
    let s = Scenario::new()
        .hand(P0, &[BRILLIANCE_UNLEASHED])
        .graveyard(P0, &[DARKSTEEL_CITADEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let citadel = s.find_in_graveyard(P0, &DARKSTEEL_CITADEL).unwrap();
    let card = s.find_in_hand(P0, &BRILLIANCE_UNLEASHED).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(citadel)])
            .modes(vec![1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let citadel = s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).unwrap();
    let c = s.characteristics(citadel).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Land), "still a land");
    assert!(c.has_subtype("Robot"));
    assert_eq!((s.power(citadel), s.toughness(citadel)), (Some(3), Some(3)));
}

/// Dark Leo & Shredder: attacking Ninjas have deathtouch; combat damage to
/// a player makes a Ninja, and with fewer than five Ninjas nothing more.
#[test]
fn dark_leo_and_shredder_make_a_ninja() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_LEO_SHREDDER])
        .permanent(P0, token(&cards::token_ids::NINJA_1_1_BLACK))
        .step(Step::DeclareAttackers)
        .build();
    let leo = s.find_on_battlefield(P0, &DARK_LEO_SHREDDER).unwrap();
    let ninja = s.find_on_battlefield_named(P0, "Ninja Token").unwrap();
    let s = attack_unblocked(&s, &[leo]);
    assert!(s.has_keyword(leo, Keyword::Deathtouch));
    assert!(!s.has_keyword(ninja, Keyword::Deathtouch), "not attacking");
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Ninja Token"), 2);
    assert_eq!(s.player(P1).life, 19);
}

/// Dark Leo & Shredder with five Ninjas after the new one: "that player
/// loses half their life, rounded up".
#[test]
fn dark_leo_and_shredder_halve_life_with_five_ninjas() {
    let ninja = || token(&cards::token_ids::NINJA_1_1_BLACK);
    let s = Scenario::new()
        .battlefield(P0, &[DARK_LEO_SHREDDER])
        .permanent(P0, ninja())
        .permanent(P0, ninja())
        .permanent(P0, ninja())
        .step(Step::DeclareAttackers)
        .build();
    let leo = s.find_on_battlefield(P0, &DARK_LEO_SHREDDER).unwrap();
    let s = attack_unblocked(&s, &[leo]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    // 20 - 1 combat damage = 19, then half of 19 rounded up (10).
    assert_eq!(s.player(P1).life, 9);
}

/// Dark Leo & Shredder: "Sneak {W}{B}".
#[test]
fn dark_leo_and_shredder_sneak_in() {
    let s = Scenario::new()
        .hand(P0, &[DARK_LEO_SHREDDER])
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS, SWAMP])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let lands = vec![
        s.find_on_battlefield(P0, &PLAINS).unwrap(),
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
    ];
    let s = resolve_top(&sneak(&s, &DARK_LEO_SHREDDER, lions, &lands, vec![]));
    let leo = s.find_on_battlefield(P0, &DARK_LEO_SHREDDER).unwrap();
    assert!(s.object(leo).unwrap().is_attacking());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Don & Leo, Problem Solvers: at your end step, exile up to one artifact
/// and up to one creature you control and return them (new objects, their
/// counters gone).
#[test]
fn don_and_leo_blink_an_artifact_and_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DON_LEO_PROBLEM_SOLVERS, BEAR_CUB])
        .permanent(P0, test_trinket())
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .step(Step::PostcombatMain)
        .build();
    assert!(s.has_keyword(
        s.find_on_battlefield(P0, &DON_LEO_PROBLEM_SOLVERS).unwrap(),
        Keyword::Vigilance
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let trinket = s.find_on_battlefield_named(P0, "Test Trinket").unwrap();
    let s = until_trigger(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(trinket), Target::Object(bear)]);
    let s = resolve_top(&s);
    let new_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(new_bear, bear);
    assert_eq!(plus_counters(&s, new_bear), 0);
    let new_trinket = s.find_on_battlefield_named(P0, "Test Trinket").unwrap();
    assert_ne!(new_trinket, trinket);
}

/// Don & Leo with both targets left unchosen: nothing moves.
#[test]
fn don_and_leo_may_choose_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[DON_LEO_PROBLEM_SOLVERS, BEAR_CUB])
        .step(Step::PostcombatMain)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = until_trigger(&s);
    let s = choose_targets(&s, P0, vec![Target::Unchosen, Target::Unchosen]);
    let s = resolve_top(&s);
    assert_eq!(s.find_on_battlefield(P0, &BEAR_CUB), Some(bear));
}

/// A {2}{R} instant: 1 damage to any target.
fn zap_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-zap"), "Test Zap", "{2}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}

/// Don & Raph, Hard Science: "Whenever Don & Raph attack, the next
/// noncreature spell you cast this turn has affinity for artifacts." The
/// affinity reduces that spell's total cost (611.2f, 601.2f, 702.41a): two
/// artifacts take {2} off {2}{R}; the spell after it has no affinity.
#[test]
fn don_and_raph_give_the_next_noncreature_spell_affinity() {
    let robot = || token(&cards::token_ids::ROBOT_1_1_COLORLESS_ARTIFACT);
    let s = Scenario::new()
        .battlefield(P0, &[DON_RAPH_HARD_SCIENCE])
        .permanent(P0, robot())
        .permanent(P0, robot())
        .card_in_hand(P0, zap_spell())
        .card_in_hand(P0, zap_spell())
        .mana(P0, ManaType::Red, 2)
        .step(Step::DeclareAttackers)
        .build();
    let don = s.find_on_battlefield(P0, &DON_RAPH_HARD_SCIENCE).unwrap();
    assert!(s.has_keyword(don, Keyword::Menace));
    let (zap, second) = (s.player(P0).hand[0], s.player(P0).hand[1]);
    let s = attack(&s, P0, &[don], P1);
    assert!(
        cast_from(&s, P0, zap, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "no affinity before the trigger resolves"
    );
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, zap, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1, "paid only {{R}}");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(
        cast_from(
            &s,
            P0,
            second,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "the second spell has no affinity"
    );
}

/// EPF Point Squad, Alliance: "put a +1/+1 counter on this creature."
#[test]
fn epf_point_squad_grows_on_alliance() {
    let s = Scenario::new()
        .battlefield(P0, &[EPF_POINT_SQUAD])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let squad = s.find_on_battlefield(P0, &EPF_POINT_SQUAD).unwrap();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, squad), 1);
}

/// Foot Elite: "Whenever this creature attacks, another target creature
/// you control gets +1/+0 and gains indestructible until end of turn."
#[test]
fn foot_elite_shields_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FOOT_ELITE, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let elite = s.find_on_battlefield(P0, &FOOT_ELITE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[elite], P1);
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(!s.has_keyword(elite, Keyword::Indestructible));
}

/// Foot Ninjas: "Sneak {3}{W/B}"; "When this creature enters, you gain 3
/// life."
#[test]
fn foot_ninjas_sneak_in_and_gain_life() {
    let s = Scenario::new()
        .hand(P0, &[FOOT_NINJAS])
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS, PLAINS, PLAINS, PLAINS])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&sneak(&s, &FOOT_NINJAS, lions, &plains, vec![]));
    let ninjas = s.find_on_battlefield(P0, &FOOT_NINJAS).unwrap();
    assert!(s.object(ninjas).unwrap().tapped);
    assert!(s.object(ninjas).unwrap().is_attacking());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Genghis Frog: "Whenever Genghis Frog or another Mutant you control
/// enters, create a Mutagen token" — not for a non-Mutant.
#[test]
fn genghis_frog_makes_mutagen_for_mutants() {
    let s = Scenario::new()
        .hand(P0, &[GENGHIS_FROG, ICE_CREAM_KITTY, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GENGHIS_FROG, vec![], Payment::from_pool()));
    assert!(s.has_keyword(
        s.find_on_battlefield(P0, &GENGHIS_FROG).unwrap(),
        Keyword::Trample
    ));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Mutagen Token"), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ICE_CREAM_KITTY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Mutagen Token"), 2);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(count_named(&s, P0, "Mutagen Token"), 2);
}

/// Go Ninja Go, both modes: blink your creature, then damage equal to the
/// greatest power among your creatures to an opponent's creature.
#[test]
fn go_ninja_go_both_modes() {
    let s = Scenario::new()
        .hand(P0, &[GO_NINJA_GO])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &GO_NINJA_GO).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear), Target::Object(theirs)])
            .modes(vec![0, 1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let new_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(new_bear, bear);
    assert_eq!(plus_counters(&s, new_bear), 0);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "4 damage");
}

/// Go Ninja Go, the damage mode alone: the greatest power is 2.
#[test]
fn go_ninja_go_damage_mode_alone() {
    let s = Scenario::new()
        .hand(P0, &[GO_NINJA_GO])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &GO_NINJA_GO).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(theirs)])
            .modes(vec![1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(theirs).unwrap().damage, 2);
}

/// Ice Cream Kitty: "{2}, Sacrifice another creature or token: Draw a
/// card" (a noncreature token counts, a land doesn't); "{2}, {T},
/// Sacrifice this creature: You gain 3 life."
#[test]
fn ice_cream_kitty_eats_creatures_and_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ICE_CREAM_KITTY, BEAR_CUB, FOREST])
        .permanent(P0, token(&cards::token_ids::FOOD))
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let kitty = s.find_on_battlefield(P0, &ICE_CREAM_KITTY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let draw = ability_index(&s, kitty, "Draw a card");
    let sac = |s: &GameState, what: ObjectId| {
        activate(
            s,
            P0,
            kitty,
            draw,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(what)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(sac(&s, forest).is_err(), "a land is neither");
    assert!(sac(&s, kitty).is_err(), "another");
    let s = resolve_top(&sac(&s, food).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&sac(&s, bear).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    let life = ability_index(&s, kitty, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, kitty, life, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &ICE_CREAM_KITTY).is_some());
}

/// Karai, Future of the Foot, not sneaked: the creature card returns to
/// your hand.
#[test]
fn karai_returns_a_creature_card_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[KARAI_FUTURE_OF_THE_FOOT])
        .graveyard(P0, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let karai = s
        .find_on_battlefield(P0, &KARAI_FUTURE_OF_THE_FOOT)
        .unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = attack_unblocked(&s, &[karai]);
    let s = until_trigger(&s);
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Karai sneaked in this turn: "instead return that card to the
/// battlefield."
#[test]
fn karai_sneaked_returns_it_to_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[KARAI_FUTURE_OF_THE_FOOT])
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS, PLAINS, SWAMP, SWAMP])
        .graveyard(P0, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let mut lands = s.find_all_on_battlefield(P0, &PLAINS);
    lands.extend(s.find_all_on_battlefield(P0, &SWAMP));
    let s = resolve_top(&sneak(&s, &KARAI_FUTURE_OF_THE_FOOT, lions, &lands, vec![]));
    let s = until_trigger(&s);
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 17);
}

/// Karai's Technique, both modes on two creatures, cast for its sneak cost.
#[test]
fn karais_technique_sneaked_with_both_modes() {
    let s = Scenario::new()
        .hand(P0, &[KARAIS_TECHNIQUE])
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB, PLAINS, SWAMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack_unblocked(&s, &[lions]);
    let lands = vec![
        s.find_on_battlefield(P0, &PLAINS).unwrap(),
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
    ];
    let card = s.find_in_hand(P0, &KARAIS_TECHNIQUE).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear), Target::Object(angel)])
            .modes(vec![0, 1])
            .payment(Payment {
                additional: vec![AdditionalCost::Return(lions)],
                alternative: Some(AlternativeCost::Sneak),
                ..Payment::tap(&lands)
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(1));
}

/// The Last Ronin, chapter I: "Destroy all creatures."
#[test]
fn the_last_ronin_chapter_one_destroys_all_creatures() {
    let s = Scenario::new()
        .hand(P0, &[THE_LAST_RONIN])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &THE_LAST_RONIN, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &THE_LAST_RONIN).is_some());
}

/// The Last Ronin, chapter II: "Mill four cards. When you do, return target
/// creature card from your graveyard to your hand."
#[test]
fn the_last_ronin_chapter_two_mills_and_returns_a_creature() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[THE_LAST_RONIN])
        .library(P0, &[FOREST, SERRA_ANGEL, FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = until_trigger(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = target_and_resolve(&s, vec![Target::Object(angel)]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// The Last Ronin, chapter II with an empty library: nothing is milled, so
/// there's no "when you do".
#[test]
fn the_last_ronin_chapter_two_without_a_mill_returns_nothing() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[THE_LAST_RONIN])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let s = until_trigger(&s);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// The Last Ronin, chapter III: "Whenever a creature you control attacks
/// alone this turn, put three +1/+1 counters on it. It gains trample,
/// lifelink, and indestructible until end of turn" — not when two attack.
#[test]
fn the_last_ronin_chapter_three_rewards_a_lone_attacker() {
    for alone in [true, false] {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Upkeep)
            .battlefield(P0, &[THE_LAST_RONIN, BEAR_CUB, SAVANNAH_LIONS])
            .counters(P0, &THE_LAST_RONIN, CounterKind::lore(), 1)
            .unknown_library(P0, 5)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let s = until_trigger(&s);
        let s = resolve_top(&s);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        assert!(
            s.find_on_battlefield(P0, &THE_LAST_RONIN).is_none(),
            "sacrificed after III"
        );
        let attackers = if alone { vec![bear] } else { vec![bear, lions] };
        let s = attack(&s, P0, &attackers, P1);
        if alone {
            let s = resolve_top(&s);
            assert_eq!(plus_counters(&s, bear), 3);
            for k in [Keyword::Trample, Keyword::Lifelink, Keyword::Indestructible] {
                assert!(s.has_keyword(bear, k));
            }
        } else {
            assert!(s.stack.is_empty());
            assert_eq!(plus_counters(&s, bear), 0);
        }
    }
}

/// Lessons from Life: "Draw three cards. You may put a land card from your
/// hand onto the battlefield tapped" — or not.
#[test]
fn lessons_from_life_draws_and_may_put_a_land() {
    for put in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[LESSONS_FROM_LIFE])
            .library(P0, &[FOREST, BEAR_CUB, SERRA_ANGEL])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LESSONS_FROM_LIFE,
            vec![],
            Payment::from_pool(),
        ));
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = choose(&s, P0, if put { vec![forest] } else { vec![] });
        if put {
            let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
            assert!(s.object(forest).unwrap().tapped);
            assert_eq!(s.player(P0).hand.len(), 2);
        } else {
            assert_eq!(s.player(P0).hand.len(), 3);
        }
    }
}

/// Mechanized Ninja Cavalry: "When this creature enters, create a 1/1
/// colorless Robot artifact creature token."
#[test]
fn mechanized_ninja_cavalry_makes_a_robot() {
    let s = Scenario::new()
        .hand(P0, &[MECHANIZED_NINJA_CAVALRY])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MECHANIZED_NINJA_CAVALRY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Robot Token"), 1);
}

/// Mikey & Don, Party Planners: a land played from the top of the library
/// gets no counter.
#[test]
fn mikey_and_don_play_a_land_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[MIKEY_DON_PARTY_PLANNERS])
        .library(P0, &[FOREST, BEAR_CUB])
        .build();
    let forest = s.player(P0).library[0];
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert_eq!(plus_counters(&s, forest), 0);
}

/// Mikey & Don: a Mutant creature spell cast from the top enters with an
/// additional +1/+1 counter; a non-Mutant/Ninja/Turtle can't be cast.
#[test]
fn mikey_and_don_cast_a_mutant_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[MIKEY_DON_PARTY_PLANNERS])
        .library(P0, &[GENGHIS_FROG, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let frog = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, frog, vec![], Payment::from_pool()).unwrap());
    let frog = s.find_on_battlefield(P0, &GENGHIS_FROG).unwrap();
    assert_eq!(plus_counters(&s, frog), 1);
    let s = Scenario::new()
        .battlefield(P0, &[MIKEY_DON_PARTY_PLANNERS])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.player(P0).library[0];
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
}

/// Mikey & Leo, Chaos & Order: "Whenever you put a counter on a creature
/// you control, draw a card. This ability triggers only once each turn."
#[test]
fn mikey_and_leo_draw_once_for_counters() {
    let mutagen = || token(&cards::token_ids::MUTAGEN);
    let s = Scenario::new()
        .battlefield(P0, &[MIKEY_LEO_CHAOS_ORDER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P0, mutagen())
        .permanent(P0, mutagen())
        .permanent(P0, mutagen())
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let use_mutagen = |s: &GameState, on: ObjectId| {
        let m = s.find_on_battlefield_named(P0, "Mutagen Token").unwrap();
        let s = activate(s, P0, m, 0, vec![Target::Object(on)], Payment::from_pool()).unwrap();
        let mut s = resolve_top(&s);
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    let s = use_mutagen(&s, angel);
    assert_eq!(s.player(P0).hand.len(), 0, "not a creature you control");
    let s = use_mutagen(&s, bear);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = use_mutagen(&s, bear);
    assert_eq!(s.player(P0).hand.len(), 1, "once each turn");
    assert_eq!(plus_counters(&s, bear), 2);
}

/// Mouser Mark III: "This creature can't attack unless you control another
/// artifact."
#[test]
fn mouser_mark_iii_needs_another_artifact_to_attack() {
    for with_robot in [false, true] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[MOUSER_MARK_III])
            .step(Step::DeclareAttackers);
        if with_robot {
            sc = sc.permanent(P0, token(&cards::token_ids::ROBOT_1_1_COLORLESS_ARTIFACT));
        }
        let s = sc.build();
        let mouser = s.find_on_battlefield(P0, &MOUSER_MARK_III).unwrap();
        let result = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: mouser,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(result.is_ok(), with_robot);
    }
}

/// The Neutrinos: flying; Alliance "The Neutrinos get +1/+0 until end of
/// turn."
#[test]
fn the_neutrinos_grow_on_alliance() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_NEUTRINOS])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let neutrinos = s.find_on_battlefield(P0, &THE_NEUTRINOS).unwrap();
    assert!(s.has_keyword(neutrinos, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(neutrinos), Some(3));
}

/// The Neutrinos: "Whenever The Neutrinos attack, exile up to one target
/// creature you own, then return it to the battlefield under your control
/// tapped and attacking."
#[test]
fn the_neutrinos_blink_a_creature_into_the_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_NEUTRINOS, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let neutrinos = s.find_on_battlefield(P0, &THE_NEUTRINOS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[neutrinos], P1);
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    let new_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(new_bear, bear);
    let o = s.object(new_bear).unwrap();
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
}

/// Nobody: "return up to one other target artifact you control to its
/// owner's hand. Scry 1."
#[test]
fn nobody_bounces_an_artifact_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[NOBODY])
        .permanent(P0, test_trinket())
        .library(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let trinket = s.find_on_battlefield_named(P0, "Test Trinket").unwrap();
    let s = resolve_top(&cast(&s, P0, &NOBODY, vec![], Payment::from_pool()));
    let s = target_and_resolve(&s, vec![Target::Object(trinket)]);
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand_named(P0, "Test Trinket").is_some());
    assert_eq!(
        s.object(s.player(P0).library[1]).unwrap().card.name,
        "Forest"
    );
}

/// North Wind Avatar: "When this creature enters, if you cast it, you may
/// put a card you own from outside the game into your hand."
#[test]
fn north_wind_avatar_wishes_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[NORTH_WIND_AVATAR])
        .sideboard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NORTH_WIND_AVATAR,
        vec![],
        Payment::from_pool(),
    ));
    let avatar = s.find_on_battlefield(P0, &NORTH_WIND_AVATAR).unwrap();
    assert!(s.has_keyword(avatar, Keyword::Flying));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// North Wind Avatar entering without being cast (blinked by Go Ninja Go):
/// no wish.
#[test]
fn north_wind_avatar_blinked_doesnt_wish() {
    let s = Scenario::new()
        .hand(P0, &[GO_NINJA_GO])
        .battlefield(P0, &[NORTH_WIND_AVATAR])
        .sideboard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let avatar = s.find_on_battlefield(P0, &NORTH_WIND_AVATAR).unwrap();
    let card = s.find_in_hand(P0, &GO_NINJA_GO).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(avatar)])
            .modes(vec![0])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &NORTH_WIND_AVATAR).is_some());
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

/// Pizza Face, Gastromancer: "When Pizza Face enters, create a Food
/// token"; "{10}, {T}, Sacrifice Pizza Face: You gain 15 life."
#[test]
fn pizza_face_makes_food_and_feasts() {
    let s = Scenario::new()
        .hand(P0, &[PIZZA_FACE_GASTROMANCER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIZZA_FACE_GASTROMANCER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);

    let s = Scenario::new()
        .battlefield(P0, &[PIZZA_FACE_GASTROMANCER])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let pizza = s.find_on_battlefield(P0, &PIZZA_FACE_GASTROMANCER).unwrap();
    let i = ability_index(&s, pizza, "gain 15 life");
    let s = resolve_top(&activate(&s, P0, pizza, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 35);
}

/// Pizza Face, Disappear: after a Food is eaten, three +1/+1 counters on a
/// noncreature artifact, which becomes a 0/0 Mutant creature; with nothing
/// leaving, no trigger.
#[test]
fn pizza_face_disappear_animates_an_artifact() {
    for eat in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[PIZZA_FACE_GASTROMANCER])
            .permanent(P0, token(&cards::token_ids::FOOD))
            .permanent(P0, test_trinket())
            .mana(P0, ManaType::Colorless, 2)
            .step(Step::PostcombatMain)
            .build();
        let trinket = s.find_on_battlefield_named(P0, "Test Trinket").unwrap();
        let s = if eat {
            let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
            resolve_top(&activate(&s, P0, food, 0, vec![], Payment::from_pool()).unwrap())
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End || !s.stack.is_empty() || s.pending.is_some()
        });
        if !eat {
            assert!(s.stack.is_empty() && s.pending.is_none());
            continue;
        }
        let s = target_and_resolve(&s, vec![Target::Object(trinket)]);
        let c = s.characteristics(trinket).unwrap();
        assert!(c.types.contains(&CardType::Creature));
        assert!(c.types.contains(&CardType::Artifact));
        assert!(c.subtypes.iter().any(|t| t == "Mutant"));
        assert_eq!((s.power(trinket), s.toughness(trinket)), (Some(3), Some(3)));
    }
}

/// Punk Frogs: "Ward {3}": an opponent's Bolt is countered unless they pay.
#[test]
fn punk_frogs_have_ward() {
    let s = Scenario::new()
        .battlefield(P1, &[PUNK_FROGS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let frogs = s.find_on_battlefield(P1, &PUNK_FROGS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(frogs)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = match s.pending {
        Some(Decision::EffectChoice { .. }) => pay(&s, P0, None),
        _ => s,
    };
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.object(frogs).unwrap().damage, 0);
}

/// P0's tokens named `name`.
fn tokens(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Putrid Pals: deathtouch; it enters with two +1/+1 counters only if a
/// permanent left the battlefield under your control this turn.
#[test]
fn putrid_pals_disappear_adds_counters() {
    let base = || {
        Scenario::new()
            .hand(P0, &[PUTRID_PALS, LIGHTNING_BOLT])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = resolve_top(&cast(
        &base(),
        P0,
        &PUTRID_PALS,
        vec![],
        Payment::from_pool(),
    ));
    let pals = s.find_on_battlefield(P0, &PUTRID_PALS).unwrap();
    assert!(s.has_keyword(pals, Keyword::Deathtouch));
    assert_eq!(
        s.object(pals)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );

    let s = base();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &PUTRID_PALS, vec![], Payment::from_pool()));
    let pals = s.find_on_battlefield(P0, &PUTRID_PALS).unwrap();
    assert_eq!(
        s.object(pals)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.power(pals), Some(5));
}

/// Raph & Leo: attacking in the first combat, they untap one or two
/// attackers and add a combat phase; attacking in that extra combat they
/// don't trigger.
#[test]
fn raph_and_leo_untap_attackers_and_fight_again() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPH_LEO_SIBLING_RIVALS, BEAR_CUB])
        .build();
    // The beginning of combat step must begin for this to be the first
    // combat phase.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let raph = s.find_on_battlefield(P0, &RAPH_LEO_SIBLING_RIVALS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[raph, cub], P1);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(raph), Target::Object(cub)],
    ));
    assert!(!s.object(raph).unwrap().tapped);
    assert!(!s.object(cub).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.number, 1, "a second combat this turn");
    assert_eq!(s.player(P1).life, 16);
    let s = attack(&s, P0, &[raph], P1);
    assert!(s.stack.is_empty(), "not the first combat phase");
    assert!(s.pending.is_none());
}

/// Raph & Leo with one target: only that attacker untaps.
#[test]
fn raph_and_leo_untap_one_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPH_LEO_SIBLING_RIVALS, BEAR_CUB])
        .build();
    // The beginning of combat step must begin for this to be the first
    // combat phase.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let raph = s.find_on_battlefield(P0, &RAPH_LEO_SIBLING_RIVALS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[raph, cub], P1);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(cub), Target::Unchosen],
    ));
    assert!(s.object(raph).unwrap().tapped);
    assert!(!s.object(cub).unwrap().tapped);
}

/// Slithering Cryptid: entering, it makes a Mutagen token.
#[test]
fn slithering_cryptid_makes_a_mutagen() {
    let s = Scenario::new()
        .hand(P0, &[SLITHERING_CRYPTID])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SLITHERING_CRYPTID,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &SLITHERING_CRYPTID).is_some());
    assert_eq!(tokens(&s, "Mutagen Token").len(), 1);
}

/// Splinter, Radical Rat: a Ninja's triggered ability triggers twice; a
/// non-Ninja's once.
#[test]
fn splinter_radical_rat_doubles_ninja_triggers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPLINTER_RADICAL_RAT, MICHELANGELO_MUTANT_BFF])
        .build();
    let mikey = s.find_on_battlefield(P0, &MICHELANGELO_MUTANT_BFF).unwrap();
    let s = attack(&s, P0, &[mikey], P1);
    assert_eq!(s.stack.len(), 2, "Michelangelo is a Ninja");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(tokens(&s, "Mutagen Token").len(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[SPLINTER_RADICAL_RAT])
        .hand(P0, &[SLITHERING_CRYPTID])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLITHERING_CRYPTID,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "a Fish isn't a Ninja");
}

/// Splinter's activated ability: a Ninja can't be blocked; a non-Ninja
/// can't be targeted.
#[test]
fn splinter_radical_rat_makes_a_ninja_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[SPLINTER_RADICAL_RAT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let splinter = s.find_on_battlefield(P0, &SPLINTER_RADICAL_RAT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, splinter, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            splinter,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            splinter,
            index,
            vec![Target::Object(splinter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.cant_be_blocked(splinter));
}

/// Tainted Treats: destroying a mana value 4 or less artifact or creature
/// makes a Food; a bigger one doesn't.
#[test]
fn tainted_treats_makes_food_for_small_things() {
    let base = || {
        Scenario::new()
            .hand(P0, &[TAINTED_TREATS])
            .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, CHROMATIC_SPHERE])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let treat = |target: &OracleId| {
        let s = base();
        let id = s.find_on_battlefield(P1, target).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &TAINTED_TREATS,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let s = treat(&BEAR_CUB);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(tokens(&s, "Food Token").len(), 1);
    let s = treat(&CHROMATIC_SPHERE);
    assert!(s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_none());
    assert_eq!(tokens(&s, "Food Token").len(), 1);
    let s = treat(&SERRA_ANGEL);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(tokens(&s, "Food Token").is_empty(), "mana value 5");
}

/// Tokka & Rahzar: menace, and the spell can't be countered.
#[test]
fn tokka_and_rahzar_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[TOKKA_RAHZAR_TERRIBLE_TWOS])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &TOKKA_RAHZAR_TERRIBLE_TWOS,
        vec![],
        Payment::from_pool(),
    );
    let tokka = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(tokka)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let tokka = s
        .find_on_battlefield(P0, &TOKKA_RAHZAR_TERRIBLE_TWOS)
        .expect("not countered");
    assert!(s.has_keyword(tokka, Keyword::Menace));
}

/// Tokka & Rahzar: a spell cast for less mana than its mana value (convoke)
/// costs its caster 3 life; one paid in full doesn't.
#[test]
fn tokka_and_rahzar_punish_cheap_spells() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[TOKKA_RAHZAR_TERRIBLE_TWOS, ISLAND, ISLAND, ISLAND, BEAR_CUB],
        )
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[DISRUPTOR_OF_CURRENTS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 1, "paid in full: no trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(vec![cub])],
        ..Payment::tap(&islands)
    };
    let s = cast(&s, P0, &DISRUPTOR_OF_CURRENTS, vec![], payment);
    assert_eq!(s.stack.len(), 2, "four mana for a five-mana spell");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
}

/// Genghis Frog: "another Mutant you control enters" is any Mutant
/// permanent, a noncreature changeling artifact entering too.
#[test]
fn genghis_frog_triggers_for_a_noncreature_mutant() {
    let s = Scenario::new()
        .battlefield(P0, &[GENGHIS_FROG])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Mutagen Token").is_some());
}
