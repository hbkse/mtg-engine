//! Behaviour tests for the colourless Kaladesh (KLD) cards: each test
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

/// Accomplished automaton: fabricate 1.
#[test]
fn accomplished_automaton_fabricates() {
    check_fabricate(&ACCOMPLISHED_AUTOMATON, ManaType::Colorless, 7, 1);
}

/// Iron league steed: fabricate 1.
#[test]
fn iron_league_steed_fabricates() {
    check_fabricate(&IRON_LEAGUE_STEED, ManaType::Colorless, 4, 1);
}

/// Aether Hub: enters with {E}; "{T}, Pay {E}: Add one mana of any color"
/// works only with energy.
#[test]
fn aether_hub_spends_energy_for_colored_mana() {
    let s = Scenario::new().hand(P0, &[AETHER_HUB]).build();
    let s = resolve_top(&play_land(&s, P0, &AETHER_HUB));
    assert_eq!(s.player(P0).energy(), 1);
    let hub = s.find_on_battlefield(P0, &AETHER_HUB).unwrap();
    let paid = activate_for_mana(&s, P0, hub, 2, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(paid.player(P0).energy(), 0);
    let mut none = s.clone();
    none.player_mut(P0).set_energy(0);
    assert!(activate_for_mana(&none, P0, hub, 2, Payment::default(), ManaType::Green).is_err());
    assert!(activate_for_mana(&none, P0, hub, 1, Payment::default(), ManaType::Colorless).is_ok());
}

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

/// Taps `creatures` to pay a crew cost.
fn tapping(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

/// Activates the ability of `card` whose text contains `text`, paying from
/// the pool, and resolves the stack.
fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn scry_pending(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    )
}

/// Crews `vehicle` with `crew` in the first main phase, attacks with it and
/// returns the state with its attack triggers on the stack (or asking for
/// targets).
fn crew_and_attack(s: &GameState, vehicle: ObjectId, crew: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    let s = settle(&activate(s, P0, vehicle, i, vec![], tapping(crew)).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[vehicle], P1)
}

// ----- Vehicles ----------------------------------------------------------------

/// Aradara Express: menace; crew 4.
#[test]
fn aradara_express_crews_with_four_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ARADARA_EXPRESS, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let express = s.find_on_battlefield(P0, &ARADARA_EXPRESS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, express, "Crew");
    assert!(s.has_keyword(express, Keyword::Menace));
    assert!(
        activate(&s, P0, express, i, vec![], tapping(&[giant])).is_err(),
        "3 power"
    );
    let s = settle(&activate(&s, P0, express, i, vec![], tapping(&[giant, bears])).unwrap());
    assert!(s.is_creature(express));
    assert_eq!(pt(&s, express), (Some(8), Some(6)));
}

/// Ballista Charger: attacking, it deals 1 damage to any target.
#[test]
fn ballista_charger_pings_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[BALLISTA_CHARGER, HILL_GIANT])
        .build();
    let charger = s.find_on_battlefield(P0, &BALLISTA_CHARGER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = crew_and_attack(&s, charger, &[giant]);
    let s = target_trigger(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19);
}

/// Bomat Bazaar Barge: draws a card when it enters.
#[test]
fn bomat_bazaar_barge_draws() {
    let s = Scenario::new()
        .hand(P0, &[BOMAT_BAZAAR_BARGE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &BOMAT_BAZAAR_BARGE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Demolition Stomper can't be blocked by creatures with power 2 or less.
#[test]
fn demolition_stomper_evades_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMOLITION_STOMPER, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let stomper = s.find_on_battlefield(P0, &DEMOLITION_STOMPER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let big = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = crew_and_attack(&s, stomper, &[giant, angel]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked_by = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: stomper,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked_by(bears).is_err());
    assert!(blocked_by(big).is_ok());
}

/// Fleetwheel Cruiser: trample, haste; it's a creature the turn it enters.
#[test]
fn fleetwheel_cruiser_is_a_creature_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FLEETWHEEL_CRUISER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &FLEETWHEEL_CRUISER,
        vec![],
        Payment::from_pool(),
    )));
    let cruiser = s.find_on_battlefield(P0, &FLEETWHEEL_CRUISER).unwrap();
    assert!(s.is_creature(cruiser));
    assert!(s.has_keyword(cruiser, Keyword::Trample));
    assert!(s.has_keyword(cruiser, Keyword::Haste));
    let later = advance_until(&s, |s| s.turn.number >= 2);
    assert!(!later.is_creature(later.find_on_battlefield(P0, &FLEETWHEEL_CRUISER).unwrap()));
}

