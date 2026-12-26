//! Behaviour tests for the white Invasion (INV) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn cards_01_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_01_pool() -> Payment {
    Payment::from_pool()
}

fn cards_01_kicked() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Activates the ability whose text has `fragment` and resolves the stack.
fn cards_01_run(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, cards_01_pool()).map(|s| resolve_stack(&s))
}

fn cards_01_mana(mut s: Scenario, p: PlayerId, mana: &[(ManaType, u32)]) -> Scenario {
    for (m, n) in mana {
        s = s.mana(p, *m, *n);
    }
    s
}

fn cards_01_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

#[test]
fn alabaster_leech_makes_only_your_white_spells_cost_more() {
    let go = |w: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[ALABASTER_LEECH])
            .hand(P0, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::White, w)
            .build();
        try_cast(&s, P0, &SAVANNAH_LIONS, vec![], cards_01_pool())
    };
    assert!(go(1).is_err());
    assert!(go(2).is_ok());
    // A green spell, and the opponent's white spell, cost the same.
    let s = Scenario::new()
        .battlefield(P0, &[ALABASTER_LEECH])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &LLANOWAR_ELVES, vec![], cards_01_pool()).is_ok());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ALABASTER_LEECH])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .build();
    assert!(try_cast(&s, P1, &SAVANNAH_LIONS, vec![], cards_01_pool()).is_ok());
}

#[test]
fn ardent_soldier_gets_a_counter_only_when_kicked() {
    for (kick, pt) in [(false, (1, 2)), (true, (2, 3))] {
        let s = Scenario::new()
            .hand(P0, &[ARDENT_SOLDIER])
            .mana(P0, ManaType::White, 4)
            .build();
        let payment = if kick {
            cards_01_kicked()
        } else {
            cards_01_pool()
        };
        let s = resolve_top(&cast(&s, P0, &ARDENT_SOLDIER, vec![], payment));
        let soldier = cards_01_on(&s, P0, &ARDENT_SOLDIER);
        assert_eq!(cards_01_pt(&s, soldier), pt);
        assert!(s.has_keyword(soldier, Keyword::Vigilance));
    }
}

#[test]
fn benalish_lancer_kicked_has_two_counters_and_first_strike() {
    for (kick, pt) in [(false, (2, 2)), (true, (4, 4))] {
        let s = Scenario::new()
            .hand(P0, &[BENALISH_LANCER])
            .mana(P0, ManaType::White, 6)
            .build();
        let payment = if kick {
            cards_01_kicked()
        } else {
            cards_01_pool()
        };
        let s = resolve_top(&cast(&s, P0, &BENALISH_LANCER, vec![], payment));
        let lancer = cards_01_on(&s, P0, &BENALISH_LANCER);
        assert_eq!(cards_01_pt(&s, lancer), pt);
        assert_eq!(s.has_keyword(lancer, Keyword::FirstStrike), kick);
    }
}

#[test]
fn benalish_emissary_destroys_a_land_only_when_kicked() {
    let start = || {
        cards_01_mana(
            Scenario::new()
                .hand(P0, &[BENALISH_EMISSARY])
                .battlefield(P0, &[PLAINS])
                .battlefield(P1, &[FOREST, GRIZZLY_BEARS]),
            P0,
            &[(ManaType::White, 4), (ManaType::Green, 1)],
        )
        .build()
    };
    let s = start();
    let s = resolve_top(&cast(&s, P0, &BENALISH_EMISSARY, vec![], cards_01_kicked()));
    let forest = cards_01_on(&s, P1, &FOREST);
    let bears = cards_01_on(&s, P1, &GRIZZLY_BEARS);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());

    let s = start();
    let s = resolve_stack(&cast(&s, P0, &BENALISH_EMISSARY, vec![], cards_01_pool()));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

#[test]
fn benalish_heralds_draw_with_blue_mana_only() {
    let start = |m: ManaType| {
        Scenario::new()
            .battlefield(P0, &[BENALISH_HERALDS])
            .unknown_library(P0, 2)
            .mana(P0, m, 4)
            .build()
    };
    let s = start(ManaType::White);
    let heralds = cards_01_on(&s, P0, &BENALISH_HERALDS);
    assert!(cards_01_run(&s, P0, heralds, "Draw a card", vec![]).is_err());
    let s = start(ManaType::Blue);
    let heralds = cards_01_on(&s, P0, &BENALISH_HERALDS);
    let s = cards_01_run(&s, P0, heralds, "Draw a card", vec![]).unwrap();
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.object(heralds).unwrap().tapped);
}

#[test]
fn benalish_trapper_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BENALISH_TRAPPER])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let trapper = cards_01_on(&s, P0, &BENALISH_TRAPPER);
    let forest = cards_01_on(&s, P1, &FOREST);
    let bears = cards_01_on(&s, P1, &GRIZZLY_BEARS);
    assert!(cards_01_run(&s, P0, trapper, "Tap target", vec![Target::Object(forest)]).is_err());
    let s = cards_01_run(&s, P0, trapper, "Tap target", vec![Target::Object(bears)]).unwrap();
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn blinding_light_taps_only_nonwhite_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BLINDING_LIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        // Lightning Helix's colours on a creature: white and another.
        .battlefield(P1, &[SAVANNAH_LIONS, BOROS_RECKONER, HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &BLINDING_LIGHT, vec![], cards_01_pool()));
    let tapped = |p, c: OracleId| s.object(cards_01_on(&s, p, &c)).unwrap().tapped;
    assert!(tapped(P0, GRIZZLY_BEARS.clone()));
    assert!(tapped(P1, HILL_GIANT.clone()));
    assert!(!tapped(P1, SAVANNAH_LIONS.clone()));
    assert!(!tapped(P1, BOROS_RECKONER.clone()));
}

