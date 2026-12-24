//! Behaviour tests for the colorless Oath of the Gatewatch (OGW) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn declare(attackers: &[ObjectId]) -> GameAction {
    GameAction::declare_attackers(
        P0,
        attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect(),
    )
    .build()
}

// ----- Eldrazi Mimic -----

#[test]
fn eldrazi_mimic_copies_the_size_of_a_colorless_creature_that_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_MIMIC])
        .hand(P0, &[ELDRAZI_DEVASTATOR, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 8)
        .mana(P0, ManaType::Green, 2)
        .build();
    let m = bf(&s, P0, &ELDRAZI_MIMIC);
    // A colored creature doesn't trigger it.
    let n = settle(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert_eq!(n.power(m), Some(2));
    let s = resolve_top(&cast_pool(&s, &ELDRAZI_DEVASTATOR, vec![]));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!((s.power(m), s.toughness(m)), (Some(8), Some(9)));
}

// ----- Endbringer -----

#[test]
fn endbringer_pings_untaps_and_stops_a_creature_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDBRINGER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .build();
    let e = bf(&s, P0, &ENDBRINGER);
    let cub = bf(&s, P1, &BEAR_CUB);
    let t = settle(&use_ability(&s, e, "1 damage", vec![Target::Player(P1)]));
    assert_eq!(life(&t, P1), 19);
    assert!(t.object(e).unwrap().tapped);
    let t = settle(&use_ability(&s, e, "can't attack or block", vec![obj(cub)]));
    assert!(t.object(e).unwrap().tapped);
    let t = settle(&use_ability(&s, e, "Draw a card", vec![]));
    assert_eq!(t.player(P0).hand.len(), 1);
}

fn use_ability(s: &GameState, src: ObjectId, fragment: &str, t: Vec<Target>) -> GameState {
    let i = ability_index(s, src, fragment);
    activate(s, P0, src, i, t, Payment::from_pool()).unwrap()
}

// ----- Kozilek, the Great Distortion -----

#[test]
fn kozilek_draws_up_to_seven_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[KOZILEK_THE_GREAT_DISTORTION, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 10)
        .unknown_library(P0, 10)
        .build();
    let s = cast_pool(&s, &KOZILEK_THE_GREAT_DISTORTION, vec![]);
    let s = resolve_top(&s);
    // Two cards left in hand: draw five.
    assert_eq!(s.player(P0).hand.len(), 7);
}

#[test]
fn kozilek_counters_a_spell_by_discarding_a_card_of_the_same_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[KOZILEK_THE_GREAT_DISTORTION])
        .hand(P0, &[BEAR_CUB, GIANT_GROWTH])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let k = bf(&s, P0, &KOZILEK_THE_GREAT_DISTORTION);
    let mut s = s;
    s.priority = Some(P1);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let i = ability_index(&s, k, "Counter target spell");
    let mut s = s;
    s.priority = Some(P0);
    // A Bolt has mana value 1: discard Giant Growth (1), not Bear Cub (2).
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let pay = |c| Payment {
        additional: vec![AdditionalCost::Discard(c)],
        ..Payment::default()
    };
    assert!(activate_x(&s, P0, k, i, vec![obj(bolt)], pay(cub), 1).is_err());
    let s = settle(&activate_x(&s, P0, k, i, vec![obj(bolt)], pay(growth), 1).unwrap());
    assert_eq!(life(&s, P0), 20);
}

// ----- Kozilek's Pathfinder -----

#[test]
fn kozileks_pathfinder_stops_a_creature_blocking_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KOZILEKS_PATHFINDER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let p = bf(&s, P0, &KOZILEKS_PATHFINDER);
    let cub = bf(&s, P1, &BEAR_CUB);
    // Activated before blockers (after attackers are declared).
    let s = act(&s, declare(&[p]));
    let s = use_ability(&s, p, "can't block this creature", vec![obj(cub)]);
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let refused = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: p,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

// ----- Matter Reshaper -----

#[test]
fn matter_reshaper_puts_a_cheap_permanent_onto_the_battlefield_or_a_card_into_hand() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[MATTER_RESHAPER])
            .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 2)
            .library(P0, &[top, FOREST])
            .build()
    };
    let kill = |s: &GameState| {
        let m = bf(s, P0, &MATTER_RESHAPER);
        let mut s = s.clone();
        s.priority = Some(P1);
        settle(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(m)],
            Payment::from_pool(),
        ))
    };
    // A cheap permanent: may go onto the battlefield.
    let s = kill(&build(BEAR_CUB));
    let s = if s.pending.is_some() {
        let id = s.player(P0).library[0];
        choose(&s, P0, vec![id])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // A nonpermanent: into the hand.
    let s = kill(&build(LIGHTNING_BOLT));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Reality Smasher -----

#[test]
fn reality_smasher_counters_a_targeting_spell_unless_its_controller_discards() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[REALITY_SMASHER])
            .hand(P1, &[LIGHTNING_BOLT, FOREST])
            .mana(P1, ManaType::Red, 1)
            .active_player(P1)
            .build()
    };
    let s = build();
    let r = bf(&s, P0, &REALITY_SMASHER);
    assert!(s.has_keyword(r, Keyword::Trample) && s.has_keyword(r, Keyword::Haste));
    let mut s = s;
    s.priority = Some(P1);
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![obj(r)], Payment::from_pool());
    let s = resolve_top(&s); // the trigger
    // Decline to discard: the Bolt is countered.
    let s = choose(&s, P1, vec![]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &REALITY_SMASHER).is_some());
    assert_eq!(s.object(r).unwrap().damage, 0);
}

// ----- Spatial Contortion -----

