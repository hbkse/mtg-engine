//! Behaviour tests for Reality Fracture's green cards: each test builds a
//! position with `Scenario`, uses the card through `apply`, and checks the
//! result against the card's oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const P1P1: CounterKind = CounterKind::PlusOnePlusOne;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&P1P1)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn tokens_named<'a>(s: &'a GameState, name: &str) -> Vec<&'a GameObject> {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == name)
        .collect()
}

fn jace(s: &GameState) -> ObjectId {
    let jaces = tokens_named(s, "Jace Token");
    assert_eq!(jaces.len(), 1, "one Jace token");
    jaces[0].id
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn all(s: &GameState, p: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.find_all_on_battlefield(p, card)
}

fn activate_ok(
    s: &GameState,
    source: ObjectId,
    ability: usize,
    targets: Vec<Target>,
    payment: Payment,
) -> GameState {
    activate(s, P0, source, ability, targets, payment).unwrap_or_else(|e| panic!("{e}"))
}

fn library_card(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    *s.player(p)
        .library
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} not in the library"))
}

fn pending_choice(s: &GameState) -> &EffectChoice {
    match &s.pending {
        Some(Decision::EffectChoice { choice, .. }) => choice,
        other => panic!("expected an effect choice, got {other:?}"),
    }
}

// ----- Arcane Amphisbaena -------------------------------------------------

#[test]
fn arcane_amphisbaena_has_deathtouch_and_empowers_jace_on_entering() {
    // "Deathtouch. When this creature enters, empower Jace 2."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[ARCANE_AMPHISBAENA])
        .library(P0, &[FOREST, FOREST])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCANE_AMPHISBAENA,
        vec![],
        Payment::tap(&forests),
    ));
    let snake = bf(&s, P0, &ARCANE_AMPHISBAENA);
    assert!(s.has_keyword(snake, Keyword::Deathtouch));
    assert_eq!((s.power(snake), s.toughness(snake)), (Some(1), Some(1)));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    // Rule 701.71a: a blue Jace planeswalker token with 0 loyalty, then two
    // loyalty counters on it.
    let jace = jace(&s);
    let token = s.characteristics(jace).unwrap();
    assert!(token.has_type(CardType::Planeswalker));
    assert_eq!(token.colors, vec![Color::Blue]);
    assert_eq!(token.subtypes, vec!["Jace".to_string()]);
    assert_eq!(loyalty(&s, jace), 2);
    // Its "[−1]: Surveil 1".
    let s = activate_ok(&s, jace, 0, vec![], Payment::default());
    let s = resolve_top(&s);
    assert!(matches!(pending_choice(&s), EffectChoice::Surveil { .. }));
    assert_eq!(loyalty(&s, jace), 1);
}

#[test]
fn deathtouch_amphisbaena_kills_what_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[FIRE_ELEMENTAL])
        .battlefield(P0, &[ARCANE_AMPHISBAENA])
        .build();
    let elemental = bf(&s, P1, &FIRE_ELEMENTAL);
    let snake = bf(&s, P0, &ARCANE_AMPHISBAENA);
    let s = attack(&s, P1, &[elemental], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, snake, elemental);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P1, &FIRE_ELEMENTAL).is_none());
}

// ----- Bestial Incursion --------------------------------------------------

#[test]
fn bestial_incursion_makes_a_trampling_beast_and_has_flashback() {
    // "Create a 4/4 green Beast creature token with trample. Flashback {5}{G}"
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[BESTIAL_INCURSION])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BESTIAL_INCURSION,
        vec![],
        Payment::tap(&forests[..4]),
    ));
    let beasts = tokens_named(&s, "Beast Token");
    assert_eq!(beasts.len(), 1);
    let beast = beasts[0].id;
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(4), Some(4)));
    assert!(s.has_keyword(beast, Keyword::Trample));
    let card = s.find_in_graveyard(P0, &BESTIAL_INCURSION).unwrap();

    // Flashback costs {5}{G}: two lands aren't enough.
    let two = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&forests[4..])
    };
    assert!(cast_from(&s, P0, card, vec![], two).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .graveyard(P0, &[BESTIAL_INCURSION])
        .build();
    let forests = all(&s, P0, &FOREST);
    let card = s.find_in_graveyard(P0, &BESTIAL_INCURSION).unwrap();
    let paid = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&forests)
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], paid).unwrap());
    assert_eq!(tokens_named(&s, "Beast Token").len(), 1);
    assert!(s.find_in_graveyard(P0, &BESTIAL_INCURSION).is_none());
    assert!(
        exiled(&s, &BESTIAL_INCURSION).0 > 0,
        "exiled after flashback"
    );
}

// ----- Budding Insurgent --------------------------------------------------

#[test]
fn budding_insurgent_destroys_an_enchantment_and_draws_for_a_legendary_one() {
    // "Vigilance. Sacrifice this creature: Destroy target artifact or
    // enchantment. If that permanent was a legendary enchantment, draw a
    // card. Activate only as a sorcery."
    let s = Scenario::new()
        .battlefield(P0, &[BUDDING_INSURGENT])
        .battlefield(P1, &[WAY_OF_THE_PARADOX, GARDENIZE, HUNTERS_AXE])
        .library(P0, &[FOREST])
        .build();
    let insurgent = bf(&s, P0, &BUDDING_INSURGENT);
    assert!(s.has_keyword(insurgent, Keyword::Vigilance));
    assert_eq!(s.power(insurgent), Some(3));
    let way = bf(&s, P1, &WAY_OF_THE_PARADOX);
    let gardenize = bf(&s, P1, &GARDENIZE);
    let axe = bf(&s, P1, &HUNTERS_AXE);

    // A legendary enchantment: destroyed, and a card drawn.
    let legendary = activate_ok(
        &s,
        insurgent,
        1,
        vec![Target::Object(way)],
        Payment::default(),
    );
    assert!(
        legendary
            .find_in_graveyard(P0, &BUDDING_INSURGENT)
            .is_some()
    );
    let legendary = resolve_top(&legendary);
    assert!(
        legendary
            .find_on_battlefield(P1, &WAY_OF_THE_PARADOX)
            .is_none()
    );
    assert_eq!(legendary.player(P0).hand.len(), 1);

    // A nonlegendary enchantment and an artifact: no card.
    for target in [gardenize, axe] {
        let t = resolve_top(&activate_ok(
            &s,
            insurgent,
            1,
            vec![Target::Object(target)],
            Payment::default(),
        ));
        assert!(t.object(target).is_none(), "destroyed");
        assert_eq!(t.player(P0).hand.len(), 0);
    }

    // Only as a sorcery.
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[BUDDING_INSURGENT])
        .battlefield(P1, &[GARDENIZE])
        .build();
    let insurgent = bf(&combat, P0, &BUDDING_INSURGENT);
    let gardenize = bf(&combat, P1, &GARDENIZE);
    assert!(
        activate(
            &combat,
            P0,
            insurgent,
            1,
            vec![Target::Object(gardenize)],
            Payment::default()
        )
        .is_err()
    );
}

// ----- Carnivorous Cultivator ---------------------------------------------

