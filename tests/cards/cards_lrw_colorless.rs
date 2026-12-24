//! Behaviour tests for the colorless Lorwyn (LRW) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Colfenor's Urn: exiles creatures with toughness 4 or greater that go to your
/// graveyard; with three or more, it's sacrificed at the end step and returns
/// them.
#[test]
fn colfenors_urn_exiles_big_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[COLFENORS_URN, OLD_GHASTBARK, GRIZZLY_BEARS])
        .hand(P0, &[HEROS_DOWNFALL, HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let big = s.find_on_battlefield(P0, &OLD_GHASTBARK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none(), "toughness 2: no trigger");
    let s = settle(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(big)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &OLD_GHASTBARK).is_none());
    assert!(!exiled_owned_by(&s, P0).is_empty());
}

#[test]
fn colfenors_urn_returns_three_exiled_creatures_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[COLFENORS_URN, OLD_GHASTBARK, OLD_GHASTBARK, OLD_GHASTBARK],
        )
        .hand(P0, &[HEROS_DOWNFALL, HEROS_DOWNFALL, HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 9)
        .build();
    let mut s = s;
    for _ in 0..3 {
        let victim = s.find_on_battlefield(P0, &OLD_GHASTBARK).unwrap();
        s = settle(&cast(
            &s,
            P0,
            &HEROS_DOWNFALL,
            vec![Target::Object(victim)],
            Payment::from_pool(),
        ));
        s = option(&s, P0, 1);
    }
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &COLFENORS_URN).is_none(),
        "sacrificed"
    );
    assert_eq!(s.find_all_on_battlefield(P0, &OLD_GHASTBARK).len(), 3);
}

/// Deathrender: "Equipped creature gets +2/+2. Whenever equipped creature dies,
/// you may put a creature card from your hand onto the battlefield and attach
/// this Equipment to it. Equip {2}"
#[test]
fn deathrender_pumps_and_reattaches_to_a_cheated_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DEATHRENDER, P0, &GRIZZLY_BEARS)
        .hand(P0, &[HEROS_DOWNFALL, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let giant_card = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![giant_card]);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let dr = s.find_on_battlefield(P0, &DEATHRENDER).unwrap();
    assert_eq!(s.object(dr).unwrap().attached_to, Some(giant));
    assert_eq!(s.power(giant), Some(5));
}

#[test]
fn deathrender_may_put_nothing_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DEATHRENDER, P0, &GRIZZLY_BEARS)
        .hand(P0, &[HEROS_DOWNFALL, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let dr = s.find_on_battlefield(P0, &DEATHRENDER).unwrap();
    assert_eq!(s.object(dr).unwrap().attached_to, None);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

/// Dolmen Gate: prevent all combat damage that would be dealt to attacking
/// creatures you control.
#[test]
fn dolmen_gate_protects_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOLMEN_GATE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, giant, bear);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "no combat damage"
    );
    assert_eq!(
        s.object(giant).unwrap().damage,
        2,
        "the bear still deals damage"
    );
}

/// Dolmen Gate: blockers and opposing attackers aren't protected.
#[test]
fn dolmen_gate_doesnt_protect_blockers_or_opposing_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOLMEN_GATE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, bear, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "a blocker takes damage"
    );
}

/// Dolmen Gate: only combat damage is prevented.
#[test]
fn dolmen_gate_leaves_noncombat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOLMEN_GATE, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bear], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&act(&s, GameAction::pass(P1)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Herbal Poultice: {3}, sacrifice it: regenerate target creature.
#[test]
fn herbal_poultice_regenerates() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HERBAL_POULTICE, HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let poultice = bf(&s, P0, &HERBAL_POULTICE);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, poultice, "Regenerate target creature");
    let s = activate(
        &s,
        P0,
        poultice,
        i,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = pass_until_decision(&s);
    assert!(
        s.object(bf(&s, P0, &HILL_GIANT)).unwrap().tapped,
        "regenerated"
    );
    assert!(s.find_in_graveyard(P0, &HERBAL_POULTICE).is_some());
}

/// Moonglove Extract: sacrifice it: 2 damage to any target.
#[test]
fn moonglove_extract_deals_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONGLOVE_EXTRACT])
        .build();
    let m = bf(&s, P0, &MOONGLOVE_EXTRACT);
    let i = ability_index(&s, m, "2 damage to any target");
    let s = settle(&activate(&s, P0, m, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &MOONGLOVE_EXTRACT).is_some());
}