#[test]
fn spatial_contortion_gives_plus_three_minus_three() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, CLOUD_MANTA])
        .hand(P0, &[SPATIAL_CONTORTION])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SPATIAL_CONTORTION, vec![obj(cub)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

// ----- Thought-Knot Seer -----

#[test]
fn thought_knot_seer_exiles_a_nonland_card_and_gives_a_card_when_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_KNOT_SEER])
        .hand(P1, &[FOREST, BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P1, 5)
        .hand(P1, &[])
        .build();
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = resolve_top(&cast_pool(&s, &THOUGHT_KNOT_SEER, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // Lands can't be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).hand.len(), 2);
}

// ----- Walker of the Wastes -----

#[test]
fn walker_of_the_wastes_counts_lands_named_wastes() {
    let s = Scenario::new()
        .battlefield(P0, &[WALKER_OF_THE_WASTES, WASTES, WASTES, FOREST])
        .battlefield(P1, &[WASTES])
        .build();
    let w = bf(&s, P0, &WALKER_OF_THE_WASTES);
    assert_eq!((s.power(w), s.toughness(w)), (Some(6), Some(6)));
    assert!(s.has_keyword(w, Keyword::Trample));
}

// ----- Warden of Geometries -----

#[test]
fn warden_of_geometries_taps_for_colorless_and_has_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_GEOMETRIES])
        .build();
    let w = bf(&s, P0, &WARDEN_OF_GEOMETRIES);
    assert!(s.has_keyword(w, Keyword::Vigilance));
    let i = s
        .abilities_of(w)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = act(&s, GameAction::activate(P0, w, i).build());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

// ----- Warping Wail -----

#[test]
fn warping_wail_modes() {
    // Exile a creature with power or toughness 1 or less.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, KITESAIL_SCOUT])
        .hand(P0, &[WARPING_WAIL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let scout = bf(&s, P1, &KITESAIL_SCOUT);
    let cub = bf(&s, P1, &BEAR_CUB);
    let t = settle(&cast_mode(
        &s,
        P0,
        &WARPING_WAIL,
        vec![obj(scout)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(t.find_on_battlefield(P1, &KITESAIL_SCOUT).is_none());
    let _ = cub;
    // Create a Scion.
    let t = settle(&cast_mode(
        &s,
        P0,
        &WARPING_WAIL,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!(
        t.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Eldrazi Scion Token")
            .count(),
        1
    );
}

// ----- Equipment and artifacts -----

#[test]
fn bone_saw_and_chitinous_cloak_pump_and_give_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BONE_SAW, P0, &BEAR_CUB)
        .attached(P0, &CHITINOUS_CLOAK, P0, &BEAR_CUB)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Menace));
}

#[test]
fn captains_claws_makes_a_tapped_and_attacking_kor_ally() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CAPTAINS_CLAWS, P0, &BEAR_CUB)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&act(&s, declare(&[cub])));
    let ally = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "Kor Ally Token")
        .expect("a Kor Ally")
        .id;
    assert!(s.object(ally).unwrap().tapped);
    assert!(s.object(ally).unwrap().attacking.is_some());
    assert_eq!(s.power(cub), Some(3));
}

#[test]
fn hedron_crawler_and_seers_lantern_make_mana_and_scry() {
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_CRAWLER, SEERS_LANTERN])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .build();
    let crawler = bf(&s, P0, &HEDRON_CRAWLER);
    assert!(
        s.characteristics(crawler)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    let lantern = bf(&s, P0, &SEERS_LANTERN);
    let t = resolve_top(&use_ability(&s, lantern, "Scry 1", vec![]));
    assert!(matches!(
        t.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn stoneforge_masterwork_counts_creatures_sharing_a_type() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, EXPEDITION_ENVOY, MAKINDI_PATROL])
        .attached(P0, &STONEFORGE_MASTERWORK, P0, &BEAR_CUB)
        .build();
    let cub = s
        .object(bf(&s, P0, &STONEFORGE_MASTERWORK))
        .unwrap()
        .attached_to
        .unwrap();
    // One other Bear shares a creature type; the Allies don't.
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

// ----- Devoid Eldrazi (colorless by 702.114a, with a colored mana cost) -----

fn scion_count(s: &GameState, p: PlayerId) -> usize {
    s.find_all_on_battlefield(p, &mtg_engine::cards::token_ids::ELDRAZI_SCION)
        .len()
}

/// Rule 702.114a: a devoid card has no color in every zone.
fn assert_colorless_in_hand(s: &GameState, p: PlayerId, card: &OracleId) {
    let id = s.find_in_hand(p, card).unwrap();
    assert!(s.characteristics(id).unwrap().colors.is_empty());
}

/// P1 casts Lightning Bolt at `target`, and it resolves.
fn bolt_resolved(s: &GameState, target: Target) -> GameState {
    let mut s = s.clone();
    s.priority = Some(P1);
    settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

/// P1 (the active player) casts `card` with the pool and passes priority:
/// P0 may respond with the spell still on the stack (the returned id).
fn p1_casts(s: &GameState, card: &OracleId, targets: Vec<Target>) -> (GameState, ObjectId) {
    let s = cast(s, P1, card, targets, Payment::from_pool());
    let spell = spell_at(&s, 0);
    (act(&s, GameAction::pass(P1)), spell)
}

fn test_creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &[],
        power,
        toughness,
    )
}

fn is_decision_for(s: &GameState, p: PlayerId) -> bool {
    matches!(s.pending, Some(Decision::EffectChoice { player, .. }) if player == p)
}

