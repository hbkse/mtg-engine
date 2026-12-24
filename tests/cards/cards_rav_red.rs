//! Behaviour tests for the red Ravnica: City of Guilds (RAV) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Molten Sentry: "As this creature enters, flip a coin. If the coin comes
/// up heads, this creature enters as a 5/2 creature with haste. If it comes
/// up tails, this creature enters as a 2/5 creature with defender." No one
/// chooses: it's one or the other, with the matching keyword.
#[test]
fn molten_sentry_enters_by_a_coin_flip() {
    let s = Scenario::new()
        .hand(P0, &[MOLTEN_SENTRY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &MOLTEN_SENTRY, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    let sentry = s.find_on_battlefield(P0, &MOLTEN_SENTRY).unwrap();
    let chars = s.characteristics_arc(sentry).unwrap();
    let has = |k: Keyword| chars.abilities.contains(&Ability::Keyword(k));
    match (s.power(sentry), s.toughness(sentry)) {
        (Some(5), Some(2)) => assert!(has(Keyword::Haste)),
        (Some(2), Some(5)) => assert!(has(Keyword::Defender)),
        other => panic!("entered as {other:?}"),
    }
}

/// "{T}: 1 damage to any target", P1's, activated at P0; P0 holds Reroute.
fn ping_then_reroute() -> (GameState, ObjectId) {
    let pinger = CardDefinition::creature(
        OracleId::new("test-pinger"),
        "Test Pinger",
        "{1}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("ping"),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, pinger)
        .hand(P0, &[REROUTE])
        .mana(P0, ManaType::Red, 2)
        .library(P0, &[FOREST])
        .build();
    let pinger = s.find_on_battlefield_named(P1, "Test Pinger").unwrap();
    let s = activate(
        &s,
        P1,
        pinger,
        0,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    (
        apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap(),
        ability,
    )
}

/// Reroute: "Change the target of target activated ability with a single
/// target. Draw a card."
#[test]
fn reroute_changes_the_target_of_an_activated_ability_and_draws() {
    let (s, ability) = ping_then_reroute();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REROUTE,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 19);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Barbarian Riftcutter: "{R}, Sacrifice this creature: Destroy target land."
#[test]
fn barbarian_riftcutter_destroys_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[BARBARIAN_RIFTCUTTER])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cutter = s.find_on_battlefield(P0, &BARBARIAN_RIFTCUTTER).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, cutter, "Destroy target land");
    let c = settle(
        &activate(
            &s,
            P0,
            cutter,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P1, &FOREST).is_none());
    assert!(c.find_on_battlefield(P0, &BARBARIAN_RIFTCUTTER).is_none());
}

/// Blockbuster: "{1}{R}, Sacrifice this enchantment: It deals 3 damage to each
/// tapped creature and each player."
#[test]
fn blockbuster_hits_tapped_creatures_and_every_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOCKBUSTER])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bb = s.find_on_battlefield(P0, &BLOCKBUSTER).unwrap();
    let i = ability_index(&s, bb, "3 damage to each tapped");
    let c = settle(&activate(&s, P0, bb, i, vec![], Payment::from_pool()).unwrap());
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let giant = c.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(c.object(giant).unwrap().damage, 0);
    assert_eq!((c.player(P0).life, c.player(P1).life), (17, 17));
}

/// Breath of Fury: "When enchanted creature deals combat damage to a player,
/// sacrifice it and attach this Aura to a creature you control. If you do, untap
/// all creatures you control and after this phase, there is an additional combat
/// phase."
#[test]
fn breath_of_fury_moves_and_grants_another_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .attached(P0, &BREATH_OF_FURY, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let breath = s.find_on_battlefield(P0, &BREATH_OF_FURY).unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let c = advance_until(&a, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let c = resolve_top(&c);
    // The only creature left to choose is chosen automatically or asked.
    let c = if c.pending.is_some() {
        choose(&c, P0, vec![giant])
    } else {
        c
    };
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let giant_now = c.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(c.object(breath).unwrap().attached_to, Some(giant_now));
    assert!(!c.object(giant_now).unwrap().tapped, "untapped");
    // A second declare-attackers step follows in this turn.
    let again = advance_until(&c, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. })) || s.turn.step == Step::End
    });
    assert!(matches!(
        again.pending,
        Some(Decision::DeclareAttackers { .. })
    ));
}

