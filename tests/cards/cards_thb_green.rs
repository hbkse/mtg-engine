//! Behaviour tests for the green Theros Beyond Death (THB) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pays an escape cost from the pool, exiling `exiled` (rule 702.138a).
fn escape_paying(exiled: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

/// The cards in P0's graveyard other than `but`, the first `n` of them.
fn escape_others(s: &GameState, but: ObjectId, n: usize) -> Vec<ObjectId> {
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != but)
        .collect();
    others[..n].to_vec()
}

/// Escapes `card` from P0's graveyard with `n` other cards exiled, then
/// resolves the stack while nothing is asked.
fn escape_and_resolve(s: &GameState, card: &OracleId, n: usize, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).expect("in the graveyard");
    let exiled = escape_others(s, id, n);
    let mut s =
        cast_from(s, P0, id, targets, escape_paying(&exiled)).unwrap_or_else(|e| panic!("{e}"));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

const ESCAPE_FILLER: [OracleId; 8] = [
    FOREST, ISLAND, SWAMP, MOUNTAIN, FOREST, ISLAND, SWAMP, MOUNTAIN,
];

/// Chainweb Aracnir: "When this creature enters, it deals damage equal to
/// its power to target creature with flying an opponent controls ...
/// escapes with three +1/+1 counters on it."
#[test]
fn chainweb_aracnir_escapes_and_shoots_down_a_flier() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[CHAINWEB_ARACNIR])
        .graveyard(P0, &ESCAPE_FILLER[..4])
        .mana(P0, ManaType::Green, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let id = s.find_in_graveyard(P0, &CHAINWEB_ARACNIR).unwrap();
    let exiled = escape_others(&s, id, 4);
    let s = cast_from(&s, P0, id, vec![], escape_paying(&exiled)).unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    // Four damage: the 4/4 Angel dies.
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Loathsome Chimera and Voracious Typhon: escape with counters.
#[test]
fn loathsome_chimera_and_voracious_typhon_escape_with_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[LOATHSOME_CHIMERA])
        .graveyard(P0, &ESCAPE_FILLER[..3])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = escape_and_resolve(&s, &LOATHSOME_CHIMERA, 3, vec![]);
    let chimera = s.find_on_battlefield(P0, &LOATHSOME_CHIMERA).unwrap();
    assert_eq!(s.power(chimera), Some(5));

    let s = Scenario::new()
        .graveyard(P0, &[VORACIOUS_TYPHON])
        .graveyard(P0, &ESCAPE_FILLER[..4])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = escape_and_resolve(&s, &VORACIOUS_TYPHON, 4, vec![]);
    let typhon = s.find_on_battlefield(P0, &VORACIOUS_TYPHON).unwrap();
    assert_eq!(s.power(typhon), Some(7));
}

// ---------------------------------------------------------------------------
// Helpers

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    settle(&choose_targets(s, P0, targets))
}

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn block_refused(s: &GameState, player: PlayerId, blockers: Vec<(ObjectId, ObjectId)>) -> bool {
    apply(
        s,
        GameAction::declare_blockers(
            player,
            blockers
                .into_iter()
                .map(|(blocker, attacker)| BlockDeclaration { blocker, attacker })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// P0's Saga with chapter `chapter` just triggered in the precombat main phase.
fn at_chapter(saga: OracleId, chapter: u32, setup: impl FnOnce(Scenario) -> Scenario) -> GameState {
    let s = setup(
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, std::slice::from_ref(&saga))
            .counters(P0, &saga, CounterKind::lore(), chapter - 2),
    )
    .build();
    advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
    })
}

// ---------------------------------------------------------------------------
// Cards

/// Moss Viper: a 1/1 deathtouch Snake.
#[test]
fn moss_viper_has_deathtouch() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[MOSS_VIPER])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let viper = s.find_on_battlefield(P1, &MOSS_VIPER).unwrap();
    assert!(s.has_keyword(viper, Keyword::Deathtouch));
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, viper, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        s.find_on_battlefield(P0, &HILL_GIANT).is_none(),
        "deathtouch"
    );
}