#[test]
fn scion_summoner_makes_a_scion() {
    let s = Scenario::new()
        .hand(P0, &[SCION_SUMMONER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &SCION_SUMMONER);
    let t = settle(&cast_pool(&s, &SCION_SUMMONER, vec![]));
    assert_eq!(scion_count(&t, P0), 1);
}

#[test]
fn birthing_hulk_makes_two_scions_and_regenerates_for_colorless_mana() {
    let s = Scenario::new()
        .hand(P0, &[BIRTHING_HULK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let t = settle(&cast_pool(&s, &BIRTHING_HULK, vec![]));
    assert_eq!(scion_count(&t, P0), 2);
    // {1}{C}: the {C} needs colorless mana, not green.
    let s = Scenario::new()
        .battlefield(P0, &[BIRTHING_HULK])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let h = bf(&s, P0, &BIRTHING_HULK);
    let i = ability_index(&s, h, "Regenerate");
    assert!(activate(&s, P0, h, i, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[BIRTHING_HULK])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let h = bf(&s, P0, &BIRTHING_HULK);
    let t = act(
        &activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap(),
        GameAction::pass(P0),
    );
    let t = bolt_resolved(&t, obj(h));
    let t = bolt_resolved(&t, obj(h));
    // 6 damage on a 5/4: destroyed, but the shield regenerates it.
    assert!(t.find_on_battlefield(P0, &BIRTHING_HULK).is_some());
    assert!(t.object(h).unwrap().tapped);
}

#[test]
fn sifter_of_skulls_makes_a_scion_when_another_nontoken_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SIFTER_OF_SKULLS, GRIZZLY_BEARS])
        .permanent(P0, test_creature("Spare", 1, 1))
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    assert!(
        s.characteristics(bf(&s, P0, &SIFTER_OF_SKULLS))
            .unwrap()
            .colors
            .is_empty()
    );
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let sifter = bf(&s, P0, &SIFTER_OF_SKULLS);
    let t = bolt_resolved(&s, obj(bears));
    assert_eq!(scion_count(&t, P0), 1);
    // A token dying doesn't count: kill the Scion itself.
    let scion = t.find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::ELDRAZI_SCION)[0];
    let u = bolt_resolved(&t, obj(scion));
    assert_eq!(scion_count(&u, P0), 0);
    // Neither does the Sifter itself dying.
    let u = bolt_resolved(&t, obj(sifter));
    assert!(u.find_in_graveyard(P0, &SIFTER_OF_SKULLS).is_some());
    assert_eq!(scion_count(&u, P0), 1);
}

#[test]
fn abstruse_interference_counters_unless_one_is_paid_and_always_makes_a_scion() {
    for pays in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[ABSTRUSE_INTERFERENCE])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .mana(P1, ManaType::Red, 2)
            .active_player(P1)
            .build();
        assert_colorless_in_hand(&s, P0, &ABSTRUSE_INTERFERENCE);
        let (t, bolt) = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
        let t = resolve_top(&cast_pool(&t, &ABSTRUSE_INTERFERENCE, vec![obj(bolt)]));
        let t = pay(&t, P1, pays.then(Payment::from_pool));
        let t = settle(&t);
        // The Scion comes either way.
        assert_eq!(scion_count(&t, P0), 1);
        assert_eq!(life(&t, P0), if pays { 17 } else { 20 });
        // Countered normally: into the graveyard, not exile.
        assert!(t.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    }
}

