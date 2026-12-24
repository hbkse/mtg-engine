//! Behaviour tests for the white Aether Revolt (AER) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Shared helpers ------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A test Vehicle: 3/3, crew 1.
fn test_vehicle() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-vehicle-aer"), "Test Vehicle", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(1))
}

fn vehicle_id() -> OracleId {
    OracleId::new("test-vehicle-aer")
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn servos(s: &GameState) -> usize {
    s.permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Servo Token"))
        .count()
}

/// Taps `creatures` to pay a crew cost.
fn tapping(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

/// Answers a pending trigger-target prompt (when the engine asks one: a
/// single candidate is chosen without asking) and resolves the stack.
fn target_trigger(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

/// Whether choosing `targets` for the pending trigger is refused.
fn refuses_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Declares `attackers` against `defender`, the result for refusals.
fn try_attack(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    defender: PlayerId,
) -> Result<GameState, InvalidAction> {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(defender),
        })
        .collect();
    apply(
        s,
        GameAction::declare_attackers(player, attackers).build(),
        &ApplyFlags::NONE,
    )
}

/// Casts Lightning Bolt from P0's hand at `target` and resolves it.
fn bolt(s: &GameState, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// A position with `card` in P0's hand, mana for it ({W} and `generic`
/// colorless) and for a Lightning Bolt, Grizzly Bears on both sides.
fn revolt_position(card: &OracleId, white: u32, generic: u32) -> GameState {
    Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, white)
        .mana(P0, ManaType::Colorless, generic)
        .build()
}

/// The position after a permanent left under P0's control (`own`) or
/// under the opponent's.
fn after_leaving(s: &GameState, own: bool) -> GameState {
    let owner = if own { P0 } else { P1 };
    bolt(s, s.find_on_battlefield(owner, &GRIZZLY_BEARS).unwrap())
}

/// Casts `card` from P0's hand and resolves it (its enters trigger is left
/// on the stack or pending).
fn cast_it(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

// ----- Spells and auras -----------------------------------------------------

/// Aerial Modification: enchanting a Vehicle makes it a creature (and the
/// Aura's bonus applies); enchanting a creature gives +2/+2 and flying.
#[test]
fn aerial_modification_animates_a_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[AERIAL_MODIFICATION])
        .permanent(P0, test_vehicle())
        .mana(P0, ManaType::White, 5)
        .build();
    let vehicle = s.find_on_battlefield(P0, &vehicle_id()).unwrap();
    assert!(!s.is_creature(vehicle));
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERIAL_MODIFICATION,
        vec![Target::Object(vehicle)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(vehicle));
    assert_eq!((s.power(vehicle), s.toughness(vehicle)), (Some(5), Some(5)));
    assert!(s.has_keyword(vehicle, Keyword::Flying));
}

#[test]
fn aerial_modification_pumps_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[AERIAL_MODIFICATION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERIAL_MODIFICATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.has_keyword(giant, Keyword::Flying));
}

/// Aerial Modification enchants only a creature or a Vehicle.
#[test]
fn aerial_modification_refuses_other_permanents() {
    let s = Scenario::new()
        .hand(P0, &[AERIAL_MODIFICATION])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 5)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AERIAL_MODIFICATION,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Aeronaut Admiral: flying; Vehicles you control have flying (not the
/// opponent's).
#[test]
fn aeronaut_admiral_gives_your_vehicles_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[AERONAUT_ADMIRAL])
        .permanent(P0, test_vehicle())
        .permanent(P1, test_vehicle())
        .build();
    let admiral = s.find_on_battlefield(P0, &AERONAUT_ADMIRAL).unwrap();
    assert!(s.has_keyword(admiral, Keyword::Flying));
    let mine = s.find_on_battlefield(P0, &vehicle_id()).unwrap();
    let theirs = s.find_on_battlefield(P1, &vehicle_id()).unwrap();
    assert!(s.has_keyword(mine, Keyword::Flying));
    assert!(!s.has_keyword(theirs, Keyword::Flying));
}

/// Airdrop Aeronauts: revolt: gain 5 life when it enters if a permanent
/// left the battlefield under your control this turn.
#[test]
fn airdrop_aeronauts_gains_life_with_revolt() {
    let s = revolt_position(&AIRDROP_AERONAUTS, 2, 3);
    let none = settle(&cast_it(&s, &AIRDROP_AERONAUTS));
    assert_eq!(none.player(P0).life, 20);
    let aeronauts = none.find_on_battlefield(P0, &AIRDROP_AERONAUTS).unwrap();
    assert!(none.has_keyword(aeronauts, Keyword::Flying));
    let theirs = settle(&cast_it(&after_leaving(&s, false), &AIRDROP_AERONAUTS));
    assert_eq!(theirs.player(P0).life, 20, "an opponent's permanent");
    let mine = settle(&cast_it(&after_leaving(&s, true), &AIRDROP_AERONAUTS));
    assert_eq!(mine.player(P0).life, 25);
}