/// Gift of Strength: +3/+3 and reach until end of turn.
#[test]
fn gift_of_strength_pumps_and_grants_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GIFT_OF_STRENGTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &GIFT_OF_STRENGTH, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Reach));
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
    assert!(!s.has_keyword(bears, Keyword::Reach));
}

/// Mystic Repeal: an enchantment goes to the bottom of its owner's library.
#[test]
fn mystic_repeal_puts_an_enchantment_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P1, &[RULE_OF_LAW, GRIZZLY_BEARS])
        .hand(P0, &[MYSTIC_REPEAL])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let rule = s.find_on_battlefield(P1, &RULE_OF_LAW).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MYSTIC_REPEAL,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "an enchantment only"
    );
    let s = cast_and_settle(&s, &MYSTIC_REPEAL, vec![Target::Object(rule)]);
    assert!(s.find_on_battlefield(P1, &RULE_OF_LAW).is_none());
    assert_eq!(s.player(P1).library.len(), 4);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Rule of Law");
}

/// Hyrax Tower Scout: untap target creature.
#[test]
fn hyrax_tower_scout_untaps_a_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HYRAX_TOWER_SCOUT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    let s = settle(&cast(
        &s,
        P0,
        &HYRAX_TOWER_SCOUT,
        vec![],
        Payment::from_pool(),
    ));
    let s = targets(&s, vec![Target::Object(bears)]);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Nyxborn Colossus: a vanilla 6/7 enchantment creature.
#[test]
fn nyxborn_colossus_is_a_six_seven_enchantment_creature() {
    let s = Scenario::new().battlefield(P0, &[NYXBORN_COLOSSUS]).build();
    let c = s.find_on_battlefield(P0, &NYXBORN_COLOSSUS).unwrap();
    assert_eq!(pt(&s, c), (Some(6), Some(7)));
    assert!(
        s.characteristics(c)
            .unwrap()
            .has_type(CardType::Enchantment)
    );
}

/// Nylea's Forerunner: other creatures you control have trample.
#[test]
fn nyleas_forerunner_gives_trample_to_others() {
    let s = Scenario::new()
        .battlefield(P0, &[NYLEAS_FORERUNNER, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let forerunner = s.find_on_battlefield(P0, &NYLEAS_FORERUNNER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(forerunner, Keyword::Trample));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(lions, Keyword::Trample));
}

/// Nylea's Huntmaster: +X/+0 for devotion to green.
#[test]
fn nyleas_huntmaster_pumps_by_devotion() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SETESSAN_PETITIONER])
        .hand(P0, &[NYLEAS_HUNTMASTER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &NYLEAS_HUNTMASTER,
        vec![],
        Payment::from_pool(),
    ));
    // Petitioner {1}{G}{G} and the Huntmaster {3}{G}: three.
    let s = targets(&s, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(5), Some(1)));
}

/// Setessan Petitioner: gain life equal to devotion to green.
#[test]
fn setessan_petitioner_gains_life_by_devotion() {
    let s = Scenario::new()
        .hand(P0, &[SETESSAN_PETITIONER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_and_settle(&s, &SETESSAN_PETITIONER, vec![]);
    assert_eq!(s.player(P0).life, 22);
}

/// Klothys's Design: +X/+X for devotion to green.
#[test]
fn klothyss_design_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SETESSAN_PETITIONER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[KLOTHYSS_DESIGN])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &KLOTHYSS_DESIGN, vec![]);
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert_eq!(pt(&s, lions), (Some(2), Some(1)));
}

