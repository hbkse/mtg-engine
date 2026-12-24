//! Behaviour tests for the white Reality Fracture (FRA) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Passes (declining attacks and blocks) until `step` with priority.
fn to_step(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| s.turn.step == step && s.priority.is_some())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// The Jace planeswalker tokens `p` controls.
fn jaces(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    tokens_named(s, p, "Jace Token")
}

/// Resolves the whole stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The cards a pending surveil is looking at.
fn surveil_looked(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { looked },
            ..
        }) => looked.clone(),
        other => panic!("expected a surveil, got {other:?}"),
    }
}

/// Activates Ajani Resolute's "0: You gain 1 life." and resolves it and
/// the triggers it causes.
fn ajani_gains_one(s: &GameState) -> GameState {
    let ajani = s.find_on_battlefield(P0, &AJANI_RESOLUTE).unwrap();
    resolve_all(&activate(s, P0, ajani, 1, vec![], Payment::from_pool()).unwrap())
}

#[test]
fn academic_ascent_pumps_and_empowers_jace() {
    // "Target creature gets +2/+2 and gains flying until end of turn.
    // Empower Jace 2."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ACADEMIC_ASCENT, ACADEMIC_ASCENT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACADEMIC_ASCENT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Flying));
    // Rule 701.71a: no Jace yet, so a blue Jace token with 0 loyalty is
    // created first, then gets two loyalty counters.
    let jace = jaces(&s, P0);
    assert_eq!(jace.len(), 1);
    let c = s.characteristics(jace[0]).unwrap();
    assert!(c.has_type(CardType::Planeswalker));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(c.subtypes, vec!["Jace".to_string()]);
    assert_eq!(loyalty(&s, jace[0]), 2);
    // A second empower adds to the Jace already there.
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACADEMIC_ASCENT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(jaces(&s, P0), jace, "no second token");
    assert_eq!(loyalty(&s, jace[0]), 4);
    // The token's "[−3]: Draw a card."
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&activate(&s, P0, jace[0], 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(loyalty(&s, jace[0]), 1);
}

#[test]
fn jace_token_surveils_for_minus_one() {
    // The Jace token's "[−1]: Surveil 1."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ACADEMIC_ASCENT])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACADEMIC_ASCENT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let jace = jaces(&s, P0)[0];
    let s = resolve_top(&activate(&s, P0, jace, 0, vec![], Payment::from_pool()).unwrap());
    let looked = surveil_looked(&s);
    let s = choose(&s, P0, looked);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(loyalty(&s, jace), 1);
}

#[test]
fn blossom_blessed_angel_enters_prepared_and_its_seed_suture_copy_unprepares_it() {
    let s = Scenario::new()
        .hand(P0, &[BLOSSOM_BLESSED_ANGEL_SEED_SUTURE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOSSOM_BLESSED_ANGEL_SEED_SUTURE,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s
        .find_on_battlefield(P0, &BLOSSOM_BLESSED_ANGEL_SEED_SUTURE)
        .unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    // Rule 723.3c: the copy in exile has only the prepare spell's
    // characteristics.
    let copy = prepared_copy(&s, angel);
    let chars = s.characteristics(copy).unwrap();
    assert_eq!(chars.name, "Seed Suture");
    assert!(chars.has_type(CardType::Sorcery) && !chars.is_creature());
    assert_eq!(chars.mana_cost.unwrap().to_string(), "{G/W}");

    let s = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    let s = cast_prepared(
        &s,
        P0,
        angel,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )
    .unwrap();
    // Rules 723.3c / 601.2i: casting it unprepares the Angel.
    assert!(!is_prepared(&s, angel));
    assert!(s.exile.is_empty(), "the copy is on the stack now");
    let s = resolve_top(&s);
    assert_eq!(s.power(angel), Some(3), "a +1/+1 counter");
    assert_eq!(s.player(P0).life, 21);
    // Rule 707.10a: the copy ceases to exist as it leaves the stack.
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.exile.is_empty());
}

#[test]
fn campus_crier_empowers_jace_from_the_graveyard() {
    // "{1}, Exile this card from your graveyard: Empower Jace 2."
    let s = Scenario::new()
        .battlefield(P0, &[CAMPUS_CRIER])
        .graveyard(P0, &[CAMPUS_CRIER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let on_bf = s.find_on_battlefield(P0, &CAMPUS_CRIER).unwrap();
    assert_eq!((s.power(on_bf), s.toughness(on_bf)), (Some(3), Some(1)));
    assert!(
        activate(&s, P0, on_bf, 0, vec![], Payment::from_pool()).is_err(),
        "only from the graveyard"
    );
    let crier = s.find_in_graveyard(P0, &CAMPUS_CRIER).unwrap();
    let s = resolve_top(&activate(&s, P0, crier, 0, vec![], Payment::from_pool()).unwrap());
    exiled(&s, &CAMPUS_CRIER);
    let jace = jaces(&s, P0);
    assert_eq!(jace.len(), 1);
    assert_eq!(loyalty(&s, jace[0]), 2);
}

#[test]
fn enlightened_confidant_surveils_and_keeps_a_cheap_card_after_lifegain() {
    // "Lifelink. At the beginning of your end step, if you gained life this
    // turn, surveil 1. If you put a card with mana value less than or equal
    // to the amount of life you gained this turn into your graveyard this
    // way, put that card into your hand."
    let s = Scenario::new()
        .battlefield(P0, &[ENLIGHTENED_CONFIDANT, AJANI_RESOLUTE])
        .library(P0, &[SAVANNAH_LIONS, BEAR_CUB, FOREST])
        .build();
    let confidant = s.find_on_battlefield(P0, &ENLIGHTENED_CONFIDANT).unwrap();
    assert!(s.has_keyword(confidant, Keyword::Lifelink));

    // No life gained: nothing at the end step.
    let quiet = to_step(&s, Step::End);
    assert!(quiet.stack.is_empty());

    // Gained 1 life: the Savannah Lions (mana value 1) comes back.
    let s = ajani_gains_one(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = to_step(&s, Step::End);
    let s = resolve_top(&s);
    let looked = surveil_looked(&s);
    let s = choose(&s, P0, looked);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_none());

    // A Bear Cub (mana value 2) stays in the graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[ENLIGHTENED_CONFIDANT, AJANI_RESOLUTE])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = to_step(&ajani_gains_one(&s), Step::End);
    let s = resolve_top(&s);
    let looked = surveil_looked(&s);
    let s = choose(&s, P0, looked);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

#[test]
fn fateshaper_aspirant_returns_a_legendary_card() {
    // "When this creature enters, choose one — • Return target legendary
    // card from your graveyard to your hand."
    let s = Scenario::new()
        .hand(P0, &[FATESHAPER_ASPIRANT])
        .graveyard(P0, &[THALIA_THE_SURVIVOR, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let thalia = s.find_in_graveyard(P0, &THALIA_THE_SURVIVOR).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FATESHAPER_ASPIRANT,
        vec![],
        Payment::from_pool(),
    ));
    let aspirant = s.find_on_battlefield(P0, &FATESHAPER_ASPIRANT).unwrap();
    assert_eq!(
        (s.power(aspirant), s.toughness(aspirant)),
        (Some(3), Some(4))
    );
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 0);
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
        "not legendary"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(thalia)]));
    assert!(s.find_in_hand(P0, &THALIA_THE_SURVIVOR).is_some());
}

#[test]
fn fateshaper_aspirant_protects_a_creature() {
    // "• Put a +1/+1 counter on target creature. It gains vigilance and
    // indestructible until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FATESHAPER_ASPIRANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FATESHAPER_ASPIRANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn flickering_hound_blinks_another_creature_on_creature_casts() {
    // "Whenever you cast a creature spell, exile up to one other target
    // creature you control, then return that card to the battlefield under
    // its owner's control."
    let s = Scenario::new()
        .battlefield(P0, &[FLICKERING_HOUND, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let hound = s.find_on_battlefield(P0, &FLICKERING_HOUND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [hound, angel] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "\"other\" creature \"you control\""
        );
    }
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let new_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(new_bear, bear, "a new object (rule 400.7)");
    assert_eq!(plus_counters(&s, new_bear), 0);
    // "Up to one": no target at all is fine.
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let s = resolve_all(&choose_targets(&s, P0, vec![]));
    assert_eq!(s.find_on_battlefield(P0, &BEAR_CUB), Some(new_bear));
}

#[test]
fn generous_revival_reanimates_with_a_counter_and_has_flashback() {
    // "Return target creature card with mana value 3 or less from your
    // graveyard to the battlefield with an additional +1/+1 counter on it.
    // Flashback {4}{W}"
    let s = Scenario::new()
        .hand(P0, &[GENEROUS_REVIVAL])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 8)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GENEROUS_REVIVAL,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GENEROUS_REVIVAL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(s.power(bear), Some(3));
    let revival = s.find_in_graveyard(P0, &GENEROUS_REVIVAL).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast_from(
        &s,
        P0,
        revival,
        vec![Target::Object(lions)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .expect("flashback for {4}{W}");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    exiled(&s, &GENEROUS_REVIVAL);
}

#[test]
fn germinate_recruits_makes_a_cadet_per_life_gained() {
    // "Create X 2/2 colorless Wizard Soldier creature tokens named Cadet,
    // where X is the amount of life you gained this turn."
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_RESOLUTE])
        .hand(P0, &[GERMINATE_RECRUITS, GERMINATE_RECRUITS])
        .mana(P0, ManaType::White, 6)
        .build();
    let none = resolve_top(&cast(
        &s,
        P0,
        &GERMINATE_RECRUITS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        tokens_named(&none, P0, "Cadet").is_empty(),
        "no life gained"
    );
    let s = ajani_gains_one(&none);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GERMINATE_RECRUITS,
        vec![],
        Payment::from_pool(),
    ));
    let cadets = tokens_named(&s, P0, "Cadet");
    assert_eq!(cadets.len(), 1);
    let c = s.characteristics(cadets[0]).unwrap();
    assert!(c.colors.is_empty());
    assert_eq!(
        c.subtypes,
        vec!["Wizard".to_string(), "Soldier".to_string()]
    );
    assert_eq!(
        (s.power(cadets[0]), s.toughness(cadets[0])),
        (Some(2), Some(2))
    );
}

