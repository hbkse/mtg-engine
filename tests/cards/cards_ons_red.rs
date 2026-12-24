//! Behaviour tests for the red Onslaught (ONS) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Battering Craghorn: "Morph {1}{R}{R}": cast face down for {3} as a
/// nameless 2/2, then turned face up for {1}{R}{R} into a 3/1 first
/// striker.
#[test]
fn battering_craghorn_is_cast_face_down_and_turned_up_for_its_morph_cost() {
    let s = Scenario::new()
        .hand(P0, &[BATTERING_CRAGHORN])
        .mana(P0, ManaType::Red, 6)
        .build();
    let card = s.find_in_hand(P0, &BATTERING_CRAGHORN).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
    assert_eq!(s.player(P0).mana_pool.total(), 3, "{{3}} paid");
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(1)));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Aether Charge: the Beast deals the damage, to an opponent or a
/// planeswalker.
#[test]
fn aether_charge_has_the_beast_deal_four() {
    let s = Scenario::new()
        .battlefield(P0, &[AETHER_CHARGE])
        .hand(P0, &[RAVENOUS_BALOTH])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = play(&s, P0, &RAVENOUS_BALOTH, vec![]);
    let me = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Player(P0)],
    };
    assert!(apply(&s, me, &ApplyFlags::NONE).is_err());
    let s = option(
        &resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)])),
        P0,
        1,
    );
    assert_eq!(s.player(P1).life, 16);
}

/// Aggravated Assault: untapped creatures attack again, then another main
/// phase.
#[test]
fn aggravated_assault_adds_a_combat_and_a_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[AGGRAVATED_ASSAULT, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = Scenario::new().mana(P0, ManaType::Red, 5).add_to(&s);
    let s = use_ability(&s, P0, &AGGRAVATED_ASSAULT, "additional combat", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(!s.object(bears).unwrap().tapped);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.turn.active_player, P0);
}

/// Butcher Orgg: unblocked, its damage divided among the defending player
/// and their creatures.
#[test]
fn butcher_orgg_divides_its_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BUTCHER_ORGG])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (orgg, bears, giant) = (
        bf(&s, P0, &BUTCHER_ORGG),
        bf(&s, P1, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
    );
    let s = attack(&s, P0, &[orgg], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let to = |target, amount| DamageAssignment { target, amount };
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![
                to(Target::Object(bears), 2),
                to(Target::Object(giant), 3),
                to(Target::Player(P1), 1),
            ],
        },
    );
    assert!(s.creatures_controlled_by(P1).is_empty());
    assert_eq!(s.player(P1).life, 19);
}

/// Chain of Plasma: the damaged player, or the permanent's controller, may
/// discard a card to copy it.
#[test]
fn chain_of_plasma_bounces_back() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CHAIN_OF_PLASMA, FOREST])
        .hand(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &CHAIN_OF_PLASMA, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = option(&choose(&s, P1, vec![forest]), P1, 1);
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bears)]));
    // The Bears' controller: player 0, who declines.
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.stack.is_empty());
}

/// Commando Raid: the damaged player's creature takes its power in damage.
#[test]
fn commando_raid_shoots_a_creature_of_the_damaged_player() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[COMMANDO_RAID])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = play(&s, P0, &COMMANDO_RAID, vec![Target::Object(giant)]);
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(
        option(&s, P0, 0)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_some()
    );
    assert!(
        option(&s, P0, 1)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_none()
    );
}

/// Custody Battle: the creature's controller pays a land in their upkeep,
/// or the other player takes it.
#[test]
fn custody_battle_costs_a_land_or_the_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .attached(P1, &CUSTODY_BATTLE, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let forest = bf(&s, P0, &FOREST);
    assert_eq!(
        choose(&s, P0, vec![forest])
            .object(bears)
            .unwrap()
            .controller,
        P0
    );
    assert_eq!(choose(&s, P0, vec![]).object(bears).unwrap().controller, P1);
}

/// Erratic Explosion: the first nonland card's mana value; everything
/// revealed goes to the bottom.
#[test]
fn erratic_explosion_deals_the_revealed_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[ERRATIC_EXPLOSION])
        .library(P0, &[FOREST, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = play(&s, P0, &ERRATIC_EXPLOSION, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 16);
    let revealed = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, revealed);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        find_in_library(&s, P0, &SHOCK),
        s.player(P0).library.first().copied()
    );
}

