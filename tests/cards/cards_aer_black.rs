//! Behaviour tests for the black Aether Revolt (AER) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Fatal Push: mana value 2 or less; with revolt (a permanent of yours
/// left the battlefield this turn), 4 or less.
#[test]
fn fatal_push_destroys_bigger_creatures_with_revolt() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_PUSH, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let push = |s: &GameState, card: &OracleId| {
        let target = s.find_on_battlefield(P1, card).unwrap();
        resolve_top(&cast(
            s,
            P0,
            &FATAL_PUSH,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    assert!(
        push(&s, &GRIZZLY_BEARS)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_none()
    );
    assert!(
        push(&s, &HILL_GIANT)
            .find_on_battlefield(P1, &HILL_GIANT)
            .is_some()
    );
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let revolt = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(
        push(&revolt, &HILL_GIANT)
            .find_on_battlefield(P1, &HILL_GIANT)
            .is_none()
    );
    assert!(
        push(&revolt, &SERRA_ANGEL)
            .find_on_battlefield(P1, &SERRA_ANGEL)
            .is_some()
    );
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

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

/// Casts Lightning Bolt from P0's hand at `target` and resolves it.
fn bolt(s: &GameState, target: Target) -> GameState {
    settle(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

/// Casts `card` from P0's hand with `mana` black and resolves it and its
/// enters trigger up to a decision.
fn cast_black(card: &OracleId, mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Black, mana)
        .build();
    settle(&resolve_top(&cast(
        &s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )))
}

/// A test Vehicle: 3/3, crew 1.
fn test_vehicle() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-vehicle-aerb"), "Test Vehicle", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(1))
}

/// A position with `card` in P0's hand, mana for it and a Lightning Bolt,
/// Grizzly Bears on both sides; `own` first sends P0's Bears away (revolt)
/// or the opponent's.
fn revolt_position(card: &OracleId, black: u32, generic: u32) -> GameState {
    Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, black)
        .mana(P0, ManaType::Colorless, generic)
        .build()
}

fn after_leaving(s: &GameState, own: bool) -> GameState {
    let owner = if own { P0 } else { P1 };
    bolt(
        s,
        Target::Object(s.find_on_battlefield(owner, &GRIZZLY_BEARS).unwrap()),
    )
}

// ----- Black creatures and spells ---------------------------------------------

/// Alley Strangler: menace. Gifted Aetherborn: deathtouch and lifelink.
#[test]
fn black_keyword_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ALLEY_STRANGLER, GIFTED_AETHERBORN])
        .build();
    let strangler = s.find_on_battlefield(P0, &ALLEY_STRANGLER).unwrap();
    let gifted = s.find_on_battlefield(P0, &GIFTED_AETHERBORN).unwrap();
    assert!(s.has_keyword(strangler, Keyword::Menace));
    assert!(s.has_keyword(gifted, Keyword::Deathtouch));
    assert!(s.has_keyword(gifted, Keyword::Lifelink));
}

/// Battle at the Bridge: improvise; target creature gets -X/-X; you gain X.
#[test]
fn battle_at_the_bridge_scales_with_x() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_AT_THE_BRIDGE])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Improvise(vec![ring])],
        ..Payment::from_pool()
    };
    // X = 3: {3}{B} paid by {B}{B}{B} and one improvised artifact.
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BATTLE_AT_THE_BRIDGE,
        vec![Target::Object(giant)],
        3,
        paid,
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, 23);
}