#[test]
fn capashen_unicorn_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPASHEN_UNICORN])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let unicorn = cards_01_on(&s, P0, &CAPASHEN_UNICORN);
    let bears = cards_01_on(&s, P1, &GRIZZLY_BEARS);
    let ring = cards_01_on(&s, P1, &SOL_RING);
    assert!(cards_01_run(&s, P0, unicorn, "Destroy", vec![Target::Object(bears)]).is_err());
    let s = cards_01_run(&s, P0, unicorn, "Destroy", vec![Target::Object(ring)]).unwrap();
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P0, &CAPASHEN_UNICORN).is_none());
}

#[test]
fn acolytes_have_and_give_protection_from_their_colour() {
    let s = Scenario::new()
        .battlefield(P0, &[CRIMSON_ACOLYTE, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let acolyte = cards_01_on(&s, P0, &CRIMSON_ACOLYTE);
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    let bolt_at = |s: &GameState, t: ObjectId| {
        try_cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(t)],
            cards_01_pool(),
        )
    };
    assert!(bolt_at(&s, acolyte).is_err());
    assert!(bolt_at(&s, bears).is_ok());
    let s = cards_01_run(
        &s,
        P0,
        acolyte,
        "gains protection",
        vec![Target::Object(bears)],
    )
    .unwrap();
    assert!(bolt_at(&s, bears).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[OBSIDIAN_ACOLYTE, GRIZZLY_BEARS])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let acolyte = cards_01_on(&s, P0, &OBSIDIAN_ACOLYTE);
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    let blade = |s: &GameState, t: ObjectId| {
        try_cast(s, P0, &DOOM_BLADE, vec![Target::Object(t)], cards_01_pool())
    };
    assert!(blade(&s, acolyte).is_err());
    assert!(blade(&s, bears).is_ok());
    let s = cards_01_run(
        &s,
        P0,
        acolyte,
        "gains protection",
        vec![Target::Object(bears)],
    )
    .unwrap();
    assert!(blade(&s, bears).is_err());
}

#[test]
fn crusading_knight_counts_only_the_opponents_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUSADING_KNIGHT, SWAMP])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, FOREST])
        .hand(P1, &[DOOM_BLADE])
        .mana(P1, ManaType::Black, 2)
        .active_player(P1)
        .build();
    let knight = cards_01_on(&s, P0, &CRUSADING_KNIGHT);
    assert_eq!(cards_01_pt(&s, knight), (5, 5));
    assert!(
        try_cast(
            &s,
            P1,
            &DOOM_BLADE,
            vec![Target::Object(knight)],
            cards_01_pool()
        )
        .is_err()
    );
}

#[test]
fn dismantling_blow_draws_two_only_when_kicked() {
    for (kick, drawn) in [(false, 0), (true, 2)] {
        let s = Scenario::new()
            .hand(P0, &[DISMANTLING_BLOW])
            .battlefield(P1, &[SOL_RING])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 3)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let ring = cards_01_on(&s, P1, &SOL_RING);
        let payment = if kick {
            cards_01_kicked()
        } else {
            cards_01_pool()
        };
        let s = resolve_stack(&cast(
            &s,
            P0,
            &DISMANTLING_BLOW,
            vec![Target::Object(ring)],
            payment,
        ));
        assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

#[test]
fn dismantling_blow_draws_nothing_without_a_legal_target() {
    let s = Scenario::new()
        .hand(P0, &[DISMANTLING_BLOW, DISMANTLING_BLOW])
        .battlefield(P1, &[SOL_RING])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let ring = cards_01_on(&s, P1, &SOL_RING);
    let s = cast(
        &s,
        P0,
        &DISMANTLING_BLOW,
        vec![Target::Object(ring)],
        cards_01_kicked(),
    );
    let s = cast(
        &s,
        P0,
        &DISMANTLING_BLOW,
        vec![Target::Object(ring)],
        cards_01_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn dismantling_blow_draws_even_if_the_target_survives() {
    let s = Scenario::new()
        .hand(P0, &[DISMANTLING_BLOW])
        .battlefield(P1, &[DARKSTEEL_RELIC])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let relic = cards_01_on(&s, P1, &DARKSTEEL_RELIC);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISMANTLING_BLOW,
        vec![Target::Object(relic)],
        cards_01_kicked(),
    ));
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_RELIC).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn glimmering_angel_shroud_fizzles_a_spell_aimed_at_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GLIMMERING_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = cards_01_on(&s, P0, &GLIMMERING_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        cards_01_pool(),
    );
    let s = cards_01_run(&s, P0, angel, "shroud", vec![]).unwrap();
    assert!(s.has_keyword(angel, Keyword::Shroud));
    assert!(s.find_on_battlefield(P0, &GLIMMERING_ANGEL).is_some());
    assert!(s.stack.is_empty());
}

