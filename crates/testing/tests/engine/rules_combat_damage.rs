//! Exceptions to how combat damage is assigned: "assigns no combat damage"
//! (510.1a), "assign its combat damage as though it weren't blocked"
//! (510.1c), and creatures removed from combat (506.4).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 3/3 test creature with a free activated ability doing `effect` to
/// itself.
fn with_ability(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        3,
        3,
    )
    .with_ability(Ability::activated(vec![], vec![], effect))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Rule 510.1a (an exception): a creature that "assigns no combat damage
/// this turn" deals none, blocked or not.
#[test]
fn a_creature_that_assigns_no_combat_damage() {
    let s = Scenario::new()
        .unknown_library(P0, 3)
        .permanent(
            P0,
            with_ability(
                "Pacifist",
                Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
            ),
        )
        .build();
    let pacifist = named(&s, P0, "Pacifist");
    let s = resolve_top(&act(&s, GameAction::activate(P0, pacifist, 0).build()));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[pacifist], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
}

/// Rule 506.4: a creature removed from combat stops attacking and deals no
/// combat damage.
#[test]
fn a_creature_removed_from_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            with_ability("Deserter", Effect::RemoveFromCombat(Objects::This)),
        )
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let deserter = named(&s, P0, "Deserter");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[deserter, bear], P1);
    let s = resolve_top(&act(&s, GameAction::activate(P0, deserter, 0).build()));
    assert!(!s.object(deserter).unwrap().is_attacking());
    assert!(s.object(bear).unwrap().is_attacking());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "only the Bear Cub's damage");
}

