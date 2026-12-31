//! Behaviour tests for the white Foundations (FDN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Passes (declining attacks and blocks) until `step` with priority.
fn to_step(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| s.turn.step == step && s.priority.is_some())
}

fn kicked_from_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

#[test]
fn adamant_will_pumps_and_grants_indestructible() {
    // "Target creature gets +2/+2 and gains indestructible until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ADAMANT_WILL])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADAMANT_WILL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    let s = to_step(&s, Step::End);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(bear), Some(2), "until end of turn");
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn ancestor_dragon_gains_life_for_each_attacker() {
    // "Flying. Whenever one or more creatures you control attack, you gain 1
    // life for each attacking creature."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANCESTOR_DRAGON, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let dragon = s.find_on_battlefield(P0, &ANCESTOR_DRAGON).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(5), Some(6)));
    let s = attack(&s, P0, &[bear, lions], P1);
    assert_eq!(s.stack.len(), 1, "it triggers even when it doesn't attack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn angelic_edict_exiles_target_creature_or_enchantment() {
    // "Exile target creature or enchantment."
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, AUTHORITY_OF_THE_CONSULS, FOREST])
        .hand(P0, &[ANGELIC_EDICT])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let authority = s
        .find_on_battlefield(P1, &AUTHORITY_OF_THE_CONSULS)
        .unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let exiled_bear = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_EDICT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    exiled(&exiled_bear, &BEAR_CUB);
    assert!(exiled_bear.player(P1).graveyard.is_empty());
    let exiled_ench = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_EDICT,
        vec![Target::Object(authority)],
        Payment::from_pool(),
    ));
    exiled(&exiled_ench, &AUTHORITY_OF_THE_CONSULS);
    assert!(
        try_cast(
            &s,
            P0,
            &ANGELIC_EDICT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land isn't a legal target"
    );
}

#[test]
fn arahbo_the_first_fang_pumps_cats_and_makes_cat_tokens() {
    // "Other Cats you control get +1/+1. Whenever Arahbo or another nontoken
    // Cat you control enters, create a 1/1 white Cat creature token."
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[ARAHBO_THE_FIRST_FANG, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARAHBO_THE_FIRST_FANG,
        vec![],
        Payment::from_pool(),
    ));
    let arahbo = s.find_on_battlefield(P0, &ARAHBO_THE_FIRST_FANG).unwrap();
    assert_eq!(s.stack.len(), 1, "Arahbo's own entry triggers");
    let s = resolve_top(&s);
    let cats = tokens_named(&s, P0, "Cat Token");
    assert_eq!(cats.len(), 1);
    assert_eq!(s.power(cats[0]), Some(2), "the token is a Cat too");
    assert!(s.stack.is_empty(), "a token Cat entering doesn't trigger");
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    assert_eq!(s.power(bear), Some(2), "not a Cat");
    assert_eq!(s.power(arahbo), Some(2), "\"other\" Cats");
    // Another nontoken Cat entering triggers.
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, P0, "Cat Token").len(), 2);
}

#[test]
fn archway_angel_gains_two_life_per_gate() {
    // "Flying. When this creature enters, you gain 2 life for each Gate you
    // control."
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_GUILDGATE, BOROS_GUILDGATE, PLAINS])
        .battlefield(P1, &[DIMIR_GUILDGATE])
        .hand(P0, &[ARCHWAY_ANGEL])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &ARCHWAY_ANGEL, vec![], Payment::from_pool()));
    let angel = s.find_on_battlefield(P0, &ARCHWAY_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24, "two Gates you control");
}

