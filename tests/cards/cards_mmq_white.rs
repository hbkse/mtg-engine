//! Behaviour tests for the white Mercadian Masques (MMQ) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn run(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, payment).map(|s| resolve_stack(&s))
}

fn pool() -> Payment {
    Payment::from_pool()
}

fn discarding(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

#[test]
fn ramosian_sky_marshal_finds_rebels_up_to_six() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMOSIAN_SKY_MARSHAL])
        .library(P0, &[THERMAL_GLIDER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let marshal = on(&s, P0, &RAMOSIAN_SKY_MARSHAL);
    let s = run(&s, P0, marshal, "Search your library", vec![], pool()).unwrap();
    let glider = find_in_library(&s, P0, &THERMAL_GLIDER).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![glider]);
    assert!(s.find_on_battlefield(P0, &THERMAL_GLIDER).is_some());
}

#[test]
fn rappelling_scouts_gain_protection_from_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPPELLING_SCOUTS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let scouts = on(&s, P0, &RAPPELLING_SCOUTS);
    let s = run(&s, P0, scouts, "protection", vec![], pool()).unwrap();
    // Red is colour index 3 in WUBRG order.
    let s = option(&s, P0, 3);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(scouts)],
            pool()
        )
        .is_err()
    );
}

#[test]
fn renounce_gains_two_per_permanent_sacrificed() {
    let go = |n: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, FOREST, ORNITHOPTER])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[RENOUNCE])
            .mana(P0, ManaType::White, 2)
            .build();
        let mine = [
            on(&s, P0, &GRIZZLY_BEARS),
            on(&s, P0, &FOREST),
            on(&s, P0, &ORNITHOPTER),
        ];
        let theirs = on(&s, P1, &HILL_GIANT);
        let s = cast(&s, P0, &RENOUNCE, vec![], pool());
        let s = resolve_top(&s);
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![theirs]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let s = choose(&s, P0, mine[..n].to_vec());
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
        s.players[0].life
    };
    assert_eq!(go(0), 20);
    assert_eq!(go(1), 22);
    assert_eq!(go(3), 26);
}

#[test]
fn revered_elder_prevents_one_damage_to_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[REVERED_ELDER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let elder = on(&s, P0, &REVERED_ELDER);
    let s = run(&s, P0, elder, "Prevent", vec![], pool()).unwrap();
    // Two damage, one prevented: it survives with toughness 2.
    let s = cast(&s, P0, &SHOCK, vec![Target::Object(elder)], pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &REVERED_ELDER).is_some());
    assert_eq!(s.object(elder).unwrap().damage, 1);
}

#[test]
fn reverent_mantra_exiles_a_white_card_to_give_all_creatures_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[REVERENT_MANTRA, SOOTHING_BALM, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let balm = s.find_in_hand(P0, &SOOTHING_BALM).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let exiling = |card| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::default()
    };
    assert!(try_cast(&s, P0, &REVERENT_MANTRA, vec![], exiling(bolt)).is_err());
    let s = cast(&s, P0, &REVERENT_MANTRA, vec![], exiling(balm));
    let s = resolve_top(&s);
    let s = option(&s, P0, 3);
    for target in [on(&s, P0, &GRIZZLY_BEARS), on(&s, P1, &HILL_GIANT)] {
        assert!(
            try_cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Object(target)],
                pool()
            )
            .is_err()
        );
    }
}

#[test]
fn righteous_aura_prevents_the_chosen_sources_next_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[RIGHTEOUS_AURA])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let aura = on(&s, P0, &RIGHTEOUS_AURA);
    let s = cast(&s, P0, &SHOCK, vec![Target::Player(P0)], pool());
    let shock = spell_at(&s, 0);
    let i = ability_index(&s, aura, "source of your choice");
    let s = activate(&s, P0, aura, i, vec![], pool()).unwrap();
    assert_eq!(s.players[0].life, 18, "paid 2 life");
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![shock]);
    let s = resolve_stack(&s);
    assert_eq!(s.players[0].life, 18);
    // Only the next time.
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)], pool());
    assert_eq!(resolve_stack(&s).players[0].life, 15);
}

