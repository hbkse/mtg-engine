//! Behaviour tests for the blue Battle for Zendikar (BFZ) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn ready(s: &mut GameState, id: ObjectId) {
    s.object_mut(id).unwrap().summoning_sick = false;
}

/// Devoid: Benthic Infiltrator is colorless in hand though its cost is
/// blue; ingest exiles the top card of the damaged player's library, and
/// it can't be blocked.
#[test]
fn benthic_infiltrator_is_colorless_and_ingests() {
    let s = Scenario::new()
        .hand(P0, &[BENTHIC_INFILTRATOR])
        .battlefield(P0, &[BENTHIC_INFILTRATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let card = s.find_in_hand(P0, &BENTHIC_INFILTRATOR).unwrap();
    assert!(s.characteristics(card).unwrap().colors.is_empty());
    let id = s.find_on_battlefield(P0, &BENTHIC_INFILTRATOR).unwrap();
    let mut s = s;
    ready(&mut s, id);
    let s = hit_unblocked(&s, id);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).life, 19);
}

/// Mist Intruder: flying, ingest.
#[test]
fn mist_intruder_ingests() {
    let mut s = Scenario::new()
        .battlefield(P0, &[MIST_INTRUDER])
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, &MIST_INTRUDER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    ready(&mut s, id);
    let s = resolve_top(&hit_unblocked(&s, id));
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.exile.len(), 1);
}

/// Ruination Guide: other colorless creatures you control get +1/+0 (a
/// devoid creature is colorless); not itself, not a colored creature.
#[test]
fn ruination_guide_pumps_other_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[RUINATION_GUIDE, MIST_INTRUDER, GRIZZLY_BEARS])
        .build();
    let guide = s.find_on_battlefield(P0, &RUINATION_GUIDE).unwrap();
    let intruder = s.find_on_battlefield(P0, &MIST_INTRUDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(guide), Some(3));
    assert_eq!(s.power(intruder), Some(2));
    assert_eq!(s.power(bears), Some(2));
}