#[test]
fn carnivorous_cultivator_regrows_a_land_on_combat_damage_and_enroot_bins_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CARNIVOROUS_CULTIVATOR_ENROOT])
        .prepared(P0, &CARNIVOROUS_CULTIVATOR_ENROOT)
        .library(P0, &[ISLAND, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cultivator = s
        .find_on_battlefield(P0, &CARNIVOROUS_CULTIVATOR_ENROOT)
        .unwrap();
    assert!(s.has_keyword(cultivator, Keyword::Deathtouch));
    let s = resolve_top(&cast_prepared(&s, P0, cultivator, vec![], Payment::from_pool()).unwrap());
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s
        .find_in_graveyard(P0, &FOREST)
        .expect("put into the graveyard");
    assert_eq!(s.player(P0).library.len(), 2);

    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[cultivator], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
    });
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Compel Brutality ---------------------------------------------------

#[test]
fn compel_brutality_creature_mode_deals_damage_equal_to_its_power() {
    // "• Target creature you control deals damage equal to its power to
    // target creature or planeswalker an opponent controls."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FIRE_ELEMENTAL])
        .battlefield(P1, &[HIGHBORN_VAMPIRE])
        .hand(P0, &[COMPEL_BRUTALITY])
        .build();
    let forests = all(&s, P0, &FOREST);
    let elemental = bf(&s, P0, &FIRE_ELEMENTAL);
    let vampire = bf(&s, P1, &HIGHBORN_VAMPIRE);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &COMPEL_BRUTALITY,
        vec![Target::Object(elemental), Target::Object(vampire)],
        Payment::tap(&forests),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &HIGHBORN_VAMPIRE).is_none());
    // One-sided: the elemental took nothing.
    assert_eq!(s.object(elemental).unwrap().damage, 0);
}

#[test]
fn compel_brutality_planeswalker_mode_deals_damage_equal_to_its_loyalty() {
    // "• Target planeswalker you control deals damage equal to its loyalty
    // to target creature or planeswalker an opponent controls."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, GARRUK_CURSE_BREAKER])
        .battlefield(P1, &[FIRE_ELEMENTAL])
        .hand(P0, &[COMPEL_BRUTALITY])
        .build();
    let forests = all(&s, P0, &FOREST);
    let garruk = bf(&s, P0, &GARRUK_CURSE_BREAKER);
    let elemental = bf(&s, P1, &FIRE_ELEMENTAL);
    // The creature mode can't use a planeswalker as its source.
    assert!(
        try_cast(
            &s,
            P0,
            &COMPEL_BRUTALITY,
            vec![Target::Object(garruk), Target::Object(elemental)],
            Payment::tap(&forests),
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &COMPEL_BRUTALITY,
        vec![Target::Object(garruk), Target::Object(elemental)],
        Payment::tap(&forests),
        Some(1),
    ));
    // Loyalty 5 against toughness 4.
    assert!(s.find_on_battlefield(P1, &FIRE_ELEMENTAL).is_none());
    assert_eq!(loyalty(&s, garruk), 5);
}

// ----- Flourishing Grapple ------------------------------------------------

#[test]
fn flourishing_grapple_strips_a_red_creature_and_bites_it() {
    // "Target creature or planeswalker an opponent controls that's red or
    // white loses all abilities until end of turn. Target creature you
    // control deals damage equal to its power to that permanent."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .battlefield(P1, &[HEALERS_HAWK, SWAB_GOBLIN, HIGHBORN_VAMPIRE])
        .hand(P0, &[FLOURISHING_GRAPPLE])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let bear = bf(&s, P0, &BEAR_CUB);
    let hawk = bf(&s, P1, &HEALERS_HAWK);
    let vampire = bf(&s, P1, &HIGHBORN_VAMPIRE);
    // A black creature isn't a legal first target.
    assert!(
        try_cast(
            &s,
            P0,
            &FLOURISHING_GRAPPLE,
            vec![Target::Object(vampire), Target::Object(bear)],
            Payment::tap(&[forest]),
        )
        .is_err()
    );
    // The white hawk loses flying and lifelink, then takes 2.
    let s = cast(
        &s,
        P0,
        &FLOURISHING_GRAPPLE,
        vec![Target::Object(hawk), Target::Object(bear)],
        Payment::tap(&[forest]),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HEALERS_HAWK).is_none());
    assert_eq!(s.object(bear).unwrap().damage, 0, "one-sided");
}

#[test]
fn flourishing_grapple_removes_abilities_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SAVANNAH_LIONS])
        .battlefield(P1, &[VANGUARD_SERAPH])
        .hand(P0, &[FLOURISHING_GRAPPLE])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let seraph = bf(&s, P1, &VANGUARD_SERAPH);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLOURISHING_GRAPPLE,
        vec![Target::Object(seraph), Target::Object(lions)],
        Payment::tap(&[forest]),
    ));
    // 2 damage doesn't kill the 3/3, but it lost flying.
    assert_eq!(s.object(seraph).unwrap().damage, 2);
    assert!(!s.has_keyword(seraph, Keyword::Flying));
}

// ----- Gardenize ----------------------------------------------------------

#[test]
fn gardenize_counts_deaths_and_adds_green_in_the_first_main_phase() {
    // "Whenever a creature you control dies, put a charge counter on this
    // enchantment. At the beginning of your first main phase, add {G} for
    // each charge counter on this enchantment."
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[GARDENIZE, BEAR_CUB, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BURST_LIGHTNING, BURST_LIGHTNING])
        .build();
    let gardenize = bf(&s, P0, &GARDENIZE);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let mountain = bf(&s, P0, &MOUNTAIN);
    // An opponent's creature dying doesn't count.
    let t = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(theirs)],
        Payment::tap(&[mountain]),
    ));
    assert!(t.stack.is_empty());
    assert_eq!(t.object(gardenize).unwrap().counter(&charge), 0);
    // Mine does.
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(mine)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.object(gardenize).unwrap().counter(&charge), 1);

    // Next turn's first main phase: {G} per counter.
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[GARDENIZE])
        .counters(P0, &GARDENIZE, charge.clone(), 3)
        .library(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.turn.step, Step::PrecombatMain);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
    // Not in the second main phase.
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[GARDENIZE])
        .counters(P0, &GARDENIZE, charge, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}

// ----- Greenhouse Propagator ----------------------------------------------

#[test]
fn greenhouse_propagator_gains_life_for_other_creatures_and_taps_for_green() {
    // "Whenever another creature you control enters, you gain 1 life.
    // {T}: Add {G}."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[GREENHOUSE_PROPAGATOR, LLANOWAR_ELVES])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GREENHOUSE_PROPAGATOR,
        vec![],
        Payment::tap(&forests[..3]),
    ));
    assert!(s.stack.is_empty(), "not for itself");
    let propagator = bf(&s, P0, &GREENHOUSE_PROPAGATOR);
    assert_eq!(
        (s.power(propagator), s.toughness(propagator)),
        (Some(2), Some(3))
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LLANOWAR_ELVES,
        vec![],
        Payment::tap(&forests[3..]),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);

    let mana = Scenario::new()
        .battlefield(P0, &[GREENHOUSE_PROPAGATOR])
        .build();
    let propagator = bf(&mana, P0, &GREENHOUSE_PROPAGATOR);
    let mana = activate_ok(&mana, propagator, 1, vec![], Payment::default());
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Green), 1);
}

// ----- Heartwood Crafter --------------------------------------------------

