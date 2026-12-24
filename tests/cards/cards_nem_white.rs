//! Behaviour tests for the white Nemesis (NEM) cards, against their oracle
//! text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn nem_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn nem_gone(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_none()
}

fn nem_run(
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

fn nem_discard(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

fn nem_sacrifice(object: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(object)],
        ..Payment::from_pool()
    }
}

fn nem_tap(creature: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Tap(vec![creature])],
        ..Payment::default()
    }
}

#[test]
fn nem_angelic_favor_only_in_combat_and_exiles_the_angel() {
    let base = Scenario::new()
        .battlefield(P0, &[PLAINS, GRIZZLY_BEARS])
        .hand(P0, &[ANGELIC_FAVOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = base.clone().build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    assert!(try_cast(&s, P0, &ANGELIC_FAVOR, vec![], nem_tap(bears)).is_err());
    let s = base.step(Step::BeginningOfCombat).build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(&s, P0, &ANGELIC_FAVOR, vec![], nem_tap(bears)));
    assert!(s.object(bears).unwrap().tapped);
    let angel = s
        .permanents()
        .find(|o| o.card.name == "Angel Token")
        .unwrap()
        .id;
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
    let s = through_end_step(&s);
    assert!(!s.permanents().any(|o| o.card.name == "Angel Token"));
}

#[test]
fn nem_angelic_favor_needs_a_plains_for_the_alternative_cost() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[ANGELIC_FAVOR])
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    assert!(try_cast(&s, P0, &ANGELIC_FAVOR, vec![], nem_tap(bears)).is_err());
}

#[test]
fn nem_lashknife_taps_a_creature_to_grant_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, GRIZZLY_BEARS])
        .hand(P0, &[LASHKNIFE])
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LASHKNIFE,
        vec![Target::Object(bears)],
        nem_tap(bears),
    ));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn nem_avenger_en_dal_exiles_an_attacker_and_its_controller_gains_toughness() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AVENGER_EN_DAL, HILL_GIANT])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let avenger = nem_on(&s, P0, &AVENGER_EN_DAL);
    let giant = nem_on(&s, P0, &HILL_GIANT);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    // Not attacking yet: no legal target.
    assert!(
        nem_run(
            &s,
            P0,
            avenger,
            "Exile target",
            vec![Target::Object(giant)],
            nem_discard(card)
        )
        .is_err()
    );
    let s = attack(&s, P0, &[giant], P1);
    let s = nem_run(
        &s,
        P0,
        avenger,
        "Exile target",
        vec![Target::Object(giant)],
        nem_discard(card),
    )
    .unwrap();
    assert!(nem_gone(&s, P0, &HILL_GIANT));
    assert_eq!(s.players[0].life, 23);
}

/// The attacker may be an opponent's, whose controller gains the life; the
/// toughness is the current one.
#[test]
fn nem_avenger_en_dal_gives_the_opponent_their_creatures_changed_toughness() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AVENGER_EN_DAL])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FOREST])
        .hand(P1, &[GIANT_GROWTH])
        .unknown_library(P0, 3)
        .build();
    let avenger = nem_on(&s, P0, &AVENGER_EN_DAL);
    let giant = nem_on(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let mut s = attack(&s, P1, &[giant], P0);
    s.player_mut(P1).mana_pool.add(ManaType::Green, 1);
    let s = resolve_top(&cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let mut s = act(&s, GameAction::pass(P1));
    s.player_mut(P0).mana_pool.add(ManaType::White, 3);
    let s = nem_run(
        &s,
        P0,
        avenger,
        "Exile target",
        vec![Target::Object(giant)],
        nem_discard(card),
    )
    .unwrap();
    assert!(nem_gone(&s, P1, &HILL_GIANT));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 26));
}

#[test]
fn nem_lashknife_needs_a_plains_for_the_alternative_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[LASHKNIFE])
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &LASHKNIFE,
            vec![Target::Object(bears)],
            nem_tap(bears)
        )
        .is_err()
    );
}