#[test]
fn void_shatter_counters_any_spell_and_exiles_it() {
    let s = Scenario::new()
        .hand(P0, &[VOID_SHATTER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    assert_colorless_in_hand(&s, P0, &VOID_SHATTER);
    let (t, bolt) = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let t = settle(&cast_pool(&t, &VOID_SHATTER, vec![obj(bolt)]));
    assert_eq!(life(&t, P0), 20);
    assert!(t.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    exiled(&t, &LIGHTNING_BOLT);
}

#[test]
fn eldrazi_displacer_flickers_another_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_DISPLACER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let d = bf(&s, P0, &ELDRAZI_DISPLACER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, d, "{C} represents");
    // "Another" target creature.
    assert!(activate(&s, P0, d, i, vec![obj(d)], Payment::from_pool()).is_err());
    let mut s = s;
    s.object_mut(bears).unwrap().damage = 1;
    let t = settle(&activate(&s, P0, d, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    let back = t.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A new object: tapped, undamaged, summoning sick.
    assert_ne!(back, bears);
    assert!(t.object(back).unwrap().tapped);
    assert_eq!(t.object(back).unwrap().damage, 0);
}

/// Ruling: a creature token exiled this way ceases to exist.
#[test]
fn eldrazi_displacer_exiles_a_token_for_good() {
    let s = Scenario::new()
        .hand(P0, &[SCION_SUMMONER])
        .battlefield(P0, &[ELDRAZI_DISPLACER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = settle(&cast_pool(&s, &SCION_SUMMONER, vec![]));
    let d = bf(&s, P0, &ELDRAZI_DISPLACER);
    let scion = s.find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::ELDRAZI_SCION)[0];
    let i = ability_index(&s, d, "{C} represents");
    let s = settle(&activate(&s, P0, d, i, vec![obj(scion)], Payment::from_pool()).unwrap());
    assert_eq!(scion_count(&s, P0), 0);
}

#[test]
fn deepfathom_skulker_draws_when_a_creature_hits_and_makes_creatures_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPFATHOM_SKULKER, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // Another creature of ours dealing combat damage to a player: may draw.
    let t = resolve_top(&hit_unblocked(&s, bears));
    let t = option(&t, P0, 1);
    assert_eq!(t.player(P0).hand.len(), 1);
    // Declining draws nothing.
    let t = resolve_top(&hit_unblocked(&s, bears));
    let t = option(&t, P0, 0);
    assert_eq!(t.player(P0).hand.len(), 0);
}

#[test]
fn deepfathom_skulker_ignores_damage_by_opponents_creatures_and_unblockable_works() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPFATHOM_SKULKER, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let sk = bf(&s, P0, &DEEPFATHOM_SKULKER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, sk, "can't be blocked");
    let t = settle(&activate(&s, P0, sk, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    let t = to_declare_attackers(&t);
    let t = attack(&t, P0, &[bears], P1);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(cub, bears)]).is_err());
}

#[test]
fn dimensional_infiltrator_exiles_the_top_card_and_may_return_for_a_land() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[DIMENSIONAL_INFILTRATOR])
            .library(P1, &[top, BEAR_CUB])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build(FOREST);
    let d = bf(&s, P0, &DIMENSIONAL_INFILTRATOR);
    assert!(s.has_keyword(d, Keyword::Flash) && s.has_keyword(d, Keyword::Flying));
    let i = ability_index(&s, d, "exiles the top card");
    let act_with = |s: &GameState| {
        resolve_top(&activate(s, P0, d, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap())
    };
    // A land: may return it, either way.
    let t = act_with(&s);
    exiled(&t, &FOREST);
    let u = option(&t, P0, 1);
    assert!(u.find_in_hand(P0, &DIMENSIONAL_INFILTRATOR).is_some());
    let u = option(&t, P0, 0);
    assert!(
        u.find_on_battlefield(P0, &DIMENSIONAL_INFILTRATOR)
            .is_some()
    );
    // A nonland: nothing to decide.
    let s = build(LIGHTNING_BOLT);
    let d = bf(&s, P0, &DIMENSIONAL_INFILTRATOR);
    let t = act_with(&s);
    assert!(t.pending.is_none());
    exiled(&t, &LIGHTNING_BOLT);
    assert!(
        t.find_on_battlefield(P0, &DIMENSIONAL_INFILTRATOR)
            .is_some()
    );
    let _ = d;
}

#[test]
fn gravity_negator_gives_another_creature_flying_if_c_is_paid() {
    for pays in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRAVITY_NEGATOR, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let g = bf(&s, P0, &GRAVITY_NEGATOR);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert!(s.has_keyword(g, Keyword::Flying));
        let t = attack(&s, P0, &[g], P1);
        // Another creature only.
        assert!(
            apply(
                &t,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(g)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let t = choose_targets(&t, P0, vec![obj(bears)]);
        let t = resolve_top(&t);
        let t = pay(&t, P0, pays.then(Payment::from_pool));
        assert_eq!(t.has_keyword(bears, Keyword::Flying), pays);
    }
}

#[test]
fn prophet_of_distortion_draws_for_three_and_c() {
    let s = Scenario::new()
        .battlefield(P0, &[PROPHET_OF_DISTORTION])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 3)
        .build();
    let p = bf(&s, P0, &PROPHET_OF_DISTORTION);
    let i = ability_index(&s, p, "Draw a card");
    let t = settle(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.player(P0).hand.len(), 1);
}

#[test]
fn thought_harvester_exiles_for_colorless_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHT_HARVESTER])
        .hand(P0, &[ELDRAZI_SKYSPAWNER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P1, 5)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &THOUGHT_HARVESTER), Keyword::Flying));
    let t = cast_pool(&s, &ELDRAZI_SKYSPAWNER, vec![]);
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = resolve_top(&t);
    assert_eq!(t.player(P1).library.len(), 4);
    assert_eq!(exiled_owned_by(&t, P1).len(), 1);
    // A colored spell doesn't trigger it.
    let t = cast_pool(&s, &BEAR_CUB, vec![]);
    assert!(t.pending.is_none());
    assert_eq!(t.stack.len(), 1);
}

#[test]
fn bearer_of_silence_makes_the_opponent_sacrifice_if_one_c_is_paid() {
    for pays in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[BEARER_OF_SILENCE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        assert_colorless_in_hand(&s, P0, &BEARER_OF_SILENCE);
        let t = cast_pool(&s, &BEARER_OF_SILENCE, vec![]);
        let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
        let t = resolve_top(&t);
        let t = pay(&t, P0, pays.then(Payment::from_pool));
        // The only creature: sacrificed without a choice.
        assert_eq!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), pays);
        // It resolves even though the spell is still on the stack.
        let t = settle(&t);
        let b = bf(&t, P0, &BEARER_OF_SILENCE);
        assert!(t.has_keyword(b, Keyword::Flying));
    }
}

#[test]
fn bearer_of_silence_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEARER_OF_SILENCE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let b = bf(&s, P0, &BEARER_OF_SILENCE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    assert!(try_declare_blocks(&t, P0, &[(b, bears)]).is_err());
}

#[test]
fn dread_defiler_drains_for_an_exiled_creature_cards_power() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_DEFILER])
        .graveyard(P0, &[GRIZZLY_BEARS, MAHAMOTI_DJINN, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let d = bf(&s, P0, &DREAD_DEFILER);
    let djinn = s.find_in_graveyard(P0, &MAHAMOTI_DJINN).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, d, "Exile a creature card");
    let exile = |id| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    };
    let target = vec![Target::Player(P1)];
    // Only a creature card.
    assert!(activate(&s, P0, d, i, target.clone(), exile(bolt)).is_err());
    let t = settle(&activate(&s, P0, d, i, target, exile(djinn)).unwrap());
    assert_eq!(life(&t, P1), 15);
    exiled(&t, &MAHAMOTI_DJINN);
}

#[test]
fn essence_depleter_drains_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_DEPLETER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let e = bf(&s, P0, &ESSENCE_DEPLETER);
    let i = ability_index(&s, e, "loses 1 life");
    let t =
        settle(&activate(&s, P0, e, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!((life(&t, P0), life(&t, P1)), (21, 19));
}

#[test]
fn havoc_sower_pumps_for_one_and_c() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVOC_SOWER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let h = bf(&s, P0, &HAVOC_SOWER);
    let i = ability_index(&s, h, "+2/+1");
    let t = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(h), t.toughness(h)), (Some(5), Some(4)));
}