/// Salvage Drone: dying, you may draw then discard.
#[test]
fn salvage_drone_loots_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SALVAGE_DRONE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let drone = s.find_on_battlefield(P0, &SALVAGE_DRONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(drone)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "it died");
    let s = option(&resolve_top(&s), P0, 1);
    // Drew the one card, then discarded it (the only card in hand).
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Blinding Drone: {C}, {T}: tap target creature; colored mana can't pay {C}.
#[test]
fn blinding_drone_taps_for_colorless_mana() {
    let mut s = Scenario::new()
        .battlefield(P0, &[BLINDING_DRONE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let drone = s.find_on_battlefield(P0, &BLINDING_DRONE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    ready(&mut s, drone);
    let action = |s: &GameState| {
        apply(
            s,
            GameAction::activate(P0, drone, 1)
                .targets(vec![Target::Object(bears)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(action(&s).is_err(), "blue mana isn't {{C}}");
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let s = resolve_top(&action(&s).unwrap());
    assert!(s.object(bears).unwrap().tapped);
}

/// The payment for a spell cast for its awaken cost (its printed
/// alternative cost, rule 702.113a), from the mana pool.
fn awaken_cost() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// The land is a 0/0 Elemental creature land with haste and `n` +1/+1
/// counters (rule 702.113a).
fn assert_awakened(s: &GameState, land: ObjectId, n: i32) {
    let c = s.characteristics(land).unwrap();
    assert!(c.is_land() && c.is_creature(), "an awakened land");
    assert!(c.subtypes.iter().any(|t| t == "Elemental"));
    assert!(s.has_keyword(land, Keyword::Haste));
    assert_eq!((s.power(land), s.toughness(land)), (Some(n), Some(n)));
}

/// Casts `card` from P0's hand for its awaken cost with these targets (the
/// land last) and resolves it.
fn cast_awakened(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(awaken_cost())
            .build(),
    ))
}

/// Clutch of Currents: bounce target creature; awakened, a 3/3 land.
#[test]
fn clutch_of_currents_bounces_and_awakens() {
    let s = Scenario::new()
        .hand(P0, &[CLUTCH_OF_CURRENTS])
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast_awakened(
        &s,
        &CLUTCH_OF_CURRENTS,
        vec![Target::Object(bears), Target::Object(land)],
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_awakened(&s, land, 3);
}

/// Coastal Discovery: draw two; awakened, its only target is the land.
#[test]
fn coastal_discovery_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[COASTAL_DISCOVERY])
        .battlefield(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 5)
        .build();
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast_awakened(&s, &COASTAL_DISCOVERY, vec![Target::Object(land)]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_awakened(&s, land, 4);
}

/// Rush of Ice: tap target creature; it doesn't untap next untap step.
#[test]
fn rush_of_ice_taps_and_freezes() {
    let s = Scenario::new()
        .hand(P0, &[RUSH_OF_ICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUSH_OF_ICE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped);
}

/// Scatter to the Winds: counter target spell.
#[test]
fn scatter_to_the_winds_counters() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SCATTER_TO_THE_WINDS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mtg_engine::stack::StackSource::Spell(bolt) = s.stack[0].source else {
        panic!("a spell")
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCATTER_TO_THE_WINDS,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Part the Waterveil: an extra turn, and it's exiled.
#[test]
fn part_the_waterveil_takes_an_extra_turn() {
    let s = Scenario::new()
        .hand(P0, &[PART_THE_WATERVEIL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PART_THE_WATERVEIL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.turn.extra_turns.len(), 1);
    assert_eq!(s.exile.len(), 1);
}

/// Halimar Tidecaller: you may return a card with awaken from your
/// graveyard; land creatures you control have flying.
#[test]
fn halimar_tidecaller_returns_an_awaken_card() {
    let s = Scenario::new()
        .hand(P0, &[HALIMAR_TIDECALLER])
        .graveyard(P0, &[COASTAL_DISCOVERY, OPT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HALIMAR_TIDECALLER,
        vec![],
        Payment::from_pool(),
    ));
    let opt = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Opt")
        .unwrap();
    let discovery = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| *id != opt)
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(opt)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(discovery)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &COASTAL_DISCOVERY).is_some());
}

/// Cryptic Cruiser: devoid; the cost puts a card an opponent owns from
/// exile into that player's graveyard (not one its controller owns, and
/// not with none) and taps target creature.
#[test]
fn cryptic_cruiser_processes_to_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTIC_CRUISER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .exile(P1, &[LIGHTNING_BOLT])
        .exile(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let me = s.find_on_battlefield(P0, &CRYPTIC_CRUISER).unwrap();
    assert!(s.characteristics(me).unwrap().colors.is_empty());
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let pay = |id| Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(id)],
        ..Payment::from_pool()
    };
    let mine = exiled_owned_by(&s, P0)[0];
    assert!(activate(&s, P0, me, 1, vec![Target::Object(bears)], pay(mine)).is_err());
    let theirs = exiled_owned_by(&s, P1)[0];
    let s =
        resolve_top(&activate(&s, P0, me, 1, vec![Target::Object(bears)], pay(theirs)).unwrap());
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    // Nothing of theirs left in exile: it can't be activated.
    assert!(
        activate(
            &s,
            P0,
            me,
            1,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Oracle of Dust: processing draws a card, then discards one.
#[test]
fn oracle_of_dust_processes_to_loot() {
    let s = Scenario::new()
        .battlefield(P0, &[ORACLE_OF_DUST])
        .exile(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let me = s.find_on_battlefield(P0, &ORACLE_OF_DUST).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(exiled_owned_by(&s, P1)[0])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, me, 1, vec![], payment).unwrap());
    // The drawn card is the only one to discard.
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Murk Strider: entering, it may process to bounce target creature;
/// declining leaves both where they are.
#[test]
fn murk_strider_processes_to_bounce() {
    let s = Scenario::new()
        .hand(P0, &[MURK_STRIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .exile(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &MURK_STRIDER, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    let theirs = exiled_owned_by(&s, P1);
    let s = accept_and_choose(&s, P0, theirs);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Ulamog's Reclaimer: with only its controller's card in exile, nothing
/// is asked and nothing returns; with an opponent's, it returns an
/// instant from the graveyard.
#[test]
fn ulamogs_reclaimer_processes_to_regrow() {
    let enter = |exiled_by: PlayerId| {
        let s = Scenario::new()
            .hand(P0, &[ULAMOGS_RECLAIMER])
            .graveyard(P0, &[LIGHTNING_BOLT])
            .exile(exiled_by, &[FOREST])
            .mana(P0, ManaType::Blue, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ULAMOGS_RECLAIMER,
            vec![],
            Payment::from_pool(),
        ));
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(bolt)])
        } else {
            s
        };
        resolve_top(&s)
    };
    let s = enter(P0);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
    let s = enter(P1);
    let theirs = exiled_owned_by(&s, P1);
    let s = accept_and_choose(&s, P0, theirs);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// Eldrazi Skyspawner: devoid, flying; entering makes an Eldrazi Scion.
#[test]
fn eldrazi_skyspawner_makes_a_scion() {
    let s = Scenario::new()
        .hand(P0, &[ELDRAZI_SKYSPAWNER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &ELDRAZI_SKYSPAWNER).unwrap();
    assert!(s.characteristics(card).unwrap().colors.is_empty());
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ELDRAZI_SKYSPAWNER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        s.find_on_battlefield_named(P0, "Eldrazi Scion Token")
            .is_some()
    );
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn is_tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

#[test]
fn brilliant_spectrum_draws_per_color_then_discards_two() {
    let build = |colors: &[ManaType]| {
        let mut sc = Scenario::new()
            .hand(P0, &[BRILLIANT_SPECTRUM, BEAR_CUB, FOREST, ISLAND])
            .unknown_library(P0, 10);
        for c in colors {
            sc = sc.mana(P0, *c, 1);
        }
        sc.build()
    };
    // Four colors: draw four, then discard two.
    let s = build(&[
        ManaType::Blue,
        ManaType::Green,
        ManaType::Red,
        ManaType::Black,
    ]);
    let s = resolve_top(&cast_pool(&s, &BRILLIANT_SPECTRUM, vec![]));
    assert_eq!(hand_size(&s, P0), 3 + 4);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0], hand[1]]);
    assert_eq!(hand_size(&s, P0), 5);
    // Mono-blue (one color, four mana): draw one.
    let mut s = build(&[ManaType::Blue]);
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 3);
    let s = resolve_top(&cast_pool(&s, &BRILLIANT_SPECTRUM, vec![]));
    assert_eq!(hand_size(&s, P0), 3 + 1);
}

#[test]
fn cloud_manta_flies() {
    let s = Scenario::new().battlefield(P0, &[CLOUD_MANTA]).build();
    assert!(s.has_keyword(bf(&s, P0, &CLOUD_MANTA), Keyword::Flying));
}

#[test]
fn windrider_patrol_scries_two_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINDRIDER_PATROL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let w = bf(&s, P0, &WINDRIDER_PATROL);
    assert!(s.has_keyword(w, Keyword::Flying));
    let s = advance_until(&attack(&s, P0, &[w], P1), |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected a scry, got {other:?}"),
    }
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn wave_wing_elemental_gets_plus_two_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[WAVE_WING_ELEMENTAL])
        .hand(P0, &[ISLAND])
        .build();
    let w = bf(&s, P0, &WAVE_WING_ELEMENTAL);
    let s = settle(&play_land(&s, P0, &ISLAND));
    assert_eq!((s.power(w), s.toughness(w)), (Some(5), Some(6)));
}

#[test]
fn coralhelm_guide_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, CORALHELM_GUIDE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let guide = bf(&s, P0, &CORALHELM_GUIDE);
    let cub = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let i = ability_index(&s, guide, "can't be blocked");
    let s = settle(&activate(&s, P0, guide, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = advance_until(&attack(&s, P0, &[cub], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocker = bf(&s, P1, &BEAR_CUB);
    let refused = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker,
                attacker: cub,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

#[test]
fn dampening_pulse_shrinks_only_opposing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DAMPENING_PULSE, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(2));
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(2)));
}

#[test]
fn dispel_counters_an_instant_but_not_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, ALLIED_REINFORCEMENTS])
        .hand(P1, &[DISPEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let mut s = cast_pool(&s, &GIANT_GROWTH, vec![obj(cub)]);
    s.priority = Some(P1);
    let spell = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P1,
        &DISPEL,
        vec![obj(spell)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(2), "Giant Growth was countered");
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    // A sorcery isn't a legal target.
    let s = Scenario::new()
        .hand(P0, &[ALLIED_REINFORCEMENTS])
        .hand(P1, &[DISPEL])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let mut s = cast_pool(&s, &ALLIED_REINFORCEMENTS, vec![]);
    s.priority = Some(P1);
    let spell = spell_at(&s, 0);
    assert!(try_cast(&s, P1, &DISPEL, vec![obj(spell)], Payment::from_pool()).is_err());
}

#[test]
fn exert_influence_steals_only_with_enough_colors() {
    let build = |colors: &[ManaType]| {
        let mut sc = Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[EXERT_INFLUENCE]);
        for c in colors {
            sc = sc.mana(P0, *c, 1);
        }
        sc.build()
    };
    // Two colors: a power-2 creature is taken.
    let s = build(&[
        ManaType::Blue,
        ManaType::Green,
        ManaType::Green,
        ManaType::Green,
        ManaType::Green,
    ]);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &EXERT_INFLUENCE, vec![obj(cub)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // One color: power 2 is too much.
    let s = build(&[
        ManaType::Blue,
        ManaType::Blue,
        ManaType::Blue,
        ManaType::Blue,
        ManaType::Blue,
    ]);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &EXERT_INFLUENCE, vec![obj(cub)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn guardian_of_tazeem_taps_and_an_island_keeps_it_tapped() {
    let build = |land: OracleId| {
        Scenario::new()
            .battlefield(P0, &[GUARDIAN_OF_TAZEEM, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[land])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    // Forest: tapped, but it untaps as normal.
    let s = build(FOREST);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = play_land(&s, P0, &FOREST);
    let s = settle(&targets(&s, vec![obj(theirs)]));
    assert!(is_tapped(&s, theirs));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(!is_tapped(&s, theirs));
    // Island: it stays tapped through its controller's next untap step.
    let s = build(ISLAND);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = play_land(&s, P0, &ISLAND);
    let s = settle(&targets(&s, vec![obj(theirs)]));
    assert!(is_tapped(&s, theirs));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(is_tapped(&s, theirs));
    // ...and untaps in the one after that.
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert!(!is_tapped(&s, theirs));
}

#[test]
fn guardian_of_tazeem_cant_target_your_own_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_TAZEEM, BEAR_CUB])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty(), "no opposing creature to target");
}

#[test]
fn prism_array_counters_per_color_tap_and_scry() {
    let s = Scenario::new()
        .hand(P0, &[PRISM_ARRAY])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &PRISM_ARRAY, vec![]));
    let p = bf(&s, P0, &PRISM_ARRAY);
    let crystal = CounterKind::Named("crystal".into());
    assert_eq!(s.object(p).unwrap().counter(&crystal), 3);
    let i = ability_index(&s, p, "Tap target");
    let s = settle(&activate(&s, P0, p, i, vec![obj(theirs)], Payment::from_pool()).unwrap());
    assert!(is_tapped(&s, theirs));
    assert_eq!(s.object(p).unwrap().counter(&crystal), 2);
    // {W}{U}{B}{R}{G}: scry 3.
    let mut s = s;
    for c in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        s.player_mut(P0).mana_pool.add(c, 1);
    }
    let i = ability_index(&s, p, "Scry 3");
    let s = resolve_top(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 3),
        other => panic!("expected a scry, got {other:?}"),
    }
}

