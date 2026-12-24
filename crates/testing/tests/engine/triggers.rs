//! Triggered abilities (rule 603): enters, dies, cast, attack, combat and
//! noncombat damage, life gain and loss, draws, landfall, tap triggers,
//! intervening-if conditions, modal triggers and delayed triggers.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn enters_the_battlefield_triggers_and_tokens() {
    let mut g = Game::from(
        Scenario::new()
            .hand(P0, &[HELPFUL_HUNTER, PRIDEFUL_PARENT])
            .mana(P0, ManaType::White, 5)
            .library(P0, &[FOREST; 5])
            .hand(P1, &[HEROS_DOWNFALL])
            .mana(P1, ManaType::Black, 3),
    );
    let hunter = g.hand(P0, &HELPFUL_HUNTER);
    let parent = g.hand(P0, &PRIDEFUL_PARENT);
    let hand_before = g.s.player(P0).hand.len();

    g.act(GameAction::cast(P0, hunter).build());
    g.resolve_top();
    // The trigger is on the stack, not yet resolved.
    assert_eq!(g.s.stack.len(), 1);
    assert_eq!(g.s.player(P0).hand.len(), hand_before - 1);
    g.resolve_top();
    assert_eq!(g.s.player(P0).hand.len(), hand_before, "drew a card");

    g.act(GameAction::cast(P0, parent).build());
    g.resolve_top();
    g.resolve_top();
    let cat = g.s.find_on_battlefield_named(P0, "Cat Token").unwrap();
    assert!(g.s.object(cat).unwrap().card.is_token);
    assert_eq!(g.s.creatures_controlled_by(P0).len(), 3);

    // Tokens cease to exist when they leave the battlefield (rule 704.5d).
    let downfall = g.hand(P1, &HEROS_DOWNFALL);
    g.pass();
    g.act(
        GameAction::cast(P1, downfall)
            .targets(vec![Target::Object(cat)])
            .build(),
    );
    g.resolve_top();
    assert!(g.s.object(cat).is_none());
    assert!(g.s.player(P0).graveyard.is_empty());
}

#[test]
fn another_creature_entering_triggers_and_is_the_extra_target() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FOREST, FOREST, GOOD_FORTUNE_UNICORN, HINTERLAND_SANCTIFIER],
        )
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests)));
    assert_eq!(
        s.stack.len(),
        2,
        "Unicorn and Sanctifier both trigger (603.6a)"
    );
    let s = resolve_top(&resolve_top(&s));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1,
        "\"that creature\""
    );
    assert_eq!(s.player(P0).life, 21);
    // The opponent's creatures don't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[HINTERLAND_SANCTIFIER])
        .active_player(P1)
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests)));
    assert!(s.stack.is_empty());
}

#[test]
fn prowess_and_cast_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, ELEMENTALIST_ADEPT, CRACKLING_CYCLOPS])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let adept = s.find_on_battlefield(P0, &ELEMENTALIST_ADEPT).unwrap();
    let cyclops = s.find_on_battlefield(P0, &CRACKLING_CYCLOPS).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(adept)],
        Payment::tap(&[forest]),
    );
    assert_eq!(
        s.stack.len(),
        3,
        "the spell plus two cast triggers above it (601.2i)"
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(adept), Some(3), "prowess resolved before the spell");
    assert_eq!(s.power(cyclops), Some(3));
    let s = resolve_top(&s);
    assert_eq!(s.power(adept), Some(6));

    // A creature spell doesn't trigger prowess.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, ELEMENTALIST_ADEPT])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests));
    assert_eq!(s.stack.len(), 1);

    // Rite of the Dragoncaller: an instant makes a Dragon.
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, RITE_OF_THE_DRAGONCALLER])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::tap(&[island])));
    assert!(s.find_on_battlefield_named(P0, "Dragon Token").is_some());
}

#[test]
fn combat_damage_to_a_player_and_life_gain_triggers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                EAGER_TRUFFLESNOUT,
                HEALERS_HAWK,
                AJANIS_PRIDEMATE,
                MARAUDING_BLIGHT_PRIEST,
            ],
        )
        .build();
    let boar = s.find_on_battlefield(P0, &EAGER_TRUFFLESNOUT).unwrap();
    let hawk = s.find_on_battlefield(P0, &HEALERS_HAWK).unwrap();
    let pridemate = s.find_on_battlefield(P0, &AJANIS_PRIDEMATE).unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![boar, hawk]
                .into_iter()
                .map(|a| AttackDeclaration {
                    attacker: a,
                    target: AttackTarget::Player(P1),
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s); // -> declare blockers
    let s = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s); // -> combat damage
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).life, 21, "lifelink");
    // Trufflesnout's Food trigger, Pridemate's and Blight-Priest's life-gain triggers.
    assert_eq!(s.stack.len(), 3);
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
    assert_eq!(
        s.object(pridemate)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.player(P1).life, 14, "Blight-Priest");
}