#[test]
fn liberate_returns_your_creature_at_the_next_end_step() {
    let s = Scenario::new()
        .hand(P0, &[LIBERATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = cards_01_on(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &LIBERATE,
            vec![Target::Object(giant)],
            cards_01_pool()
        )
        .is_err()
    );
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIBERATE,
        vec![Target::Object(bears)],
        cards_01_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = through_end_step(&s);
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(cards_01_pt(&s, bears), (2, 2));
}

#[test]
fn orims_touch_prevents_two_or_four_damage() {
    for (kick, life) in [(false, 19), (true, 20)] {
        let s = Scenario::new()
            .hand(P0, &[ORIMS_TOUCH, LIGHTNING_BOLT])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Red, 1)
            .build();
        let payment = if kick {
            cards_01_kicked()
        } else {
            cards_01_pool()
        };
        let s = resolve_stack(&cast(
            &s,
            P0,
            &ORIMS_TOUCH,
            vec![Target::Player(P1)],
            payment,
        ));
        let s = resolve_stack(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            cards_01_pool(),
        ));
        assert_eq!(s.player(P1).life, life);
    }
}

#[test]
fn orims_touch_shields_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ORIMS_TOUCH, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ORIMS_TOUCH,
        vec![Target::Object(bears)],
        cards_01_pool(),
    ));
    // One damage gets through: the 2/2 survives.
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        cards_01_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

#[test]
fn pledge_of_loyalty_protects_from_the_colours_of_your_permanents() {
    // P0's Aura on P1's creature: P0's colours count, not P1's.
    let start = |mine: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .attached(P0, &PLEDGE_OF_LOYALTY, P1, &GRIZZLY_BEARS)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let bolt = |s: &GameState| {
        let bears = cards_01_on(s, P1, &GRIZZLY_BEARS);
        try_cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            cards_01_pool(),
        )
    };
    // P1's red creature doesn't count.
    assert!(bolt(&start(&[])).is_ok());
    let s = start(&[BOROS_RECKONER]);
    assert!(bolt(&s).is_err());
    // The white Aura isn't removed by the protection from white.
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &PLEDGE_OF_LOYALTY).is_some());
}

#[test]
fn rampant_elephant_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMPANT_ELEPHANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let elephant = cards_01_on(&s, P0, &RAMPANT_ELEPHANT);
    let bears = cards_01_on(&s, P1, &GRIZZLY_BEARS);
    let s = cards_01_run(&s, P0, elephant, "blocks", vec![Target::Object(bears)]).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[elephant], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, elephant)]).is_ok());
}

#[test]
fn restrain_prevents_the_attackers_combat_damage_and_draws() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P1, &[RESTRAIN])
        .unknown_library(P1, 2)
        .mana(P1, ManaType::White, 3)
        .build();
    let giant = cards_01_on(&s, P0, &HILL_GIANT);
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[giant], P1);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &RESTRAIN,
            vec![Target::Object(bears)],
            cards_01_pool()
        )
        .is_err()
    );
    let s = resolve_stack(&cast(
        &s,
        P1,
        &RESTRAIN,
        vec![Target::Object(giant)],
        cards_01_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn rewards_of_diversity_gains_four_for_an_opponents_multicolored_spell() {
    let start = |caster: PlayerId| {
        Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[REWARDS_OF_DIVERSITY])
            .hand(caster, &[LIGHTNING_HELIX, SHOCK])
            .mana(caster, ManaType::Red, 2)
            .mana(caster, ManaType::White, 1)
            .build()
    };
    let go = |caster: PlayerId, card: &OracleId| {
        let s = start(caster);
        let s = cast(
            &s,
            caster,
            card,
            vec![Target::Player(caster)],
            cards_01_pool(),
        );
        resolve_stack(&s).player(P0).life
    };
    assert_eq!(go(P1, &LIGHTNING_HELIX), 24);
    assert_eq!(go(P1, &SHOCK), 20);
    // Your own multicolored spell: only Lightning Helix's 3 damage and 3 life.
    assert_eq!(go(P0, &LIGHTNING_HELIX), 20);
}

#[test]
fn rout_has_flash_for_two_more() {
    let start = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::Upkeep)
            .hand(P0, &[ROUT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[DRUDGE_SKELETONS])
            .mana(P0, ManaType::White, 7)
            .mana(P1, ManaType::Black, 1)
            .build()
    };
    let s = start();
    let skeletons = cards_01_on(&s, P1, &DRUDGE_SKELETONS);
    // Regenerate the Skeletons first: Rout ignores the shield.
    let s = cards_01_run(&s, P1, skeletons, "Regenerate", vec![]).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &ROUT, vec![], cards_01_pool()).is_err());
    let flashed = Payment {
        additional: vec![AdditionalCost::FlashSurcharge],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, &ROUT, vec![], flashed));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn rout_at_sorcery_speed_costs_five() {
    let s = Scenario::new()
        .hand(P0, &[ROUT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_stack(&cast(&s, P0, &ROUT, vec![], cards_01_pool()));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn shackles_keeps_a_creature_tapped_and_returns_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[SHACKLES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = cards_01_on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHACKLES,
        vec![Target::Object(bears)],
        cards_01_pool(),
    ));
    // Ruling: it doesn't tap the creature.
    assert!(!s.object(bears).unwrap().tapped);

    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .attached(P0, &SHACKLES, P1, &GRIZZLY_BEARS)
        .unknown_library(P1, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = cards_01_on(&s, P1, &GRIZZLY_BEARS);
    let aura = cards_01_on(&s, P0, &SHACKLES);
    let returned = cards_01_run(&s, P0, aura, "Return this Aura", vec![]).unwrap();
    assert!(returned.find_in_hand(P0, &SHACKLES).is_some());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn strength_of_unity_counts_your_basic_land_types() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS, ISLAND, FOREST])
        .battlefield(P1, &[SWAMP, MOUNTAIN])
        .attached(P0, &STRENGTH_OF_UNITY, P0, &GRIZZLY_BEARS)
        .build();
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(cards_01_pt(&s, bears), (5, 5));
}