/// Rules 506.4 / 509.1g / 510.1d: a blocker whose attacker is removed from
/// combat is still a blocking creature (Fight to the Death's ruling: "it
/// continues to be a blocking creature through the end of combat step"),
/// though it deals and is dealt no combat damage: "destroy all blocking
/// creatures" still destroys it.
#[test]
fn rule_506_4_a_blocker_stays_blocking_when_its_attacker_leaves_combat() {
    let purge = CardDefinition::instant(OracleId::new("test-purge"), "Purge", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature().is_blocking())),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            with_ability("Deserter", Effect::RemoveFromCombat(Objects::This)),
        )
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, purge)
        .build();
    let deserter = named(&s, P0, "Deserter");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[deserter], P1);
    let s = to_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: deserter,
            }],
        )
        .build(),
    );
    let s = resolve_top(&act(&s, GameAction::activate(P0, deserter, 0).build()));
    assert!(!s.object(deserter).unwrap().is_attacking());
    assert!(s.object(bear).unwrap().is_blocking(), "still blocking");
    // Through the end of combat step, dealing no combat damage (510.1d).
    let later = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(later.object(bear).unwrap().is_blocking());
    assert_eq!(later.object(bear).unwrap().damage, 0);
    assert_eq!(later.object(deserter).unwrap().damage, 0);
    // "Destroy all blocking creatures" finds it.
    let purge = s.find_in_hand_named(P0, "Purge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, purge, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// An exception to rule 510.1c: "you may have this creature assign its
/// combat damage as though it weren't blocked" is a choice in the damage
/// assignment, even with one blocker.
#[test]
fn lone_wolf_assigns_its_damage_as_though_it_werent_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LONE_WOLF])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let wolf = s.find_on_battlefield(P0, &LONE_WOLF).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = block(&to_blockers(&attack(&s, P0, &[wolf], P1)), P1, bear, wolf);
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::AssignCombatDamage {
        attacker,
        as_though_unblocked,
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a damage assignment, got {:?}", s.pending);
    };
    assert_eq!(
        (attacker, as_though_unblocked),
        (wolf, Some(Target::Player(P1)))
    );
    let assign = |to: Target, amount| {
        apply(
            &s,
            GameAction::AssignCombatDamage {
                player: P0,
                assignment: vec![DamageAssignment { target: to, amount }],
            },
            &ApplyFlags::NONE,
        )
    };
    // All of it, and only to what it's attacking.
    assert!(assign(Target::Player(P1), 1).is_err());
    let to_player = assign(Target::Player(P1), 2).unwrap();
    assert_eq!(to_player.player(P1).life, 18);
    // The Bear Cub still deals its damage to the Wolf.
    assert!(to_player.find_in_graveyard(P0, &LONE_WOLF).is_some());
    assert!(to_player.find_on_battlefield(P1, &BEAR_CUB).is_some());
    // Or it assigns its damage as usual.
    let to_bear = assign(Target::Object(bear), 2).unwrap();
    assert_eq!(to_bear.player(P1).life, 20);
    assert!(to_bear.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// An exception to rule 510.1c, chosen once as a spell resolves ("you may
/// have creatures you control assign their combat damage this turn as
/// though they weren't blocked"; rule 113.1b, a player's ability for the
/// turn): every blocked creature of that player, one that arrives later
/// included (611.2c), deals all its combat damage to the player it attacks
/// with no further choice, and none to its blockers. Declining does
/// nothing.
#[test]
fn rule_510_1c_assigning_as_though_unblocked_chosen_once() {
    let focus = CardDefinition::sorcery(OracleId::new("test-focus"), "Focus", "{0}").spell(
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::grant_player_abilities(vec![Ability::Static(
                StaticAbility::as_though_unblocked_forced(ObjectFilter::creature().you_control()),
            )])),
        },
    );
    let lion = CardDefinition::creature(OracleId::new("test-lion"), "Lion", "{0}", &[], 3, 3)
        .with_keywords(&[Keyword::Haste]);
    // Focus resolves (yes: 1, no: 0), then the Lion arrives and attacks,
    // blocked by both Bear Cubs.
    let fight = |yes: usize| {
        let s = Scenario::new()
            .card_in_hand(P0, focus.clone())
            .card_in_hand(P0, lion.clone())
            .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
            .build();
        let s = cast(
            &s,
            P0,
            &OracleId::new("test-focus"),
            vec![],
            Payment::default(),
        );
        let s = option(&resolve_top(&s), P0, yes);
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("test-lion"),
            vec![],
            Payment::default(),
        ));
        let lion = named(&s, P0, "Lion");
        let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
        let s = to_blockers(&attack(&to_declare_attackers(&s), P0, &[lion], P1));
        let s = act(
            &s,
            GameAction::declare_blockers(
                P1,
                bears
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: lion,
                    })
                    .collect(),
            )
            .build(),
        );
        advance_until(&s, |s| {
            s.pending.is_some() || s.turn.step == Step::EndOfCombat
        })
    };
    let s = fight(1);
    assert_eq!(s.turn.step, Step::EndOfCombat, "no damage choice");
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 2);
    let s = fight(0);
    assert!(
        matches!(
            s.pending,
            Some(Decision::AssignCombatDamage {
                as_though_unblocked: None,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
}

/// Rules 510.2 / 120.3a / 603.2c: the combat damage dealt to a player at
/// once makes them lose life once, the total: one life-loss event.
#[test]
fn combat_damage_from_several_creatures_is_one_loss_of_life() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let attackers: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 17);
    let losses: Vec<i32> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::LifeLost { player, amount, .. } if *player == P1 => Some(*amount),
            _ => None,
        })
        .collect();
    assert_eq!(losses, vec![3]);
}

/// Rules 120.6 / 702.19b: with lethal damage judged by power, a trampler
/// assigns a blocker damage equal to the blocker's power (at least 1).
#[test]
fn lethal_damage_judged_by_power_for_trample_and_destruction() {
    let rule = CardDefinition::enchantment(OracleId::new("test-strength"), "Test Strength", "{0}")
        .with_ability(Ability::Static(StaticAbility::LethalDamageByPower {
            filter: ObjectFilter::creature().you_control(),
        }));
    let wall = CardDefinition::creature(
        OracleId::new("test-wall"),
        "Test Wall",
        "{0}",
        &["Wall"],
        1,
        6,
    );
    let trampler = CardDefinition::creature(
        OracleId::new("test-trampler"),
        "Test Trampler",
        "{0}",
        &["Beast"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample]);
    let s = Scenario::new()
        .permanent(P0, trampler)
        .permanent(P1, wall)
        .permanent(P1, rule)
        .step(Step::DeclareAttackers)
        .build();
    let attacker = s.find_on_battlefield_named(P0, "Test Trampler").unwrap();
    let blocker = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, blocker, attacker);
    let life = s.player(P1).life;
    // 1 to the 1-power wall is lethal; 4 tramples over.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    let s = match &s.pending {
        Some(d @ Decision::AssignCombatDamage { blockers, .. }) => {
            assert_eq!(blockers, &vec![(blocker, 1)], "lethal is its power");
            let assignment = default_damage_assignment(d);
            act(
                &s,
                GameAction::AssignCombatDamage {
                    player: P0,
                    assignment,
                },
            )
        }
        _ => s,
    };
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, life - 4);
    assert!(
        s.find_on_battlefield_named(P1, "Test Wall").is_none(),
        "1 damage is lethal to it"
    );
}