#[test]
fn landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITFIRE_LAGAC, MOSSBORN_HYDRA, ELFSWORN_GIANT])
        .hand(P0, &[FOREST])
        // Scenario permanents skip "enters with" replacements; give the hydra its counter.
        .counters(P0, &MOSSBORN_HYDRA, CounterKind::PlusOnePlusOne, 1)
        .build();
    let hydra = s.find_on_battlefield(P0, &MOSSBORN_HYDRA).unwrap();
    assert_eq!(s.power(hydra), Some(1));
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 3, "three landfall triggers");
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 19, "Spitfire Lagac");
    assert_eq!(s.power(hydra), Some(2), "counters doubled");
    assert!(
        s.find_on_battlefield_named(P0, "Elf Warrior Token")
            .is_some()
    );

    // Cast Mossborn Hydra: it enters with its counter (614.1c).
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[MOSSBORN_HYDRA])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOSSBORN_HYDRA,
        vec![],
        Payment::tap(&forests),
    ));
    let hydra = s.find_on_battlefield(P0, &MOSSBORN_HYDRA).unwrap();
    assert_eq!(
        s.toughness(hydra),
        Some(1),
        "a 0/0 that survives thanks to its counter"
    );
}

#[test]
fn dies_triggers_look_back() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIDNIGHT_REAPER, BEAR_CUB])
        .library(P0, &[FOREST])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SAVANNAH_LIONS])
        .hand(P1, &[HEROS_DOWNFALL])
        .build();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::tap(&swamps),
    ));
    assert_eq!(
        s.stack.len(),
        1,
        "Midnight Reaper triggers on a nontoken creature you control dying"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);

    // A token dying doesn't trigger it; neither does an opponent's creature.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIDNIGHT_REAPER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SAVANNAH_LIONS])
        .hand(P1, &[HEROS_DOWNFALL])
        .permanent(
            P0,
            CardDefinition::creature_token("Cat", &[Color::White], &["Cat"], 1, 1),
        )
        .build();
    let token = s.find_on_battlefield_named(P0, "Cat Token").unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(token)],
        Payment::tap(&swamps),
    ));
    assert!(s.stack.is_empty());
}

#[test]
fn morbid_changes_the_effect() {
    let banshee = |died: bool| {
        let s = Scenario::new()
            .creature_died_this_turn(died)
            .battlefield(P0, &[SWAMP; 5])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[TRAGIC_BANSHEE])
            .build();
        let swamps = s.find_all_on_battlefield(P0, &SWAMP);
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TRAGIC_BANSHEE,
            vec![],
            Payment::tap(&swamps),
        ));
        let s = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE,
        )
        .unwrap();
        (resolve_top(&s), angel)
    };
    let (s, angel) = banshee(false);
    assert_eq!(s.power(angel), Some(3));
    let (s, angel) = banshee(true);
    assert!(s.object(angel).is_none(), "-13/-13 kills it");
}

#[test]
fn beginning_of_combat_and_attack_triggers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LEONIN_VANGUARD,
                BEAR_CUB,
                SAVANNAH_LIONS,
                BATTLESONG_BERSERKER,
            ],
        )
        .build();
    let vanguard = s.find_on_battlefield(P0, &LEONIN_VANGUARD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&s); // main -> beginning of combat
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert_eq!(s.stack.len(), 1, "Leonin Vanguard: three or more creatures");
    let s = resolve_top(&s);
    assert_eq!(s.power(vanguard), Some(2));
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(&s); // -> declare attackers
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "Battlesong Berserker wants a target"
    );
    let s = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bear)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Menace));

    // Fewer than three creatures: no Vanguard trigger.
    let s = Scenario::new()
        .battlefield(P0, &[LEONIN_VANGUARD, BEAR_CUB])
        .build();
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
}

