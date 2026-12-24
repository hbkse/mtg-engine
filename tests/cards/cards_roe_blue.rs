//! Behaviour tests for the blue Rise of the Eldrazi (ROE) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Venerated Teacher: "put two level counters on each creature you control
/// with level up": the Student reaches LEVEL 2-6; the Bears and an
/// opponent's leveler get none.
#[test]
fn venerated_teacher_levels_your_levelers() {
    let s = Scenario::new()
        .hand(P0, &[VENERATED_TEACHER])
        .battlefield(P0, &[STUDENT_OF_WARFARE, GRIZZLY_BEARS])
        .battlefield(P1, &[CARAVAN_ESCORT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let student = s.find_on_battlefield(P0, &STUDENT_OF_WARFARE).unwrap();
    let escort = s.find_on_battlefield(P1, &CARAVAN_ESCORT).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &VENERATED_TEACHER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(student), Some(3));
    assert!(s.has_keyword(student, Keyword::FirstStrike));
    assert_eq!(s.power(escort), Some(1));
}

fn level_counter() -> CounterKind {
    CounterKind::Named("level".into())
}

/// P0's next upkeep (turn 3): the rebound trigger resolves, leaving the
/// free cast of the exiled card pending.
fn rebound_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.stack.len(), 1, "the rebound trigger");
    resolve_top(&s)
}

/// Resolves the stack, answering any new-target choice with `targets`.
fn settle(s: &GameState, targets: Vec<Target>) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, targets.clone())
        } else {
            resolve_top(&s)
        };
    }
    s
}

/// Casts `aura` on P0's Grizzly Bears, then has P1 destroy the Bears with
/// Murder: umbra armor destroys the Aura instead.
fn umbra_saves(aura: &OracleId, mana: (ManaType, u32), flash: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, std::slice::from_ref(aura))
        .hand(P1, &[MURDER])
        .mana(P0, mana.0, mana.1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        aura,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, aura).is_some());
    if !flash {
        s = act(&s, GameAction::pass(P0));
    }
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_on_battlefield(P0, aura).is_none());
    assert!(s.find_in_graveyard(P0, aura).is_some());
    (s, bears)
}

