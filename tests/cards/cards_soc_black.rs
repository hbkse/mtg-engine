//! Behaviour tests for the black Secrets of Strixhaven Commander (SOC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token)
        .map(|o| o.id)
        .collect()
}

fn bolt(s: &GameState, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Changing Loyalty: replicated, the copy goes on another creature and
/// becomes a token; each enchanted creature returns under your control when
/// it dies.
#[test]
fn changing_loyalty_replicated_takes_two_creatures() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .hand(P0, &[CHANGING_LOYALTY, LIGHTNING_BOLT, MURDER]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 1,
    }];
    let before = s.player(P0).mana_pool.total();
    let s = cast(&s, P0, &CHANGING_LOYALTY, vec![Target::Object(giant)], p);
    assert_eq!(before - s.player(P0).mana_pool.total(), 4);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_stack(&s);
    let auras: Vec<(bool, Option<ObjectId>)> = s
        .permanents()
        .filter(|o| o.card.name == "Changing Loyalty")
        .map(|o| (o.card.is_token, o.attached_to))
        .collect();
    assert_eq!(auras.len(), 2);
    assert!(auras.contains(&(false, Some(giant))));
    assert!(auras.contains(&(true, Some(angel))), "{auras:?}");

    let s = resolve_stack(&bolt(&s, giant));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &CHANGING_LOYALTY).is_some());
    let s = play(&s, P0, &MURDER, vec![Target::Object(angel)]);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// It may be cast whenever an instant could be.
#[test]
fn changing_loyalty_has_flash() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[CHANGING_LOYALTY]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&play(
        &s,
        P0,
        &CHANGING_LOYALTY,
        vec![Target::Object(giant)],
    ));
    assert_eq!(
        s.object(bf(&s, P0, &CHANGING_LOYALTY)).unwrap().attached_to,
        Some(giant)
    );
}

/// The Aura and the creature leave together: it still returns. A token
/// doesn't.
#[test]
fn changing_loyalty_looks_back() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .attached(P0, &CHANGING_LOYALTY, P1, &SERRA_ANGEL)
            .hand(P0, &[DAY_OF_JUDGMENT]),
        P0,
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());

    let inkling =
        mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::INKLING_2_1_WHITE_BLACK)
            .unwrap();
    let s = plenty(
        Scenario::new()
            .permanent(P1, inkling)
            .hand(P0, &[CHANGING_LOYALTY, LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let token = tokens(&s, P1)[0];
    let s = resolve_stack(&play(
        &s,
        P0,
        &CHANGING_LOYALTY,
        vec![Target::Object(token)],
    ));
    let s = resolve_stack(&bolt(&s, token));
    assert!(tokens(&s, P0).is_empty() && tokens(&s, P1).is_empty());
}

/// Defiling Daemogoth: 1 life for each creature that connects; at your end
/// step the opponent loses all the life you gained this turn.
#[test]
fn defiling_daemogoth_turns_life_gained_into_a_drain() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[DEFILING_DAEMOGOTH, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[HEALING_SALVE])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let demon = bf(&s, P0, &DEFILING_DAEMOGOTH);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[demon, bears], P1);
    let s = to_declare_blockers(&s);
    let one = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: giant,
            attacker: demon,
        }],
    );
    assert!(apply(&s, one.build(), &ApplyFlags::NONE).is_err(), "menace");
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 13);
    // In the end step, X is counted as the ability resolves (ruling).
    s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    s.players[0].mana_pool.add(ManaType::White, 1);
    let s = cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 25);
    assert_eq!(s.player(P1).life, 13 - 5);
}

#[test]
fn defiling_daemogoth_only_at_your_end_step() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEFILING_DAEMOGOTH])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

fn chirography(level: u32) -> Scenario {
    plenty(
        Scenario::new()
            .battlefield(P0, &[INTERMEDIATE_CHIROGRAPHY, GRIZZLY_BEARS])
            .class_level(P0, &INTERMEDIATE_CHIROGRAPHY, level)
            .battlefield(P1, &[HILL_GIANT])
            .hand(
                P0,
                &[SIGN_IN_BLOOD, SIGN_IN_BLOOD, LIGHTNING_BOLT, LIGHTNING_BOLT],
            )
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    )
}

fn sign_in_blood_on_me(s: &GameState) -> GameState {
    play(s, P0, &SIGN_IN_BLOOD, vec![Target::Player(P0)])
}