#[test]
fn heartwood_crafter_mana_cant_cast_from_hand_but_can_cast_soul_tether() {
    let s = Scenario::new()
        .battlefield(P0, &[HEARTWOOD_CRAFTER_SOUL_TETHER, FOREST, FOREST])
        .prepared(P0, &HEARTWOOD_CRAFTER_SOUL_TETHER)
        .hand(P0, &[BEAR_CUB])
        .build();
    let crafter = s
        .find_on_battlefield(P0, &HEARTWOOD_CRAFTER_SOUL_TETHER)
        .unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], {
            let mut p = Payment::tap(&[crafter, forests[0]]);
            p.mana_sources[0].ability = 1;
            p
        })
        .is_err(),
        "the {{C}} can't pay for a spell from hand"
    );
    // Its mana ability is its second ability.
    let mut payment = Payment::tap(&[crafter, forests[0], forests[1]]);
    payment.mana_sources[0].ability = 1;
    let s = cast_prepared(&s, P0, crafter, vec![], payment).unwrap();
    let s = resolve_top(&s);
    let heartwood = tokens_named(&s, "Heartwood Token");
    assert_eq!(heartwood.len(), 1);
    let token = s.characteristics(heartwood[0].id).unwrap();
    assert!(token.has_type(CardType::Artifact) && !token.is_creature());
    assert_eq!(token.colors, vec![Color::Red, Color::Green]);
    assert_eq!(token.subtypes, vec!["Heartwood".to_string()]);
    let s = activate_for_mana(
        &s,
        P0,
        heartwood[0].id,
        0,
        Payment::default(),
        ManaType::Red,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

#[test]
fn heartwood_crafter_mana_can_pay_other_costs_such_as_ward() {
    // "This mana can't be spent to cast spells from your hand": anything
    // else, such as a ward cost paid while ward resolves, may use it.
    let s = Scenario::new()
        .battlefield(P0, &[HEARTWOOD_CRAFTER_SOUL_TETHER, MOUNTAIN, FOREST])
        .battlefield(P1, &[WRECKING_GECKO])
        .hand(P0, &[BURST_LIGHTNING])
        .build();
    let crafter = s
        .find_on_battlefield(P0, &HEARTWOOD_CRAFTER_SOUL_TETHER)
        .unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let gecko = s.find_on_battlefield(P1, &WRECKING_GECKO).unwrap();
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(gecko)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 2, "Burst Lightning and ward");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    let mut payment = Payment::tap(&[crafter, forest]);
    payment.mana_sources[0].ability = 1;
    let s = apply(
        &s,
        GameAction::PayCost {
            player: P0,
            payment: Some(payment),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(
        s.stack.len(),
        1,
        "ward paid; Burst Lightning isn't countered"
    );
}

// ----- Hexhaven Invigorator -----------------------------------------------

#[test]
fn hexhaven_invigorator_fetches_lands_equal_to_the_damage_dealt_to_it() {
    // "Vigilance. Whenever this creature is dealt damage, you may search
    // your library for up to that many land cards, put them onto the
    // battlefield tapped, then shuffle."
    let s = Scenario::new()
        .battlefield(P0, &[HEXHAVEN_INVIGORATOR, MOUNTAIN])
        .hand(P0, &[BURST_LIGHTNING])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND, PLAINS])
        .build();
    let invigorator = bf(&s, P0, &HEXHAVEN_INVIGORATOR);
    assert!(s.has_keyword(invigorator, Keyword::Vigilance));
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(invigorator)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.stack.len(), 1, "the damage trigger");
    let s = resolve_top(&s);
    // "You may": declining finds nothing.
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 4);
    let s = option(&s, P0, 1);
    let EffectChoice::ChooseCards {
        max, candidates, ..
    } = pending_choice(&s)
    else {
        panic!("expected a search");
    };
    assert_eq!(*max, 2, "up to 2 (the damage dealt)");
    assert_eq!(candidates.len(), 3, "the three lands");
    let three = candidates.clone();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: three,
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let forest = library_card(&s, P0, &FOREST);
    let island = library_card(&s, P0, &ISLAND);
    let s = choose(&s, P0, vec![forest, island]);
    let forest = bf(&s, P0, &FOREST);
    let island = bf(&s, P0, &ISLAND);
    assert!(s.object(forest).unwrap().tapped && s.object(island).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Hungering Puppetbeast ----------------------------------------------

#[test]
fn hungering_puppetbeast_makes_a_heartwood_and_eats_artifacts() {
    // "When this creature enters, create a Heartwood token. {1}, Sacrifice
    // another artifact: Put a +1/+1 counter on this creature. It gains your
    // choice of trample, hexproof, or haste until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[HUNGERING_PUPPETBEAST])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNGERING_PUPPETBEAST,
        vec![],
        Payment::tap(&forests[..5]),
    ));
    let beast = bf(&s, P0, &HUNGERING_PUPPETBEAST);
    assert!(
        s.characteristics(beast)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    let s = resolve_top(&s);
    let heartwood = tokens_named(&s, "Heartwood Token");
    assert_eq!(heartwood.len(), 1);
    let heartwood = heartwood[0].id;
    let hw = s.characteristics(heartwood).unwrap();
    assert!(hw.has_type(CardType::Artifact));
    assert_eq!(hw.colors, vec![Color::Red, Color::Green]);
    // "{T}: Add {R} or {G}."
    let red = activate_for_mana(&s, P0, heartwood, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);

    // Can't sacrifice itself.
    let itself = Payment {
        additional: vec![AdditionalCost::Sacrifice(beast)],
        ..Payment::tap(&forests[5..])
    };
    assert!(activate(&s, P0, beast, 1, vec![], itself).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(heartwood)],
        ..Payment::tap(&forests[5..])
    };
    let s = resolve_top(&activate_ok(&s, beast, 1, vec![], pay));
    assert!(tokens_named(&s, "Heartwood Token").is_empty());
    assert_eq!(counters(&s, beast), 1);
    assert!(matches!(
        pending_choice(&s),
        EffectChoice::ChoiceOf { options } if options.len() == 3
    ));
    for (i, k) in [Keyword::Trample, Keyword::Hexproof, Keyword::Haste]
        .into_iter()
        .enumerate()
    {
        let t = option(&s, P0, i);
        assert!(t.has_keyword(beast, k));
        assert_eq!(t.power(beast), Some(6));
    }
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 3
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Hunter's Axe -------------------------------------------------------

#[test]
fn hunters_axe_pumps_and_gives_a_choice_of_keyword_on_attack() {
    // "Equipped creature gets +2/+0 and has 'Whenever this creature
    // attacks, it gains your choice of trample or deathtouch until end of
    // turn.' Equip {2}"
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HUNTERS_AXE, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1, "the granted attack trigger");
    let s = resolve_top(&s);
    let trample = option(&s, P0, 0);
    assert!(trample.has_keyword(bear, Keyword::Trample));
    assert!(!trample.has_keyword(bear, Keyword::Deathtouch));
    let deathtouch = option(&s, P0, 1);
    assert!(deathtouch.has_keyword(bear, Keyword::Deathtouch));
    assert!(!deathtouch.has_keyword(bear, Keyword::Trample));

    // Equip {2}.
    let s = Scenario::new()
        .battlefield(P0, &[HUNTERS_AXE, SAVANNAH_LIONS, FOREST, FOREST])
        .build();
    let axe = bf(&s, P0, &HUNTERS_AXE);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let forests = all(&s, P0, &FOREST);
    assert!(
        activate(
            &s,
            P0,
            axe,
            0,
            vec![Target::Object(lions)],
            Payment::tap(&forests[..1])
        )
        .is_err()
    );
    let s = resolve_top(&activate_ok(
        &s,
        axe,
        0,
        vec![Target::Object(lions)],
        Payment::tap(&forests),
    ));
    assert_eq!(s.power(lions), Some(4));
}

