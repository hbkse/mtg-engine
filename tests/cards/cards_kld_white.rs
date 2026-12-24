//! Behaviour tests for the white Kaladesh (KLD) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Casts `card` from P0's hand with a pool of `color` and resolves it: its
/// fabricate trigger is on the stack.
fn fabricated(card: &OracleId, color: ManaType, mana: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, color, mana)
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "fabricate triggered");
    let id = s.find_on_battlefield(P0, card).unwrap();
    (resolve_top(&s), id)
}

fn servos(s: &GameState) -> usize {
    s.permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Servo Token"))
        .count()
}

/// Fabricate N (rule 702.123a): the controller chooses N +1/+1 counters on
/// it (option 0) or N Servos (option 1) as the trigger resolves.
fn check_fabricate(card: &OracleId, color: ManaType, mana: u32, n: u32) {
    let (s, id) = fabricated(card, color, mana);
    let counters = option(&s, P0, 0);
    assert_eq!(
        counters
            .object(id)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        n
    );
    assert_eq!(servos(&counters), 0);
    let tokens = option(&s, P0, 1);
    assert_eq!(
        tokens
            .object(id)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(servos(&tokens), n as usize);
}

/// Glint sleeve artisan: fabricate 1.
#[test]
fn glint_sleeve_artisan_fabricates() {
    check_fabricate(&GLINT_SLEEVE_ARTISAN, ManaType::White, 3, 1);
}

/// Propeller pioneer: fabricate 1.
#[test]
fn propeller_pioneer_fabricates() {
    check_fabricate(&PROPELLER_PIONEER, ManaType::White, 4, 1);
}

/// Visionary augmenter: fabricate 2.
#[test]
fn visionary_augmenter_fabricates() {
    check_fabricate(&VISIONARY_AUGMENTER, ManaType::White, 4, 2);
}

/// Angel of invention: fabricate 2.
#[test]
fn angel_of_invention_fabricates() {
    check_fabricate(&ANGEL_OF_INVENTION, ManaType::White, 5, 2);
}

/// Angel of Invention: "Other creatures you control get +1/+1": its Servos
/// are 2/2, it isn't.
#[test]
fn angel_of_invention_pumps_its_servos() {
    let (s, angel) = fabricated(&ANGEL_OF_INVENTION, ManaType::White, 5);
    let s = option(&s, P0, 1);
    let servo = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != angel)
        .unwrap();
    assert_eq!((s.power(servo), s.toughness(servo)), (Some(2), Some(2)));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(1)));
}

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
    CardDefinition::artifact(OracleId::new("test-vehicle-kld"), "Test Vehicle", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(1))
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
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

// ----- White creatures and spells -------------------------------------------