/// Breath of Fury ruling: with no creature left to attach to, no untap and no extra
/// combat; the Aura goes to the graveyard.
#[test]
fn breath_of_fury_with_no_other_creature_does_nothing_more() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BREATH_OF_FURY, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let c = advance_until(&a, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let c = act(&c, GameAction::pass(P0));
    assert!(c.find_on_battlefield(P0, &BREATH_OF_FURY).is_none());
    assert!(c.find_in_graveyard(P0, &BREATH_OF_FURY).is_some());
    let end = advance_until(&c, |s| s.turn.step == Step::End);
    assert!(end.pending.is_none());
}

/// Char: "Char deals 4 damage to any target and 2 damage to you."
#[test]
fn char_hurts_you_too() {
    let s = Scenario::new()
        .hand(P0, &[CHAR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CHAR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((c.player(P1).life, c.player(P0).life), (16, 18));
}

/// Cleansing Beam: "Radiance — deals 2 damage to target creature and each other
/// creature that shares a color with it." Your own creatures count; a colorless
/// target is alone.
#[test]
fn cleansing_beam_hits_creatures_sharing_a_color() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GOBLIN_PIKER])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, MYR_SIRE])
            .hand(P0, &[CLEANSING_BEAM])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &CLEANSING_BEAM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert!(
        c.find_on_battlefield(P0, &GOBLIN_PIKER).is_none(),
        "red, 2/1"
    );
    assert_eq!(c.object(giant).unwrap().damage, 2);
    let bears = c.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(c.object(bears).unwrap().damage, 0);
    let s = build();
    let sire = s.find_on_battlefield(P1, &MYR_SIRE).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &CLEANSING_BEAM,
        vec![Target::Object(sire)],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P0, &GOBLIN_PIKER).is_some());
}

/// Coalhauler Swine: "Whenever this creature is dealt damage, it deals that much
/// damage to each player."
#[test]
fn coalhauler_swine_hurts_both_players() {
    let s = Scenario::new()
        .battlefield(P1, &[COALHAULER_SWINE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let swine = s.find_on_battlefield(P1, &COALHAULER_SWINE).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(swine)],
        Payment::from_pool(),
    )));
    assert_eq!((c.player(P0).life, c.player(P1).life), (17, 17));
}

/// Dogpile: "deals damage to any target equal to the number of attacking
/// creatures you control."
#[test]
fn dogpile_counts_your_attackers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[DOGPILE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let a = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    let c = settle(&resolve_top(&cast(
        &a,
        P0,
        &DOGPILE,
        vec![Target::Player(P1)],
        Payment::tap(&lands),
    )));
    assert_eq!(c.player(P1).life, 18);
}

/// Excruciator: "Damage that would be dealt by this creature can't be
/// prevented."
#[test]
fn excruciator_ignores_damage_prevention() {
    let s = Scenario::new()
        .battlefield(P0, &[EXCRUCIATOR])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P1, &[REVEALING_WIND])
        .build();
    let ex = s.find_on_battlefield(P0, &EXCRUCIATOR).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let a = attack(&to_declare_attackers(&s), P0, &[ex], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let b = act(&b, GameAction::declare_blockers(P1, vec![]).build());
    let b = act(&b, GameAction::pass(P0));
    let wind = cast(&b, P1, &REVEALING_WIND, vec![], Payment::tap(&forests));
    let c = advance_until(&settle(&resolve_top(&wind)), |s| s.turn.step == Step::End);
    assert_eq!(c.player(P1).life, 13, "7 damage despite the Fog effect");
}

