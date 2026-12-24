//! Behaviour tests for the black Final Fantasy (FIN) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A triggered ability waiting for its targets gets them.
fn target_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    choose_targets(s, P0, targets)
}

/// Targets player 1 with a triggered ability if it asks (a lone opponent
/// may be chosen automatically).
fn target_opponent(s: &GameState) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        target_trigger(s, vec![Target::Player(P1)])
    } else {
        s.clone()
    }
}

/// Player `p` kills `creature` with a Lightning Bolt (they need {R} in
/// their pool and the Bolt in hand).
fn bolt(s: &GameState, p: PlayerId, creature: ObjectId) -> GameState {
    cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![Target::Object(creature)],
        Payment::from_pool(),
    )
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Ahriman: "{3}, Sacrifice another creature or artifact: Draw a card."
#[test]
fn ahriman_sacrifices_another_creature_or_artifact_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[AHRIMAN, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .library(P0, &[SWAMP, SWAMP])
        .build();
    let ahriman = s.find_on_battlefield(P0, &AHRIMAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let draw = ability_index(&s, ahriman, "Sacrifice another");
    let with = |victim| {
        let mut payment = Payment::from_pool();
        payment.additional = vec![AdditionalCost::Sacrifice(victim)];
        payment
    };
    assert!(
        activate(&s, P0, ahriman, draw, vec![], with(ahriman)).is_err(),
        "another creature or artifact, not Ahriman itself"
    );
    let s = resolve_top(&activate(&s, P0, ahriman, draw, vec![], with(bear)).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.has_keyword(ahriman, Keyword::Flying));
    assert!(s.has_keyword(ahriman, Keyword::Deathtouch));
}

/// Al Bhed Salvagers: "Whenever this creature or another creature or
/// artifact you control dies, target opponent loses 1 life and you gain 1
/// life."
#[test]
fn al_bhed_salvagers_drain_when_your_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[AL_BHED_SALVAGERS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let salvagers = s.find_on_battlefield(P0, &AL_BHED_SALVAGERS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Another creature you control.
    let s = resolve_top(&bolt(&s, P0, bear));
    let s = resolve_top(&target_opponent(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    // An opponent's creature: nothing.
    let s = resolve_top(&bolt(&s, P0, angel));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some() || s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    // The Salvagers themselves.
    let s = resolve_top(&bolt(&s, P0, salvagers));
    let s = resolve_top(&target_opponent(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Dark Confidant: "At the beginning of your upkeep, reveal the top card
/// of your library and put that card into your hand. You lose life equal
/// to its mana value."
#[test]
fn dark_confidant_loses_life_equal_to_mana_value() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::Untap)
        .battlefield(P0, &[DARK_CONFIDANT])
        .library(P0, &[SERRA_ANGEL, SWAMP])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 15, "Serra Angel has mana value 5");
}

/// Demon Wall: a Defender that, with a counter on it, can attack; "{5}{B}:
/// Put two +1/+1 counters on this creature."
#[test]
fn demon_wall_attacks_once_it_has_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMON_WALL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let wall = s.find_on_battlefield(P0, &DEMON_WALL).unwrap();
    assert!(s.has_keyword(wall, Keyword::Menace));
    let no_counters = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. })) || s.turn.step == Step::End
    });
    assert!(
        !matches!(no_counters.pending, Some(Decision::DeclareAttackers { .. }))
            || apply(
                &no_counters,
                GameAction::declare_attackers(
                    P0,
                    vec![AttackDeclaration {
                        attacker: wall,
                        target: AttackTarget::Player(P1),
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err(),
        "a Defender can't attack without a counter"
    );
    let grow = ability_index(&s, wall, "Put two +1/+1 counters");
    let s = resolve_top(&activate(&s, P0, wall, grow, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, wall), 2);
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[wall], P1);
    assert!(s.object(wall).unwrap().tapped, "it attacks");
}

/// Evil Reawakened: "Return target creature card from your graveyard to
/// the battlefield with two additional +1/+1 counters on it."
#[test]
fn evil_reawakened_returns_a_creature_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[EVIL_REAWAKENED])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EVIL_REAWAKENED,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "only your own graveyard"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EVIL_REAWAKENED,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, bear), 2);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