/// Acrobatic Maneuver: exile target creature you control, then return it
/// (a new object, without its counters); draw a card.
#[test]
fn acrobatic_maneuver_blinks_your_creature_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[ACROBATIC_MANEUVER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters_on(&s, bears), 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACROBATIC_MANEUVER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_ne!(back, bears, "a new object");
    assert_eq!(counters_on(&s, back), 0);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Acrobatic Maneuver: only a creature you control.
#[test]
fn acrobatic_maneuver_refuses_other_targets() {
    let s = Scenario::new()
        .hand(P0, &[ACROBATIC_MANEUVER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ACROBATIC_MANEUVER,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Aerial Responder: flying, vigilance, lifelink.
#[test]
fn aerial_responder_has_its_keywords() {
    let s = Scenario::new().battlefield(P0, &[AERIAL_RESPONDER]).build();
    let id = s.find_on_battlefield(P0, &AERIAL_RESPONDER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Vigilance));
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

/// Aviary Mechanic: you may return another permanent you control (not
/// itself) to its owner's hand.
#[test]
fn aviary_mechanic_may_return_another_permanent() {
    let s = Scenario::new()
        .hand(P0, &[AVIARY_MECHANIC])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVIARY_MECHANIC,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let yes = option(&s, P0, 1);
    // With a single candidate there is no choice to ask.
    let yes = if yes.pending.is_some() {
        choose(&yes, P0, vec![bears])
    } else {
        yes
    };
    assert!(yes.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(yes.find_on_battlefield(P0, &AVIARY_MECHANIC).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Built to Last: +2/+2; an artifact creature also gains indestructible.
#[test]
fn built_to_last_pumps_and_protects_artifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BUILT_TO_LAST, BUILT_TO_LAST])
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUILT_TO_LAST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUILT_TO_LAST,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(2), Some(4)));
    assert!(s.has_keyword(thopter, Keyword::Indestructible));
}

/// Cataclysmic Gearhulk: each player keeps one artifact, creature,
/// enchantment and planeswalker among their nonland permanents (the
/// Gearhulk is both an artifact and a creature) and sacrifices the rest.
#[test]
fn cataclysmic_gearhulk_makes_each_player_sacrifice_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[CATACLYSMIC_GEARHULK])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING, ORNITHOPTER])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CATACLYSMIC_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // P0 keeps Sol Ring and Grizzly Bears, so the Gearhulk and Hill Giant
    // go; P1 keeps only the Ornithopter (an artifact and a creature).
    let s = keep_choices(
        &s,
        &[
            (P0, SOL_RING),
            (P0, GRIZZLY_BEARS),
            (P1, ORNITHOPTER),
            (P1, ORNITHOPTER),
        ],
    );
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &CATACLYSMIC_GEARHULK).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Cataclysmic Gearhulk: one permanent chosen as both the artifact and the
/// creature (itself) keeps only that.
#[test]
fn cataclysmic_gearhulk_may_keep_itself_for_two_types() {
    let s = Scenario::new()
        .hand(P0, &[CATACLYSMIC_GEARHULK])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CATACLYSMIC_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = keep_choices(
        &s,
        &[(P0, CATACLYSMIC_GEARHULK), (P0, CATACLYSMIC_GEARHULK)],
    );
    assert!(s.find_on_battlefield(P0, &CATACLYSMIC_GEARHULK).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Answers every "choose" decision, picking a candidate whose card is in
/// `keep` for that player when there is one.
fn keep_choices(s: &GameState, keep: &[(PlayerId, OracleId)]) -> GameState {
    let mut s = s.clone();
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    {
        let pick = candidates
            .iter()
            .copied()
            .find(|c| {
                keep.iter().any(|(p, id)| {
                    *p == player && s.object(*c).unwrap().card.oracle_id.as_ref() == Some(id)
                })
            })
            .unwrap_or(candidates[0]);
        s = choose(&s, player, vec![pick]);
    }
    settle(&s)
}

/// Captured by the Consulate: an opponent's single-target spell has its
/// target changed to the enchanted creature.
#[test]
fn captured_by_the_consulate_redirects_a_single_target_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CAPTURED_BY_THE_CONSULATE, P1, &HILL_GIANT)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is on the stack");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Captured by the Consulate: "if able": a spell that can only target
/// players keeps its target.
#[test]
fn captured_by_the_consulate_keeps_a_target_the_creature_cant_be() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Colorless, 2)
        .unknown_hand(P0, 2)
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CAPTURED_BY_THE_CONSULATE, P1, &HILL_GIANT)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0, "P0 still discarded");
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Captured by the Consulate: only a spell with a single target (a spell
/// with none doesn't trigger it), and an Aura spell is retargeted too.
#[test]
fn captured_by_the_consulate_ignores_targetless_spells_and_redirects_auras() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[DIVINATION, PACIFISM])
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::White, 2)
        .mana(P1, ManaType::Colorless, 2)
        .unknown_library(P1, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CAPTURED_BY_THE_CONSULATE, P1, &HILL_GIANT)
        .build();
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a spell with no target");
    let s = settle(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &PACIFISM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(giant));
}

