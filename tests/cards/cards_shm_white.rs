//! Behaviour tests for the white Shadowmoor (SHM) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn spirits(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Spirit Token")
        .map(|o| o.id)
        .collect()
}

fn has_activated(s: &GameState, id: ObjectId, fragment: &str) -> bool {
    s.abilities_of(id).iter().any(|a| match a {
        Ability::Activated(a) => a.text.as_deref().is_some_and(|t| t.contains(fragment)),
        _ => false,
    })
}

/// Apothecary Initiate: "Whenever a player casts a white spell, you may pay
/// {1}. If you do, you gain 1 life." Both branches of the payment.
#[test]
fn apothecary_initiate_pays_one_to_gain_life() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[APOTHECARY_INITIATE, PLAINS])
            .hand(P0, &[ELITE_VANGUARD])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast(&s, P0, &ELITE_VANGUARD, vec![], Payment::tap(&[plains]));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);

    let s = build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast(&s, P0, &ELITE_VANGUARD, vec![], Payment::tap(&[plains]));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P0).life, 20);
}

/// Apothecary Initiate: a non-white spell doesn't trigger it, and an
/// opponent's white spell does ("a player").
#[test]
fn apothecary_initiate_watches_white_spells_of_any_player() {
    let s = Scenario::new()
        .battlefield(P0, &[APOTHECARY_INITIATE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a green spell doesn't trigger it");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[APOTHECARY_INITIATE])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[ELITE_VANGUARD])
        .mana(P0, ManaType::Green, 1)
        .build();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = cast(&s, P1, &ELITE_VANGUARD, vec![], Payment::tap(&[plains]));
    assert_eq!(s.stack.len(), 2, "the Initiate triggers on their spell");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
}

/// Ballynock Cohort: "First strike. This creature gets +1/+1 as long as you
/// control another white creature."
#[test]
fn ballynock_cohort_grows_with_another_white_creature() {
    let s = Scenario::new().battlefield(P0, &[BALLYNOCK_COHORT]).build();
    let cohort = s.find_on_battlefield(P0, &BALLYNOCK_COHORT).unwrap();
    assert_eq!(s.power(cohort), Some(2));
    assert!(s.has_keyword(cohort, Keyword::FirstStrike));

    let s = Scenario::new()
        .battlefield(P0, &[BALLYNOCK_COHORT, ELITE_VANGUARD])
        .build();
    let cohort = s.find_on_battlefield(P0, &BALLYNOCK_COHORT).unwrap();
    assert_eq!((s.power(cohort), s.toughness(cohort)), (Some(3), Some(3)));

    // Green creatures and an opponent's white creature don't count.
    let s = Scenario::new()
        .battlefield(P0, &[BALLYNOCK_COHORT, GRIZZLY_BEARS])
        .battlefield(P1, &[ELITE_VANGUARD])
        .build();
    let cohort = s.find_on_battlefield(P0, &BALLYNOCK_COHORT).unwrap();
    assert_eq!(s.power(cohort), Some(2));

    // Two Cohorts are each another white creature for the other.
    let s = Scenario::new()
        .battlefield(P0, &[BALLYNOCK_COHORT, BALLYNOCK_COHORT])
        .build();
    for c in s.find_all_on_battlefield(P0, &BALLYNOCK_COHORT) {
        assert_eq!(s.power(c), Some(3));
    }
}

/// Barrenton Medic: "{T}: Prevent the next 1 damage that would be dealt to
/// any target this turn."
#[test]
fn barrenton_medic_prevents_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BARRENTON_MEDIC, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let medic = s.find_on_battlefield(P0, &BARRENTON_MEDIC).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, medic, "Prevent the next 1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            medic,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 18, "3 damage, 1 prevented");
}

/// Barrenton Medic: "Put a -1/-1 counter on this creature: Untap this
/// creature."
#[test]
fn barrenton_medic_untaps_for_a_counter() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BARRENTON_MEDIC])
        .build();
    let medic = s.find_on_battlefield(P0, &BARRENTON_MEDIC).unwrap();
    let i = ability_index(&s, medic, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, medic, i, vec![], Payment::default()).unwrap());
    assert!(!s.object(medic).unwrap().tapped);
    assert_eq!(
        s.object(medic)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!(s.toughness(medic), Some(3));
}