// ----- Inspired Tethermage ------------------------------------------------

#[test]
fn inspired_tethermage_grows_when_loyalty_counters_go_on_and_empowers_jace() {
    // "Whenever you put one or more loyalty counters on a planeswalker, put
    // a +1/+1 counter on this creature. {6}: Empower Jace 2."
    let s = Scenario::new()
        .battlefield(P0, &[INSPIRED_TETHERMAGE, GARRUK_CURSE_BREAKER])
        .battlefield(P0, &[FOREST; 6])
        .build();
    let mage = bf(&s, P0, &INSPIRED_TETHERMAGE);
    let garruk = bf(&s, P0, &GARRUK_CURSE_BREAKER);
    let forests = all(&s, P0, &FOREST);
    assert_eq!((s.power(mage), s.toughness(mage)), (Some(3), Some(2)));

    // A + loyalty ability puts loyalty counters on.
    let plus = activate_ok(&s, garruk, 1, vec![], Payment::default());
    assert_eq!(loyalty(&plus, garruk), 7);
    assert_eq!(plus.stack.len(), 2, "Garruk's ability and the trigger");
    let plus = resolve_top(&plus);
    assert_eq!(counters(&plus, mage), 1);
    // A − ability doesn't.
    let minus = activate_ok(&s, garruk, 2, vec![], Payment::default());
    assert_eq!(minus.stack.len(), 1);

    // Empower Jace 2: the new token enters with no loyalty (no trigger),
    // then two counters are put on it (one trigger).
    let s = activate_ok(&s, mage, 1, vec![], Payment::tap(&forests));
    let s = resolve_top(&s);
    assert_eq!(loyalty(&s, jace(&s)), 2);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, mage), 1);
}

#[test]
fn inspired_tethermage_counts_only_counters_you_put() {
    // "Whenever *you* put ... on a planeswalker" (rule 122.6a): an opponent
    // proliferating your planeswalker doesn't trigger it; you proliferating
    // theirs does.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[INSPIRED_TETHERMAGE, GARRUK_CURSE_BREAKER])
        .battlefield(P1, &[GARRUK_CURSE_BREAKER])
        .hand(P1, &[STEADY_PROGRESS])
        .library(P1, &[FOREST])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let mine = bf(&s, P0, &GARRUK_CURSE_BREAKER);
    let s = resolve_top(&cast(
        &s,
        P1,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P1, vec![Target::Object(mine)]);
    assert_eq!(loyalty(&s, mine), 6);
    assert!(s.stack.is_empty(), "the opponent put the counter");

    let s = Scenario::new()
        .battlefield(P0, &[INSPIRED_TETHERMAGE])
        .battlefield(P1, &[GARRUK_CURSE_BREAKER])
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let theirs = bf(&s, P1, &GARRUK_CURSE_BREAKER);
    let mage = bf(&s, P0, &INSPIRED_TETHERMAGE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    assert_eq!(
        s.stack.len(),
        1,
        "you put a loyalty counter on a planeswalker"
    );
    let s = resolve_top(&s);
    assert_eq!(counters(&s, mage), 1);
}

// ----- Omnipresence -------------------------------------------------------

#[test]
fn omnipresence_casts_spells_up_to_the_creature_count_for_free() {
    // "You may cast spells with mana value less than or equal to the
    // number of creatures you control from your hand without paying their
    // mana costs."
    let s = Scenario::new()
        .battlefield(P0, &[OMNIPRESENCE, BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[GIANT_GROWTH, BEAR_CUB, FIRE_ELEMENTAL, FOREST])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    // Mana value 1 and 2: free.
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        free(),
    ));
    assert_eq!(s2.power(bear), Some(5));
    let s3 = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], free()));
    assert_eq!(all(&s3, P0, &BEAR_CUB).len(), 2);
    // Mana value 5 with two creatures: not free.
    assert!(try_cast(&s, P0, &FIRE_ELEMENTAL, vec![], free()).is_err());
}

// ----- Puppet Crafting ----------------------------------------------------

#[test]
fn puppet_crafting_animates_an_artifact_and_returns_from_the_graveyard() {
    // "Enchant artifact or non-Aura enchantment. Enchanted permanent is a
    // Construct creature with base power and toughness 5/5 in addition to
    // its other types. {4}{G}: Return this card from your graveyard to your
    // hand."
    let s = Scenario::new()
        .battlefield(P0, &[HUNTERS_AXE, GARDENIZE, BEAR_CUB, FOREST, FOREST])
        .hand(P0, &[PUPPET_CRAFTING])
        .build();
    let axe = bf(&s, P0, &HUNTERS_AXE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let forests = all(&s, P0, &FOREST);
    // Not a creature.
    assert!(
        try_cast(
            &s,
            P0,
            &PUPPET_CRAFTING,
            vec![Target::Object(bear)],
            Payment::tap(&forests)
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUPPET_CRAFTING,
        vec![Target::Object(axe)],
        Payment::tap(&forests),
    ));
    let chars = s.characteristics(axe).unwrap();
    assert!(chars.has_type(CardType::Creature) && chars.has_type(CardType::Artifact));
    assert!(chars.subtypes.contains(&"Construct".to_string()));
    assert!(chars.subtypes.contains(&"Equipment".to_string()));
    assert_eq!((s.power(axe), s.toughness(axe)), (Some(5), Some(5)));

    // A non-Aura enchantment is fine too.
    let s = Scenario::new()
        .battlefield(P0, &[GARDENIZE, FOREST, FOREST])
        .hand(P0, &[PUPPET_CRAFTING])
        .build();
    let gardenize = bf(&s, P0, &GARDENIZE);
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUPPET_CRAFTING,
        vec![Target::Object(gardenize)],
        Payment::tap(&forests),
    ));
    assert_eq!(s.power(gardenize), Some(5));

    // From the graveyard for {4}{G}.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .graveyard(P0, &[PUPPET_CRAFTING])
        .build();
    let forests = all(&s, P0, &FOREST);
    let card = s.find_in_graveyard(P0, &PUPPET_CRAFTING).unwrap();
    assert!(activate(&s, P0, card, 2, vec![], Payment::tap(&forests[..4])).is_err());
    let s = resolve_top(&activate_ok(&s, card, 2, vec![], Payment::tap(&forests)));
    assert!(s.find_in_hand(P0, &PUPPET_CRAFTING).is_some());
}

#[test]
fn puppet_crafting_cant_enchant_an_aura() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST])
        .attached(P0, &PUPPET_CRAFTING, P0, &BEAR_CUB)
        .hand(P0, &[PUPPET_CRAFTING])
        .build();
    let aura = bf(&s, P0, &PUPPET_CRAFTING);
    let forests = all(&s, P0, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &PUPPET_CRAFTING,
            vec![Target::Object(aura)],
            Payment::tap(&forests)
        )
        .is_err()
    );
}

// ----- Restore with Empathy -----------------------------------------------