#[test]
fn security_detail_makes_a_soldier_only_without_creatures_and_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SECURITY_DETAIL])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let detail = on(&s, P0, &SECURITY_DETAIL);
    let s = run(&s, P0, detail, "Soldier", vec![], pool()).unwrap();
    let soldier = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    assert!(run(&s, P0, detail, "Soldier", vec![], pool()).is_err());
    // Once each turn, even after the soldier is gone.
    let s = cast(&s, P0, &SHOCK, vec![Target::Object(soldier)], pool());
    let s = resolve_stack(&s);
    assert!(run(&s, P0, detail, "Soldier", vec![], pool()).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[SECURITY_DETAIL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let detail = on(&s, P0, &SECURITY_DETAIL);
    assert!(run(&s, P0, detail, "Soldier", vec![], pool()).is_err());
}

#[test]
fn soothing_balm_gains_the_target_player_five() {
    for p in [P0, P1] {
        let s = Scenario::new()
            .hand(P0, &[SOOTHING_BALM])
            .mana(P0, ManaType::White, 2)
            .build();
        let s = cast(&s, P0, &SOOTHING_BALM, vec![Target::Player(p)], pool());
        let s = resolve_top(&s);
        assert_eq!(s.players[p.0 as usize].life, 25);
    }
}

#[test]
fn spiritual_focus_rewards_an_opponents_discard_effect_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPIRITUAL_FOCUS])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = cast(&s, P1, &MIND_ROT, vec![Target::Player(P0)], pool());
    let s = resolve_stack(&s);
    assert_eq!(s.players[0].life, 22);
    let drew = option(&s, P0, 1);
    assert_eq!(drew.player(P0).hand.len(), 1);
    assert_eq!(option(&s, P0, 0).player(P0).hand.len(), 0);

    // Your own discard cost isn't an opponent's spell or ability.
    let s = Scenario::new()
        .battlefield(P0, &[SPIRITUAL_FOCUS])
        .hand(P0, &[GRIZZLY_BEARS])
        .permanent(P0, discarder())
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = discard_for_life(&s, bears);
    let s = resolve_stack(&s);
    assert_eq!(s.players[0].life, 21);
}

#[test]
fn task_force_grows_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[TASK_FORCE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let force = on(&s, P0, &TASK_FORCE);
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(force)], pool());
    let s = resolve_top(&s);
    assert_eq!(s.characteristics(force).unwrap().toughness, Some(6));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &TASK_FORCE).is_some());
}

#[test]
fn thermal_glider_flies_and_has_protection_from_red() {
    let s = Scenario::new()
        .battlefield(P0, &[THERMAL_GLIDER])
        .hand(P0, &[LIGHTNING_BOLT, SOOTHING_BALM])
        .mana(P0, ManaType::Red, 1)
        .build();
    let glider = on(&s, P0, &THERMAL_GLIDER);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(glider)],
            pool()
        )
        .is_err()
    );
    assert!(s.has_keyword(glider, Keyword::Flying));
}

#[test]
fn tonic_peddler_discards_to_gain_a_player_three() {
    let s = Scenario::new()
        .battlefield(P0, &[TONIC_PEDDLER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let peddler = on(&s, P0, &TONIC_PEDDLER);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        run(&s, P0, peddler, "gains 3", vec![Target::Player(P1)], pool()).is_err(),
        "a card must be discarded"
    );
    let s = run(
        &s,
        P0,
        peddler,
        "gains 3",
        vec![Target::Player(P1)],
        discarding(card),
    )
    .unwrap();
    assert_eq!(s.players[1].life, 23);
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn wave_of_reckoning_has_each_creature_damage_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, REVERED_ELDER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WAVE_OF_RECKONING])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = cast(&s, P0, &WAVE_OF_RECKONING, vec![], pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // A 1/2 takes only 1.
    assert!(s.find_on_battlefield(P0, &REVERED_ELDER).is_some());
}

fn mmq_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn mmq_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

/// Activates the ability `fragment` names, paying from the pool, and
/// resolves the stack.
fn mmq_run(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, payment).map(|s| resolve_stack(&s))
}

fn mmq_pool() -> Payment {
    Payment::from_pool()
}

fn mmq_tap(creature: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Tap(vec![creature])],
        ..Payment::default()
    }
}

/// Lightning Bolt from `p`'s hand at `target`, resolved.
fn mmq_bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    resolve_stack(&cast(s, p, &LIGHTNING_BOLT, vec![target], mmq_pool()))
}

#[test]
fn mmq_afterlife_gives_the_controller_a_spirit() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[AFTERLIFE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = mmq_on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &AFTERLIFE,
        vec![Target::Object(bears)],
        mmq_pool(),
    ));
    assert!(!mmq_has(&s, P1, &GRIZZLY_BEARS));
    let tokens: Vec<_> = s
        .battlefield
        .iter()
        .copied()
        .filter(|&id| {
            s.characteristics(id)
                .is_some_and(|c| c.has_subtype("Spirit"))
        })
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(s.objects[&tokens[0]].controller, P1);
    assert_eq!(s.power(tokens[0]), Some(1));
}

#[test]
fn mmq_alabaster_wall_prevents_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ALABASTER_WALL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let wall = mmq_on(&s, P0, &ALABASTER_WALL);
    let s = mmq_run(
        &s,
        P0,
        wall,
        "Prevent the next 1",
        vec![Target::Player(P1)],
        mmq_pool(),
    )
    .unwrap();
    let s = mmq_bolt(&s, P0, Target::Player(P1));
    assert_eq!(s.players[1].life, 18);
}