/// Barrenton Medic ruling: the counter is a cost; if it leaves the Medic
/// with 0 toughness it dies before the untap resolves.
#[test]
fn barrenton_medic_dies_to_its_own_cost() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BARRENTON_MEDIC])
        .counters(P0, &BARRENTON_MEDIC, CounterKind::MinusOneMinusOne, 3)
        .build();
    let medic = s.find_on_battlefield(P0, &BARRENTON_MEDIC).unwrap();
    let i = ability_index(&s, medic, "Untap this creature");
    let s = activate(&s, P0, medic, i, vec![], Payment::default()).unwrap();
    assert!(s.find_in_graveyard(P0, &BARRENTON_MEDIC).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BARRENTON_MEDIC).is_some());
}

/// Boon Reflection: "If you would gain life, you gain twice that much life
/// instead." Cumulative with a second one; only your life gain.
#[test]
fn boon_reflection_doubles_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[BOON_REFLECTION, APOTHECARY_INITIATE, PLAINS])
        .hand(P0, &[ELITE_VANGUARD])
        .mana(P0, ManaType::Green, 1)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast(&s, P0, &ELITE_VANGUARD, vec![], Payment::tap(&[plains]));
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).life, 22);

    // Two of them: four times.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BOON_REFLECTION,
                BOON_REFLECTION,
                APOTHECARY_INITIATE,
                PLAINS,
            ],
        )
        .hand(P0, &[ELITE_VANGUARD])
        .mana(P0, ManaType::Green, 1)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast(&s, P0, &ELITE_VANGUARD, vec![], Payment::tap(&[plains]));
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).life, 24);
}

/// Boon Reflection only affects its controller's life gain.
#[test]
fn boon_reflection_ignores_opponents_life_gain() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BOON_REFLECTION])
        .battlefield(P1, &[APOTHECARY_INITIATE, PLAINS])
        .hand(P1, &[ELITE_VANGUARD])
        .mana(P1, ManaType::Green, 1)
        .build();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = cast(&s, P1, &ELITE_VANGUARD, vec![], Payment::tap(&[plains]));
    let s = pay(&resolve_top(&s), P1, Some(Payment::from_pool()));
    assert_eq!(s.player(P1).life, 21);
}

/// Greater Auramancy: "Other enchantments you control have shroud.
/// Enchanted creatures you control have shroud."
#[test]
fn greater_auramancy_gives_shroud() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GREATER_AURAMANCY,
                GRIZZLY_BEARS,
                HILL_GIANT,
                BOON_REFLECTION,
            ],
        )
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[ELITE_VANGUARD])
        .attached(P1, &PACIFISM, P1, &ELITE_VANGUARD)
        .build();
    let auramancy = s.find_on_battlefield(P0, &GREATER_AURAMANCY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let boon = s.find_on_battlefield(P0, &BOON_REFLECTION).unwrap();
    let vanguard = s.find_on_battlefield(P1, &ELITE_VANGUARD).unwrap();
    assert!(s.has_keyword(bears, Keyword::Shroud), "enchanted, yours");
    assert!(!s.has_keyword(giant, Keyword::Shroud), "not enchanted");
    assert!(s.has_keyword(boon, Keyword::Shroud), "other enchantment");
    assert!(!s.has_keyword(auramancy, Keyword::Shroud), "not itself");
    assert!(!s.has_keyword(vanguard, Keyword::Shroud), "not yours");
}