/// Pheres-Band Brawler: fights up to one creature you don't control.
#[test]
fn pheres_band_brawler_fights_on_entering() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[PHERES_BAND_BRAWLER])
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &PHERES_BAND_BRAWLER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        refused_targets(&s, vec![Target::Object(bears)]),
        "you don't control"
    );
    let s = targets(&s, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let brawler = s.find_on_battlefield(P0, &PHERES_BAND_BRAWLER).unwrap();
    assert_eq!(s.object(brawler).unwrap().damage, 3);
    // No target: no fight.
    let s = build();
    let s = settle(&cast(
        &s,
        P0,
        &PHERES_BAND_BRAWLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = targets(&s, vec![]);
    let brawler = s.find_on_battlefield(P0, &PHERES_BAND_BRAWLER).unwrap();
    assert_eq!(s.object(brawler).unwrap().damage, 0);
}

/// Treeshaker Chimera: all able creatures block it; draws three on dying.
#[test]
fn treeshaker_chimera_forces_blocks_and_draws_when_it_dies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TREESHAKER_CHIMERA])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let chimera = s.find_on_battlefield(P0, &TREESHAKER_CHIMERA).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[chimera], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        block_refused(&s, P1, vec![]),
        "every creature able must block"
    );
    assert!(block_refused(&s, P1, vec![(bears, chimera)]), "both must");
    assert!(!block_refused(
        &s,
        P1,
        vec![(bears, chimera), (lions, chimera)]
    ));

    let s = Scenario::new()
        .battlefield(P0, &[TREESHAKER_CHIMERA])
        .hand(P0, &[DRAG_TO_THE_UNDERWORLD])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 4)
        .build();
    let chimera = s.find_on_battlefield(P0, &TREESHAKER_CHIMERA).unwrap();
    let s = cast_and_settle(&s, &DRAG_TO_THE_UNDERWORLD, vec![Target::Object(chimera)]);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Nessian Boar: all able creatures block it; each blocker's controller draws.
#[test]
fn nessian_boar_forces_blocks_and_draws_cards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NESSIAN_BOAR])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .unknown_library(P1, 4)
        .build();
    let boar = s.find_on_battlefield(P0, &NESSIAN_BOAR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(pt(&s, boar), (Some(10), Some(6)));
    let s = attack(&s, P0, &[boar], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        block_refused(&s, P1, vec![(bears, boar)]),
        "both must block"
    );
    let s = block_all(&s, &[(bears, boar), (lions, boar)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).hand.len(), 2, "one card for each blocker");
}

fn block_all(s: &GameState, blocks: &[(ObjectId, ObjectId)]) -> GameState {
    act(
        s,
        GameAction::declare_blockers(
            P1,
            blocks
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
    )
}

/// Ironscale Hydra: combat damage dealt to it is prevented; it grows.
#[test]
fn ironscale_hydra_prevents_combat_damage_and_grows() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[IRONSCALE_HYDRA])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hydra = s.find_on_battlefield(P1, &IRONSCALE_HYDRA).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, hydra, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(hydra).unwrap().damage, 0);
    assert_eq!(counters(&s, hydra), 1);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "the Hydra still hits back"
    );
    // Noncombat damage isn't prevented.
    let s = Scenario::new()
        .battlefield(P1, &[IRONSCALE_HYDRA])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hydra = s.find_on_battlefield(P1, &IRONSCALE_HYDRA).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(hydra)]);
    assert_eq!(s.object(hydra).unwrap().damage, 3);
}

/// Omen of the Hunt: flash; a basic land onto the battlefield tapped.
#[test]
fn omen_of_the_hunt_fetches_a_land_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[OMEN_OF_THE_HUNT])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 6)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OMEN_OF_THE_HUNT,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose(&option(&s, P0, 1), P0, vec![forest]));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    let omen = s.find_on_battlefield(P0, &OMEN_OF_THE_HUNT).unwrap();
    let i = ability_index(&s, omen, "Scry 2");
    let s = settle(&activate(&s, P0, omen, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &OMEN_OF_THE_HUNT).is_none());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// An enchantment for P0 to cast, to trigger constellation.
fn enchantment_spell(s: &GameState) -> GameState {
    settle(&cast(s, P0, &RULE_OF_LAW, vec![], Payment::from_pool()))
}