#[test]
fn mmq_armistice_draws_and_gives_an_opponent_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMISTICE])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 5)
        .build();
    let armistice = mmq_on(&s, P0, &ARMISTICE);
    let i = ability_index(&s, armistice, "You draw a card");
    assert!(activate(&s, P0, armistice, i, vec![Target::Player(P0)], mmq_pool()).is_err());
    let s = mmq_run(
        &s,
        P0,
        armistice,
        "You draw a card",
        vec![Target::Player(P1)],
        mmq_pool(),
    )
    .unwrap();
    assert_eq!(s.players[1].life, 23);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

#[test]
fn mmq_charmed_griffin_lets_the_opponent_put_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[CHARMED_GRIFFIN, SOL_RING])
        .hand(P1, &[SOL_RING, MOONLIT_WAKE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CHARMED_GRIFFIN, vec![], mmq_pool()));
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let wake = s.find_in_hand(P1, &MOONLIT_WAKE).unwrap();
    let s = choose(&s, P1, vec![wake]);
    assert!(mmq_has(&s, P1, &MOONLIT_WAKE));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

#[test]
fn mmq_cho_arrim_bruiser_may_tap_two_attack_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[CHO_ARRIM_BRUISER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bruiser = mmq_on(&s, P0, &CHO_ARRIM_BRUISER);
    let targets = vec![
        Target::Object(mmq_on(&s, P1, &GRIZZLY_BEARS)),
        Target::Object(mmq_on(&s, P1, &HILL_GIANT)),
    ];
    let s = attack(&to_declare_attackers(&s), P0, &[bruiser], P1);
    let s = choose_targets(&s, P0, targets.clone());
    let s = resolve_top(&s);
    for yes in [0, 1] {
        let t = option(&s, P0, yes);
        for target in &targets {
            let Target::Object(id) = target else {
                unreachable!()
            };
            assert_eq!(t.objects[id].tapped, yes == 1);
        }
    }
}

#[test]
fn mmq_cho_arrim_legate_is_free_and_protected_from_black() {
    let scenario = |mine: OracleId, theirs: OracleId| {
        Scenario::new()
            .battlefield(P0, &[mine])
            .battlefield(P1, &[theirs])
            .hand(P0, &[CHO_ARRIM_LEGATE])
            .build()
    };
    let free = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    for (mine, theirs) in [(PLAINS, ISLAND), (ISLAND, SWAMP)] {
        let s = scenario(mine, theirs);
        assert!(try_cast(&s, P0, &CHO_ARRIM_LEGATE, vec![], free.clone()).is_err());
    }
    let s = scenario(PLAINS, SWAMP);
    let s = resolve_stack(&cast(&s, P0, &CHO_ARRIM_LEGATE, vec![], free));
    assert!(mmq_has(&s, P0, &CHO_ARRIM_LEGATE));
    let s = Scenario::new()
        .battlefield(P0, &[CHO_ARRIM_LEGATE])
        .hand(P0, &[DARK_BANISHING])
        .mana(P0, ManaType::Black, 3)
        .build();
    let target = Target::Object(mmq_on(&s, P0, &CHO_ARRIM_LEGATE));
    assert!(try_cast(&s, P0, &DARK_BANISHING, vec![target], mmq_pool()).is_err());
}

#[test]
fn mmq_crackdown_holds_only_big_nonwhite_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CRACKDOWN, HILL_GIANT, SERRA_ANGEL, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .turn(2)
        .active_player(P1)
        .build();
    let mut s = s;
    for card in [HILL_GIANT, SERRA_ANGEL, GRIZZLY_BEARS] {
        let id = mmq_on(&s, P0, &card);
        s.objects.get_mut(&id).unwrap().tapped = true;
    }
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    assert!(s.objects[&mmq_on(&s, P0, &HILL_GIANT)].tapped);
    assert!(!s.objects[&mmq_on(&s, P0, &SERRA_ANGEL)].tapped);
    assert!(!s.objects[&mmq_on(&s, P0, &GRIZZLY_BEARS)].tapped);
}

#[test]
fn mmq_devout_witness_discards_to_destroy_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[DEVOUT_WITNESS])
        .hand(P0, &[PLAINS])
        .battlefield(P1, &[SOL_RING, MOONLIT_WAKE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let witness = mmq_on(&s, P0, &DEVOUT_WITNESS);
    let card = s.find_in_hand(P0, &PLAINS).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let bears = Target::Object(mmq_on(&s, P1, &GRIZZLY_BEARS));
    assert!(mmq_run(&s, P0, witness, "Destroy target", vec![bears], paid.clone()).is_err());
    for target in [SOL_RING, MOONLIT_WAKE] {
        let t = Target::Object(mmq_on(&s, P1, &target));
        assert!(mmq_run(&s, P0, witness, "Destroy target", vec![t], mmq_pool()).is_err());
        let after = mmq_run(&s, P0, witness, "Destroy target", vec![t], paid.clone()).unwrap();
        assert!(!mmq_has(&after, P1, &target));
    }
}

#[test]
fn mmq_fountain_watch_shrouds_your_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAIN_WATCH, SOL_RING, MOONLIT_WAKE])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[DISENCHANT, DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .build();
    for card in [SOL_RING, MOONLIT_WAKE] {
        let t = Target::Object(mmq_on(&s, P0, &card));
        assert!(try_cast(&s, P0, &DISENCHANT, vec![t], mmq_pool()).is_err());
    }
    let theirs = Target::Object(mmq_on(&s, P1, &SOL_RING));
    assert!(try_cast(&s, P0, &DISENCHANT, vec![theirs], mmq_pool()).is_ok());
}