/// Cruel Finality: -2/-2 and scry 1.
#[test]
fn cruel_finality_shrinks_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[CRUEL_FINALITY])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRUEL_FINALITY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Daring Demolition: destroy a creature or Vehicle (not another artifact).
#[test]
fn daring_demolition_destroys_creatures_and_vehicles() {
    let s = Scenario::new()
        .hand(P0, &[DARING_DEMOLITION, DARING_DEMOLITION])
        .permanent(P1, test_vehicle())
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .mana(P0, ManaType::Black, 8)
        .build();
    let vehicle = s
        .find_on_battlefield(P1, &OracleId::new("test-vehicle-aerb"))
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DARING_DEMOLITION,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARING_DEMOLITION,
        vec![Target::Object(vehicle)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARING_DEMOLITION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(
        s.find_on_battlefield(P1, &OracleId::new("test-vehicle-aerb"))
            .is_none()
    );
}

/// Defiant Salvager: sacrifice an artifact or creature at sorcery speed for
/// a +1/+1 counter (not when it sacrifices itself).
#[test]
fn defiant_salvager_sacrifices_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFIANT_SALVAGER, ORNITHOPTER])
        .build();
    let salvager = s.find_on_battlefield(P0, &DEFIANT_SALVAGER).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, salvager, "Sacrifice an artifact or creature");
    let paid = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let one = settle(&activate(&s, P0, salvager, i, vec![], paid(thopter)).unwrap());
    assert_eq!(counters_on(&one, salvager), 1, "one counter, not two");
    let itself = settle(&activate(&s, P0, salvager, i, vec![], paid(salvager)).unwrap());
    assert!(itself.find_on_battlefield(P0, &DEFIANT_SALVAGER).is_none());
    let opp = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEFIANT_SALVAGER, ORNITHOPTER])
        .build();
    let salvager = opp.find_on_battlefield(P0, &DEFIANT_SALVAGER).unwrap();
    let thopter = opp.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&opp, salvager, "Sacrifice an artifact or creature");
    assert!(activate(&opp, P0, salvager, i, vec![], paid(thopter)).is_err());
}

/// Fen Hauler: can't be blocked by artifact creatures.
#[test]
fn fen_hauler_evades_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FEN_HAULER])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let hauler = s.find_on_battlefield(P0, &FEN_HAULER).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[hauler], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: hauler,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked(thopter).is_err());
    assert!(blocked(bears).is_ok());
}

/// Foundry Hornet: flying; with a +1/+1-countered creature, opposing
/// creatures get -1/-1 (checked as it enters).
#[test]
fn foundry_hornet_needs_a_countered_creature() {
    let setup = |counters: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[FOUNDRY_HORNET])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 4);
        if counters {
            sc = sc.counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1);
        }
        sc.build()
    };
    let s = setup(true);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &FOUNDRY_HORNET,
        vec![],
        Payment::from_pool(),
    )));
    let hornet = s.find_on_battlefield(P0, &FOUNDRY_HORNET).unwrap();
    assert!(s.has_keyword(hornet, Keyword::Flying));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3), "your creatures aren't shrunk");
    let s = setup(false);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &FOUNDRY_HORNET,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.power(giant), Some(3));
}

/// Fourth Bridge Prowler: you may give target creature -1/-1; it can target
/// itself.
#[test]
fn fourth_bridge_prowler_may_shrink_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FOURTH_BRIDGE_PROWLER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOURTH_BRIDGE_PROWLER,
        vec![],
        Payment::from_pool(),
    ));
    let prowler = s.find_on_battlefield(P0, &FOURTH_BRIDGE_PROWLER).unwrap();
    let s = target_trigger(&s, P0, vec![Target::Object(bears)]);
    let yes = settle(&option(&s, P0, 1));
    assert_eq!((yes.power(bears), yes.toughness(bears)), (Some(1), Some(1)));
    let no = settle(&option(&s, P0, 0));
    assert_eq!(no.power(bears), Some(2));
    let s2 = Scenario::new()
        .hand(P0, &[FOURTH_BRIDGE_PROWLER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s2 = resolve_top(&cast(
        &s2,
        P0,
        &FOURTH_BRIDGE_PROWLER,
        vec![],
        Payment::from_pool(),
    ));
    let me = s2.find_on_battlefield(P0, &FOURTH_BRIDGE_PROWLER).unwrap();
    let s2 = target_trigger(&s2, P0, vec![Target::Object(me)]);
    let s2 = settle(&option(&s2, P0, 1));
    assert!(s2.find_on_battlefield(P0, &FOURTH_BRIDGE_PROWLER).is_none());
    let _ = prowler;
}

/// Herald of Anguish: flying; each opponent discards at your end step;
/// {1}{B}, sacrifice an artifact: -2/-2.
#[test]
fn herald_of_anguish_discards_and_shrinks() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_ANGUISH, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_hand(P1, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let herald = s.find_on_battlefield(P0, &HERALD_OF_ANGUISH).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(herald, Keyword::Flying));
    let i = ability_index(&s, herald, "Sacrifice an artifact");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..Payment::from_pool()
    };
    let shrunk = settle(&activate(&s, P0, herald, i, vec![Target::Object(bears)], paid).unwrap());
    assert!(shrunk.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    // The opponent chooses which card to discard.
    let first = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![first]);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Ironclad Revolutionary: you may sacrifice an artifact for two +1/+1