#[test]
fn armasaur_guide_counters_when_three_attack() {
    // "Vigilance. Whenever you attack with three or more creatures, put a
    // +1/+1 counter on target creature you control."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARMASAUR_GUIDE, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let guide = s.find_on_battlefield(P0, &ARMASAUR_GUIDE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let two = attack(&s, P0, &[guide, bear], P1);
    assert!(two.stack.is_empty() && two.pending.is_none(), "only two");
    assert!(!two.object(guide).unwrap().tapped, "vigilance");
    let s = attack(&s, P0, &[guide, bear, lions], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
}

#[test]
fn bishops_soldier_has_lifelink() {
    // "Lifelink"
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BISHOPS_SOLDIER])
        .build();
    let soldier = s.find_on_battlefield(P0, &BISHOPS_SOLDIER).unwrap();
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(2), Some(2)));
    let s = attack(&s, P0, &[soldier], P1);
    let s = to_step(&s, Step::CombatDamage);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn cat_collector_makes_food_then_a_cat_on_first_life_gain() {
    // "When this creature enters, create a Food token. Whenever you gain life
    // for the first time during each of your turns, create a 1/1 white Cat
    // creature token."
    let s = Scenario::new()
        .hand(P0, &[CAT_COLLECTOR])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CAT_COLLECTOR,
        vec![],
        Payment::from_pool(),
    )));
    let food = tokens_named(&s, P0, "Food Token");
    assert_eq!(food.len(), 1);
    let s = activate(&s, P0, food[0], 0, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.stack.len(), 1, "first life gain this turn");
    let s = resolve_top(&s);
    let cats = tokens_named(&s, P0, "Cat Token");
    assert_eq!(cats.len(), 1);
    assert_eq!((s.power(cats[0]), s.toughness(cats[0])), (Some(1), Some(1)));

    // A second gain in the same turn doesn't trigger again.
    let s = Scenario::new()
        .hand(P0, &[MOMENT_OF_TRIUMPH])
        .mana(P0, ManaType::White, 1)
        .add_to(&s);
    let collector = s.find_on_battlefield(P0, &CAT_COLLECTOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_TRIUMPH,
        vec![Target::Object(collector)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 25);
    assert!(s.stack.is_empty());
}

#[test]
fn cat_collector_doesnt_trigger_on_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CAT_COLLECTOR, BEAR_CUB])
        .hand(P0, &[MOMENT_OF_TRIUMPH])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P0,
        &MOMENT_OF_TRIUMPH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(s.stack.is_empty(), "only during your turns");
}

#[test]
fn dauntless_veteran_pumps_your_team_when_it_attacks() {
    // "Whenever this creature attacks, creatures you control get +1/+1 until
    // end of turn."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DAUNTLESS_VETERAN, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let veteran = s.find_on_battlefield(P0, &DAUNTLESS_VETERAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[veteran], P1));
    assert_eq!(s.power(veteran), Some(3));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(lions), Some(2), "only yours");
}

#[test]
fn dawnwing_marshal_flies_and_pumps_the_team() {
    // "Flying. {4}{W}: Creatures you control get +1/+1 until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[DAWNWING_MARSHAL, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let marshal = s.find_on_battlefield(P0, &DAWNWING_MARSHAL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(marshal, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, marshal, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(marshal), s.toughness(marshal)), (Some(3), Some(3)));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn deadly_riposte_hits_a_tapped_creature_and_gains_life() {
    // "Deadly Riposte deals 3 damage to target tapped creature and you gain 2
    // life."
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[DEADLY_RIPOSTE])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEADLY_RIPOSTE,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "untapped creatures aren't legal targets"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADLY_RIPOSTE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn devout_decree_exiles_a_black_or_red_creature_and_scries() {
    // "Exile target creature or planeswalker that's black or red. Scry 1."
    let s = Scenario::new()
        .battlefield(P1, &[HIGHBORN_VAMPIRE, SWAB_GOBLIN, BEAR_CUB])
        .hand(P0, &[DEVOUT_DECREE])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let vampire = s.find_on_battlefield(P1, &HIGHBORN_VAMPIRE).unwrap();
    let goblin = s.find_on_battlefield(P1, &SWAB_GOBLIN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEVOUT_DECREE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a green creature isn't a legal target"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &DEVOUT_DECREE,
            vec![Target::Object(goblin)],
            Payment::from_pool()
        )
        .is_ok(),
        "red is"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOUT_DECREE,
        vec![Target::Object(vampire)],
        Payment::from_pool(),
    ));
    exiled(&s, &HIGHBORN_VAMPIRE);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library[1], top, "scried to the bottom");
}