#[test]
fn retreat_to_coralhelm_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[RETREAT_TO_CORALHELM])
            .battlefield_tapped(P1, &[BEAR_CUB])
            .hand(P0, &[FOREST])
            .library(P0, &[BEAR_CUB, FOREST])
            .build()
    };
    // Untap target creature.
    let s = build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = play_land(&s, P0, &FOREST);
    let s = option(&s, P0, 0);
    let s = targets(&s, vec![obj(theirs)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1); // yes
    let s = option(&s, P0, 1); // untap
    assert!(!is_tapped(&s, theirs));
    // Declined: it stays tapped.
    let s = build();
    let s = play_land(&s, P0, &FOREST);
    let s = option(&s, P0, 0);
    let s = targets(&s, vec![obj(theirs_of(&s))]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(is_tapped(&s, theirs_of(&s)));
    // Scry 1.
    let s = build();
    let s = play_land(&s, P0, &FOREST);
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 1),
        other => panic!("expected a scry, got {other:?}"),
    }
}

fn theirs_of(s: &GameState) -> ObjectId {
    bf(s, P1, &BEAR_CUB)
}

#[test]
fn roilmages_trick_shrinks_opposing_creatures_per_color_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ROILMAGES_TRICK])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &ROILMAGES_TRICK, vec![]));
    assert_eq!(s.power(theirs), Some(-1));
    assert_eq!(s.power(mine), Some(2));
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn tightening_coils_shrinks_and_removes_flying() {
    let s = Scenario::new()
        .battlefield(P1, &[CLOUD_MANTA])
        .hand(P0, &[TIGHTENING_COILS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let manta = bf(&s, P1, &CLOUD_MANTA);
    let s = settle(&cast_pool(&s, &TIGHTENING_COILS, vec![obj(manta)]));
    assert_eq!(s.power(manta), Some(-3));
    assert!(!s.has_keyword(manta, Keyword::Flying));
}

#[test]
fn ugins_insight_scries_the_greatest_mana_value_then_draws_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .hand(P0, &[UGINS_INSIGHT])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 10)
        .build();
    let s = resolve_top(&cast_pool(&s, &UGINS_INSIGHT, vec![]));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 2, "Bear Cub has mana value 2"),
        other => panic!("expected a scry, got {other:?}"),
    }
    let s = keep_all(&s);
    assert_eq!(hand_size(&s, P0), 3);
}