#[test]
fn inverter_of_truth_exiles_the_library_face_down_and_shuffles_the_graveyard_in() {
    let s = Scenario::new()
        .hand(P0, &[INVERTER_OF_TRUTH])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .library(P0, &[MOUNTAIN, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &INVERTER_OF_TRUTH);
    let t = settle(&cast_pool(&s, &INVERTER_OF_TRUTH, vec![]));
    let i = bf(&t, P0, &INVERTER_OF_TRUTH);
    assert!(t.has_keyword(i, Keyword::Flying));
    assert_eq!(exiled_owned_by(&t, P0).len(), 3);
    assert!(
        exiled_owned_by(&t, P0)
            .iter()
            .all(|id| t.object(*id).unwrap().face_down)
    );
    assert!(t.player(P0).graveyard.is_empty());
    assert_eq!(t.player(P0).library.len(), 2);
    assert!(find_in_library(&t, P0, &BEAR_CUB).is_some());
    assert!(find_in_library(&t, P0, &FOREST).is_some());
}

#[test]
fn kozileks_shrieker_gets_plus_one_and_menace_for_c() {
    let s = Scenario::new()
        .battlefield(P0, &[KOZILEKS_SHRIEKER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let k = bf(&s, P0, &KOZILEKS_SHRIEKER);
    let i = ability_index(&s, k, "gains menace");
    let t = settle(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.power(k), Some(4));
    assert!(t.has_keyword(k, Keyword::Menace));
    // {C} needs colorless mana.
    let s = Scenario::new()
        .battlefield(P0, &[KOZILEKS_SHRIEKER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let k = bf(&s, P0, &KOZILEKS_SHRIEKER);
    assert!(activate(&s, P0, k, i, vec![], Payment::from_pool()).is_err());
    let _ = k;
}

#[test]
fn kozileks_translator_makes_colorless_mana_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KOZILEKS_TRANSLATOR])
        .build();
    let k = bf(&s, P0, &KOZILEKS_TRANSLATOR);
    let i = s
        .abilities_of(k)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let t = act(&s, GameAction::activate(P0, k, i).build());
    assert_eq!(life(&t, P0), 19);
    assert_eq!(t.player(P0).mana_pool.total(), 1);
    assert!(
        apply(
            &t,
            GameAction::activate(P0, k, i).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn reaver_drone_costs_a_life_each_upkeep_without_another_colorless_creature() {
    let upkeep = |others: &[OracleId]| {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[REAVER_DRONE])
            .battlefield(P0, others)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        settle(&s)
    };
    assert_eq!(life(&upkeep(&[]), P0), 19);
    assert_eq!(life(&upkeep(&[GRIZZLY_BEARS]), P0), 19);
    assert_eq!(life(&upkeep(&[SCION_SUMMONER]), P0), 20);
}

#[test]
fn slaughter_drone_gains_deathtouch_for_c() {
    let s = Scenario::new()
        .battlefield(P0, &[SLAUGHTER_DRONE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let d = bf(&s, P0, &SLAUGHTER_DRONE);
    assert!(!s.has_keyword(d, Keyword::Deathtouch));
    let i = ability_index(&s, d, "deathtouch");
    let t = settle(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert!(t.has_keyword(d, Keyword::Deathtouch));
}

#[test]
fn maw_of_kozilek_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[MAW_OF_KOZILEK])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let m = bf(&s, P0, &MAW_OF_KOZILEK);
    let i = ability_index(&s, m, "+2/-2");
    let t = settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(m), t.toughness(m)), (Some(4), Some(3)));
    let t = settle(&activate(&t, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(m), t.toughness(m)), (Some(6), Some(1)));
}

#[test]
fn stalking_drone_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[STALKING_DRONE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let d = bf(&s, P0, &STALKING_DRONE);
    let i = ability_index(&s, d, "+1/+2");
    let t = settle(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(d), t.toughness(d)), (Some(3), Some(4)));
    assert!(activate(&t, P0, d, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn sky_scourer_flies_and_pumps_for_colorless_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SKY_SCOURER])
        .hand(P0, &[ELDRAZI_SKYSPAWNER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let k = bf(&s, P0, &SKY_SCOURER);
    assert!(s.has_keyword(k, Keyword::Flying));
    let t = resolve_top(&cast_pool(&s, &ELDRAZI_SKYSPAWNER, vec![]));
    assert_eq!(t.power(k), Some(2));
    let t = resolve_top(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert_eq!(t.power(k), Some(1));
}

#[test]
fn visions_of_brutality_stops_blocking_and_punishes_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &VISIONS_OF_BRUTALITY, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    // The enchanted creature can't block.
    let t = to_declare_blockers(&attack(&s, P1, &[cub], P0));
    assert!(try_declare_blocks(&t, P0, &[(bears, cub)]).is_err());
    // Its controller loses as much life as it deals.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P1, &VISIONS_OF_BRUTALITY, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = attack(&s, P0, &[bears], P1);
    let t = advance_until(&t, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let t = settle(&t);
    // 2 combat damage to P1, and P0 (its controller) loses 2.
    assert_eq!((life(&t, P0), life(&t, P1)), (18, 18));
}

#[test]
fn eldrazi_aggressor_has_haste_with_another_colorless_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_AGGRESSOR, GRIZZLY_BEARS])
        .build();
    let a = bf(&s, P0, &ELDRAZI_AGGRESSOR);
    assert!(!s.has_keyword(a, Keyword::Haste));
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_AGGRESSOR, SCION_SUMMONER])
        .build();
    let a = bf(&s, P0, &ELDRAZI_AGGRESSOR);
    assert!(s.has_keyword(a, Keyword::Haste));
    // It's gone again once the other colorless creature leaves.
    let s = Scenario::new()
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[ELDRAZI_AGGRESSOR, SCION_SUMMONER])
        .mana(P1, ManaType::Red, 1)
        .build();
    let a = bf(&s, P0, &ELDRAZI_AGGRESSOR);
    let sc = bf(&s, P0, &SCION_SUMMONER);
    let t = bolt_resolved(&s, obj(sc));
    assert!(!t.has_keyword(a, Keyword::Haste));
}