/// Fight On!: "Return up to two target creature cards from your graveyard
/// to your hand."
#[test]
fn fight_on_returns_up_to_two_creature_cards() {
    let s = Scenario::new()
        .hand(P0, &[FIGHT_ON])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FIGHT_ON,
            vec![Target::Object(swamp)],
            Payment::from_pool()
        )
        .is_err(),
        "a land card isn't a creature card"
    );
    let two = resolve_top(&cast(
        &s,
        P0,
        &FIGHT_ON,
        vec![Target::Object(bear), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(two.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(two.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let one = resolve_top(&cast(
        &s,
        P0,
        &FIGHT_ON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(one.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(one.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Hecteyes: "When this creature enters, each opponent discards a card."
#[test]
fn hecteyes_makes_each_opponent_discard() {
    let s = Scenario::new()
        .hand(P0, &[HECTEYES])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &HECTEYES, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.player(P1).hand.is_empty());
}

/// Deadly Embrace: "Destroy target creature an opponent controls. Then
/// draw a card for each creature that died this turn."
#[test]
fn deadly_embrace_draws_for_each_creature_that_died() {
    let s = Scenario::new()
        .hand(P0, &[DEADLY_EMBRACE, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[SWAMP; 4])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEADLY_EMBRACE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's creature only"
    );
    // A creature dies earlier this turn.
    let s = resolve_top(&bolt(&s, P0, bear));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADLY_EMBRACE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "one earlier death and the Angel"
    );
}

/// Ardyn, the Usurper: "Demons you control have menace, lifelink, and
/// haste." and "Starscourge — At the beginning of combat on your turn,
/// exile up to one target creature card from a graveyard. If you exiled a
/// card this way, create a token that's a copy of that card, except it's a
/// 5/5 black Demon."
#[test]
fn ardyn_starscourge_copies_a_creature_card_as_a_demon() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDYN_THE_USURPER])
        .graveyard(P1, &[BEAR_CUB])
        .graveyard(P0, &[SWAMP])
        .build();
    let ardyn = s.find_on_battlefield(P0, &ARDYN_THE_USURPER).unwrap();
    assert!(
        !s.has_keyword(ardyn, Keyword::Menace),
        "Ardyn isn't a Demon"
    );
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let at_combat = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        apply(
            &at_combat,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(swamp)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card isn't a creature card"
    );
    let with_target = resolve_top(&target_trigger(&at_combat, vec![Target::Object(bear)]));
    assert!(with_target.find_in_graveyard(P1, &BEAR_CUB).is_none());
    let demon = with_target.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(with_target.object(demon).unwrap().card.is_token);
    assert_eq!(
        (with_target.power(demon), with_target.toughness(demon)),
        (Some(5), Some(5))
    );
    let chars = with_target.characteristics(demon).unwrap();
    assert_eq!(chars.colors, vec![Color::Black]);
    assert!(chars.has_subtype("Demon") && !chars.has_subtype("Bear"));
    for keyword in [Keyword::Menace, Keyword::Lifelink, Keyword::Haste] {
        assert!(with_target.has_keyword(demon, keyword), "{keyword:?}");
    }
    // Up to one: with no target nothing is exiled or created.
    let without = resolve_top(&target_trigger(&at_combat, vec![]));
    assert!(without.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(without.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Ardyn: the token is a Demon creature instead of its other types (an
/// artifact creature card's copy is not an artifact).
#[test]
fn ardyn_starscourge_token_is_only_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDYN_THE_USURPER])
        .graveyard(P1, &[ORNITHOPTER])
        .build();
    let card = s.find_in_graveyard(P1, &ORNITHOPTER).unwrap();
    let at_combat = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&target_trigger(&at_combat, vec![Target::Object(card)]));
    let token = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let chars = s.characteristics(token).unwrap();
    assert_eq!(chars.types, vec![CardType::Creature]);
}

/// Cecil, Dark Knight: "Whenever Cecil deals damage, you lose that much
/// life. Then if your life total is less than or equal to half your
/// starting life total, untap Cecil and transform it."
#[test]
fn cecil_dark_knight_transforms_at_half_life() {
    let hit = |life: i32| {
        let s = Scenario::new()
            .battlefield(P0, &[CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN])
            .life(P0, life)
            .build();
        let cecil = s
            .find_on_battlefield(P0, &CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN)
            .unwrap();
        resolve_top(&hit_unblocked(&s, cecil))
    };
    // 2 damage: 13 -> 11 is above half of 20.
    let s = hit(13);
    assert_eq!((s.player(P0).life, s.player(P1).life), (11, 18));
    let cecil = s
        .find_on_battlefield(P0, &CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN)
        .unwrap();
    assert_eq!(face_name(&s, cecil), "Cecil, Dark Knight");
    assert!(s.object(cecil).unwrap().tapped);
    // 12 -> 10 is exactly half: untap and transform.
    let s = hit(12);
    assert_eq!(s.player(P0).life, 10);
    let cecil = s
        .find_on_battlefield(P0, &CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN)
        .unwrap();
    assert_eq!(face_name(&s, cecil), "Cecil, Redeemed Paladin");
    assert!(!s.object(cecil).unwrap().tapped, "untapped by the trigger");
    assert_eq!((s.power(cecil), s.toughness(cecil)), (Some(4), Some(4)));
    assert!(s.has_keyword(cecil, Keyword::Lifelink));
}

/// Cecil, Dark Knight: "Whenever Cecil deals damage" triggers once for all
/// the damage it deals at once (rules 120.4d, 603.2c): double-blocked, it
/// deals 1 to each blocker and the one trigger loses 2 life.
#[test]
fn cecil_dark_knight_triggers_once_for_simultaneous_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN])
        .battlefield(P1, &[ORNITHOPTER, ORNITHOPTER])
        .life(P0, 12)
        .build();
    let cecil = s
        .find_on_battlefield(P0, &CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN)
        .unwrap();
    let blockers = s.find_all_on_battlefield(P1, &ORNITHOPTER);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cecil], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = blockers
        .iter()
        .map(|&blocker| BlockDeclaration {
            blocker,
            attacker: cecil,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "one trigger for both blockers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 10);
    let cecil = s
        .find_on_battlefield(P0, &CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN)
        .unwrap();
    assert_eq!(face_name(&s, cecil), "Cecil, Redeemed Paladin");
}

/// Cecil, Redeemed Paladin: "Whenever Cecil attacks, other attacking
/// creatures gain indestructible until end of turn."
#[test]
fn cecil_redeemed_paladin_protects_the_other_attackers() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let cecil = s
        .find_on_battlefield(P0, &CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cecil, bear], P1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(!s.has_keyword(cecil, Keyword::Indestructible));
}

/// Fang, Fearless l'Cie: "Whenever one or more cards leave your graveyard,
/// you draw a card and you lose 1 life. This ability triggers only once
/// each turn."
#[test]
fn fang_draws_once_each_turn_when_cards_leave_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[FANG_FEARLESS_LCIE])
        .hand(P0, &[FIGHT_ON, FIGHT_ON])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .library(P0, &[SWAMP; 4])
        .mana(P0, ManaType::Black, 6)
        .build();
    let grave = s.player(P0).graveyard.clone();
    // Two cards leave together: one trigger.
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIGHT_ON,
        vec![Target::Object(grave[0]), Target::Object(grave[1])],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    // One Fight On! cast, two cards returned, one drawn.
    assert_eq!(s.player(P0).hand.len(), 1 + 2 + 1);
    // A second time the same turn: nothing.
    let grave = s.player(P0).graveyard.clone();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIGHT_ON,
        vec![Target::Object(grave[0])],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 4 + 1 - 1);
}

/// Gaius van Baelsar: "When Gaius van Baelsar enters, choose one — Each
/// player sacrifices a creature token of their choice. / Each player
/// sacrifices a nontoken creature of their choice. / Each player
/// sacrifices an enchantment of their choice."
#[test]
fn gaius_van_baelsar_each_player_sacrifices() {
    let goblin = || CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1);
    let with_mode = |mode: usize| {
        let s = Scenario::new()
            .hand(P0, &[GAIUS_VAN_BAELSAR])
            .battlefield(P0, &[BEAR_CUB, DARK_TUTELAGE])
            .battlefield(P1, &[SERRA_ANGEL, DARK_TUTELAGE])
            .permanent(P0, goblin())
            .permanent(P1, goblin())
            .mana(P0, ManaType::Black, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GAIUS_VAN_BAELSAR,
            vec![],
            Payment::from_pool(),
        ));
        assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
        resolve_top(&option(&s, P0, mode))
    };
    // Tokens: each player's Goblin goes.
    let s = with_mode(0);
    assert!(s.find_on_battlefield_named(P0, "Goblin Token").is_none());
    assert!(s.find_on_battlefield_named(P1, "Goblin Token").is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // Nontoken creatures: the opponent's only one; ours is of our choice.
    let s = with_mode(1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &GAIUS_VAN_BAELSAR).is_some());
    assert!(s.find_on_battlefield_named(P0, "Goblin Token").is_some());
    assert!(s.find_on_battlefield_named(P1, "Goblin Token").is_some());
    // Enchantments.
    let s = with_mode(2);
    assert!(s.find_on_battlefield(P0, &DARK_TUTELAGE).is_none());
    assert!(s.find_on_battlefield(P1, &DARK_TUTELAGE).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Jecht, Reluctant Guardian: "Whenever Jecht deals combat damage to a
/// player, you may exile it, then return it to the battlefield
/// transformed under its owner's control." Braska's Final Aeon: "I, II —
/// Jecht Beam — Each opponent discards a card and you draw a card."
#[test]
fn jecht_transforms_into_braskas_final_aeon() {
    let s = Scenario::new()
        .battlefield(P0, &[JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON])
        .hand(P1, &[BEAR_CUB])
        .library(P0, &[SWAMP; 4])
        .build();
    let jecht = s
        .find_on_battlefield(P0, &JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON)
        .unwrap();
    assert!(s.has_keyword(jecht, Keyword::Menace));
    let s = hit_unblocked(&s, jecht);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    // Declined: it stays.
    let declined = option(&s, P0, 0);
    let still = declined
        .find_on_battlefield(P0, &JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON)
        .unwrap();
    assert_eq!(face_name(&declined, still), "Jecht, Reluctant Guardian");
    // Accepted: it returns as the Saga; chapter I triggers.
    let s = option(&s, P0, 1);
    let aeon = s
        .find_on_battlefield(P0, &JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON)
        .unwrap();
    assert_eq!(face_name(&s, aeon), "Braska's Final Aeon");
    assert_eq!((s.power(aeon), s.toughness(aeon)), (Some(7), Some(7)));
    assert!(s.has_keyword(aeon, Keyword::Menace));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "Jecht Beam");
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Braska's Final Aeon: "III — Ultimate Jecht Shot — Each opponent
/// sacrifices two creatures of their choice."
#[test]
fn braskas_final_aeon_chapter_three_makes_them_sacrifice_two() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON])
        .counters(
            P0,
            &JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON,
            CounterKind::lore(),
            1,
        )
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, SERRA_ANGEL])
        .step(Step::Draw)
        .build();
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "they choose which two");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P1, vec![bear, angel]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 1);
    // The Saga is sacrificed after its last chapter.
    assert!(
        s.find_on_battlefield(P0, &JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON)
            .is_none()
    );
}

