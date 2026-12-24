//! Behaviour tests for the green Gatecrash (GTC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn blocks(
    s: &GameState,
    blockers: &[ObjectId],
    attacker: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(
            P1,
            blockers
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

/// Bloodrush (rule 207.2c): from hand, tap `lands` Forests: the attacking
/// Bear Cub gets the bonus until end of turn; the card is discarded. A
/// creature that isn't attacking can't be the target.
fn check_bloodrush(card: OracleId, lands: usize, bonus: (i32, i32), keyword: Option<Keyword>) {
    let forests = vec![FOREST; lands];
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P0, &forests)
        .hand(P0, std::slice::from_ref(&card))
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let idle = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Forest"))
        .collect();
    let in_hand = s.find_in_hand(P0, &card).unwrap();
    let i = ability_index(&s, in_hand, "Bloodrush");
    let s = attack_with(&s, &[bear]);
    assert!(
        activate(
            &s,
            P0,
            in_hand,
            i,
            vec![Target::Object(idle)],
            Payment::tap(&lands)
        )
        .is_err(),
        "only an attacking creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            in_hand,
            i,
            vec![Target::Object(bear)],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bear), (Some(2 + bonus.0), Some(2 + bonus.1)));
    if let Some(k) = keyword {
        assert!(s.has_keyword(bear, k));
    }
    assert!(s.find_in_hand(P0, &card).is_none());
    assert!(s.find_in_graveyard(P0, &card).is_some(), "discarded");
}

// ----- Bloodrush ---------------------------------------------------------------------

/// Scab-Clan Charger: bloodrush +2/+4.
#[test]
fn scab_clan_charger_bloodrushes() {
    check_bloodrush(SCAB_CLAN_CHARGER, 2, (2, 4), None);
}

/// Slaughterhorn: bloodrush +3/+2.
#[test]
fn slaughterhorn_bloodrushes() {
    check_bloodrush(SLAUGHTERHORN, 1, (3, 2), None);
}

/// Skarrg Goliath: trample; bloodrush +9/+9 and trample.
#[test]
fn skarrg_goliath_bloodrushes() {
    check_bloodrush(SKARRG_GOLIATH, 7, (9, 9), Some(Keyword::Trample));
    let s = Scenario::new().battlefield(P0, &[SKARRG_GOLIATH]).build();
    let goliath = s.find_on_battlefield(P0, &SKARRG_GOLIATH).unwrap();
    assert!(s.has_keyword(goliath, Keyword::Trample));
}

/// Wasteland Viper: deathtouch; bloodrush +1/+2 and deathtouch.
#[test]
fn wasteland_viper_bloodrushes() {
    check_bloodrush(WASTELAND_VIPER, 1, (1, 2), Some(Keyword::Deathtouch));
    let s = Scenario::new().battlefield(P0, &[WASTELAND_VIPER]).build();
    let viper = s.find_on_battlefield(P0, &WASTELAND_VIPER).unwrap();
    assert!(s.has_keyword(viper, Keyword::Deathtouch));
}

// ----- Evolve ------------------------------------------------------------------------------

/// Adaptive Snapjaw: evolve compares power and toughness separately (a 3/3
/// has greater toughness than a 6/2).
#[test]
fn adaptive_snapjaw_evolves_on_greater_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[ADAPTIVE_SNAPJAW])
        .hand(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let snapjaw = s.find_on_battlefield(P0, &ADAPTIVE_SNAPJAW).unwrap();
    // A 2/1 isn't greater in either stat.
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(counters(&s, snapjaw), 0);
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, snapjaw), 1);
    assert_eq!(pt(&s, snapjaw), (Some(7), Some(3)));
}

/// Crocanura: reach and evolve.
#[test]
fn crocanura_has_reach_and_evolves() {
    let s = Scenario::new()
        .battlefield(P0, &[CROCANURA])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let croc = s.find_on_battlefield(P0, &CROCANURA).unwrap();
    assert!(s.has_keyword(croc, Keyword::Reach));
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, croc), 1);
}