/// counters and 2 life loss for each opponent.
#[test]
fn ironclad_revolutionary_sacrifices_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[IRONCLAD_REVOLUTIONARY])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Black, 6)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &IRONCLAD_REVOLUTIONARY,
        vec![],
        Payment::from_pool(),
    )));
    let me = s.find_on_battlefield(P0, &IRONCLAD_REVOLUTIONARY).unwrap();
    let yes = choose(&s, P0, vec![ring]);
    assert_eq!(counters_on(&yes, me), 2);
    assert_eq!(yes.player(P1).life, 18);
    assert!(yes.find_on_battlefield(P0, &SOL_RING).is_none());
    let no = choose(&s, P0, vec![]);
    assert_eq!(counters_on(&no, me), 0);
    assert_eq!(no.player(P1).life, 20);
}

/// Midnight Entourage: other Aetherborn get +1/+1; it and each other
/// Aetherborn dying draws and costs 1 life, once per creature.
#[test]
fn midnight_entourage_buffs_and_draws_when_aetherborn_die() {
    let s = Scenario::new()
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(P0, &[MIDNIGHT_ENTOURAGE, ALLEY_STRANGLER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 4)
        .build();
    let entourage = s.find_on_battlefield(P0, &MIDNIGHT_ENTOURAGE).unwrap();
    let strangler = s.find_on_battlefield(P0, &ALLEY_STRANGLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        (s.power(strangler), s.toughness(strangler)),
        (Some(3), Some(4))
    );
    assert_eq!(s.power(entourage), Some(3), "not itself");
    assert_eq!(s.power(bears), Some(2), "not a non-Aetherborn");
    let s = settle(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2, "one card for each Aetherborn");
    assert_eq!(s.player(P0).life, 18);
}

/// Night Market Aeronaut: flying; enters with a +1/+1 counter with revolt.
#[test]
fn night_market_aeronaut_enters_with_a_counter_with_revolt() {
    let s = revolt_position(&NIGHT_MARKET_AERONAUT, 1, 3);
    let none = settle(&resolve_top(&cast(
        &s,
        P0,
        &NIGHT_MARKET_AERONAUT,
        vec![],
        Payment::from_pool(),
    )));
    let id = none
        .find_on_battlefield(P0, &NIGHT_MARKET_AERONAUT)
        .unwrap();
    assert!(none.has_keyword(id, Keyword::Flying));
    assert_eq!(counters_on(&none, id), 0);
    let theirs = after_leaving(&s, false);
    let theirs = resolve_top(&cast(
        &theirs,
        P0,
        &NIGHT_MARKET_AERONAUT,
        vec![],
        Payment::from_pool(),
    ));
    let id = theirs
        .find_on_battlefield(P0, &NIGHT_MARKET_AERONAUT)
        .unwrap();
    assert_eq!(counters_on(&theirs, id), 0);
    let mine = after_leaving(&s, true);
    let mine = resolve_top(&cast(
        &mine,
        P0,
        &NIGHT_MARKET_AERONAUT,
        vec![],
        Payment::from_pool(),
    ));
    let id = mine
        .find_on_battlefield(P0, &NIGHT_MARKET_AERONAUT)
        .unwrap();
    assert_eq!(counters_on(&mine, id), 1);
}

/// Perilous Predicament: each opponent sacrifices an artifact creature and a
/// nonartifact creature of their choice.
#[test]
fn perilous_predicament_sacrifices_one_of_each() {
    let s = Scenario::new()
        .hand(P0, &[PERILOUS_PREDICAMENT])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PERILOUS_PREDICAMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![giant])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "chosen");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.permanents_controlled_by(P1)
            .into_iter()
            .filter(|id| s.is_creature(*id))
            .count(),
        1,
        "two creatures were sacrificed"
    );
    let only_artifacts = Scenario::new()
        .hand(P0, &[PERILOUS_PREDICAMENT])
        .battlefield(P1, &[ORNITHOPTER, SOL_RING])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &only_artifacts,
        P0,
        &PERILOUS_PREDICAMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Renegade's Getaway: target permanent gains indestructible; a Servo (which