/// Kain, Traitorous Dragoon: "Jump — During your turn, Kain has flying."
/// "Whenever Kain deals combat damage to a player, that player gains
/// control of Kain. If they do, you draw that many cards, create that many
/// tapped Treasure tokens, then lose that much life."
#[test]
fn kain_gives_himself_away_for_cards_and_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[KAIN_TRAITOROUS_DRAGOON])
        .library(P0, &[SWAMP; 4])
        .build();
    let kain = s.find_on_battlefield(P0, &KAIN_TRAITOROUS_DRAGOON).unwrap();
    assert!(s.has_keyword(kain, Keyword::Flying), "during your turn");
    let s = hit_unblocked(&s, kain);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let kain = s.find_on_battlefield(P1, &KAIN_TRAITOROUS_DRAGOON).unwrap();
    assert!(
        s.find_on_battlefield(P0, &KAIN_TRAITOROUS_DRAGOON)
            .is_none()
    );
    assert_eq!(s.player(P0).hand.len(), 2, "draw that many cards");
    assert_eq!(s.player(P0).life, 18, "then lose that much life");
    let treasures: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token" && o.controller == P0)
        .collect();
    assert_eq!(treasures.len(), 2);
    assert!(treasures.iter().all(|t| t.tapped));
    // It's P1's turn-only flyer now: not flying during P0's turn.
    assert!(!s.has_keyword(kain, Keyword::Flying));
}

/// Kain's Jump only works during its controller's turn.
#[test]
fn kain_has_no_flying_on_the_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KAIN_TRAITOROUS_DRAGOON])
        .active_player(P1)
        .build();
    let kain = s.find_on_battlefield(P0, &KAIN_TRAITOROUS_DRAGOON).unwrap();
    assert!(!s.has_keyword(kain, Keyword::Flying));
}

/// Malboro: "Bad Breath — When this creature enters, each opponent
/// discards a card, loses 2 life, and exiles the top three cards of their
/// library."
#[test]
fn malboro_bad_breath() {
    let s = Scenario::new()
        .hand(P0, &[MALBORO])
        .hand(P1, &[BEAR_CUB])
        .library(P1, &[SWAMP; 5])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &MALBORO, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P1).library.len(), 2);
    let exiled = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().owner == P1)
        .count();
    assert_eq!(exiled, 3);
}

/// Malboro: "Swampcycling {2}".
#[test]
fn malboro_swampcycles() {
    let s = Scenario::new()
        .hand(P0, &[MALBORO])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let malboro = s.find_in_hand(P0, &MALBORO).unwrap();
    let index = s
        .abilities_of(malboro)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, malboro, index, vec![], Payment::from_pool()).unwrap());
    let s = match s.pending {
        Some(_) => {
            let swamp = s
                .player(P0)
                .library
                .iter()
                .copied()
                .find(|id| s.object(*id).unwrap().card.name == "Swamp")
                .unwrap();
            choose(&s, P0, vec![swamp])
        }
        None => s,
    };
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &MALBORO).is_some());
}