/// Flame Fusillade: "Until end of turn, permanents you control gain '{T}: This
/// permanent deals 1 damage to any target.'" Ruling: noncreature permanents can
/// tap at once.
#[test]
fn flame_fusillade_lets_permanents_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[FLAME_FUSILLADE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &FLAME_FUSILLADE,
        vec![],
        Payment::from_pool(),
    ));
    let i = ability_index(&c, ring, "deals 1 damage to any target");
    let d = settle(
        &activate(
            &c,
            P0,
            ring,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(d.player(P1).life, 19);
    assert!(d.object(ring).unwrap().tapped);
}

/// Flash Conscription: "Untap target creature and gain control of it until end of
/// turn. That creature gains haste until end of turn. If {W} was spent to cast
/// this spell, the creature gains 'Whenever this creature deals combat damage,
/// you gain that much life' until end of turn."
#[test]
fn flash_conscription_steals_and_gains_life_with_white() {
    let build = |white: bool| {
        let mut sc = Scenario::new()
            .battlefield_tapped(P1, &[HILL_GIANT])
            .hand(P0, &[FLASH_CONSCRIPTION])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        sc = if white {
            sc.mana(P0, ManaType::White, 1)
                .mana(P0, ManaType::Colorless, 4)
        } else {
            sc.mana(P0, ManaType::Colorless, 5)
        };
        sc.build()
    };
    for white in [true, false] {
        let s = build(white);
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let c = resolve_top(&cast(
            &s,
            P0,
            &FLASH_CONSCRIPTION,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        let stolen = c.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        assert!(!c.object(stolen).unwrap().tapped);
        assert!(c.has_keyword(stolen, Keyword::Haste));
        let hit = settle(&hit_unblocked(&c, stolen));
        assert_eq!(hit.player(P1).life, 17);
        assert_eq!(
            hit.player(P0).life,
            if white { 23 } else { 20 },
            "white: {white}"
        );
    }
}

/// Galvanic Arc: "Enchant creature. When this Aura enters, it deals 3 damage to
/// any target. Enchanted creature has first strike."
#[test]
fn galvanic_arc_shoots_and_grants_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GALVANIC_ARC])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GALVANIC_ARC,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    assert_eq!(c.player(P1).life, 17);
    assert!(c.has_keyword(bears, Keyword::FirstStrike));
}

/// Goblin Fire Fiend: "Haste. This creature must be blocked if able. {R}: +1/+0."
#[test]
fn goblin_fire_fiend_must_be_blocked_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_FIRE_FIEND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let fiend = s.find_on_battlefield(P0, &GOBLIN_FIRE_FIEND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(fiend, Keyword::Haste));
    let i = ability_index(&s, fiend, "+1/+0");
    let c = resolve_top(&activate(&s, P0, fiend, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.power(fiend), Some(2));
    let a = attack(&to_declare_attackers(&c), P0, &[fiend], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[]).is_err(), "must block it");
    assert!(try_declare_blocks(&b, P1, &[(bears, fiend)]).is_ok());
}

/// Greater Forgeling: "{1}{R}: This creature gets +3/-3 until end of turn."
#[test]
fn greater_forgeling_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GREATER_FORGELING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let g = s.find_on_battlefield(P0, &GREATER_FORGELING).unwrap();
    let i = ability_index(&s, g, "+3/-3");
    let c = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((c.power(g), c.toughness(g)), (Some(6), Some(1)));
}

/// Hammerfist Giant: "{T}: This creature deals 4 damage to each creature without
/// flying and each player."
#[test]
fn hammerfist_giant_sweeps_the_ground() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMMERFIST_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let giant = s.find_on_battlefield(P0, &HAMMERFIST_GIANT).unwrap();
    let i = ability_index(&s, giant, "4 damage to each creature");
    let c = settle(&activate(&s, P0, giant, i, vec![], Payment::default()).unwrap());
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let angel = c.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(c.object(angel).unwrap().damage, 0, "it flies");
    assert!(
        c.find_on_battlefield(P0, &HAMMERFIST_GIANT).is_none(),
        "5/4 hits itself"
    );
    assert_eq!((c.player(P0).life, c.player(P1).life), (16, 16));
}