#[test]
fn mmq_honor_the_fallen_exiles_creature_cards_from_both_graveyards() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, PLAINS])
        .graveyard(P1, &[HILL_GIANT, SERRA_ANGEL, LIGHTNING_BOLT])
        .hand(P0, &[HONOR_THE_FALLEN])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &HONOR_THE_FALLEN, vec![], mmq_pool()));
    assert_eq!(s.players[0].life, 23);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
}

/// Ignoble Soldier's blocker takes no damage; the Soldier still takes its.
#[test]
fn mmq_ignoble_soldier_deals_no_combat_damage_once_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[IGNOBLE_SOLDIER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let soldier = mmq_on(&s, P0, &IGNOBLE_SOLDIER);
    let bears = mmq_on(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[soldier], P1);
    let s = block(&to_declare_blockers(&s), P1, bears, soldier);
    let s = resolve_stack(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(mmq_has(&s, P1, &GRIZZLY_BEARS));
    assert!(!mmq_has(&s, P0, &IGNOBLE_SOLDIER));
}

#[test]
fn mmq_ignoble_soldier_unblocked_deals_damage() {
    let s = Scenario::new().battlefield(P0, &[IGNOBLE_SOLDIER]).build();
    let soldier = mmq_on(&s, P0, &IGNOBLE_SOLDIER);
    let s = attack(&to_declare_attackers(&s), P0, &[soldier], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.players[1].life, 17);
}

#[test]
fn mmq_inviolability_protects_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[INVIOLABILITY, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = mmq_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &INVIOLABILITY,
        vec![Target::Object(bears)],
        mmq_pool(),
    ));
    let s = mmq_bolt(&s, P0, Target::Object(bears));
    assert!(mmq_has(&s, P0, &GRIZZLY_BEARS));
}

/// Muzzle stops all damage the creature deals, not damage it takes.
#[test]
fn mmq_muzzle_stops_damage_dealt_by_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[MUZZLE, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = mmq_on(&s, P0, &HILL_GIANT);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MUZZLE,
        vec![Target::Object(giant)],
        mmq_pool(),
    ));
    let attacked = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let done = advance_until(&attacked, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(done.players[1].life, 20);
    let s = mmq_bolt(&s, P0, Target::Object(giant));
    assert!(!mmq_has(&s, P0, &HILL_GIANT));
}

#[test]
fn mmq_jhovalls_and_volunteers_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[JHOVALL_QUEEN, JHOVALL_RIDER, FRESH_VOLUNTEERS])
        .build();
    let has = |card: &OracleId, k: Keyword| s.has_keyword(mmq_on(&s, P0, card), k);
    assert!(has(&JHOVALL_QUEEN, Keyword::Vigilance));
    assert!(has(&JHOVALL_RIDER, Keyword::Trample));
    assert_eq!(s.power(mmq_on(&s, P0, &FRESH_VOLUNTEERS)), Some(2));
}

#[test]
fn mmq_moonlit_wake_gains_life_for_any_creature_dying() {
    for owner in [P0, P1] {
        let s = Scenario::new()
            .battlefield(P0, &[MOONLIT_WAKE])
            .battlefield(owner, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bears = mmq_on(&s, owner, &GRIZZLY_BEARS);
        let s = mmq_bolt(&s, P0, Target::Object(bears));
        assert_eq!(s.players[0].life, 21);
    }
}

#[test]
fn mmq_nightwind_glider_flies_and_cant_be_targeted_by_black() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTWIND_GLIDER])
        .hand(P0, &[DARK_BANISHING])
        .mana(P0, ManaType::Black, 3)
        .build();
    let glider = mmq_on(&s, P0, &NIGHTWIND_GLIDER);
    assert!(s.has_keyword(glider, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P0,
            &DARK_BANISHING,
            vec![Target::Object(glider)],
            mmq_pool()
        )
        .is_err()
    );
}