/// Namazu Trader: "When this creature enters, you lose 1 life and create a
/// Treasure token."
#[test]
fn namazu_trader_enters_for_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[NAMAZU_TRADER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &NAMAZU_TRADER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Namazu Trader: "Whenever this creature attacks, you may sacrifice
/// another creature or artifact. If you do, surveil 2."
#[test]
fn namazu_trader_attacks_and_may_sacrifice_to_surveil() {
    let start = || {
        Scenario::new()
            .battlefield(P0, &[NAMAZU_TRADER, BEAR_CUB])
            .library(P0, &[SWAMP, FOREST, PLAINS])
            .build()
    };
    let s = start();
    let trader = s.find_on_battlefield(P0, &NAMAZU_TRADER).unwrap();
    let attacked = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attacked = attack(&attacked, P0, &[trader], P1);
    let attacked = resolve_top(&attacked);
    assert!(attacked.pending.is_some(), "asks whether to sacrifice");
    // Declining: no sacrifice, no surveil.
    let declined = choose(&attacked, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(declined.pending.is_none(), "no surveil");
    // Sacrificing the Bear: surveil 2.
    let bear = attacked.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let paid = choose(&attacked, P0, vec![bear]);
    assert!(paid.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(matches!(
        paid.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Overkill: "Target creature gets -0/-9999 until end of turn."
#[test]
fn overkill_shrinks_toughness() {
    let s = Scenario::new()
        .hand(P0, &[OVERKILL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERKILL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Phantom Train: "Sacrifice another artifact or creature: Put a +1/+1
/// counter on this Vehicle. It becomes a Spirit artifact creature in
/// addition to its other types until end of turn."
#[test]
fn phantom_train_becomes_a_creature_by_sacrificing() {
    let s = Scenario::new()
        .battlefield(P0, &[PHANTOM_TRAIN, BEAR_CUB])
        .build();
    let train = s.find_on_battlefield(P0, &PHANTOM_TRAIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.characteristics(train).unwrap().is_creature());
    let index = ability_index(&s, train, "Sacrifice another");
    let with = |victim| Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, train, index, vec![], with(train)).is_err(),
        "another artifact or creature"
    );
    let s = resolve_top(&activate(&s, P0, train, index, vec![], with(bear)).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let chars = s.characteristics(train).unwrap();
    assert!(chars.is_creature() && chars.has_subtype("Spirit") && chars.has_subtype("Vehicle"));
    assert_eq!((s.power(train), s.toughness(train)), (Some(5), Some(5)));
    assert!(s.has_keyword(train, Keyword::Trample));
    // Until end of turn: next turn it's a plain Vehicle again (the counter
    // stays).
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.characteristics(train).unwrap().is_creature());
    assert_eq!(plus_counters(&s, train), 1);
}

/// Poison the Waters: "Choose one — All creatures get -1/-1 until end of
/// turn. / Target player reveals their hand. You choose an artifact or
/// creature card from it. That player discards that card."
#[test]
fn poison_the_waters_both_modes() {
    let s = Scenario::new()
        .hand(P0, &[POISON_THE_WATERS])
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let shrink = resolve_top(&cast_mode(
        &s,
        P0,
        &POISON_THE_WATERS,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(shrink.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(shrink.toughness(bear), Some(1));
    assert_eq!(
        shrink.toughness(angel),
        Some(3),
        "all creatures, yours and theirs"
    );
    let discard = resolve_top(&cast_mode(
        &s,
        P0,
        &POISON_THE_WATERS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    let hand_bear = discard.find_in_hand(P1, &BEAR_CUB).unwrap();
    let discard = choose(&discard, P0, vec![hand_bear]);
    assert!(discard.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(discard.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(
        discard.find_in_hand(P1, &SWAMP).is_some(),
        "a land isn't a choice"
    );
}

/// Qutrub Forayer: "When this creature enters, choose one — Destroy target
/// creature that was dealt damage this turn. / Exile up to two target
/// cards from a single graveyard."
#[test]
fn qutrub_forayer_destroys_a_damaged_creature() {
    let s = Scenario::new()
        .hand(P0, &[QUTRUB_FORAYER, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&bolt(&s, P0, angel));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "4 toughness"
    );
    let s = resolve_top(&cast(&s, P0, &QUTRUB_FORAYER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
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
        "the Bear wasn't dealt damage"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Qutrub Forayer's second mode: up to two cards from a single graveyard.
#[test]
fn qutrub_forayer_exiles_two_cards_from_a_single_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[QUTRUB_FORAYER])
        .graveyard(P0, &[SWAMP])
        .graveyard(P1, &[SERRA_ANGEL, BEAR_CUB, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &QUTRUB_FORAYER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let mine = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine), Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "two graveyards"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Object(bear)],
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P1, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

/// Resentful Revelation: "Look at the top three cards of your library. Put
/// one of them into your hand and the rest into your graveyard. Flashback
/// {6}{B}"
#[test]
fn resentful_revelation_and_its_flashback() {
    let s = Scenario::new()
        .hand(P0, &[RESENTFUL_REVELATION])
        .library(P0, &[SERRA_ANGEL, BEAR_CUB, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 9)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESENTFUL_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    // Flashback from the graveyard, then exiled.
    let card = s.find_in_graveyard(P0, &RESENTFUL_REVELATION).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "only with flashback"
    );
    let s = cast_from(&s, P0, card, vec![], flashback).unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "chooses again");
    let last = s.player(P0).library[0];
    let s = choose(&s, P0, vec![last]);
    assert!(s.find_in_graveyard(P0, &RESENTFUL_REVELATION).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Resentful Revelation")
    );
}

/// Sephiroth's Intervention: "Destroy target creature. You gain 2 life."
#[test]
fn sephiroths_intervention_destroys_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[SEPHIROTHS_INTERVENTION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEPHIROTHS_INTERVENTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Seymour Flux: "At the beginning of your upkeep, you may pay 1 life. If
/// you do, draw a card and put a +1/+1 counter on Seymour Flux."
#[test]
fn seymour_flux_pays_life_for_cards_and_counters() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::Untap)
        .battlefield(P0, &[SEYMOUR_FLUX])
        .library(P0, &[SWAMP; 5])
        .build();
    let flux = s.find_on_battlefield(P0, &SEYMOUR_FLUX).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "asks whether to pay 1 life");
    let paid = pay(&s, P0, Some(Payment::default()));
    assert_eq!(paid.player(P0).life, 19);
    assert_eq!(paid.player(P0).hand.len(), 1);
    assert_eq!(plus_counters(&paid, flux), 1);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.player(P0).hand.is_empty());
    assert_eq!(plus_counters(&declined, flux), 0);
}

/// Shambling Cie'th: "This creature enters tapped." "Whenever you cast a
/// noncreature spell, you may pay {B}. If you do, return this card from
/// your graveyard to your hand."
#[test]
fn shambling_cieth_returns_from_the_graveyard_for_b() {
    let s = Scenario::new()
        .graveyard(P0, &[SHAMBLING_CIETH])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "asks whether to pay {{B}}");
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_graveyard(P0, &SHAMBLING_CIETH).is_some());
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let paid = resolve_top(&paid);
    assert!(paid.find_in_hand(P0, &SHAMBLING_CIETH).is_some());
}

/// Shambling Cie'th enters tapped; a creature spell doesn't bring it back.
#[test]
fn shambling_cieth_enters_tapped_and_ignores_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[SHAMBLING_CIETH, AHRIMAN])
        .graveyard(P0, &[SHAMBLING_CIETH])
        .mana(P0, ManaType::Black, 6)
        .build();
    let hand_cieth = s.find_in_hand(P0, &SHAMBLING_CIETH).unwrap();
    let s = resolve_top(&cast_from(&s, P0, hand_cieth, vec![], Payment::from_pool()).unwrap());
    let cieth = s.find_on_battlefield(P0, &SHAMBLING_CIETH).unwrap();
    assert!(s.object(cieth).unwrap().tapped);
    let s = cast(&s, P0, &AHRIMAN, vec![], Payment::from_pool());
    assert!(s.pending.is_none(), "no trigger for a creature spell");
    assert_eq!(s.stack.len(), 1);
}

/// Shinra Reinforcements: "When this creature enters, mill three cards and
/// you gain 3 life."
#[test]
fn shinra_reinforcements_mills_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[SHINRA_REINFORCEMENTS])
        .library(P0, &[SWAMP; 5])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHINRA_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).life, 23);
}

/// Tonberry: "This creature enters tapped with a stun counter on it."
/// "Chef's Knife — During your turn, this creature has first strike and
/// deathtouch."
#[test]
fn tonberry_enters_stunned_and_has_first_strike_on_your_turn() {
    let s = Scenario::new()
        .hand(P0, &[TONBERRY])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TONBERRY, vec![], Payment::from_pool()));
    let tonberry = s.find_on_battlefield(P0, &TONBERRY).unwrap();
    assert!(s.object(tonberry).unwrap().tapped);
    assert_eq!(
        s.object(tonberry)
            .unwrap()
            .counter(&CounterKind::Named("stun".to_string())),
        1
    );
    assert!(s.has_keyword(tonberry, Keyword::FirstStrike));
    assert!(s.has_keyword(tonberry, Keyword::Deathtouch));
    let theirs = Scenario::new()
        .battlefield(P0, &[TONBERRY])
        .active_player(P1)
        .build();
    let tonberry = theirs.find_on_battlefield(P0, &TONBERRY).unwrap();
    assert!(!theirs.has_keyword(tonberry, Keyword::FirstStrike));
    assert!(!theirs.has_keyword(tonberry, Keyword::Deathtouch));
}

/// Undercity Dire Rat: "Rat Tail — When this creature dies, create a
/// Treasure token."
#[test]
fn undercity_dire_rat_leaves_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERCITY_DIRE_RAT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rat = s.find_on_battlefield(P0, &UNDERCITY_DIRE_RAT).unwrap();
    let s = resolve_top(&bolt(&s, P0, rat));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Vayne's Treachery: "Kicker—Sacrifice an artifact or creature. Target
/// creature gets -2/-2 until end of turn. If this spell was kicked, that
/// creature gets -6/-6 until end of turn instead."
#[test]
fn vaynes_treachery_kicked_by_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VAYNES_TREACHERY])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let kicked = Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(bear),
        ],
        ..Payment::tap(&swamps)
    };
    let k = resolve_top(&cast(
        &s,
        P0,
        &VAYNES_TREACHERY,
        vec![Target::Object(angel)],
        kicked,
    ));
    assert!(k.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(k.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "-6/-6");
    let n = resolve_top(&cast(
        &s,
        P0,
        &VAYNES_TREACHERY,
        vec![Target::Object(angel)],
        Payment::tap(&swamps),
    ));
    assert_eq!(n.toughness(angel), Some(2), "-2/-2");
    assert!(n.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

fn treasure() -> CardDefinition {
    CardDefinition::artifact_token("Treasure", &["Treasure"])
}

/// Sidequest: Hunt the Mark: "When this enchantment enters, destroy up to
/// one target creature."
#[test]
fn sidequest_hunt_the_mark_destroys_up_to_one_creature() {
    let s = Scenario::new()
        .hand(P0, &[SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cast_it = resolve_top(&cast(
        &s,
        P0,
        &SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK,
        vec![],
        Payment::from_pool(),
    ));
    let destroyed = resolve_top(&target_trigger(&cast_it, vec![Target::Object(angel)]));
    assert!(destroyed.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let none = resolve_top(&target_trigger(&cast_it, vec![]));
    assert!(none.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Sidequest: Hunt the Mark: "At the beginning of your end step, if a
/// creature died under an opponent's control this turn, create a Treasure
/// token. Then if you control three or more Treasures, transform this
/// enchantment."
#[test]
fn sidequest_hunt_the_mark_makes_treasure_and_transforms() {
    let start = |treasures: usize| {
        let mut scenario = Scenario::new()
            .battlefield(
                P0,
                &[SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK, BEAR_CUB],
            )
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1);
        for _ in 0..treasures {
            scenario = scenario.permanent(P0, treasure());
        }
        scenario.build()
    };
    let to_end_step =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some());
    let count = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token" && o.controller == P0)
            .count()
    };
    // An opponent's creature died, two Treasures already: the third
    // transforms it.
    let s = start(2);
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(their_bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&to_end_step(&s));
    assert_eq!(count(&s), 3);
    let quest = s
        .find_on_battlefield(P0, &SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK)
        .unwrap();
    assert_eq!(face_name(&s, quest), "Yiazmat, Ultimate Mark");
    assert_eq!((s.power(quest), s.toughness(quest)), (Some(5), Some(6)));
    // Only one Treasure before: it stays an enchantment.
    let s = start(1);
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(their_bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&to_end_step(&s));
    assert_eq!(count(&s), 2);
    let quest = s
        .find_on_battlefield(P0, &SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK)
        .unwrap();
    assert_eq!(face_name(&s, quest), "Sidequest: Hunt the Mark");
    // Nothing died: no Treasure (the intervening "if").
    let s = start(2);
    let s = to_end_step(&s);
    assert!(s.stack.is_empty());
    assert_eq!(count(&s), 2);
    // Your own creature dying isn't "under an opponent's control".
    let s = start(2);
    let my_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(my_bear)],
        Payment::from_pool(),
    ));
    let s = to_end_step(&s);
    assert!(s.stack.is_empty());
    assert_eq!(count(&s), 2);
}

/// Yiazmat, Ultimate Mark: "{1}{B}, Sacrifice another creature or
/// artifact: Yiazmat gains indestructible until end of turn. Tap it."
#[test]
fn yiazmat_sacrifices_for_indestructible_and_taps() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let yiazmat = s
        .find_on_battlefield(P0, &SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, yiazmat, "Sacrifice another");
    let with = |victim| {
        let mut payment = Payment::from_pool();
        payment.additional = vec![AdditionalCost::Sacrifice(victim)];
        payment
    };
    assert!(
        activate(&s, P0, yiazmat, index, vec![], with(yiazmat)).is_err(),
        "another creature or artifact"
    );
    assert!(!s.has_keyword(yiazmat, Keyword::Indestructible));
    let s = resolve_top(&activate(&s, P0, yiazmat, index, vec![], with(bear)).unwrap());
    assert!(s.has_keyword(yiazmat, Keyword::Indestructible));
    assert!(s.object(yiazmat).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Summon: Anima: "I, II, III — Pain — You draw a card and you lose 1
/// life." "IV — Oblivion — Each opponent sacrifices a creature of their
/// choice and loses 3 life." "Menace"
#[test]
fn summon_anima_chapters() {
    let start = |extra_lore: u32| {
        Scenario::new()
            .battlefield(P0, &[SUMMON_ANIMA])
            .counters(P0, &SUMMON_ANIMA, CounterKind::lore(), extra_lore)
            .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
            .library(P0, &[SWAMP; 4])
            .step(Step::Draw)
            .build()
    };
    let s = start(0);
    let anima = s.find_on_battlefield(P0, &SUMMON_ANIMA).unwrap();
    assert!(s.has_keyword(anima, Keyword::Menace));
    assert_eq!((s.power(anima), s.toughness(anima)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19, "Pain: chapter II");
    assert_eq!(s.player(P0).hand.len(), 1);
    // Chapter IV.
    let s = advance_until(&start(2), |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P1, vec![angel]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 17);
    assert!(
        s.find_on_battlefield(P0, &SUMMON_ANIMA).is_none(),
        "sacrificed after IV"
    );
}

/// Summon: Primal Odin: "I — Gungnir — Destroy target creature an
/// opponent controls."
#[test]
fn summon_primal_odin_gungnir() {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_PRIMAL_ODIN])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_PRIMAL_ODIN,
        vec![],
        Payment::from_pool(),
    ));
    if !matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        panic!("expected the chapter I trigger to ask for a target");
    }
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
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Summon: Primal Odin: "II — Zantetsuken — This creature gains 'Whenever
/// this creature deals combat damage to a player, that player loses the
/// game.'"
#[test]
fn summon_primal_odin_zantetsuken_wins_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_PRIMAL_ODIN])
        .library(P0, &[SWAMP; 4])
        .step(Step::Draw)
        .build();
    let odin = s.find_on_battlefield(P0, &SUMMON_PRIMAL_ODIN).unwrap();
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    let s = hit_unblocked(&s, odin);
    let s = resolve_top(&s);
    assert_eq!(
        s.status,
        GameStatus::Finished { winner: Some(P0) },
        "the damaged player loses"
    );
}