/// Nessian Wanderer: constellation, a land from the top three.
#[test]
fn nessian_wanderer_finds_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[NESSIAN_WANDERER])
        .hand(P0, &[RULE_OF_LAW])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = enchantment_spell(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lions],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land among the top three"
    );
    let _ = island;
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Nexus Wardens: constellation, gain 2 life.
#[test]
fn nexus_wardens_gain_life_on_constellation() {
    let s = Scenario::new()
        .battlefield(P0, &[NEXUS_WARDENS])
        .hand(P0, &[RULE_OF_LAW])
        .mana(P0, ManaType::White, 3)
        .build();
    let wardens = s.find_on_battlefield(P0, &NEXUS_WARDENS).unwrap();
    assert!(s.has_keyword(wardens, Keyword::Reach));
    let s = enchantment_spell(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Setessan Champion: constellation, a counter and a card.
#[test]
fn setessan_champion_grows_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SETESSAN_CHAMPION])
        .hand(P0, &[RULE_OF_LAW])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let champion = s.find_on_battlefield(P0, &SETESSAN_CHAMPION).unwrap();
    let s = enchantment_spell(&s);
    assert_eq!(counters(&s, champion), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Setessan Skirmisher: constellation, +1/+1 until end of turn.
#[test]
fn setessan_skirmisher_pumps_on_constellation() {
    let s = Scenario::new()
        .battlefield(P0, &[SETESSAN_SKIRMISHER])
        .hand(P0, &[RULE_OF_LAW])
        .mana(P0, ManaType::White, 3)
        .build();
    let skirmisher = s.find_on_battlefield(P0, &SETESSAN_SKIRMISHER).unwrap();
    let s = enchantment_spell(&s);
    assert_eq!(pt(&s, skirmisher), (Some(3), Some(2)));
}

/// Relentless Pursuit: a creature and/or a land from the top four; the rest
/// go to the graveyard.
#[test]
fn relentless_pursuit_takes_one_of_each() {
    let s = Scenario::new()
        .hand(P0, &[RELENTLESS_PURSUIT])
        .library(
            P0,
            &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST, ISLAND, MOUNTAIN],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = cast_and_settle(&s, &RELENTLESS_PURSUIT, vec![]);
    let two_creatures = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bears, lions],
        },
        &ApplyFlags::NONE,
    );
    assert!(two_creatures.is_err(), "at most one of each");
    let s = choose(&s, P0, vec![bears, forest]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Nylea's Intervention: search X lands, or twice X to each flier.
#[test]
fn nyleas_intervention_has_two_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[NYLEAS_INTERVENTION])
            .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &NYLEAS_INTERVENTION).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .mode(Some(0))
            .payment(Payment::from_pool())
            .build(),
    ));
    let s = choose(&s, P0, vec![forest, island]);
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = build();
    let card = s.find_in_hand(P0, &NYLEAS_INTERVENTION).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .mode(Some(1))
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage to a flier"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Inspire Awe: prevents combat damage except from enchantment creatures.
#[test]
fn inspire_awe_prevents_combat_damage_except_from_enchantment_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, NYXBORN_MARAUDER])
        .hand(P0, &[INSPIRE_AWE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let marauder = s.find_on_battlefield(P0, &NYXBORN_MARAUDER).unwrap();
    let s = cast_and_settle(&s, &INSPIRE_AWE, vec![]);
    let s = keep_all(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, marauder], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16, "only the Marauder's 4 damage");
}

/// Warbriar Blessing: +0/+2; the enchanted creature fights.
#[test]
fn warbriar_blessing_makes_the_creature_fight() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[WARBRIAR_BLESSING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &WARBRIAR_BLESSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        refused_targets(&s, vec![Target::Object(bears)]),
        "you don't control"
    );
    let s = targets(&s, vec![Target::Object(lions)]);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(pt(&s, bears), (Some(2), Some(4)));
    assert_eq!(s.object(bears).unwrap().damage, 2);
}