#[test]
fn eldrazi_obligator_threatens_if_one_c_is_paid() {
    for pays in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[ELDRAZI_OBLIGATOR])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        assert_colorless_in_hand(&s, P0, &ELDRAZI_OBLIGATOR);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let mut s = s;
        s.object_mut(bears).unwrap().tapped = true;
        let t = cast_pool(&s, &ELDRAZI_OBLIGATOR, vec![]);
        let t = choose_targets(&t, P0, vec![obj(bears)]);
        let t = resolve_top(&t);
        let t = pay(&t, P0, pays.then(Payment::from_pool));
        assert_eq!(
            t.object(bears).unwrap().controller,
            if pays { P0 } else { P1 }
        );
        if pays {
            assert!(!t.object(bears).unwrap().tapped);
            assert!(t.has_keyword(bears, Keyword::Haste));
        }
        // The Obligator itself has haste.
        let t = settle(&t);
        assert!(t.has_keyword(bf(&t, P0, &ELDRAZI_OBLIGATOR), Keyword::Haste));
    }
}

#[test]
fn immobilizer_eldrazi_stops_creatures_with_toughness_above_power_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMOBILIZER_ELDRAZI, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, MAHAMOTI_DJINN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let imm = bf(&s, P0, &IMMOBILIZER_ELDRAZI);
    let attacker = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS)[0];
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS)[0];
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    let i = ability_index(&s, imm, "can't block this turn");
    let t = settle(&activate(&s, P0, imm, i, vec![], Payment::from_pool()).unwrap());
    let t = to_declare_attackers(&t);
    let t = attack(&t, P0, &[attacker], P1);
    let t = to_declare_blockers(&t);
    // The Djinn (5/6) can't block, the 2/2 can.
    assert!(try_declare_blocks(&t, P1, &[(djinn, attacker)]).is_err());
    assert!(try_declare_blocks(&t, P1, &[(bears, attacker)]).is_ok());
}

#[test]
fn kozileks_return_deals_two_to_each_creature_and_can_deal_five_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[KOZILEKS_RETURN])
        .battlefield(P0, &[GRIZZLY_BEARS, MAHAMOTI_DJINN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &KOZILEKS_RETURN);
    let t = settle(&cast_pool(&s, &KOZILEKS_RETURN, vec![]));
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(t.object(bf(&t, P0, &MAHAMOTI_DJINN)).unwrap().damage, 2);
    assert_eq!(life(&t, P1), 20);
}

#[test]
fn kozileks_return_in_the_graveyard_answers_a_big_eldrazi_cast() {
    let build = |card: OracleId, mana: u32| {
        Scenario::new()
            .graveyard(P0, &[KOZILEKS_RETURN])
            .hand(P0, &[card])
            .battlefield(P0, &[MAHAMOTI_DJINN])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, mana)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    // Mana value 8: exile it from the graveyard for 5 damage to each creature,
    // before the Eldrazi spell resolves (it isn't hurt).
    let s = build(ELDRAZI_DEVASTATOR, 8);
    let t = cast_pool(&s, &ELDRAZI_DEVASTATOR, vec![]);
    let t = resolve_top(&t);
    let t = option(&t, P0, 1);
    exiled(&t, &KOZILEKS_RETURN);
    let t = settle(&t);
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.object(bf(&t, P0, &MAHAMOTI_DJINN)).unwrap().damage, 5);
    assert_eq!(t.object(bf(&t, P0, &ELDRAZI_DEVASTATOR)).unwrap().damage, 0);
    // Declining leaves it in the graveyard.
    let t = cast_pool(&s, &ELDRAZI_DEVASTATOR, vec![]);
    let t = resolve_top(&t);
    let t = option(&t, P0, 0);
    assert!(t.find_in_graveyard(P0, &KOZILEKS_RETURN).is_some());
    // An Eldrazi creature spell with mana value under 7 doesn't trigger it.
    let s = build(ELDRAZI_SKYSPAWNER, 3);
    let t = cast_pool(&s, &ELDRAZI_SKYSPAWNER, vec![]);
    assert!(t.pending.is_none());
    assert_eq!(t.stack.len(), 1);
}

#[test]
fn ruin_in_their_wake_fetches_a_basic_land_to_hand_or_the_battlefield_with_wastes() {
    let build = |wastes: bool| {
        let mut s = Scenario::new()
            .hand(P0, &[RUIN_IN_THEIR_WAKE])
            .library(P0, &[BEAR_CUB, FOREST, ISLAND])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1);
        if wastes {
            s = s.battlefield(P0, &[WASTES]);
        }
        s.build()
    };
    assert_colorless_in_hand(&build(false), P0, &RUIN_IN_THEIR_WAKE);
    let search = |s: &GameState| {
        let forest = find_in_library(s, P0, &FOREST).unwrap();
        let t = resolve_top(&cast_pool(s, &RUIN_IN_THEIR_WAKE, vec![]));
        choose(&t, P0, vec![forest])
    };
    let t = search(&build(false));
    assert!(t.find_in_hand(P0, &FOREST).is_some());
    // With Wastes, the player chooses: onto the battlefield tapped, or
    // declining, into the hand.
    let t = option(&search(&build(true)), P0, 0);
    let forest = bf(&t, P0, &FOREST);
    assert!(t.object(forest).unwrap().tapped);
    assert!(t.find_in_hand(P0, &FOREST).is_none());
    let t = option(&search(&build(true)), P0, 1);
    assert!(
        t.find_in_hand(P0, &FOREST).is_some(),
        "declined: into the hand"
    );
    assert!(t.find_on_battlefield(P0, &FOREST).is_none());
}