/// doesn't).
#[test]
fn renegades_getaway_protects_a_permanent_and_makes_a_servo() {
    let s = Scenario::new()
        .hand(P0, &[RENEGADES_GETAWAY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RENEGADES_GETAWAY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert_eq!(named_count(&s, P0, "Servo Token"), 1);
    let servo = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Servo Token")
        .unwrap();
    assert!(!s.has_keyword(servo, Keyword::Indestructible));
}

/// Resourceful Return: return a creature card; draw if you control an
/// artifact.
#[test]
fn resourceful_return_draws_with_an_artifact() {
    let setup = |artifact: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[RESOURCEFUL_RETURN])
            .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Black, 2);
        if artifact {
            sc = sc.battlefield(P0, &[ARCANE_SIGNET]);
        }
        sc.build()
    };
    let s = setup(false);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RESOURCEFUL_RETURN,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESOURCEFUL_RETURN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = setup(true);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESOURCEFUL_RETURN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Secret Salvage: exile a nonland card from your graveyard; search for any
/// number of cards with that name.
#[test]
fn secret_salvage_fetches_every_copy() {
    let s = Scenario::new()
        .hand(P0, &[SECRET_SALVAGE])
        .graveyard(P0, &[GRIZZLY_BEARS, ISLAND])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SECRET_SALVAGE,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SECRET_SALVAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let copies: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .collect();
    let s = choose(&s, P0, copies);
    assert_eq!(
        s.player(P0)
            .hand
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Grizzly Bears")
            .count(),
        2
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Sly Requisitioner: whenever a nontoken artifact you control goes to the
/// graveyard from the battlefield, a Servo.
#[test]
fn sly_requisitioner_makes_servos_for_dying_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .battlefield(P0, &[SLY_REQUISITIONER, SOL_RING])
        .battlefield(P1, &[ARCANE_SIGNET])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let signet = s.find_on_battlefield(P1, &ARCANE_SIGNET).unwrap();
    let theirs = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(signet)],
        Payment::from_pool(),
    ));
    assert_eq!(named_count(&theirs, P0, "Servo Token"), 0);
    let mine = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(named_count(&mine, P0, "Servo Token"), 1);
}

/// Vengeful Rebel: revolt: target creature an opponent controls gets -3/-3.
#[test]
fn vengeful_rebel_shrinks_with_revolt() {
    let s = revolt_position(&VENGEFUL_REBEL, 1, 2);
    let none = settle(&resolve_top(&cast(
        &s,
        P0,
        &VENGEFUL_REBEL,
        vec![],
        Payment::from_pool(),
    )));
    assert!(none.pending.is_none());
    let mine = after_leaving(&s, true);
    let giant = mine.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mine = resolve_top(&cast(
        &mine,
        P0,
        &VENGEFUL_REBEL,
        vec![],
        Payment::from_pool(),
    ));
    let mine = target_trigger(&mine, P0, vec![Target::Object(giant)]);
    assert!(mine.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let theirs = after_leaving(&s, false);
    let theirs = settle(&resolve_top(&cast(
        &theirs,
        P0,
        &VENGEFUL_REBEL,
        vec![],
        Payment::from_pool(),
    )));
    assert!(theirs.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Yahenni: haste; a +1/+1 counter whenever an opponent's creature dies;
/// sacrifice another creature for indestructible.
#[test]
fn yahenni_grows_and_sacrifices_for_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[YAHENNI_UNDYING_PARTISAN, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let yahenni = s
        .find_on_battlefield(P0, &YAHENNI_UNDYING_PARTISAN)
        .unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(yahenni, Keyword::Haste));
    let i = ability_index(&s, yahenni, "Sacrifice another creature");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(mine)],
        ..Payment::from_pool()
    };
    let safe = settle(&activate(&s, P0, yahenni, i, vec![], paid).unwrap());
    assert!(safe.has_keyword(yahenni, Keyword::Indestructible));
    assert_eq!(counters_on(&safe, yahenni), 0, "its own side doesn't count");
    let s = bolt(&s, Target::Object(theirs));
    assert_eq!(counters_on(&s, yahenni), 1);
}