/// Wolfwillow Haven: an extra {G} from the land; sacrifice for a Wolf.
#[test]
fn wolfwillow_haven_adds_mana_and_makes_a_wolf() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[WOLFWILLOW_HAVEN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &WOLFWILLOW_HAVEN,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Green),
        2,
        "{{G}} and an additional {{G}}"
    );
    // {4}{G}, sacrifice: a Wolf, only on your turn.
    let haven = s
        .permanents()
        .find(|o| o.card.name == "Wolfwillow Haven")
        .unwrap()
        .id;
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 3);
    let i = ability_index(&s, haven, "Wolf");
    let theirs = {
        let mut t = s.clone();
        t.turn.active_player = P1;
        t
    };
    assert!(activate(&theirs, P0, haven, i, vec![], Payment::from_pool()).is_err());
    let s = settle(&activate(&s, P0, haven, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Wolf Token"), 1);
    assert!(s.permanents().all(|o| o.card.name != "Wolfwillow Haven"));
}

/// Hydra's Growth: a counter on entering, doubled each upkeep.
#[test]
fn hydras_growth_doubles_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HYDRAS_GROWTH])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HYDRAS_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bears), 1);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(counters(&s, bears), 2);
}

/// Mantle of the Wolf: +4/+4; two Wolves when it goes to the graveyard.
#[test]
fn mantle_of_the_wolf_leaves_wolves_behind() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MANTLE_OF_THE_WOLF, DISENCHANT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MANTLE_OF_THE_WOLF,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(6), Some(6)));
    let mantle = s
        .permanents()
        .find(|o| o.card.name == "Mantle of the Wolf")
        .unwrap()
        .id;
    let s = cast_and_settle(&s, &DISENCHANT, vec![Target::Object(mantle)]);
    assert_eq!(named(&s, P0, "Wolf Token"), 2);
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
}

/// Renata: power is devotion to green; other creatures enter with a counter.
#[test]
fn renata_grows_other_creatures_as_they_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[RENATA_CALLED_TO_THE_HUNT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let renata = s
        .find_on_battlefield(P0, &RENATA_CALLED_TO_THE_HUNT)
        .unwrap();
    assert_eq!(pt(&s, renata), (Some(2), Some(3)));
    let s = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, renata), 0, "not herself");
}

/// Dryad of the Ilysian Grove: an additional land; lands are every basic type.
#[test]
fn dryad_of_the_ilysian_grove_adds_a_land_drop_and_types() {
    let s = Scenario::new()
        .battlefield(P0, &[DRYAD_OF_THE_ILYSIAN_GROVE, FOREST])
        .hand(P0, &[ISLAND, MOUNTAIN, SWAMP])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let c = s.characteristics(forest).unwrap();
    for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        assert!(c.has_subtype(t), "{t}");
    }
    let s = play_land(&s, P0, &ISLAND);
    let s = play_land(&s, P0, &MOUNTAIN);
    let third = apply(
        &s,
        GameAction::play_land(P0, s.find_in_hand(P0, &SWAMP).unwrap()).build(),
        &ApplyFlags::NONE,
    );
    assert!(third.is_err(), "only one additional land");
}