// ----- Rulings -----

/// Ruling: once you've gained control, it doesn't matter what happens to
/// its power afterwards.
#[test]
fn exert_influence_control_lasts_when_power_rises() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EXERT_INFLUENCE, GIANT_GROWTH])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &EXERT_INFLUENCE, vec![obj(cub)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GIANT_GROWTH, vec![obj(cub)]));
    assert_eq!(s.power(cub), Some(5));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Ruling: its ability can target a creature that's already tapped, and
/// an Island still keeps it tapped.
#[test]
fn guardian_of_tazeem_can_target_a_tapped_creature_and_an_island_holds_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_TAZEEM])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[ISLAND])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = play_land(&s, P0, &ISLAND);
    let s = settle(&targets(&s, vec![obj(theirs)]));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(is_tapped(&s, theirs));
}

/// Ruling: castable with no opposing creatures; you simply draw.
#[test]
fn roilmages_trick_with_no_opposing_creatures_just_draws() {
    let s = Scenario::new()
        .hand(P0, &[ROILMAGES_TRICK])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&cast_pool(&s, &ROILMAGES_TRICK, vec![]));
    assert_eq!(hand_size(&s, P0), 1);
}

/// Ruling: an effect that gives the enchanted creature flying after the
/// Aura is attached still works.
#[test]
fn tightening_coils_doesnt_stop_flying_granted_later() {
    let s = Scenario::new()
        .battlefield(P1, &[KOR_SKY_CLIMBER])
        .hand(P0, &[TIGHTENING_COILS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::White, 2)
        .build();
    let k = bf(&s, P1, &KOR_SKY_CLIMBER);
    let s = settle(&cast_pool(&s, &TIGHTENING_COILS, vec![obj(k)]));
    let i = ability_index(&s, k, "gains flying");
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&activate(&s, P1, k, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(k, Keyword::Flying));
    assert_eq!(s.power(k), Some(-3));
}

/// Ruling: with X = 0 you don't scry at all (but still draw three).
#[test]
fn ugins_insight_with_no_permanents_doesnt_scry() {
    let s = Scenario::new()
        .hand(P0, &[UGINS_INSIGHT])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 10)
        .build();
    let s = settle(&cast_pool(&s, &UGINS_INSIGHT, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(hand_size(&s, P0), 3);
}