#[test]
fn divine_resilience_one_target_or_any_number_when_kicked() {
    // "Kicker {2}{W}. Target creature you control gains indestructible until
    // end of turn. If this spell was kicked, instead any number of target
    // creatures you control gain indestructible until end of turn."
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BEAR_CUB,
                SAVANNAH_LIONS,
                SERRA_ANGEL,
                SWAB_GOBLIN,
                FIRE_ELEMENTAL,
            ],
        )
        .battlefield(P1, &[HIGHBORN_VAMPIRE])
        .hand(P0, &[DIVINE_RESILIENCE])
        .mana(P0, ManaType::White, 4)
        .build();
    let mine = s.creatures_controlled_by(P0);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let vampire = s.find_on_battlefield(P1, &HIGHBORN_VAMPIRE).unwrap();
    let one = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_RESILIENCE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(one.has_keyword(bear, Keyword::Indestructible));
    assert!(!one.has_keyword(lions, Keyword::Indestructible));

    let targets: Vec<Target> = mine.iter().map(|c| Target::Object(*c)).collect();
    let all = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_RESILIENCE,
        targets.clone(),
        kicked_from_pool(),
    ));
    for c in &mine {
        assert!(all.has_keyword(*c, Keyword::Indestructible));
    }
    let mut theirs = targets.clone();
    theirs.push(Target::Object(vampire));
    assert!(
        try_cast(&s, P0, &DIVINE_RESILIENCE, theirs, kicked_from_pool()).is_err(),
        "creatures you control"
    );
    let mut twice = targets;
    twice.push(Target::Object(bear));
    assert!(
        try_cast(&s, P0, &DIVINE_RESILIENCE, twice, kicked_from_pool()).is_err(),
        "the same creature can't be chosen twice (rule 115.3)"
    );
}

#[test]
fn elspeths_smite_deals_three_and_exiles_instead_of_dying() {
    // "Elspeth's Smite deals 3 damage to target attacking or blocking
    // creature. If that creature would die this turn, exile it instead."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P1, &[ELSPETHS_SMITE])
        .mana(P1, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &ELSPETHS_SMITE,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "the Lions aren't in combat"
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &ELSPETHS_SMITE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    exiled(&s, &BEAR_CUB);
    assert!(s.player(P0).graveyard.is_empty());
}

#[test]
fn felidar_cub_sacrifices_to_destroy_an_enchantment() {
    // "Sacrifice this creature: Destroy target enchantment."
    let s = Scenario::new()
        .battlefield(P0, &[FELIDAR_CUB])
        .battlefield(P1, &[AUTHORITY_OF_THE_CONSULS, BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &FELIDAR_CUB).unwrap();
    let authority = s
        .find_on_battlefield(P1, &AUTHORITY_OF_THE_CONSULS)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            cub,
            0,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err(),
        "only enchantments"
    );
    let s = activate(
        &s,
        P0,
        cub,
        0,
        vec![Target::Object(authority)],
        Payment::default(),
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, &FELIDAR_CUB).is_some(),
        "sacrificed"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &AUTHORITY_OF_THE_CONSULS).is_some());
}

#[test]
fn felidar_retreat_landfall_modes() {
    // "Landfall — Whenever a land you control enters, choose one — • Create a
    // 2/2 white Cat Beast creature token. • Put a +1/+1 counter on each
    // creature you control. Those creatures gain vigilance until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[FELIDAR_RETREAT, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[PLAINS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = play_land(&s, P0, &PLAINS);
    assert!(matches!(
        s.pending,
        Some(Decision::TriggerMode { player: P0, .. })
    ));
    let token = resolve_top(&option(&s, P0, 0));
    let cats = tokens_named(&token, P0, "Cat Beast Token");
    assert_eq!(cats.len(), 1);
    assert_eq!(
        (token.power(cats[0]), token.toughness(cats[0])),
        (Some(2), Some(2))
    );

    let counters = resolve_top(&option(&s, P0, 1));
    assert_eq!(plus_counters(&counters, bear), 1);
    assert!(counters.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(plus_counters(&counters, lions), 0, "only yours");
}

#[test]
fn fleeting_flight_counter_flying_and_combat_damage_prevention() {
    // "Put a +1/+1 counter on target creature. It gains flying until end of
    // turn. Prevent all combat damage that would be dealt to it this turn."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[FIRE_ELEMENTAL])
        .hand(P0, &[FLEETING_FLIGHT])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elemental = s.find_on_battlefield(P1, &FIRE_ELEMENTAL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLEETING_FLIGHT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Flying));
    // Flying: the ground creature can't block it.
    let s = advance_until(&s, |s| s.pending == Some(Decision::declare_blockers(P1)));
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: elemental,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = to_step(&s, Step::CombatDamage);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn fleeting_flight_prevents_combat_damage_to_the_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FLEETING_FLIGHT])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLEETING_FLIGHT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.pending == Some(Decision::declare_blockers(P1)));
    let s = block(&s, P1, angel, bear);
    let s = to_step(&s, Step::CombatDamage);
    assert_eq!(s.object(bear).unwrap().damage, 0, "prevented");
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