#[test]
fn mmq_orims_cure_taps_a_creature_with_a_plains_and_prevents_four() {
    let board = |land: OracleId| {
        Scenario::new()
            .battlefield(P0, &[land, GRIZZLY_BEARS])
            .hand(P0, &[ORIMS_CURE, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = board(FOREST);
    let bears = mmq_on(&s, P0, &GRIZZLY_BEARS);
    let me = vec![Target::Player(P0)];
    assert!(try_cast(&s, P0, &ORIMS_CURE, me.clone(), mmq_tap(bears)).is_err());
    let s = board(PLAINS);
    let bears = mmq_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(&s, P0, &ORIMS_CURE, me, mmq_tap(bears)));
    let s = mmq_bolt(&s, P0, Target::Player(P0));
    let s = mmq_bolt(&s, P0, Target::Player(P0));
    assert_eq!(s.players[0].life, 18);
}

#[test]
fn mmq_ramosian_rally_pumps_your_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[RAMOSIAN_RALLY])
        .build();
    let bears = mmq_on(&s, P0, &GRIZZLY_BEARS);
    let giant = mmq_on(&s, P0, &HILL_GIANT);
    let s = resolve_stack(&cast(&s, P0, &RAMOSIAN_RALLY, vec![], mmq_tap(bears)));
    assert!(s.objects[&bears].tapped);
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(giant), Some(4));
    assert_eq!(s.power(mmq_on(&s, P1, &SERRA_ANGEL)), Some(4));
}

#[test]
fn mmq_pious_warrior_gains_life_from_combat_damage_only() {
    let s = Scenario::new()
        .battlefield(P0, &[PIOUS_WARRIOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let warrior = mmq_on(&s, P0, &PIOUS_WARRIOR);
    let bears = mmq_on(&s, P1, &GRIZZLY_BEARS);
    let shocked = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(warrior)],
        mmq_pool(),
    ));
    assert_eq!(shocked.players[0].life, 20);
    let s = attack(&to_declare_attackers(&s), P0, &[warrior], P1);
    let s = block(&to_declare_blockers(&s), P1, bears, warrior);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert_eq!(s.players[0].life, 22);
}

/// Each Ramosian searcher finds a Rebel of at most its mana value.
#[test]
fn mmq_ramosian_searchers_find_rebels_up_to_their_mana_value() {
    // (searcher, cost, a Rebel it finds, a Rebel too big for it)
    for (searcher, cost, fits, too_big) in [
        (RAMOSIAN_SERGEANT, 3, FRESH_VOLUNTEERS, RAMOSIAN_CAPTAIN),
        (RAMOSIAN_LIEUTENANT, 4, RAMOSIAN_CAPTAIN, RAMOSIAN_COMMANDER),
        (RAMOSIAN_CAPTAIN, 5, RAMOSIAN_COMMANDER, JHOVALL_RIDER),
        (RAMOSIAN_COMMANDER, 6, JHOVALL_RIDER, JHOVALL_QUEEN),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&searcher))
            .library(P0, &[fits.clone(), too_big.clone(), GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, cost)
            .build();
        let source = mmq_on(&s, P0, &searcher);
        let s = mmq_run(&s, P0, source, "Search your library", vec![], mmq_pool()).unwrap();
        for wrong in [too_big, GRIZZLY_BEARS] {
            let id = find_in_library(&s, P0, &wrong).unwrap();
            assert!(
                apply(
                    &s,
                    GameAction::ChooseObjects {
                        player: P0,
                        objects: vec![id]
                    },
                    &ApplyFlags::NONE
                )
                .is_err(),
                "{searcher} {wrong}"
            );
        }
        // Ruling: a searcher doesn't have to find a card.
        assert!(!mmq_has(&choose(&s, P0, vec![]), P0, &fits));
        let id = find_in_library(&s, P0, &fits).unwrap();
        let s = choose(&s, P0, vec![id]);
        assert!(mmq_has(&s, P0, &fits), "{searcher}");
    }
}

/// Pays with `n` untapped lands of this name `p` controls.
fn mmq_lands(s: &GameState, p: PlayerId, land: &OracleId, n: usize) -> Payment {
    let lands: Vec<ObjectId> = s
        .find_all_on_battlefield(p, land)
        .into_iter()
        .filter(|id| !s.object(*id).unwrap().tapped)
        .take(n)
        .collect();
    assert_eq!(lands.len(), n);
    Payment::tap(&lands)
}

/// `p` activates `source`'s ability whose text contains `fragment`.
fn mmq_use(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    activate(
        s,
        p,
        source,
        ability_index(s, source, fragment),
        targets,
        payment,
    )
}

/// The player with priority passes.
fn mmq_pass(s: &GameState) -> GameState {
    act(s, GameAction::pass(s.priority.unwrap()))
}