#[test]
fn nem_chieftain_en_dal_gives_all_attackers_first_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHIEFTAIN_EN_DAL, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let chief = nem_on(&s, P0, &CHIEFTAIN_EN_DAL);
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P0, &HILL_GIANT);
    let s = resolve_stack(&attack(&s, P0, &[chief, bears], P1));
    for (id, has) in [(chief, true), (bears, true), (giant, false)] {
        assert_eq!(s.has_keyword(id, Keyword::FirstStrike), has);
    }
}

#[test]
fn nem_defiant_falcon_finds_cheap_rebels_only() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFIANT_FALCON])
        .library(P0, &[LAWBRINGER, CHIEFTAIN_EN_DAL, SILKENFIST_ORDER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let falcon = nem_on(&s, P0, &DEFIANT_FALCON);
    let s = nem_run(
        &s,
        P0,
        falcon,
        "Search your library",
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let rebel = find_in_library(&s, P0, &LAWBRINGER).unwrap();
    let s = choose(&s, P0, vec![rebel]);
    assert!(!nem_gone(&s, P0, &LAWBRINGER));
}

/// Defiant Falcon can't find a non-Rebel or a Rebel with mana value 4 or
/// more.
#[test]
fn nem_defiant_falcon_refuses_non_rebels_and_big_rebels() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFIANT_FALCON])
        .library(P0, &[LAWBRINGER, GRIZZLY_BEARS, BALLISTA_SQUAD])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let falcon = nem_on(&s, P0, &DEFIANT_FALCON);
    let s = nem_run(
        &s,
        P0,
        falcon,
        "Search your library",
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    for card in [GRIZZLY_BEARS, BALLISTA_SQUAD] {
        let id = find_in_library(&s, P0, &card).unwrap();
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
            "{card}"
        );
    }
}

#[test]
fn nem_lin_sivvi_searches_by_x_and_recycles_rebels() {
    let s = Scenario::new()
        .battlefield(P0, &[LIN_SIVVI_DEFIANT_HERO])
        .library(P0, &[LAWBRINGER, DEFIANT_FALCON])
        .graveyard(P0, &[LIGHTBRINGER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let sivvi = nem_on(&s, P0, &LIN_SIVVI_DEFIANT_HERO);
    let i = ability_index(&s, sivvi, "Search your library");
    let s2 = resolve_stack(&activate_x(&s, P0, sivvi, i, vec![], Payment::from_pool(), 2).unwrap());
    let falcon = find_in_library(&s2, P0, &DEFIANT_FALCON).unwrap();
    let lawbringer = find_in_library(&s2, P0, &LAWBRINGER).unwrap();
    assert!(
        apply(
            &s2,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lawbringer]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s2 = choose(&s2, P0, vec![falcon]);
    assert!(!nem_gone(&s2, P0, &DEFIANT_FALCON));

    let grave = |c: &OracleId| {
        *s.players[0]
            .graveyard
            .iter()
            .find(|id| s.object(**id).unwrap().card.oracle_id == Some(c.clone()))
            .unwrap()
    };
    assert!(
        nem_run(
            &s,
            P0,
            sivvi,
            "Put target Rebel",
            vec![Target::Object(grave(&GRIZZLY_BEARS))],
            Payment::from_pool()
        )
        .is_err()
    );
    let s3 = nem_run(
        &s,
        P0,
        sivvi,
        "Put target Rebel",
        vec![Target::Object(grave(&LIGHTBRINGER))],
        Payment::from_pool(),
    )
    .unwrap();
    let bottom = *s3.players[0].library.last().unwrap();
    assert_eq!(
        s3.object(bottom).unwrap().card.oracle_id,
        Some(LIGHTBRINGER)
    );
}

#[test]
fn nem_fanatical_devotion_sacrifices_to_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[FANATICAL_DEVOTION, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let devotion = nem_on(&s, P0, &FANATICAL_DEVOTION);
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P0, &HILL_GIANT);
    let s = nem_run(
        &s,
        P0,
        devotion,
        "Regenerate",
        vec![Target::Object(giant)],
        nem_sacrifice(bears),
    )
    .unwrap();
    assert!(nem_gone(&s, P0, &GRIZZLY_BEARS));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(!nem_gone(&s, P0, &HILL_GIANT));
}

#[test]
fn nem_lawbringer_and_lightbringer_exile_their_colour_only() {
    for (bringer, legal, illegal) in [
        (LAWBRINGER, HILL_GIANT, SCATHE_ZOMBIES),
        (LIGHTBRINGER, SCATHE_ZOMBIES, HILL_GIANT),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&bringer))
            .battlefield(P1, &[HILL_GIANT, SCATHE_ZOMBIES])
            .build();
        let me = nem_on(&s, P0, &bringer);
        let good = nem_on(&s, P1, &legal);
        let bad = nem_on(&s, P1, &illegal);
        assert!(
            nem_run(
                &s,
                P0,
                me,
                "Exile target",
                vec![Target::Object(bad)],
                Payment::default()
            )
            .is_err()
        );
        let s = nem_run(
            &s,
            P0,
            me,
            "Exile target",
            vec![Target::Object(good)],
            Payment::default(),
        )
        .unwrap();
        assert!(nem_gone(&s, P1, &legal));
        assert!(nem_gone(&s, P0, &bringer));
        assert_eq!(s.exile.len(), 1);
    }
}

