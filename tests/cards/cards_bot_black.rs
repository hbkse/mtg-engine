//! Behaviour tests for the black Transformers (BOT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Blitzwing, Cruel Tormentor: the opponent loses again what they lost this
/// turn; when that's nothing, it converts.
#[test]
fn blitzwing_repeats_the_life_lost() {
    let blitzwing = BLITZWING_CRUEL_TORMENTOR_BLITZWING_ADAPTIVE_ASSAILANT;
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&blitzwing))
        .hand(P0, &[LAVA_SPIKE])
        .mana(P0, ManaType::Red, 1)
        .step(Step::PostcombatMain)
        .build();
    let id = bf(&s, P0, &blitzwing);
    let end = |s: &GameState| {
        let s = advance_until(s, |s| s.pending.is_some());
        resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    };
    let hurt = end(&play(&s, P0, &LAVA_SPIKE, vec![Target::Player(P1)]));
    assert_eq!(hurt.player(P1).life, 14);
    assert_eq!(face_name(&hurt, id), "Blitzwing, Cruel Tormentor");
    let unhurt = end(&s);
    assert_eq!(unhurt.player(P1).life, 20);
    assert_eq!(face_name(&unhurt, id), "Blitzwing, Adaptive Assailant");
}

/// Blitzwing, Adaptive Assailant: flying or indestructible, at random, each
/// combat of yours; a hit on a player converts it, and it keeps the ability.
#[test]
fn blitzwing_adapts_at_random() {
    let blitzwing = BLITZWING_CRUEL_TORMENTOR_BLITZWING_ADAPTIVE_ASSAILANT;
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield_transformed(P0, std::slice::from_ref(&blitzwing))
            .build();
        let id = bf(&s, P0, &blitzwing);
        let s = resolve_stack(&hit_unblocked(&s, id));
        assert_eq!(s.player(P1).life, 17);
        assert_eq!(face_name(&s, id), "Blitzwing, Cruel Tormentor");
        let has = [Keyword::Flying, Keyword::Indestructible].map(|k| s.has_keyword(id, k));
        assert!(has[0] != has[1], "one of the two");
        seen.insert(has);
    }
    assert_eq!(seen.len(), 2);
}

/// Starscream, Power Hungry: draining is the monarch's; any creatures' combat
/// damage to you converts it, once for all of them.
#[test]
fn starscream_drains_while_you_are_the_monarch() {
    let starscream = STARSCREAM_POWER_HUNGRY_STARSCREAM_SEEKER_LEADER;
    let scene = || {
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(&starscream))
            .hand(P0, &[OPT])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 1)
    };
    let draw = |s: GameState| {
        let mut s = keep_all(&play(&s, P0, &OPT, vec![]));
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        }
        resolve_stack(&s).player(P1).life
    };
    assert_eq!(draw(scene().build()), 20);
    assert_eq!(draw(scene().monarch(P0).build()), 18);

    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&starscream))
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let id = bf(&s, P0, &starscream);
    let attackers = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
    let s = attack(&s, P1, &attackers, P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    assert_eq!(face_name(&resolve_top(&s), id), "Starscream, Seeker Leader");
}

/// Starscream, Seeker Leader: the player it hits becomes the monarch only
/// while there's none, and it converts as you become the monarch.
#[test]
fn starscream_crowns_its_victim_then_takes_the_crown() {
    let starscream = STARSCREAM_POWER_HUNGRY_STARSCREAM_SEEKER_LEADER;
    let hit = |scenario: Scenario| {
        let s = scenario
            .battlefield_transformed(P0, std::slice::from_ref(&starscream))
            .unknown_library(P0, 5)
            .build();
        let id = bf(&s, P0, &starscream);
        (resolve_stack(&hit_unblocked(&s, id)), id)
    };
    let (s, id) = hit(Scenario::new());
    assert_eq!(s.monarch, Some(P1));
    assert_eq!(face_name(&s, id), "Starscream, Seeker Leader");
    // Hitting the monarch makes you the monarch (724.2).
    let (s, id) = hit(Scenario::new().monarch(P1));
    assert_eq!(s.monarch, Some(P0));
    assert_eq!(face_name(&s, id), "Starscream, Power Hungry");
}