/// Experiment One: evolve; remove two +1/+1 counters: regenerate it.
#[test]
fn experiment_one_evolves_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENT_ONE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let one = s.find_on_battlefield(P0, &EXPERIMENT_ONE).unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, one), 1);

    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENT_ONE])
        .counters(P0, &EXPERIMENT_ONE, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let one = s.find_on_battlefield(P0, &EXPERIMENT_ONE).unwrap();
    let i = ability_index(&s, one, "Regenerate it");
    let s = resolve_top(&activate(&s, P0, one, i, vec![], Payment::default()).unwrap());
    assert_eq!(counters(&s, one), 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(one)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &EXPERIMENT_ONE).is_some(),
        "regenerated"
    );
    assert!(s.object(one).unwrap().tapped);
    // It can't pay with fewer than two counters.
    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENT_ONE])
        .counters(P0, &EXPERIMENT_ONE, CounterKind::PlusOnePlusOne, 1)
        .build();
    let one = s.find_on_battlefield(P0, &EXPERIMENT_ONE).unwrap();
    let i = ability_index(&s, one, "Regenerate it");
    assert!(activate(&s, P0, one, i, vec![], Payment::default()).is_err());
}

/// Gyre Sage: evolve; {T}: add {G} for each +1/+1 counter on it.
#[test]
fn gyre_sage_taps_for_mana_per_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GYRE_SAGE])
        .counters(P0, &GYRE_SAGE, CounterKind::PlusOnePlusOne, 3)
        .build();
    let sage = s.find_on_battlefield(P0, &GYRE_SAGE).unwrap();
    let i = s
        .characteristics(sage)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, sage, i, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);

    let s = Scenario::new()
        .battlefield(P0, &[GYRE_SAGE])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let sage = s.find_on_battlefield(P0, &GYRE_SAGE).unwrap();
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, sage), 1);
}

// ----- Spells and Auras ----------------------------------------------------------------------

/// Alpha Authority: enchanted creature has hexproof and can't be blocked by
/// more than one creature.
#[test]
fn alpha_authority_grants_hexproof_and_limits_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .attached(P0, &ALPHA_AUTHORITY, P0, &HILL_GIANT)
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(giant, Keyword::Hexproof));
    let s = attack_with(&s, &[giant]);
    let s = to_declare_blockers(&s);
    assert!(blocks(&s, &[bear, bears], giant).is_err(), "two blockers");
    assert!(blocks(&s, &[bear], giant).is_ok());
}

/// Burst of Strength: a +1/+1 counter and untap target creature.
#[test]
fn burst_of_strength_adds_a_counter_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[BURST_OF_STRENGTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_OF_STRENGTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bear), 1);
    assert!(!s.object(bear).unwrap().tapped);
    // An untapped creature is a legal target too.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BURST_OF_STRENGTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_OF_STRENGTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bear), 1);
}

/// Forced Adaptation: at the beginning of your upkeep, put a +1/+1 counter on
/// enchanted creature (the creature it was enchanting if the Aura is gone
/// when the ability resolves).
#[test]
fn forced_adaptation_grows_the_creature_each_upkeep() {
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS])
            .attached(P0, &FORCED_ADAPTATION, P0, &BEAR_CUB)
            .hand(P0, &[DISENCHANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let to_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        })
    };
    let s = to_upkeep(&setup());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&s);
    assert_eq!(counters(&s, bear), 1);
    // The Aura leaves the battlefield in response: the creature it was
    // enchanting still gets the counter.
    let s = to_upkeep(&setup());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let aura = s.find_on_battlefield(P0, &FORCED_ADAPTATION).unwrap();
    let plains: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Plains"))
        .collect();
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::tap(&plains),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FORCED_ADAPTATION).is_none());
    assert_eq!(counters(&s, bear), 1);
}

/// Hindervines: prevent all combat damage that would be dealt this turn by
/// creatures with no +1/+1 counters on them.
#[test]
fn hindervines_prevents_damage_from_creatures_without_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[HINDERVINES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forests: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Forest"))
        .collect();
    let s = attack(&s, P1, &[giant, bear], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &HINDERVINES, vec![], Payment::tap(&forests)));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.player(P0).life,
        17,
        "only the creature with a counter hit"
    );
}

/// Miming Slime: an X/X green Ooze, X the greatest power among your creatures.
#[test]
fn miming_slime_copies_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MIMING_SLIME])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIMING_SLIME, vec![], Payment::from_pool()));
    let ooze = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == "Ooze Token"))
        .expect("an Ooze");
    assert_eq!(pt(&s, ooze), (Some(3), Some(3)));
}