#[test]
fn nem_netter_en_dal_stops_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[NETTER_EN_DAL, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let netter = nem_on(&s, P0, &NETTER_EN_DAL);
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let s = nem_run(
        &s,
        P0,
        netter,
        "can't attack",
        vec![Target::Object(bears)],
        nem_discard(card),
    )
    .unwrap();
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
}

#[test]
fn nem_off_balance_stops_attacking_and_blocking() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[OFF_BALANCE])
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = nem_on(&s, P1, &HILL_GIANT);
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &OFF_BALANCE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[OFF_BALANCE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &OFF_BALANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
}

#[test]
fn nem_noble_stand_gains_life_once_per_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[NOBLE_STAND, HILL_GIANT, SCATHE_ZOMBIES])
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P1, &HILL_GIANT);
    let zombies = nem_on(&s, P1, &SCATHE_ZOMBIES);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = try_declare_blocks(&s, P1, &[(giant, bears), (zombies, bears)]).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.players[1].life, 24);
}

/// One creature blocking two attackers triggers Noble Stand once (ruling).
#[test]
fn nem_noble_stand_triggers_once_for_one_blocker_of_two() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[NOBLE_STAND, NIGHT_MARKET_GUARD])
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P0, &HILL_GIANT);
    let guard = nem_on(&s, P1, &NIGHT_MARKET_GUARD);
    let s = to_declare_blockers(&attack(&s, P0, &[bears, giant], P1));
    let s = try_declare_blocks(&s, P1, &[(guard, bears), (guard, giant)]).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.players[1].life, 22);
}

#[test]
fn nem_seal_of_cleansing_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAL_OF_CLEANSING])
        .battlefield(P1, &[NOBLE_STAND, GRIZZLY_BEARS])
        .build();
    let seal = nem_on(&s, P0, &SEAL_OF_CLEANSING);
    let bears = nem_on(&s, P1, &GRIZZLY_BEARS);
    let stand = nem_on(&s, P1, &NOBLE_STAND);
    assert!(
        nem_run(
            &s,
            P0,
            seal,
            "Destroy",
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = nem_run(
        &s,
        P0,
        seal,
        "Destroy",
        vec![Target::Object(stand)],
        Payment::default(),
    )
    .unwrap();
    assert!(nem_gone(&s, P1, &NOBLE_STAND));
    assert!(nem_gone(&s, P0, &SEAL_OF_CLEANSING));
}

#[test]
fn nem_silkenfists_untap_when_blocked() {
    for card in [SILKENFIST_FIGHTER, SILKENFIST_ORDER] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, std::slice::from_ref(&card))
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let me = nem_on(&s, P0, &card);
        let bears = nem_on(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[me], P1));
        assert!(s.object(me).unwrap().tapped);
        let s = resolve_stack(&try_declare_blocks(&s, P1, &[(bears, me)]).unwrap());
        assert!(!s.object(me).unwrap().tapped);
    }
}

