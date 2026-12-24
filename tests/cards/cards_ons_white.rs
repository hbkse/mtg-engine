//! Onslaught (ONS): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Astral Slide: any player's cycling; the exiled creature comes back under
/// its owner's control at the next end step.
#[test]
fn astral_slide_exiles_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ASTRAL_SLIDE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DISCIPLE_OF_GRACE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cycle(&s, P0, &DISCIPLE_OF_GRACE);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Aurification: a creature that damages you becomes a Wall with defender,
/// and is one no more once Aurification leaves.
#[test]
fn aurification_turns_attackers_into_walls() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AURIFICATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[DISENCHANT])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 18);
    let gold = CounterKind::Named("gold".into());
    assert_eq!(s.object(bears).unwrap().counter(&gold), 1);
    assert!(s.has_keyword(bears, Keyword::Defender));
    let subtypes = s.characteristics(bears).unwrap().subtypes;
    assert_eq!(subtypes, vec!["Bear".to_string(), "Wall".to_string()]);
    let s = Scenario::new().mana(P1, ManaType::White, 2).add_to(&s);
    let aurification = bf(&s, P0, &AURIFICATION);
    let s = play(&s, P1, &DISENCHANT, vec![Target::Object(aurification)]);
    assert!(!s.has_keyword(bears, Keyword::Defender));
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().counter(&gold), 0);
}

/// Aven Brigadier: a creature that is both types gets both bonuses, itself
/// neither.
#[test]
fn aven_brigadier_boosts_birds_and_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_BRIGADIER, DIVE_BOMBER, GLORY_SEEKER, STORM_CROW])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &AVEN_BRIGADIER)), (3, 5));
    assert_eq!(pt(&s, bf(&s, P0, &DIVE_BOMBER)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &GLORY_SEEKER)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &STORM_CROW)), (2, 3));
}

/// Tapping untapped creatures as a cost: the count is exact, and summoning
/// sickness doesn't matter.
#[test]
fn catapult_squad_taps_two_soldiers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CATAPULT_SQUAD, GLORY_SEEKER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let (squad, seeker) = (bf(&s, P0, &CATAPULT_SQUAD), bf(&s, P0, &GLORY_SEEKER));
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, squad, "Tap two");
    let shoot = |at: ObjectId, with: &[ObjectId]| {
        activate(&s, P0, squad, i, vec![Target::Object(at)], tapping(with))
    };
    assert!(shoot(bears, &[squad]).is_err());
    assert!(shoot(giant, &[squad, seeker]).is_err(), "not attacking");
    let s = resolve_top(&shoot(bears, &[squad, seeker]).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Chain of Silence: the creature deals no damage, and its controller may
/// sacrifice a land to copy the spell.
#[test]
fn chain_of_silence_prevents_and_copies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, FOREST, FOREST])
        .hand(P0, &[CHAIN_OF_SILENCE])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[bears], P1);
    let s = Scenario::new().mana(P0, ManaType::White, 2).add_to(&s);
    let s = play(&s, P0, &CHAIN_OF_SILENCE, vec![Target::Object(giant)]);
    let land = bf(&s, P1, &FOREST);
    let s = choose(&s, P1, vec![land]);
    let s = option(&s, P1, 1);
    let s = choose_targets(&s, P1, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    // Its controller, player 0, has no land to sacrifice.
    let s = block(&to_declare_blockers(&s), P1, giant, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Circle of Solace: only damage from a creature of the chosen type, once.
#[test]
fn circle_of_solace_prevents_the_chosen_types_damage() {
    let s = Scenario::new()
        .hand(P0, &[CIRCLE_OF_SOLACE])
        .mana(P0, ManaType::White, 6)
        .battlefield(P1, &[GOBLIN_PIKER, GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CIRCLE_OF_SOLACE,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Goblin");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .add_to(&act(&s, GameAction::pass(P1)));
    let s = resolve_top(&use_ability(&s, P0, &CIRCLE_OF_SOLACE, "next time", vec![]).unwrap());
    let s = to_declare_attackers(&s);
    let (piker, bears) = (bf(&s, P1, &GOBLIN_PIKER), bf(&s, P1, &GRIZZLY_BEARS));
    let s = attack(&s, P1, &[piker, bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 18);
}

/// Crown of Awe: protection for the enchanted creature, then (sacrificed)
/// for it and the creatures sharing a type with it, whoever controls them.
#[test]
fn crown_of_awe_protects_the_enchanted_creatures_kin() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORY_SEEKER, GRIZZLY_BEARS])
        .battlefield(P1, &[BATTLEFIELD_MEDIC])
        .attached(P0, &CROWN_OF_AWE, P0, &GLORY_SEEKER)
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 3)
        .build();
    let (seeker, bears, medic) = (
        bf(&s, P0, &GLORY_SEEKER),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &BATTLEFIELD_MEDIC),
    );
    let shock = |s: &GameState, at: ObjectId| {
        let s = act(s, GameAction::pass(P0));
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(at)],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(!shock(&s, seeker));
    assert!(shock(&s, medic));
    let s = resolve_top(&use_ability(&s, P0, &CROWN_OF_AWE, "Sacrifice", vec![]).unwrap());
    assert!(s.find_in_graveyard(P0, &CROWN_OF_AWE).is_some());
    assert!(!shock(&s, seeker));
    assert!(!shock(&s, medic), "a Human too");
    assert!(shock(&s, bears));
}