/// Ovalchase Dragster: trample, haste; crew 1.
#[test]
fn ovalchase_dragster_crews_with_one_power() {
    let s = Scenario::new()
        .battlefield(P0, &[OVALCHASE_DRAGSTER, GRIZZLY_BEARS])
        .build();
    let dragster = s.find_on_battlefield(P0, &OVALCHASE_DRAGSTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, dragster, "Crew");
    let s = settle(&activate(&s, P0, dragster, i, vec![], tapping(&[bears])).unwrap());
    assert_eq!(pt(&s, dragster), (Some(6), Some(1)));
    assert!(s.has_keyword(dragster, Keyword::Trample));
    assert!(s.has_keyword(dragster, Keyword::Haste));
}

/// Renegade Freighter: attacking, +1/+1 and trample until end of turn.
#[test]
fn renegade_freighter_grows_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_FREIGHTER, GRIZZLY_BEARS])
        .build();
    let freighter = s.find_on_battlefield(P0, &RENEGADE_FREIGHTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(freighter, Keyword::Trample));
    let s = settle(&crew_and_attack(&s, freighter, &[bears]));
    assert_eq!(pt(&s, freighter), (Some(5), Some(4)));
    assert!(s.has_keyword(freighter, Keyword::Trample));
}

/// Sky Skiff: flying; crew 1.
#[test]
fn sky_skiff_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[SKY_SKIFF, GRIZZLY_BEARS])
        .build();
    let skiff = s.find_on_battlefield(P0, &SKY_SKIFF).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, skiff, "Crew");
    let s = settle(&activate(&s, P0, skiff, i, vec![], tapping(&[bears])).unwrap());
    assert!(s.is_creature(skiff));
    assert!(s.has_keyword(skiff, Keyword::Flying));
}

/// Skysovereign: deals 3 damage to a creature or planeswalker an opponent
/// controls when it enters or attacks.
#[test]
fn skysovereign_shoots_when_it_enters_and_attacks() {
    let s = Scenario::new()
        .hand(P0, &[SKYSOVEREIGN_CONSUL_FLAGSHIP])
        .battlefield(P0, &[HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SKYSOVEREIGN_CONSUL_FLAGSHIP,
        vec![],
        Payment::from_pool(),
    )));
    let s = target_trigger(&s, vec![Target::Object(theirs)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let ship = s
        .find_on_battlefield(P0, &SKYSOVEREIGN_CONSUL_FLAGSHIP)
        .unwrap();
    assert!(s.has_keyword(ship, Keyword::Flying) || !s.is_creature(ship));
    let s = Scenario::new()
        .battlefield(P0, &[SKYSOVEREIGN_CONSUL_FLAGSHIP, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let ship = s
        .find_on_battlefield(P0, &SKYSOVEREIGN_CONSUL_FLAGSHIP)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = crew_and_attack(&s, ship, &[giant, angel]);
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Smuggler's Copter: flying; attacking may loot.
#[test]
fn smugglers_copter_loots_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[SMUGGLERS_COPTER, GRIZZLY_BEARS])
        .hand(P0, &[ISLAND])
        .unknown_library(P0, 3)
        .build();
    let copter = s.find_on_battlefield(P0, &SMUGGLERS_COPTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&crew_and_attack(&s, copter, &[bears]));
    assert!(s.pending.is_some(), "the optional draw");
    let drew = option(&s, P0, 1);
    assert!(
        matches!(drew.pending, Some(Decision::EffectChoice { .. })),
        "then the discard"
    );
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 1);
}

// ----- Artifact creatures ------------------------------------------------------------

/// Bastion Mastodon, Dukhara Peafowl, Narnam Cobra, Prakhata Pillar-Bug and
/// Weldfast Monitor: a colour pays for a keyword until end of turn.
#[test]
fn artifact_creatures_gain_keywords_for_mana() {
    for (card, text, color, keyword) in [
        (
            &BASTION_MASTODON,
            "vigilance",
            ManaType::White,
            Keyword::Vigilance,
        ),
        (&DUKHARA_PEAFOWL, "flying", ManaType::Blue, Keyword::Flying),
        (
            &NARNAM_COBRA,
            "deathtouch",
            ManaType::Green,
            Keyword::Deathtouch,
        ),
        (
            &PRAKHATA_PILLAR_BUG,
            "lifelink",
            ManaType::Black,
            Keyword::Lifelink,
        ),
        (&WELDFAST_MONITOR, "menace", ManaType::Red, Keyword::Menace),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(card))
            .mana(P0, color, 1)
            .build();
        let id = s.find_on_battlefield(P0, card).unwrap();
        assert!(!s.has_keyword(id, keyword), "{text}");
        let s = use_ability(&s, card, text, vec![]);
        assert!(s.has_keyword(id, keyword), "{text}");
    }
}