/// With no creature the Ooze is 0/0 and dies.
#[test]
fn miming_slime_without_creatures_makes_a_dead_ooze() {
    let s = Scenario::new()
        .hand(P0, &[MIMING_SLIME])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIMING_SLIME, vec![], Payment::from_pool()));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.permanents_controlled_by(P0).is_empty());
}

/// Predator's Rapport: you gain life equal to target creature you control's
/// power plus its toughness.
#[test]
fn predators_rapport_gains_power_plus_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PREDATORS_RAPPORT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PREDATORS_RAPPORT,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREDATORS_RAPPORT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26);
}

/// Wildwood Rebirth: return target creature card from your graveyard to your hand.
#[test]
fn wildwood_rebirth_returns_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[WILDWOOD_REBIRTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    for illegal in [shock, giant] {
        assert!(
            try_cast(
                &s,
                P0,
                &WILDWOOD_REBIRTH,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILDWOOD_REBIRTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

// ----- Creatures ---------------------------------------------------------------------------------

/// Crowned Ceratok: trample; each creature you control with a +1/+1 counter
/// has trample.
#[test]
fn crowned_ceratok_grants_trample_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[CROWNED_CERATOK, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ceratok = s.find_on_battlefield(P0, &CROWNED_CERATOK).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(ceratok, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(giant, Keyword::Trample));
}

/// Disciple of the Old Ways: {R}: gains first strike until end of turn.
#[test]
fn disciple_of_the_old_ways_gains_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[DISCIPLE_OF_THE_OLD_WAYS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let d = s
        .find_on_battlefield(P0, &DISCIPLE_OF_THE_OLD_WAYS)
        .unwrap();
    let i = ability_index(&s, d, "first strike");
    let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(d, Keyword::FirstStrike));
}

/// Giant Adephage: trample; whenever it deals combat damage to a player,
/// create a token that's a copy of it.
#[test]
fn giant_adephage_copies_itself() {
    let s = Scenario::new().battlefield(P0, &[GIANT_ADEPHAGE]).build();
    let adephage = s.find_on_battlefield(P0, &GIANT_ADEPHAGE).unwrap();
    assert!(s.has_keyword(adephage, Keyword::Trample));
    let s = settle(&hit_unblocked(&s, adephage));
    assert_eq!(s.player(P1).life, 13);
    let copies: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Giant Adephage")
        })
        .collect();
    assert_eq!(copies.len(), 2);
    let token = copies.into_iter().find(|id| *id != adephage).unwrap();
    assert_eq!(pt(&s, token), (Some(7), Some(7)));
}

/// Greenside Watcher: {T}: untap target Gate.
#[test]
fn greenside_watcher_untaps_a_gate() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENSIDE_WATCHER])
        .battlefield_tapped(P0, &[AZORIUS_GUILDGATE])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let watcher = s.find_on_battlefield(P0, &GREENSIDE_WATCHER).unwrap();
    let gate = s.find_on_battlefield(P0, &AZORIUS_GUILDGATE).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, watcher, "Untap target Gate");
    assert!(
        activate(
            &s,
            P0,
            watcher,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err(),
        "not a Gate"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            watcher,
            i,
            vec![Target::Object(gate)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(gate).unwrap().tapped);
    assert!(s.object(watcher).unwrap().tapped);
}

/// Ivy Lane Denizen: whenever another green creature you control enters, put a
/// +1/+1 counter on target creature.
#[test]
fn ivy_lane_denizen_adds_a_counter_for_green_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[IVY_LANE_DENIZEN])
        .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let denizen = s.find_on_battlefield(P0, &IVY_LANE_DENIZEN).unwrap();
    // A white creature doesn't trigger it.
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(denizen)]));
    assert_eq!(counters(&s, denizen), 1);
}