/// Alley Evasion: +1/+2, or return a creature you control to hand.
#[test]
fn alley_evasion_has_two_modes() {
    let s = Scenario::new()
        .hand(P0, &[ALLEY_EVASION, ALLEY_EVASION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    for mode in [0, 1] {
        assert!(
            apply(
                &s,
                GameAction::cast(P0, s.find_in_hand(P0, &ALLEY_EVASION).unwrap())
                    .targets(vec![Target::Object(giant)])
                    .payment(Payment::from_pool())
                    .mode(Some(mode))
                    .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let pumped = resolve_top(&cast_mode(
        &s,
        P0,
        &ALLEY_EVASION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(
        (pumped.power(bears), pumped.toughness(bears)),
        (Some(3), Some(4))
    );
    let returned = resolve_top(&cast_mode(
        &pumped,
        P0,
        &ALLEY_EVASION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(returned.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Audacious Infiltrator: can't be blocked by artifact creatures.
#[test]
fn audacious_infiltrator_evades_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AUDACIOUS_INFILTRATOR])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let attacker = s.find_on_battlefield(P0, &AUDACIOUS_INFILTRATOR).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked(thopter).is_err());
    assert!(blocked(bears).is_ok());
}

/// Call for Unity: revolt at your end step puts a unity counter on it;
/// creatures you control get +1/+1 for each (not the opponent's).
#[test]
fn call_for_unity_counts_unity_counters() {
    let kind = CounterKind::Named("unity".into());
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[CALL_FOR_UNITY, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &CALL_FOR_UNITY, kind.clone(), 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let unity = s.find_on_battlefield(P0, &CALL_FOR_UNITY).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(giant), Some(4), "one counter already");
    assert_eq!(s.power(theirs), Some(2));
    // No revolt, or only an opponent's permanent left: no new counter.
    let quiet = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert_eq!(quiet.object(unity).unwrap().counter(&kind), 1);
    let opp = bolt(&s, theirs);
    let opp = settle(&advance_until(&opp, |s| s.turn.step == Step::End));
    assert_eq!(opp.object(unity).unwrap().counter(&kind), 1);
    // One of yours left: a second counter.
    let own = bolt(&s, mine);
    let own = settle(&advance_until(&own, |s| s.turn.step == Step::End));
    assert_eq!(own.object(unity).unwrap().counter(&kind), 2);
    assert_eq!(own.power(giant), Some(5));
}

/// Caught in the Brights: the enchanted creature can't attack or block, and
/// when a Vehicle you control attacks, exile it.
#[test]
fn caught_in_the_brights_exiles_when_a_vehicle_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P0, test_vehicle())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &CAUGHT_IN_THE_BRIGHTS, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let vehicle = s.find_on_battlefield(P0, &vehicle_id()).unwrap();
    let i = ability_index(&s, vehicle, "Crew");
    let crewed = settle(&activate(&s, P0, vehicle, i, vec![], tapping(&[bears])).unwrap());
    let at_attackers = advance_until(&crewed, |s| s.turn.step == Step::DeclareAttackers);
    // A creature attacking doesn't exile it.
    let giant_attack = settle(&attack(&at_attackers, P0, &[giant], P1));
    assert!(
        giant_attack
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_some()
    );
    let attacked = settle(&attack(&at_attackers, P0, &[vehicle], P1));
    assert!(attacked.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        attacked
            .exile
            .iter()
            .any(|id| attacked.object(*id).unwrap().card.name == "Grizzly Bears")
    );
}

#[test]
fn caught_in_the_brights_stops_attacking_and_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &CAUGHT_IN_THE_BRIGHTS, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(try_attack(&s, P1, &[bears], P0).is_err());
    assert!(try_attack(&s, P1, &[giant], P0).is_ok());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &CAUGHT_IN_THE_BRIGHTS, P1, &GRIZZLY_BEARS)
        .build();
    let attacker = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Consulate Crackdown: exile all artifacts your opponents control until it
/// leaves the battlefield (yours stay).
#[test]
fn consulate_crackdown_exiles_their_artifacts_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[CONSULATE_CRACKDOWN, DISENCHANT])
        .battlefield(P0, &[ARCANE_SIGNET])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = settle(&cast_it(&s, &CONSULATE_CRACKDOWN));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &ARCANE_SIGNET).is_some());
    let crackdown = s.find_on_battlefield(P0, &CONSULATE_CRACKDOWN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(crackdown)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}

/// Conviction: enchanted creature gets +1/+3; {W}: return it to hand.
#[test]
fn conviction_pumps_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CONVICTION, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(5)));
    let aura = s.find_on_battlefield(P0, &CONVICTION).unwrap();
    let i = ability_index(&s, aura, "Return this Aura");
    let s = settle(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &CONVICTION).is_some());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

