//! Behaviour tests for the green Kaladesh (KLD) cards: each test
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

/// Cultivator of blades: fabricate 2.
#[test]
fn cultivator_of_blades_fabricates() {
    check_fabricate(&CULTIVATOR_OF_BLADES, ManaType::Green, 5, 2);
}

/// Elegant edgecrafters: fabricate 2.
#[test]
fn elegant_edgecrafters_fabricates() {
    check_fabricate(&ELEGANT_EDGECRAFTERS, ManaType::Green, 6, 2);
}

/// Highspire artisan: fabricate 1.
#[test]
fn highspire_artisan_fabricates() {
    check_fabricate(&HIGHSPIRE_ARTISAN, ManaType::Green, 3, 1);
}

/// Peema outrider: fabricate 1.
#[test]
fn peema_outrider_fabricates() {
    check_fabricate(&PEEMA_OUTRIDER, ManaType::Green, 4, 1);
}

/// Cultivator of Blades: attacking, you may have the other attackers get
/// +X/+X, X its power (3 with the counters).
#[test]
fn cultivator_of_blades_pumps_the_other_attackers() {
    let (s, cultivator) = fabricated(&CULTIVATOR_OF_BLADES, ManaType::Green, 5);
    let s = option(&s, P0, 0);
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).add_to(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    if let Some(o) = s.object(cultivator) {
        assert!(o.summoning_sick);
    }
    let mut s = s;
    for id in [cultivator, bears] {
        s.object_mut(id).unwrap().summoning_sick = false;
    }
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[cultivator, bears], P1);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert_eq!(s.power(cultivator), Some(3));
}

/// Thriving Rhino: enters with {E}{E}; attacking, you may pay {E}{E} for a
/// +1/+1 counter, and can't with less.
#[test]
fn thriving_rhino_pays_energy_for_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[THRIVING_RHINO])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &THRIVING_RHINO, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).energy(), 2);
    let rhino = s.find_on_battlefield(P0, &THRIVING_RHINO).unwrap();
    let mut s = s;
    s.object_mut(rhino).unwrap().summoning_sick = false;
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[rhino], P1);
    let s = resolve_top(&s);
    let paid = option(&s, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    assert_eq!(
        paid.object(rhino)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let declined = option(&s, P0, 1);
    assert_eq!(declined.player(P0).energy(), 2);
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

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

/// Casts `card` from P0's hand with `mana` green and resolves it and its
/// enters trigger up to a decision.
fn cast_green(card: &OracleId, mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Green, mana)
        .build();
    settle(&resolve_top(&cast(
        &s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )))
}

// ----- Green creatures and spells -----------------------------------------------

/// Appetite for the Unnatural: destroy an artifact or enchantment; gain 2.
#[test]
fn appetite_for_the_unnatural_destroys_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[APPETITE_FOR_THE_UNNATURAL])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &APPETITE_FOR_THE_UNNATURAL,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &APPETITE_FOR_THE_UNNATURAL,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(s.player(P0).life, 22);
}

/// Arborback Stomper: trample; gain 5 life.
#[test]
fn arborback_stomper_gains_five_life() {
    let s = cast_green(&ARBORBACK_STOMPER, 5);
    let id = s.find_on_battlefield(P0, &ARBORBACK_STOMPER).unwrap();
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!(s.player(P0).life, 25);
}

/// Armorcraft Judge: draw a card for each creature you control with a
/// +1/+1 counter (not per counter).
#[test]
fn armorcraft_judge_counts_creatures_with_counters() {
    let s = Scenario::new()
        .hand(P0, &[ARMORCRAFT_JUDGE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &ARMORCRAFT_JUDGE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Commencement of Festivities: prevent all combat damage to players this
/// turn (creatures still take damage).
#[test]
fn commencement_of_festivities_protects_players() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[COMMENCEMENT_OF_FESTIVITIES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[giant, angel], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &COMMENCEMENT_OF_FESTIVITIES,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, bears, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20, "the Angel's damage was prevented");
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "combat damage to creatures isn't"
    );
}

/// Cowl Prowler and Terrain Elemental: their bodies.
#[test]
fn green_vanilla_bodies() {
    let s = Scenario::new()
        .battlefield(P0, &[COWL_PROWLER, TERRAIN_ELEMENTAL])
        .build();
    let prowler = s.find_on_battlefield(P0, &COWL_PROWLER).unwrap();
    let elemental = s.find_on_battlefield(P0, &TERRAIN_ELEMENTAL).unwrap();
    assert_eq!((s.power(prowler), s.toughness(prowler)), (Some(6), Some(6)));
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(3), Some(2))
    );
}