#[test]
fn sunscape_apprentice_pumps_or_puts_your_creature_on_top() {
    let start = |m: ManaType| {
        Scenario::new()
            .battlefield(P0, &[SUNSCAPE_APPRENTICE, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, m, 1)
            .build()
    };
    let s = start(ManaType::Green);
    let apprentice = cards_01_on(&s, P0, &SUNSCAPE_APPRENTICE);
    let giant = cards_01_on(&s, P1, &HILL_GIANT);
    let s = cards_01_run(&s, P0, apprentice, "+1/+1", vec![Target::Object(giant)]).unwrap();
    assert_eq!(cards_01_pt(&s, giant), (4, 4));

    let s = start(ManaType::Blue);
    let apprentice = cards_01_on(&s, P0, &SUNSCAPE_APPRENTICE);
    let giant = cards_01_on(&s, P1, &HILL_GIANT);
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    assert!(cards_01_run(&s, P0, apprentice, "on top", vec![Target::Object(giant)]).is_err());
    let s = cards_01_run(&s, P0, apprentice, "on top", vec![Target::Object(bears)]).unwrap();
    assert_eq!(
        find_in_library(&s, P0, &GRIZZLY_BEARS),
        s.player(P0).library.first().copied()
    );
}

#[test]
fn sunscape_master_pumps_your_creatures_or_bounces() {
    let start = |m: ManaType| {
        Scenario::new()
            .battlefield(P0, &[SUNSCAPE_MASTER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SAVANNAH_LIONS])
            .mana(P0, m, 2)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = start(ManaType::Green);
    let master = cards_01_on(&s, P0, &SUNSCAPE_MASTER);
    let s = cards_01_run(&s, P0, master, "+2/+2", vec![]).unwrap();
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_01_on(&s, P1, &HILL_GIANT);
    assert_eq!(cards_01_pt(&s, bears), (4, 4));
    assert_eq!(cards_01_pt(&s, giant), (3, 3));
    // Ruling: only creatures you control as it resolves.
    let s = resolve_stack(&cast(&s, P0, &SAVANNAH_LIONS, vec![], cards_01_pool()));
    let lions = cards_01_on(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(cards_01_pt(&s, lions), (2, 1));

    let s = start(ManaType::Blue);
    let master = cards_01_on(&s, P0, &SUNSCAPE_MASTER);
    let giant = cards_01_on(&s, P1, &HILL_GIANT);
    let s = cards_01_run(&s, P0, master, "owner's hand", vec![Target::Object(giant)]).unwrap();
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

#[test]
fn teferis_care_sacrifices_an_enchantment_to_destroy_one() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERIS_CARE])
        .battlefield(P1, &[GLORIOUS_ANTHEM, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let care = s.find_on_battlefield(P0, &TEFERIS_CARE).unwrap();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, care, "Destroy target enchantment");
    assert!(
        activate(
            &s,
            P0,
            care,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    // The only enchantment it controls is itself: sacrificing it pays.
    let s = activate(
        &s,
        P0,
        care,
        i,
        vec![Target::Object(anthem)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(care)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &TEFERIS_CARE).is_none());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn teferis_care_counters_only_enchantment_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TEFERIS_CARE])
        .hand(P1, &[GLORIOUS_ANTHEM, BEAR_CUB])
        .mana(P1, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let care = s.find_on_battlefield(P0, &TEFERIS_CARE).unwrap();
    let i = ability_index(&s, care, "Counter target enchantment");
    let s = cast(&s, P1, &GLORIOUS_ANTHEM, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = activate(
        &s,
        P0,
        care,
        i,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(s.stack.is_empty());
}

#[test]
fn wayfaring_giant_counts_basic_land_types() {
    let s = Scenario::new()
        .battlefield(P0, &[WAYFARING_GIANT, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[SWAMP, MOUNTAIN])
        .build();
    let giant = s.find_on_battlefield(P0, &WAYFARING_GIANT).unwrap();
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(5)));
    let s = Scenario::new().battlefield(P0, &[WAYFARING_GIANT]).build();
    let giant = s.find_on_battlefield(P0, &WAYFARING_GIANT).unwrap();
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(3)));
}

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn colours_activate(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    resolve_top(&activate(s, P0, source, i, targets, Payment::from_pool()).unwrap())
}

#[test]
fn ruham_djinn_shrinks_while_its_color_is_most_common_or_tied() {
    let size = |own: usize, other: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[RUHAM_DJINN, FOREST])
            .battlefield(P1, &vec![WHITE_KNIGHT; own])
            .battlefield(P1, &vec![HILL_GIANT; other])
            .build();
        let djinn = colours_on(&s, P0, &RUHAM_DJINN);
        (s.power(djinn).unwrap(), s.toughness(djinn).unwrap())
    };
    assert_eq!(size(0, 0), (3, 3), "itself counts");
    assert_eq!(size(0, 1), (3, 3), "tied");
    assert_eq!(size(0, 2), (5, 5));
    assert_eq!(size(1, 2), (3, 3));
}