/// Without chapter II, Odin's combat damage is just damage.
#[test]
fn summon_primal_odin_has_no_zantetsuken_before_chapter_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_PRIMAL_ODIN])
        .build();
    let odin = s.find_on_battlefield(P0, &SUMMON_PRIMAL_ODIN).unwrap();
    let s = hit_unblocked(&s, odin);
    assert_eq!(s.status, GameStatus::InProgress);
    assert_eq!(s.player(P1).life, 15);
}

/// Summon: Primal Odin: "III — Hall of Sorrow — Draw two cards. Each
/// player loses 2 life."
#[test]
fn summon_primal_odin_hall_of_sorrow() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_PRIMAL_ODIN])
        .counters(P0, &SUMMON_PRIMAL_ODIN, CounterKind::lore(), 1)
        .library(P0, &[SWAMP; 4])
        .step(Step::Draw)
        .build();
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

/// Vincent Valentine: "Whenever a creature an opponent controls dies, put
/// a number of +1/+1 counters on Vincent Valentine equal to that
/// creature's power."
#[test]
fn vincent_valentine_grows_when_their_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[VINCENT_VALENTINE_GALIAN_BEAST, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, DOOM_BLADE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let vincent = s
        .find_on_battlefield(P0, &VINCENT_VALENTINE_GALIAN_BEAST)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Your own creature: nothing.
    let s = resolve_top(&bolt(&s, P0, bear));
    assert_eq!(plus_counters(&s, vincent), 0);
    // Their 4/4 Angel: four counters.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, vincent), 4);
    assert_eq!((s.power(vincent), s.toughness(vincent)), (Some(6), Some(6)));
}