fn body(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
}

/// "You may assign this creature's combat damage divided as you choose
/// among defending player and/or any number of creatures they control."
fn divider(power: i32) -> CardDefinition {
    body("Divider", power, power).with_ability(Ability::Static(
        StaticAbility::DivideCombatDamageAmongDefenders {
            filter: ObjectFilter::attached_self(),
        },
    ))
}

/// "Rather than the attacking player, you assign the combat damage of each
/// creature attacking you."
fn formation() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-formation"), "Formation", "{0}").with_ability(
        Ability::Static(StaticAbility::AssignCombatDamageOfYourAttackers),
    )
}

fn assign(
    s: &GameState,
    player: PlayerId,
    to: &[(Target, u32)],
) -> Result<GameState, InvalidAction> {
    let assignment = to
        .iter()
        .map(|(target, amount)| DamageAssignment {
            target: *target,
            amount: *amount,
        })
        .collect();
    apply(
        s,
        GameAction::AssignCombatDamage { player, assignment },
        &ApplyFlags::NONE,
    )
}

/// Attacks P1 with `name`, blocked by `blockers`, up to the next decision
/// or the end of combat.
fn fight(s: &GameState, name: &str, blockers: &[&str]) -> GameState {
    let attacker = named(s, P0, name);
    let s = attack(s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
            || matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let s = if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        let blocks = blockers
            .iter()
            .map(|b| BlockDeclaration {
                blocker: named(&s, P1, b),
                attacker,
            })
            .collect();
        act(&s, GameAction::declare_blockers(P1, blocks).build())
    } else {
        s
    };
    advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::EndOfCombat
    })
}

/// An exception to rules 510.1b-c (rulings of Butcher Orgg): unblocked, its
/// damage may be divided among the defending player and any creatures they
/// control, or all go to the player; not to anyone else's.
#[test]
fn unblocked_damage_divided_among_the_defending_player_and_their_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, divider(5))
        .permanent(P0, body("Mine", 1, 1))
        .permanent(P1, body("One", 1, 2))
        .permanent(P1, body("Two", 1, 2))
        .build();
    let s = fight(&s, "Divider", &[]);
    let (one, two, mine) = (
        named(&s, P1, "One"),
        named(&s, P1, "Two"),
        named(&s, P0, "Mine"),
    );
    let Some(Decision::AssignCombatDamage {
        player,
        divided_among,
        trample_to,
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(*player, P0);
    assert_eq!(*trample_to, Some(Target::Player(P1)));
    assert_eq!(
        *divided_among,
        vec![Target::Player(P1), Target::Object(one), Target::Object(two)]
    );
    assert_prompt_readable("divided", &s);
    let (p1, one_, two_) = (Target::Player(P1), Target::Object(one), Target::Object(two));
    assert!(assign(&s, P0, &[(p1, 4)]).is_err(), "all of it");
    assert!(assign(&s, P0, &[(Target::Object(mine), 5)]).is_err());
    let all = assign(&s, P0, &[(p1, 5)]).unwrap();
    assert_eq!(all.player(P1).life, 15);
    let split = assign(&s, P0, &[(one_, 2), (two_, 2), (p1, 1)]).unwrap();
    assert_eq!(split.player(P1).life, 19);
    assert!(split.find_on_battlefield_named(P1, "One").is_none());
    assert!(split.find_on_battlefield_named(P1, "Two").is_none());
}

/// Blocked, it may be divided all the same, lethal damage to the blocker or
/// not; blocked with no blocker left, it assigns none (510.1c, ruling).
#[test]
fn blocked_damage_divided_among_the_defending_player_and_their_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, divider(5))
        .permanent(P1, body("Wall", 0, 7))
        .permanent(P1, body("One", 1, 2))
        .build();
    let s = fight(&s, "Divider", &["Wall"]);
    let one = named(&s, P1, "One");
    let s2 = assign(&s, P0, &[(Target::Object(one), 2), (Target::Player(P1), 3)]).unwrap();
    assert_eq!(s2.player(P1).life, 17);
    assert!(s2.find_on_battlefield_named(P1, "One").is_none());

    // Its blocker is gone.
    let bow = CardDefinition::instant(OracleId::new("test-bolt"), "Bolt", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, divider(5))
        .card_in_hand(P0, bow)
        .permanent(P1, body("Wall", 0, 7))
        .permanent(P1, body("One", 1, 2))
        .build();
    let attacker = named(&s, P0, "Divider");
    let wall = named(&s, P1, "Wall");
    let s = block(
        &to_blockers(&attack(&s, P0, &[attacker], P1)),
        P1,
        wall,
        attacker,
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-bolt"),
        vec![Target::Object(wall)],
        Payment::default(),
    ));
    let s = advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::EndOfCombat
    });
    assert_eq!(s.turn.step, Step::EndOfCombat, "no choice");
    assert_eq!(s.player(P1).life, 20);
}