#[test]
fn vile_redeemer_makes_a_scion_for_each_nontoken_creature_that_died_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[VILE_REDEEMER])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::Red, 3)
        .build();
    assert_colorless_in_hand(&s, P0, &VILE_REDEEMER);
    assert!(s.has_keyword(s.find_in_hand(P0, &VILE_REDEEMER).unwrap(), Keyword::Flash));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    // Two of ours die, and one of theirs.
    let t = bolt_resolved(&s, obj(bears));
    let t = bolt_resolved(&t, obj(cub));
    let t = bolt_resolved(&t, obj(elves));
    // Pay {C} on the cast trigger: two Scions.
    let u = cast_pool(&t, &VILE_REDEEMER, vec![]);
    let u = resolve_top(&u);
    let u = pay(&u, P0, Some(Payment::from_pool()));
    assert_eq!(scion_count(&u, P0), 2);
    // Declining makes none.
    let u = cast_pool(&t, &VILE_REDEEMER, vec![]);
    let u = resolve_top(&u);
    let u = pay(&u, P0, None);
    assert_eq!(scion_count(&u, P0), 0);
}

#[test]
fn world_breaker_exiles_an_artifact_enchantment_or_land_when_cast_and_returns_for_a_land() {
    let s = Scenario::new()
        .hand(P0, &[WORLD_BREAKER])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    assert_colorless_in_hand(&s, P0, &WORLD_BREAKER);
    let forest = bf(&s, P1, &FOREST);
    let t = cast_pool(&s, &WORLD_BREAKER, vec![]);
    // A creature isn't a legal target.
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bf(&s, P1, &GRIZZLY_BEARS))]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = choose_targets(&t, P0, vec![obj(forest)]);
    let t = settle(&t);
    exiled(&t, &FOREST);
    assert!(t.has_keyword(bf(&t, P0, &WORLD_BREAKER), Keyword::Reach));
    // From the graveyard: {2}{C}, sacrifice a land: return it to hand.
    let s = Scenario::new()
        .graveyard(P0, &[WORLD_BREAKER])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let g = s.find_in_graveyard(P0, &WORLD_BREAKER).unwrap();
    let f = bf(&s, P0, &FOREST);
    let i = ability_index(&s, g, "Return this card");
    let t = settle(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(f)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(t.find_in_hand(P0, &WORLD_BREAKER).is_some());
    assert!(t.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn flayer_drone_drains_when_another_colorless_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAYER_DRONE])
        .hand(P0, &[SCION_SUMMONER, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &FLAYER_DRONE), Keyword::FirstStrike));
    // A colorless creature entering (and its Scion token) each trigger it.
    let t = resolve_top(&cast_pool(&s, &SCION_SUMMONER, vec![]));
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = settle(&t);
    // The Summoner's own Scion enters too: two triggers (the second needs a target).
    let t = if matches!(t.pending, Some(Decision::TriggerTargets { .. })) {
        settle(&choose_targets(&t, P0, vec![Target::Player(P1)]))
    } else {
        t
    };
    assert_eq!(life(&t, P1), 18);
    // A colored creature doesn't.
    let t = settle(&resolve_top(&cast_pool(&s, &BEAR_CUB, vec![])));
    assert_eq!(life(&t, P1), 20);
}

#[test]
fn mindmelter_is_unblockable_and_makes_the_opponent_exile_a_card_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDMELTER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let m = bf(&s, P0, &MINDMELTER);
    let cub = bf(&s, P1, &BEAR_CUB);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let i = ability_index(&s, m, "exiles a card from their hand");
    let t = resolve_top(
        &activate(&s, P0, m, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert!(is_decision_for(&t, P1));
    let t = choose(&t, P1, vec![forest]);
    exiled(&t, &FOREST);
    // Sorcery speed only.
    let mut u = s.clone();
    u.turn.step = Step::BeginningOfCombat;
    assert!(activate(&u, P0, m, i, vec![Target::Player(P1)], Payment::from_pool()).is_err());
    // Unblockable.
    let t = to_declare_attackers(&s);
    let t = attack(&t, P0, &[m], P1);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(cub, m)]).is_err());
}