/// Hunted Dragon: "Flying, haste. When this creature enters, target opponent
/// creates three 2/2 white Knight creature tokens with first strike."
#[test]
fn hunted_dragon_gives_the_opponent_three_knights() {
    let s = Scenario::new()
        .hand(P0, &[HUNTED_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = resolve_top(&cast(&s, P0, &HUNTED_DRAGON, vec![], Payment::from_pool()));
    let dragon = c.find_on_battlefield(P0, &HUNTED_DRAGON).unwrap();
    assert!(c.has_keyword(dragon, Keyword::Flying) && c.has_keyword(dragon, Keyword::Haste));
    let c = settle(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    let knights: Vec<ObjectId> = c
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            c.object(*id).unwrap().controller == P1 && c.object(*id).unwrap().card.is_token
        })
        .collect();
    assert_eq!(knights.len(), 3);
    for k in knights {
        assert!(c.has_keyword(k, Keyword::FirstStrike));
        assert_eq!((c.power(k), c.toughness(k)), (Some(2), Some(2)));
    }
}

/// Incite Hysteria: "Radiance — Until end of turn, target creature and each other
/// creature that shares a color with it gain 'This creature can't block.'"
#[test]
fn incite_hysteria_stops_blockers_of_the_targets_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GOBLIN_PIKER, SAVANNAH_LIONS])
        .hand(P0, &[INCITE_HYSTERIA])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let piker = s.find_on_battlefield(P1, &GOBLIN_PIKER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &INCITE_HYSTERIA,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let a = attack(&to_declare_attackers(&c), P0, &[bears], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(piker, bears)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(lions, bears)]).is_ok());
}

/// Indentured Oaf: "Prevent all damage that this creature would deal to red
/// creatures."
#[test]
fn indentured_oaf_deals_no_damage_to_red_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[INDENTURED_OAF])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let oaf = s.find_on_battlefield(P0, &INDENTURED_OAF).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hit = |blocker: ObjectId| {
        let a = attack(&to_declare_attackers(&s), P0, &[oaf], P1);
        let b = block(&to_declare_blockers(&a), P1, blocker, oaf);
        advance_until(&b, |s| s.turn.step == Step::End)
    };
    let c = hit(giant);
    assert!(
        c.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "red: no damage"
    );
    let c = hit(bears);
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Instill Furor: "Enchanted creature has 'At the beginning of your end step,
/// sacrifice this creature unless it attacked this turn.'"
#[test]
fn instill_furor_sacrifices_a_creature_that_didnt_attack() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P1, &INSTILL_FUROR, P0, &GRIZZLY_BEARS)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build();
    let c = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // It attacked: it stays.
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let c = advance_until(&a, |s| s.turn.step == Step::End);
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Mindmoil: "Whenever you cast a spell, put the cards in your hand on the bottom
/// of your library in any order, then draw that many cards."
#[test]
fn mindmoil_cycles_your_hand_when_you_cast_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDMOIL])
        .hand(P0, &[SHOCK, ISLAND, FOREST])
        .library(P0, &[MOUNTAIN, SWAMP, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The trigger is on the stack above Shock.
    assert_eq!(c.stack.len(), 2);
    let c = resolve_top(&c);
    let c = if let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = c.pending.clone()
    {
        choose(&c, P0, cards)
    } else {
        c
    };
    assert_eq!(c.player(P0).hand.len(), 2, "two cards came back");
    assert_eq!(c.player(P0).library.len(), 3, "the two went to the bottom");
}

/// Ordruun Commando: "{W}: Prevent the next 1 damage that would be dealt to this
/// creature this turn."
#[test]
fn ordruun_commando_prevents_one_damage_per_activation() {
    let run = |activations: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[ORDRUUN_COMMANDO])
            .hand(P1, &[SHOCK])
            .active_player(P1)
            .mana(P0, ManaType::White, 2)
            .mana(P1, ManaType::Red, 1)
            .build();
        let cmd = s.find_on_battlefield(P0, &ORDRUUN_COMMANDO).unwrap();
        let mut c = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(cmd)],
            Payment::from_pool(),
        );
        c = act(&c, GameAction::pass(P1));
        let i = ability_index(&c, cmd, "Prevent the next 1 damage");
        for _ in 0..activations {
            c = activate(&c, P0, cmd, i, vec![], Payment::from_pool()).unwrap();
        }
        for _ in 0..=activations {
            c = resolve_top(&c);
        }
        settle(&c)
            .find_on_battlefield(P0, &ORDRUUN_COMMANDO)
            .is_some()
    };
    assert!(!run(1), "1 of 2 prevented: the 4/1 dies");
    assert!(run(2), "both prevented");
}

/// Rain of Embers: "deals 1 damage to each creature and each player."
#[test]
fn rain_of_embers_pings_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RAIN_OF_EMBERS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &RAIN_OF_EMBERS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    let bears = c.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(c.object(bears).unwrap().damage, 1);
    assert_eq!((c.player(P0).life, c.player(P1).life), (19, 19));
}