/// Sivvi's Valor: tap a creature with a Plains; all damage to the target,
/// from any source, goes to you instead.
#[test]
fn nem_sivvis_valor_redirects_damage_to_you() {
    let board = |land: &OracleId| {
        Scenario::new()
            .battlefield(P0, &[land.clone(), GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[SIVVIS_VALOR, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = board(&FOREST);
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P0, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &SIVVIS_VALOR,
            vec![Target::Object(bears)],
            nem_tap(giant)
        )
        .is_err()
    );
    let s = board(&PLAINS);
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P0, &HILL_GIANT);
    let mut s = resolve_stack(&cast(
        &s,
        P0,
        &SIVVIS_VALOR,
        vec![Target::Object(bears)],
        nem_tap(giant),
    ));
    assert!(s.object(giant).unwrap().tapped);
    for _ in 0..2 {
        s = resolve_stack(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
    }
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

#[test]
fn nem_sivvis_ruse_free_with_mountain_and_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, GRIZZLY_BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[SIVVIS_RUSE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let free = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let s = resolve_stack(&cast(&s, P0, &SIVVIS_RUSE, vec![], free.clone()));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!nem_gone(&s, P0, &GRIZZLY_BEARS));

    for (mine, theirs) in [(PLAINS, FOREST), (FOREST, MOUNTAIN)] {
        let s = Scenario::new()
            .battlefield(P0, &[mine])
            .battlefield(P1, &[theirs])
            .hand(P0, &[SIVVIS_RUSE])
            .build();
        assert!(try_cast(&s, P0, &SIVVIS_RUSE, vec![], free.clone()).is_err());
    }
}

/// Sivvi's Ruse protects only your creatures, including ones that arrive
/// later that turn (rule 611.2c).
#[test]
fn nem_sivvis_ruse_covers_your_later_creatures_and_no_one_elses() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[MOUNTAIN, GRIZZLY_BEARS])
        .hand(
            P0,
            &[SIVVIS_RUSE, HILL_GIANT, LIGHTNING_BOLT, LIGHTNING_BOLT],
        )
        .mana(P0, ManaType::Red, 6)
        .build();
    let free = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let s = resolve_stack(&cast(&s, P0, &SIVVIS_RUSE, vec![], free));
    let s = resolve_stack(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let mut s = s;
    for (p, card) in [(P0, HILL_GIANT), (P1, GRIZZLY_BEARS)] {
        let target = nem_on(&s, p, &card);
        s = resolve_stack(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
    }
    assert!(!nem_gone(&s, P0, &HILL_GIANT));
    assert!(nem_gone(&s, P1, &GRIZZLY_BEARS));
}

#[test]
fn nem_spiritual_asylum_shrouds_and_leaves_when_you_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPIRITUAL_ASYLUM, GRIZZLY_BEARS, HILL_GIANT, PLAINS])
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P0, &HILL_GIANT);
    let plains = nem_on(&s, P0, &PLAINS);
    for id in [bears, plains] {
        assert!(s.has_keyword(id, Keyword::Shroud));
    }
    let s = resolve_stack(&attack(&s, P0, &[bears, giant], P1));
    assert!(nem_gone(&s, P0, &SPIRITUAL_ASYLUM));
    assert!(!s.has_keyword(plains, Keyword::Shroud));
}

/// Spiritual Asylum gives the opponent's creatures nothing and their attacks
/// don't sacrifice it.
#[test]
fn nem_spiritual_asylum_ignores_the_opponent() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPIRITUAL_ASYLUM])
        .battlefield(P1, &[GRIZZLY_BEARS, PLAINS])
        .build();
    let bears = nem_on(&s, P1, &GRIZZLY_BEARS);
    let plains = nem_on(&s, P1, &PLAINS);
    for id in [bears, plains] {
        assert!(!s.has_keyword(id, Keyword::Shroud));
    }
    let s = resolve_stack(&attack(&s, P1, &[bears], P0));
    assert!(!nem_gone(&s, P0, &SPIRITUAL_ASYLUM));
}