/// P1 (active) has cast Lightning Bolt at `target` and passed.
fn mmq_bolted(s: &GameState, target: Target) -> (GameState, ObjectId) {
    let s = cast(s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
    let bolt = s.stack.last().unwrap().source_object();
    (mmq_pass(&s), bolt)
}

/// Charm Peddler: only the next damage from the chosen source, a spell too,
/// to the target creature.
#[test]
fn charm_peddler_prevents_the_next_damage_from_a_chosen_source() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CHARM_PEDDLER, GRIZZLY_BEARS])
        .hand(P0, &[ISLAND])
        .mana(P0, ManaType::White, 1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let peddler = s.find_on_battlefield(P0, &CHARM_PEDDLER).unwrap();
    let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let island = s.player(P0).hand[0];
    let (s, bolt) = mmq_bolted(&s, bears);
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(island)],
        ..Payment::from_pool()
    };
    assert!(
        mmq_use(
            &s,
            P0,
            peddler,
            "next time",
            vec![bears],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = mmq_use(&s, P0, peddler, "next time", vec![bears], payment).unwrap();
    assert!(s.object(peddler).unwrap().tapped);
    assert!(s.player(P0).hand.is_empty());
    let s = choose(&resolve_top(&s), P0, vec![bolt]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Another source's damage isn't prevented.
    let (s, _) = mmq_bolted(&s, bears);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Cho-Arrim Alchemist: the prevented damage is gained as life; damage from
/// another source is dealt.
#[test]
fn cho_arrim_alchemist_gains_the_life_prevented() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CHO_ARRIM_ALCHEMIST])
        .hand(P0, &[ISLAND])
        .mana(P0, ManaType::White, 3)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let alchemist = s.find_on_battlefield(P0, &CHO_ARRIM_ALCHEMIST).unwrap();
    let island = s.player(P0).hand[0];
    let (s, bolt) = mmq_bolted(&s, Target::Player(P0));
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(island)],
        ..Payment::from_pool()
    };
    let s = mmq_use(&s, P0, alchemist, "next time", vec![], payment).unwrap();
    let s = resolve_top(&choose(&resolve_top(&s), P0, vec![bolt]));
    assert_eq!(s.player(P0).life, 23);
    let (s, _) = mmq_bolted(&s, Target::Player(P0));
    assert_eq!(resolve_stack(&s).player(P0).life, 20);
}

/// Moment of Silence: the target has no combat this turn, and does have one
/// on their next turn; rulings: cast on a player whose turn it isn't, or once
/// combat has begun, it does nothing.
#[test]
fn moment_of_silence_skips_combat_only_this_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MOMENT_OF_SILENCE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let silence = |s: &GameState, p| {
        let pay = mmq_lands(s, P0, &PLAINS, 1);
        resolve_top(&cast(
            s,
            P0,
            &MOMENT_OF_SILENCE,
            vec![Target::Player(p)],
            pay,
        ))
    };
    let attacks = |s: &GameState, p| matches!(s.pending, Some(Decision::DeclareAttackers { player }) if player == p);
    let main = mmq_pass(&s);
    let silent = advance_until(&silence(&main, P1), |s| {
        attacks(s, P1) || s.turn.step == Step::PostcombatMain
    });
    assert_eq!(silent.turn.step, Step::PostcombatMain);
    let number = silent.turn.number;
    let later = advance_until(&silent, |s| s.turn.number == number + 2 && attacks(s, P1));
    assert_eq!(later.turn.step, Step::DeclareAttackers);

    // On P0, whose turn it isn't: P0's next combat isn't skipped.
    let own = advance_until(&silence(&main, P0), |s| {
        s.turn.active_player == P0 && (attacks(s, P0) || s.turn.step == Step::PostcombatMain)
    });
    assert!(attacks(&own, P0));

    // During combat, too late for this one.
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = silence(&mmq_pass(&s), P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 18);
}