#[test]
fn ruham_djinn_without_its_color_is_unaffected_unless_white_is_common() {
    // Made green: no white permanent is left.
    let s = Scenario::new()
        .battlefield(P0, &[RUHAM_DJINN, DISTORTING_LENS])
        .build();
    let djinn = colours_on(&s, P0, &RUHAM_DJINN);
    let lens = colours_on(&s, P0, &DISTORTING_LENS);
    let s = colours_activate(&s, lens, "becomes", vec![Target::Object(djinn)]);
    let s = option(&s, P0, 4);
    assert_eq!(s.power(djinn), Some(5));
}

fn colours_sphere(mana: ManaType) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[PROTECTIVE_SPHERE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, WATCHWOLF])
        .mana(P0, mana, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let sphere = colours_on(&s, P0, &PROTECTIVE_SPHERE);
    colours_activate(&s, sphere, "Prevent", vec![])
}

#[test]
fn protective_sphere_prevents_damage_from_a_source_of_the_manas_color() {
    let s = colours_sphere(ManaType::Green);
    let [giant, bears, wolf] =
        [HILL_GIANT, GRIZZLY_BEARS, WATCHWOLF].map(|c| colours_on(&s, P1, &c));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => assert!(candidates.len() == 2 && !candidates.contains(&giant)),
        other => panic!("expected the choice of a source, got {other:?}"),
    }
    let s = choose(&s, P0, vec![wolf]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears, wolf], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // 1 life paid and 2 from the Bears.
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn protective_sphere_with_colorless_mana_prevents_nothing() {
    let s = colours_sphere(ManaType::Colorless);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 19);
}

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

/// Runs the game until an effect asks for a choice.
fn choices_asked(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    })
}

/// Who chooses, and among which objects.
fn choices_candidates(s: &GameState) -> (PlayerId, Vec<ObjectId>) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => (*player, candidates.clone()),
        other => panic!("expected a choice of objects, got {other:?}"),
    }
}

// ----- Death or Glory -----

/// Rulings and rule 700.3: you separate the creature cards in your graveyard
/// (no others), the opponent chooses the pile to exile, and the other
/// returns; piles may be empty.
#[test]
fn death_or_glory_exiles_the_pile_the_opponent_chooses() {
    let s = pool_for(Scenario::new(), P0, "{4}{W}")
        .hand(P0, &[DEATH_OR_GLORY])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .graveyard(P1, &[GIANT_SPIDER])
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choices_cast(&s, &DEATH_OR_GLORY, vec![]);
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::SeparatePiles { cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("P0 separates, got {:?}", s.pending);
    };
    assert_eq!(cards.len(), 3);
    let split = choose(&s, P0, vec![angel]);
    let s = option(&split, P1, 0);
    assert!(s.pending.is_none());
    exiled(&s, &SERRA_ANGEL);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &GIANT_SPIDER).is_some());
    let s = option(&split, P1, 1);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    exiled(&s, &GRIZZLY_BEARS);
    exiled(&s, &HILL_GIANT);
}

// ----- Fight or Flight -----

/// Rulings: that player chooses the pile whose creatures can attack; one
/// that arrives later in the combat was in neither pile, so it can't.
#[test]
fn fight_or_flight_lets_only_the_chosen_pile_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FIGHT_OR_FLIGHT, GIANT_SPIDER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (bears, giant) = (
        choices_on(&s, P1, &GRIZZLY_BEARS),
        choices_on(&s, P1, &HILL_GIANT),
    );
    let s = choose(&choices_asked(&s), P0, vec![bears]);
    let s = option(&s, P1, 0);
    let late = Scenario::new().battlefield(P1, &[SERRA_ANGEL]).add_to(&s);
    let angel = choices_on(&late, P1, &SERRA_ANGEL);
    let late = to_declare_attackers(&late);
    assert!(try_declare_attack(&late, P1, &[giant], P0).is_err());
    assert!(try_declare_attack(&late, P1, &[angel], P0).is_err());
    assert!(try_declare_attack(&late, P1, &[bears], P0).is_ok());
}

/// "On each opponent's turn": not yours.
#[test]
fn fight_or_flight_leaves_your_own_turn_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[FIGHT_OR_FLIGHT, GRIZZLY_BEARS])
        .build();
    let bears = choices_on(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
}

/// Ruling: with two of them, only a creature in both chosen piles can attack.
#[test]
fn fight_or_flight_twice_needs_both_piles() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FIGHT_OR_FLIGHT, FIGHT_OR_FLIGHT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .build();
    let on = |c: &OracleId| choices_on(&s, P1, c);
    let (bears, giant, angel) = (on(&GRIZZLY_BEARS), on(&HILL_GIANT), on(&SERRA_ANGEL));
    let s = choose(&choices_asked(&s), P0, vec![bears, giant]);
    let s = option(&s, P1, 0);
    let s = choose(&choices_asked(&s), P0, vec![giant, angel]);
    let s = to_declare_attackers(&option(&s, P1, 0));
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[angel], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
}

// ----- Global Ruin -----