/// Aura Finesse: "Attach target Aura you control to target creature. Draw
/// a card."
#[test]
fn aura_finesse_moves_the_aura_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &ELAND_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[AURA_FINESSE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let aura = s.find_on_battlefield(P0, &ELAND_UMBRA).unwrap();
    assert_eq!(s.toughness(bears), Some(6));
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURA_FINESSE,
        vec![Target::Object(aura), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.toughness(bears), Some(2));
    assert_eq!(s.toughness(giant), Some(7));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Aura Finesse: any creature may be targeted, an opponent's included;
/// you still control the Aura.
#[test]
fn aura_finesse_can_enchant_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &ELAND_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[AURA_FINESSE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let aura = s.find_on_battlefield(P0, &ELAND_UMBRA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURA_FINESSE,
        vec![Target::Object(aura), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.toughness(giant), Some(7));
    assert_eq!(s.find_on_battlefield(P0, &ELAND_UMBRA), Some(aura));
}

/// Aura Finesse ruling: targeting the Aura and the creature it's already on
/// moves nothing but still draws.
#[test]
fn aura_finesse_on_the_same_creature_still_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ELAND_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[AURA_FINESSE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let aura = s.find_on_battlefield(P0, &ELAND_UMBRA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURA_FINESSE,
        vec![Target::Object(aura), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.toughness(bears), Some(6));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Aura Finesse ruling: if one target is illegal as it resolves, the spell
/// still resolves (the Aura doesn't move) and you draw a card.
#[test]
fn aura_finesse_with_the_creature_gone_still_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &ELAND_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[AURA_FINESSE])
        .hand(P1, &[MURDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let aura = s.find_on_battlefield(P0, &ELAND_UMBRA).unwrap();
    let s = cast(
        &s,
        P0,
        &AURA_FINESSE,
        vec![Target::Object(aura), Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.toughness(bears), Some(6), "the Aura stayed");
    assert_eq!(s.find_on_battlefield(P0, &ELAND_UMBRA), Some(aura));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Cast Through Time: "Instant and sorcery spells you control have
/// rebound": a Lightning Bolt cast from hand is exiled and cast again at the
/// next upkeep, then goes to the graveyard.
#[test]
fn cast_through_time_gives_instants_rebound() {
    let s = Scenario::new()
        .battlefield(P0, &[CAST_THROUGH_TIME])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    exiled(&s, &LIGHTNING_BOLT);
    let s = rebound_upkeep(&s);
    let card = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.delayed_triggers.is_empty(), "it doesn't rebound again");
}

/// Cast Through Time: creature spells get nothing, and an opponent's
/// instants don't rebound for them.
#[test]
fn cast_through_time_only_affects_your_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[CAST_THROUGH_TIME])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Coralhelm Commander: LEVEL 2-3 3/3 flying; LEVEL 4+ 4/4 flying, other
/// Merfolk you control get +1/+1 (not itself, not an opponent's, not
/// non-Merfolk).
#[test]
fn coralhelm_commander_level_bands() {
    for (level, pt, flying, anthem) in [
        (0, (2, 2), false, false),
        (1, (2, 2), false, false),
        (2, (3, 3), true, false),
        (3, (3, 3), true, false),
        (4, (4, 4), true, true),
        (6, (4, 4), true, true),
    ] {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[CORALHELM_COMMANDER, ENCLAVE_CRYPTOLOGIST, GRIZZLY_BEARS],
            )
            .battlefield(P1, &[FROSTWIND_INVOKER])
            .counters(P0, &CORALHELM_COMMANDER, level_counter(), level)
            .build();
        let id = s.find_on_battlefield(P0, &CORALHELM_COMMANDER).unwrap();
        let merfolk = s.find_on_battlefield(P0, &ENCLAVE_CRYPTOLOGIST).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let enemy = s.find_on_battlefield(P1, &FROSTWIND_INVOKER).unwrap();
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(pt.0), Some(pt.1)),
            "{level}"
        );
        assert_eq!(s.has_keyword(id, Keyword::Flying), flying, "{level}");
        assert_eq!(
            s.toughness(merfolk),
            Some(if anthem { 2 } else { 1 }),
            "{level}"
        );
        assert_eq!(s.toughness(bears), Some(2));
        assert_eq!(s.toughness(enemy), Some(3));
    }
}

/// Coralhelm Commander: level up {1} reaches the bands one counter at a
/// time.
#[test]
fn coralhelm_commander_levels_up() {
    let s = Scenario::new()
        .battlefield(P0, &[CORALHELM_COMMANDER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let id = s.find_on_battlefield(P0, &CORALHELM_COMMANDER).unwrap();
    let mut s = s;
    for expected in [2, 3, 3, 4] {
        let i = ability_index(&s, id, "Level up");
        s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.power(id), Some(expected));
    }
}

/// Crab Umbra: "{2}{U}: Untap enchanted creature."; umbra armor.
#[test]
fn crab_umbra_untaps_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CRAB_UMBRA, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let crab = s.find_on_battlefield(P0, &CRAB_UMBRA).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    let i = ability_index(&s, crab, "Untap");
    let s = resolve_top(&activate(&s, P0, crab, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(bears).unwrap().tapped);
}

/// Crab Umbra ruling: only the Aura's controller can activate it, even
/// on an opponent's creature, and it untaps that creature.
#[test]
fn crab_umbra_on_an_opposing_creature_is_activated_by_its_controller() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .attached(P0, &CRAB_UMBRA, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let crab = s.find_on_battlefield(P0, &CRAB_UMBRA).unwrap();
    let i = ability_index(&s, crab, "Untap");
    assert!(activate(&s, P1, crab, i, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, crab, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn crab_umbra_saves_its_creature() {
    umbra_saves(&CRAB_UMBRA, (ManaType::Blue, 1), false);
}

/// Deprive: "As an additional cost ..., return a land you control to its
/// owner's hand. Counter target spell."
#[test]
fn deprive_returns_a_land_to_counter_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[DEPRIVE])
        .battlefield(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::tap(&forests));
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let deprive = s.find_in_hand(P0, &DEPRIVE).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            deprive,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err(),
        "a land must be returned"
    );
    let s = resolve_stack(
        &cast_from(
            &s,
            P0,
            deprive,
            vec![Target::Object(spell)],
            Payment {
                additional: vec![AdditionalCost::Return(island)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Distortion Strike: "Target creature gets +1/+0 until end of turn and
/// can't be blocked this turn. Rebound": cast again at the next upkeep for
/// free, then the card goes to the graveyard.
#[test]
fn distortion_strike_makes_a_creature_unblockable_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[DISTORTION_STRIKE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISTORTION_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    // Rebound: the next upkeep.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    let card = exiled(&s, &DISTORTION_STRIKE);
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(bears)], free()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert!(s.find_in_graveyard(P0, &DISTORTION_STRIKE).is_some());
}

/// Distortion Strike: only the targeted creature can't be blocked.
#[test]
fn distortion_strike_only_affects_its_target() {
    let s = Scenario::new()
        .hand(P0, &[DISTORTION_STRIKE])
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let both = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISTORTION_STRIKE,
        vec![Target::Object(both[0])],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &both, P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, both[0])]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, both[1])]).is_ok());
}