/// Captured by the Consulate: the enchanted creature can't attack (a
/// different creature can), and the Aura only enchants a creature you
/// don't control.
#[test]
fn captured_by_the_consulate_stops_attacks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .attached(P0, &CAPTURED_BY_THE_CONSULATE, P1, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(try_attack(&s, P1, &[giant], P0).is_err());
    assert!(try_attack(&s, P1, &[bears], P0).is_ok());
    let s = Scenario::new()
        .hand(P0, &[CAPTURED_BY_THE_CONSULATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CAPTURED_BY_THE_CONSULATE,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Fairgrounds Warden: exiles a creature an opponent controls until it
/// leaves the battlefield; the creature then returns.
#[test]
fn fairgrounds_warden_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[FAIRGROUNDS_WARDEN, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAIRGROUNDS_WARDEN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(refuses_targets(&s, P0, vec![Target::Object(mine)]));
    let s = target_trigger(&s, P0, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let warden = s.find_on_battlefield(P0, &FAIRGROUNDS_WARDEN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(warden)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &FAIRGROUNDS_WARDEN).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some(), "returned");
}

/// Fairgrounds Warden: if it leaves the battlefield before its trigger
/// resolves, the target isn't exiled.
#[test]
fn fairgrounds_warden_leaving_first_exiles_nothing() {
    let s = Scenario::new()
        .hand(P0, &[FAIRGROUNDS_WARDEN, LIGHTNING_BOLT])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAIRGROUNDS_WARDEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let warden = s.find_on_battlefield(P0, &FAIRGROUNDS_WARDEN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(warden)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FAIRGROUNDS_WARDEN).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Gearshift Ace: even if it leaves the battlefield before the trigger
/// resolves, the Vehicle still gains first strike.
#[test]
fn gearshift_ace_trigger_resolves_after_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GEARSHIFT_ACE])
        .permanent(P0, test_vehicle())
        .mana(P0, ManaType::Red, 1)
        .build();
    let ace = s.find_on_battlefield(P0, &GEARSHIFT_ACE).unwrap();
    let vehicle = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-kld"))
        .unwrap();
    let i = ability_index(&s, vehicle, "Crew");
    let s = activate(&s, P0, vehicle, i, vec![], tapping(&[ace])).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ace)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GEARSHIFT_ACE).is_none());
    assert!(s.has_keyword(vehicle, Keyword::FirstStrike));
}

/// Fragmentize: an artifact or enchantment with mana value 4 or less.
#[test]
fn fragmentize_destroys_cheap_artifacts_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[FRAGMENTIZE, FRAGMENTIZE])
        .battlefield(
            P1,
            &[SOL_RING, OBLIVION_RING, CATACLYSMIC_GEARHULK, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::White, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let oring = s.find_on_battlefield(P1, &OBLIVION_RING).unwrap();
    let hulk = s.find_on_battlefield(P1, &CATACLYSMIC_GEARHULK).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    for bad in [hulk, bears] {
        assert!(
            try_cast(
                &s,
                P0,
                &FRAGMENTIZE,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRAGMENTIZE,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRAGMENTIZE,
        vec![Target::Object(oring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &OBLIVION_RING).is_none());
}

/// Gearshift Ace: when it crews a Vehicle, that Vehicle gains first
/// strike; another creature crewing doesn't trigger it.
#[test]
fn gearshift_ace_gives_first_strike_to_the_vehicle_it_crews() {
    let s = Scenario::new()
        .battlefield(P0, &[GEARSHIFT_ACE, GRIZZLY_BEARS])
        .permanent(P0, test_vehicle())
        .build();
    let ace = s.find_on_battlefield(P0, &GEARSHIFT_ACE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vehicle = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-kld"))
        .unwrap();
    let i = ability_index(&s, vehicle, "Crew");
    let other = settle(&activate(&s, P0, vehicle, i, vec![], tapping(&[bears])).unwrap());
    assert!(!other.has_keyword(vehicle, Keyword::FirstStrike));
    let crewed = settle(&activate(&s, P0, vehicle, i, vec![], tapping(&[ace])).unwrap());
    assert!(crewed.has_keyword(vehicle, Keyword::FirstStrike));
    assert!(crewed.is_creature(vehicle));
}

/// Herald of the Fair: +1/+1 to a creature you control until end of turn.
#[test]
fn herald_of_the_fair_pumps_your_creature() {
    let s = Scenario::new()
        .hand(P0, &[HERALD_OF_THE_FAIR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HERALD_OF_THE_FAIR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refuses_targets(&s, P0, vec![Target::Object(giant)]));
    let s = target_trigger(&s, P0, vec![Target::Object(bears)]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
}

/// Master Trinketeer: Servos and Thopters you control get +1/+1 (not other
/// creatures, not the opponent's, not itself); {3}{W} makes a Servo.
#[test]
fn master_trinketeer_pumps_servos_and_thopters() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_TRINKETEER, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::White, 4)
        .build();
    let trinketeer = s.find_on_battlefield(P0, &MASTER_TRINKETEER).unwrap();
    let i = ability_index(&s, trinketeer, "Create a 1/1");
    let s = settle(&activate(&s, P0, trinketeer, i, vec![], Payment::from_pool()).unwrap());
    let servo = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == "Servo Token"))
        .unwrap();
    assert_eq!((s.power(servo), s.toughness(servo)), (Some(2), Some(2)));
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(1), Some(3)));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert_eq!(s.power(trinketeer), Some(3));
    let theirs = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(0), Some(2)));
}