/// Dubious Challenge: exile up to two creature cards from the top ten; the
/// opponent may take one under their control; you get the rest.
#[test]
fn dubious_challenge_splits_the_exiled_creatures() {
    let library = [
        GRIZZLY_BEARS,
        ISLAND,
        HILL_GIANT,
        FOREST,
        MOUNTAIN,
        SERRA_ANGEL,
        PLAINS,
        ISLAND,
        FOREST,
        MOUNTAIN,
        ISLAND,
    ];
    let setup = || {
        Scenario::new()
            .hand(P0, &[DUBIOUS_CHALLENGE])
            .library(P0, &library)
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let go = || {
        let s = setup();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DUBIOUS_CHALLENGE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
        let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
        (s, bears, giant)
    };
    let (s, bears, giant) = go();
    let s = choose(&s, P0, vec![bears, giant]);
    // The exiled cards are new objects.
    let exiled_giant = exiled(&s, &HILL_GIANT);
    let s = choose(&s, P1, vec![exiled_giant]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some(), "theirs");
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(), "yours");
    // Declining gives you both.
    let (s, bears, giant) = go();
    let s = choose(&s, P0, vec![bears, giant]);
    let s = choose(&s, P1, vec![]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Exiling nothing is allowed.
    let (s, _, _) = go();
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.pending.is_none());
}

/// Durable Handicraft: pay {1} for a +1/+1 counter on each creature you
/// control that enters; {5}{G}, sacrifice: a counter on each creature.
#[test]
fn durable_handicraft_adds_counters() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[DURABLE_HANDICRAFT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(counters_on(&paid, bears), 1);
    let declined = pay(&s, P0, None);
    assert_eq!(counters_on(&declined, bears), 0);
    let s = Scenario::new()
        .battlefield(P0, &[DURABLE_HANDICRAFT, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 6)
        .build();
    let handicraft = s.find_on_battlefield(P0, &DURABLE_HANDICRAFT).unwrap();
    let i = ability_index(&s, handicraft, "Put a +1/+1 counter on each");
    let s = settle(&activate(&s, P0, handicraft, i, vec![], Payment::from_pool()).unwrap());
    for card in [GRIZZLY_BEARS, HILL_GIANT] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(counters_on(&s, id), 1);
    }
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(counters_on(&s, angel), 0);
    assert!(s.find_on_battlefield(P0, &DURABLE_HANDICRAFT).is_none());
}

/// Kujar Seedsculptor: a +1/+1 counter on target creature you control.
#[test]
fn kujar_seedsculptor_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[KUJAR_SEEDSCULPTOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KUJAR_SEEDSCULPTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(counters_on(&s, bears), 1);
}

/// Larger Than Life: +4/+4 and trample.
#[test]
fn larger_than_life_pumps_and_tramples() {
    let s = Scenario::new()
        .hand(P0, &[LARGER_THAN_LIFE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LARGER_THAN_LIFE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(6)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Nature's Way: your creature gains vigilance and trample and deals damage
/// equal to its power to a creature you don't control.
#[test]
fn natures_way_makes_your_creature_hit() {
    let s = Scenario::new()
        .hand(P0, &[NATURES_WAY])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &NATURES_WAY,
            vec![Target::Object(giant), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURES_WAY,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(giant, Keyword::Vigilance));
    assert!(s.has_keyword(giant, Keyword::Trample));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(giant).unwrap().damage, 0, "it isn't fighting");
}

/// Nissa, Vital Force: +1 animates a land (still a land) until your next
/// turn; -3 returns a permanent card; -6 gives the land-draw emblem.
#[test]
fn nissa_vital_force_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_VITAL_FORCE])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_VITAL_FORCE).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let i = ability_index(&s, nissa, "+1:");
    assert!(
        activate(
            &s,
            P0,
            nissa,
            i,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            nissa,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(forest).unwrap().tapped);
    assert!(s.is_creature(forest));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(5), Some(5)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert!(s.characteristics(forest).unwrap().has_type(CardType::Land));
    assert_eq!(s.object(nissa).unwrap().counter(&CounterKind::Loyalty), 6);
}