/// Countless Gears Renegade: revolt: a Servo.
#[test]
fn countless_gears_renegade_makes_a_servo_with_revolt() {
    let s = revolt_position(&COUNTLESS_GEARS_RENEGADE, 1, 1);
    let none = settle(&cast_it(&s, &COUNTLESS_GEARS_RENEGADE));
    assert_eq!(servos(&none), 0);
    let theirs = settle(&cast_it(
        &after_leaving(&s, false),
        &COUNTLESS_GEARS_RENEGADE,
    ));
    assert_eq!(servos(&theirs), 0);
    let mine = settle(&cast_it(
        &after_leaving(&s, true),
        &COUNTLESS_GEARS_RENEGADE,
    ));
    assert_eq!(servos(&mine), 1);
}

/// Dawnfeather Eagle: flying; creatures you control get +1/+1 and
/// vigilance until end of turn when it enters (not the opponent's).
#[test]
fn dawnfeather_eagle_pumps_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DAWNFEATHER_EAGLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast_it(&s, &DAWNFEATHER_EAGLE));
    let eagle = s.find_on_battlefield(P0, &DAWNFEATHER_EAGLE).unwrap();
    assert!(s.has_keyword(eagle, Keyword::Flying));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert_eq!(s.power(eagle), Some(4));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
    assert!(!s.has_keyword(giant, Keyword::Vigilance));
}