/// Dormant Gomazoa: a 5/5 flier that enters tapped and doesn't untap during
/// your untap step.
#[test]
fn dormant_gomazoa_enters_tapped_and_stays_tapped() {
    let s = Scenario::new()
        .hand(P0, &[DORMANT_GOMAZOA])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DORMANT_GOMAZOA,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &DORMANT_GOMAZOA).unwrap();
    assert!(s.object(id).unwrap().tapped);
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(id).unwrap().tapped, "it didn't untap");
}

/// Dormant Gomazoa: "Whenever you become the target of a spell, you may
/// untap this creature." Its trigger resolves before the spell; may decline.
#[test]
fn dormant_gomazoa_untaps_when_you_are_targeted_by_a_spell() {
    for (answer, untapped) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[DORMANT_GOMAZOA])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .active_player(P1)
            .build();
        let id = s.find_on_battlefield(P0, &DORMANT_GOMAZOA).unwrap();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(!s.object(id).unwrap().tapped, untapped);
        assert_eq!(s.stack.len(), 1, "the Bolt is still to resolve");
    }
}

/// Dormant Gomazoa ruling: it triggers for a spell you control too, but not
/// for a spell targeting something else, nor for an ability targeting you.
#[test]
fn dormant_gomazoa_ignores_other_targets_and_abilities() {
    let pinger = CardDefinition::artifact(OracleId::new("test-pinger"), "Test Pinger", "{0}")
        .with_ability(
            Ability::activated(vec![], vec![TargetSpec::any_target()], Effect::damage(1, 0))
                .with_text("{0}: Test."),
        );
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DORMANT_GOMAZOA])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, pinger)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let pinger = s.find_on_battlefield_named(P1, "Test Pinger").unwrap();
    let elsewhere = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(elsewhere.stack.len(), 1);
    let i = ability_index(&s, pinger, "Test");
    let by_ability = activate(
        &s,
        P1,
        pinger,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(by_ability.stack.len(), 1, "an ability doesn't trigger it");
}

/// Drake Umbra: +3/+3 and flying; umbra armor.
#[test]
fn drake_umbra_pumps_grants_flying_and_saves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DRAKE_UMBRA, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    umbra_saves(&DRAKE_UMBRA, (ManaType::Blue, 5), false);
}

/// Echo Mage: LEVEL 1 is still 2/3; LEVEL 2-3 2/4; LEVEL 4+ 2/5.
#[test]
fn echo_mage_level_bands() {
    for (level, toughness) in [(0, 3), (1, 3), (2, 4), (3, 4), (4, 5), (7, 5)] {
        let s = Scenario::new()
            .battlefield(P0, &[ECHO_MAGE])
            .counters(P0, &ECHO_MAGE, level_counter(), level)
            .build();
        let id = s.find_on_battlefield(P0, &ECHO_MAGE).unwrap();
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(2), Some(toughness)),
            "{level}"
        );
    }
}

fn echo(level: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[ECHO_MAGE])
        .counters(P0, &ECHO_MAGE, level_counter(), level)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let mage = s.find_on_battlefield(P0, &ECHO_MAGE).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    (s, mage)
}

/// Echo Mage LEVEL 2-3: "{U}{U}, {T}: Copy target instant or sorcery spell.
/// You may choose new targets for the copy."
#[test]
fn echo_mage_copies_a_spell_once_at_level_two() {
    let (s, mage) = echo(2);
    let bolt = spell_at(&s, 0);
    let i = ability_index(&s, mage, "Copy target");
    let s = activate(
        &s,
        P0,
        mage,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.object(mage).unwrap().tapped);
}

/// Echo Mage LEVEL 4+: it copies the spell twice, each copy with its own
/// new targets.
#[test]
fn echo_mage_copies_a_spell_twice_at_level_four() {
    let (s, mage) = echo(4);
    let bolt = spell_at(&s, 0);
    let i = ability_index(&s, mage, "twice");
    let s = activate(
        &s,
        P0,
        mage,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s, vec![Target::Player(P0)]);
    // Original at P1, both copies re-aimed at P0.
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 14);
}

/// Echo Mage: the copy isn't cast, and the mage taps (it can't copy twice).
#[test]
fn echo_mage_needs_to_tap() {
    let (s, mage) = echo(2);
    let bolt = spell_at(&s, 0);
    let i = ability_index(&s, mage, "Copy target");
    let s = activate(
        &s,
        P0,
        mage,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Enclave Cryptologist: LEVEL 1-2 "{T}: Draw a card, then discard a
/// card."; LEVEL 3+ "{T}: Draw a card." Always 0/1.
#[test]
fn enclave_cryptologist_loots_at_levels_one_and_two() {
    for level in [1, 2] {
        let s = Scenario::new()
            .battlefield(P0, &[ENCLAVE_CRYPTOLOGIST])
            .counters(P0, &ENCLAVE_CRYPTOLOGIST, level_counter(), level)
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST])
            .build();
        let id = s.find_on_battlefield(P0, &ENCLAVE_CRYPTOLOGIST).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(0), Some(1)));
        let i = ability_index(&s, id, "discard");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let s = choose(&s, P0, vec![bears]);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    }
}