/// Greater Auramancy ruling: with two on the battlefield, each grants the
/// other shroud.
#[test]
fn two_greater_auramancies_shroud_each_other() {
    let s = Scenario::new()
        .battlefield(P0, &[GREATER_AURAMANCY, GREATER_AURAMANCY])
        .build();
    for a in s.find_all_on_battlefield(P0, &GREATER_AURAMANCY) {
        assert!(s.has_keyword(a, Keyword::Shroud));
    }
}

/// Inquisitor's Snare: "Prevent all damage target attacking or blocking
/// creature would deal this turn. If that creature is black or red, destroy
/// it."
#[test]
fn inquisitors_snare_prevents_damage_from_a_green_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[INQUISITORS_SNARE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &INQUISITORS_SNARE,
        vec![Target::Object(bears)],
        Payment::tap(&s.find_all_on_battlefield(P1, &PLAINS)),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "green: not destroyed"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn inquisitors_snare_destroys_a_red_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[INQUISITORS_SNARE])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[giant], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &INQUISITORS_SNARE,
        vec![Target::Object(giant)],
        Payment::tap(&s.find_all_on_battlefield(P1, &PLAINS)),
    ));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

#[test]
fn inquisitors_snare_needs_an_attacking_or_blocking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS])
        .hand(P0, &[INQUISITORS_SNARE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INQUISITORS_SNARE,
            vec![Target::Object(bears)],
            Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS)),
        )
        .is_err()
    );
}

/// Kithkin Rabble: "Vigilance. Its power and toughness are each equal to
/// the number of white permanents you control."
#[test]
fn kithkin_rabble_counts_white_permanents_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[KITHKIN_RABBLE, ELITE_VANGUARD, GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[ELITE_VANGUARD])
        .build();
    let rabble = s.find_on_battlefield(P0, &KITHKIN_RABBLE).unwrap();
    assert!(s.has_keyword(rabble, Keyword::Vigilance));
    assert_eq!((s.power(rabble), s.toughness(rabble)), (Some(2), Some(2)));
}

/// Kithkin Shielddare: "{W}, {T}: Target blocking creature gets +2/+2 until
/// end of turn."
#[test]
fn kithkin_shielddare_pumps_a_blocking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, KITHKIN_SHIELDDARE, PLAINS])
        .step(Step::DeclareAttackers)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let shielddare = s.find_on_battlefield(P1, &KITHKIN_SHIELDDARE).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, giant);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, shielddare, "Target blocking creature");
    // The attacker and the Shielddare itself aren't blocking.
    for bad in [giant, shielddare] {
        assert!(
            activate(
                &s,
                P1,
                shielddare,
                i,
                vec![Target::Object(bad)],
                Payment::tap(&[plains])
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P1,
            shielddare,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&[plains]),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "4/4 survives 3 damage"
    );
}

/// Mine Excavation: "Return target artifact or enchantment card from a
/// graveyard to its owner's hand."
#[test]
fn mine_excavation_returns_an_artifact_or_enchantment_from_any_graveyard() {
    let build = || {
        Scenario::new()
            .hand(P0, &[MINE_EXCAVATION])
            .graveyard(P0, &[BOON_REFLECTION, GRIZZLY_BEARS])
            .graveyard(P1, &[SOL_RING])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MINE_EXCAVATION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_hand(P1, &SOL_RING).is_some(),
        "to its owner's hand"
    );

    let s = build();
    let boon = s.find_in_graveyard(P0, &BOON_REFLECTION).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MINE_EXCAVATION,
        vec![Target::Object(boon)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BOON_REFLECTION).is_some());

    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MINE_EXCAVATION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Mine Excavation: conspire by tapping two white creatures copies it.