#[test]
fn nissa_vital_force_returns_a_permanent_card() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_VITAL_FORCE])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_VITAL_FORCE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, nissa, "−3:");
    assert!(
        activate(
            &s,
            P0,
            nissa,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            nissa,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn nissa_vital_force_emblem_draws_for_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_VITAL_FORCE])
        .counters(P0, &NISSA_VITAL_FORCE, CounterKind::Loyalty, 1)
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_VITAL_FORCE).unwrap();
    let i = ability_index(&s, nissa, "−6:");
    let s = settle(&activate(&s, P0, nissa, i, vec![], Payment::from_pool()).unwrap());
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Ornamental Courage: untap target creature; +1/+3.
#[test]
fn ornamental_courage_untaps_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[ORNAMENTAL_COURAGE])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ORNAMENTAL_COURAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(5)));
}

/// Oviya Pashiri: {2}{G}, {T}: a Servo; {4}{G}, {T}: an X/X Construct, X the
/// creatures you control (the token not counted).
#[test]
fn oviya_pashiri_makes_servos_and_constructs() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[OVIYA_PASHIRI_SAGE_LIFECRAFTER, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let s = setup();
    let oviya = s
        .find_on_battlefield(P0, &OVIYA_PASHIRI_SAGE_LIFECRAFTER)
        .unwrap();
    let i = ability_index(&s, oviya, "Create a 1/1");
    let servo = settle(&activate(&s, P0, oviya, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named_count(&servo, P0, "Servo Token"), 1);
    let j = ability_index(&s, oviya, "Construct");
    let s = settle(&activate(&s, P0, oviya, j, vec![], Payment::from_pool()).unwrap());
    let construct = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Construct Token")
        .unwrap();
    assert_eq!(
        (s.power(construct), s.toughness(construct)),
        (Some(2), Some(2))
    );
}

/// Take Down: 4 damage to a creature with flying, or 1 damage to each.
#[test]
fn take_down_hits_fliers() {
    let s = Scenario::new()
        .hand(P0, &[TAKE_DOWN, TAKE_DOWN])
        .battlefield(P1, &[SERRA_ANGEL, ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &TAKE_DOWN).unwrap())
                .targets(vec![Target::Object(bears)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &TAKE_DOWN,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(one.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let all = resolve_top(&cast_mode(
        &s,
        P0,
        &TAKE_DOWN,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(all.object(angel).unwrap().damage, 1);
    assert_eq!(all.object(thopter).unwrap().damage, 1);
    assert_eq!(all.object(bears).unwrap().damage, 0);
}

/// Verdurous Gearhulk: distribute four +1/+1 counters among creatures you
/// control (it may target itself).
#[test]
fn verdurous_gearhulk_distributes_counters() {
    let s = Scenario::new()
        .hand(P0, &[VERDUROUS_GEARHULK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VERDUROUS_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let hulk = s.find_on_battlefield(P0, &VERDUROUS_GEARHULK).unwrap();
    assert!(refuses(&s, vec![Target::Object(giant); 4]));
    let s = target_trigger(
        &s,
        P0,
        vec![
            Target::Object(bears),
            Target::Object(hulk),
            Target::Object(hulk),
            Target::Object(hulk),
        ],
    );
    assert_eq!(counters_on(&s, bears), 1);
    assert_eq!(counters_on(&s, hulk), 3);
}

fn refuses(s: &GameState, targets: Vec<Target>) -> bool {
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

/// Wild Wanderer: you may fetch a basic land onto the battlefield tapped.
#[test]
fn wild_wanderer_fetches_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[WILD_WANDERER])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &WILD_WANDERER,
        vec![],
        Payment::from_pool(),
    )));
    let yes = choose(&option(&s, P0, 1), P0, vec![forest]);
    let land = yes.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(yes.object(land).unwrap().tapped);
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P0, &FOREST).is_none());
}

/// Wildest Dreams: return X target cards from your graveyard (any card);
/// exile it.
#[test]
fn wildest_dreams_returns_x_cards_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[WILDEST_DREAMS])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING, ISLAND])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WILDEST_DREAMS,
        vec![Target::Object(bears), Target::Object(island)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &WILDEST_DREAMS).is_none());
    exiled(&s, &WILDEST_DREAMS);
}