#[test]
fn restore_with_empathy_returns_a_permanent_card_and_gains_four() {
    // "Return target permanent card from your graveyard to your hand. You
    // gain 4 life."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .graveyard(P0, &[BEAR_CUB, GIANT_GROWTH])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[RESTORE_WITH_EMPATHY])
        .build();
    let forests = all(&s, P0, &FOREST);
    let growth = s.find_in_graveyard(P0, &GIANT_GROWTH).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    for bad in [growth, lions] {
        assert!(
            try_cast(
                &s,
                P0,
                &RESTORE_WITH_EMPATHY,
                vec![Target::Object(bad)],
                Payment::tap(&forests)
            )
            .is_err()
        );
    }
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESTORE_WITH_EMPATHY,
        vec![Target::Object(bear)],
        Payment::tap(&forests),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 24);
}

// ----- Simulacrum Shaper --------------------------------------------------

#[test]
fn simulacrum_shaper_may_fetch_a_basic_and_draws_when_it_dies() {
    // "When this creature enters, you may search your library for a basic
    // land card, put that card onto the battlefield tapped, then shuffle.
    // When this creature dies, draw a card."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[SIMULACRUM_SHAPER, BURST_LIGHTNING])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let forests = all(&s, P0, &FOREST);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIMULACRUM_SHAPER,
        vec![],
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &ISLAND).is_none());
    let s = option(&s, P0, 1);
    let island = library_card(&s, P0, &ISLAND);
    let s = choose(&s, P0, vec![island]);
    let island = bf(&s, P0, &ISLAND);
    assert!(s.object(island).unwrap().tapped);

    let shaper = bf(&s, P0, &SIMULACRUM_SHAPER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(shaper)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

// ----- Something Worth Saving ---------------------------------------------

#[test]
fn something_worth_saving_mills_four_and_keeps_a_permanent() {
    // "Mill four cards. You may put a permanent card from among them into
    // your hand. You gain 1 life."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[SOMETHING_WORTH_SAVING])
        .library(P0, &[GIANT_GROWTH, BEAR_CUB, OPT, FOREST, FIRE_ELEMENTAL])
        .build();
    let forests = all(&s, P0, &FOREST);
    let old_lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOMETHING_WORTH_SAVING,
        vec![],
        Payment::tap(&forests),
    ));
    let EffectChoice::ChooseCards {
        candidates, max, ..
    } = pending_choice(&s)
    else {
        panic!("expected a choice among the milled cards");
    };
    assert_eq!(*max, 1);
    // Bear Cub and Forest: permanents among the four milled, not the Lions
    // already there nor the instants.
    assert_eq!(candidates.len(), 2);
    assert!(!candidates.contains(&old_lions));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).life, 21);
    assert!(none.find_in_hand(P0, &BEAR_CUB).is_none());
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Sureshot Sower -----------------------------------------------------

#[test]
fn sureshot_sower_has_reach_and_can_be_discarded_to_kill_a_flier() {
    // "Reach. {3}{G}, Discard this card: Destroy target creature with
    // flying."
    let s = Scenario::new().battlefield(P0, &[SURESHOT_SOWER]).build();
    let sower = bf(&s, P0, &SURESHOT_SOWER);
    assert!(s.has_keyword(sower, Keyword::Reach));
    assert_eq!((s.power(sower), s.toughness(sower)), (Some(3), Some(1)));

    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P1, &[HEALERS_HAWK, BEAR_CUB])
        .hand(P0, &[SURESHOT_SOWER])
        .build();
    let forests = all(&s, P0, &FOREST);
    let card = s.find_in_hand(P0, &SURESHOT_SOWER).unwrap();
    let hawk = bf(&s, P1, &HEALERS_HAWK);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        activate(
            &s,
            P0,
            card,
            1,
            vec![Target::Object(bear)],
            Payment::tap(&forests)
        )
        .is_err(),
        "no flying"
    );
    let s = activate_ok(
        &s,
        card,
        1,
        vec![Target::Object(hawk)],
        Payment::tap(&forests),
    );
    assert!(s.find_in_graveyard(P0, &SURESHOT_SOWER).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HEALERS_HAWK).is_none());
}

// ----- Tethermage's Advantage ---------------------------------------------

#[test]
fn tethermages_advantage_pumps_gives_reach_and_untaps() {
    // "Target creature gets +2/+2 and gains reach until end of turn. Untap
    // it."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[TETHERMAGES_ADVANTAGE])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TETHERMAGES_ADVANTAGE,
        vec![Target::Object(bear)],
        Payment::tap(&[forest]),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Reach));
    assert!(!s.object(bear).unwrap().tapped);
}

// ----- Verdant Kraken -----------------------------------------------------

#[test]
fn verdant_kraken_makes_a_forest_tentacle_in_each_upkeep() {
    // "At the beginning of each player's upkeep, you create a 3/3 green
    // Forest Tentacle land creature token."
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[VERDANT_KRAKEN])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let kraken = bf(&s, P0, &VERDANT_KRAKEN);
    assert_eq!(s.power(kraken), Some(6));
    // The opponent's upkeep: the token is still P0's.
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    let tentacles = tokens_named(&s, "Forest Tentacle Token");
    assert_eq!(tentacles.len(), 1);
    let tentacle = tentacles[0].id;
    assert_eq!(tentacles[0].controller, P0);
    let chars = s.characteristics(tentacle).unwrap();
    assert!(chars.has_type(CardType::Land) && chars.has_type(CardType::Creature));
    assert!(chars.subtypes.contains(&"Forest".to_string()));
    assert_eq!(chars.colors, vec![Color::Green]);
    assert_eq!(
        (s.power(tentacle), s.toughness(tentacle)),
        (Some(3), Some(3))
    );
    // Rule 305.6: a Forest taps for {G} (once it isn't summoning sick).
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, "Forest Tentacle Token").len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = activate_ok(&s, tentacle, 0, vec![], Payment::default());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

// ----- Vinelasher Adept ---------------------------------------------------

#[test]
fn vinelasher_adept_puts_three_counters_on_a_creature() {
    // "Reach. When this creature enters, put three +1/+1 counters on target
    // creature."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[VINELASHER_ADEPT])
        .build();
    let forests = all(&s, P0, &FOREST);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VINELASHER_ADEPT,
        vec![],
        Payment::tap(&forests),
    ));
    let adept = bf(&s, P0, &VINELASHER_ADEPT);
    assert!(s.has_keyword(adept, Keyword::Reach));
    assert_eq!((s.power(adept), s.toughness(adept)), (Some(2), Some(4)));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(counters(&s, bear), 3);
    assert_eq!(s.power(bear), Some(5));
}

#[test]
fn vinelasher_adept_basic_landcycles() {
    // "Basic landcycling {2}".
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[VINELASHER_ADEPT])
        .library(P0, &[BEAR_CUB, HUNTERS_AXE, ISLAND])
        .build();
    let forests = all(&s, P0, &FOREST);
    let card = s.find_in_hand(P0, &VINELASHER_ADEPT).unwrap();
    let s = activate_ok(&s, card, 2, vec![], Payment::tap(&forests));
    assert!(s.find_in_graveyard(P0, &VINELASHER_ADEPT).is_some());
    let s = resolve_top(&s);
    let EffectChoice::ChooseCards { candidates, .. } = pending_choice(&s) else {
        panic!("expected a search");
    };
    assert_eq!(candidates.len(), 1, "only the basic land");
    let island = candidates[0];
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Wrecking Gecko -----------------------------------------------------