#[test]
fn upkeep_triggers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[PHYREXIAN_ARENA, DRAGONMASTER_OUTCAST])
        .battlefield(P0, &[MOUNTAIN; 6])
        .library(P0, &[FOREST, FOREST])
        .build();
    let mut s = s;
    // End -> cleanup -> P0's untap -> upkeep.
    while s.turn.step != Step::Upkeep {
        s = apply(&s, GameAction::pass(s.priority.unwrap()), &ApplyFlags::NONE).unwrap();
    }
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.stack.len(), 2, "Arena and Outcast (six lands)");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Dragon Token").is_some());
}

#[test]
fn equipment_landfall_and_graveyard_recursion() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ADVENTURING_GEAR, P0, &BEAR_CUB)
        .hand(P0, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.power(bear), Some(4));

    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 5])
        .hand(P0, &[SHIPWRECK_DOWSER])
        .graveyard(P0, &[OPT, BEAR_CUB])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIPWRECK_DOWSER,
        vec![],
        Payment::tap(&islands),
    ));
    let s = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(opt)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

#[test]
fn raid_triggers_only_if_you_attacked() {
    // Storm Fleet Spy's enters trigger is an intervening-if (rule 603.4).
    let spy = |attacked: bool| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .attacked_this_turn(attacked)
            .battlefield(P0, &[ISLAND; 3])
            .hand(P0, &[STORM_FLEET_SPY])
            .library(P0, &[ISLAND])
            .build();
        let lands = s.find_all_on_battlefield(P0, &ISLAND);
        resolve_top(&cast(
            &s,
            P0,
            &STORM_FLEET_SPY,
            vec![],
            Payment::tap(&lands),
        ))
    };
    assert_eq!(spy(true).stack.len(), 1, "trigger waiting to resolve");
    assert_eq!(spy(false).stack.len(), 0, "never triggered");

    // Searslicer Goblin: end-step trigger.
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .attacked_this_turn(true)
        .battlefield(P0, &[SEARSLICER_GOBLIN])
        .build();
    let s = resolve_top(&s); // both pass: main phase ends, end step begins
    assert_eq!(s.turn.step, Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        s.creatures_controlled_by(P0).len(),
        2,
        "Goblin token created"
    );
}

#[test]
fn massacre_wurm_that_player() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MASSACRE_WURM])
        .battlefield(P1, &[BEAR_CUB, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[HEROS_DOWNFALL])
        .build();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::tap(&swamps),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn life_loss_triggers() {
    // Sanguine Syphoner drains; Bloodthirsty Conqueror gains on opponent's loss.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SANGUINE_SYPHONER, BLOODTHIRSTY_CONQUEROR])
        .build();
    let syphoner = s.find_on_battlefield(P0, &SANGUINE_SYPHONER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[syphoner], P1));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.stack.len(), 1, "Conqueror triggered on the life loss");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn second_card_drawn_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ERUDITE_WIZARD, MYSTIC_ARCHAEOLOGIST])
        .battlefield(P0, &[ISLAND; 5])
        .library(P0, &[FOREST; 3])
        .build();
    let wizard = s.find_on_battlefield(P0, &ERUDITE_WIZARD).unwrap();
    let archaeologist = s.find_on_battlefield(P0, &MYSTIC_ARCHAEOLOGIST).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s =
        resolve_top(&activate(&s, P0, archaeologist, 0, vec![], Payment::tap(&islands)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.stack.len(), 1, "only the second draw triggers");
    let s = resolve_top(&s);
    assert_eq!(s.power(wizard), Some(3));
}

#[test]
fn noncombat_damage_to_an_opponent_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[NIV_MIZZET_VISIONARY, MOUNTAIN])
        .hand(P0, &[BURST_LIGHTNING])
        .library(P0, &[FOREST; 3])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
}

#[test]
fn the_dying_creatures_own_dies_trigger_looks_back() {
    // Rule 603.10a: Vengeful Bloodwitch sees its own death.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VENGEFUL_BLOODWITCH])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let witch = s.find_on_battlefield(P0, &VENGEFUL_BLOODWITCH).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[witch], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: witch,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(s.find_in_graveyard(P0, &VENGEFUL_BLOODWITCH).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn granted_dies_trigger_and_destroy_all_life_gain() {
    // Undying Malice grants "when this dies, return it tapped with a
    // +1/+1 counter" (613.1f); Fumigate destroys all and gains 1 each.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SWAMP])
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[UNDYING_MALICE, FUMIGATE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDYING_MALICE,
        vec![Target::Object(bear)],
        Payment::tap(&[swamp]),
    ));
    let s = resolve_top(&cast(&s, P0, &FUMIGATE, vec![], Payment::tap(&plains)));
    assert_eq!(s.player(P0).life, 22, "two creatures destroyed");
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.stack.len(), 1, "the granted trigger");
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).expect("returned");
    let obj = s.object(bear).unwrap();
    assert!(obj.tapped);
    assert_eq!(obj.counter(&CounterKind::PlusOnePlusOne), 1);
}