/// Rulings: a land of two types may be chosen for one or for both; every
/// land not chosen is sacrificed, ones without a basic land type included.
#[test]
fn global_ruin_keeps_one_land_of_each_basic_type() {
    let s = pool_for(Scenario::new(), P0, "{4}{W}")
        .hand(P0, &[GLOBAL_RUIN])
        .battlefield(P0, &[TUNDRA, PLAINS, ISLAND, GEMSTONE_MINE, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, FOREST, SWAMP])
        .build();
    let (tundra, plains, island) = (
        choices_on(&s, P0, &TUNDRA),
        choices_on(&s, P0, &PLAINS),
        choices_on(&s, P0, &ISLAND),
    );
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = choices_cast(&s, &GLOBAL_RUIN, vec![]);
    assert_prompt_from_catalog("a Plains", &s);
    let asked = mtg_engine::queries::pending_description(&s).unwrap();
    assert!(asked.text.contains("Plains"), "{}", asked.text);
    let (who, mut lands) = choices_candidates(&s);
    lands.sort();
    let mut both = vec![tundra, plains];
    both.sort();
    assert_eq!((who, lands), (P0, both));
    let finish = |s: &GameState| {
        let s = choose(s, P1, vec![forests[0]]);
        assert!(s.pending.is_none());
        assert_eq!(s.find_all_on_battlefield(P1, &FOREST), vec![forests[0]]);
        assert!(s.find_on_battlefield(P1, &SWAMP).is_some());
        assert!(s.find_on_battlefield(P0, &GEMSTONE_MINE).is_none());
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
        s
    };
    // Tundra as both: the basics go.
    let both = choose(&choose(&s, P0, vec![tundra]), P0, vec![tundra]);
    let both = finish(&both);
    assert!(both.battlefield.contains(&tundra));
    assert!(!both.battlefield.contains(&plains) && !both.battlefield.contains(&island));
    // One land each.
    let each = finish(&choose(&choose(&s, P0, vec![plains]), P0, vec![tundra]));
    assert!(each.battlefield.contains(&tundra) && each.battlefield.contains(&plains));
    assert!(!each.battlefield.contains(&island));
}

// ----- Winnow -----

/// Destroyed only with another permanent of the same name on the
/// battlefield, whoever controls it; you draw either way.
#[test]
fn winnow_needs_another_permanent_with_that_name() {
    for (others, destroyed) in [(vec![GRIZZLY_BEARS], true), (vec![HILL_GIANT], false)] {
        let s = pool_for(Scenario::new(), P0, "{1}{W}")
            .hand(P0, &[WINNOW])
            .unknown_library(P0, 2)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &others)
            .build();
        let bears = choices_on(&s, P1, &GRIZZLY_BEARS);
        let s = choices_cast(&s, &WINNOW, vec![Target::Object(bears)]);
        assert_eq!(!s.battlefield.contains(&bears), destroyed);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert!(
            others
                .iter()
                .all(|c| s.find_on_battlefield(P0, c).is_some())
        );
    }
}