#[test]
fn graft_surgeon_enters_with_a_counter_and_passes_its_counters_on() {
    // "This creature enters with a +1/+1 counter on it. When this creature
    // dies, put its counters on up to one target creature you control."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GRAFT_SURGEON, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRAFT_SURGEON, vec![], Payment::from_pool()));
    let surgeon = s.find_on_battlefield(P0, &GRAFT_SURGEON).unwrap();
    assert_eq!(plus_counters(&s, surgeon), 1);
    assert_eq!(s.power(surgeon), Some(3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(surgeon)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRAFT_SURGEON).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
}

#[test]
fn guiding_hydra_enters_with_x_and_shares_counters_at_combat() {
    // "This creature enters with X +1/+1 counters on it. At the beginning
    // of combat on your turn, you may remove a +1/+1 counter from this
    // creature. If you do, put a +1/+1 counter on each other creature you
    // control."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GUIDING_HYDRA])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GUIDING_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let hydra = s.find_on_battlefield(P0, &GUIDING_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 3);
    assert_eq!((s.power(hydra), s.toughness(hydra)), (Some(4), Some(3)));
    let s = resolve_top(&to_step(&s, Step::BeginningOfCombat));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    let declined = option(&s, P0, 0);
    assert_eq!(plus_counters(&declined, hydra), 3);
    assert_eq!(plus_counters(&declined, bear), 0);
    let s = option(&s, P0, 1);
    assert_eq!(plus_counters(&s, hydra), 2);
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 0, "only yours");
}