/// Rust Scarab: whenever it becomes blocked, you may destroy target artifact
/// or enchantment defending player controls.
#[test]
fn rust_scarab_destroys_an_artifact_when_blocked() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[RUST_SCARAB])
            .battlefield(P1, &[SOL_RING, BEAR_CUB, FOREST])
            .build()
    };
    let s = setup();
    let scarab = s.find_on_battlefield(P0, &RUST_SCARAB).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[scarab]);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: scarab,
            }],
        )
        .build(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let destroyed = option(&s, P0, 1);
    assert!(destroyed.find_on_battlefield(P1, &SOL_RING).is_none());
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Spire Tracer: can't be blocked except by creatures with flying or reach.
#[test]
fn spire_tracer_can_be_blocked_only_by_flying_or_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIRE_TRACER])
        .battlefield(P1, &[BEAR_CUB, WIND_DRAKE, GIANT_SPIDER])
        .build();
    let tracer = s.find_on_battlefield(P0, &SPIRE_TRACER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let drake = s.find_on_battlefield(P1, &WIND_DRAKE).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = attack_with(&s, &[tracer]);
    let s = to_declare_blockers(&s);
    assert!(blocks(&s, &[bear], tracer).is_err());
    assert!(blocks(&s, &[drake], tracer).is_ok());
    assert!(blocks(&s, &[spider], tracer).is_ok());
}

/// Sylvan Primordial: reach; when it enters, destroy target noncreature
/// permanent an opponent controls, then search for up to X Forest cards, X
/// the permanents destroyed this way, onto the battlefield tapped.
#[test]
fn sylvan_primordial_destroys_a_permanent_and_fetches_forests() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, BEAR_CUB])
        .hand(P0, &[SYLVAN_PRIMORDIAL])
        .library(P0, &[FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 7)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYLVAN_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let primordial = s.find_on_battlefield(P0, &SYLVAN_PRIMORDIAL).unwrap();
    assert!(s.has_keyword(primordial, Keyword::Reach));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature isn't a legal target"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    // One permanent destroyed: search for up to one Forest.
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    let forests: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Forest"))
        .collect();
    assert_eq!(forests.len(), 1);
    assert!(s.object(forests[0]).unwrap().tapped);
}

/// Casts `card` from hand and resolves everything it causes.
fn enter(s: &GameState, card: &OracleId) -> GameState {
    let mut s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn adaptive_snapjaw_evolves_on_greater_toughness_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ADAPTIVE_SNAPJAW])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let me = s.find_on_battlefield(P0, &ADAPTIVE_SNAPJAW).unwrap();
    // 2/2 is bigger in neither stat of 6/2.
    let s = enter(&s, &GRIZZLY_BEARS);
    assert_eq!(plus_counters(&s, me), 0);
    // 3/3 has greater toughness.
    let s = enter(&s, &HILL_GIANT);
    assert_eq!(plus_counters(&s, me), 1);
    assert_eq!((s.power(me), s.toughness(me)), (Some(7), Some(3)));
}

#[test]
fn experiment_one_evolves_and_regenerates_for_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENT_ONE])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let me = s.find_on_battlefield(P0, &EXPERIMENT_ONE).unwrap();
    let s = enter(&s, &GRIZZLY_BEARS);
    assert_eq!(plus_counters(&s, me), 1);
    let i = ability_index(&s, me, "Regenerate");
    // One counter isn't enough to pay.
    assert!(activate(&s, P0, me, i, vec![], Payment::from_pool()).is_err());
    let s = enter(&s, &HILL_GIANT);
    assert_eq!(plus_counters(&s, me), 2);
}

#[test]
fn experiment_one_removes_two_counters_to_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENT_ONE])
        .counters(P0, &EXPERIMENT_ONE, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &EXPERIMENT_ONE).unwrap();
    let i = ability_index(&s, me, "Regenerate");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, me), 0);
    // A 1/1 again, but shielded: the Bolt's damage regenerates it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    let o = s.object(me).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
    assert_eq!(o.damage, 0);
}

#[test]
fn gyre_sage_adds_green_for_each_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GYRE_SAGE])
        .counters(P0, &GYRE_SAGE, CounterKind::PlusOnePlusOne, 3)
        .build();
    let me = s.find_on_battlefield(P0, &GYRE_SAGE).unwrap();
    let s = activate(&s, P0, me, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

// ----- Battalion and bloodrush (ability words, rule 207.2c) -----

/// P0 attacks with a Grizzly Bears and, from the declare attackers step,
/// bloodrushes `card` (in hand, its cost paid by tapping `lands`) onto it.
fn bloodrush_onto_attacker(card: &OracleId, lands: &[OracleId]) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, lands)
        .battlefield(P1, &[GRIZZLY_BEARS]);
    sc = sc.library(P0, &[FOREST; 8]).library(P1, &[FOREST; 8]);
    let s = sc.build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(&s, hand_card, "Bloodrush");
    // Not before it attacks: "target attacking creature".
    assert!(
        activate(
            &s,
            P0,
            hand_card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &[bears], P1);
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    for land in lands {
        s = act(&s, GameAction::activate(P0, land, 0).build());
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hand_card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P0, card).is_some(),
        "discarded as a cost"
    );
    (s, bears)
}