/// Ninth Bridge Patrol: whenever another creature you control leaves the
/// battlefield, a +1/+1 counter; not for the opponent's creatures.
#[test]
fn ninth_bridge_patrol_grows_when_your_other_creatures_leave() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[NINTH_BRIDGE_PATROL, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let patrol = s.find_on_battlefield(P0, &NINTH_BRIDGE_PATROL).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, patrol), 0);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, patrol), 1);
}

/// Refurbish: return an artifact card from your graveyard to the
/// battlefield (not a nonartifact card, not the opponent's graveyard).
#[test]
fn refurbish_returns_your_artifact() {
    let s = Scenario::new()
        .hand(P0, &[REFURBISH])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .graveyard(P1, &[ARCANE_SIGNET])
        .mana(P0, ManaType::White, 4)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &ARCANE_SIGNET).unwrap();
    for bad in [bears, theirs] {
        assert!(
            try_cast(
                &s,
                P0,
                &REFURBISH,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &REFURBISH,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Revoke Privileges: the enchanted creature can't attack, can't block,
/// can't crew.
#[test]
fn revoke_privileges_stops_attacking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &REVOKE_PRIVILEGES, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(try_attack(&s, P1, &[bears], P0).is_err());
    assert!(try_attack(&s, P1, &[giant], P0).is_ok());
}

#[test]
fn revoke_privileges_stops_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &REVOKE_PRIVILEGES, P1, &GRIZZLY_BEARS)
        .build();
    let attacker = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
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
    assert!(blocked(bears).is_err());
    assert!(blocked(giant).is_ok());
}

#[test]
fn revoke_privileges_stops_crewing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P0, test_vehicle())
        .attached(P0, &REVOKE_PRIVILEGES, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let vehicle = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-kld"))
        .unwrap();
    let i = ability_index(&s, vehicle, "Crew");
    assert!(activate(&s, P0, vehicle, i, vec![], tapping(&[bears])).is_err());
    assert!(activate(&s, P0, vehicle, i, vec![], tapping(&[giant])).is_ok());
}

/// Servo Exhibition: two Servos.
#[test]
fn servo_exhibition_makes_two_servos() {
    let s = Scenario::new()
        .hand(P0, &[SERVO_EXHIBITION])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SERVO_EXHIBITION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(servos(&s), 2);
}

/// Skyswirl Harrier, Tasseled Dromedary: their bodies.
#[test]
fn white_vanilla_bodies() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYSWIRL_HARRIER, TASSELED_DROMEDARY])
        .build();
    let harrier = s.find_on_battlefield(P0, &SKYSWIRL_HARRIER).unwrap();
    let camel = s.find_on_battlefield(P0, &TASSELED_DROMEDARY).unwrap();
    assert!(s.has_keyword(harrier, Keyword::Flying));
    assert_eq!((s.power(harrier), s.toughness(harrier)), (Some(3), Some(4)));
    assert_eq!((s.power(camel), s.toughness(camel)), (Some(0), Some(4)));
}

/// Skywhaler's Shot: destroy a creature with power 3 or greater, then
/// scry 1.
#[test]
fn skywhalers_shot_destroys_a_big_creature_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[SKYWHALERS_SHOT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SKYWHALERS_SHOT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKYWHALERS_SHOT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
}