/// Guiding Hydra: once it has left the battlefield it has no counter to
/// remove, whatever it had there (608.2d).
#[test]
fn guiding_hydra_gone_in_response_removes_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GUIDING_HYDRA])
        .counters(P0, &GUIDING_HYDRA, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hydra = s.find_on_battlefield(P0, &GUIDING_HYDRA).unwrap();
    let mut s = to_step(&s, Step::BeginningOfCombat);
    assert_eq!(s.stack.len(), 1);
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    );
    let s = resolve_top(&bolt);
    assert!(s.find_in_graveyard(P0, &GUIDING_HYDRA).is_some());
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(plus_counters(&s, bear), 0);
}

#[test]
fn hexhaven_battalion_makes_cadets_and_empowers_jace() {
    // "Create three 2/2 colorless Wizard Soldier creature tokens named
    // Cadet. Empower Jace 2."
    let s = Scenario::new()
        .hand(P0, &[HEXHAVEN_BATTALION])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEXHAVEN_BATTALION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Cadet").len(), 3);
    assert_eq!(loyalty(&s, jaces(&s, P0)[0]), 2);
}

#[test]
fn hexhaven_battalion_basic_landcycles() {
    // "Basic landcycling {2}" (rule 702.29e: a supertype and a card type).
    let s = Scenario::new()
        .hand(P0, &[HEXHAVEN_BATTALION])
        .library(P0, &[BEAR_CUB, PLAINS, GLEAMING_BARRIER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let battalion = s.find_in_hand(P0, &HEXHAVEN_BATTALION).unwrap();
    let s = resolve_top(&activate(&s, P0, battalion, 1, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &HEXHAVEN_BATTALION).is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "only the basic land");
    let s = choose(&s, P0, candidates.clone());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

#[test]
fn kindred_judgment_destroys_all_creatures_not_of_the_chosen_type() {
    // "Choose a creature type. Destroy all creatures that aren't of the
    // chosen type."
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[ARCHWAY_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[KINDRED_JUDGMENT])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KINDRED_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CreatureType,
            ..
        })
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Forest".into()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a creature type"
    );
    let s = name(&s, P0, "Angel");
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &ARCHWAY_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn loyal_tutor_puts_a_planeswalker_on_top() {
    // "Search your library for a planeswalker card, reveal it, then shuffle
    // and put that card on top."
    let s = Scenario::new()
        .hand(P0, &[LOYAL_TUTOR])
        .library(P0, &[BEAR_CUB, FOREST, AJANI_RESOLUTE, PLAINS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LOYAL_TUTOR, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "only the planeswalker");
    let s = choose(&s, P0, candidates.clone());
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&AJANI_RESOLUTE)
    );
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn memory_trap_exiles_until_it_leaves() {
    // "When this enchantment enters, exile target nonland permanent an
    // opponent controls until this enchantment leaves the battlefield."
    let s = Scenario::new()
        .battlefield(P0, &[RESCUE_GIRL_FIRST_RESPONDER])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[MEMORY_TRAP])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let girl = s
        .find_on_battlefield(P0, &RESCUE_GIRL_FIRST_RESPONDER)
        .unwrap();
    let s = resolve_top(&cast(&s, P0, &MEMORY_TRAP, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "nonland"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);
    let trap = s.find_on_battlefield(P0, &MEMORY_TRAP).unwrap();
    let s = resolve_all(
        &activate(
            &s,
            P0,
            girl,
            1,
            vec![Target::Object(trap)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &MEMORY_TRAP).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn predictive_preparations_counters_one_or_two_creatures() {
    // "Put a +1/+1 counter on each of one or two target creatures.
    // Flashback {3}{W}"
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[PREDICTIVE_PREPARATIONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PREDICTIVE_PREPARATIONS,
            vec![Target::Object(bear), Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "two different creatures"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREDICTIVE_PREPARATIONS,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((plus_counters(&s, bear), plus_counters(&s, lions)), (1, 1));
    let card = s.find_in_graveyard(P0, &PREDICTIVE_PREPARATIONS).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bear)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .expect("flashback for {3}{W}, one target");
    let s = resolve_top(&s);
    assert_eq!((plus_counters(&s, bear), plus_counters(&s, lions)), (2, 1));
    exiled(&s, &PREDICTIVE_PREPARATIONS);
}

#[test]
fn prophesied_end_draws_for_a_non_attacker() {
    // "Destroy target creature. If it wasn't attacking, its controller
    // draws a card."
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P1, 3)
        .hand(P0, &[PROPHESIED_END])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROPHESIED_END,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn prophesied_end_on_an_attacker_draws_nothing() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P1, 3)
        .hand(P0, &[PROPHESIED_END])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROPHESIED_END,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 0);
}

#[test]
fn refute_destiny_exiles_a_green_or_blue_creature_and_surveils() {
    // "Exile target creature or planeswalker that's green or blue. Surveil 1."
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[REFUTE_DESTINY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REFUTE_DESTINY,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "white"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &REFUTE_DESTINY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let looked = surveil_looked(&s);
    let s = choose(&s, P0, looked);
    exiled(&s, &BEAR_CUB);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn repurposed_enforcer_empowers_by_creature_count() {
    // "Whenever this creature attacks, empower Jace X, where X is the number
    // of creatures you control."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[REPURPOSED_ENFORCER, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let enforcer = s.find_on_battlefield(P0, &REPURPOSED_ENFORCER).unwrap();
    assert_eq!(
        (s.power(enforcer), s.toughness(enforcer)),
        (Some(3), Some(2))
    );
    let s = resolve_top(&attack(&s, P0, &[enforcer], P1));
    assert_eq!(loyalty(&s, jaces(&s, P0)[0]), 3);
}

#[test]
fn return_to_the_light_realms_returns_nonland_permanent_cards() {
    // "Return all nonland permanent cards from your graveyard to the
    // battlefield."
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, AJANI_RESOLUTE, FOREST, LIGHTNING_BOLT])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[RETURN_TO_THE_LIGHT_REALMS])
        .mana(P0, ManaType::White, 9)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETURN_TO_THE_LIGHT_REALMS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &AJANI_RESOLUTE).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
        "yours only"
    );
}