#[test]
fn enclave_cryptologist_just_draws_at_level_three() {
    let s = Scenario::new()
        .battlefield(P0, &[ENCLAVE_CRYPTOLOGIST])
        .counters(P0, &ENCLAVE_CRYPTOLOGIST, level_counter(), 3)
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .build();
    let id = s.find_on_battlefield(P0, &ENCLAVE_CRYPTOLOGIST).unwrap();
    let i = ability_index(&s, id, "Draw a card");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Enclave Cryptologist: level up {1}{U} reaches LEVEL 1 and its loot
/// ability.
#[test]
fn enclave_cryptologist_levels_up_to_its_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[ENCLAVE_CRYPTOLOGIST])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let id = s.find_on_battlefield(P0, &ENCLAVE_CRYPTOLOGIST).unwrap();
    let i = ability_index(&s, id, "Level up");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let i = ability_index(&s, id, "discard");
    assert!(activate(&s, P0, id, i, vec![], Payment::default()).is_ok());
}

/// Eel Umbra: flash; +1/+1; umbra armor. Cast in response to removal, it
/// saves the creature.
#[test]
fn eel_umbra_flashed_in_response_saves_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[EEL_UMBRA])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &EEL_UMBRA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_in_graveyard(P0, &EEL_UMBRA).is_some());
    assert_eq!(s.toughness(bears), Some(2));
}

/// Eel Umbra ruling: lethal damage is removed from the creature and the
/// Aura is destroyed instead.
#[test]
fn eel_umbra_removes_lethal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &EEL_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert!(s.find_in_graveyard(P0, &EEL_UMBRA).is_some());
}

/// Frostwind Invoker: a 3/3 flier; "{8}: Creatures you control gain flying
/// until end of turn." Only creatures you control as it resolves.
#[test]
fn frostwind_invoker_gives_your_creatures_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[FROSTWIND_INVOKER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 8)
        .mana(P0, ManaType::Red, 4)
        .build();
    let invoker = s.find_on_battlefield(P0, &FROSTWIND_INVOKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let enemy = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(invoker, Keyword::Flying));
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let i = ability_index(&s, invoker, "gain flying");
    let s = resolve_top(&activate(&s, P0, invoker, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.has_keyword(enemy, Keyword::Flying));
    // A creature that arrives later doesn't get it.
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let giants = s.find_all_on_battlefield(P0, &HILL_GIANT);
    assert!(!s.has_keyword(giants[0], Keyword::Flying));
}

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn size(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Gravitational Shift: creatures with flying get +2/+0, those without get
/// -2/-0 (anyone's).
#[test]
fn gravitational_shift_splits_flyers_from_walkers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVITATIONAL_SHIFT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(size(&s, bears), (Some(0), Some(2)));
    assert_eq!(size(&s, angel), (Some(6), Some(4)));
}

/// Guard Gomazoa: defender, flying; all combat damage to it is prevented
/// (other damage isn't).
#[test]
fn guard_gomazoa_prevents_combat_damage_to_itself() {
    let burn = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GUARD_GOMAZOA])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let g = burn.find_on_battlefield(P0, &GUARD_GOMAZOA).unwrap();
    assert!(burn.has_keyword(g, Keyword::Defender) && burn.has_keyword(g, Keyword::Flying));
    // Burn still hurts: three damage kills it.
    let burned = resolve_top(&cast(
        &burn,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert!(burned.find_on_battlefield(P0, &GUARD_GOMAZOA).is_none());
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARD_GOMAZOA])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let g = s.find_on_battlefield(P0, &GUARD_GOMAZOA).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Combat: it blocks the Giant (3 damage) and takes none.
    let t = attack(&s, P1, &[giant], P0);
    let t = to_declare_blockers(&t);
    let t = block(&t, P0, g, giant);
    let t = advance_until(&t, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(t.object(g).unwrap().damage, 0);
    assert_eq!(t.object(giant).unwrap().damage, 1);
}

/// Hada Spy Patrol: level 1-2 a 2/2 that can't be blocked; level 3+ a 3/3
/// with shroud too; level 0 can be blocked.
#[test]
fn hada_spy_patrol_levels() {
    let at = |level: u32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HADA_SPY_PATROL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &HADA_SPY_PATROL, level_counter(), level)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let h = s.find_on_battlefield(P0, &HADA_SPY_PATROL).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let size = size(&s, h);
        let shroud = s.has_keyword(h, Keyword::Shroud);
        let t = attack(&s, P0, &[h], P1);
        let t = to_declare_blockers(&t);
        let blockable = try_declare_blocks(&t, P1, &[(bears, h)]).is_ok();
        (size, shroud, blockable)
    };
    assert_eq!(at(0), ((Some(1), Some(1)), false, true));
    assert_eq!(at(1), ((Some(2), Some(2)), false, false));
    assert_eq!(at(2), ((Some(2), Some(2)), false, false));
    assert_eq!(at(3), ((Some(3), Some(3)), true, false));
}