/// Bomat Courier: attacking exiles the top card face down; {R}, discard your
/// hand, sacrifice it: the exiled cards go to their owners' hands.
#[test]
fn bomat_courier_hoards_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[BOMAT_COURIER])
        .hand(P0, &[ISLAND, FOREST])
        .library(P0, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let courier = s.find_on_battlefield(P0, &BOMAT_COURIER).unwrap();
    assert!(s.has_keyword(courier, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[courier], P1));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(find_in_library(&s, P0, &SOL_RING).is_none());
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let id = s.find_on_battlefield(P0, &BOMAT_COURIER).unwrap();
    let i = ability_index(&s, id, "Discard your hand");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BOMAT_COURIER).is_none());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(
        s.find_in_hand(P0, &ISLAND).is_none(),
        "the old hand was discarded"
    );
}

/// Consulate Skygate: a 0/4 Wall with defender and reach.
#[test]
fn consulate_skygate_defends() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSULATE_SKYGATE])
        .build();
    let id = s.find_on_battlefield(P0, &CONSULATE_SKYGATE).unwrap();
    assert!(s.has_keyword(id, Keyword::Defender));
    assert!(s.has_keyword(id, Keyword::Reach));
    assert_eq!(pt(&s, id), (Some(0), Some(4)));
}

/// Filigree Familiar: gain 2 life when it enters; draw a card when it dies.
#[test]
fn filigree_familiar_gains_life_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[FILIGREE_FAMILIAR, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &FILIGREE_FAMILIAR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
    let familiar = s.find_on_battlefield(P0, &FILIGREE_FAMILIAR).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(familiar)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &FILIGREE_FAMILIAR).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Foundry Inspector: artifact spells you cast cost {1} less.
#[test]
fn foundry_inspector_discounts_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .battlefield(P0, &[FOUNDRY_INSPECTOR])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert!(!ring.stack.is_empty(), "Sol Ring for {{0}}");
    let bears = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[FOUNDRY_INSPECTOR])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(
        apply(
            &bears,
            GameAction::cast(P0, bears.find_in_hand(P0, &GRIZZLY_BEARS).unwrap())
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "creature spells don't get the discount"
    );
}