/// Goblin Pyromancer: +3/+0 for every Goblin creature, all Goblins destroyed
/// at the end step.
#[test]
fn goblin_pyromancer_burns_out() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_PIKER, GRIZZLY_BEARS])
        .hand(P0, &[GOBLIN_PYROMANCER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let s = resolve_top(&play(&s, P0, &GOBLIN_PYROMANCER, vec![]));
    assert_eq!(pt(&s, piker), (5, 1));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert_eq!(s.creatures_controlled_by(P0), [bf(&s, P0, &GRIZZLY_BEARS)]);
}

/// Goblin Sharpshooter stays tapped in the untap step, and untaps as a
/// creature dies.
#[test]
fn goblin_sharpshooter_untaps_only_for_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_SHARPSHOOTER])
        .battlefield(P1, &[FUGITIVE_WIZARD, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let shooter = bf(&s, P0, &GOBLIN_SHARPSHOOTER);
    let shoot = |s: &GameState, card: &OracleId| {
        let at = vec![Target::Object(bf(s, P1, card))];
        resolve_top(&use_ability(s, P0, &GOBLIN_SHARPSHOOTER, "deals 1", at).unwrap())
    };
    let s = resolve_stack(&shoot(&s, &FUGITIVE_WIZARD));
    assert!(!s.object(shooter).unwrap().tapped);
    let s = resolve_stack(&shoot(&s, &GRIZZLY_BEARS));
    assert!(s.object(shooter).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(shooter).unwrap().tapped);
}

/// Insurrection: every creature, untapped, hasty, for the turn.
#[test]
fn insurrection_takes_everything_for_a_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[INSURRECTION])
        .mana(P0, ManaType::Red, 8)
        .unknown_library(P1, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &INSURRECTION, vec![]);
    assert!(!s.object(bears).unwrap().tapped && s.has_keyword(bears, Keyword::Haste));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.player(P1).life, 18);
}

/// Kaboom!: a separate reveal for each target, in turn order, a player's
/// planeswalkers before or after them as its controller chooses (ruling).
#[test]
fn kaboom_handles_each_target_in_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[JACE_BELEREN])
        .hand(P0, &[KABOOM])
        .library(P0, &[SHOCK, FOREST, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let jace = bf(&s, P1, &JACE_BELEREN);
    let all = vec![Target::Player(P1), Target::Object(jace), Target::Player(P0)];
    let s = play(&s, P0, &KABOOM, all);
    // You first: Shock.
    assert_eq!(s.player(P0).life, 19);
    // Then the opponent and Jace: here Jace first, for the Bears' 2.
    let s = choose(&s, P0, vec![jace]);
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 1);
    let two = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, two);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Lavamancer's Skill: a Wizard has both abilities (ruling).
#[test]
fn lavamancers_skill_is_better_on_a_wizard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FUGITIVE_WIZARD])
        .attached(P0, &LAVAMANCERS_SKILL, P0, &GRIZZLY_BEARS)
        .attached(P0, &LAVAMANCERS_SKILL, P0, &FUGITIVE_WIZARD)
        .build();
    let abilities = |card: &OracleId| {
        let c = s.characteristics(bf(&s, P0, card)).unwrap();
        c.abilities.len()
    };
    assert_eq!(abilities(&GRIZZLY_BEARS), 1);
    assert_eq!(abilities(&FUGITIVE_WIZARD), 2);
}

/// Mana Echoes counts creatures, not types, the entering one included
/// (rulings), and its ability uses the stack.
#[test]
fn mana_echoes_counts_the_kin_you_control() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MANA_ECHOES, GLORY_SEEKER, FUGITIVE_WIZARD, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[GLORY_SEEKER])
        .hand(P0, &[GLORY_SEEKER])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = play(&s, P0, &GLORY_SEEKER, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    // Two Human Soldiers and a Human Wizard.
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
}

/// Menacing Ogre: whoever chose the highest number loses that much life; its
/// controller among them, two counters.
#[test]
fn menacing_ogre_rewards_the_highest_number() {
    let game = |numbers: [usize; 2]| {
        let s = Scenario::new()
            .hand(P0, &[MENACING_OGRE])
            .mana(P0, ManaType::Red, 5)
            .build();
        let s = resolve_top(&play(&s, P0, &MENACING_OGRE, vec![]));
        let s = option(&option(&s, P0, numbers[0]), P1, numbers[1]);
        let ogre = bf(&s, P0, &MENACING_OGRE);
        (s.player(P0).life, s.player(P1).life, pt(&s, ogre).0)
    };
    assert_eq!(game([3, 1]), (17, 20, 5));
    assert_eq!(game([1, 3]), (20, 17, 3));
    assert_eq!(game([2, 2]), (18, 18, 5));
}