#[test]
fn modal_triggered_ability_chooses_a_mode_on_the_stack() {
    // Apothecary Stomper (rule 603.3c / 700.2).
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[APOTHECARY_STOMPER])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &APOTHECARY_STOMPER,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::TriggerMode { player: P0, ref available, .. }) if *available == vec![0, 1]
    ));
    // Mode 1: gain 4 life, no targets.
    let gained = resolve_top(&option(&s, P0, 1));
    assert_eq!(gained.player(P0).life, 24);
    // Mode 0: two counters on target creature you control.
    let s = option(&s, P0, 0);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(4));
}

#[test]
fn delayed_trigger_returns_the_card_at_the_next_end_step() {
    // Charming Prince's third mode (rule 603.7a-c).
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, BEAR_CUB])
        .hand(P0, &[CHARMING_PRINCE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHARMING_PRINCE,
        vec![],
        Payment::tap(&plains),
    ));
    let s = option(&s, P0, 2);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_none(),
        "exiled: {:#?}",
        s.log
            .iter()
            .map(|l| l.render())
            .rev()
            .take(25)
            .collect::<Vec<_>>()
    );
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(
        s.stack.len(),
        1,
        "the delayed trigger is on the stack: {:#?}",
        s.log
            .iter()
            .map(|l| l.render())
            .rev()
            .take(25)
            .collect::<Vec<_>>()
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some(), "returned");
    assert!(s.delayed_triggers.is_empty(), "triggers only once (603.7b)");
}

#[test]
fn nine_lives_familiar_comes_back_with_one_fewer_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[NINE_LIVES_FAMILIAR])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NINE_LIVES_FAMILIAR,
        vec![],
        Payment::tap(&swamps),
    ));
    let cat = s.find_on_battlefield(P0, &NINE_LIVES_FAMILIAR).unwrap();
    let revival = CounterKind::Named("revival".into());
    assert_eq!(
        s.object(cat).unwrap().counter(&revival),
        8,
        "cast, so it enters with counters"
    );
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Next turn it can attack; it dies blocked by the bear.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let cat = s
        .find_on_battlefield(P0, &NINE_LIVES_FAMILIAR)
        .unwrap_or_else(|| {
            panic!(
                "{:#?}",
                s.log
                    .iter()
                    .map(|l| l.render())
                    .rev()
                    .take(40)
                    .collect::<Vec<_>>()
            )
        });
    let s = attack(&s, P0, &[cat], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, cat);
    let s = advance_until(&s, |s| {
        s.find_in_graveyard(P0, &NINE_LIVES_FAMILIAR).is_some() && s.stack.len() == 1
    });
    let s = resolve_top(&s);
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let s = resolve_top(&s);
    let cat = s
        .find_on_battlefield(P0, &NINE_LIVES_FAMILIAR)
        .expect("returned");
    assert_eq!(s.object(cat).unwrap().counter(&revival), 7);
}

/// Rules 603.7c / 608.2h: what returns a turn later still counts the counters
/// it had when it died.
#[test]
fn nine_lives_familiar_that_dies_in_an_end_step_returns_in_the_next() {
    let mut s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[NINE_LIVES_FAMILIAR, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[HEROS_DOWNFALL])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let revival = CounterKind::Named("revival".into());
    let cat = s.find_on_battlefield(P0, &NINE_LIVES_FAMILIAR).unwrap();
    let object = s.object_mut(cat).unwrap();
    object.counters.insert(revival.clone(), 7);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let target = vec![Target::Object(cat)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        target,
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::End && s.stack.len() == 1
    });
    let s = resolve_top(&s);
    let cat = s
        .find_on_battlefield(P0, &NINE_LIVES_FAMILIAR)
        .expect("returned");
    assert_eq!(s.object(cat).unwrap().counter(&revival), 6);
}