/// Daru Cavalier finds only a card with its name.
#[test]
fn daru_cavalier_searches_for_its_name() {
    let s = Scenario::new()
        .hand(P0, &[DARU_CAVALIER])
        .library(P0, &[GRIZZLY_BEARS, DARU_CAVALIER])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &DARU_CAVALIER, vec![]));
    let s = option(&s, P0, 1);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    assert!(apply(&s, pick(bears), &ApplyFlags::NONE).is_err());
    let cavalier = find_in_library(&s, P0, &DARU_CAVALIER).unwrap();
    let s = act(&s, pick(cavalier));
    assert!(s.find_in_hand(P0, &DARU_CAVALIER).is_some());
}

/// Daunting Defender: 1 of each source's damage to a Cleric you control.
#[test]
fn daunting_defender_prevents_one() {
    let s = Scenario::new()
        .battlefield(P0, &[DAUNTING_DEFENDER, GLORY_SEEKER])
        .hand(P1, &[SHOCK, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let (defender, seeker) = (bf(&s, P0, &DAUNTING_DEFENDER), bf(&s, P0, &GLORY_SEEKER));
    let s = play(&s, P1, &SHOCK, vec![Target::Object(defender)]);
    assert_eq!(s.object(defender).unwrap().damage, 1);
    let s = play(&s, P1, &SHOCK, vec![Target::Object(seeker)]);
    assert!(s.find_on_battlefield(P0, &GLORY_SEEKER).is_none());
}

/// Doubtless One counts every Cleric, itself too, and gains life for the
/// damage it deals.
#[test]
fn doubtless_one_counts_clerics() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBTLESS_ONE])
        .battlefield(P1, &[BATTLEFIELD_MEDIC, GLORY_SEEKER])
        .build();
    let one = bf(&s, P0, &DOUBTLESS_ONE);
    assert_eq!(pt(&s, one), (2, 2));
    let s = resolve_stack(&hit_unblocked(&s, one));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Glarecaster: one instance of damage to it and/or its controller goes to
/// the target instead, all of it at once; the next is dealt.
#[test]
fn glarecaster_redirects_the_next_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GLARECASTER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::White, 6)
        .mana(P1, ManaType::Red, 2)
        .build();
    let target = Target::Player(P1);
    let s = resolve_top(&use_ability(&s, P0, &GLARECASTER, "next time", vec![target]).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

/// Gustcloak Savior: the blocked creature may untap and leave combat; the
/// blocker stays blocking and nothing is dealt.
#[test]
fn gustcloak_savior_pulls_a_blocked_creature_out() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUSTCLOAK_SAVIOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[bears], P1);
    let s = block(&to_declare_blockers(&s), P1, giant, bears);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(!s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Harsh Mercy: each player names a type, in turn order; creatures of
/// neither are destroyed.
#[test]
fn harsh_mercy_spares_the_chosen_types() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORY_SEEKER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, GOBLIN_PIKER])
        .hand(P0, &[HARSH_MERCY])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P0, &HARSH_MERCY, vec![]);
    let s = name(&name(&s, P0, "Soldier"), P1, "Bear");
    assert!(s.find_on_battlefield(P0, &GLORY_SEEKER).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GOBLIN_PIKER).is_none());
}

/// Oblation: the owner, not the controller, shuffles and draws.
#[test]
fn oblation_has_the_owner_draw_two() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OBLATION, THREATEN])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P1, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &THREATEN, vec![Target::Object(bears)]);
    let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
    let s = play(&s, P0, &OBLATION, vec![Target::Object(bears)]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Pearlspear Courier: the bonus lasts while it stays tapped, through turns.
#[test]
fn pearlspear_courier_boosts_while_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[PEARLSPEAR_COURIER, GLORY_SEEKER])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let seeker = bf(&s, P0, &GLORY_SEEKER);
    let target = vec![Target::Object(seeker)];
    let s = resolve_top(&use_ability(&s, P0, &PEARLSPEAR_COURIER, "Target", target).unwrap());
    assert_eq!(pt(&s, seeker), (4, 4));
    let s = advance_until(&s, |s| s.pending.is_some() && s.turn.number == 3);
    assert_eq!(pt(&s, seeker), (4, 4));
    assert!(s.has_keyword(seeker, Keyword::Vigilance));
    let courier = bf(&s, P0, &PEARLSPEAR_COURIER);
    let kept = choose(&s, P0, vec![]);
    let untapped = choose(&s, P0, vec![courier]);
    let (kept, untapped) = if kept.object(courier).unwrap().tapped {
        (kept, untapped)
    } else {
        (untapped, kept)
    };
    assert_eq!(pt(&kept, seeker), (4, 4));
    assert!(!untapped.object(courier).unwrap().tapped);
    assert_eq!(pt(&untapped, seeker), (2, 2));
    assert!(!untapped.has_keyword(seeker, Keyword::Vigilance));
}