#[test]
fn intermediate_chirography_makes_an_inkling_as_it_enters() {
    let s = plenty(Scenario::new().hand(P0, &[INTERMEDIATE_CHIROGRAPHY]), P0).build();
    let s = resolve_stack(&play(&s, P0, &INTERMEDIATE_CHIROGRAPHY, vec![]));
    let t = tokens(&s, P0);
    assert_eq!(t.len(), 1);
    assert_eq!(pt(&s, t[0]), (2, 1));
    assert!(s.has_keyword(t[0], Keyword::Flying));
}

/// Level 2: the first life loss each turn puts one counter, however much
/// life was lost.
#[test]
fn intermediate_chirography_level_two_triggers_once_each_turn() {
    let s = chirography(2).build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = sign_in_blood_on_me(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
    let s = sign_in_blood_on_me(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Ruling: life lost before it reached level 2 was the turn's first.
#[test]
fn intermediate_chirography_level_two_after_a_loss() {
    let s = chirography(1).build();
    let s = sign_in_blood_on_me(&s);
    assert!(s.pending.is_none() && s.stack.is_empty(), "level 1");
    assert!(use_ability(&s, P0, &INTERMEDIATE_CHIROGRAPHY, "Level 3", vec![]).is_err());
    let s =
        resolve_top(&use_ability(&s, P0, &INTERMEDIATE_CHIROGRAPHY, "Level 2", vec![]).unwrap());
    let s = sign_in_blood_on_me(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Level 3: a modified creature (a counter, any Equipment, your Aura) that
/// died under your control makes an Inkling at the end step, the opponent's
/// too; an unmodified one, or one with only the opponent's Aura, doesn't.
#[test]
fn intermediate_chirography_level_three_counts_modified_creatures() {
    let run = |scenario: Scenario| {
        let s = scenario.build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = bolt(&s, bears);
        let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
        tokens(&s, P0).len()
    };
    assert_eq!(run(chirography(3)), 0);
    assert_eq!(
        run(chirography(3).counters(P0, &GRIZZLY_BEARS, CounterKind::from_key("charge"), 1)),
        1
    );
    assert_eq!(
        run(chirography(3).attached(P1, &BONESPLITTER, P0, &GRIZZLY_BEARS)),
        1
    );
    assert_eq!(
        run(chirography(3).attached(P0, &UNHOLY_STRENGTH, P0, &GRIZZLY_BEARS)),
        1
    );
    assert_eq!(
        run(chirography(3).attached(P1, &UNHOLY_STRENGTH, P0, &GRIZZLY_BEARS)),
        0
    );
    // At level 2 there's no such ability.
    assert_eq!(
        run(chirography(2).attached(P0, &UNHOLY_STRENGTH, P0, &GRIZZLY_BEARS)),
        0
    );
}

/// "Under your control": the opponent's modified creature doesn't count; and
/// it's "each end step".
#[test]
fn intermediate_chirography_level_three_on_the_opponents_turn() {
    for (victim, made) in [(GRIZZLY_BEARS, 1), (HILL_GIANT, 0)] {
        let s = chirography(3)
            .active_player(P1)
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
            .build();
        let id = s
            .find_on_battlefield(P0, &victim)
            .or(s.find_on_battlefield(P1, &victim))
            .unwrap();
        let s = act(&s, GameAction::pass(P1));
        let s = bolt(&s, id);
        let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
        assert_eq!(tokens(&s, P0).len(), made);
    }
}

/// Merchant of Venom: the players choose in turn order, the creatures are
/// sacrificed together, and each is a counter.
#[test]
fn merchant_of_venom_grows_with_each_sacrifice() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, TORMODS_CRYPT])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .hand(P0, &[MERCHANT_OF_VENOM]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&play(&s, P0, &MERCHANT_OF_VENOM, vec![]));
    let merchant = bf(&s, P0, &MERCHANT_OF_VENOM);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, merchant), (3, 3));
    // Any permanent, not only a creature.
    let s = use_ability(&s, P0, &TORMODS_CRYPT, "Exile", vec![Target::Player(P1)]).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, merchant), (4, 4));
}

/// Alone, it must sacrifice itself.
#[test]
fn merchant_of_venom_can_be_its_own_victim() {
    let s = plenty(Scenario::new().hand(P0, &[MERCHANT_OF_VENOM]), P0).build();
    let s = resolve_stack(&play(&s, P0, &MERCHANT_OF_VENOM, vec![]));
    assert!(s.find_in_graveyard(P0, &MERCHANT_OF_VENOM).is_some());
}