/// Halimar Wavewatch: level 1-4 a 0/6; level 5+ a 6/6 with islandwalk.
#[test]
fn halimar_wavewatch_levels() {
    let at = |level: u32, land: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HALIMAR_WAVEWATCH])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .counters(P0, &HALIMAR_WAVEWATCH, level_counter(), level)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let h = s.find_on_battlefield(P0, &HALIMAR_WAVEWATCH).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let size = size(&s, h);
        let t = attack(&s, P0, &[h], P1);
        let t = to_declare_blockers(&t);
        (size, try_declare_blocks(&t, P1, &[(bears, h)]).is_ok())
    };
    assert_eq!(at(0, ISLAND), ((Some(0), Some(3)), true));
    assert_eq!(at(1, ISLAND), ((Some(0), Some(6)), true));
    assert_eq!(at(4, ISLAND), ((Some(0), Some(6)), true));
    assert_eq!(at(5, ISLAND), ((Some(6), Some(6)), false));
    assert_eq!(at(5, FOREST), ((Some(6), Some(6)), true));
}

/// Jwari Scuttler: a 2/3 with no abilities.
#[test]
fn jwari_scuttler_is_a_vanilla_crab() {
    let s = Scenario::new().battlefield(P0, &[JWARI_SCUTTLER]).build();
    let c = s.find_on_battlefield(P0, &JWARI_SCUTTLER).unwrap();
    assert_eq!(size(&s, c), (Some(2), Some(3)));
}

/// Lay Bare: counter target spell, then look at its controller's hand.
#[test]
fn lay_bare_counters_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .hand(P0, &[LAY_BARE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = act(&t, GameAction::pass(P1));
    let bolt = spell_at(&t, 0);
    let t = cast(
        &t,
        P0,
        &LAY_BARE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let t = settle_stack(&resolve_stack(&t));
    assert!(t.pending.is_none(), "{:?}", t.pending);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Lighthouse Chronologist: level 4-6 a 2/4, level 7+ a 3/5 that takes an
/// extra turn after each of your opponents' turns.
#[test]
fn lighthouse_chronologist_takes_extra_turns() {
    let build = |level: u32| {
        Scenario::new()
            .battlefield(P0, &[LIGHTHOUSE_CHRONOLOGIST])
            .counters(P0, &LIGHTHOUSE_CHRONOLOGIST, level_counter(), level)
            .unknown_library(P0, 40)
            .unknown_library(P1, 40)
            .build()
    };
    let s = build(4);
    let c = s.find_on_battlefield(P0, &LIGHTHOUSE_CHRONOLOGIST).unwrap();
    assert_eq!(size(&s, c), (Some(2), Some(4)));
    let s = build(7);
    let c = s.find_on_battlefield(P0, &LIGHTHOUSE_CHRONOLOGIST).unwrap();
    assert_eq!(size(&s, c), (Some(3), Some(5)));
    // Turn 1 mine, turn 2 theirs, then the extra turn 3 and turn 4 are mine
    // (my turn, their turn, [my turn], my turn, their turn).
    let t1 = s.turn.number;
    let order: Vec<PlayerId> = {
        let mut seen = vec![s.turn.active_player];
        let mut t = s.clone();
        for n in 1..=5 {
            t = advance_until(&t, |x| x.turn.number > t1 + n - 1);
            seen.push(t.turn.active_player);
        }
        seen
    };
    assert_eq!(order, vec![P0, P1, P0, P0, P1, P0]);
    // Level 6: no extra turn.
    let s = build(6);
    let t = advance_until(&s, |x| x.turn.number > t1 + 1);
    assert_eq!(t.turn.active_player, P0);
    let t = advance_until(&t, |x| x.turn.number > t1 + 2);
    assert_eq!(t.turn.active_player, P1);
}

/// Merfolk Observer: looks at the top card of target player's library.
#[test]
fn merfolk_observer_looks_at_the_top_card() {
    let s = Scenario::new()
        .hand(P0, &[MERFOLK_OBSERVER])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let t = cast(&s, P0, &MERFOLK_OBSERVER, vec![], Payment::from_pool());
    let t = resolve_top(&t);
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = settle_stack(&t);
    assert!(t.pending.is_none());
    assert!(t.find_on_battlefield(P0, &MERFOLK_OBSERVER).is_some());
    assert_eq!(t.player(P1).library.len(), 2);
}

/// Merfolk Skyscout: flying; when it attacks or blocks, untap target
/// permanent (once, even blocking several creatures).
#[test]
fn merfolk_skyscout_untaps_on_attack_and_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MERFOLK_SKYSCOUT])
        .battlefield_tapped(P0, &[FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let sky = s.find_on_battlefield(P0, &MERFOLK_SKYSCOUT).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.has_keyword(sky, Keyword::Flying));
    assert!(s.object(forest).unwrap().tapped);
    let t = attack(&s, P0, &[sky], P1);
    let t = choose_targets(&t, P0, vec![Target::Object(forest)]);
    let t = settle_stack(&t);
    assert!(!t.object(forest).unwrap().tapped);
    // Blocking.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MERFOLK_SKYSCOUT])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let sky = s.find_on_battlefield(P0, &MERFOLK_SKYSCOUT).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let t = attack(&s, P1, &[bears], P0);
    let t = to_declare_blockers(&t);
    let t = block(&t, P0, sky, bears);
    let t = choose_targets(&t, P0, vec![Target::Object(forest)]);
    let t = settle_stack(&t);
    assert!(!t.object(forest).unwrap().tapped);
}

/// Narcolepsy: at the beginning of each upkeep, if the enchanted creature is
/// untapped, tap it.
#[test]
fn narcolepsy_taps_the_enchanted_creature_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &NARCOLEPSY, P1, &HILL_GIANT)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(!s.object(giant).unwrap().tapped);
    // Its controller's upkeep: untapped in the untap step, tapped by the
    // trigger.
    let t = advance_until(&s, |x| {
        x.turn.active_player == P1 && x.turn.step == Step::Upkeep && x.priority.is_some()
    });
    let t = settle_stack(&t);
    assert!(t.object(giant).unwrap().tapped);
    // And on my upkeep, if it untapped meanwhile: it stays tapped through
    // my turn (it doesn't untap), so nothing more happens.
    let t = advance_until(&t, |x| {
        x.turn.active_player == P0 && x.turn.step == Step::Upkeep && x.priority.is_some()
    });
    assert!(t.object(giant).unwrap().tapped);
}