/// Rings of Brighthearth: whenever you activate an ability that isn't a mana
/// ability, you may pay {2} to copy it, with new targets if you like.
#[test]
fn rings_of_brighthearth_copies_an_activated_ability() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[RINGS_OF_BRIGHTHEARTH, GOLDMEADOW_HARRIER])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
            .mana(P0, ManaType::White, 3)
            .build();
        let harrier = bf(&s, P0, &GOLDMEADOW_HARRIER);
        let bear = bf(&s, P1, &GRIZZLY_BEARS);
        let cub = bf(&s, P1, &BEAR_CUB);
        let i = ability_index(&s, harrier, "Tap target creature");
        let s = activate(
            &s,
            P0,
            harrier,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = pass_until_decision(&s);
        let s = pay(&s, P0, pay_it.then(Payment::from_pool));
        let s = if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            })
        ) {
            choose_targets(&s, P0, vec![Target::Object(cub)])
        } else {
            s
        };
        let s = settle(&s);
        assert!(s.object(bear).unwrap().tapped);
        assert_eq!(
            s.object(cub).unwrap().tapped,
            pay_it,
            "the copy's new target"
        );
    }
}

/// Rings of Brighthearth: mana abilities aren't copied.
#[test]
fn rings_of_brighthearth_ignores_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[RINGS_OF_BRIGHTHEARTH, ELVISH_HARBINGER])
        .build();
    let h = bf(&s, P0, &ELVISH_HARBINGER);
    let s = activate_for_mana(&s, P0, h, 1, Payment::default(), ManaType::Blue).unwrap();
    assert!(s.stack.is_empty());
}

/// Runed Stalactite: equipped creature gets +1/+1 and is every creature type.
#[test]
fn runed_stalactite_equips_and_gives_every_type() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNED_STALACTITE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let r = bf(&s, P0, &RUNED_STALACTITE);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, r, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(3));
    let c = s.characteristics(bear).unwrap();
    assert!(c.has_subtype("Goblin") && c.has_subtype("Merfolk") && c.has_subtype("Giant"));
}

/// Thorn of Amethyst: noncreature spells cost {1} more to cast (any player).
#[test]
fn thorn_of_amethyst_taxes_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THORN_OF_AMETHYST])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "needs {{1}}{{R}}"
    );
    let s2 = Scenario::new()
        .battlefield(P0, &[THORN_OF_AMETHYST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(
        try_cast(
            &s2,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s3 = Scenario::new()
        .battlefield(P0, &[THORN_OF_AMETHYST])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(
        try_cast(&s3, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok(),
        "creatures unaffected"
    );
    let s4 = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THORN_OF_AMETHYST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s4,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's too"
    );
}

/// Thousand-Year Elixir: you may activate abilities of creatures you control
/// as though they had haste; {1}, {T}: untap target creature.
#[test]
fn thousand_year_elixir_lets_new_creatures_use_tap_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUSAND_YEAR_ELIXIR])
        .hand(P0, &[GOLDMEADOW_HARRIER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &GOLDMEADOW_HARRIER,
        vec![],
        Payment::from_pool(),
    ));
    let h = bf(&s, P0, &GOLDMEADOW_HARRIER);
    let i = ability_index(&s, h, "Tap target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.object(bear).unwrap().tapped,
        "summoning-sick, but it can {{T}}"
    );
}

/// Thousand-Year Elixir: without it, a new creature can't.
#[test]
fn without_the_elixir_a_new_creature_cant_tap() {
    let s = Scenario::new()
        .hand(P0, &[GOLDMEADOW_HARRIER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &GOLDMEADOW_HARRIER,
        vec![],
        Payment::from_pool(),
    ));
    let h = bf(&s, P0, &GOLDMEADOW_HARRIER);
    let i = ability_index(&s, h, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Thousand-Year Elixir: {1}, {T}: untap target creature.
#[test]
fn thousand_year_elixir_untaps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUSAND_YEAR_ELIXIR])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let e = bf(&s, P0, &THOUSAND_YEAR_ELIXIR);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, e, "Untap target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(bear).unwrap().tapped);
}

/// Wanderer's Twig: {1}, sacrifice it: search for a basic land card.
#[test]
fn wanderers_twig_fetches_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERERS_TWIG])
        .library(P0, &[STRIP_MINE, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = bf(&s, P0, &WANDERERS_TWIG);
    let i = ability_index(&s, t, "Search your library");
    let s = resolve_top(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "only the basic Forest");
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &WANDERERS_TWIG).is_some());
}

/// Twinning Glass: casts a spell from your hand free if it has the same
/// name as a spell cast this turn (it has left the stack); only one.
#[test]
fn twinning_glass_casts_a_copy_of_a_spell_cast_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TWINNING_GLASS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let glass = s.find_on_battlefield(P0, &TWINNING_GLASS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&activate(&s, P0, glass, 0, vec![], Payment::from_pool()).unwrap());
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "the other Bolt, not the Shock");
    let s = choose(&s, P0, candidates.clone());
    // Rule 608.2g: cast as it resolves, free.
    let s = cast_from(&s, P0, candidates[0], vec![Target::Player(P1)], free()).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}