/// Ilysian Caryatid: one mana of any color, two with a power 4 creature.
#[test]
fn ilysian_caryatid_makes_more_mana_with_a_big_creature() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[ILYSIAN_CARYATID])
            .battlefield(P0, others)
            .build()
    };
    let s = build(&[]);
    let caryatid = s.find_on_battlefield(P0, &ILYSIAN_CARYATID).unwrap();
    let s = activate_for_mana(&s, P0, caryatid, 0, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    let s = build(&[SERRA_ANGEL]);
    let caryatid = s.find_on_battlefield(P0, &ILYSIAN_CARYATID).unwrap();
    let s = activate_for_mana(&s, P0, caryatid, 0, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Skola Grovedancer: gains life when a land card hits the graveyard; mills.
#[test]
fn skola_grovedancer_gains_life_for_land_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[SKOLA_GROVEDANCER])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Green, 9)
        .build();
    let skola = s.find_on_battlefield(P0, &SKOLA_GROVEDANCER).unwrap();
    let i = ability_index(&s, skola, "Mill a card");
    let s = settle(&activate(&s, P0, skola, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21, "a Forest was milled");
    let s = settle(&activate(&s, P0, skola, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21, "Grizzly Bears isn't a land");
    let s = settle(&activate(&s, P0, skola, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Nyx Herald: +1/+1 and trample for an enchanted or enchantment creature.
#[test]
fn nyx_herald_pumps_an_enchantment_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NYX_HERALD, NYXBORN_MARAUDER, GRIZZLY_BEARS])
        .build();
    let marauder = s.find_on_battlefield(P0, &NYXBORN_MARAUDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat
            && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        refused_targets(&s, vec![Target::Object(bears)]),
        "not enchanted"
    );
    let s = targets(&s, vec![Target::Object(marauder)]);
    assert_eq!(pt(&s, marauder), (Some(5), Some(4)));
    assert!(s.has_keyword(marauder, Keyword::Trample));
}

/// Nylea, Keen-Eyed: a God that discounts creature spells and digs.
#[test]
fn nylea_keen_eyed_discounts_creatures_and_reveals() {
    let build = |top: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[NYLEA_KEEN_EYED])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, top)
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = build(&[FOREST]);
    let nylea = s.find_on_battlefield(P0, &NYLEA_KEEN_EYED).unwrap();
    assert!(
        !s.characteristics(nylea)
            .unwrap()
            .has_type(CardType::Creature)
    );
    // Grizzly Bears {1}{G} costs {G}.
    let one = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(one.player(P0).mana_pool.total(), 2, "paid one mana");
    // {2}{G}: a creature card goes to hand.
    let s = build(&[GRIZZLY_BEARS]);
    let nylea = s.find_on_battlefield(P0, &NYLEA_KEEN_EYED).unwrap();
    let i = ability_index(&s, nylea, "Reveal the top card");
    let creature = settle(&activate(&s, P0, nylea, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(creature.player(P0).hand.len(), 2);
    // Otherwise it may go to the graveyard.
    let s = build(&[FOREST, ISLAND]);
    let nylea = s.find_on_battlefield(P0, &NYLEA_KEEN_EYED).unwrap();
    let i = ability_index(&s, nylea, "Reveal the top card");
    let land = settle(&activate(&s, P0, nylea, i, vec![], Payment::from_pool()).unwrap());
    let land = if land.pending.is_some() {
        option(&land, P0, 1)
    } else {
        land
    };
    assert_eq!(land.player(P0).hand.len(), 1);
    assert_eq!(land.player(P0).graveyard.len(), 1);
}

/// Nyxbloom Ancient: tapped permanents produce three times as much mana.
#[test]
fn nyxbloom_ancient_triples_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[NYXBLOOM_ANCIENT, FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
    let _ = island;
}

/// Arasta of the Endless Web: a Spider for each opposing instant or sorcery.
#[test]
fn arasta_makes_spiders_for_opposing_instants_and_sorceries() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARASTA_OF_THE_ENDLESS_WEB])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a creature spell doesn't trigger it");
    let s = settle(&s);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Spider Token"), 1);
    let spider = s.find_on_battlefield_named(P0, "Spider Token").unwrap();
    assert_eq!(pt(&s, spider), (Some(1), Some(2)));
    assert!(s.has_keyword(spider, Keyword::Reach));
}