/// Metalwork Colossus: costs {X} less (noncreature artifacts' total mana
/// value); sacrifice two artifacts to return it from the graveyard.
#[test]
fn metalwork_colossus_costs_less_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[METALWORK_COLOSSUS])
        .battlefield(P0, &[SOL_RING, ARCANE_SIGNET, FOUNDRY_INSPECTOR])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    // Sol Ring (1) + Arcane Signet (2); the creature artifact doesn't count.
    let cast_it = cast(&s, P0, &METALWORK_COLOSSUS, vec![], Payment::from_pool());
    assert!(!cast_it.stack.is_empty());
    let s = Scenario::new()
        .graveyard(P0, &[METALWORK_COLOSSUS])
        .battlefield(P0, &[SOL_RING, ARCANE_SIGNET])
        .build();
    let id = s.find_in_graveyard(P0, &METALWORK_COLOSSUS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let signet = s.find_on_battlefield(P0, &ARCANE_SIGNET).unwrap();
    let i = ability_index(&s, id, "Return this card");
    let paid = activate(
        &s,
        P0,
        id,
        i,
        vec![],
        Payment {
            additional: vec![
                AdditionalCost::Sacrifice(ring),
                AdditionalCost::Sacrifice(signet),
            ],
            ..Payment::from_pool()
        },
    );
    let s = settle(&paid.unwrap());
    assert!(s.find_in_hand(P0, &METALWORK_COLOSSUS).is_some());
}

/// Scrapheap Scrounger: can't block; returns from the graveyard by
/// exiling another creature card.
#[test]
fn scrapheap_scrounger_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAPHEAP_SCROUNGER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let scrounger = s.find_on_battlefield(P0, &SCRAPHEAP_SCROUNGER).unwrap();
    let s2 = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCRAPHEAP_SCROUNGER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s2.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let scrounger2 = s2.find_on_battlefield(P0, &SCRAPHEAP_SCROUNGER).unwrap();
    let s2 = advance_until(&attack(&s2, P1, &[giant], P0), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s2,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: scrounger2,
                    attacker: giant
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let _ = (s, scrounger);
    let s = Scenario::new()
        .graveyard(P0, &[SCRAPHEAP_SCROUNGER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_in_graveyard(P0, &SCRAPHEAP_SCROUNGER).unwrap();
    let i = ability_index(&s, id, "Return this card");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, id, i, vec![], paid).unwrap());
    assert!(s.find_on_battlefield(P0, &SCRAPHEAP_SCROUNGER).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

/// Self-Assembler: may search for an Assembly-Worker creature card.
#[test]
fn self_assembler_fetches_an_assembly_worker() {
    let s = Scenario::new()
        .hand(P0, &[SELF_ASSEMBLER])
        .library(P0, &[ISLAND, COGWORK_ASSEMBLER, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SELF_ASSEMBLER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_some(), "optional");
    let yes = option(&s, P0, 1);
    let yes = if yes.pending.is_some() {
        choose(
            &yes,
            P0,
            vec![find_in_library(&yes, P0, &COGWORK_ASSEMBLER).unwrap()],
        )
    } else {
        yes
    };
    assert!(yes.find_in_hand(P0, &COGWORK_ASSEMBLER).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_hand(P0, &COGWORK_ASSEMBLER).is_none());
}

/// Snare Thopter: flying, haste.
#[test]
fn snare_thopter_flies_with_haste() {
    let s = Scenario::new().battlefield(P0, &[SNARE_THOPTER]).build();
    let id = s.find_on_battlefield(P0, &SNARE_THOPTER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Haste));
}

/// Workshop Assistant: when it dies, return another target artifact card.
#[test]
fn workshop_assistant_returns_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[WORKSHOP_ASSISTANT])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let assistant = s.find_on_battlefield(P0, &WORKSHOP_ASSISTANT).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(assistant)],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, vec![Target::Object(ring)]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Artifacts ----------------------------------------------------------------------