/// Pays from the pool, kicked with the kickers at these positions.
fn costs_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn costs_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    let c = s.characteristics(id).unwrap();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// Atalya, Samite Master: X is paid with white mana only, whichever mode.
#[test]
fn costs_atalya_prevents_or_gains_x() {
    let board = |white: u32, red: u32| {
        Scenario::new()
            .battlefield(P0, &[ATALYA_SAMITE_MASTER, BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::White, white)
            .mana(P0, ManaType::Red, red)
            .build()
    };
    let go = |s: &GameState, mode: usize, targets: Vec<Target>, x: u32| {
        let atalya = s.find_on_battlefield(P0, &ATALYA_SAMITE_MASTER).unwrap();
        apply(
            s,
            GameAction::activate(P0, atalya, 0)
                .mode(mode)
                .targets(targets)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = board(2, 1);
    let bear = Target::Object(s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    assert!(
        go(&s, 1, vec![], 3).is_err(),
        "the red mana can't pay for X"
    );
    assert!(go(&s, 0, vec![bear], 3).is_err());
    assert_eq!(
        resolve_top(&go(&s, 1, vec![], 2).unwrap()).player(P0).life,
        22
    );
    // Lightning Bolt's 3 less 2 leaves the 2/2 alive.
    let s = resolve_top(&go(&s, 0, vec![bear], 2).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![bear],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Prison Barricade: kicked, it's a 2/4 that can attack despite defender.
#[test]
fn costs_prison_barricade_attacks_if_kicked() {
    let enter = |kickers: &[usize]| {
        let s = Scenario::new()
            .hand(P0, &[PRISON_BARRICADE])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .mana(P0, ManaType::White, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &PRISON_BARRICADE,
            vec![],
            costs_kick(kickers),
        ));
        let wall = s.find_on_battlefield(P0, &PRISON_BARRICADE).unwrap();
        let size = costs_pt(&s, wall);
        assert!(s.has_keyword(wall, Keyword::Defender));
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::DeclareAttackers
        });
        (size, try_declare_attack(&s, P0, &[wall], P1).is_ok())
    };
    assert_eq!(enter(&[]), ((1, 3), false));
    assert_eq!(enter(&[0]), ((2, 4), true));
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// `p` (who has priority) casts the "{R}" spell `card` at `target`; it
/// resolves.
fn zap(s: &GameState, p: PlayerId, card: &OracleId, target: Target) -> GameState {
    resolve_stack(&cast(s, p, card, vec![target], Payment::from_pool()))
}

fn lands_of(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == p)
        .filter(|id| s.characteristics(*id).unwrap().is_land())
        .collect()
}

#[test]
fn harsh_judgment_turns_spells_of_the_chosen_color_on_their_controller() {
    let s = Scenario::new()
        .hand(P0, &[HARSH_JUDGMENT, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .battlefield(P1, &[PRODIGAL_SORCERER, MOGG_FANATIC])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &HARSH_JUDGMENT, vec![], Payment::from_pool()));
    let s = option(&s, P0, 3);
    // Your own spell's controller is you.
    let s = zap(&s, P0, &LIGHTNING_BOLT, Target::Player(P0));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
    let pass = |s: &GameState| act(s, GameAction::pass(P0));
    let s = zap(&pass(&s), P1, &LIGHTNING_BOLT, Target::Player(P0));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
    // Not an instant or sorcery: a red creature's ability.
    let fanatic = on_battlefield(&s, P1, &MOGG_FANATIC);
    let i = ability_index(&s, fanatic, "Sacrifice");
    let t = vec![Target::Player(P0)];
    let s = resolve_stack(&activate(&pass(&s), P1, fanatic, i, t, Payment::default()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 17));
}

#[test]
fn harsh_judgment_ignores_other_colors() {
    let s = Scenario::new()
        .hand(P0, &[HARSH_JUDGMENT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &HARSH_JUDGMENT, vec![], Payment::from_pool()));
    let s = act(&option(&s, P0, 2), GameAction::pass(P0));
    let s = zap(&s, P1, &LIGHTNING_BOLT, Target::Player(P0));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
}

#[test]
fn divine_presence_lowers_big_damage_to_three() {
    let deal = |spell: OracleId| {
        let s = Scenario::new()
            .battlefield(P1, &[DIVINE_PRESENCE])
            .hand(P0, std::slice::from_ref(&spell))
            .mana(P0, ManaType::Red, 5)
            .build();
        20 - zap(&s, P0, &spell, Target::Player(P1)).player(P1).life
    };
    assert_eq!(deal(LAVA_AXE), 3);
    assert_eq!(deal(LIGHTNING_BOLT), 3);
    assert_eq!(deal(SHOCK), 2);
}

#[test]
fn samite_ministration_prevents_and_gains_from_black_and_red_sources() {
    let after = |attacker: OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .hand(P0, &[SAMITE_MINISTRATION])
            .battlefield(P0, &[PLAINS, PLAINS])
            .battlefield(P1, &[attacker.clone(), GRIZZLY_BEARS])
            .build();
        let source = on_battlefield(&s, P1, &attacker);
        let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
        let lands = lands_of(&s, P0);
        let s = attack(&s, P1, &[source, bears], P0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(&s, P0, &SAMITE_MINISTRATION, vec![], Payment::tap(&lands));
        let s = choose(&resolve_top(&s), P0, vec![source]);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        s.player(P0).life
    };
    // The Bears' 2 aren't prevented; Hill Giant is red, Air Elemental blue.
    assert_eq!(after(HILL_GIANT), 21);
    assert_eq!(after(AIR_ELEMENTAL), 18);
}

#[test]
fn spirit_of_resistance_needs_a_permanent_of_each_color() {
    let life = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SPIRIT_OF_RESISTANCE])
            .battlefield(P0, others)
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build();
        zap(&s, P0, &SHOCK, Target::Player(P0)).player(P0).life
    };
    // The enchantment itself is the white one; Terminate's colors on one
    // permanent count as both.
    let rest = [AIR_ELEMENTAL, HILL_GIANT, GRIZZLY_BEARS];
    assert_eq!(life(&rest), 18);
    assert_eq!(life(&[&rest[..], &[SCATHE_ZOMBIES]].concat()), 20);
    assert_eq!(life(&[AIR_ELEMENTAL, GRIZZLY_BEARS, RAKDOS_CACKLER]), 20);
}

#[test]
fn pure_reflection_replaces_the_reflections_for_each_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[PURE_REFLECTION])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 5)
        .build();
    let reflections = |s: &GameState| -> Vec<(Option<i32>, Option<i32>)> {
        s.battlefield
            .iter()
            .filter(|id| s.characteristics(**id).unwrap().has_subtype("Reflection"))
            .map(|id| (s.power(*id), s.toughness(*id)))
            .collect()
    };
    let bears = Payment::from_pool();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], bears);
    // The trigger resolves before the spell.
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(reflections(&s), [(Some(2), Some(2))]);
    let s = resolve_stack(&s);
    let s = resolve_stack(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(reflections(&s), [(Some(4), Some(4))]);
    let s = zap(&s, P0, &LIGHTNING_BOLT, Target::Player(P1));
    assert_eq!(reflections(&s).len(), 1);
}

#[test]
fn pure_reflection_gives_the_token_to_the_caster() {
    let s = Scenario::new()
        .battlefield(P1, &[PURE_REFLECTION])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let token = s.find_on_battlefield_named(P0, "Reflection Token").unwrap();
    assert_eq!(s.characteristics(token).unwrap().colors, [Color::White]);
}

fn white_cast_one(s: &GameState, p: PlayerId, card: &OracleId, t: Vec<Target>) -> GameState {
    resolve_top(&cast(s, p, card, t, Payment::from_pool()))
}

/// Ruling: a creature that arrives after the piles were made, even two empty
/// ones, was in neither.
#[test]
fn fight_or_flight_with_empty_piles_stops_later_arrivals() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FIGHT_OR_FLIGHT, FIGHT_OR_FLIGHT])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.stack.is_empty()
    });
    let s = Scenario::new().battlefield(P1, &[SERRA_ANGEL]).add_to(&s);
    let angel = cards_01_on(&s, P1, &SERRA_ANGEL);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[angel], P0).is_err());
}