/// Phantasmal Abomination: a 5/5 defender sacrificed when targeted; the
/// spell then fizzles.
#[test]
fn phantasmal_abomination_dies_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[PHANTASMAL_ABOMINATION])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let a = s.find_on_battlefield(P0, &PHANTASMAL_ABOMINATION).unwrap();
    assert_eq!(size(&s, a), (Some(5), Some(5)));
    assert!(s.has_keyword(a, Keyword::Defender));
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(a)],
        Payment::from_pool(),
    );
    let t = resolve_stack(&t);
    assert!(t.find_on_battlefield(P0, &PHANTASMAL_ABOMINATION).is_none());
    assert!(t.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Reality Spasm: choose one: tap X target permanents, or untap X target
/// permanents.
#[test]
fn reality_spasm_taps_or_untaps_x_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield_tapped(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[REALITY_SPASM, REALITY_SPASM])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let spasm = |s: &GameState, targets: Vec<Target>, mode: usize| {
        let card = s.find_in_hand(P0, &REALITY_SPASM).unwrap();
        resolve_top(&act(
            s,
            GameAction::cast(P0, card)
                .targets(targets.clone())
                .x(targets.len() as u32)
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
        ))
    };
    let t = spasm(
        &s,
        forests[..2].iter().map(|f| Target::Object(*f)).collect(),
        0,
    );
    assert!(t.object(forests[0]).unwrap().tapped && t.object(forests[1]).unwrap().tapped);
    assert!(!t.object(forests[2]).unwrap().tapped);
    let t = spasm(
        &s,
        mountains.iter().map(|f| Target::Object(*f)).collect(),
        1,
    );
    assert!(mountains.iter().all(|m| !t.object(*m).unwrap().tapped));
}

/// Recurring Insight: draw as many cards as target opponent has in hand;
/// rebound casts it again for free at your next upkeep.
#[test]
fn recurring_insight_draws_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[RECURRING_INSIGHT])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &RECURRING_INSIGHT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).hand.len(), 3);
    assert_eq!(t.exile.len(), 1, "rebound exiles it");
    // The opponent's hand changes (their draw step), then the free cast.
    let turn = t.turn.number;
    let u = advance_until(&t, |x| {
        x.turn.number > turn + 1
            && x.turn.active_player == P0
            && x.turn.step == Step::Upkeep
            && (x.pending.is_some() || !x.stack.is_empty())
    });
    let u = settle_stack(&u);
    let hand_before = u.player(P0).hand.len();
    let opp_hand = u.player(P1).hand.len();
    // The cast offer: cast it from exile for free, choosing its target.
    let u = match u.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => cast_from(&u, P0, card, vec![Target::Player(P1)], free()).unwrap(),
        other => panic!("expected a cast offer, got {other:?}"),
    };
    let u = settle_stack(&u);
    assert_eq!(u.player(P0).hand.len(), hand_before + opp_hand);
    assert_eq!(u.exile.len(), 0);
    assert!(u.find_in_graveyard(P0, &RECURRING_INSIGHT).is_some());
}