/// Destiny Spinner: uncounterable creature and enchantment spells; animates a land.
#[test]
fn destiny_spinner_protects_spells_and_animates_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[DESTINY_SPINNER, FOREST])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let spinner = s.find_on_battlefield(P0, &DESTINY_SPINNER).unwrap();
    // The land: an X/X Elemental, X = enchantments you control (the Spinner).
    let i = ability_index(&s, spinner, "Target land");
    let animated = settle(
        &activate(
            &s,
            P0,
            spinner,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&animated, forest), (Some(1), Some(1)));
    assert!(animated.has_keyword(forest, Keyword::Trample));
    assert!(animated.has_keyword(forest, Keyword::Haste));
    assert!(
        animated
            .characteristics(forest)
            .unwrap()
            .has_type(CardType::Land)
    );
    // Cancel can't counter the Bears, but counters Lightning Bolt.
    let with_cancel = |card: &OracleId, targets: Vec<Target>| {
        let cast_s = cast(&s, P0, card, targets, Payment::from_pool());
        let cast_s = act(&cast_s, GameAction::pass(P0));
        let spell = spell_at(&cast_s, 0);
        let cast_s = cast(
            &cast_s,
            P1,
            &CANCEL,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        settle(&cast_s)
    };
    let bears = with_cancel(&GRIZZLY_BEARS, vec![]);
    assert!(
        bears.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "can't be countered"
    );
    let bolt = with_cancel(&LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(bolt.player(P1).life, 20, "the Bolt was countered");
}

/// The Binding of the Titans: mill, exile for life, return a creature or land.
#[test]
fn the_binding_of_the_titans_runs_its_three_chapters() {
    let s = Scenario::new()
        .hand(P0, &[THE_BINDING_OF_THE_TITANS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THE_BINDING_OF_THE_TITANS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 3);

    let s = at_chapter(THE_BINDING_OF_THE_TITANS, 2, |sc| {
        sc.graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[FOREST, SAVANNAH_LIONS])
    });
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let s = targets(&s, vec![Target::Object(bears), Target::Object(forest)]);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).life, 21, "one creature card");

    let s = at_chapter(THE_BINDING_OF_THE_TITANS, 3, |sc| {
        sc.graveyard(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
            .graveyard(P1, &[SAVANNAH_LIONS])
    });
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        refused_targets(&s, vec![Target::Object(lions)]),
        "your graveyard"
    );
    let island_free = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = targets(&s, vec![Target::Object(island_free)]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// The First Iroan Games: Human Soldier, counters, draw, Gold.
#[test]
fn the_first_iroan_games_runs_its_four_chapters() {
    let s = Scenario::new()
        .hand(P0, &[THE_FIRST_IROAN_GAMES])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THE_FIRST_IROAN_GAMES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Human Soldier Token"), 1);

    let s = at_chapter(THE_FIRST_IROAN_GAMES, 2, |sc| {
        sc.battlefield(P0, &[GRIZZLY_BEARS])
    });
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = targets(&s, vec![Target::Object(bears)]);
    assert_eq!(counters(&s, bears), 3);

    let big = at_chapter(THE_FIRST_IROAN_GAMES, 3, |sc| {
        sc.battlefield(P0, &[SERRA_ANGEL]).unknown_library(P0, 4)
    });
    let big = settle(&big);
    assert_eq!(big.player(P0).hand.len(), 2);
    let small = at_chapter(THE_FIRST_IROAN_GAMES, 3, |sc| {
        sc.battlefield(P0, &[GRIZZLY_BEARS]).unknown_library(P0, 4)
    });
    let small = settle(&small);
    assert_eq!(small.player(P0).hand.len(), 0);

    let s = at_chapter(THE_FIRST_IROAN_GAMES, 4, |sc| sc);
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Gold Token"), 1);
}

/// Rule 701.17a: putting the revealed card into the graveyard isn't milling.
#[test]
fn nylea_keen_eyed_puts_only_the_revealed_card_into_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[NYLEA_KEEN_EYED])
        .battlefield(P1, &[BRUVAC_THE_GRANDILOQUENT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let nylea = s.find_on_battlefield(P0, &NYLEA_KEEN_EYED).unwrap();
    let i = ability_index(&s, nylea, "Reveal the top card");
    let s = resolve_top(&activate(&s, P0, nylea, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(option(&s, P0, 1).player(P0).graveyard.len(), 1);
}

/// Skola Grovedancer: a land token isn't a card (rule 108.2b).
#[test]
fn skola_grovedancer_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SKOLA_GROVEDANCER])
        .permanent(P0, token)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Omen of the Hunt: "you may search": who doesn't doesn't shuffle either.
#[test]
fn omen_of_the_hunt_declined_leaves_the_library_alone() {
    let s = Scenario::new()
        .hand(P0, &[OMEN_OF_THE_HUNT])
        .mana(P0, ManaType::Green, 3)
        .library(P0, &[FOREST, SHOCK, ISLAND, GRIZZLY_BEARS, SWAMP, PLAINS])
        .build();
    let library = s.player(P0).library.clone();
    let s = resolve_top(&play(&s, P0, &OMEN_OF_THE_HUNT, vec![]));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).library, library);
}