/// Vincent Valentine: "Whenever Vincent Valentine attacks, you may
/// transform it." Galian Beast: "Trample, lifelink. When Galian Beast
/// dies, return it to the battlefield tapped (front face up)."
#[test]
fn vincent_transforms_into_galian_beast_which_returns_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[VINCENT_VALENTINE_GALIAN_BEAST, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let vincent = s
        .find_on_battlefield(P0, &VINCENT_VALENTINE_GALIAN_BEAST)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[vincent], P1);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(face_name(&declined, vincent), "Vincent Valentine");
    let s = option(&s, P0, 1);
    assert_eq!(face_name(&s, vincent), "Galian Beast");
    assert_eq!((s.power(vincent), s.toughness(vincent)), (Some(3), Some(2)));
    assert!(s.has_keyword(vincent, Keyword::Trample));
    assert!(s.has_keyword(vincent, Keyword::Lifelink));
    // It dies and returns tapped, front face up.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(vincent)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    let back = s
        .find_on_battlefield(P0, &VINCENT_VALENTINE_GALIAN_BEAST)
        .unwrap();
    assert!(s.object(back).unwrap().tapped);
    assert_eq!(face_name(&s, back), "Vincent Valentine");
}

/// "Return it to the battlefield" with no word on whose control: under the
/// control of whoever controls the ability (110.2a), so a stolen Galian
/// Beast stays with the thief.
#[test]
fn a_stolen_galian_beast_returns_to_the_thief() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[VINCENT_VALENTINE_GALIAN_BEAST])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[HARMLESS_OFFERING, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let beast = s
        .find_on_battlefield(P0, &VINCENT_VALENTINE_GALIAN_BEAST)
        .unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = give_away(&s, P0, beast);
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(beast)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_stack(&bolt);
    assert!(
        s.find_on_battlefield(P1, &VINCENT_VALENTINE_GALIAN_BEAST)
            .is_some()
    );
}

/// Zodiark, Umbral God: "Indestructible. When Zodiark enters, each player
/// sacrifices half the non-God creatures they control of their choice,
/// rounded down. Whenever a player sacrifices another creature, put a +1/+1
/// counter on Zodiark."
#[test]
fn zodiark_sacrifices_half_and_grows() {
    let s = Scenario::new()
        .hand(P0, &[ZODIARK_UMBRAL_GOD])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL, LLANOWAR_ELVES])
        .battlefield(
            P1,
            &[BEAR_CUB, BEAR_CUB, SERRA_ANGEL, SERRA_ANGEL, LLANOWAR_ELVES],
        )
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZODIARK_UMBRAL_GOD,
        vec![],
        Payment::from_pool(),
    ));
    let mut s = resolve_top(&s);
    let zodiark = s.find_on_battlefield(P0, &ZODIARK_UMBRAL_GOD).unwrap();
    let mut asked = vec![];
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::Sacrifice {
            candidates, count, ..
        },
        ..
    }) = s.pending.clone()
    {
        assert!(!candidates.contains(&zodiark), "a God isn't a candidate");
        asked.push((player, candidates.len(), count));
        s = choose(&s, player, candidates.into_iter().take(count).collect());
    }
    assert_eq!(asked, vec![(P0, 3, 1), (P1, 5, 2)], "half, rounded down");
    assert_eq!(s.stack.len(), 3, "one trigger for each sacrificed creature");
    for _ in 0..3 {
        s = resolve_top(&s);
    }
    assert_eq!(plus_counters(&s, zodiark), 3);
    assert_eq!((s.power(zodiark), s.toughness(zodiark)), (Some(8), Some(8)));
    assert!(s.has_keyword(zodiark, Keyword::Indestructible));
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Circle of Power: "You draw two cards and you lose 2 life. Create a 0/1
/// black Wizard creature token with 'Whenever you cast a noncreature
/// spell, this token deals 1 damage to each opponent.' Wizards you control
/// get +1/+0 and gain lifelink until end of turn."
#[test]
fn circle_of_power_draws_makes_a_wizard_and_pumps_wizards() {
    let s = Scenario::new()
        .hand(P0, &[CIRCLE_OF_POWER])
        .battlefield(P0, &[DARK_CONFIDANT, BEAR_CUB])
        .library(P0, &[SWAMP; 4])
        .mana(P0, ManaType::Black, 4)
        .build();
    let confidant = s.find_on_battlefield(P0, &DARK_CONFIDANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CIRCLE_OF_POWER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    let wizard = s.find_on_battlefield_named(P0, "Wizard Token").unwrap();
    assert!(s.object(wizard).unwrap().card.is_token);
    assert_eq!((s.power(wizard), s.toughness(wizard)), (Some(1), Some(1)));
    assert!(
        s.has_keyword(wizard, Keyword::Lifelink),
        "the new Wizard too"
    );
    assert_eq!(
        (s.power(confidant), s.toughness(confidant)),
        (Some(3), Some(1))
    );
    assert!(s.has_keyword(confidant, Keyword::Lifelink));
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Lifelink));
}