/// Toolcraft Exemplar: with an artifact, +2/+1 at the beginning of combat
/// on your turn; with three, also first strike; the opponent's artifacts
/// don't count.
#[test]
fn toolcraft_exemplar_grows_with_artifacts() {
    let at_combat = |s: &GameState| {
        settle(&advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat
        }))
    };
    let none = Scenario::new()
        .battlefield(P0, &[TOOLCRAFT_EXEMPLAR])
        .battlefield(P1, &[SOL_RING])
        .build();
    let id = none.find_on_battlefield(P0, &TOOLCRAFT_EXEMPLAR).unwrap();
    let none = at_combat(&none);
    assert_eq!((none.power(id), none.toughness(id)), (Some(1), Some(1)));
    let one = Scenario::new()
        .battlefield(P0, &[TOOLCRAFT_EXEMPLAR, SOL_RING])
        .build();
    let id = one.find_on_battlefield(P0, &TOOLCRAFT_EXEMPLAR).unwrap();
    let one = at_combat(&one);
    assert_eq!((one.power(id), one.toughness(id)), (Some(3), Some(2)));
    assert!(!one.has_keyword(id, Keyword::FirstStrike));
    let three = Scenario::new()
        .battlefield(
            P0,
            &[TOOLCRAFT_EXEMPLAR, SOL_RING, ORNITHOPTER, ARCANE_SIGNET],
        )
        .build();
    let id = three.find_on_battlefield(P0, &TOOLCRAFT_EXEMPLAR).unwrap();
    let three = at_combat(&three);
    assert_eq!((three.power(id), three.toughness(id)), (Some(3), Some(2)));
    assert!(three.has_keyword(id, Keyword::FirstStrike));
}

/// Trusty Companion: vigilance; it can't attack alone.
#[test]
fn trusty_companion_cant_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TRUSTY_COMPANION, GRIZZLY_BEARS])
        .build();
    let dog = s.find_on_battlefield(P0, &TRUSTY_COMPANION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(dog, Keyword::Vigilance));
    assert!(try_attack(&s, P0, &[dog], P1).is_err());
    assert!(try_attack(&s, P0, &[dog, bears], P1).is_ok());
    assert!(try_attack(&s, P0, &[bears], P1).is_ok());
}

/// Wispweaver Angel: you may flicker another creature you control.
#[test]
fn wispweaver_angel_may_flicker_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[WISPWEAVER_ANGEL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WISPWEAVER_ANGEL,
        vec![],
        Payment::from_pool(),
    ));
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

// ----- Energy ---------------------------------------------------------------

/// Pays for and casts `card` from P0's hand with white mana, resolving the
/// spell and its enters trigger.
fn cast_white(card: &OracleId, mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::White, mana)
        .build();
    settle(&resolve_top(&cast(
        &s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )))
}

/// Aetherstorm Roc: you get {E} whenever it or another creature you
/// control enters (not the opponent's).
#[test]
fn aetherstorm_roc_gets_energy_when_creatures_enter() {
    let s = cast_white(&AETHERSTORM_ROC, 4);
    assert_eq!(s.player(P0).energy(), 1, "itself");
    let s = Scenario::new()
        .battlefield(P0, &[AETHERSTORM_ROC])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 1, "another creature");
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AETHERSTORM_ROC])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 0, "the opponent's creature");
}

/// Aetherstorm Roc: attacking, pay {E}{E} for a +1/+1 counter and to tap a
/// creature defending player controls; not with only one.
#[test]
fn aetherstorm_roc_attack_pays_energy() {
    let build = |energy: u32| {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AETHERSTORM_ROC])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        s.player_mut(P0).set_energy(energy);
        s
    };
    let s = build(2);
    let roc = s.find_on_battlefield(P0, &AETHERSTORM_ROC).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P0, &[roc], P1);
    let attacked = if matches!(attacked.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&attacked, P0, vec![Target::Object(bears)])
    } else {
        attacked
    };
    let attacked = resolve_top(&attacked);
    let paid = option(&attacked, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    assert_eq!(counters_on(&paid, roc), 1);
    assert!(paid.object(bears).unwrap().tapped);
    let declined = option(&attacked, P0, 1);
    assert_eq!(declined.player(P0).energy(), 2);
    assert_eq!(counters_on(&declined, roc), 0);
    assert!(!declined.object(bears).unwrap().tapped);
    let s = build(1);
    let roc = s.find_on_battlefield(P0, &AETHERSTORM_ROC).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P0, &[roc], P1);
    let attacked = target_trigger(&attacked, P0, vec![Target::Object(bears)]);
    assert_eq!(attacked.player(P0).energy(), 1);
    assert_eq!(counters_on(&attacked, roc), 0);
}

/// Aetherstorm Roc: the target is "up to one": with no creature to tap the
/// counter still comes.
#[test]
fn aetherstorm_roc_needs_no_target_to_grow() {
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHERSTORM_ROC])
        .build();
    s.player_mut(P0).set_energy(2);
    let roc = s.find_on_battlefield(P0, &AETHERSTORM_ROC).unwrap();
    let s = resolve_top(&attack(&s, P0, &[roc], P1));
    let s = option(&s, P0, 0);
    assert_eq!(counters_on(&s, roc), 1);
    assert_eq!(s.player(P0).energy(), 0);
}