/// An exception to rule 510.1: the defending player assigns the combat
/// damage of what attacks them, among its blockers as usual and with the
/// usual rules for trample (702.19b).
#[test]
fn the_defending_player_assigns_an_attackers_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            body("Trampler", 5, 5).with_keywords(&[Keyword::Trample]),
        )
        .permanent(P1, formation())
        .permanent(P1, body("One", 1, 2))
        .permanent(P1, body("Two", 1, 2))
        .build();
    let s = fight(&s, "Trampler", &["One", "Two"]);
    let one = named(&s, P1, "One");
    assert!(
        matches!(
            s.pending,
            Some(Decision::AssignCombatDamage { player: P1, .. })
        ),
        "{:?}",
        s.pending
    );
    assert!(assign(&s, P0, &[(Target::Object(one), 5)]).is_err());
    let s = assign(&s, P1, &[(Target::Object(one), 5)]).unwrap();
    assert!(s.find_on_battlefield_named(P1, "Two").is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Rule 109.5: what the attacker's own controller "may" do with its damage
/// stays their choice, made first.
#[test]
fn an_attackers_controller_may_still_assign_its_damage_its_own_way() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, divider(4))
        .permanent(P1, formation())
        .permanent(P1, body("One", 1, 2))
        .permanent(P1, body("Two", 1, 2))
        .build();
    let s = fight(&s, "Divider", &["One", "Two"]);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P0,
                choice: EffectChoice::AssignItsDamageYourself { assigner: P1, .. }
            })
        ),
        "{:?}",
        s.pending
    );
    assert_prompt_readable("own way", &s);
    let mine = option(&s, P0, 1);
    let mine = assign(&mine, P0, &[(Target::Player(P1), 4)]).unwrap();
    assert_eq!(mine.player(P1).life, 16);
    let theirs = option(&s, P0, 0);
    let one = named(&theirs, P1, "One");
    assert!(assign(&theirs, P1, &[(Target::Player(P1), 4)]).is_err());
    let theirs = assign(&theirs, P1, &[(Target::Object(one), 4)]).unwrap();
    assert!(theirs.find_on_battlefield_named(P1, "Two").is_some());
}

/// "If this creature is unblocked, you may have it assign its combat damage
/// to a creature defending player controls."
fn picker(power: i32) -> CardDefinition {
    body("Picker", power, power).with_ability(Ability::Static(
        StaticAbility::AssignUnblockedDamageToACreature {
            filter: ObjectFilter::attached_self(),
        },
    ))
}