#[test]
fn guarded_heir_makes_two_knights() {
    // "Lifelink. When this creature enters, create two 3/3 white Knight
    // creature tokens."
    let s = Scenario::new()
        .hand(P0, &[GUARDED_HEIR])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GUARDED_HEIR,
        vec![],
        Payment::from_pool(),
    )));
    let heir = s.find_on_battlefield(P0, &GUARDED_HEIR).unwrap();
    assert!(s.has_keyword(heir, Keyword::Lifelink));
    let knights = tokens_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 2);
    for k in knights {
        assert_eq!((s.power(k), s.toughness(k)), (Some(3), Some(3)));
        assert!(s.object(k).unwrap().card.colors.contains(&Color::White));
    }
}

#[test]
fn hare_apparent_counts_other_hares() {
    // "When this creature enters, create a number of 1/1 white Rabbit
    // creature tokens equal to the number of other creatures you control
    // named Hare Apparent."
    let s = Scenario::new()
        .battlefield(P0, &[HARE_APPARENT, HARE_APPARENT])
        .battlefield(P1, &[HARE_APPARENT])
        .hand(P0, &[HARE_APPARENT])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HARE_APPARENT,
        vec![],
        Payment::from_pool(),
    )));
    let rabbits = tokens_named(&s, P0, "Rabbit Token");
    assert_eq!(rabbits.len(), 2, "the two others you control");
    assert_eq!(s.power(rabbits[0]), Some(1));
}