/// Aetherflux Reservoir: gain 1 life per spell cast this turn; pay 50 life
/// for 50 damage.
#[test]
fn aetherflux_reservoir_gains_life_and_fires() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[AETHERFLUX_RESERVOIR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21, "one spell");
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23, "two spells");
    let reservoir = s.find_on_battlefield(P0, &AETHERFLUX_RESERVOIR).unwrap();
    let i = ability_index(&s, reservoir, "Pay 50 life");
    let poor = activate(
        &s,
        P0,
        reservoir,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(poor.is_err(), "not enough life");
    let mut rich = s.clone();
    rich.player_mut(P0).life = 100;
    let fired = resolve_top(
        &activate(
            &rich,
            P0,
            reservoir,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(fired.player(P1).life <= 0, "50 damage");
}

/// The Puzzleknots: an effect when they enter, and again for mana and a
/// sacrifice.
#[test]
fn cogworkers_puzzleknot_makes_servos() {
    let s = Scenario::new()
        .hand(P0, &[COGWORKERS_PUZZLEKNOT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &COGWORKERS_PUZZLEKNOT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named(&s, P0, "Servo Token"), 1);
    let s = use_ability(
        &s,
        &COGWORKERS_PUZZLEKNOT,
        "Sacrifice this artifact",
        vec![],
    );
    assert_eq!(named(&s, P0, "Servo Token"), 2);
    assert!(s.find_on_battlefield(P0, &COGWORKERS_PUZZLEKNOT).is_none());
}

#[test]
fn fireforgers_puzzleknot_pings_twice() {
    let s = Scenario::new()
        .hand(P0, &[FIREFORGERS_PUZZLEKNOT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &FIREFORGERS_PUZZLEKNOT,
        vec![],
        Payment::from_pool(),
    )));
    let s = target_trigger(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19);
    let s = use_ability(
        &s,
        &FIREFORGERS_PUZZLEKNOT,
        "Sacrifice this artifact",
        vec![Target::Player(P1)],
    );
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn metalspinners_puzzleknot_draws_and_costs_life() {
    let s = Scenario::new()
        .hand(P0, &[METALSPINNERS_PUZZLEKNOT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &METALSPINNERS_PUZZLEKNOT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (1, 19));
    let s = use_ability(
        &s,
        &METALSPINNERS_PUZZLEKNOT,
        "Sacrifice this artifact",
        vec![],
    );
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (2, 18));
}

#[test]
fn glassblowers_puzzleknot_scries_and_gets_energy() {
    let s = Scenario::new()
        .hand(P0, &[GLASSBLOWERS_PUZZLEKNOT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GLASSBLOWERS_PUZZLEKNOT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(scry_pending(&s));
    let s = settle(&keep_all(&s));
    assert_eq!(s.player(P0).energy(), 2);
}

#[test]
fn woodweavers_puzzleknot_gains_life_and_energy() {
    let s = Scenario::new()
        .hand(P0, &[WOODWEAVERS_PUZZLEKNOT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &WOODWEAVERS_PUZZLEKNOT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.player(P0).life, s.player(P0).energy()), (23, 3));
    let s = use_ability(
        &s,
        &WOODWEAVERS_PUZZLEKNOT,
        "Sacrifice this artifact",
        vec![],
    );
    assert_eq!((s.player(P0).life, s.player(P0).energy()), (26, 6));
}

/// Ghirapur Orrery: an additional land each turn; a player with no cards in
/// hand draws three at their upkeep.
#[test]
fn ghirapur_orrery_lets_everyone_play_more_lands_and_draw() {
    let s = Scenario::new()
        .hand(P0, &[ISLAND, FOREST, PLAINS])
        .battlefield(P0, &[GHIRAPUR_ORRERY])
        .build();
    let s = play_land(&s, P0, &ISLAND);
    let s = play_land(&s, P0, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, s.find_in_hand(P0, &PLAINS).unwrap()).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only two lands"
    );
    let s = Scenario::new()
        .battlefield(P0, &[GHIRAPUR_ORRERY])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 8])
        .hand(P1, &[FOREST])
        .build();
    let with_card = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Draw);
    let empty = Scenario::new()
        .battlefield(P0, &[GHIRAPUR_ORRERY])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 8])
        .build();
    let empty = advance_until(&empty, |s| s.turn.number >= 2 && s.turn.step == Step::Draw);
    assert_eq!(
        empty.player(P1).hand.len(),
        with_card.player(P1).hand.len() + 2,
        "three cards for the empty hand, none for the card in hand (plus the draw step's)"
    );
}