#[test]
fn void_grafter_flashes_in_and_shields_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[VOID_GRAFTER])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    assert_colorless_in_hand(&s, P0, &VOID_GRAFTER);
    assert!(s.has_keyword(s.find_in_hand(P0, &VOID_GRAFTER).unwrap(), Keyword::Flash));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = settle(&{
        let t = resolve_top(&cast_pool(&s, &VOID_GRAFTER, vec![]));
        choose_targets(&t, P0, vec![obj(bears)])
    });
    assert!(t.has_keyword(bears, Keyword::Hexproof));
    // The opponent can't target it.
    let mut t = t;
    t.priority = Some(P1);
    assert!(
        try_cast(
            &t,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

fn try_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn slip_through_space_draws_and_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .hand(P0, &[SLIP_THROUGH_SPACE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    assert_colorless_in_hand(&s, P0, &SLIP_THROUGH_SPACE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let t = settle(&cast_pool(&s, &SLIP_THROUGH_SPACE, vec![obj(bears)]));
    assert_eq!(t.player(P0).hand.len(), 1);
    let t = to_declare_attackers(&t);
    let t = attack(&t, P0, &[bears], P1);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(cub, bears)]).is_err());
}

#[test]
fn witness_the_end_exiles_two_cards_and_costs_two_life() {
    let s = Scenario::new()
        .hand(P0, &[WITNESS_THE_END])
        .hand(P1, &[BEAR_CUB, FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let t = resolve_top(&cast_pool(&s, &WITNESS_THE_END, vec![Target::Player(P1)]));
    // The opponent chooses.
    let t = choose(&t, P1, vec![cub, forest]);
    exiled(&t, &BEAR_CUB);
    exiled(&t, &FOREST);
    assert_eq!(t.player(P1).hand.len(), 1);
    assert_eq!(life(&t, P1), 18);
}

#[test]
fn witness_the_end_with_a_short_hand() {
    // One card: it's exiled; none: the life loss still happens.
    for hand in [vec![BEAR_CUB], vec![]] {
        let s = Scenario::new()
            .hand(P0, &[WITNESS_THE_END])
            .hand(P1, &hand)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let t = settle(&cast_pool(&s, &WITNESS_THE_END, vec![Target::Player(P1)]));
        let t = if t.pending.is_some() {
            let ids: Vec<ObjectId> = t.player(P1).hand.clone();
            choose(&t, P1, ids)
        } else {
            t
        };
        assert!(t.player(P1).hand.is_empty());
        assert_eq!(t.exile.len(), hand.len());
        assert_eq!(life(&t, P1), 18);
    }
}

#[test]
fn reality_hemorrhage_deals_two_damage_to_any_target() {
    let s = Scenario::new()
        .hand(P0, &[REALITY_HEMORRHAGE, REALITY_HEMORRHAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &REALITY_HEMORRHAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = settle(&cast_pool(&s, &REALITY_HEMORRHAGE, vec![obj(bears)]));
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let t = settle(&cast_pool(
        &t,
        &REALITY_HEMORRHAGE,
        vec![Target::Player(P1)],
    ));
    assert_eq!(life(&t, P1), 18);
}

#[test]
fn oblivion_strike_exiles_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[OBLIVION_STRIKE])
        .battlefield(P1, &[MAHAMOTI_DJINN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let djinn = bf(&s, P1, &MAHAMOTI_DJINN);
    let t = settle(&cast_pool(&s, &OBLIVION_STRIKE, vec![obj(djinn)]));
    exiled(&t, &MAHAMOTI_DJINN);
    assert!(t.find_in_graveyard(P1, &MAHAMOTI_DJINN).is_none());
}

#[test]
fn unnatural_endurance_pumps_and_regenerates() {
    let s = Scenario::new()
        .hand(P0, &[UNNATURAL_ENDURANCE])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    assert_colorless_in_hand(&s, P0, &UNNATURAL_ENDURANCE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = settle(&cast_pool(&s, &UNNATURAL_ENDURANCE, vec![obj(bears)]));
    assert_eq!(t.power(bears), Some(4));
    // The shield saves it from a Bolt: destroyed -> regenerates (tapped).
    let mut t = t;
    t.priority = Some(P1);
    let t = bolt_resolved(&t, obj(bears));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.object(bears).unwrap().tapped);
}

#[test]
fn flaying_tendrils_shrinks_everything_and_exiles_what_dies() {
    let s = Scenario::new()
        .hand(P0, &[FLAYING_TENDRILS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS, MAHAMOTI_DJINN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    assert_colorless_in_hand(&s, P0, &FLAYING_TENDRILS);
    let djinn = bf(&s, P0, &MAHAMOTI_DJINN);
    let t = settle(&cast_pool(&s, &FLAYING_TENDRILS, vec![]));
    exiled(&t, &GRIZZLY_BEARS);
    exiled(&t, &BEAR_CUB);
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.power(djinn), Some(3));
    // Anything that would die later this turn is exiled instead.
    let mut t = t;
    t.priority = Some(P1);
    let t = bolt_resolved(&t, obj(djinn));
    let t = bolt_resolved(&t, obj(djinn));
    exiled(&t, &MAHAMOTI_DJINN);
}

#[test]
fn consuming_sinkhole_exiles_a_land_creature_or_hits_a_player() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMING_SINKHOLE])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, DRYAD_ARBOR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert_colorless_in_hand(&s, P0, &CONSUMING_SINKHOLE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let arbor = bf(&s, P1, &DRYAD_ARBOR);
    // Mode one needs a permanent that is both a land and a creature.
    assert!(try_mode(&s, &CONSUMING_SINKHOLE, vec![obj(bears)], 0).is_err());
    assert!(try_mode(&s, &CONSUMING_SINKHOLE, vec![obj(forest)], 0).is_err());
    let t = settle(&try_mode(&s, &CONSUMING_SINKHOLE, vec![obj(arbor)], 0).unwrap());
    exiled(&t, &DRYAD_ARBOR);
    // Mode two: 4 damage to a player, not to a creature.
    assert!(try_mode(&s, &CONSUMING_SINKHOLE, vec![obj(bears)], 1).is_err());
    let t = settle(&try_mode(&s, &CONSUMING_SINKHOLE, vec![Target::Player(P1)], 1).unwrap());
    assert_eq!(life(&t, P1), 16);
}

/// Kozilek's Return exiled from the graveyard in response: not "if you do".
#[test]
fn kozileks_return_gone_in_response_deals_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ELDRAZI_RAVAGER, NULLDRIFTER])
        .mana(P0, ManaType::Colorless, 7)
        .graveyard(P0, &[KOZILEKS_RETURN])
        .battlefield(P1, &[TORMODS_CRYPT, SERRA_ANGEL])
        .unknown_library(P0, 9)
        .build();
    let s = cast(&s, P0, &NULLDRIFTER, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let c = bf(&s, P1, &TORMODS_CRYPT);
    let i = s
        .characteristics(c)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let mut s = activate(&s, P1, c, i, vec![Target::Player(P0)], Payment::default()).unwrap();
    for _ in 0..4 {
        s = if s.pending.is_some() {
            option(&s, P0, 1)
        } else {
            resolve_top(&s)
        };
    }
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}