#[test]
fn nem_topple_only_targets_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TOPPLE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &TOPPLE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_stack(&cast(
        &s,
        P0,
        &TOPPLE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(nem_gone(&s, P1, &HILL_GIANT));
}

/// Creatures tied for greatest power may each be targeted.
#[test]
fn nem_topple_takes_either_of_a_tie() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TOPPLE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    for p in [P0, P1] {
        let giant = nem_on(&s, p, &HILL_GIANT);
        let after = resolve_stack(&cast(
            &s,
            P0,
            &TOPPLE,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert!(nem_gone(&after, p, &HILL_GIANT));
    }
}

#[test]
fn nem_topple_fizzles_if_the_target_stops_being_greatest() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TOPPLE, GIANT_GROWTH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = nem_on(&s, P0, &GRIZZLY_BEARS);
    let giant = nem_on(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &TOPPLE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(!nem_gone(&s, P1, &HILL_GIANT));
}

#[test]
fn nem_voice_of_truth_has_flying_and_protection_from_white() {
    let s = Scenario::new()
        .battlefield(P0, &[VOICE_OF_TRUTH])
        .hand(P0, &[OFF_BALANCE])
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = nem_on(&s, P0, &VOICE_OF_TRUTH);
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P0,
            &OFF_BALANCE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Defender en-Vec: a fade counter shields a player or creature from the
/// next 2 damage.
#[test]
fn nem_defender_en_vec_prevents_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFENDER_EN_VEC])
        .counters(P0, &DEFENDER_EN_VEC, CounterKind::fade(), 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let defender = nem_on(&s, P0, &DEFENDER_EN_VEC);
    let i = ability_index(&s, defender, "Prevent the next 2 damage");
    let shield = |s: &GameState| {
        activate(
            s,
            P0,
            defender,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let s = resolve_top(&shield(&s).unwrap());
    assert!(shield(&s).is_err(), "no counter left");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
}

/// Parallax Wave: each creature it exiled returns to its owner when it
/// leaves the battlefield; one it exiles after that ability has resolved
/// stays exiled (rule 607.2a).
#[test]
fn parallax_wave_returns_what_it_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[PARALLAX_WAVE, GRIZZLY_BEARS])
        .counters(P0, &PARALLAX_WAVE, CounterKind::fade(), 3)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[NATURALIZE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wave = s.find_on_battlefield(P0, &PARALLAX_WAVE).unwrap();
    let exile = |s: &GameState, player: PlayerId, card: &OracleId| {
        let target = s.find_on_battlefield(player, card).unwrap();
        activate(
            s,
            P0,
            wave,
            ability_index(s, wave, "Exile target creature"),
            vec![Target::Object(target)],
            Payment::default(),
        )
        .unwrap()
    };
    let s = resolve_top(&exile(&s, P0, &GRIZZLY_BEARS));
    let s = resolve_top(&exile(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.exile.len(), 2);
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(wave)],
        Payment::from_pool(),
    );
    // The last counter in response: that creature is exiled first and
    // returns with the others.
    let s = exile(&s, P1, &HILL_GIANT);
    assert_eq!(
        s.object(wave).unwrap().counter(&CounterKind::fade()),
        0,
        "nothing left to pay with"
    );
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 3);
    let s = resolve_top(&s);
    assert!(s.object(wave).is_none());
    let s = resolve_top(&s);
    assert!(s.exile.is_empty());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Rule 607.2a: with Parallax Wave's leaves-the-battlefield ability on the
/// stack, an activation still under it exiles a creature that no ability
/// returns.
#[test]
fn parallax_wave_exiles_for_good_after_its_return() {
    let s = Scenario::new()
        .battlefield(P0, &[PARALLAX_WAVE])
        .counters(P0, &PARALLAX_WAVE, CounterKind::fade(), 1)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[NATURALIZE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wave = s.find_on_battlefield(P0, &PARALLAX_WAVE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = activate(
        &s,
        P0,
        wave,
        ability_index(&s, wave, "Exile target creature"),
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(wave)],
        Payment::from_pool(),
    );
    // Naturalize, then the return (nothing exiled yet), then the exile.
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.exile.len(), 1);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}