/// Regress: return target permanent to its owner's hand.
#[test]
fn regress_bounces_any_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[REGRESS, REGRESS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    for c in [HILL_GIANT, FOREST] {
        let id = s.find_on_battlefield(P1, &c).unwrap();
        let t = resolve_top(&cast(
            &s,
            P0,
            &REGRESS,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        assert!(t.find_on_battlefield(P1, &c).is_none());
        assert!(t.find_in_hand(P1, &c).is_some());
    }
}

/// Renegade Doppelganger: when another creature you control enters, you may
/// become a copy of it until end of turn.
#[test]
fn renegade_doppelganger_copies_entering_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_DOPPELGANGER])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let d = s.find_on_battlefield(P0, &RENEGADE_DOPPELGANGER).unwrap();
    assert_eq!(size(&s, d), (Some(0), Some(1)));
    let t = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    let t = resolve_top(&t);
    let t = settle_stack(&t);
    let declined = option(&t, P0, 0);
    assert_eq!(size(&declined, d), (Some(0), Some(1)));
    let accepted = settle_stack(&option(&t, P0, 1));
    assert_eq!(size(&accepted, d), (Some(3), Some(3)));
    assert_eq!(
        accepted.characteristics(d).unwrap().name,
        "Hill Giant".to_string()
    );
    // It wears off at the end of turn.
    let turn = accepted.turn.number;
    let u = advance_until(&accepted, |x| x.turn.number > turn);
    assert_eq!(size(&u, d), (Some(0), Some(1)));
}

/// Sea Gate Oracle: look at the top two cards, one to hand, the other to the
/// bottom.
#[test]
fn sea_gate_oracle_takes_one_of_two() {
    let s = Scenario::new()
        .hand(P0, &[SEA_GATE_ORACLE])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let t = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SEA_GATE_ORACLE,
        vec![],
        Payment::from_pool(),
    )));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    assert_eq!(candidates.len(), 2);
    assert!(!candidates.contains(&find_in_library(&s, P0, &MOUNTAIN).unwrap()));
    let t = choose(&t, P0, vec![island]);
    assert!(t.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(t.player(P0).library.len(), 2);
    // The other went to the bottom.
    let bottom = *t.player(P0).library.last().unwrap();
    assert_eq!(t.object(bottom).unwrap().card.name, "Forest");
}

/// See Beyond: draw two, then shuffle any card from your hand into your
/// library.
#[test]
fn see_beyond_draws_then_shuffles_a_card_away() {
    let s = Scenario::new()
        .hand(P0, &[SEE_BEYOND, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(&s, P0, &SEE_BEYOND, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    // Not just the drawn cards: the Bears too.
    assert_eq!(candidates.len(), 3);
    assert!(candidates.contains(&bears));
    let t = choose(&t, P0, vec![bears]);
    assert_eq!(t.player(P0).hand.len(), 2);
    assert_eq!(t.player(P0).library.len(), 2);
    assert!(t.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Shared Discovery: tap four untapped creatures you control as an
/// additional cost; draw three.
#[test]
fn shared_discovery_taps_four_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS],
        )
        .hand(P0, &[SHARED_DISCOVERY])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears")
        .map(|o| o.id)
        .collect();
    let tap = |n: usize| Payment {
        additional: vec![AdditionalCost::Tap(bears[..n].to_vec())],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &SHARED_DISCOVERY, vec![], tap(3)).is_err());
    assert!(try_cast(&s, P0, &SHARED_DISCOVERY, vec![], Payment::from_pool()).is_err());
    let t = resolve_top(&try_cast(&s, P0, &SHARED_DISCOVERY, vec![], tap(4)).unwrap());
    assert_eq!(t.player(P0).hand.len(), 3);
    assert!(bears.iter().all(|b| t.object(*b).unwrap().tapped));
}

/// Skywatcher Adept: level 1-2 a 2/2 flier, level 3+ a 4/2 flier.
#[test]
fn skywatcher_adept_levels() {
    let at = |level: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[SKYWATCHER_ADEPT])
            .counters(P0, &SKYWATCHER_ADEPT, level_counter(), level)
            .build();
        let a = s.find_on_battlefield(P0, &SKYWATCHER_ADEPT).unwrap();
        (size(&s, a), s.has_keyword(a, Keyword::Flying))
    };
    assert_eq!(at(0), ((Some(1), Some(1)), false));
    assert_eq!(at(1), ((Some(2), Some(2)), true));
    assert_eq!(at(2), ((Some(2), Some(2)), true));
    assert_eq!(at(3), ((Some(4), Some(2)), true));
}