#[test]
fn wrecking_gecko_has_ward_and_pumps() {
    // "Ward {2}. {6}{G}{G}: This creature gets +4/+4 and gains trample
    // until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[WRECKING_GECKO])
        .battlefield(P0, &[FOREST; 8])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BURST_LIGHTNING])
        .build();
    let gecko = bf(&s, P0, &WRECKING_GECKO);
    let forests = all(&s, P0, &FOREST);
    assert!(
        s.characteristics(gecko)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    let pumped = resolve_top(&activate_ok(&s, gecko, 1, vec![], Payment::tap(&forests)));
    assert_eq!(pumped.power(gecko), Some(9));
    assert!(pumped.has_keyword(gecko, Keyword::Trample));

    // An opponent targeting it triggers ward.
    let mut theirs = s.clone();
    theirs.priority = Some(P1);
    let mountain = bf(&theirs, P1, &MOUNTAIN);
    let theirs = cast(
        &theirs,
        P1,
        &BURST_LIGHTNING,
        vec![Target::Object(gecko)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(theirs.stack.len(), 2, "Burst Lightning and ward");
}

// ----- Edgar, Moonlit Sovereign -------------------------------------------

#[test]
fn edgar_grows_at_end_step_only_if_no_spell_was_cast() {
    // "Flash. At the beginning of your end step, if you didn't cast a spell
    // this turn, put two +1/+1 counters on Edgar."
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[EDGAR_MOONLIT_SOVEREIGN, FOREST])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let edgar = bf(&s, P0, &EDGAR_MOONLIT_SOVEREIGN);
    assert!(s.has_keyword(edgar, Keyword::Flash));
    let at_end = |s: &GameState| s.turn.step == Step::End && s.priority.is_some();
    let quiet = advance_until(&s, at_end);
    assert_eq!(quiet.stack.len(), 1);
    let quiet = resolve_top(&quiet);
    assert_eq!(counters(&quiet, edgar), 2);

    let forest = bf(&s, P0, &FOREST);
    let cast_one = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(edgar)],
        Payment::tap(&[forest]),
    ));
    let cast_one = advance_until(&cast_one, at_end);
    assert!(cast_one.stack.is_empty());
}

#[test]
fn edgar_ignores_spells_the_opponent_cast() {
    // "if *you* didn't cast a spell this turn": an opponent's spell
    // doesn't stop the counters.
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[EDGAR_MOONLIT_SOVEREIGN])
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .hand(P1, &[GIANT_GROWTH])
        .build();
    let edgar = bf(&s, P0, &EDGAR_MOONLIT_SOVEREIGN);
    let bear = bf(&s, P1, &BEAR_CUB);
    let forest = bf(&s, P1, &FOREST);
    let mut theirs = s.clone();
    theirs.priority = Some(P1);
    let theirs = resolve_top(&cast(
        &theirs,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::tap(&[forest]),
    ));
    let at_end = |s: &GameState| s.turn.step == Step::End && s.priority.is_some();
    let theirs = advance_until(&theirs, at_end);
    assert_eq!(theirs.stack.len(), 1, "Edgar's trigger");
    let theirs = resolve_top(&theirs);
    assert_eq!(counters(&theirs, edgar), 2);
}

#[test]
fn edgar_pumps_each_creature_with_a_counter() {
    // "{4}{G}: Put a +1/+1 counter on each creature you control with a
    // +1/+1 counter on it."
    let s = Scenario::new()
        .battlefield(P0, &[EDGAR_MOONLIT_SOVEREIGN, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[FOREST; 5])
        .battlefield(P1, &[FIRE_ELEMENTAL])
        .counters(P0, &BEAR_CUB, P1P1, 1)
        .counters(P1, &FIRE_ELEMENTAL, P1P1, 1)
        .build();
    let edgar = bf(&s, P0, &EDGAR_MOONLIT_SOVEREIGN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let elemental = bf(&s, P1, &FIRE_ELEMENTAL);
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&activate_ok(&s, edgar, 2, vec![], Payment::tap(&forests)));
    assert_eq!(counters(&s, bear), 2);
    assert_eq!(counters(&s, lions), 0);
    assert_eq!(counters(&s, edgar), 0);
    assert_eq!(counters(&s, elemental), 1);
}

// ----- Fblthp, Knows the Way ----------------------------------------------

#[test]
fn fblthp_power_is_domain() {
    // "Domain — Fblthp's power is equal to the number of basic land types
    // among lands you control."
    let s = Scenario::new()
        .battlefield(P0, &[FBLTHP_KNOWS_THE_WAY, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let fblthp = bf(&s, P0, &FBLTHP_KNOWS_THE_WAY);
    assert_eq!((s.power(fblthp), s.toughness(fblthp)), (Some(2), Some(2)));
}

#[test]
fn fblthp_fetches_up_to_x_basics_with_different_names() {
    // "When Fblthp enters, search your library for up to X basic land
    // cards with different names, reveal them, put them into your hand,
    // then shuffle."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[FBLTHP_KNOWS_THE_WAY])
        .library(P0, &[FOREST, FOREST, ISLAND, SWAMP, BEAR_CUB])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FBLTHP_KNOWS_THE_WAY,
        vec![],
        2,
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    let EffectChoice::ChooseCards {
        max, candidates, ..
    } = pending_choice(&s)
    else {
        panic!("expected a search");
    };
    assert_eq!(*max, 2, "X = 2");
    assert_eq!(candidates.len(), 4);
    let lib: Vec<ObjectId> = s.player(P0).library.clone();
    let name = |id: &ObjectId| s.object(*id).unwrap().card.name.clone();
    let two_forests: Vec<ObjectId> = lib
        .iter()
        .copied()
        .filter(|id| name(id) == "Forest")
        .collect();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: two_forests.clone(),
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "same name twice"
    );
    let island = library_card(&s, P0, &ISLAND);
    let s = choose(&s, P0, vec![two_forests[0], island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

// ----- Garruk, Curse Breaker ----------------------------------------------

#[test]
fn garruk_draws_when_a_big_creature_enters() {
    // "Whenever a creature you control with power 4 or greater enters, draw
    // a card."
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_CURSE_BREAKER])
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[MAGNIGOTH_SENTRY, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .build();
    let forests = all(&s, P0, &FOREST);
    let small = resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    assert!(small.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGNIGOTH_SENTRY,
        vec![],
        Payment::tap(&forests[2..]),
    ));
    assert_eq!(s.stack.len(), 1);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn garruk_plus_two_untaps_two_lands_and_minus_three_makes_a_beast() {
    // "+2: Untap up to two target lands. −3: Create a 4/4 green Beast
    // creature token with trample."
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_CURSE_BREAKER])
        .battlefield_tapped(P0, &[FOREST, FOREST, FOREST])
        .build();
    let garruk = bf(&s, P0, &GARRUK_CURSE_BREAKER);
    let forests = all(&s, P0, &FOREST);
    let plus = activate_ok(
        &s,
        garruk,
        1,
        vec![Target::Object(forests[0]), Target::Object(forests[1])],
        Payment::default(),
    );
    assert_eq!(loyalty(&plus, garruk), 7);
    let plus = resolve_top(&plus);
    assert!(!plus.object(forests[0]).unwrap().tapped);
    assert!(!plus.object(forests[1]).unwrap().tapped);
    assert!(plus.object(forests[2]).unwrap().tapped);

    let minus = resolve_top(&activate_ok(&s, garruk, 2, vec![], Payment::default()));
    assert_eq!(loyalty(&minus, garruk), 2);
    let beasts = tokens_named(&minus, "Beast Token");
    assert_eq!(beasts.len(), 1);
    assert!(minus.has_keyword(beasts[0].id, Keyword::Trample));
}

#[test]
fn garruk_minus_four_pumps_attackers_until_your_next_turn() {
    // "−4: Until your next turn, whenever one or more creatures attack one
    // of your opponents, those creatures get +2/+2 and gain trample until
    // end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_CURSE_BREAKER, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[FIRE_ELEMENTAL])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let garruk = bf(&s, P0, &GARRUK_CURSE_BREAKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let elemental = bf(&s, P1, &FIRE_ELEMENTAL);
    let s = resolve_top(&activate_ok(&s, garruk, 3, vec![], Payment::default()));
    assert_eq!(loyalty(&s, garruk), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // The bear attacks the opponent; the lions stay home.
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1, "one trigger for the attacked player");
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(s.power(lions), Some(2));
    // Until end of turn only.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.power(bear), Some(2));
    // The opponent's attack on P0 isn't an attack on one of P0's opponents.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[elemental], P0);
    assert!(s.stack.is_empty());
    // It ends as P0's next turn begins.
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert!(s.delayed_triggers.is_empty());
}

// ----- Ghalta the Unstoppable ---------------------------------------------

#[test]
fn ghalta_costs_less_by_the_greatest_power_and_gives_trample() {
    // "This spell costs {X} less to cast, where X is the greatest power
    // among creatures you control. Trample. Other creatures you control
    // have trample."
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_ELEMENTAL, BEAR_CUB])
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[GHALTA_THE_UNSTOPPABLE])
        .build();
    let forests = all(&s, P0, &FOREST);
    // {8}{G} less {5}: four mana.
    assert!(
        try_cast(
            &s,
            P0,
            &GHALTA_THE_UNSTOPPABLE,
            vec![],
            Payment::tap(&forests[..3])
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHALTA_THE_UNSTOPPABLE,
        vec![],
        Payment::tap(&forests),
    ));
    let ghalta = bf(&s, P0, &GHALTA_THE_UNSTOPPABLE);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(ghalta, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(s.power(ghalta), Some(8));
}