/// Trap Runner: not before blockers are declared, and only an unblocked
/// attacker, which then deals no damage; rulings: with trample it still
/// does, and "becomes blocked" abilities trigger.
#[test]
fn trap_runner_blocks_an_unblocked_attacker() {
    let shouter = CardDefinition::creature(OracleId::new("shouter"), "Shouter", "{0}", &[], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(5),
                },
            )
            .with_text("shout"),
        );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TRAP_RUNNER, GRIZZLY_BEARS])
        .battlefield(P1, &[COLOSSAL_DREADMAW, HILL_GIANT])
        .permanent(P1, shouter)
        .build();
    let runner = s.find_on_battlefield(P0, &TRAP_RUNNER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let dreadmaw = s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let shouter = s.find_on_battlefield_named(P1, "Shouter").unwrap();
    let block_it = |s: &GameState, id| {
        mmq_use(
            s,
            P0,
            runner,
            "becomes blocked",
            vec![Target::Object(id)],
            Payment::default(),
        )
    };
    let s = attack(
        &to_declare_attackers(&s),
        P1,
        &[dreadmaw, giant, shouter],
        P0,
    );
    let s = mmq_pass(&s);
    assert!(block_it(&s, shouter).is_err(), "before blockers");
    let s = block(&to_declare_blockers(&s), P0, bears, giant);
    let s = mmq_pass(&s);
    assert!(block_it(&s, giant).is_err(), "already blocked");
    // The shouter: its trigger, and no damage from it.
    let shout = resolve_top(&block_it(&s, shouter).unwrap());
    let shout = advance_until(&shout, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((shout.player(P0).life, shout.player(P1).life), (14, 25));
    // The trampler deals its damage anyway, the shouter too.
    let trample = resolve_top(&block_it(&s, dreadmaw).unwrap());
    let trample = advance_until(&trample, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((trample.player(P0).life, trample.player(P1).life), (12, 20));
}

/// Righteous Indignation: once for each black or red creature blocked
/// (509.3b), and the blocker gets the bonus, whoever controls it.
#[test]
fn righteous_indignation_pumps_the_blocker_for_each_black_or_red_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RIGHTEOUS_INDIGNATION, PALACE_GUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SCATHE_ZOMBIES, SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let guard = on(&s, P0, &PALACE_GUARD);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let giant = on(&s, P1, &HILL_GIANT);
    let zombies = on(&s, P1, &SCATHE_ZOMBIES);
    let lions = on(&s, P1, &SAVANNAH_LIONS);
    let size = |s: &GameState, id| {
        let c = s.characteristics(id).unwrap();
        (c.power.unwrap(), c.toughness.unwrap())
    };
    let s = to_declare_blockers(&attack(&s, P1, &[giant, zombies, lions], P0));
    // Palace Guard blocks a red and a black creature, the Bears a white one.
    let s =
        try_declare_blocks(&s, P0, &[(guard, giant), (guard, zombies), (bears, lions)]).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(size(&s, guard), (3, 6));
    assert_eq!(size(&s, bears), (2, 2));
    assert_eq!(size(&s, giant), (3, 3), "not the blocked creature");
}

/// Ten mana of each colour in `player`'s pool.
fn rich(scenario: Scenario, player: PlayerId) -> Scenario {
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .fold(scenario, |sc, m| sc.mana(player, m, 10))
}

/// P0 casts `card` from the pool and it resolves.
fn play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// `player` activates the ability of `id` its text names, from the pool.
fn use_ability(
    s: &GameState,
    player: PlayerId,
    id: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, id, fragment);
    activate(s, player, id, i, targets, Payment::from_pool())
}

/// Common Cause: every nonartifact creature gets +2/+2 while they all share
/// a color, whoever controls them; more colors don't matter, one that
/// doesn't share it (or is colorless) does (rulings).
#[test]
fn common_cause_needs_one_shared_color() {
    for (others, bonus) in [
        (vec![LLANOWAR_ELVES], 2),
        // Black and green.
        (vec![LLANOWAR_ELVES, PUTRID_LEECH], 2),
        (vec![LLANOWAR_ELVES, HILL_GIANT], 0),
        (vec![ORNITHOPTER], 2),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[COMMON_CAUSE, GRIZZLY_BEARS])
            .battlefield(P1, &others)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert_eq!(pt(&s, bears), (2 + bonus, 2 + bonus), "{others:?}");
        if let Some(thopter) = s.find_on_battlefield(P1, &ORNITHOPTER) {
            assert_eq!(pt(&s, thopter), (0, 2), "an artifact creature");
        }
        if let Some(elves) = s.find_on_battlefield(P1, &LLANOWAR_ELVES) {
            assert_eq!(pt(&s, elves), (1 + bonus, 1 + bonus));
        }
    }
}

/// Cho-Manno's Blessing: protection from the chosen color; this Aura stays
/// even if it's that color, another Aura of that color falls off (702.16n).
#[test]
fn cho_mannos_blessing_protects_and_stays() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HOLY_STRENGTH, CHO_MANNOS_BLESSING, LIGHTNING_BOLT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let on_bears = || vec![Target::Object(bears)];
    let s = play(&s, &HOLY_STRENGTH, on_bears());
    let s = play(&s, &CHO_MANNOS_BLESSING, on_bears());
    let white = option(&s, P0, 0);
    assert!(
        white
            .find_on_battlefield(P0, &CHO_MANNOS_BLESSING)
            .is_some()
    );
    assert!(white.find_on_battlefield(P0, &HOLY_STRENGTH).is_none());
    let bolt =
        |s: &GameState| try_cast(s, P0, &LIGHTNING_BOLT, on_bears(), Payment::from_pool()).is_ok();
    assert!(bolt(&white));
    let red = option(&s, P0, 3);
    assert!(red.find_on_battlefield(P0, &HOLY_STRENGTH).is_some());
    assert!(!bolt(&red));
    let blessing = red.find_on_battlefield(P0, &CHO_MANNOS_BLESSING).unwrap();
    assert!(red.has_keyword(blessing, Keyword::Flash));
}