/// Cornered by Black Mages: "Target opponent sacrifices a creature of
/// their choice. Create a 0/1 black Wizard creature token with 'Whenever
/// you cast a noncreature spell, this token deals 1 damage to each
/// opponent.'"
#[test]
fn cornered_by_black_mages_sacrifices_and_makes_a_wizard_that_pings() {
    let s = Scenario::new()
        .hand(P0, &[CORNERED_BY_BLACK_MAGES, LIGHTNING_BOLT])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORNERED_BY_BLACK_MAGES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P1, vec![bear]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let wizard = s.find_on_battlefield_named(P0, "Wizard Token").unwrap();
    assert_eq!((s.power(wizard), s.toughness(wizard)), (Some(0), Some(1)));
    // A noncreature spell: 1 damage to each opponent from the Wizard.
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// The Final Days: "Create two tapped 2/2 black Horror creature tokens. If
/// this spell was cast from a graveyard, instead create X of those tokens,
/// where X is the number of creature cards in your graveyard. Flashback
/// {4}{B}{B}"
#[test]
fn the_final_days_makes_two_horrors_or_one_per_creature_card() {
    let horrors = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Horror Token" && o.controller == P0)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|o| o.tapped)
            .collect::<Vec<_>>()
    };
    // From hand: two, tapped.
    let s = Scenario::new()
        .hand(P0, &[THE_FINAL_DAYS])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &THE_FINAL_DAYS, vec![], Payment::from_pool()));
    assert_eq!(horrors(&s), vec![true, true]);
    let horror = s.find_on_battlefield_named(P0, "Horror Token").unwrap();
    assert_eq!((s.power(horror), s.toughness(horror)), (Some(2), Some(2)));
    // With flashback, from the graveyard: one for each creature card in
    // the graveyard (three; the land doesn't count).
    let s = Scenario::new()
        .graveyard(
            P0,
            &[THE_FINAL_DAYS, BEAR_CUB, BEAR_CUB, SERRA_ANGEL, SWAMP],
        )
        .mana(P0, ManaType::Black, 6)
        .build();
    let card = s.find_in_graveyard(P0, &THE_FINAL_DAYS).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    assert_eq!(horrors(&s), vec![true, true, true]);
    assert!(s.find_in_graveyard(P0, &THE_FINAL_DAYS).is_none(), "exiled");
}

/// Casts a job select Equipment from P0's hand and resolves it and its
/// trigger (rule 702.182a): the state, the Hero and the Equipment, attached
/// to it.
fn job_select(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let hero = s
        .find_on_battlefield_named(P0, "Hero Token")
        .expect("a Hero");
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(s.object(equipment).unwrap().attached_to, Some(hero));
    (s, hero, equipment)
}

#[test]
fn black_mages_rod_pings_each_opponent_on_noncreature_spells() {
    let s = Scenario::new()
        .hand(P0, &[BLACK_MAGES_ROD, DARK_RITUAL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let (s, hero, _) = job_select(&s, &BLACK_MAGES_ROD);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(2), Some(1)));
    assert!(s.characteristics(hero).unwrap().has_subtype("Wizard"));
    let s = cast(&s, P0, &DARK_RITUAL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn dark_knights_greatsword_equips_for_three_life_once_each_turn() {
    let s = Scenario::new()
        .hand(P0, &[DARK_KNIGHTS_GREATSWORD])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let (s, hero, sword) = job_select(&s, &DARK_KNIGHTS_GREATSWORD);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(4), Some(1)));
    assert!(s.characteristics(hero).unwrap().has_subtype("Knight"));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let equip = ability_index(&s, sword, "Equip");
    let s = activate(
        &s,
        P0,
        sword,
        equip,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 17);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(5));
    assert!(
        activate(
            &s,
            P0,
            sword,
            equip,
            vec![Target::Object(lions)],
            Payment::default()
        )
        .is_err(),
        "only once each turn"
    );
}

#[test]
fn ninjas_blades_loots_and_drains_the_discarded_cards_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &NINJAS_BLADES, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT, DIVINATION])
        .library(P0, &[ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.characteristics(bear).unwrap().has_subtype("Ninja"));
    let s = resolve_top(&hit_unblocked(&s, bear));
    assert_eq!(s.player(P1).life, 17);
    let divination = s.find_in_hand(P0, &DIVINATION).unwrap();
    let s = choose(&s, P0, vec![divination]);
    // Divination's mana value is 3.
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn vincents_limit_break_sets_base_pt_and_returns_the_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[VINCENTS_LIMIT_BREAK, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Hellmasker: {1}{B} + {3}, 7/2.
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &VINCENTS_LIMIT_BREAK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(7), Some(2)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).expect("returned");
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
}

#[test]
fn vincents_limit_break_cheaper_tiers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[VINCENTS_LIMIT_BREAK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &VINCENTS_LIMIT_BREAK).unwrap();
    let with_mode = |mode| {
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build()
    };
    assert!(apply(&s, with_mode(2), &ApplyFlags::NONE).is_err());
    let death_gigas = resolve_top(&act(&s, with_mode(1)));
    assert_eq!(death_gigas.power(bear), Some(5));
    let galian = resolve_top(&act(&s, with_mode(0)));
    assert_eq!(
        (galian.power(bear), galian.toughness(bear)),
        (Some(3), Some(2))
    );
}

#[test]
fn ninjas_blades_job_select() {
    let s = Scenario::new()
        .hand(P0, &[NINJAS_BLADES])
        .mana(P0, ManaType::Black, 3)
        .build();
    let (s, hero, _) = job_select(&s, &NINJAS_BLADES);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(2), Some(2)));
}