// ----- Jiang Yanggu, Never Alone ------------------------------------------

#[test]
fn jiang_yanggu_creates_mowu_and_untaps_tokens_at_end_step() {
    // "When Jiang Yanggu enters, create Mowu, a legendary 3/3 green Dog
    // creature token. At the beginning of your end step, untap all tokens
    // you control."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[JIANG_YANGGU_NEVER_ALONE])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JIANG_YANGGU_NEVER_ALONE,
        vec![],
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    let mowu = tokens_named(&s, "Mowu");
    assert_eq!(mowu.len(), 1);
    let mowu = mowu[0].id;
    let chars = s.characteristics(mowu).unwrap();
    assert!(chars.is_legendary());
    assert_eq!(chars.subtypes, vec!["Dog".to_string()]);
    assert_eq!(chars.colors, vec![Color::Green]);
    assert_eq!((s.power(mowu), s.toughness(mowu)), (Some(3), Some(3)));

    // At the end step, tapped tokens untap (and the forests don't).
    let mut s = s;
    s.objects.get_mut(&mowu).unwrap().tapped = true;
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(!s.object(mowu).unwrap().tapped);
    assert!(s.object(forests[0]).unwrap().tapped);
}

// ----- Loot, the Nexus ----------------------------------------------------

#[test]
fn loot_adds_mana_of_a_chosen_color_per_different_power() {
    // "{T}: Choose a color. Add one mana of that color for each different
    // power among creatures you control."
    let s = Scenario::new()
        .battlefield(
            P0,
            &[LOOT_THE_NEXUS, BEAR_CUB, SAVANNAH_LIONS, FIRE_ELEMENTAL],
        )
        .battlefield(P1, &[HIGHBORN_VAMPIRE])
        .build();
    let loot = bf(&s, P0, &LOOT_THE_NEXUS);
    assert_eq!((s.power(loot), s.toughness(loot)), (Some(2), Some(1)));
    // Powers 2, 2, 2 and 5: two different ones.
    assert!(
        activate(&s, P0, loot, 0, vec![], Payment::default()).is_err(),
        "a color is chosen"
    );
    let s = activate_for_mana(&s, P0, loot, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
    assert!(s.stack.is_empty(), "a mana ability");
}

// ----- Marwyn, the Preserver ----------------------------------------------

#[test]
fn marwyn_gives_lands_hexproof_and_regrows_lands() {
    // "Lands you control have hexproof. {2}: Return target land card from
    // your graveyard to your hand."
    let s = Scenario::new()
        .battlefield(P0, &[MARWYN_THE_PRESERVER, FOREST, FOREST])
        .graveyard(P0, &[ISLAND, BEAR_CUB])
        .build();
    let marwyn = bf(&s, P0, &MARWYN_THE_PRESERVER);
    let forests = all(&s, P0, &FOREST);
    assert!(s.has_keyword(forests[0], Keyword::Hexproof));
    assert!(!s.has_keyword(marwyn, Keyword::Hexproof));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            marwyn,
            1,
            vec![Target::Object(bear)],
            Payment::tap(&forests)
        )
        .is_err()
    );
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let s = resolve_top(&activate_ok(
        &s,
        marwyn,
        1,
        vec![Target::Object(island)],
        Payment::tap(&forests),
    ));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Pia, Aether Ascetic ------------------------------------------------

#[test]
fn pia_may_discard_to_tutor_an_enchantment() {
    // "When Pia enters, you may discard a card. If you do, search your
    // library for an enchantment card, reveal it, put it into your hand,
    // then shuffle."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[PIA_AETHER_ASCETIC, BEAR_CUB])
        .library(P0, &[FOREST, GARDENIZE, HUNTERS_AXE])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIA_AETHER_ASCETIC,
        vec![],
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        pending_choice(&s),
        EffectChoice::Discard { optional: true, .. }
    ));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.pending.is_none());
    assert!(declined.find_in_hand(P0, &BEAR_CUB).is_some());
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let EffectChoice::ChooseCards { candidates, .. } = pending_choice(&s) else {
        panic!("expected a search");
    };
    assert_eq!(candidates.len(), 1, "only the enchantment");
    let gardenize = candidates[0];
    let s = choose(&s, P0, vec![gardenize]);
    assert!(s.find_in_hand(P0, &GARDENIZE).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Ruric Thar, Magecrusher --------------------------------------------

#[test]
fn ruric_thar_cant_be_countered() {
    // "This spell can't be countered."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 7])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[RURIC_THAR_MAGECRUSHER])
        .hand(P1, &[CANCEL])
        .build();
    let forests = all(&s, P0, &FOREST);
    let islands = all(&s, P1, &ISLAND);
    let s = cast(
        &s,
        P0,
        &RURIC_THAR_MAGECRUSHER,
        vec![],
        Payment::tap(&forests),
    );
    let spell = s.stack[0].source_object();
    let s = act_pass(&s);
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &RURIC_THAR_MAGECRUSHER).is_some());
}

fn act_pass(s: &GameState) -> GameState {
    apply(s, GameAction::pass(s.priority.unwrap()), &ApplyFlags::NONE).unwrap()
}