#[test]
fn herald_of_faith_gains_two_when_it_attacks() {
    // "Flying. Whenever this creature attacks, you gain 2 life."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HERALD_OF_FAITH])
        .build();
    let herald = s.find_on_battlefield(P0, &HERALD_OF_FAITH).unwrap();
    assert!(s.has_keyword(herald, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[herald], P1));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn ingenious_leonin_counters_an_attacker_and_cats_get_first_strike() {
    // "{3}{W}: Put a +1/+1 counter on another target attacking creature you
    // control. If that creature is a Cat, it gains first strike until end of
    // turn."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INGENIOUS_LEONIN, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::White, 8)
        .build();
    let leonin = s.find_on_battlefield(P0, &INGENIOUS_LEONIN).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[leonin, lions, bear], P1);
    assert!(
        activate(
            &s,
            P0,
            leonin,
            0,
            vec![Target::Object(leonin)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            leonin,
            0,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, lions), 1);
    assert!(s.has_keyword(lions, Keyword::FirstStrike), "a Cat");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            leonin,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(!s.has_keyword(bear, Keyword::FirstStrike), "not a Cat");
}

#[test]
fn inspiring_overseer_gains_one_and_draws() {
    // "Flying. When this creature enters, you gain 1 life and draw a card."
    let s = Scenario::new()
        .hand(P0, &[INSPIRING_OVERSEER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INSPIRING_OVERSEER,
        vec![],
        Payment::from_pool(),
    )));
    let overseer = s.find_on_battlefield(P0, &INSPIRING_OVERSEER).unwrap();
    assert!(s.has_keyword(overseer, Keyword::Flying));
    assert_eq!(s.player(P0).life, 21);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn inspiring_paladin_first_strike_during_your_turn() {
    // "During your turn, this creature has first strike. During your turn,
    // creatures you control with +1/+1 counters on them have first strike."
    let scenario = Scenario::new()
        .battlefield(P0, &[INSPIRING_PALADIN, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1);
    let s = scenario.clone().build();
    let paladin = s.find_on_battlefield(P0, &INSPIRING_PALADIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(paladin, Keyword::FirstStrike));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert!(!s.has_keyword(lions, Keyword::FirstStrike), "no counter");
    let theirs = scenario.active_player(P1).build();
    assert!(!theirs.has_keyword(paladin, Keyword::FirstStrike));
    assert!(!theirs.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn arahbo_triggers_for_a_token_copy_of_itself() {
    // "Whenever Arahbo or another nontoken Cat you control enters": the
    // "nontoken" applies to the other Cats only, so a token copy of Arahbo
    // entering triggers its own ability.
    let s = Scenario::new()
        .battlefield(P0, &[ARAHBO_THE_FIRST_FANG])
        .hand(P0, &[MYTHOS_OF_ILLUNA])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let arahbo = s.find_on_battlefield(P0, &ARAHBO_THE_FIRST_FANG).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_ILLUNA,
        vec![Target::Object(arahbo)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::LegendRule { .. })));
    let s = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![arahbo],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "the token Arahbo's own entry triggers");
}

/// P0 declares `attackers`, then passes priority so P1 can respond.
fn attack_and_hand_over(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap()
}

#[test]
fn jazal_goldmane_pumps_attackers_by_their_number() {
    // "First strike. {3}{W}{W}: Attacking creatures you control get +X/+X
    // until end of turn, where X is the number of attacking creatures."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JAZAL_GOLDMANE, BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let jazal = s.find_on_battlefield(P0, &JAZAL_GOLDMANE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(jazal, Keyword::FirstStrike));
    let s = attack(&s, P0, &[jazal, bear], P1);
    let s = resolve_top(&activate(&s, P0, jazal, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(jazal), s.toughness(jazal)), (Some(6), Some(6)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!(s.power(lions), Some(2), "not attacking");
}

#[test]
fn joust_through_hits_an_attacker_and_gains_life() {
    // "Joust Through deals 3 damage to target attacking or blocking creature.
    // You gain 1 life."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P1, &[JOUST_THROUGH])
        .mana(P1, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_and_hand_over(&s, &[bear]);
    assert!(
        try_cast(
            &s,
            P1,
            &JOUST_THROUGH,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "not in combat"
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &JOUST_THROUGH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 21);
}

#[test]
fn linden_gains_life_for_each_white_attacker() {
    // "Vigilance. Whenever a white creature you control attacks, you gain 1
    // life."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LINDEN_THE_STEADFAST_QUEEN, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let linden = s
        .find_on_battlefield(P0, &LINDEN_THE_STEADFAST_QUEEN)
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[linden, lions, bear], P1);
    assert!(!s.object(linden).unwrap().tapped, "vigilance");
    assert_eq!(s.stack.len(), 2, "two white attackers");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn lyra_dawnbringer_lord_of_angels() {
    // "Flying, first strike, lifelink. Other Angels you control get +1/+1
    // and have lifelink."
    let s = Scenario::new()
        .battlefield(P0, &[LYRA_DAWNBRINGER, SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let lyra = s.find_on_battlefield(P0, &LYRA_DAWNBRINGER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink] {
        assert!(s.has_keyword(lyra, k));
    }
    assert_eq!(s.power(lyra), Some(5), "\"other\" Angels");
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(5), Some(5)));
    assert!(s.has_keyword(angel, Keyword::Lifelink));
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Lifelink));
    assert_eq!(s.power(theirs), Some(4), "only yours");
    assert!(!s.has_keyword(theirs, Keyword::Lifelink));
}

#[test]
fn make_a_stand_pumps_power_and_grants_indestructible() {
    // "Creatures you control get +1/+0 and gain indestructible until end of
    // turn."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SWAB_GOBLIN])
        .hand(P0, &[MAKE_A_STAND])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let goblin = s.find_on_battlefield(P1, &SWAB_GOBLIN).unwrap();
    let s = resolve_top(&cast(&s, P0, &MAKE_A_STAND, vec![], Payment::from_pool()));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(1)));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(s.has_keyword(lions, Keyword::Indestructible));
    assert_eq!(s.power(goblin), Some(2));
    assert!(!s.has_keyword(goblin, Keyword::Indestructible));
}

#[test]
fn make_your_move_destroys_artifact_enchantment_or_big_creature() {
    // "Destroy target artifact, enchantment, or creature with power 4 or
    // greater."
    let s = Scenario::new()
        .battlefield(P1, &[FIRE_ELEMENTAL, BEAR_CUB, AUTHORITY_OF_THE_CONSULS])
        .hand(P0, &[MAKE_YOUR_MOVE])
        .mana(P0, ManaType::White, 3)
        .build();
    let elemental = s.find_on_battlefield(P1, &FIRE_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let authority = s
        .find_on_battlefield(P1, &AUTHORITY_OF_THE_CONSULS)
        .unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MAKE_YOUR_MOVE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "power 2 is too small"
    );
    let big = resolve_top(&cast(
        &s,
        P0,
        &MAKE_YOUR_MOVE,
        vec![Target::Object(elemental)],
        Payment::from_pool(),
    ));
    assert!(big.find_in_graveyard(P1, &FIRE_ELEMENTAL).is_some());
    let ench = resolve_top(&cast(
        &s,
        P0,
        &MAKE_YOUR_MOVE,
        vec![Target::Object(authority)],
        Payment::from_pool(),
    ));
    assert!(
        ench.find_in_graveyard(P1, &AUTHORITY_OF_THE_CONSULS)
            .is_some()
    );
}

#[test]
fn mischievous_pup_flashes_in_and_bounces_your_permanent() {
    // "Flash. When this creature enters, return up to one other target
    // permanent you control to its owner's hand."
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MISCHIEVOUS_PUP])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    // Flash: cast on the opponent's turn.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MISCHIEVOUS_PUP,
        vec![],
        Payment::from_pool(),
    ));
    let pup = s.find_on_battlefield(P0, &MISCHIEVOUS_PUP).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let bounced = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(bounced.find_in_hand(P0, &BEAR_CUB).is_some());
    // "Up to one": no target is fine.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(pup)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "\"other\" permanent"
    );
}