/// Sphinx of Magosi: {2}{U}: draw a card, then put a +1/+1 counter on it.
#[test]
fn sphinx_of_magosi_grows_as_it_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_MAGOSI])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let sphinx = s.find_on_battlefield(P0, &SPHINX_OF_MAGOSI).unwrap();
    let i = ability_index(&s, sphinx, "Draw a card");
    let t = settle_stack(&activate(&s, P0, sphinx, i, vec![], Payment::from_pool()).unwrap());
    let t = settle_stack(&activate(&t, P0, sphinx, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.player(P0).hand.len(), 2);
    assert_eq!(size(&t, sphinx), (Some(8), Some(8)));
}

/// Surrakar Spellblade: instants and sorceries you cast charge it (may);
/// combat damage to a player draws that many cards.
#[test]
fn surrakar_spellblade_charges_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SURRAKAR_SPELLBLADE])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let blade = s.find_on_battlefield(P0, &SURRAKAR_SPELLBLADE).unwrap();
    let charge = CounterKind::Named("charge".into());
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    let t = settle_stack(&option(&t, P0, 1));
    assert_eq!(t.object(blade).unwrap().counter(&charge), 1);
    // Declined for a creature spell isn't even offered.
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(creature.pending.is_none());
    // Combat damage with two charge counters draws two.
    let s = Scenario::new()
        .battlefield(P0, &[SURRAKAR_SPELLBLADE])
        .counters(P0, &SURRAKAR_SPELLBLADE, charge, 2)
        .library(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P1, 10)
        .build();
    let blade = s.find_on_battlefield(P0, &SURRAKAR_SPELLBLADE).unwrap();
    let t = hit_unblocked(&s, blade);
    let t = settle_stack(&t);
    let t = settle_stack(&option(&t, P0, 1));
    assert_eq!(t.player(P0).hand.len(), 2);
}

/// Unified Will: counter a spell if you control more creatures than its
/// controller; equal counts do nothing.
#[test]
fn unified_will_compares_creature_counts() {
    let run = |mine: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[UNIFIED_WILL])
            .mana(P1, ManaType::Green, 2)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let t = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let t = act(&t, GameAction::pass(P1));
        let spell = spell_at(&t, 0);
        let t = cast(
            &t,
            P0,
            &UNIFIED_WILL,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        let t = resolve_stack(&t);
        t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some()
    };
    assert!(!run(&[SERRA_ANGEL, SAVANNAH_LIONS]), "2 vs 1 counters it");
    assert!(run(&[SERRA_ANGEL]), "1 vs 1 doesn't (the Giant counts)");
    assert!(run(&[]), "0 vs 1 doesn't");
}

// ----- Champion's Drake ----------------------------------------------------------

/// Champion's Drake: a 1/1 flier, +3/+3 while you control a creature with
/// three or more level counters on it (two aren't enough; an opponent's
/// leveler doesn't count).
#[test]
fn champions_drake_grows_with_a_level_three_creature() {
    for (owner, counters, power) in [(P0, 3, 4), (P0, 2, 1), (P1, 5, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[CHAMPIONS_DRAKE])
            .battlefield(owner, &[STUDENT_OF_WARFARE])
            .counters(owner, &STUDENT_OF_WARFARE, level_counter(), counters)
            .build();
        let drake = s.find_on_battlefield(P0, &CHAMPIONS_DRAKE).unwrap();
        assert!(s.has_keyword(drake, Keyword::Flying));
        assert_eq!(
            (s.power(drake), s.toughness(drake)),
            (Some(power), Some(power)),
            "{counters} counters on {owner}'s leveler"
        );
    }
}

// ----- Rulings -----------------------------------------------------------------

/// Sea Gate Oracle (ruling): with one card in the library it goes to your
/// hand.
#[test]
fn sea_gate_oracle_with_one_card_takes_it() {
    let s = Scenario::new()
        .hand(P0, &[SEA_GATE_ORACLE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mut t = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SEA_GATE_ORACLE,
        vec![],
        Payment::from_pool(),
    )));
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    {
        t = choose(&t, P0, candidates);
    }
    assert!(t.find_in_hand(P0, &ISLAND).is_some());
    assert!(t.player(P0).library.is_empty());
}

/// Renegade Doppelganger (ruling): it can become a copy of the creature
/// that entered even if that creature left the battlefield before the
/// ability resolved, as it last existed there.
#[test]
fn renegade_doppelganger_copies_a_creature_that_left() {
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_DOPPELGANGER])
        .hand(P0, &[HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let d = s.find_on_battlefield(P0, &RENEGADE_DOPPELGANGER).unwrap();
    let t = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(t.stack.len(), 1, "its trigger");
    let giant = t.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let t = resolve_top(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let t = resolve_top(&t);
    let t = settle_stack(&option(&t, P0, 1));
    assert_eq!(size(&t, d), (Some(3), Some(3)));
    assert_eq!(t.characteristics(d).unwrap().name, "Hill Giant".to_string());
}