/// Wishmonger: any player may activate it; the target's controller chooses
/// the color, for the turn.
#[test]
fn wishmonger_lets_the_targets_controller_choose() {
    let s = rich(rich(Scenario::new(), P0), P1)
        .battlefield(P0, &[WISHMONGER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let monger = s.find_on_battlefield(P0, &WISHMONGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = use_ability(&s, P1, monger, "protection", vec![Target::Object(bears)]).unwrap();
    let s = option(&resolve_top(&s), P0, 3); // red
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.abilities_of(bears).is_empty());
}

/// Cornered Market: no player can cast a spell, or play a nonbasic land,
/// with the name of a nontoken permanent; basic lands and other names are
/// fine, and the same name on the stack isn't a permanent.
#[test]
fn cornered_market_stops_second_copies() {
    let s = Scenario::new()
        .battlefield(P1, &[CORNERED_MARKET, GRIZZLY_BEARS, KOR_HAVEN, FOREST])
        .hand(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, SHOCK, SHOCK, KOR_HAVEN, FOREST],
        )
        .mana(P0, ManaType::Red, 10)
        .mana(P0, ManaType::Green, 5)
        .build();
    let refused = |card: &OracleId| try_cast(&s, P0, card, vec![], Payment::from_pool()).is_err();
    assert!(refused(&GRIZZLY_BEARS));
    assert!(!refused(&HILL_GIANT));
    let haven = s.find_in_hand(P0, &KOR_HAVEN).unwrap();
    let land = |id| apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE);
    assert!(land(haven).is_err());
    assert!(land(s.find_in_hand(P0, &FOREST).unwrap()).is_ok());
    // Two of the same spell on the stack.
    let to = || vec![Target::Player(P1)];
    let one = cast(&s, P0, &SHOCK, to(), Payment::from_pool());
    assert!(try_cast(&one, P0, &SHOCK, to(), Payment::from_pool()).is_ok());
}

/// Charmed Griffin: an Aura put onto the battlefield is the opponent's, who
/// chooses what it enchants (303.4f).
#[test]
fn charmed_griffin_lets_the_opponent_attach_an_aura() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CHARMED_GRIFFIN])
        .hand(P1, &[INVIOLABILITY])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = mmq_on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &CHARMED_GRIFFIN, vec![], mmq_pool()));
    let s = resolve_top(&s);
    let aura = s.find_in_hand(P1, &INVIOLABILITY).unwrap();
    let s = choose(&s, P1, vec![aura]);
    let s = choose(&s, P1, vec![bears]);
    let aura = mmq_on(&s, P1, &INVIOLABILITY);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
}

/// Moment of Silence: ruling: with a second combat phase in the turn, only
/// the next one is skipped.
#[test]
fn moment_of_silence_skips_only_one_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[MOMENT_OF_SILENCE, RELENTLESS_ASSAULT])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &MOMENT_OF_SILENCE,
        vec![Target::Player(P0)],
        mmq_pool(),
    );
    let s = advance_until(&resolve_top(&s), |s| s.turn.step == Step::PostcombatMain);
    let pay = mmq_lands(&s, P0, &MOUNTAIN, 4);
    let s = resolve_top(&cast(&s, P0, &RELENTLESS_ASSAULT, vec![], pay));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. })) || s.turn.step == Step::End
    });
    assert_eq!(s.turn.step, Step::DeclareAttackers);
}

/// Cornered Market: the name is that of the face being cast or played, and a
/// face-down spell has none (708.2a, 712.9, 716.3b).
#[test]
fn cornered_market_judges_the_face_played() {
    let s = Scenario::new()
        .battlefield(
            P1,
            &[CORNERED_MARKET, BATTERING_CRAGHORN, BONECRUSHER_GIANT_STOMP],
        )
        .battlefield_transformed(P1, &[MALAKIR_REBIRTH_MALAKIR_MIRE])
        .hand(
            P0,
            &[
                BATTERING_CRAGHORN,
                BONECRUSHER_GIANT_STOMP,
                MALAKIR_REBIRTH_MALAKIR_MIRE,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 10)
        .mana(P0, ManaType::Black, 5)
        .build();
    let craghorn = s.find_in_hand(P0, &BATTERING_CRAGHORN).unwrap();
    let with = |alternative| Payment {
        alternative,
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, craghorn, vec![], with(None)).is_err());
    let morph = with(Some(AlternativeCost::Morph));
    assert!(cast_from(&s, P0, craghorn, vec![], morph).is_ok());
    let giant = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    assert!(cast_from(&s, P0, giant, vec![], with(None)).is_err());
    let stomp = GameAction::cast(P0, giant)
        .adventure(true)
        .targets(vec![Target::Player(P1)])
        .payment(Payment::from_pool())
        .build();
    apply(&s, stomp, &ApplyFlags::NONE).unwrap();
    let mdfc = s.find_in_hand(P0, &MALAKIR_REBIRTH_MALAKIR_MIRE).unwrap();
    let mire = GameAction::play_land(P0, mdfc).back_face(true).build();
    assert!(apply(&s, mire, &ApplyFlags::NONE).is_err());
    let own = Target::Object(mmq_on(&s, P0, &GRIZZLY_BEARS));
    cast_from(&s, P0, mdfc, vec![own], Payment::from_pool()).unwrap();
}