#[test]
fn prayer_of_binding_exiles_until_it_leaves_and_gains_life() {
    // "Flash. When this enchantment enters, exile up to one target nonland
    // permanent an opponent controls until this enchantment leaves the
    // battlefield. You gain 2 life."
    let s = Scenario::new()
        .battlefield(P0, &[FELIDAR_CUB])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[PRAYER_OF_BINDING])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRAYER_OF_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "nonland"
    );
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).life, 22, "gains life without a target");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);
    assert_eq!(s.player(P0).life, 22);
    // When the Prayer leaves, the bear comes back.
    let cub = s.find_on_battlefield(P0, &FELIDAR_CUB).unwrap();
    let prayer = s.find_on_battlefield(P0, &PRAYER_OF_BINDING).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cub,
            0,
            vec![Target::Object(prayer)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.stack.is_empty(),
        "the exile ends immediately (rule 610.3)"
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn raise_the_past_returns_cheap_creatures() {
    // "Return all creature cards with mana value 2 or less from your
    // graveyard to the battlefield."
    let s = Scenario::new()
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB, SERRA_ANGEL, ADAMANT_WILL])
        .graveyard(P1, &[SWAB_GOBLIN])
        .hand(P0, &[RAISE_THE_PAST])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &RAISE_THE_PAST, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(),
        "mana value 5"
    );
    assert!(
        s.find_in_graveyard(P0, &ADAMANT_WILL).is_some(),
        "not a creature"
    );
    assert!(
        s.find_in_graveyard(P1, &SWAB_GOBLIN).is_some(),
        "your graveyard only"
    );
}

#[test]
fn regal_caracal_makes_lifelink_cats_and_pumps_them() {
    // "Other Cats you control get +1/+1 and have lifelink. When this creature
    // enters, create two 1/1 white Cat creature tokens with lifelink."
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[REGAL_CARACAL])
        .mana(P0, ManaType::White, 5)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &REGAL_CARACAL,
        vec![],
        Payment::from_pool(),
    )));
    let caracal = s.find_on_battlefield(P0, &REGAL_CARACAL).unwrap();
    let cats = tokens_named(&s, P0, "Cat Token");
    assert_eq!(cats.len(), 2);
    for c in cats {
        assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(2)));
        assert!(s.has_keyword(c, Keyword::Lifelink));
    }
    assert_eq!(s.power(lions), Some(3));
    assert!(s.has_keyword(lions, Keyword::Lifelink));
    assert_eq!(s.power(bear), Some(2), "not a Cat");
    assert_eq!(s.power(caracal), Some(3), "\"other\" Cats");
    assert!(!s.has_keyword(caracal, Keyword::Lifelink));
}