/// Sandskin: combat damage to and from the creature only.
#[test]
fn sandskin_prevents_combat_damage_both_ways() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &SANDSKIN, P0, &HILL_GIANT)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = attack(&s, P0, &[giant], P1);
    let s = block(&to_declare_blockers(&s), P1, bears, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// Shieldmage Elder: a spell's damage, or (ruling) that of the permanent
/// the spell becomes.
#[test]
fn shieldmage_elder_silences_a_spell_and_the_permanent_it_becomes() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIELDMAGE_ELDER, FUGITIVE_WIZARD])
        .active_player(P1)
        .hand(P1, &[SHOCK, FLAMETONGUE_KAVU])
        .mana(P1, ManaType::Red, 5)
        .build();
    let wizards = [bf(&s, P0, &SHIELDMAGE_ELDER), bf(&s, P0, &FUGITIVE_WIZARD)];
    let silence = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        let i = ability_index(&s, wizards[0], "target spell");
        let spell = Target::Object(spell_at(&s, 0));
        resolve_top(&activate(&s, P0, wizards[0], i, vec![spell], tapping(&wizards)).unwrap())
    };
    let shock = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(resolve_top(&silence(&shock)).player(P0).life, 20);
    let kavu = cast(&s, P1, &FLAMETONGUE_KAVU, vec![], Payment::from_pool());
    let entered = resolve_top(&silence(&kavu));
    let elder = vec![Target::Object(wizards[0])];
    let dealt = resolve_top(&choose_targets(&entered, P1, elder));
    assert_eq!(dealt.object(wizards[0]).unwrap().damage, 0);
}

/// Sigil of the New Dawn: a creature put into your graveyard may be bought
/// back, a token can't be.
#[test]
fn sigil_of_the_new_dawn_buys_back_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_OF_THE_NEW_DAWN, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Unified Strike: the attacker's power against the number of Soldiers, as
/// it resolves.
#[test]
fn unified_strike_needs_enough_soldiers() {
    for (soldiers, exiled) in [(2, false), (3, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &vec![GLORY_SEEKER; soldiers])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[UNIFIED_STRIKE])
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = attack(&to_declare_attackers(&s), P1, &[giant], P0);
        let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
        let s = act(&s, GameAction::pass(P1));
        let s = play(&s, P0, &UNIFIED_STRIKE, vec![Target::Object(giant)]);
        assert_eq!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), exiled);
    }
}

/// Words of Worship: two activations replace two draws, and no more.
#[test]
fn words_of_worship_replaces_one_draw_each() {
    let s = Scenario::new()
        .battlefield(P0, &[WORDS_OF_WORSHIP])
        .hand(P0, &[CONCENTRATE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let words = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &WORDS_OF_WORSHIP, "next time", vec![]).unwrap())
    };
    let s = play(&words(&words(&s)), P0, &CONCENTRATE, vec![]);
    let s = match s.pending {
        Some(Decision::EffectChoice { .. }) => option(&s, P0, 0),
        _ => s,
    };
    assert_eq!(s.player(P0).life, 30);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Jareth: +7/+7 as it blocks, and protection from a colour chosen as the
/// ability resolves.
#[test]
fn jareth_grows_as_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JARETH_LEONINE_TITAN])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (jareth, giant) = (bf(&s, P0, &JARETH_LEONINE_TITAN), bf(&s, P1, &HILL_GIANT));
    let s = attack(&to_declare_attackers(&s), P1, &[giant], P0);
    let s = block(&to_declare_blockers(&s), P0, jareth, giant);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, jareth), (11, 14));
}

/// Shieldmage Elder: the shield on a spell stays on the permanent it becomes
/// (rule 400.7b).
#[test]
fn shieldmage_elder_shields_a_permanent_spell() {
    for shielded in [false, true] {
        let s = Scenario::new()
            .battlefield(P0, &[SHIELDMAGE_ELDER, FUGITIVE_WIZARD])
            .hand(P0, &[FLAMETONGUE_KAVU])
            .battlefield(P1, &[SHIVAN_DRAGON])
            .mana(P0, ManaType::Red, 4)
            .build();
        let elder = bf(&s, P0, &SHIELDMAGE_ELDER);
        let wizards = [elder, bf(&s, P0, &FUGITIVE_WIZARD)];
        let dragon = bf(&s, P1, &SHIVAN_DRAGON);
        let mut s = cast(&s, P0, &FLAMETONGUE_KAVU, vec![], Payment::from_pool());
        if shielded {
            let spell = vec![Target::Object(spell_at(&s, 0))];
            let i = ability_index(&s, elder, "target spell");
            s = resolve_top(&activate(&s, P0, elder, i, spell, tapping(&wizards)).unwrap());
        }
        let s = choose_targets(&resolve_top(&s), P0, vec![Target::Object(dragon)]);
        let s = resolve_top(&s);
        let damage = if shielded { 0 } else { 4 };
        assert_eq!(s.object(dragon).unwrap().damage, damage);
    }
}