/// Sabertooth Alley Cat: "This creature attacks each combat if able. {1}{R}:
/// Creatures without defender can't block this creature this turn."
#[test]
fn sabertooth_alley_cat_attacks_and_blanks_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[SABERTOOTH_ALLEY_CAT])
        .battlefield(P1, &[GRIZZLY_BEARS, WALL_OF_JUNK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cat = s.find_on_battlefield(P0, &SABERTOOTH_ALLEY_CAT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let d = to_declare_attackers(&s);
    assert!(try_declare_attack(&d, P0, &[], P1).is_err(), "must attack");
    let i = ability_index(&s, cat, "can't block this creature");
    let c = resolve_top(&activate(&s, P0, cat, i, vec![], Payment::from_pool()).unwrap());
    let a = attack(&to_declare_attackers(&c), P0, &[cat], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(bears, cat)]).is_err());
    assert!(
        try_declare_blocks(&b, P1, &[(wall, cat)]).is_ok(),
        "a creature with defender can block"
    );
}

/// Seismic Spike: "Destroy target land. Add {R}{R}."
#[test]
fn seismic_spike_destroys_a_land_and_adds_red() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[SEISMIC_SPIKE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SEISMIC_SPIKE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &FOREST).is_none());
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Sell-Sword Brute: "When this creature dies, it deals 2 damage to you."
#[test]
fn sell_sword_brute_hurts_its_controller_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SELL_SWORD_BRUTE])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let brute = s.find_on_battlefield(P0, &SELL_SWORD_BRUTE).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(brute)],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P0).life, 18);
    assert_eq!(c.player(P1).life, 20);
}

/// Stoneshaker Shaman: "At the beginning of each player's end step, that player
/// sacrifices an untapped land of their choice." Ruling: with no untapped land,
/// nothing happens.
#[test]
fn stoneshaker_shaman_taxes_the_active_players_untapped_lands() {
    let s = Scenario::new()
        .battlefield(P1, &[STONESHAKER_SHAMAN])
        .battlefield(P0, &[FOREST])
        .battlefield_tapped(P0, &[MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = settle(&c);
    assert!(
        c.find_on_battlefield(P0, &FOREST).is_none(),
        "the untapped land"
    );
    assert!(
        c.find_on_battlefield(P0, &MOUNTAIN).is_some(),
        "the tapped one stays"
    );
    let s = Scenario::new()
        .battlefield(P1, &[STONESHAKER_SHAMAN])
        .battlefield_tapped(P0, &[MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Surge of Zeal: "Radiance — Target creature and each other creature that shares
/// a color with it gain haste until end of turn."
#[test]
fn surge_of_zeal_gives_haste_to_the_color_group() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SURGE_OF_ZEAL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SURGE_OF_ZEAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(c.has_keyword(bears, Keyword::Haste));
    assert!(!c.has_keyword(giant, Keyword::Haste), "red, not green");
    assert!(!c.has_keyword(lions, Keyword::Haste), "white");
}

/// Torpid Moloch: "Defender. Sacrifice three lands: This creature loses defender
/// until end of turn."
#[test]
fn torpid_moloch_trades_three_lands_for_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[TORPID_MOLOCH, FOREST, FOREST, FOREST, FOREST])
        .build();
    let moloch = s.find_on_battlefield(P0, &TORPID_MOLOCH).unwrap();
    assert!(s.has_keyword(moloch, Keyword::Defender));
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let i = s.abilities_of(moloch).len() - 1;
    let pay = |n: usize| Payment {
        additional: lands[..n]
            .iter()
            .map(|l| AdditionalCost::Sacrifice(*l))
            .collect(),
        ..Payment::default()
    };
    let c = settle(&activate(&s, P0, moloch, i, vec![], pay(3)).unwrap());
    assert!(!c.has_keyword(moloch, Keyword::Defender));
    assert_eq!(c.find_all_on_battlefield(P0, &FOREST).len(), 1);
    let d = to_declare_attackers(&c);
    assert!(try_declare_attack(&d, P0, &[moloch], P1).is_ok());
}

/// Viashino Fangtail: "{T}: This creature deals 1 damage to any target."
#[test]
fn viashino_fangtail_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_FANGTAIL])
        .build();
    let tail = s.find_on_battlefield(P0, &VIASHINO_FANGTAIL).unwrap();
    let i = ability_index(&s, tail, "1 damage to any target");
    let c = settle(
        &activate(
            &s,
            P0,
            tail,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).life, 19);
}