/// Wily Bandar: {2}{G}: indestructible until end of turn.
#[test]
fn wily_bandar_gains_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[WILY_BANDAR])
        .mana(P0, ManaType::Green, 3)
        .build();
    let id = s.find_on_battlefield(P0, &WILY_BANDAR).unwrap();
    let i = ability_index(&s, id, "gains indestructible");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Indestructible));
}

/// Nissa, Nature's Artisan: +3 life; -4: lands from the top two to the
/// battlefield, the rest to hand; -12: +5/+5 and trample for your creatures.
#[test]
fn nissa_natures_artisan_uses_its_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_NATURES_ARTISAN, GRIZZLY_BEARS])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_NATURES_ARTISAN).unwrap();
    let i = ability_index(&s, nissa, "+3:");
    let plus = settle(&activate(&s, P0, nissa, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus.player(P0).life, 23);
    let i = ability_index(&s, nissa, "−4:");
    let s = settle(&activate(&s, P0, nissa, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn nissa_natures_artisan_ultimate_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_NATURES_ARTISAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &NISSA_NATURES_ARTISAN, CounterKind::Loyalty, 7)
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_NATURES_ARTISAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, nissa, "−12:");
    let s = settle(&activate(&s, P0, nissa, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(7)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(giant), Some(3));
}

/// Guardian of the Great Conduit: reach; with a Nissa planeswalker, +2/+0
/// and vigilance.
#[test]
fn guardian_of_the_great_conduit_likes_nissa() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_THE_GREAT_CONDUIT])
        .battlefield(P1, &[NISSA_VITAL_FORCE])
        .build();
    let id = s
        .find_on_battlefield(P0, &GUARDIAN_OF_THE_GREAT_CONDUIT)
        .unwrap();
    assert!(s.has_keyword(id, Keyword::Reach));
    assert_eq!(s.power(id), Some(2));
    assert!(!s.has_keyword(id, Keyword::Vigilance));
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_THE_GREAT_CONDUIT, NISSA_VITAL_FORCE])
        .build();
    let id = s
        .find_on_battlefield(P0, &GUARDIAN_OF_THE_GREAT_CONDUIT)
        .unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    assert!(s.has_keyword(id, Keyword::Vigilance));
}

/// Verdant Crescendo: a basic land onto the battlefield tapped; fetch
/// Nissa, Nature's Artisan from your library or graveyard.
#[test]
fn verdant_crescendo_fetches_a_land_and_nissa() {
    let s = Scenario::new()
        .hand(P0, &[VERDANT_CRESCENDO])
        .library(P0, &[FOREST, NISSA_NATURES_ARTISAN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let nissa = find_in_library(&s, P0, &NISSA_NATURES_ARTISAN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VERDANT_CRESCENDO,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![forest]);
    let s = choose(&s, P0, vec![nissa]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &NISSA_NATURES_ARTISAN).is_some());
    // From the graveyard.
    let s = Scenario::new()
        .hand(P0, &[VERDANT_CRESCENDO])
        .graveyard(P0, &[NISSA_NATURES_ARTISAN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let nissa = s.find_in_graveyard(P0, &NISSA_NATURES_ARTISAN).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VERDANT_CRESCENDO,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![forest]);
    let s = choose(&s, P0, vec![nissa]);
    assert!(s.find_in_hand(P0, &NISSA_NATURES_ARTISAN).is_some());
}

// ----- Energy -----------------------------------------------------------------

/// Architect of the Untamed: {E} when a land enters; pay eight {E} for a
/// 6/6 Beast.
#[test]
fn architect_of_the_untamed_collects_energy_and_makes_beasts() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHITECT_OF_THE_UNTAMED])
        .hand(P0, &[FOREST])
        .build();
    let architect = s
        .find_on_battlefield(P0, &ARCHITECT_OF_THE_UNTAMED)
        .unwrap();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P0).energy(), 1);
    let mut s = s;
    s.player_mut(P0).set_energy(8);
    let i = ability_index(&s, architect, "Create a 6/6");
    let s = settle(&activate(&s, P0, architect, i, vec![], Payment::from_pool()).unwrap());
    let beast = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Beast Token")
        .unwrap();
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(6), Some(6)));
    assert_eq!(s.player(P0).energy(), 0);
}