#[test]
fn mine_excavation_conspires() {
    let s = Scenario::new()
        .hand(P0, &[MINE_EXCAVATION])
        .battlefield(P0, &[ELITE_VANGUARD, ELITE_VANGUARD])
        .graveyard(P0, &[BOON_REFLECTION, SOL_RING])
        .mana(P0, ManaType::White, 2)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let boon = s.find_in_graveyard(P0, &BOON_REFLECTION).unwrap();
    let vs = s.find_all_on_battlefield(P0, &ELITE_VANGUARD);
    let s = cast(
        &s,
        P0,
        &MINE_EXCAVATION,
        vec![Target::Object(ring)],
        Payment {
            additional: vec![AdditionalCost::Conspire(vs.clone())],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.stack.len(), 2, "the conspire trigger");
    let mut s = s;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(boon)]),
            _ => resolve_top(&s),
        };
    }
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &BOON_REFLECTION).is_some());
    assert!(vs.iter().all(|v| s.object(*v).unwrap().tapped));
}

/// Mistmeadow Skulk: "Lifelink, protection from mana value 3 or greater."
#[test]
fn mistmeadow_skulk_has_protection_from_big_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTMEADOW_SKULK])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .hand(P1, &[HEROS_DOWNFALL, LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let skulk = s.find_on_battlefield(P0, &MISTMEADOW_SKULK).unwrap();
    assert!(s.has_keyword(skulk, Keyword::Lifelink));
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    assert!(
        try_cast(
            &s,
            P1,
            &HEROS_DOWNFALL,
            vec![Target::Object(skulk)],
            Payment::tap(&swamps)
        )
        .is_err(),
        "mana value 3"
    );
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(skulk)],
            Payment::tap(&[mountain])
        )
        .is_ok(),
        "mana value 1"
    );
}

/// Mistmeadow Skulk: it can't be blocked by creatures with mana value 3 or
/// greater (protection), but a mana value 2 creature can block it.
#[test]
fn mistmeadow_skulk_cant_be_blocked_by_big_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MISTMEADOW_SKULK])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let skulk = s.find_on_battlefield(P0, &MISTMEADOW_SKULK).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[skulk], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(giant, skulk)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, skulk)]).is_ok());
}

/// Niveous Wisps: "Target creature becomes white until end of turn. Tap that
/// creature. Draw a card." The old color is replaced.
#[test]
fn niveous_wisps_whitens_taps_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[NIVEOUS_WISPS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIVEOUS_WISPS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::White]);
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
}

/// Pale Wayfarer: "{2}{W}{W}, {Q}: Target creature gains protection from the
/// color of its controller's choice until end of turn." The target's
/// controller chooses.
#[test]
fn pale_wayfarer_target_controller_chooses_the_color() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[PALE_WAYFARER])
        .battlefield(P1, &[GRIZZLY_BEARS, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .build();
    let wayfarer = s.find_on_battlefield(P0, &PALE_WAYFARER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, wayfarer, "protection from the color");
    let s = activate(
        &s,
        P0,
        wayfarer,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(!s.object(wayfarer).unwrap().tapped, "{{Q}} is a cost");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::Color,
            ..
        })
    ));
    let s = option(&s, P1, 3); // red
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "protected from red"
    );
}