/// An exception to rule 510.1b (Cunning Giant): unblocked, all its damage
/// goes to the player, or all of it to one creature they control; never
/// divided, and never to the attacking player's own.
#[test]
fn unblocked_damage_assigned_to_one_creature_the_defending_player_controls() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, picker(4))
        .permanent(P0, body("Mine", 1, 1))
        .permanent(P1, body("One", 1, 2))
        .permanent(P1, body("Two", 1, 2))
        .build();
    let s = fight(&s, "Picker", &[]);
    let (one, two, mine) = (
        Target::Object(named(&s, P1, "One")),
        Target::Object(named(&s, P1, "Two")),
        Target::Object(named(&s, P0, "Mine")),
    );
    let p1 = Target::Player(P1);
    let Some(Decision::AssignCombatDamage {
        player,
        divided_among,
        undivided,
        trample_to,
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!((*player, *undivided), (P0, true));
    assert_eq!(*trample_to, Some(p1));
    assert_eq!(*divided_among, vec![one, two]);
    assert_prompt_readable("one creature", &s);
    assert!(
        assign(&s, P0, &[(one, 2), (two, 2)]).is_err(),
        "not divided"
    );
    assert!(assign(&s, P0, &[(one, 2), (p1, 2)]).is_err(), "not divided");
    assert!(assign(&s, P0, &[(one, 3)]).is_err(), "all of it");
    assert!(assign(&s, P0, &[(mine, 4)]).is_err());
    let face = assign(&s, P0, &[(p1, 4)]).unwrap();
    assert_eq!(face.player(P1).life, 16);
    let kill = assign(&s, P0, &[(two, 4)]).unwrap();
    assert_eq!(kill.player(P1).life, 20);
    assert!(kill.find_on_battlefield_named(P1, "Two").is_none());
    assert!(kill.find_on_battlefield_named(P1, "One").is_some());
}

/// Blocked, or with no creature to hit, it assigns its damage as usual
/// (510.1b-c) and nothing is asked.
#[test]
fn blocked_it_doesnt_assign_damage_to_another_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, picker(4))
        .permanent(P1, body("One", 1, 2))
        .permanent(P1, body("Two", 1, 2))
        .build();
    let s = fight(&s, "Picker", &["One"]);
    assert_eq!(s.turn.step, Step::EndOfCombat);
    assert!(s.find_on_battlefield_named(P1, "One").is_none());
    assert!(s.find_on_battlefield_named(P1, "Two").is_some());
    assert_eq!(s.player(P1).life, 20);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, picker(4))
        .build();
    let s = fight(&s, "Picker", &[]);
    assert_eq!(s.turn.step, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
}

// ----- 702.19c-f Trample over planeswalkers -----------------------------------------

/// A planeswalker with this much loyalty, "{0}: exile this" and "{0}: the
/// active player gains control of this".
fn walker(loyalty: u32) -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Walker",
        "{0}",
        "Test",
        loyalty,
    )
    .with_ability(Ability::activated(
        vec![],
        vec![],
        Effect::exile(Objects::This),
    ))
    .with_ability(Ability::activated(
        vec![],
        vec![],
        Effect::GainControl {
            what: Objects::This,
            player: PlayerRef::ActivePlayer,
            until_end_of_turn: false,
        },
    ))
}

fn stomper(power: i32) -> CardDefinition {
    body("Stomper", power, 7).with_keywords(&[Keyword::TrampleOverPlaneswalkers])
}

/// These creatures of P0's attack P1's planeswalker.
fn attack_walker(scenario: Scenario, attackers: &[&str]) -> GameState {
    let s = scenario.step(Step::DeclareAttackers).build();
    let target = AttackTarget::Planeswalker(named(&s, P1, "Walker"));
    let declared = attackers
        .iter()
        .map(|n| AttackDeclaration {
            attacker: named(&s, P0, n),
            target,
        })
        .collect();
    act(&s, GameAction::declare_attackers(P0, declared).build())
}

fn to_damage(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
            || s.turn.step == Step::EndOfCombat
    })
}

/// Rule 702.19c: unblocked, damage equal to the planeswalker's loyalty and
/// then as much as its controller likes to the planeswalker's controller;
/// deathtouch makes no difference.
#[test]
fn rule_702_19c_past_a_planeswalker_to_its_controller() {
    for stomper in [stomper(5), stomper(5).with_keywords(&[Keyword::Deathtouch])] {
        let s = Scenario::new()
            .permanent(P0, stomper)
            .permanent(P1, walker(3));
        let s = to_damage(&attack_walker(s, &["Stomper"]));
        let walker = Target::Object(named(&s, P1, "Walker"));
        let player = Target::Player(P1);
        assert!(assign(&s, P0, &[(walker, 2), (player, 3)]).is_err());
        assert!(assign(&s, P0, &[(player, 5)]).is_err());
        let after = assign(&s, P0, &[(walker, 3), (player, 2)]).unwrap();
        assert_eq!(after.player(P1).life, 18);
        assert!(after.find_on_battlefield_named(P1, "Walker").is_none());
        assert_eq!(assign(&s, P0, &[(walker, 5)]).unwrap().player(P1).life, 20);
        assert_eq!(
            assign(&s, P0, &[(walker, 4), (player, 1)])
                .unwrap()
                .player(P1)
                .life,
            19
        );
        let detail = queries::pending_description(&s).unwrap().detail.unwrap();
        assert!(
            detail.contains("Once Walker is assigned 3, the rest"),
            "{detail}"
        );
    }
}