/// Resolves the stack, answering each trigger's target choice with the
/// opponent.
fn resolve_all_targeting_p1(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..50 {
        if let Some(Decision::TriggerTargets { .. }) = s.pending {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
            continue;
        }
        if s.stack.is_empty() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

// ----- Sephiroth, Fabled SOLDIER ------------------------------------------------

/// "Whenever Sephiroth enters or attacks, you may sacrifice another
/// creature. If you do, draw a card."
#[test]
fn sephiroth_sacrifices_as_it_enters_to_draw() {
    let s = Scenario::new()
        .hand(P0, &[SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a sacrifice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![bear], "another creature");
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Its own death trigger: the Bear Cub was another creature.
    let s = resolve_all_targeting_p1(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// "Whenever another creature dies, target opponent loses 1 life and you
/// gain 1 life. If this is the fourth time this ability has resolved this
/// turn, transform Sephiroth." Super Nova: "As this creature transforms
/// into Sephiroth, One-Winged Angel, you get an emblem with 'Whenever a
/// creature dies, target opponent loses 1 life and you gain 1 life.'"
#[test]
fn sephiroth_transforms_on_the_fourth_death_and_gets_the_emblem() {
    let s = Scenario::new()
        .battlefield(P0, &[SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .hand(P0, &[PYROCLASM, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let sephiroth = s
        .find_on_battlefield(P0, &SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL)
        .unwrap();
    // One dies: one drain, no transform yet.
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = resolve_all_targeting_p1(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(face_name(&s, sephiroth), "Sephiroth, Fabled SOLDIER");
    let s = resolve_all_targeting_p1(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert_eq!(face_name(&s, sephiroth), "Sephiroth, One-Winged Angel");
    assert!(s.has_keyword(sephiroth, Keyword::Flying));
    assert_eq!(s.power(sephiroth), Some(5));
    assert_eq!(s.command.len(), 1, "the Super Nova emblem");
    // Four drains, and nothing more: the emblem came after these deaths.
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

/// Deaths already triggered still drain after the fourth transforms it; a
/// later death drains through the emblem alone (the back face has no
/// "another creature dies" ability).
#[test]
fn sephiroths_emblem_drains_when_a_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL])
        .battlefield(
            P1,
            &[
                BEAR_CUB,
                BEAR_CUB,
                BEAR_CUB,
                BEAR_CUB,
                GRIZZLY_BEARS,
                HILL_GIANT,
            ],
        )
        .hand(P0, &[PYROCLASM, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_all_targeting_p1(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert_eq!(s.command.len(), 1);
    assert_eq!(s.player(P1).life, 15, "five drains, the fourth transformed");
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_all_targeting_p1(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 14, "the emblem's drain only");
    assert_eq!(s.player(P0).life, 26);
}

/// "Whenever Sephiroth attacks, you may sacrifice any number of other
/// creatures. If you do, draw that many cards."
#[test]
fn one_winged_angel_sacrifices_any_number_to_draw_that_many() {
    let s = Scenario::new()
        .permanent(
            P0,
            cards::card(&SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL)
                .unwrap()
                .turned_over()
                .unwrap(),
        )
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let sephiroth = s
        .find_on_battlefield(P0, &SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL)
        .unwrap();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[sephiroth], P1));
    let s = choose(&s, P0, bears.clone());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 0);
}

// ----- Zenos yae Galvus // Shinryu, Transcendent Rival --------------------------

/// "My First Friend — When Zenos yae Galvus enters, choose a creature an
/// opponent controls. Until end of turn, creatures other than Zenos yae
/// Galvus and the chosen creature get -2/-2. When the chosen creature
/// leaves the battlefield, transform Zenos yae Galvus." Shinryu is an 8/8
/// flier.
#[test]
fn zenos_spares_the_chosen_creature_and_transforms_when_it_leaves() {
    let s = Scenario::new()
        .hand(
            P0,
            &[ZENOS_YAE_GALVUS_SHINRYU_TRANSCENDENT_RIVAL, LIGHTNING_BOLT],
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZENOS_YAE_GALVUS_SHINRYU_TRANSCENDENT_RIVAL,
        vec![],
        Payment::from_pool(),
    ));
    let zenos = s
        .find_on_battlefield(P0, &ZENOS_YAE_GALVUS_SHINRYU_TRANSCENDENT_RIVAL)
        .unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none(), "-2/-2");
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "yours too"
    );
    assert_eq!(s.power(giant), Some(3), "the chosen creature is spared");
    assert_eq!(s.power(zenos), Some(4), "and Zenos");
    assert!(
        s.stack.is_empty(),
        "other creatures leaving don't transform it"
    );
    let s = resolve_top(&bolt(&s, P0, giant));
    assert_eq!(s.stack.len(), 1, "the chosen creature left");
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, zenos), "Shinryu, Transcendent Rival");
    assert!(s.has_keyword(zenos, Keyword::Flying));
    assert_eq!(s.power(zenos), Some(8));
}

// ----- Reno and Rude -------------------------------------------------------------

/// "Whenever Reno and Rude deals combat damage to a player, exile the top
/// card of that player's library. Then you may sacrifice another creature
/// or artifact. If you do, you may play the exiled card this turn, and
/// mana of any type can be spent to cast it." The exiled card, not the
/// sacrificed one; declining leaves it exiled for good.
#[test]
fn reno_and_rude_steal_the_top_card_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[RENO_AND_RUDE, BEAR_CUB, SWAMP])
        .library(P1, &[LIGHTNING_BOLT, ISLAND])
        .build();
    let reno = s.find_on_battlefield(P0, &RENO_AND_RUDE).unwrap();
    assert!(s.has_keyword(reno, Keyword::Menace));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = resolve_top(&hit_unblocked(&s, reno));
    assert_eq!(s.player(P1).life, 18);
    let bolt = s.exile[0];
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a sacrifice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![bear], "another creature or artifact");
    let cast_bolt = |s: &GameState| {
        cast_from(
            s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[swamp]),
        )
    };
    let declined = choose(&s, P0, vec![]);
    assert!(
        cast_bolt(&declined).is_err(),
        "no permission without a sacrifice"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&cast_bolt(&s).expect("black mana casts the red spell"));
    assert_eq!(s.player(P1).life, 15);
}

// ----- Each player sacrifices at once (rule 101.4) ------------------------------

/// P0's "Whenever one or more creatures die, you gain 1 life.": a group of
/// creatures dying at the same time is one event, so one life.
fn sweep_mourner() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever one or more creatures die, you gain 1 life."),
    )
}

/// Resolves the stack, answering each sacrifice with creatures first and
/// declining each payment.
fn sweep_drive(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => {
                let mut picks = candidates.clone();
                picks.sort_by_key(|id| !s.object(*id).is_some_and(|o| o.card.is_creature()));
                picks.truncate(count);
                choose(&s, player, picks)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, None),
            Some(_) => break,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Gaius van Baelsar (rule 101.4): each player's nontoken creature is
/// sacrificed at the same time: one event.
#[test]
fn gaius_van_baelsar_sacrifices_are_one_event() {
    let s = Scenario::new()
        .hand(P0, &[GAIUS_VAN_BAELSAR])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, sweep_mourner())
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GAIUS_VAN_BAELSAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&option(&s, P0, 1));
    let s = sweep_drive(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 21, "one event");
}

/// Zodiark, Umbral God (ruling): each player chooses half their non-God
/// creatures, then all are sacrificed at once: one event.
#[test]
fn zodiark_sacrifices_are_one_event() {
    let s = Scenario::new()
        .hand(P0, &[ZODIARK_UMBRAL_GOD])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .permanent(P0, sweep_mourner())
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZODIARK_UMBRAL_GOD,
        vec![],
        Payment::from_pool(),
    ));
    let s = sweep_drive(&s);
    let p1_creatures = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.is_creature())
        .count();
    assert_eq!(p1_creatures, 1, "half of two");
    assert_eq!(s.player(P0).life, 21, "one event");
}