#[test]
fn release_the_dogs_makes_four_dogs() {
    // "Create four 1/1 white Dog creature tokens."
    let s = Scenario::new()
        .hand(P0, &[RELEASE_THE_DOGS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELEASE_THE_DOGS,
        vec![],
        Payment::from_pool(),
    ));
    let dogs = tokens_named(&s, P0, "Dog Token");
    assert_eq!(dogs.len(), 4);
    for d in dogs {
        assert_eq!((s.power(d), s.toughness(d)), (Some(1), Some(1)));
        assert!(s.object(d).unwrap().card.colors.contains(&Color::White));
    }
}

#[test]
fn resolute_reinforcements_flashes_in_with_a_soldier() {
    // "Flash. When this creature enters, create a 1/1 white Soldier creature
    // token."
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[RESOLUTE_REINFORCEMENTS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RESOLUTE_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        s.find_on_battlefield(P0, &RESOLUTE_REINFORCEMENTS)
            .is_some()
    );
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(s.power(soldiers[0]), Some(1));
}

#[test]
fn stasis_snare_exiles_an_opponents_creature_until_it_leaves() {
    // "Flash. When this enchantment enters, exile target creature an
    // opponent controls until this enchantment leaves the battlefield."
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FELIDAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[STASIS_SNARE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cub = s.find_on_battlefield(P0, &FELIDAR_CUB).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(&s, P0, &STASIS_SNARE, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);
    let snare = s.find_on_battlefield(P0, &STASIS_SNARE).unwrap();
    // Back to the active player after resolution; they pass.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cub,
            0,
            vec![Target::Object(snare)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.stack.is_empty(),
        "the exile ends immediately (rule 610.3)"
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some(), "returned");
}

#[test]
fn stroke_of_midnight_destroys_and_gives_its_controller_a_human() {
    // "Destroy target nonland permanent. Its controller creates a 1/1 white
    // Human creature token."
    let s = Scenario::new()
        .battlefield(P1, &[FIRE_ELEMENTAL, FOREST])
        .hand(P0, &[STROKE_OF_MIDNIGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let elemental = s.find_on_battlefield(P1, &FIRE_ELEMENTAL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STROKE_OF_MIDNIGHT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &STROKE_OF_MIDNIGHT,
        vec![Target::Object(elemental)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FIRE_ELEMENTAL).is_some());
    let humans = tokens_named(&s, P1, "Human Token");
    assert_eq!(humans.len(), 1);
    assert_eq!(
        (s.power(humans[0]), s.toughness(humans[0])),
        (Some(1), Some(1))
    );
    assert!(tokens_named(&s, P0, "Human Token").is_empty());
}

#[test]
fn syr_alin_pumps_other_creatures_when_it_attacks() {
    // "First strike. Whenever Syr Alin attacks, other creatures you control
    // get +1/+1 until end of turn."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SYR_ALIN_THE_LIONS_CLAW, BEAR_CUB])
        .build();
    let alin = s.find_on_battlefield(P0, &SYR_ALIN_THE_LIONS_CLAW).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(alin, Keyword::FirstStrike));
    let s = resolve_top(&attack(&s, P0, &[alin], P1));
    assert_eq!(s.power(alin), Some(4), "other creatures");
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

#[test]
fn twinblade_blessing_grants_double_strike() {
    // "Flash. Enchant creature. Enchanted creature has double strike."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TWINBLADE_BLESSING])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    // Flash: cast during combat.
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWINBLADE_BLESSING,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    let s = to_step(&s, Step::CombatDamage);
    assert_eq!(s.player(P1).life, 16, "2 damage twice");
}

#[test]
fn vanguard_seraph_surveils_on_first_life_gain_each_turn() {
    // "Flying. Whenever you gain life for the first time each turn, surveil
    // 1."
    let s = Scenario::new()
        .battlefield(P0, &[VANGUARD_SERAPH, BEAR_CUB])
        .hand(P0, &[MOMENT_OF_TRIUMPH, MOMENT_OF_TRIUMPH])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let seraph = s.find_on_battlefield(P0, &VANGUARD_SERAPH).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(seraph, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_TRIUMPH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.stack.len(), 1, "surveil trigger");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(
        s.find_in_graveyard(P0, &FOREST).is_some(),
        "surveilled away"
    );
    assert_eq!(s.player(P0).library.len(), 1);
    // The second gain this turn doesn't trigger.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_TRIUMPH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn youthful_valkyrie_grows_when_another_angel_enters() {
    // "Flying. Whenever another Angel you control enters, put a +1/+1 counter
    // on this creature."
    let s = Scenario::new()
        .battlefield(P0, &[YOUTHFUL_VALKYRIE])
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let valkyrie = s.find_on_battlefield(P0, &YOUTHFUL_VALKYRIE).unwrap();
    assert!(s.has_keyword(valkyrie, Keyword::Flying));
    assert_eq!(
        (s.power(valkyrie), s.toughness(valkyrie)),
        (Some(1), Some(3))
    );
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "not an Angel");
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, valkyrie), 1);
}