/// Yahenni's Expertise: all creatures get -3/-3; cast a spell with mana
/// value 3 or less free.
#[test]
fn yahennis_expertise_shrinks_everything_and_casts_free() {
    let s = Scenario::new()
        .hand(P0, &[YAHENNIS_EXPERTISE, GRIZZLY_BEARS])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YAHENNIS_EXPERTISE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    // With a single candidate the free cast is offered directly.
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        choose(&s, P0, vec![bears])
    } else {
        s.clone()
    };
    let s = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2), "cast after the -3/-3 resolved");
}

// ----- Energy -----------------------------------------------------------------

/// Aether Poisoner: deathtouch; two {E}; attacking, pay {E}{E} for a Servo.
#[test]
fn aether_poisoner_makes_a_servo_for_energy() {
    let s = cast_black(&AETHER_POISONER, 2);
    assert_eq!(s.player(P0).energy(), 2);
    let poisoner = s.find_on_battlefield(P0, &AETHER_POISONER).unwrap();
    assert!(s.has_keyword(poisoner, Keyword::Deathtouch));
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHER_POISONER])
        .build();
    s.player_mut(P0).set_energy(2);
    let poisoner = s.find_on_battlefield(P0, &AETHER_POISONER).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[poisoner], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(named_count(&paid, P0, "Servo Token"), 1);
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&attacked, P0, 1);
    assert_eq!(named_count(&declined, P0, "Servo Token"), 0);
}

/// Glint-Sleeve Siphoner: menace; {E} when it enters or attacks; pay
/// {E}{E} at upkeep to draw and lose 1 life.
#[test]
fn glint_sleeve_siphoner_gets_energy_and_draws() {
    let s = cast_black(&GLINT_SLEEVE_SIPHONER, 2);
    assert_eq!(s.player(P0).energy(), 1, "entering");
    let siphoner = s.find_on_battlefield(P0, &GLINT_SLEEVE_SIPHONER).unwrap();
    assert!(s.has_keyword(siphoner, Keyword::Menace));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GLINT_SLEEVE_SIPHONER])
        .build();
    let siphoner = s.find_on_battlefield(P0, &GLINT_SLEEVE_SIPHONER).unwrap();
    let s = settle(&attack(&s, P0, &[siphoner], P1));
    assert_eq!(s.player(P0).energy(), 1, "attacking");
    let mut s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GLINT_SLEEVE_SIPHONER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 3)
        .build();
    s.player_mut(P0).set_energy(2);
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0
    }));
    let paid = option(&s, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    assert_eq!(paid.player(P0).life, 19);
    assert_eq!(paid.player(P0).hand.len(), 1);
    let declined = option(&s, P0, 1);
    assert_eq!(declined.player(P0).energy(), 2);
}

/// Gonti's Machinations: {E} the first time you lose life each turn;
/// {E}{E}, sacrifice: each opponent loses 3 and you gain that much.
#[test]
fn gontis_machinations_gains_energy_and_drains() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[GONTIS_MACHINATIONS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = bolt(&s, Target::Player(P0));
    assert_eq!(s.player(P0).energy(), 1, "first life loss");
    let s = bolt(&s, Target::Player(P0));
    assert_eq!(s.player(P0).energy(), 1, "only the first each turn");
    let mut s = Scenario::new()
        .battlefield(P0, &[GONTIS_MACHINATIONS])
        .build();
    s.player_mut(P0).set_energy(2);
    let machinations = s.find_on_battlefield(P0, &GONTIS_MACHINATIONS).unwrap();
    let i = ability_index(&s, machinations, "Each opponent loses 3");
    let s = settle(&activate(&s, P0, machinations, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &GONTIS_MACHINATIONS).is_none());
}