/// Pale Wayfarer ruling: if it's untapped, you can't pay {Q}.
#[test]
fn pale_wayfarer_needs_to_be_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[PALE_WAYFARER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let wayfarer = s.find_on_battlefield(P0, &PALE_WAYFARER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, wayfarer, "protection from the color");
    assert!(
        activate(
            &s,
            P0,
            wayfarer,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Prison Term: "Enchanted creature can't attack or block, and its activated
/// abilities can't be activated."
#[test]
fn prison_term_locks_down_the_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, KITHKIN_SHIELDDARE])
        .attached(P0, &PRISON_TERM, P1, &KITHKIN_SHIELDDARE)
        .active_player(P1)
        .mana(P1, ManaType::White, 1)
        .build();
    let shielddare = s.find_on_battlefield(P1, &KITHKIN_SHIELDDARE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(try_declare_attack(&s, P1, &[shielddare], P0).is_err());
    let i = ability_index(&s, shielddare, "Target blocking creature");
    assert!(
        activate(
            &s,
            P1,
            shielddare,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

/// Prison Term: it can't block.
#[test]
fn prison_term_stops_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PRISON_TERM, P1, &GRIZZLY_BEARS)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
}

/// Prison Term: "Whenever a creature an opponent controls enters, you may
/// attach this Aura to that creature." Both branches; it moves from the
/// creature it's on (ruling).
#[test]
fn prison_term_moves_to_a_new_opposing_creature() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(P0, &PRISON_TERM, P1, &GRIZZLY_BEARS)
            .hand(P1, &[ELITE_VANGUARD])
            .mana(P1, ManaType::White, 1)
            .build()
    };
    let s = build();
    let aura = s.find_on_battlefield(P0, &PRISON_TERM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
    let s = resolve_top(&cast(&s, P1, &ELITE_VANGUARD, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let vanguard = s.find_on_battlefield(P1, &ELITE_VANGUARD).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(vanguard));

    let s = build();
    let aura = s.find_on_battlefield(P0, &PRISON_TERM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P1, &ELITE_VANGUARD, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
}

/// Prison Term: your own creatures entering don't trigger it.
#[test]
fn prison_term_ignores_your_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PRISON_TERM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[ELITE_VANGUARD])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ELITE_VANGUARD, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Resplendent Mentor: "White creatures you control have '{T}: You gain 1
/// life.'"
#[test]
fn resplendent_mentor_lets_white_creatures_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[RESPLENDENT_MENTOR, ELITE_VANGUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[ELITE_VANGUARD])
        .build();
    let vanguard = s.find_on_battlefield(P0, &ELITE_VANGUARD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &ELITE_VANGUARD).unwrap();
    assert!(!has_activated(&s, bears, "gain 1 life"));
    assert!(!has_activated(&s, theirs, "gain 1 life"));
    let i = ability_index(&s, vanguard, "You gain 1 life");
    let s = resolve_top(&activate(&s, P0, vanguard, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(s.object(vanguard).unwrap().tapped);
}

/// Rune-Cervin Rider: "Flying. {G/W}{G/W}: +1/+1 until end of turn."
#[test]
fn rune_cervin_rider_pumps_with_hybrid_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNE_CERVIN_RIDER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let rider = s.find_on_battlefield(P0, &RUNE_CERVIN_RIDER).unwrap();
    assert!(s.has_keyword(rider, Keyword::Flying));
    let i = ability_index(&s, rider, "+1/+1");
    let s = resolve_top(&activate(&s, P0, rider, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(3), Some(3)));
}

/// Safehold Sentry: "{2}{W}, {Q}: +0/+2 until end of turn."
#[test]
fn safehold_sentry_untaps_as_a_cost_and_toughens() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SAFEHOLD_SENTRY])
        .mana(P0, ManaType::White, 3)
        .build();
    let sentry = s.find_on_battlefield(P0, &SAFEHOLD_SENTRY).unwrap();
    let i = ability_index(&s, sentry, "+0/+2");
    let s = activate(&s, P0, sentry, i, vec![], Payment::from_pool()).unwrap();
    assert!(!s.object(sentry).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!((s.power(sentry), s.toughness(sentry)), (Some(2), Some(4)));

    // Untapped, {Q} can't be paid.
    let s = Scenario::new()
        .battlefield(P0, &[SAFEHOLD_SENTRY])
        .mana(P0, ManaType::White, 3)
        .build();
    let sentry = s.find_on_battlefield(P0, &SAFEHOLD_SENTRY).unwrap();
    assert!(activate(&s, P0, sentry, i, vec![], Payment::from_pool()).is_err());
}

/// Spectral Procession: three 1/1 white flying Spirits; payable with {W}{W}{W}
/// or with generic mana for any symbol.
#[test]
fn spectral_procession_makes_three_spirits() {
    let s = Scenario::new()
        .hand(P0, &[SPECTRAL_PROCESSION])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTRAL_PROCESSION,
        vec![],
        Payment::from_pool(),
    ));
    let spirits = spirits(&s);
    assert_eq!(spirits.len(), 3);
    for sp in spirits {
        assert!(s.has_keyword(sp, Keyword::Flying));
        assert_eq!((s.power(sp), s.toughness(sp)), (Some(1), Some(1)));
    }
}