/// Ominous Harvest: a copy for each permanent put into a graveyard from the
/// battlefield this turn, whoever's, each with its own target.
#[test]
fn ominous_harvest_gravestorm() {
    let inkling =
        mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::INKLING_2_1_WHITE_BLACK)
            .unwrap();
    let s = plenty(
        Scenario::new()
            .permanent(P0, inkling)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[OMINOUS_HARVEST, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let token = tokens(&s, P0)[0];
    let s = bolt(&bolt(&s, giant), token);
    let mut s = cast(
        &s,
        P0,
        &OMINOUS_HARVEST,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let mut new_targets = 0;
    while !(s.stack.is_empty() && s.pending.is_none()) {
        s = if s.pending.is_some() {
            new_targets += 1;
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(new_targets, 2);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 2));
}

fn sanguinist(scenario: Scenario) -> Scenario {
    plenty(
        scenario
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[STENSIAN_SANGUINIST_EXSANGUINATE, GRIZZLY_BEARS]),
        P0,
    )
}

/// Attack with Grizzly Bears, the trigger targeting `target`.
fn sanguinist_attack(s: &GameState, target: ObjectId) -> GameState {
    let bears = bf(s, P0, &GRIZZLY_BEARS);
    let s = attack(s, P0, &[bears], P1);
    resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]))
}

/// Stensian Sanguinist: the target gains deathtouch, and its combat damage
/// to a player prepares the Sanguinist; Exsanguinate then drains X.
#[test]
fn stensian_sanguinist_is_prepared_by_the_creatures_damage() {
    let s = sanguinist(Scenario::new()).build();
    let vampire = bf(&s, P0, &STENSIAN_SANGUINIST_EXSANGUINATE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = sanguinist_attack(&s, bears);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(!is_prepared(&s, vampire));
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(is_prepared(&s, vampire));
    s.players[0].mana_pool.add(ManaType::Black, 5);
    let copy = prepared_copy(&s, vampire);
    let s = act(&s, GameAction::cast(P0, copy).x(3).build());
    assert!(!is_prepared(&s, vampire));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 15));
}

/// Another creature's damage doesn't count.
#[test]
fn stensian_sanguinist_watches_only_its_target() {
    let s = sanguinist(Scenario::new().battlefield(P1, &[HILL_GIANT])).build();
    let vampire = bf(&s, P0, &STENSIAN_SANGUINIST_EXSANGUINATE);
    let giant = bf(&s, P1, &HILL_GIANT);
    for other in [vampire, giant] {
        let s = sanguinist_attack(&s, other);
        assert!(s.has_keyword(other, Keyword::Deathtouch));
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.player(P1).life, 18);
        assert!(!is_prepared(&s, vampire));
    }
}

/// The creature tramples over a blocker and dies from the same combat
/// damage: it still dealt combat damage to a player.
#[test]
fn stensian_sanguinist_sees_the_damage_of_a_creature_that_dies() {
    let s = sanguinist(Scenario::new().battlefield(P1, &[HILL_GIANT]).attached(
        P0,
        &RANCOR,
        P0,
        &GRIZZLY_BEARS,
    ))
    .build();
    let vampire = bf(&s, P0, &STENSIAN_SANGUINIST_EXSANGUINATE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&sanguinist_attack(&s, bears));
    let s = block(&s, P1, giant, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.player(P1).life < 20);
    assert!(is_prepared(&s, vampire));
}

/// "This combat": its damage in a later combat of the same turn doesn't
/// count (deathtouch lasts the turn).
#[test]
fn stensian_sanguinist_watches_only_this_combat() {
    let s = sanguinist(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[RELENTLESS_ASSAULT]),
    )
    .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 5)
    .build();
    let vampire = bf(&s, P0, &STENSIAN_SANGUINIST_EXSANGUINATE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&sanguinist_attack(&s, bears));
    let s = block(&s, P1, giant, bears);
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(!is_prepared(&s, vampire), "blocked");
    assert_eq!(s.player(P1).life, 20);
    s.players[0].mana_pool.add(ManaType::Red, 4);
    let s = to_declare_attackers(&play(&s, P0, &RELENTLESS_ASSAULT, vec![]));
    let s = sanguinist_attack(&s, vampire);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 13);
    assert!(!is_prepared(&s, vampire));
}

/// Coercive Impetus: the creature gets +1/+1 and is goaded while the Aura is
/// on it; when it attacks, the Aura's controller draws and loses 1 life.
#[test]
fn coercive_impetus_goads_and_draws() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[COERCIVE_IMPETUS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &COERCIVE_IMPETUS, vec![Target::Object(giant)]);
    assert_eq!(pt(&s, giant), (4, 4));
    assert_eq!(s.goaders(giant), vec![P0]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&attack(&s, P1, &[giant], P0));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P0).life, 19);
    // Still goaded on its next turn, past the Aura's controller's.
    let s = advance_until(&s, |s| {
        s.turn.number > 3
            && matches!(s.pending, Some(Decision::DeclareAttackers { player, .. }) if player == P1)
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
}