#[test]
fn shatterwing_pegasus_pumps_the_team() {
    // "Flying. {4}{W}: Creatures you control get +1/+1 until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[SHATTERWING_PEGASUS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let pegasus = s.find_on_battlefield(P0, &SHATTERWING_PEGASUS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(pegasus, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, pegasus, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(pegasus), s.toughness(pegasus)), (Some(3), Some(4)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn surgical_precision_destroys_a_big_creature_or_draws() {
    // "Choose one — • Destroy target creature with toughness 4 or greater.
    // You gain 1 life. • You draw a card and gain 2 life."
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[SURGICAL_PRECISION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &SURGICAL_PRECISION).unwrap();
    let cast_mode_0 = |t: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(t)])
                .mode(0)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_mode_0(bear).is_err(), "toughness 2");
    let destroyed = resolve_top(&cast_mode_0(angel).unwrap());
    assert!(destroyed.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(destroyed.player(P0).life, 21);
    let drawn = resolve_top(&cast_mode(
        &s,
        P0,
        &SURGICAL_PRECISION,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(drawn.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(drawn.player(P0).life, 22);
}

#[test]
fn unflinching_hortimancer_grows_on_lifegain_and_has_ward() {
    // "Ward {1}. Whenever you gain life, put a +1/+1 counter on this
    // creature."
    let s = Scenario::new()
        .battlefield(P0, &[UNFLINCHING_HORTIMANCER, AJANI_RESOLUTE])
        .build();
    let horti = s.find_on_battlefield(P0, &UNFLINCHING_HORTIMANCER).unwrap();
    let s = ajani_gains_one(&s);
    assert_eq!(plus_counters(&s, horti), 1);

    // Ward: an opponent's spell targeting it triggers ward.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[UNFLINCHING_HORTIMANCER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let horti = s.find_on_battlefield(P0, &UNFLINCHING_HORTIMANCER).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(horti)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the ward trigger");
    // P1 can't pay {1}: the Bolt is countered.
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    assert!(s.stack.is_empty());
    assert!(
        s.find_on_battlefield(P0, &UNFLINCHING_HORTIMANCER)
            .is_some()
    );
}

#[test]
fn your_fate_ends_here_destroys_mana_value_three_or_more_and_surveils() {
    // "Destroy target creature or planeswalker with mana value 3 or
    // greater. Surveil 1."
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[YOUR_FATE_ENDS_HERE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &YOUR_FATE_ENDS_HERE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 2"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &YOUR_FATE_ENDS_HERE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).library.len(), 1, "kept on top");
}

#[test]
fn ajani_resolute_gains_loyalty_from_lifegain() {
    // "Whenever you gain life, put a loyalty counter on Ajani. 0: You gain
    // 1 life."
    let s = Scenario::new().battlefield(P0, &[AJANI_RESOLUTE]).build();
    let ajani = s.find_on_battlefield(P0, &AJANI_RESOLUTE).unwrap();
    assert_eq!(loyalty(&s, ajani), 2);
    let s = ajani_gains_one(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(loyalty(&s, ajani), 3);
}

#[test]
fn ajani_resolute_makes_a_pridemate() {
    // "−4: Create a 2/2 white Cat Soldier creature token named Ajani's
    // Pridemate with "Whenever you gain life, put a +1/+1 counter on this
    // token.""
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_RESOLUTE])
        .counters(P0, &AJANI_RESOLUTE, CounterKind::Loyalty, 5)
        .hand(P0, &[SURGICAL_PRECISION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let ajani = s.find_on_battlefield(P0, &AJANI_RESOLUTE).unwrap();
    let before = loyalty(&s, ajani);
    let s = resolve_top(&activate(&s, P0, ajani, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(loyalty(&s, ajani), before - 4);
    let cats = tokens_named(&s, P0, "Ajani's Pridemate");
    assert_eq!(cats.len(), 1);
    let c = s.characteristics(cats[0]).unwrap();
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!(c.subtypes, vec!["Cat".to_string(), "Soldier".to_string()]);
    assert_eq!((s.power(cats[0]), s.toughness(cats[0])), (Some(2), Some(2)));
    // Gaining life makes the token grow.
    let s = resolve_all(&cast_mode(
        &s,
        P0,
        &SURGICAL_PRECISION,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(plus_counters(&s, cats[0]), 1);
}

#[test]
fn ajani_resolute_ultimate_emblem() {
    // "−10: You get an emblem with "Creatures you control get +2/+2.""
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_RESOLUTE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &AJANI_RESOLUTE, CounterKind::Loyalty, 10)
        .build();
    let ajani = s.find_on_battlefield(P0, &AJANI_RESOLUTE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&activate(&s, P0, ajani, 3, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn danitha_draws_once_for_equipment_or_a_spell_targeting_your_creature() {
    // "First strike. Whenever you cast an Equipment spell or a spell that
    // targets a creature you control, draw a card. This ability triggers
    // only once each turn."
    let s = Scenario::new()
        .battlefield(P0, &[DANITHA_SWORD_OF_HOPE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH, SWIFTFOOT_BOOTS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let danitha = s.find_on_battlefield(P0, &DANITHA_SWORD_OF_HOPE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(danitha, Keyword::FirstStrike));
    let hand = s.player(P0).hand.len();
    // Targeting an opponent's creature: no draw.
    let theirs = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    assert_eq!(theirs.stack.len(), 1, "no trigger");
    // Targeting your own: draw.
    let s = resolve_all(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 1);
    // Only once each turn.
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "already triggered this turn");

    // An Equipment spell.
    let s = Scenario::new()
        .battlefield(P0, &[DANITHA_SWORD_OF_HOPE])
        .hand(P0, &[SWIFTFOOT_BOOTS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P0, &SWIFTFOOT_BOOTS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn ghalta_costs_less_and_lets_walls_attack_by_toughness() {
    // "This spell costs {X} less to cast, where X is the greatest toughness
    // among creatures you control. Creatures you control can attack as
    // though they didn't have defender. Each creature you control with
    // toughness greater than its power assigns combat damage equal to its
    // toughness rather than its power."
    let s = Scenario::new()
        .battlefield(P0, &[GLEAMING_BARRIER])
        .hand(P0, &[GHALTA_THE_IMMOVABLE])
        .mana(P0, ManaType::White, 4)
        .build();
    assert!(
        try_cast(&s, P0, &GHALTA_THE_IMMOVABLE, vec![], Payment::from_pool()).is_err(),
        "{{8}}{{W}} minus 4 is five mana"
    );
    let s = Scenario::new()
        .battlefield(P0, &[GLEAMING_BARRIER])
        .hand(P0, &[GHALTA_THE_IMMOVABLE])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHALTA_THE_IMMOVABLE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GHALTA_THE_IMMOVABLE).is_some());

    // Without Ghalta a Wall can't attack.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GLEAMING_BARRIER])
        .build();
    let wall = s.find_on_battlefield(P0, &GLEAMING_BARRIER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: wall,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "defender"
    );
    // With Ghalta it attacks, dealing damage equal to its toughness.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GLEAMING_BARRIER, GHALTA_THE_IMMOVABLE, BEAR_CUB])
        .build();
    let wall = s.find_on_battlefield(P0, &GLEAMING_BARRIER).unwrap();
    let ghalta = s.find_on_battlefield(P0, &GHALTA_THE_IMMOVABLE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[wall, ghalta, bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // 4 (wall) + 7 (Ghalta) + 2 (bear: toughness isn't greater than power).
    assert_eq!(s.player(P1).life, 20 - 4 - 7 - 2);
}

#[test]
fn gideons_memorial_pumps_tokens_and_makes_planeswalker_mana() {
    // "Creature tokens you control get +1/+0 and have vigilance. {T}: Add
    // one mana of any color. Spend this mana only to cast a planeswalker
    // spell."
    let soldier = CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[GIDEONS_MEMORIAL, BEAR_CUB])
        .permanent(P0, soldier.clone())
        .permanent(P1, soldier)
        .hand(P0, &[SAVANNAH_LIONS, AJANI_RESOLUTE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let memorial = s.find_on_battlefield(P0, &GIDEONS_MEMORIAL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mine = tokens_named(&s, P0, "Soldier Token")[0];
    let theirs = tokens_named(&s, P1, "Soldier Token")[0];
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(1)));
    assert!(s.has_keyword(mine, Keyword::Vigilance));
    assert_eq!(s.power(bear), Some(2), "not a token");
    assert!(!s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(s.power(theirs), Some(1), "yours only");
    let s = activate_for_mana(&s, P0, memorial, 2, Payment::default(), ManaType::White).unwrap();
    assert!(
        try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err(),
        "only a planeswalker spell"
    );
    let s = resolve_top(&cast(&s, P0, &AJANI_RESOLUTE, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &AJANI_RESOLUTE).is_some());
}

#[test]
fn gideons_memorial_discards_to_hit_an_attacker() {
    // "{1}{W}, Discard this card: It deals 4 damage to target attacking or
    // blocking creature."
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[GIDEONS_MEMORIAL])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let memorial = s.find_in_hand(P0, &GIDEONS_MEMORIAL).unwrap();
    let s = attack(&s, P1, &[angel], P0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(
        activate(
            &s,
            P0,
            memorial,
            3,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not in combat"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            memorial,
            3,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &GIDEONS_MEMORIAL).is_some());
}

#[test]
fn koth_gains_life_on_landfall_and_counters_on_plains() {
    // "Landfall — Whenever a land you control enters, you gain 1 life.
    // Whenever a Plains you control enters, put a +1/+1 counter on target
    // creature."
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_OF_THE_HOMESTEAD])
        .hand(P0, &[PLAINS, FOREST])
        .build();
    let koth = s.find_on_battlefield(P0, &KOTH_OF_THE_HOMESTEAD).unwrap();
    assert_eq!((s.power(koth), s.toughness(koth)), (Some(2), Some(3)));
    let forest = resolve_all(&play_land(&s, P0, &FOREST));
    assert_eq!(forest.player(P0).life, 21);
    assert_eq!(plus_counters(&forest, koth), 0);
    let s = play_land(&s, P0, &PLAINS);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(koth)]));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(plus_counters(&s, koth), 1);
}

#[test]
fn liliana_the_faultless_gains_life_and_grants_hexproof() {
    // "Whenever another creature or planeswalker you control enters, you
    // gain 1 life. {1}, {T}, Discard a card: Another target creature or
    // planeswalker you control gains hexproof until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_FAULTLESS, SAVANNAH_LIONS])
        .hand(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let liliana = s.find_on_battlefield(P0, &LILIANA_THE_FAULTLESS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pay_discard = || Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            liliana,
            1,
            vec![Target::Object(liliana)],
            pay_discard()
        )
        .is_err(),
        "another"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            liliana,
            1,
            vec![Target::Object(lions)],
            pay_discard(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(lions, Keyword::Hexproof));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.object(liliana).unwrap().tapped);
}

#[test]
fn liliana_the_faultless_ignores_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LILIANA_THE_FAULTLESS])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn lyra_archangel_of_dawn_grows_angels_on_lifegain() {
    // "Flying. Whenever you gain life, put a +1/+1 counter on each Angel
    // you control."
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LYRA_ARCHANGEL_OF_DAWN,
                SERRA_ANGEL,
                BEAR_CUB,
                AJANI_RESOLUTE,
            ],
        )
        .battlefield(P1, &[ARCHWAY_ANGEL])
        .build();
    let lyra = s.find_on_battlefield(P0, &LYRA_ARCHANGEL_OF_DAWN).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &ARCHWAY_ANGEL).unwrap();
    assert!(s.has_keyword(lyra, Keyword::Flying));
    let s = ajani_gains_one(&s);
    assert_eq!(plus_counters(&s, lyra), 1);
    assert_eq!(plus_counters(&s, angel), 1);
    assert_eq!(plus_counters(&s, bear), 0);
    assert_eq!(plus_counters(&s, theirs), 0);
}

#[test]
fn rescue_girl_bounces_another_permanent_on_your_turn() {
    // "Flying. {T}: Return another target permanent you control to its
    // owner's hand. Activate only during your turn."
    let s = Scenario::new()
        .battlefield(P0, &[RESCUE_GIRL_FIRST_RESPONDER, BEAR_CUB])
        .build();
    let girl = s
        .find_on_battlefield(P0, &RESCUE_GIRL_FIRST_RESPONDER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(girl, Keyword::Flying));
    assert!(
        activate(
            &s,
            P0,
            girl,
            1,
            vec![Target::Object(girl)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            girl,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s2.find_in_hand(P0, &BEAR_CUB).is_some());
    // Not during an opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RESCUE_GIRL_FIRST_RESPONDER, BEAR_CUB])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let girl = s
        .find_on_battlefield(P0, &RESCUE_GIRL_FIRST_RESPONDER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            girl,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn saheeli_makes_a_thopter_once_each_turn_on_scry_or_surveil() {
    // "Flying. Whenever you scry or surveil, create a 1/1 colorless Thopter
    // artifact creature token with flying. This ability triggers only once
    // each turn."
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_CONSUL_OF_OVERSIGHT])
        .hand(P0, &[OPT, OPT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let saheeli = s
        .find_on_battlefield(P0, &SAHEELI_CONSUL_OF_OVERSIGHT)
        .unwrap();
    assert!(s.has_keyword(saheeli, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = resolve_all(&choose(&s, P0, vec![]));
    let thopters = tokens_named(&s, P0, "Thopter Token");
    assert_eq!(thopters.len(), 1);
    let c = s.characteristics(thopters[0]).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.colors.is_empty());
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = resolve_all(&choose(&s, P0, vec![]));
    assert_eq!(
        tokens_named(&s, P0, "Thopter Token").len(),
        1,
        "once each turn"
    );

    // Surveilling counts too.
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_CONSUL_OF_OVERSIGHT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[REFUTE_DESTINY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REFUTE_DESTINY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_all(&choose(&s, P0, vec![]));
    assert_eq!(tokens_named(&s, P0, "Thopter Token").len(), 1);
}

#[test]
fn teyo_protects_and_grows_a_creature_at_instant_speed() {
    // "Flash. When Teyo enters, target permanent you control gains hexproof
    // until end of turn. Put a +1/+1 counter on it if it's a creature. Put
    // a loyalty counter on it if it's a planeswalker."
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TEYO_LIGHTSHIELD_EXPERT])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEYO_LIGHTSHIELD_EXPERT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(loyalty(&s, bear), 0);
}

#[test]
fn teyo_adds_loyalty_to_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_RESOLUTE])
        .hand(P0, &[TEYO_LIGHTSHIELD_EXPERT])
        .mana(P0, ManaType::White, 2)
        .build();
    let ajani = s.find_on_battlefield(P0, &AJANI_RESOLUTE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEYO_LIGHTSHIELD_EXPERT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ajani)]));
    assert!(s.has_keyword(ajani, Keyword::Hexproof));
    assert_eq!(loyalty(&s, ajani), 3);
    assert_eq!(plus_counters(&s, ajani), 0);
}

#[test]
fn thalia_the_survivor_taxes_opponents_noncreature_spells() {
    // "Lifelink. Noncreature spells your opponents cast cost {1} more to
    // cast."
    let base = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THALIA_THE_SURVIVOR])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, SAVANNAH_LIONS]);
    let s = base.clone().build();
    let thalia = s.find_on_battlefield(P0, &THALIA_THE_SURVIVOR).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(thalia, Keyword::Lifelink));
    let poor = base.clone().mana(P1, ManaType::Red, 1).build();
    assert!(
        try_cast(
            &poor,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "{{R}} isn't enough"
    );
    let enough = base
        .clone()
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .build();
    assert!(
        try_cast(
            &enough,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_ok(),
        "{{R}} plus {{1}}"
    );
    let creature = base.mana(P1, ManaType::White, 1).build();
    assert!(
        try_cast(&creature, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_ok(),
        "creature spells aren't taxed"
    );
}

#[test]
fn tomik_lets_only_one_creature_attack_each_planeswalker() {
    // "Flying. Planeswalkers you control have "No more than one creature
    // can attack this planeswalker each combat.""
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[TOMIK_ORZHOV_LAWMAGE, AJANI_RESOLUTE])
        .build();
    let tomik = s.find_on_battlefield(P1, &TOMIK_ORZHOV_LAWMAGE).unwrap();
    let ajani = s.find_on_battlefield(P1, &AJANI_RESOLUTE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(tomik, Keyword::Flying));
    let declare = |targets: &[(ObjectId, AttackTarget)]| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                targets
                    .iter()
                    .map(|(a, t)| AttackDeclaration {
                        attacker: *a,
                        target: *t,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let pw = AttackTarget::Planeswalker(ajani);
    assert!(declare(&[(bear, pw), (lions, pw)]).is_err());
    assert!(declare(&[(bear, pw), (lions, AttackTarget::Player(P1))]).is_ok());
}

#[test]
fn tomik_gives_flying_to_a_creature_with_a_counter() {
    // "{T}: Target creature with a +1/+1 counter on it gains flying until
    // end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[TOMIK_ORZHOV_LAWMAGE, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let tomik = s.find_on_battlefield(P0, &TOMIK_ORZHOV_LAWMAGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            tomik,
            2,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tomik,
            2,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn way_of_the_healer_empowers_and_gives_planeswalkers_a_cadet_ability() {
    // "When Way of the Healer enters, empower Jace 5. Planeswalkers you
    // control have "[−2]: Create a 2/2 colorless Wizard Soldier creature
    // token named Cadet. Surveil 1.""
    let s = Scenario::new()
        .hand(P0, &[WAY_OF_THE_HEALER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &WAY_OF_THE_HEALER,
        vec![],
        Payment::from_pool(),
    ));
    let jace = jaces(&s, P0)[0];
    assert_eq!(loyalty(&s, jace), 5);
    // Jace's own two loyalty abilities, then the granted one.
    let s = resolve_top(&activate(&s, P0, jace, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(loyalty(&s, jace), 3);
    assert_eq!(tokens_named(&s, P0, "Cadet").len(), 1);
    let looked = surveil_looked(&s);
    let s = choose(&s, P0, looked);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn way_of_the_mentor_adds_loyalty_on_lifegain() {
    // "When Way of the Mentor enters, empower Jace 5. Whenever you gain
    // life, put a loyalty counter on each planeswalker you control."
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_RESOLUTE])
        .hand(P0, &[WAY_OF_THE_MENTOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let ajani = s.find_on_battlefield(P0, &AJANI_RESOLUTE).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &WAY_OF_THE_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    let jace = jaces(&s, P0)[0];
    assert_eq!(loyalty(&s, jace), 5);
    let s = ajani_gains_one(&s);
    assert_eq!(loyalty(&s, jace), 6);
    // Ajani: 2, +1 from its own trigger, +1 from Way of the Mentor.
    assert_eq!(loyalty(&s, ajani), 4);
}

#[test]
fn yoshimaru_adds_one_to_each_plus_one_counter_placement() {
    // "If one or more +1/+1 counters would be put on a creature you
    // control, that many plus one +1/+1 counters are put on it instead.
    // {6}: Put a +1/+1 counter on target legendary creature."
    let s = Scenario::new()
        .battlefield(P0, &[YOSHIMARU_BELOVED_COMPANION, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[PREDICTIVE_PREPARATIONS, GRAFT_SURGEON])
        .mana(P0, ManaType::White, 11)
        .build();
    let yoshi = s
        .find_on_battlefield(P0, &YOSHIMARU_BELOVED_COMPANION)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREDICTIVE_PREPARATIONS,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bear), 2);
    assert_eq!(plus_counters(&s, lions), 1, "only creatures you control");
    // "Enters with" counters too (rule 614.16).
    let s = resolve_top(&cast(&s, P0, &GRAFT_SURGEON, vec![], Payment::from_pool()));
    let surgeon = s.find_on_battlefield(P0, &GRAFT_SURGEON).unwrap();
    assert_eq!(plus_counters(&s, surgeon), 2);
    assert!(
        activate(
            &s,
            P0,
            yoshi,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not legendary"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            yoshi,
            1,
            vec![Target::Object(yoshi)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, yoshi), 2);
}