/// Risky Move changes hands each upkeep; gaining it from another player
/// risks a creature on a coin flip.
#[test]
fn risky_move_passes_around() {
    let mut seen = [false; 2];
    for seed in 0..8 {
        let s = Scenario::new()
            .seed(seed)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P1, &[RISKY_MOVE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = advance_until(&s, |s| s.turn.step == Step::Draw);
        assert!(s.find_on_battlefield(P0, &RISKY_MOVE).is_some());
        let lost = s.object(bears).unwrap().controller == P1;
        seen[usize::from(lost)] = true;
    }
    assert_eq!(seen, [true, true]);
}

/// Skittish Valesk turns face down on a lost flip, and can be turned up
/// again.
#[test]
fn skittish_valesk_hides_on_a_lost_flip() {
    let mut seen = [false; 2];
    for seed in 0..8 {
        let s = Scenario::new()
            .seed(seed)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[SKITTISH_VALESK])
            .unknown_library(P0, 3)
            .build();
        let valesk = bf(&s, P0, &SKITTISH_VALESK);
        let s = advance_until(&s, |s| s.turn.step == Step::Draw);
        let down = s.object(valesk).unwrap().face_down;
        assert_eq!(pt(&s, valesk), if down { (2, 2) } else { (5, 5) });
        seen[usize::from(down)] = true;
    }
    assert_eq!(seen, [true, true]);
}

/// Spitfire Handler can block only what's no stronger than it, as it is now.
#[test]
fn spitfire_handler_needs_the_power_to_block() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPITFIRE_HANDLER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (handler, bears) = (bf(&s, P0, &SPITFIRE_HANDLER), bf(&s, P1, &GRIZZLY_BEARS));
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let pumped = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let pumped = act(&pumped, GameAction::pass(P1));
    let pumped = use_ability(&pumped, P0, &SPITFIRE_HANDLER, "gets +1/+0", vec![]).unwrap();
    let blocks = |s: &GameState| {
        try_declare_blocks(&to_declare_blockers(s), P0, &[(handler, bears)]).is_ok()
    };
    assert!(!blocks(&s));
    assert!(blocks(&resolve_top(&pumped)));
}

/// Tephraderm answers a creature's damage and a spell's, even as it dies
/// (ruling).
#[test]
fn tephraderm_hits_back() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEPHRADERM])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK])
        .build();
    let (tephraderm, giant) = (bf(&s, P0, &TEPHRADERM), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[tephraderm], P1);
    let s = act(
        &Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s),
        GameAction::pass(P0),
    );
    let s = play(&s, P1, &SHOCK, vec![Target::Object(tephraderm)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let s = block(&to_declare_blockers(&s), P1, giant, tephraderm);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert!(s.find_on_battlefield(P0, &TEPHRADERM).is_none());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// Thoughtbound Primoc goes to whoever controls the most Wizards.
#[test]
fn thoughtbound_primoc_follows_the_wizards() {
    let game = |mine: usize, theirs: usize| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[THOUGHTBOUND_PRIMOC])
            .battlefield(P0, &vec![FUGITIVE_WIZARD; mine])
            .battlefield(P1, &vec![FUGITIVE_WIZARD; theirs])
            .unknown_library(P0, 3)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Draw);
        s.find_on_battlefield(P1, &THOUGHTBOUND_PRIMOC).is_some()
    };
    assert!(game(0, 1));
    assert!(!game(1, 1));
    assert!(!game(2, 1));
}

/// Wave of Indifference: exactly X targets.
#[test]
fn wave_of_indifference_stops_x_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, GOBLIN_PIKER])
        .hand(P0, &[WAVE_OF_INDIFFERENCE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (bears, piker) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &GOBLIN_PIKER));
    let both = vec![Target::Object(bears), Target::Object(piker)];
    let card = &WAVE_OF_INDIFFERENCE;
    assert!(try_cast(&s, P0, card, both.clone(), Payment::from_pool()).is_err());
    let s = resolve_top(&cast_x(&s, P0, card, both, 2, Payment::from_pool()));
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    if s.pending.is_some() {
        assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
    }
}

/// Words of War: the target is chosen as the ability is activated; the
/// damage comes instead of the draw.
#[test]
fn words_of_war_shoots_instead_of_drawing() {
    let s = Scenario::new()
        .battlefield(P0, &[WORDS_OF_WAR, STORM_CROW])
        .hand(P0, &[AIRBORNE_AID])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let target = vec![Target::Player(P1)];
    let s = resolve_top(&use_ability(&s, P0, &WORDS_OF_WAR, "next time", target).unwrap());
    let s = play(&s, P0, &AIRBORNE_AID, vec![]);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).library.len(), 3);
}