#[test]
fn scab_clan_charger_bloodrushes_plus_two_plus_four() {
    let (s, bears) = bloodrush_onto_attacker(&SCAB_CLAN_CHARGER, &[FOREST, FOREST]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(6)));
}

#[test]
fn skarrg_goliath_has_trample_and_bloodrushes_nine_nine() {
    let (s, bears) = bloodrush_onto_attacker(
        &SKARRG_GOLIATH,
        &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(11), Some(11)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn slaughterhorn_bloodrushes_plus_three_plus_two() {
    let (s, bears) = bloodrush_onto_attacker(&SLAUGHTERHORN, &[FOREST]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(4)));
}

#[test]
fn wasteland_viper_has_deathtouch_and_bloodrushes_it() {
    let (s, bears) = bloodrush_onto_attacker(&WASTELAND_VIPER, &[FOREST]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// Serene Remembrance: the spell itself and up to three target cards from
/// one graveyard are shuffled into their owners' libraries (rule 701.24a);
/// the spell doesn't end in the graveyard (608.2n).
#[test]
fn serene_remembrance_shuffles_itself_and_the_targets_away() {
    let s = Scenario::new()
        .hand(P0, &[SERENE_REMEMBRANCE])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let targets = s
        .player(P1)
        .graveyard
        .iter()
        .map(|id| Target::Object(*id))
        .collect();
    let s = settle(&cast(
        &s,
        P0,
        &SERENE_REMEMBRANCE,
        targets,
        Payment::from_pool(),
    ));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 3);
    assert!(s.player(P0).graveyard.is_empty(), "not in the graveyard");
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "shuffled into its owner's library"
    );
}

/// Serene Remembrance with no targets ("up to three") still shuffles
/// itself into its owner's library.
#[test]
fn serene_remembrance_with_no_targets_shuffles_itself_away() {
    let s = Scenario::new()
        .hand(P0, &[SERENE_REMEMBRANCE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SERENE_REMEMBRANCE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Serene Remembrance: the targets must all be in a single graveyard.
#[test]
fn serene_remembrance_targets_a_single_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SERENE_REMEMBRANCE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mine = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let card = s.find_in_hand(P0, &SERENE_REMEMBRANCE).unwrap();
    let both = GameAction::cast(P0, card)
        .targets(vec![Target::Object(mine), Target::Object(theirs)])
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err());
}

// ----- Ooze Flux -----

fn ooze_flux_board() -> (GameState, ObjectId, ObjectId, ObjectId) {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[OOZE_FLUX, GRIZZLY_BEARS, BEAR_CUB])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1),
        P0,
        "{1}{G}",
    )
    .build();
    let flux = s.find_on_battlefield(P0, &OOZE_FLUX).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    (s, flux, bears, cub)
}

fn removing(parts: Vec<(ObjectId, u32)>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(
            parts
                .into_iter()
                .map(|(id, n)| (id, CounterKind::PlusOnePlusOne, n))
                .collect(),
        )],
        ..Payment::from_pool()
    }
}

// Counters removed from among several creatures: an X/X Ooze for the X
// removed.
#[test]
fn ooze_flux_makes_an_ooze_as_big_as_the_counters_removed() {
    let (s, flux, bears, cub) = ooze_flux_board();
    let s = activate_x(
        &s,
        P0,
        flux,
        0,
        vec![],
        removing(vec![(bears, 2), (cub, 1)]),
        3,
    )
    .unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let s = resolve_top(&s);
    let ooze = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.characteristics(*id).unwrap().name == "Ooze Token")
        .expect("an Ooze token");
    assert_eq!(s.power(ooze), Some(3));
    assert_eq!(s.toughness(ooze), Some(3));
}

// "One or more": removing no counters isn't a legal cost.
#[test]
fn ooze_flux_needs_at_least_one_counter() {
    let (s, flux, bears, _) = ooze_flux_board();
    assert!(activate_x(&s, P0, flux, 0, vec![], removing(vec![]), 0).is_err());
    assert!(activate_x(&s, P0, flux, 0, vec![], removing(vec![(bears, 1)]), 1).is_ok());
}