/// Inventor's Goggles: +1/+2; may attach to an entering Artificer.
#[test]
fn inventors_goggles_equips_and_follows_artificers() {
    let s = Scenario::new()
        .battlefield(P0, &[INVENTORS_GOGGLES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let equipped = use_ability(&s, &INVENTORS_GOGGLES, "Equip", vec![Target::Object(bears)]);
    assert_eq!(pt(&equipped, bears), (Some(3), Some(4)));
    let s = Scenario::new()
        .hand(P0, &[RESTORATION_GEARSMITH])
        .battlefield(P0, &[INVENTORS_GOGGLES])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RESTORATION_GEARSMITH,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_some(), "may attach");
    let yes = settle(&option(&s, P0, 1));
    let gearsmith = yes.find_on_battlefield(P0, &RESTORATION_GEARSMITH).unwrap();
    assert_eq!(pt(&yes, gearsmith), (Some(4), Some(5)));
    let no = settle(&option(&s, P0, 0));
    let gearsmith = no.find_on_battlefield(P0, &RESTORATION_GEARSMITH).unwrap();
    assert_eq!(pt(&no, gearsmith), (Some(3), Some(3)));
}

/// Key to the City: {T}, discard a card: up to one target creature can't be
/// blocked this turn.
#[test]
fn key_to_the_city_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[KEY_TO_THE_CITY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let id = s.find_on_battlefield(P0, &KEY_TO_THE_CITY).unwrap();
    let i = ability_index(&s, id, "Discard a card");
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &ISLAND).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, id, i, vec![Target::Object(bears)], paid).unwrap());
    assert!(s.object(id).unwrap().tapped);
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = advance_until(&attack(&s, P0, &[bears], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Key to the City: whenever it becomes untapped, you may pay {2} to draw.
#[test]
fn key_to_the_city_draws_when_it_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[KEY_TO_THE_CITY])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .build();
    let s = advance_until(&s, |s| s.turn.number >= 3 && !s.stack.is_empty());
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let declined = pay(&s, P0, None);
    assert!(paid.player(P0).hand.len() > declined.player(P0).hand.len());
}

/// Panharmonicon: a triggered ability caused by an artifact or creature
/// entering triggers an additional time.
#[test]
fn panharmonicon_doubles_enters_triggers() {
    let s = Scenario::new()
        .hand(P0, &[FILIGREE_FAMILIAR, SOL_RING])
        .battlefield(P0, &[PANHARMONICON])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &FILIGREE_FAMILIAR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 24, "gain 2 life twice");
}

/// Perpetual Timepiece: {T}: mill two; {2}, exile it: shuffle target cards
/// from your graveyard into your library.
#[test]
fn perpetual_timepiece_mills_and_reshuffles() {
    let s = Scenario::new()
        .battlefield(P0, &[PERPETUAL_TIMEPIECE])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let milled = use_ability(&s, &PERPETUAL_TIMEPIECE, "Mill two", vec![]);
    assert_eq!(milled.player(P0).graveyard.len(), 4);
    assert_eq!(milled.player(P0).library.len(), 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let back = use_ability(
        &s,
        &PERPETUAL_TIMEPIECE,
        "Shuffle any number",
        vec![Target::Object(bears), Target::Object(ring)],
    );
    assert_eq!(back.player(P0).library.len(), 5);
    assert!(back.player(P0).graveyard.is_empty());
    assert!(back.find_on_battlefield(P0, &PERPETUAL_TIMEPIECE).is_none());
}

/// Torch Gauntlet: equipped creature gets +2/+0.
#[test]
fn torch_gauntlet_equips() {
    let s = Scenario::new()
        .battlefield(P0, &[TORCH_GAUNTLET, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(&s, &TORCH_GAUNTLET, "Equip", vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(4), Some(2)));
}

/// Whirlermaker: {4}, {T}: a Thopter.
#[test]
fn whirlermaker_makes_a_thopter() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIRLERMAKER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = use_ability(&s, &WHIRLERMAKER, "Create a 1/1", vec![]);
    assert_eq!(named(&s, P0, "Thopter Token"), 1);
}

// ----- Lands --------------------------------------------------------------------------

/// Inventors' Fair: gain 1 life at your upkeep with three artifacts; fetch an
/// artifact only with three artifacts.
#[test]
fn inventors_fair_gains_life_and_fetches() {
    let three = Scenario::new()
        .battlefield(P0, &[INVENTORS_FAIR, SOL_RING, ARCANE_SIGNET, ORNITHOPTER])
        .library(P0, &[ISLAND, TORCH_GAUNTLET])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = use_ability(&three, &INVENTORS_FAIR, "Search your library", vec![]);
    let s = if s.pending.is_some() {
        choose(
            &s,
            P0,
            vec![find_in_library(&s, P0, &TORCH_GAUNTLET).unwrap()],
        )
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &TORCH_GAUNTLET).is_some());
    let two = Scenario::new()
        .battlefield(P0, &[INVENTORS_FAIR, SOL_RING, ARCANE_SIGNET])
        .library(P0, &[ISLAND, TORCH_GAUNTLET])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let fair = two.find_on_battlefield(P0, &INVENTORS_FAIR).unwrap();
    let i = ability_index(&two, fair, "Search your library");
    assert!(activate(&two, P0, fair, i, vec![], Payment::from_pool()).is_err());
}