#[test]
fn spectral_procession_can_be_paid_with_generic_mana() {
    let s = Scenario::new()
        .hand(P0, &[SPECTRAL_PROCESSION])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = s.find_in_hand(P0, &SPECTRAL_PROCESSION).unwrap();
    assert_eq!(s.characteristics(c).unwrap().mana_value(), 6);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTRAL_PROCESSION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(spirits(&s).len(), 3);
}

/// Strip Bare: "Destroy all Auras and Equipment attached to target
/// creature." Attachments on other creatures stay.
#[test]
fn strip_bare_destroys_auras_and_equipment_on_the_target() {
    let s = Scenario::new()
        .hand(P0, &[STRIP_BARE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .attached(P1, &SHORT_SWORD, P1, &GRIZZLY_BEARS)
        .attached(P1, &LEONIN_SCIMITAR, P1, &HILL_GIANT)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRIP_BARE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
    assert!(s.find_in_graveyard(P1, &SHORT_SWORD).is_some());
    assert!(s.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Twilight Shepherd: "When this creature enters, return to your hand all
/// cards in your graveyard that were put there from the battlefield this
/// turn."
#[test]
fn twilight_shepherd_returns_cards_put_there_from_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, TWILIGHT_SHEPHERD])
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[ELITE_VANGUARD])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 6)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWILIGHT_SHEPHERD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some(), "died this turn");
    assert!(
        s.find_in_graveyard(P0, &SHOCK).is_some(),
        "Shock came from the stack"
    );
    assert!(
        s.find_in_graveyard(P0, &ELITE_VANGUARD).is_some(),
        "older card stays"
    );
}

/// Twilight Shepherd: flying, vigilance and persist.
#[test]
fn twilight_shepherd_has_persist() {
    let s = Scenario::new()
        .battlefield(P0, &[TWILIGHT_SHEPHERD])
        .battlefield(P1, &[PLAINS])
        .build();
    let shepherd = s.find_on_battlefield(P0, &TWILIGHT_SHEPHERD).unwrap();
    assert!(
        s.has_keyword(shepherd, Keyword::Flying) && s.has_keyword(shepherd, Keyword::Vigilance)
    );
    assert!(s
        .abilities_of(shepherd)
        .iter()
        .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|x| x.contains("Persist")))));
}

/// Windbrisk Raptor: "Attacking creatures you control have lifelink."
#[test]
fn windbrisk_raptor_gives_attackers_lifelink() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINDBRISK_RAPTOR, HILL_GIANT])
        .battlefield(P1, &[ELITE_VANGUARD])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &ELITE_VANGUARD).unwrap();
    assert!(!s.has_keyword(giant, Keyword::Lifelink));
    let s = attack(&s, P0, &[giant], P1);
    assert!(s.has_keyword(giant, Keyword::Lifelink));
    assert!(!s.has_keyword(theirs, Keyword::Lifelink));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 23);
}

/// Woeleecher: "{W}, {T}: Remove a -1/-1 counter from target creature. If
/// you do, you gain 2 life."
#[test]
fn woeleecher_removes_a_counter_and_gains_life() {
    let build = |counters: u32| {
        Scenario::new()
            .battlefield(P0, &[WOELEECHER, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, counters)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let run = |s: GameState| {
        let leecher = s.find_on_battlefield(P0, &WOELEECHER).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let i = ability_index(&s, leecher, "Remove a -1/-1 counter");
        (
            resolve_top(
                &activate(
                    &s,
                    P0,
                    leecher,
                    i,
                    vec![Target::Object(bears)],
                    Payment::from_pool(),
                )
                .unwrap(),
            ),
            bears,
        )
    };
    let (s, bears) = run(build(1));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
    assert_eq!(s.player(P0).life, 22);
    let (s, _) = run(build(0));
    assert_eq!(s.player(P0).life, 20, "no counter, no life");
}