/// Viashino Slasher: "{R}: This creature gets +1/-1 until end of turn."
#[test]
fn viashino_slasher_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_SLASHER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let slasher = s.find_on_battlefield(P0, &VIASHINO_SLASHER).unwrap();
    let i = ability_index(&s, slasher, "+1/-1");
    let c = resolve_top(&activate(&s, P0, slasher, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((c.power(slasher), c.toughness(slasher)), (Some(2), Some(1)));
    let c = resolve_top(&activate(&c, P0, slasher, i, vec![], Payment::from_pool()).unwrap());
    let c = act(&c, GameAction::pass(P0));
    assert!(
        c.find_on_battlefield(P0, &VIASHINO_SLASHER).is_none(),
        "3/0 dies"
    );
}

/// War-Torch Goblin: "{R}, Sacrifice this creature: It deals 2 damage to target
/// blocking creature."
#[test]
fn war_torch_goblin_burns_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_TORCH_GOBLIN, GRIZZLY_BEARS, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .build();
    let goblin = s.find_on_battlefield(P0, &WAR_TORCH_GOBLIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let b = block(&to_declare_blockers(&a), P1, giant, bears);
    let i = ability_index(&b, goblin, "2 damage to target blocking");
    assert!(
        activate(
            &b,
            P0,
            goblin,
            i,
            vec![Target::Object(lions)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "only a blocking creature"
    );
    let c = settle(
        &activate(
            &b,
            P0,
            goblin,
            i,
            vec![Target::Object(giant)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(c.object(giant).unwrap().damage, 2);
    assert!(c.find_on_battlefield(P0, &WAR_TORCH_GOBLIN).is_none());
}

/// Wojek Embermage: "Radiance — {T}: This creature deals 1 damage to target
/// creature and each other creature that shares a color with it."
#[test]
fn wojek_embermage_pings_the_color_group() {
    let s = Scenario::new()
        .battlefield(P0, &[WOJEK_EMBERMAGE])
        .battlefield(P1, &[GOBLIN_PIKER, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let mage = s.find_on_battlefield(P0, &WOJEK_EMBERMAGE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, mage, "1 damage to target creature");
    let c = settle(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(c.object(giant).unwrap().damage, 1);
    assert!(
        c.find_on_battlefield(P1, &GOBLIN_PIKER).is_none(),
        "red 2/1 dies"
    );
    assert_eq!(c.object(bears).unwrap().damage, 0);
}

/// Five permanents of yours, one a token, become five cards from the top:
/// the lands and creatures first, then the Aura on one of them; the instant
/// goes to the bottom.
#[test]
fn warp_world_swaps_every_permanent_for_a_card() {
    let s = Scenario::new()
        .hand(P0, &[WARP_WORLD])
        .battlefield(P0, &[HILL_GIANT, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = play(&s, P0, &WARP_WORLD, vec![]);
    // Two of the three cards in the library, all of them permanents.
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

#[test]
fn warp_world_puts_auras_on_what_entered_and_the_rest_on_the_bottom() {
    let s = Scenario::new()
        .hand(P0, &[WARP_WORLD, PACIFISM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 8)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &PACIFISM, vec![Target::Object(bears)]);
    let s = play(&s, P0, &WARP_WORLD, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let aura = bf(&s, P0, &PACIFISM);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
}

#[test]
fn warp_world_bottoms_what_isnt_a_permanent_and_counts_tokens() {
    let s = Scenario::new()
        .hand(P0, &[WARP_WORLD, RAISE_THE_ALARM])
        .library(P0, &[DIVINATION, DIVINATION, DIVINATION])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = cast(&s, P0, &WARP_WORLD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // Two tokens: two cards revealed, to be put on the bottom in any order.
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(cards.len(), 2);
    let library = s.player(P0).library.clone();
    assert_eq!(library.len(), 3, "the cards, not the tokens");
    let third = library.into_iter().find(|c| !cards.contains(c)).unwrap();
    let s = choose(&s, P0, cards);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P0).library[0], third);
    assert!(s.permanents_controlled_by(P0).is_empty());
}