/// Deadeye Harpooner: revolt: destroy target tapped creature an opponent
/// controls.
#[test]
fn deadeye_harpooner_destroys_a_tapped_creature_with_revolt() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, DEADEYE_HARPOONER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Without revolt nothing triggers.
    let none = settle(&cast_it(&s, &DEADEYE_HARPOONER));
    assert!(none.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = bolt(&s, mine);
    let s = cast_it(&s, &DEADEYE_HARPOONER);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(refuses_targets(&s, P0, vec![Target::Object(giant)]));
    let s = target_trigger(&s, P0, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Decommission: destroy an artifact or enchantment; revolt (its own
/// target leaving counts): gain 3 life.
#[test]
fn decommission_gains_life_with_revolt() {
    let s = Scenario::new()
        .hand(P0, &[DECOMMISSION, LIGHTNING_BOLT])
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[ARCANE_SIGNET, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let theirs = s.find_on_battlefield(P1, &ARCANE_SIGNET).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DECOMMISSION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let none = settle(&cast(
        &s,
        P0,
        &DECOMMISSION,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(none.find_on_battlefield(P1, &ARCANE_SIGNET).is_none());
    assert_eq!(none.player(P0).life, 20);
    let own = settle(&cast(
        &s,
        P0,
        &DECOMMISSION,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert_eq!(own.player(P0).life, 23);
    let earlier = bolt(&s, s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let earlier = settle(&cast(
        &earlier,
        P0,
        &DECOMMISSION,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(earlier.player(P0).life, 23);
}

/// Deft Dismissal: 3 damage divided among attacking or blocking creatures.
#[test]
fn deft_dismissal_divides_damage_among_combatants() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[DEFT_DISMISSAL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[giant, bears], P0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &DEFT_DISMISSAL,
            vec![Target::Object(angel); 3],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking or blocking"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFT_DISMISSAL,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Object(giant),
        ],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2 damage"
    );
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

/// Felidar Guardian: you may flicker another permanent you control.
#[test]
fn felidar_guardian_may_flicker_another_permanent() {
    let s = Scenario::new()
        .hand(P0, &[FELIDAR_GUARDIAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_it(&s, &FELIDAR_GUARDIAN);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let yes = settle(&option(&s, P0, 1));
    let back = yes.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_ne!(back, bears);
    assert_eq!(counters_on(&yes, back), 0);
    let no = settle(&option(&s, P0, 0));
    assert_eq!(counters_on(&no, bears), 1);
}

/// Ghirapur Osprey: a 2/2 flier.
#[test]
fn ghirapur_osprey_flies() {
    let s = Scenario::new().battlefield(P0, &[GHIRAPUR_OSPREY]).build();
    let id = s.find_on_battlefield(P0, &GHIRAPUR_OSPREY).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Restoration Specialist: {W}, sacrifice it: return up to one artifact
/// card and up to one enchantment card from your graveyard to your hand.
#[test]
fn restoration_specialist_returns_an_artifact_and_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[RESTORATION_SPECIALIST])
        .graveyard(P0, &[SOL_RING, OBLIVION_RING, GRIZZLY_BEARS])
        .graveyard(P1, &[ARCANE_SIGNET])
        .mana(P0, ManaType::White, 1)
        .build();
    let specialist = s.find_on_battlefield(P0, &RESTORATION_SPECIALIST).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let oring = s.find_in_graveyard(P0, &OBLIVION_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &ARCANE_SIGNET).unwrap();
    let i = ability_index(&s, specialist, "Return up to one");
    for bad in [
        vec![Target::Object(bears), Target::Unchosen],
        vec![Target::Object(theirs), Target::Unchosen],
        vec![Target::Unchosen, Target::Object(ring)],
    ] {
        assert!(activate(&s, P0, specialist, i, bad, Payment::from_pool()).is_err());
    }
    let both = settle(
        &activate(
            &s,
            P0,
            specialist,
            i,
            vec![Target::Object(ring), Target::Object(oring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(both.find_in_hand(P0, &SOL_RING).is_some());
    assert!(both.find_in_hand(P0, &OBLIVION_RING).is_some());
    assert!(
        both.find_in_graveyard(P0, &RESTORATION_SPECIALIST)
            .is_some()
    );
    let one = settle(
        &activate(
            &s,
            P0,
            specialist,
            i,
            vec![Target::Object(ring), Target::Unchosen],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(one.find_in_hand(P0, &SOL_RING).is_some());
    assert!(one.find_in_hand(P0, &OBLIVION_RING).is_none());
}

/// Solemn Recruit: double strike; revolt at your end step: a +1/+1 counter.
#[test]
fn solemn_recruit_grows_with_revolt() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SOLEMN_RECRUIT, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let recruit = s.find_on_battlefield(P0, &SOLEMN_RECRUIT).unwrap();
    assert!(s.has_keyword(recruit, Keyword::DoubleStrike));
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let quiet = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert_eq!(counters_on(&quiet, recruit), 0);
    let opp = settle(&advance_until(&bolt(&s, theirs), |s| {
        s.turn.step == Step::End
    }));
    assert_eq!(counters_on(&opp, recruit), 0);
    let own = settle(&advance_until(&bolt(&s, mine), |s| {
        s.turn.step == Step::End
    }));
    assert_eq!(counters_on(&own, recruit), 1);
}

/// Sram, Senior Edificer: draw when you cast an Aura, Equipment or Vehicle
/// spell, not another spell.
#[test]
fn sram_draws_for_auras_and_vehicles() {
    let s = Scenario::new()
        .battlefield(P0, &[SRAM_SENIOR_EDIFICER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, test_vehicle())
        .hand(P0, &[PACIFISM, TASSELED_DROMEDARY])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let before = s.player(P0).hand.len();
    let s = settle(&cast(
        &s,
        P0,
        &TASSELED_DROMEDARY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        before - 1,
        "no draw for a creature"
    );
    let s = settle(&cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), before - 1, "Aura: -1 +1");
    let s = settle(&cast(&s, P0, &vehicle_id(), vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), before - 1, "Vehicle: -1 +1");
}

/// Sram's Expertise: three Servos, then you may cast a spell with mana
/// value 3 or less from your hand free.
#[test]
fn srams_expertise_makes_servos_and_casts_free() {
    let s = Scenario::new()
        .hand(P0, &[SRAMS_EXPERTISE, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SRAMS_EXPERTISE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(servos(&s), 3);
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    // Only a card that could be cast as a spell with mana value 3 or less
    // is offered (rule 601.3): the Bears, at once; not the Giant (4).
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) if card == bears
        ),
        "{:?}",
        s.pending
    );
    assert!(
        cast_from(&s, P0, giant, vec![], free()).is_err(),
        "mana value 4"
    );
    let free_bears = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(free_bears.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Thopter Arrest: exile target artifact or creature an opponent controls
/// until it leaves the battlefield.
#[test]
fn thopter_arrest_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[THOPTER_ARREST, DISENCHANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING, HILL_GIANT, OBLIVION_RING])
        .mana(P0, ManaType::White, 5)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let oring = s.find_on_battlefield(P1, &OBLIVION_RING).unwrap();
    let s = cast_it(&s, &THOPTER_ARREST);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(refuses_targets(&s, P0, vec![Target::Object(mine)]));
    assert!(refuses_targets(&s, P0, vec![Target::Object(oring)]));
    let s = target_trigger(&s, P0, vec![Target::Object(ring)]);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    let arrest = s.find_on_battlefield(P0, &THOPTER_ARREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(arrest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some(), "returned");
}

/// Thopter Arrest and Consulate Crackdown: if they leave before their
/// enters trigger resolves, nothing is exiled.
#[test]
fn thopter_arrest_leaving_first_exiles_nothing() {
    let s = Scenario::new()
        .hand(P0, &[THOPTER_ARREST, DISENCHANT])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::White, 5)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = cast_it(&s, &THOPTER_ARREST);
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let arrest = s.find_on_battlefield(P0, &THOPTER_ARREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(arrest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THOPTER_ARREST).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

#[test]
fn consulate_crackdown_leaving_first_exiles_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CONSULATE_CRACKDOWN, DISENCHANT])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = cast_it(&s, &CONSULATE_CRACKDOWN);
    let crackdown = s.find_on_battlefield(P0, &CONSULATE_CRACKDOWN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(crackdown)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}

/// Restoration Specialist: it may be activated with no targets at all.
#[test]
fn restoration_specialist_may_choose_no_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[RESTORATION_SPECIALIST])
        .graveyard(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .build();
    let specialist = s.find_on_battlefield(P0, &RESTORATION_SPECIALIST).unwrap();
    let i = ability_index(&s, specialist, "Return up to one");
    let s = settle(
        &activate(
            &s,
            P0,
            specialist,
            i,
            vec![Target::Unchosen, Target::Unchosen],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &SOL_RING).is_none());
    assert!(s.find_in_graveyard(P0, &RESTORATION_SPECIALIST).is_some());
}

/// Inspiring Roar: a +1/+1 counter on each creature you control.
#[test]
fn inspiring_roar_counters_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INSPIRING_ROAR])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &INSPIRING_ROAR, vec![], Payment::from_pool()));
    for card in [GRIZZLY_BEARS, HILL_GIANT] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(counters_on(&s, id), 1);
    }
    assert_eq!(counters_on(&s, theirs), 0);
}

// ----- Energy ---------------------------------------------------------------

/// Aether Inspector: two {E}; attacking, pay {E}{E} for a Servo.
#[test]
fn aether_inspector_makes_a_servo_for_energy() {
    let s = Scenario::new()
        .hand(P0, &[AETHER_INSPECTOR])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast_it(&s, &AETHER_INSPECTOR));
    assert_eq!(s.player(P0).energy(), 2);
    let inspector = s.find_on_battlefield(P0, &AETHER_INSPECTOR).unwrap();
    assert!(s.has_keyword(inspector, Keyword::Vigilance));
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHER_INSPECTOR])
        .build();
    s.player_mut(P0).set_energy(3);
    let inspector = s.find_on_battlefield(P0, &AETHER_INSPECTOR).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[inspector], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(servos(&paid), 1);
    assert_eq!(paid.player(P0).energy(), 1);
    let declined = option(&attacked, P0, 1);
    assert_eq!(servos(&declined), 0);
    assert_eq!(declined.player(P0).energy(), 3);
}

/// Aethergeode Miner: attacking gets you {E}{E}; Pay {E}{E}: exile it and
/// return it (a new object, without counters).
#[test]
fn aethergeode_miner_gains_energy_and_blinks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHERGEODE_MINER])
        .build();
    let miner = s.find_on_battlefield(P0, &AETHERGEODE_MINER).unwrap();
    let s = settle(&attack(&s, P0, &[miner], P1));
    assert_eq!(s.player(P0).energy(), 2);
    let i = ability_index(&s, miner, "Exile this creature");
    let s = settle(&activate(&s, P0, miner, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    let back = s.find_on_battlefield(P0, &AETHERGEODE_MINER).unwrap();
    assert_ne!(back, miner);
    assert!(!s.object(back).unwrap().tapped, "a new object, untapped");
    // With one {E} the ability can't be activated.
    let mut poor = Scenario::new()
        .battlefield(P0, &[AETHERGEODE_MINER])
        .build();
    poor.player_mut(P0).set_energy(1);
    let miner = poor.find_on_battlefield(P0, &AETHERGEODE_MINER).unwrap();
    let i = ability_index(&poor, miner, "Exile this creature");
    assert!(activate(&poor, P0, miner, i, vec![], Payment::from_pool()).is_err());
}