/// Consulate Surveillance: four {E} on entering; Pay {E}{E}: prevent all
/// damage to you from a source of your choice this turn.
#[test]
fn consulate_surveillance_prevents_damage_from_a_chosen_source() {
    let s = cast_white(&CONSULATE_SURVEILLANCE, 4);
    assert_eq!(s.player(P0).energy(), 4);
    let mut s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CONSULATE_SURVEILLANCE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    s.player_mut(P0).set_energy(3);
    let surveillance = s.find_on_battlefield(P0, &CONSULATE_SURVEILLANCE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[giant, bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, surveillance, "Prevent all damage");
    let s = activate(&s, P0, surveillance, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).energy(), 1, "paid {{E}}{{E}}");
    // The source is chosen as the ability resolves.
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![giant]);
    let done = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(done.player(P0).life, 18, "only the Bears' damage");
    // One {E} is not enough for another.
    let i = ability_index(&s, surveillance, "Prevent all damage");
    assert!(activate(&s, P0, surveillance, i, vec![], Payment::from_pool()).is_err());
}

/// Consul's Shieldguard: two {E} on entering; attacking with another
/// creature, pay {E} for indestructible on it.
#[test]
fn consuls_shieldguard_gives_an_attacker_indestructible() {
    let s = cast_white(&CONSULS_SHIELDGUARD, 4);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CONSULS_SHIELDGUARD, GRIZZLY_BEARS])
        .build();
    s.player_mut(P0).set_energy(1);
    let guard = s.find_on_battlefield(P0, &CONSULS_SHIELDGUARD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P0, &[guard, bears], P1);
    let attacked = if matches!(attacked.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(refuses_targets(&attacked, P0, vec![Target::Object(guard)]));
        choose_targets(&attacked, P0, vec![Target::Object(bears)])
    } else {
        attacked
    };
    let attacked = resolve_top(&attacked);
    let paid = option(&attacked, P0, 0);
    assert!(paid.has_keyword(bears, Keyword::Indestructible));
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&attacked, P0, 1);
    assert!(!declined.has_keyword(bears, Keyword::Indestructible));
    assert_eq!(declined.player(P0).energy(), 1);
    // Attacking alone there is no other attacking creature to target.
    let alone = resolve_top_if_any(&attack(&s, P0, &[guard], P1));
    assert!(alone.pending.is_none());
    assert_eq!(alone.player(P0).energy(), 1);
}

/// Resolves the stack's top when there is something on it.
fn resolve_top_if_any(s: &GameState) -> GameState {
    if s.stack.is_empty() {
        s.clone()
    } else {
        resolve_top(s)
    }
}

/// Eddytrail Hawk: two {E} on entering; attacking with another creature,
/// pay {E} for flying on it.
#[test]
fn eddytrail_hawk_gives_an_attacker_flying() {
    let s = cast_white(&EDDYTRAIL_HAWK, 2);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EDDYTRAIL_HAWK, GRIZZLY_BEARS])
        .build();
    s.player_mut(P0).set_energy(1);
    let hawk = s.find_on_battlefield(P0, &EDDYTRAIL_HAWK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P0, &[hawk, bears], P1);
    let attacked = if matches!(attacked.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&attacked, P0, vec![Target::Object(bears)])
    } else {
        attacked
    };
    let attacked = resolve_top(&attacked);
    let paid = option(&attacked, P0, 0);
    assert!(paid.has_keyword(bears, Keyword::Flying));
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&attacked, P0, 1);
    assert!(!declined.has_keyword(bears, Keyword::Flying));
}

/// Thriving Ibex: two {E}; attacking, pay {E}{E} for a +1/+1 counter.
#[test]
fn thriving_ibex_pays_energy_for_a_counter() {
    let s = cast_white(&THRIVING_IBEX, 4);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THRIVING_IBEX])
        .build();
    s.player_mut(P0).set_energy(2);
    let ibex = s.find_on_battlefield(P0, &THRIVING_IBEX).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[ibex], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(counters_on(&paid, ibex), 1);
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&attacked, P0, 1);
    assert_eq!(counters_on(&declined, ibex), 0);
    assert_eq!(declined.player(P0).energy(), 2);
}