/// Attune with Aether: a basic land to hand and {E}{E}.
#[test]
fn attune_with_aether_fetches_a_land_and_gives_energy() {
    let s = Scenario::new()
        .hand(P0, &[ATTUNE_WITH_AETHER])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ATTUNE_WITH_AETHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).energy(), 2);
}

/// Bristling Hydra: three {E}; pay {E}{E}{E}: a +1/+1 counter and hexproof.
#[test]
fn bristling_hydra_grows_for_energy() {
    let s = cast_green(&BRISTLING_HYDRA, 4);
    assert_eq!(s.player(P0).energy(), 3);
    let hydra = s.find_on_battlefield(P0, &BRISTLING_HYDRA).unwrap();
    let i = ability_index(&s, hydra, "Put a +1/+1 counter");
    let s = settle(&activate(&s, P0, hydra, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, hydra), 1);
    assert!(s.has_keyword(hydra, Keyword::Hexproof));
    assert_eq!(s.player(P0).energy(), 0);
}

/// Longtusk Cub: combat damage to a player gives {E}{E}; pay {E}{E} for a
/// counter.
#[test]
fn longtusk_cub_collects_and_spends_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[LONGTUSK_CUB])
        .unknown_library(P1, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &LONGTUSK_CUB).unwrap();
    let s = resolve_top(&hit_unblocked(&s, cub));
    assert_eq!(s.player(P0).energy(), 2);
    let i = ability_index(&s, cub, "Put a +1/+1 counter");
    let s = settle(&activate(&s, P0, cub, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, cub), 1);
    assert_eq!(s.player(P0).energy(), 0);
}

/// Riparian Tiger: trample; two {E}; attacking, pay {E}{E} for +2/+2.
#[test]
fn riparian_tiger_pumps_when_attacking() {
    let s = cast_green(&RIPARIAN_TIGER, 5);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RIPARIAN_TIGER])
        .build();
    s.player_mut(P0).set_energy(2);
    let tiger = s.find_on_battlefield(P0, &RIPARIAN_TIGER).unwrap();
    assert!(s.has_keyword(tiger, Keyword::Trample));
    let attacked = resolve_top(&attack(&s, P0, &[tiger], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(
        (paid.power(tiger), paid.toughness(tiger)),
        (Some(6), Some(6))
    );
    let declined = option(&attacked, P0, 1);
    assert_eq!(declined.power(tiger), Some(4));
}

/// Sage of Shaila's Claim: three {E}.
#[test]
fn sage_of_shailas_claim_gives_three_energy() {
    let s = cast_green(&SAGE_OF_SHAILAS_CLAIM, 2);
    assert_eq!(s.player(P0).energy(), 3);
}

/// Servant of the Conduit: two {E}; {T}, pay {E}: add one mana of any color.
#[test]
fn servant_of_the_conduit_taps_for_mana_with_energy() {
    let s = cast_green(&SERVANT_OF_THE_CONDUIT, 2);
    assert_eq!(s.player(P0).energy(), 2);
    let servant = s.find_on_battlefield(P0, &SERVANT_OF_THE_CONDUIT).unwrap();
    let mut s = s;
    s.object_mut(servant).unwrap().summoning_sick = false;
    let s = activate_for_mana(&s, P0, servant, 1, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).energy(), 1);
    assert!(s.object(servant).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Verdurous Gearhulk: "distribute four +1/+1 counters among any number of
/// target creatures you control". Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total: its trigger may have no targets.
#[test]
fn verdurous_gearhulk_may_distribute_to_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[VERDUROUS_GEARHULK])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VERDUROUS_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let hulk = s.find_on_battlefield(P0, &VERDUROUS_GEARHULK).unwrap();
    let s = resolve_top(&target_trigger(&s, P0, vec![]));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.power(hulk), Some(4));
}