#[test]
fn counters_put_trigger_fires_once_each_turn() {
    // Exemplar of Light: two lifelink hits, two counters, one card.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EXEMPLAR_OF_LIGHT, HEALERS_HAWK, HEALERS_HAWK])
        .library(P0, &[FOREST; 3])
        .build();
    let exemplar = s.find_on_battlefield(P0, &EXEMPLAR_OF_LIGHT).unwrap();
    let hawks = s.find_all_on_battlefield(P0, &HEALERS_HAWK);
    let s = attack(&s, P0, &hawks, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(
        s.object(exemplar)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.player(P0).hand.len(), 1, "drew exactly once");
}

#[test]
fn triggered_ability_from_the_graveyard() {
    // Flamewake Phoenix's ferocious trigger works from the graveyard (113.6).
    let s = Scenario::new()
        .battlefield(P0, &[RAMPAGING_BALOTHS, MOUNTAIN])
        .graveyard(P0, &[FLAMEWAKE_PHOENIX])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
    });
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    let s = apply(
        &s,
        GameAction::PayCost {
            player: P0,
            payment: Some(Payment::tap(&[mountain])),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FLAMEWAKE_PHOENIX).is_some());
}

#[test]
fn fishing_pole_baits_and_fishes() {
    let s = Scenario::new()
        .battlefield(P0, &[FISHING_POLE, BEAR_CUB, FOREST, FOREST, FOREST])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .build();
    let pole = s.find_on_battlefield(P0, &FISHING_POLE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    // Equip {2}.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bear.min(pole),
            0,
            vec![Target::Object(bear)],
            Payment::tap(&forests[..2]),
        )
        .or_else(|_| {
            activate(
                &s,
                P0,
                pole,
                0,
                vec![Target::Object(bear)],
                Payment::tap(&forests[..2]),
            )
        })
        .unwrap(),
    );
    assert_eq!(s.object(pole).unwrap().attached_to, Some(bear));
    // The bear gained "{1}, {T}, Tap Fishing Pole: put a bait counter".
    let mut payment = Payment::tap(&forests[2..]);
    payment.additional = vec![AdditionalCost::Tap(vec![pole])];
    let s = resolve_top(&activate(&s, P0, bear, 0, vec![], payment).unwrap());
    let bait = CounterKind::Named("bait".into());
    assert_eq!(s.object(pole).unwrap().counter(&bait), 1);
    assert!(s.object(bear).unwrap().tapped && s.object(pole).unwrap().tapped);
    // Next untap step: the bear untaps, a bait counter becomes a Fish.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.object(pole).unwrap().counter(&bait), 0);
    assert!(s.permanents().any(|o| o.card.name == "Fish Token"));
}

#[test]
fn immersturm_predator_triggers_when_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMERSTURM_PREDATOR, BEAR_CUB])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .build();
    let predator = s.find_on_battlefield(P0, &IMMERSTURM_PREDATOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(bear)];
    let s = resolve_top(&activate(&s, P0, predator, 2, vec![], payment).unwrap());
    assert!(s.object(predator).unwrap().tapped);
    assert!(s.has_keyword(predator, Keyword::Indestructible));
    // Becoming tapped triggered: choose up to one card in a graveyard.
    assert!(matches!(
        s.pending,
        Some(Decision::TriggerTargets { player: P0, .. })
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(
        s.object(predator)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Attacking taps it too.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IMMERSTURM_PREDATOR])
        .build();
    let predator = s.find_on_battlefield(P0, &IMMERSTURM_PREDATOR).unwrap();
    let s = attack(&s, P0, &[predator], P1);
    // No card in any graveyard: the optional target is left unchosen.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(predator)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// "When you cast this spell while you control a creature, you gain 3
/// life."
fn cast_while_you_control_a_creature() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-cast-while"), "Cast While", "{0}").with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::you_cast_this_spell()),
                condition: Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature().you_control()),
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
            },
            vec![],
            Effect::gain_life(3),
        ),
    )
}

#[test]
fn a_trigger_condition_is_checked_only_as_the_event_happens() {
    // Rule 603.2: "while you control a creature" is part of the trigger
    // event, not an intervening "if" (603.4): the Bear Cub dying before the
    // ability resolves doesn't stop it.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, cast_while_you_control_a_creature())
        .hand(P0, &[STAB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Cast While").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "triggered");
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAB,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);

    // No creature as it's cast: no trigger.
    let s = Scenario::new()
        .card_in_hand(P0, cast_while_you_control_a_creature())
        .build();
    let card = s.player(P0).hand[0];
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1, "no trigger");
}