/// Rule 702.19f: without it, excess damage stays on the planeswalker, with
/// or without trample; and there's nothing to ask when its loyalty takes all
/// of the damage.
#[test]
fn rule_702_19f_no_damage_to_the_player_without_it() {
    let trampler = body("Trampler", 5, 5).with_keywords(&[Keyword::Trample]);
    for (attacker, name, loyalty) in [(trampler, "Trampler", 3), (stomper(5), "Stomper", 5)] {
        let s = Scenario::new()
            .permanent(P0, attacker)
            .permanent(P1, walker(loyalty));
        let s = to_damage(&attack_walker(s, &[name]));
        assert_eq!(s.pending, None);
        assert_eq!(s.player(P1).life, 20);
        assert!(s.find_on_battlefield_named(P1, "Walker").is_none());
    }
}

/// Rules 702.19b-c: lethal damage to its blockers first, then the
/// planeswalker's loyalty.
#[test]
fn rule_702_19c_blocked_it_tramples_over_both() {
    let s = Scenario::new()
        .permanent(P0, stomper(7))
        .permanent(P1, walker(2))
        .permanent(P1, body("Blocker", 3, 3));
    let s = to_blockers(&attack_walker(s, &["Stomper"]));
    let blocker = named(&s, P1, "Blocker");
    let s = to_damage(&block(&s, P1, blocker, named(&s, P0, "Stomper")));
    let walker = Target::Object(named(&s, P1, "Walker"));
    let (blocker, player) = (Target::Object(blocker), Target::Player(P1));
    assert!(assign(&s, P0, &[(blocker, 2), (walker, 2), (player, 3)]).is_err());
    assert!(assign(&s, P0, &[(blocker, 3), (walker, 1), (player, 3)]).is_err());
    assert!(assign(&s, P0, &[(blocker, 3), (player, 4)]).is_err());
    let after = assign(&s, P0, &[(blocker, 3), (walker, 2), (player, 2)]).unwrap();
    assert_eq!(after.player(P1).life, 18);
    assert!(assign(&s, P0, &[(blocker, 7)]).is_ok());
    assert!(assign(&s, P0, &[(blocker, 3), (walker, 4)]).is_ok());
    let detail = queries::pending_description(&s).unwrap().detail.unwrap();
    assert!(detail.contains("Once Walker is assigned 2 too"), "{detail}");
}

/// Rule 702.19c and its ruling: what other creatures assign to the
/// planeswalker in the same step counts (2 of 7 loyalty from another
/// attacker), what they assign once asked included.
#[test]
fn rule_702_19c_other_attackers_damage_counts() {
    let other = body("Other", 2, 2);
    let s = Scenario::new()
        .permanent(P0, stomper(7))
        .permanent(P0, other)
        .permanent(P1, walker(7));
    let s = to_damage(&attack_walker(s, &["Stomper", "Other"]));
    let walker_id = named(&s, P1, "Walker");
    let (walker_t, player) = (Target::Object(walker_id), Target::Player(P1));
    assert!(assign(&s, P0, &[(walker_t, 4), (player, 3)]).is_err());
    let s = assign(&s, P0, &[(walker_t, 5), (player, 2)]).unwrap();
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(walker_id).is_none());

    // The other one's assignment is a choice too: only then may the first
    // send damage past.
    let s = Scenario::new()
        .permanent(P0, stomper(7))
        .permanent(P0, body("Other", 4, 4).with_keywords(&[Keyword::Trample]))
        .permanent(P1, walker(7))
        .permanent(P1, body("Blocker", 1, 2));
    let s = to_blockers(&attack_walker(s, &["Stomper", "Other"]));
    let blocker = named(&s, P1, "Blocker");
    let s = to_damage(&block(&s, P1, blocker, named(&s, P0, "Other")));
    let walker_t = Target::Object(named(&s, P1, "Walker"));
    let s = assign(&s, P0, &[(Target::Object(blocker), 2), (walker_t, 2)]).unwrap();
    let s = assign(&s, P0, &[(walker_t, 5), (player, 2)]).unwrap();
    assert_eq!(s.player(P1).life, 18);
}