#[test]
fn ruric_thar_has_hexproof_until_it_deals_combat_damage() {
    // "Reach, vigilance, trample. Ruric Thar has hexproof as long as they
    // haven't dealt combat damage yet."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RURIC_THAR_MAGECRUSHER])
        .build();
    let ruric = bf(&s, P0, &RURIC_THAR_MAGECRUSHER);
    for k in [
        Keyword::Reach,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Hexproof,
    ] {
        assert!(s.has_keyword(ruric, k), "{k:?}");
    }
    let s = attack(&s, P0, &[ruric], P1);
    assert!(!s.object(ruric).unwrap().tapped, "vigilance");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 13);
    assert!(!s.has_keyword(ruric, Keyword::Hexproof));
}

// ----- Titanbones, Towering Heart -----------------------------------------

#[test]
fn titanbones_grows_on_life_gain() {
    // "Reach. Whenever you gain life, put two +1/+1 counters on Titanbones."
    let s = Scenario::new()
        .battlefield(P0, &[TITANBONES_TOWERING_HEART, FOREST, FOREST, FOREST])
        .hand(P0, &[RESTORE_WITH_EMPATHY])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let titan = bf(&s, P0, &TITANBONES_TOWERING_HEART);
    assert!(s.has_keyword(titan, Keyword::Reach));
    assert_eq!((s.power(titan), s.toughness(titan)), (Some(4), Some(3)));
    let forests = all(&s, P0, &FOREST);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESTORE_WITH_EMPATHY,
        vec![Target::Object(bear)],
        Payment::tap(&forests),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, titan), 2);
}

#[test]
fn titanbones_gains_three_life_when_discarded() {
    // "When you discard this card, you gain 3 life."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[PIA_AETHER_ASCETIC, TITANBONES_TOWERING_HEART])
        .library(P0, &[FOREST])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIA_AETHER_ASCETIC,
        vec![],
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    let titan = s.find_in_hand(P0, &TITANBONES_TOWERING_HEART).unwrap();
    let s = choose(&s, P0, vec![titan]);
    // The search finds no enchantment; then the discard trigger.
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1, "the discard trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn titanbones_dying_isnt_discarding() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TITANBONES_TOWERING_HEART])
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[BURST_LIGHTNING])
        .build();
    let titan = bf(&s, P0, &TITANBONES_TOWERING_HEART);
    let mountains = all(&s, P1, &MOUNTAIN);
    // Kicked, it deals 4: Titanbones dies, but wasn't discarded.
    let s = resolve_top(&cast(
        &s,
        P1,
        &BURST_LIGHTNING,
        vec![Target::Object(titan)],
        kicked(&mountains),
    ));
    assert!(
        s.find_in_graveyard(P0, &TITANBONES_TOWERING_HEART)
            .is_some()
    );
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

// ----- Way of the Paradox -------------------------------------------------

#[test]
fn way_of_the_paradox_empowers_jace_five_and_rewards_loyalty_abilities() {
    // "When Way of the Paradox enters, empower Jace 5. Whenever you
    // activate a loyalty ability, you gain 1 life. You may play an
    // additional land this turn."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[WAY_OF_THE_PARADOX, FOREST, FOREST])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAY_OF_THE_PARADOX,
        vec![],
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    let jace = jace(&s);
    assert_eq!(loyalty(&s, jace), 5);

    let s = play_land(&s, P0, &FOREST);
    // No second land yet.
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, card).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Jace's −3 is a loyalty ability.
    let s = activate_ok(&s, jace, 1, vec![], Payment::default());
    assert_eq!(s.stack.len(), 2, "Jace's ability and the trigger above it");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(&s);
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(all(&s, P0, &FOREST).len(), 5);
}

#[test]
fn way_of_the_paradox_empowers_an_existing_jace() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[WAY_OF_THE_PARADOX, ARCANE_AMPHISBAENA])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCANE_AMPHISBAENA,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    let s = resolve_top(&s);
    let first = jace(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAY_OF_THE_PARADOX,
        vec![],
        Payment::tap(&forests[2..5]),
    ));
    let s = resolve_top(&s);
    assert_eq!(jace(&s), first, "no second token");
    assert_eq!(loyalty(&s, first), 7);
}

#[test]
fn way_of_the_paradox_ignores_other_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[WAY_OF_THE_PARADOX, EDGAR_MOONLIT_SOVEREIGN])
        .battlefield(P0, &[FOREST; 5])
        .build();
    let edgar = bf(&s, P0, &EDGAR_MOONLIT_SOVEREIGN);
    let forests = all(&s, P0, &FOREST);
    let s = activate_ok(&s, edgar, 2, vec![], Payment::tap(&forests));
    assert_eq!(s.stack.len(), 1);
}

// ----- Way of the Wildspeaker ---------------------------------------------

#[test]
fn way_of_the_wildspeaker_empowers_jace_seven_and_grants_a_beast_ability() {
    // "When Way of the Wildspeaker enters, empower Jace 7. Planeswalkers you
    // control have '[−4]: Create a 4/4 green Beast creature token with
    // trample.'"
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[WAY_OF_THE_WILDSPEAKER])
        .build();
    let forests = all(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAY_OF_THE_WILDSPEAKER,
        vec![],
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    let jace = jace(&s);
    assert_eq!(loyalty(&s, jace), 7);
    // Jace's own abilities are 0 and 1; the granted one comes after.
    let s = resolve_top(&activate_ok(&s, jace, 2, vec![], Payment::default()));
    assert_eq!(loyalty(&s, jace), 3);
    let beasts = tokens_named(&s, "Beast Token");
    assert_eq!(beasts.len(), 1);
    assert!(s.has_keyword(beasts[0].id, Keyword::Trample));
}

// ----- Yoshimaru, Scrappy Stray -------------------------------------------

#[test]
fn yoshimaru_makes_another_creature_fight() {
    // "When Yoshimaru enters, another target creature you control fights up
    // to one target creature an opponent controls."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FIRE_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[YOSHIMARU_SCRAPPY_STRAY])
        .build();
    let forests = all(&s, P0, &FOREST);
    let elemental = bf(&s, P0, &FIRE_ELEMENTAL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &YOSHIMARU_SCRAPPY_STRAY,
        vec![],
        Payment::tap(&forests),
    ));
    let yoshi = bf(&s, P0, &YOSHIMARU_SCRAPPY_STRAY);
    assert_eq!((s.power(yoshi), s.toughness(yoshi)), (Some(1), Some(1)));
    // Not Yoshimaru itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(yoshi), Target::Object(bear)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Up to one: none is fine.
    let alone = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elemental)]));
    assert_eq!(alone.object(elemental).unwrap().damage, 0);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(elemental), Target::Object(bear)],
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.object(elemental).unwrap().damage, 2);
}

#[test]
fn yoshimaru_counters_a_nonlegendary_creature() {
    // "{6}: Put a +1/+1 counter on target nonlegendary creature."
    let s = Scenario::new()
        .battlefield(P0, &[YOSHIMARU_SCRAPPY_STRAY, BEAR_CUB])
        .battlefield(P0, &[FOREST; 6])
        .build();
    let yoshi = bf(&s, P0, &YOSHIMARU_SCRAPPY_STRAY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let forests = all(&s, P0, &FOREST);
    assert!(
        activate(
            &s,
            P0,
            yoshi,
            1,
            vec![Target::Object(yoshi)],
            Payment::tap(&forests)
        )
        .is_err()
    );
    let s = resolve_top(&activate_ok(
        &s,
        yoshi,
        1,
        vec![Target::Object(bear)],
        Payment::tap(&forests),
    ));
    assert_eq!(counters(&s, bear), 1);
}