/// Sequestered Stash: mill five, then you may put an artifact card from your
/// graveyard on top of your library.
#[test]
fn sequestered_stash_digs_for_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[SEQUESTERED_STASH])
        .library(P0, &[SOL_RING, ISLAND, ISLAND, ISLAND, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = use_ability(&s, &SEQUESTERED_STASH, "Mill five", vec![]);
    assert!(s.pending.is_some(), "the optional return");
    let s = option(&s, P0, 1);
    let ring = s.find_in_graveyard(P0, &SOL_RING);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![ring.unwrap()])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_none());
    assert_eq!(s.player(P0).library.len(), 2, "the Sol Ring and the Forest");
}

// ----- Energy --------------------------------------------------------------------------

/// Aetherworks Marvel: an energy counter whenever a permanent you control
/// goes to a graveyard.
#[test]
fn aetherworks_marvel_collects_energy() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[AETHERWORKS_MARVEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).energy(), 1);
}

#[test]
fn aetherworks_marvel_casts_a_free_spell() {
    let mut s = Scenario::new()
        .battlefield(P0, &[AETHERWORKS_MARVEL])
        .library(
            P0,
            &[
                ISLAND,
                LIGHTNING_BOLT,
                FOREST,
                GRIZZLY_BEARS,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .build();
    s.player_mut(P0).set_energy(6);
    let marvel = s.find_on_battlefield(P0, &AETHERWORKS_MARVEL).unwrap();
    let i = ability_index(&s, marvel, "Look at the top six");
    let s = settle(&activate(&s, P0, marvel, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    assert!(s.pending.is_some(), "may cast a spell from among them");
}

/// Animation Module: a Servo for {1} when a +1/+1 counter lands on your
/// permanent; copy a counter for {3}, {T}.
#[test]
fn animation_module_makes_servos_and_copies_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ANIMATION_MODULE, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(
        &s,
        &ANIMATION_MODULE,
        "Choose a counter",
        vec![Target::Object(bears)],
    );
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let yes = settle(&pay(&s, P0, Some(Payment::from_pool())));
    assert_eq!(named(&yes, P0, "Servo Token"), 1);
    let no = settle(&pay(&s, P0, None));
    assert_eq!(named(&no, P0, "Servo Token"), 0);
}

/// Deadlock Trap: enters tapped with {E}{E}; {T}, pay {E}: tap a creature
/// whose abilities can't be activated this turn.
#[test]
fn deadlock_trap_locks_a_creature_down() {
    let s = Scenario::new()
        .hand(P0, &[DEADLOCK_TRAP])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DEADLOCK_TRAP,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 2);
    let trap = s.find_on_battlefield(P0, &DEADLOCK_TRAP).unwrap();
    assert!(s.object(trap).unwrap().tapped, "enters tapped");
    let mut untapped = s.clone();
    untapped.object_mut(trap).unwrap().tapped = false;
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = use_ability(
        &untapped,
        &DEADLOCK_TRAP,
        "Tap target creature",
        vec![Target::Object(giant)],
    );
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.player(P0).energy(), 1);
}

/// Decoction Module: energy for each creature entering under your control;
/// {4}, {T}: bounce a creature you control.
#[test]
fn decoction_module_gets_energy_and_bounces() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[DECOCTION_MODULE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(
        &s,
        &DECOCTION_MODULE,
        "Return target creature",
        vec![Target::Object(bears)],
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Dynavolt Tower: {E}{E} for instants and sorceries; pay five for 3 damage.
#[test]
fn dynavolt_tower_gets_energy_and_shoots() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[DYNAVOLT_TOWER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).energy(), 2);
    let mut full = s.clone();
    full.player_mut(P0).set_energy(5);
    let shot = use_ability(
        &full,
        &DYNAVOLT_TOWER,
        "deals 3 damage",
        vec![Target::Player(P1)],
    );
    assert_eq!(shot.player(P1).life, 14);
    assert_eq!(shot.player(P0).energy(), 0);
}

/// Electrostatic Pummeler: three {E}; pay {E}{E}{E} for +X/+X where X is its
/// power.
#[test]
fn electrostatic_pummeler_doubles_its_power() {
    let s = Scenario::new()
        .hand(P0, &[ELECTROSTATIC_PUMMELER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &ELECTROSTATIC_PUMMELER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 3);
    let id = s.find_on_battlefield(P0, &ELECTROSTATIC_PUMMELER).unwrap();
    let s = use_ability(&s, &ELECTROSTATIC_PUMMELER, "Pay {E}{E}{E}", vec![]);
    assert_eq!(pt(&s, id), (Some(2), Some(2)));
}

/// Fabrication Module: a +1/+1 counter when you get energy; {4}, {T}: {E}.
#[test]
fn fabrication_module_adds_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FABRICATION_MODULE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(&s, &FABRICATION_MODULE, "You get", vec![]);
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).energy(), 1);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Multiform Wonder: three {E}; pay {E} for a keyword or a +2/-2 / -2/+2.
#[test]
fn multiform_wonder_spends_energy() {
    let mut s = Scenario::new().battlefield(P0, &[MULTIFORM_WONDER]).build();
    s.player_mut(P0).set_energy(3);
    let id = s.find_on_battlefield(P0, &MULTIFORM_WONDER).unwrap();
    let flying = use_ability(&s, &MULTIFORM_WONDER, "your choice of flying", vec![]);
    let flying = if flying.pending.is_some() {
        option(&flying, P0, 0)
    } else {
        flying
    };
    assert_eq!(flying.player(P0).energy(), 2);
    assert!(flying.has_keyword(id, Keyword::Flying));
    let pumped = use_ability(&s, &MULTIFORM_WONDER, "+2/-2", vec![]);
    let pumped = if pumped.pending.is_some() {
        option(&pumped, P0, 0)
    } else {
        pumped
    };
    assert_eq!(pt(&pumped, id), (Some(5), Some(1)));
}

/// Perpetual Timepiece: the second ability may have no targets (just to
/// shuffle your library).
#[test]
fn perpetual_timepiece_may_target_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[PERPETUAL_TIMEPIECE])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = use_ability(&s, &PERPETUAL_TIMEPIECE, "Shuffle any number", vec![]);
    assert!(s.find_on_battlefield(P0, &PERPETUAL_TIMEPIECE).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Fabrication Module: several {E} at once give one counter.
#[test]
fn fabrication_module_triggers_once_for_several_energy() {
    let s = Scenario::new()
        .hand(P0, &[ROGUE_REFINER])
        .battlefield(P0, &[FABRICATION_MODULE, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ROGUE_REFINER,
        vec![],
        Payment::from_pool(),
    )));
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).energy(), 2);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}