/// Rules 702.19d-e: the planeswalker removed from combat (506.4: it left the
/// battlefield, or its controller changed), all its damage goes to the
/// defending player, past what blocks it; other creatures assign none
/// (506.4c).
#[test]
fn rule_702_19e_a_planeswalker_removed_from_combat() {
    for removal in [0, 1] {
        let s = Scenario::new()
            .permanent(P0, stomper(5))
            .permanent(P0, body("Other", 2, 2).with_keywords(&[Keyword::Trample]))
            .permanent(P1, walker(3))
            .permanent(P1, body("Blocker", 1, 2));
        let s = attack_walker(s, &["Stomper", "Other"]);
        let walker = named(&s, P1, "Walker");
        let s = act(&s, GameAction::pass(P0));
        let s = activate(&s, P1, walker, removal, vec![], Payment::default()).unwrap();
        let s = resolve_top(&s);
        let unblocked = to_damage(&s);
        assert_eq!(unblocked.pending, None);
        assert_eq!(unblocked.player(P1).life, 15);

        let blocker = named(&s, P1, "Blocker");
        let stomper = named(&s, P0, "Stomper");
        let s = to_damage(&block(&to_blockers(&s), P1, blocker, stomper));
        let (blocker, player) = (Target::Object(blocker), Target::Player(P1));
        assert!(assign(&s, P0, &[(blocker, 1), (player, 4)]).is_err());
        let s = assign(&s, P0, &[(blocker, 2), (player, 3)]).unwrap();
        assert_eq!(s.player(P1).life, 17);
    }
}

/// Rule 702.19d: blocked, with none of its blockers left, it has the
/// planeswalker alone to assign lethal damage to.
#[test]
fn rule_702_19d_no_blockers_left() {
    let blocker = body("Blocker", 1, 2).with_ability(Ability::activated(
        vec![],
        vec![],
        Effect::exile(Objects::This),
    ));
    let s = Scenario::new()
        .permanent(P0, stomper(5))
        .permanent(P1, walker(3))
        .permanent(P1, blocker);
    let s = to_blockers(&attack_walker(s, &["Stomper"]));
    let blocker = named(&s, P1, "Blocker");
    let s = block(&s, P1, blocker, named(&s, P0, "Stomper"));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&activate(&s, P1, blocker, 0, vec![], Payment::default()).unwrap());
    let s = to_damage(&s);
    let (walker, player) = (Target::Object(named(&s, P1, "Walker")), Target::Player(P1));
    assert!(assign(&s, P0, &[(walker, 2), (player, 3)]).is_err());
    let s = assign(&s, P0, &[(walker, 3), (player, 2)]).unwrap();
    assert_eq!(s.player(P1).life, 18);
}

/// Rule 702.19c: the attacked planeswalker, a creature too, blocks: it
/// must be assigned lethal damage and damage equal to its loyalty.
#[test]
fn rule_702_19c_the_planeswalker_blocks() {
    let mut walker = walker(3);
    walker.types.push(CardType::Creature);
    walker.power = Some(4);
    walker.toughness = Some(4);
    let s = Scenario::new()
        .permanent(P0, stomper(6))
        .permanent(P1, walker);
    let s = to_blockers(&attack_walker(s, &["Stomper"]));
    let id = named(&s, P1, "Walker");
    let s = to_damage(&block(&s, P1, id, named(&s, P0, "Stomper")));
    let (walker, player) = (Target::Object(id), Target::Player(P1));
    assert!(assign(&s, P0, &[(walker, 3), (player, 3)]).is_err());
    let s = assign(&s, P0, &[(walker, 4), (player, 2)]).unwrap();
    assert_eq!(s.player(P1).life, 18);
}