/// Earthquake's 3 to you are dealt to its controller on top of their own 3.
#[test]
fn harsh_judgment_adds_to_what_the_spell_deals_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[HARSH_JUDGMENT])
        .hand(P1, &[EARTHQUAKE])
        .mana(P0, ManaType::White, 4)
        .active_player(P0)
        .build();
    let s = white_cast_one(&s, P0, &HARSH_JUDGMENT, vec![]);
    let s = option(&s, P0, 3);
    let s = advance_until(&Scenario::new().unknown_library(P1, 3).add_to(&s), |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let s = Scenario::new().mana(P1, ManaType::Red, 4).add_to(&s);
    let s = resolve_top(&cast_x(
        &s,
        P1,
        &EARTHQUAKE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 14));
}

/// The chosen source can be a spell on the stack; a red one's 3 become life.
#[test]
fn samite_ministration_prevents_a_spells_damage() {
    let s = Scenario::new()
        .hand(
            P0,
            &[SAMITE_MINISTRATION, LIGHTNING_BOLT, PROTECTIVE_SPHERE],
        )
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = white_cast_one(&s, P0, &SAMITE_MINISTRATION, vec![]);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bolt])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 202.3e / 608.2h: X counts on the stack, and a countered spell is
/// read as it last existed there.
#[test]
fn pure_reflection_counts_x_even_if_the_spell_was_countered() {
    let s = Scenario::new()
        .battlefield(P0, &[PURE_REFLECTION])
        .hand(P0, &[HANGARBACK_WALKER, COUNTERSPELL])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast_x(&s, P0, &HANGARBACK_WALKER, vec![], 2, Payment::from_pool());
    let walker = spell_at(&s, 0);
    let size = |s: &GameState| {
        cards_01_pt(
            s,
            s.find_on_battlefield_named(P0, "Reflection Token").unwrap(),
        )
    };
    assert_eq!(size(&resolve_top(&s)), (4, 4));
    let s = white_cast_one(&s, P0, &COUNTERSPELL, vec![Target::Object(walker)]);
    assert_eq!(size(&resolve_top(&s)), (4, 4));
}

/// Rule 400.7: the card in the graveyard is another object.
#[test]
fn shackles_destroyed_in_response_stays_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHACKLES, P0, &GRIZZLY_BEARS)
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let id = cards_01_on(&s, P0, &SHACKLES);
    let i = ability_index(&s, id, "Return this Aura");
    let s = activate(&s, P0, id, i, vec![], cards_01_pool()).unwrap();
    let s = white_cast_one(&s, P0, &DISENCHANT, vec![Target::Object(id)]);
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &SHACKLES).is_none());
    assert!(s.find_in_graveyard(P0, &SHACKLES).is_some());
}

/// Rule 702.16n: the white Pledge stays, a white Pacifism doesn't.
#[test]
fn pledge_of_loyalty_removes_other_auras_but_not_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .hand(P0, &[PLEDGE_OF_LOYALTY])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = cards_01_on(&s, P0, &GRIZZLY_BEARS);
    let s = white_cast_one(&s, P0, &PLEDGE_OF_LOYALTY, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P0, &PLEDGE_OF_LOYALTY).is_some());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
}

/// Rule 609.7b: a chosen blue source that turned white isn't prevented.
#[test]
fn protective_sphere_checks_the_sources_color_again() {
    let s = Scenario::new()
        .battlefield(P0, &[PROTECTIVE_SPHERE])
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .battlefield(P0, &[AURORA_GRIFFIN])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let tim = cards_01_on(&s, P1, &PRODIGAL_SORCERER);
    let sphere = cards_01_on(&s, P0, &PROTECTIVE_SPHERE);
    let s = white_sphere(&s, sphere);
    let ping = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let i = ability_index(&s, tim, "1 damage");
        let s = activate(&s, P1, tim, i, vec![Target::Player(P0)], Payment::default()).unwrap();
        resolve_stack(&s).player(P0).life
    };
    assert_eq!(ping(&s), 19);
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let griffin = cards_01_on(&s, P0, &AURORA_GRIFFIN);
    let s = cards_01_run(&s, P0, griffin, "becomes white", vec![Target::Object(tim)]).unwrap();
    assert_eq!(ping(&s), 18);
}

fn white_sphere(s: &GameState, sphere: ObjectId) -> GameState {
    let i = ability_index(s, sphere, "Prevent all");
    resolve_top(&activate(s, P0, sphere, i, vec![], cards_01_pool()).unwrap())
}

/// Rules 400.7c / 609.7a: a creature spell chosen on the stack is still the
/// source once it's a creature.
#[test]
fn samite_ministration_follows_a_creature_spell_onto_the_battlefield() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SAMITE_MINISTRATION])
        .hand(P1, &[RAGING_GOBLIN])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P1, &RAGING_GOBLIN, vec![], cards_01_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = white_cast_one(&s, P0, &SAMITE_MINISTRATION, vec![]);
    let s = resolve_stack(&choose(&s, P0, vec![spell]));
    let goblin = cards_01_on(&s, P1, &RAGING_GOBLIN);
    let s = attack(&to_declare_attackers(&s), P1, &[goblin], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 21);
}