#[test]
fn zetalpa_primal_dawn_keywords_in_combat() {
    // "Flying, double strike, vigilance, trample, indestructible"
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZETALPA_PRIMAL_DAWN])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let zetalpa = s.find_on_battlefield(P0, &ZETALPA_PRIMAL_DAWN).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!((s.power(zetalpa), s.toughness(zetalpa)), (Some(4), Some(8)));
    for k in [
        Keyword::Flying,
        Keyword::DoubleStrike,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Indestructible,
    ] {
        assert!(s.has_keyword(zetalpa, k), "{k:?}");
    }
    let s = attack(&s, P0, &[zetalpa], P1);
    assert!(!s.object(zetalpa).unwrap().tapped, "vigilance");
    let s = advance_until(&s, |s| s.pending == Some(Decision::declare_blockers(P1)));
    let s = block(&s, P1, angel, zetalpa);
    let s = to_step(&s, Step::CombatDamage);
    // First strike: 4 to the 4-toughness Angel; regular: all 4 trample over.
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 16);
    assert!(
        s.find_on_battlefield(P0, &ZETALPA_PRIMAL_DAWN).is_some(),
        "indestructible, and the Angel died first anyway"
    );
}

#[test]
fn skyknight_squire_is_a_flying_knight_with_three_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYKNIGHT_SQUIRE])
        .counters(P0, &SKYKNIGHT_SQUIRE, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let squire = s.find_on_battlefield(P0, &SKYKNIGHT_SQUIRE).unwrap();
    let is_knight = |s: &GameState| {
        s.characteristics(squire)
            .unwrap()
            .subtypes
            .iter()
            .any(|t| t == "Knight")
    };
    assert!(!is_knight(&s) && !s.has_keyword(squire, Keyword::Flying));
    // Another creature enters: the third counter.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SAVANNAH_LIONS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(
        s.object(squire)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert!(s.has_keyword(squire, Keyword::Flying));
    assert!(is_knight(&s), "a Knight in addition to its other types");
    assert!(
        s.characteristics(squire)
            .unwrap()
            .subtypes
            .iter()
            .any(|t| t == "Cat")
    );
}

// ----- Valkyrie's Call -----

/// The dead creature comes back an Angel with flying and a +1/+1 counter,
/// as it enters (rule 611.2e): Bishop of Wings sees an Angel enter. An
/// Angel stays dead.
#[test]
fn valkyries_call_brings_back_an_angel_once() {
    let s = Scenario::new()
        .battlefield(P0, &[VALKYRIES_CALL, BISHOP_OF_WINGS, GRIZZLY_BEARS])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let kill = |s: &GameState| {
        let bears = Target::Object(bf(s, P0, &GRIZZLY_BEARS));
        let s = cast(s, P0, &MURDER, vec![bears], Payment::from_pool());
        resolve_stack(&s)
    };
    let s = kill(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Angel") && c.has_subtype("Bear"));
    assert_eq!(s.player(P0).life, 24);
    let s = kill(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Valkyrie's Call returns both cards of a melded creature (731.3c), each
/// with a counter, flying and an Angel.
#[test]
fn valkyries_call_returns_both_cards_of_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(
        Scenario::new()
            .battlefield(P0, &[VALKYRIES_CALL])
            .hand(P0, &[MURDER]),
    );
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(melded)]));
    let garrison = bf(&s, P0, &HANWEIR_GARRISON);
    let battlements = bf(&s, P0, &HANWEIR_BATTLEMENTS);
    assert_eq!(pt(&s, garrison), (3, 4));
    for id in [garrison, battlements] {
        assert!(s.has_keyword(id, Keyword::Flying));
        assert_eq!(
            s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
            1
        );
    }
}
