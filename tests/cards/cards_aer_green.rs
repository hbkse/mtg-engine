//! Behaviour tests for the green Aether Revolt (AER) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Greenbelt Rampager: entering, pay {E}{E} if you can; if you can't, it
/// returns to hand and you get {E}.
#[test]
fn greenbelt_rampager_pays_or_returns() {
    let mut s = Scenario::new()
        .hand(P0, &[GREENBELT_RAMPAGER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cast_it = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &GREENBELT_RAMPAGER,
            vec![],
            Payment::from_pool(),
        ));
        resolve_top(&s)
    };
    let back = cast_it(&s);
    assert!(back.find_in_hand(P0, &GREENBELT_RAMPAGER).is_some());
    assert_eq!(back.player(P0).energy(), 1);
    s.player_mut(P0).set_energy(2);
    let stays = cast_it(&s);
    assert!(stays.find_on_battlefield(P0, &GREENBELT_RAMPAGER).is_some());
    assert_eq!(stays.player(P0).energy(), 0);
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

/// A test Vehicle: 3/3, crew 1.
fn test_vehicle() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-vehicle-aerg"), "Test Vehicle", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(1))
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

/// A position with `card` in P0's hand, mana for it and a Lightning Bolt,
/// Grizzly Bears on both sides.
fn revolt_position(card: &OracleId, green: u32, generic: u32) -> GameState {
    Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, green)
        .mana(P0, ManaType::Colorless, generic)
        .build()
}

/// The position after a permanent left under P0's control (`own`) or the
/// opponent's.
fn after_leaving(s: &GameState, own: bool) -> GameState {
    let owner = if own { P0 } else { P1 };
    let bears = s.find_on_battlefield(owner, &GRIZZLY_BEARS).unwrap();
    settle(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ))
}

// ----- Green spells and creatures ---------------------------------------------

/// Revolt creatures that enter with counters: Greenwheel Liberator (two),
/// Lifecraft Cavalry (two, trample), Narnam Renegade (one, deathtouch).
#[test]
fn revolt_creatures_enter_with_counters() {
    for (card, green, generic, counters) in [
        (GREENWHEEL_LIBERATOR, 1, 1, 2),
        (LIFECRAFT_CAVALRY, 1, 4, 2),
        (NARNAM_RENEGADE, 1, 0, 1),
    ] {
        let s = revolt_position(&card, green, generic);
        let none = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        let id = none.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(counters_on(&none, id), 0);
        let theirs = resolve_top(&cast(
            &after_leaving(&s, false),
            P0,
            &card,
            vec![],
            Payment::from_pool(),
        ));
        let id = theirs.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(counters_on(&theirs, id), 0, "an opponent's permanent");
        let mine = resolve_top(&cast(
            &after_leaving(&s, true),
            P0,
            &card,
            vec![],
            Payment::from_pool(),
        ));
        let id = mine.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(counters_on(&mine, id), counters);
    }
    let s = Scenario::new()
        .battlefield(P0, &[LIFECRAFT_CAVALRY, NARNAM_RENEGADE])
        .build();
    let cavalry = s.find_on_battlefield(P0, &LIFECRAFT_CAVALRY).unwrap();
    let narnam = s.find_on_battlefield(P0, &NARNAM_RENEGADE).unwrap();
    assert!(s.has_keyword(cavalry, Keyword::Trample));
    assert!(s.has_keyword(narnam, Keyword::Deathtouch));
}

/// Aid from the Cowl: revolt at your end step: reveal the top card; a
/// permanent card may enter, otherwise it may go to the bottom.
#[test]
fn aid_from_the_cowl_puts_permanents_onto_the_battlefield() {
    let setup = |top: OracleId| {
        Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &[AID_FROM_THE_COWL, GRIZZLY_BEARS])
            .library(P0, &[top, ISLAND, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let to_end = |s: &GameState| {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = settle(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        settle(&advance_until(&s, |s| s.turn.step == Step::End))
    };
    let s = to_end(&setup(SOL_RING));
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P1), "the top card is revealed");
    let yes = option(&s, P0, 1);
    assert!(yes.find_on_battlefield(P0, &SOL_RING).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P0, &SOL_RING).is_none());
    // A nonpermanent card may go to the bottom.
    let s = to_end(&setup(LIGHTNING_BOLT));
    let bottom = option(&s, P0, 1);
    let last = bottom
        .object(*bottom.player(P0).library.last().unwrap())
        .unwrap();
    assert_eq!(last.card.name, "Lightning Bolt");
    let top = option(&s, P0, 0);
    let first = top.object(top.player(P0).library[0]).unwrap();
    assert_eq!(first.card.name, "Lightning Bolt");
    // No revolt: nothing.
    let quiet = settle(&advance_until(&setup(SOL_RING), |s| {
        s.turn.step == Step::End
    }));
    assert!(quiet.pending.is_none());
    assert!(quiet.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Hidden Herbalists: revolt: add {G}{G} (enough for a Grizzly Bears).
#[test]
fn hidden_herbalists_adds_mana_with_revolt() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, HIDDEN_HERBALISTS, GRIZZLY_BEARS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let on_bf = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(on_bf)],
        Payment::from_pool(),
    ));
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &HIDDEN_HERBALISTS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    let none = Scenario::new()
        .hand(P0, &[HIDDEN_HERBALISTS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let none = settle(&resolve_top(&cast(
        &none,
        P0,
        &HIDDEN_HERBALISTS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(none.player(P0).mana_pool.total(), 0);
}

/// Lifecraft Awakening: X +1/+1 counters on an artifact you control; if it
/// isn't a creature or Vehicle it becomes a 0/0 Construct creature.
#[test]
fn lifecraft_awakening_animates_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[LIFECRAFT_AWAKENING])
        .battlefield(P0, &[SOL_RING, ORNITHOPTER])
        .permanent(P0, test_vehicle())
        .mana(P0, ManaType::Green, 3)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let vehicle = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-aerg"))
        .unwrap();
    let go = |target: ObjectId| {
        resolve_top(&cast_x(
            &s,
            P0,
            &LIFECRAFT_AWAKENING,
            vec![Target::Object(target)],
            2,
            Payment::from_pool(),
        ))
    };
    let animated = go(ring);
    assert!(animated.is_creature(ring));
    assert_eq!(counters_on(&animated, ring), 2);
    assert_eq!(
        (animated.power(ring), animated.toughness(ring)),
        (Some(2), Some(2))
    );
    assert!(
        animated
            .characteristics(ring)
            .unwrap()
            .has_subtype("Construct")
    );
    let creature = go(thopter);
    assert_eq!(counters_on(&creature, thopter), 2);
    assert!(
        !creature
            .characteristics(thopter)
            .unwrap()
            .has_subtype("Construct")
    );
    let vehicle_case = go(vehicle);
    assert_eq!(counters_on(&vehicle_case, vehicle), 2);
    assert!(!vehicle_case.is_creature(vehicle));
}

/// Lifecrafter's Gift: a +1/+1 counter on target creature, then on each
/// creature you control with one.
#[test]
fn lifecrafters_gift_spreads_counters() {
    let s = Scenario::new()
        .hand(P0, &[LIFECRAFTERS_GIFT])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIFECRAFTERS_GIFT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, bears), 2, "target and then countered");
    assert_eq!(counters_on(&s, giant), 2);
    assert_eq!(counters_on(&s, angel), 0);
    assert_eq!(counters_on(&s, theirs), 1);
}

/// Monstrous Onslaught: X damage, X the greatest power among your creatures
/// as you cast it, divided among target creatures.
#[test]
fn monstrous_onslaught_divides_damage() {
    let s = Scenario::new()
        .hand(P0, &[MONSTROUS_ONSLAUGHT])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONSTROUS_ONSLAUGHT,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Object(angel),
        ],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2 damage"
    );
    assert_eq!(s.object(angel).unwrap().damage, 1);
}

/// Natural Obsolescence: put target artifact on the bottom of its owner's
/// library.
#[test]
fn natural_obsolescence_buries_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[NATURAL_OBSOLESCENCE])
        .battlefield(P1, &[SOL_RING])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURAL_OBSOLESCENCE,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    let last = s.object(*s.player(P1).library.last().unwrap()).unwrap();
    assert_eq!(last.card.name, "Sol Ring");
}

/// Ridgescale Tusker: a +1/+1 counter on each other creature you control.
#[test]
fn ridgescale_tusker_counters_your_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[RIDGESCALE_TUSKER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &RIDGESCALE_TUSKER,
        vec![],
        Payment::from_pool(),
    )));
    let tusker = s.find_on_battlefield(P0, &RIDGESCALE_TUSKER).unwrap();
    assert_eq!(counters_on(&s, bears), 1);
    assert_eq!(counters_on(&s, tusker), 0);
    assert_eq!(counters_on(&s, giant), 0);
}

/// Rishkar, Peema Renegade: counters on up to two target creatures (itself
/// included); creatures you control with a counter tap for {G}.
#[test]
fn rishkar_adds_counters_and_mana() {
    let s = Scenario::new()
        .hand(P0, &[RISHKAR_PEEMA_RENEGADE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RISHKAR_PEEMA_RENEGADE,
        vec![],
        Payment::from_pool(),
    ));
    let rishkar = s.find_on_battlefield(P0, &RISHKAR_PEEMA_RENEGADE).unwrap();
    let s = target_trigger(&s, P0, vec![Target::Object(bears), Target::Object(rishkar)]);
    assert_eq!(counters_on(&s, bears), 1);
    assert_eq!(counters_on(&s, rishkar), 1);
    // The countered creature taps for {G}; the other one doesn't.
    let mana_index = |id: ObjectId| {
        s.abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    };
    assert!(mana_index(giant).is_none());
    let i = mana_index(bears).expect("a mana ability");
    let tapped = activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap();
    assert!(tapped.object(bears).unwrap().tapped);
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Rishkar's Expertise: draw cards equal to the greatest power among your
/// creatures; cast a spell with mana value 5 or less free.
#[test]
fn rishkars_expertise_draws_and_casts_free() {
    let s = Scenario::new()
        .hand(P0, &[RISHKARS_EXPERTISE, GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RISHKARS_EXPERTISE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 4, "Grizzly Bears and three drawn");
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    let s = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Scrounging Bandar: enters with two +1/+1 counters; at your upkeep you may
/// move any number of them onto another target creature.
#[test]
fn scrounging_bandar_moves_counters() {
    let s = cast_green(&SCROUNGING_BANDAR, 2);
    let bandar = s.find_on_battlefield(P0, &SCROUNGING_BANDAR).unwrap();
    assert_eq!(counters_on(&s, bandar), 2);
    assert_eq!((s.power(bandar), s.toughness(bandar)), (Some(2), Some(2)));
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[SCROUNGING_BANDAR, GRIZZLY_BEARS])
            .counters(P0, &SCROUNGING_BANDAR, CounterKind::PlusOnePlusOne, 2)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bandar = s.find_on_battlefield(P0, &SCROUNGING_BANDAR).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0
    });
    let s = target_trigger(&s, P0, vec![Target::Object(bears)]);
    let moved = option(&s, P0, 1);
    assert_eq!(counters_on(&moved, bears), 1);
    assert_eq!(counters_on(&moved, bandar), 1);
    let none = option(&s, P0, 0);
    assert_eq!(counters_on(&none, bears), 0);
}

/// Silkweaver Elite: reach; revolt: draw a card.
#[test]
fn silkweaver_elite_draws_with_revolt() {
    let s = revolt_position(&SILKWEAVER_ELITE, 1, 2);
    let with = after_leaving(&s, true);
    let with = settle(&resolve_top(&cast(
        &with,
        P0,
        &SILKWEAVER_ELITE,
        vec![],
        Payment::from_pool(),
    )));
    let id = with.find_on_battlefield(P0, &SILKWEAVER_ELITE).unwrap();
    assert!(with.has_keyword(id, Keyword::Reach));
    assert_eq!(with.player(P0).hand.len(), 1, "revolt: drew a card");
    let without = settle(&resolve_top(&cast(
        &s,
        P0,
        &SILKWEAVER_ELITE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(
        without.player(P0).hand.len(),
        1,
        "only the Bolt left in hand"
    );
    let theirs = after_leaving(&s, false);
    let theirs = settle(&resolve_top(&cast(
        &theirs,
        P0,
        &SILKWEAVER_ELITE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(theirs.player(P0).hand.len(), 0, "no revolt: no draw");
}

/// Unbridled Growth: the enchanted land taps for any color; sacrifice the
/// Aura: draw a card.
#[test]
fn unbridled_growth_gives_a_land_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &UNBRIDLED_GROWTH, P0, &FOREST)
        .unknown_library(P0, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let aura = s.find_on_battlefield(P0, &UNBRIDLED_GROWTH).unwrap();
    let mana_abilities: Vec<usize> = s
        .abilities_of(forest)
        .iter()
        .enumerate()
        .filter_map(|(i, a)| matches!(a, Ability::Activated(a) if a.mana_ability).then_some(i))
        .collect();
    assert_eq!(mana_abilities.len(), 2, "its own and the granted one");
    let i = *mana_abilities.last().unwrap();
    let blue = activate_for_mana(&s, P0, forest, i, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    let j = ability_index(&s, aura, "Sacrifice this Aura");
    let drew = settle(&activate(&s, P0, aura, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 1);
    assert!(drew.find_on_battlefield(P0, &UNBRIDLED_GROWTH).is_none());
}

/// Ajani's Comrade: trample; with an Ajani planeswalker, a counter at the
/// beginning of combat on your turn.
#[test]
fn ajanis_comrade_grows_with_ajani() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANIS_COMRADE, AJANI_STEADFAST])
        .build();
    let comrade = s.find_on_battlefield(P0, &AJANIS_COMRADE).unwrap();
    assert!(s.has_keyword(comrade, Keyword::Trample));
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat
    }));
    assert_eq!(counters_on(&s, comrade), 1);
    let none = Scenario::new()
        .battlefield(P0, &[AJANIS_COMRADE])
        .battlefield(P1, &[AJANI_STEADFAST])
        .build();
    let comrade = none.find_on_battlefield(P0, &AJANIS_COMRADE).unwrap();
    let none = settle(&advance_until(&none, |s| {
        s.turn.step == Step::BeginningOfCombat
    }));
    assert_eq!(counters_on(&none, comrade), 0);
}

// ----- Energy -----------------------------------------------------------------

/// Aether Herder: two {E}; attacking, pay {E}{E} for a Servo.
#[test]
fn aether_herder_makes_a_servo_for_energy() {
    let s = cast_green(&AETHER_HERDER, 4);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHER_HERDER])
        .build();
    s.player_mut(P0).set_energy(2);
    let herder = s.find_on_battlefield(P0, &AETHER_HERDER).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[herder], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(named_count(&paid, P0, "Servo Token"), 1);
    let declined = option(&attacked, P0, 1);
    assert_eq!(named_count(&declined, P0, "Servo Token"), 0);
}

/// Aetherstream Leopard: trample; {E}; attacking, pay {E} for +2/+0.
#[test]
fn aetherstream_leopard_pumps_when_attacking() {
    let s = cast_green(&AETHERSTREAM_LEOPARD, 3);
    assert_eq!(s.player(P0).energy(), 1);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHERSTREAM_LEOPARD])
        .build();
    s.player_mut(P0).set_energy(1);
    let leopard = s.find_on_battlefield(P0, &AETHERSTREAM_LEOPARD).unwrap();
    assert!(s.has_keyword(leopard, Keyword::Trample));
    let attacked = resolve_top(&attack(&s, P0, &[leopard], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(paid.power(leopard), Some(4));
    let declined = option(&attacked, P0, 1);
    assert_eq!(declined.power(leopard), Some(2));
}

/// Aetherwind Basker: trample; {E} for each creature you control when it
/// enters or attacks; pay {E}: +1/+1.
#[test]
fn aetherwind_basker_collects_energy_per_creature() {
    let s = Scenario::new()
        .hand(P0, &[AETHERWIND_BASKER])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &AETHERWIND_BASKER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 3, "three creatures, itself included");
    let basker = s.find_on_battlefield(P0, &AETHERWIND_BASKER).unwrap();
    assert!(s.has_keyword(basker, Keyword::Trample));
    let i = ability_index(&s, basker, "gets +1/+1");
    let s = settle(&activate(&s, P0, basker, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(basker), s.toughness(basker)), (Some(8), Some(8)));
    assert_eq!(s.player(P0).energy(), 2);
}

/// Highspire Infusion: +3/+3 and two {E}.
#[test]
fn highspire_infusion_pumps_and_gives_energy() {
    let s = Scenario::new()
        .hand(P0, &[HIGHSPIRE_INFUSION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIGHSPIRE_INFUSION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert_eq!(s.player(P0).energy(), 2);
}

/// Maulfist Revolutionary: trample; entering, give target permanent or
/// player another counter of each kind it has (energy and poison included).
#[test]
fn maulfist_revolutionary_gives_another_counter_of_each_kind() {
    let s = Scenario::new()
        .hand(P0, &[MAULFIST_REVOLUTIONARY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Loyalty, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAULFIST_REVOLUTIONARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(counters_on(&s, bears), 3, "one more, not doubled");
    assert_eq!(s.object(bears).unwrap().counter(&CounterKind::Loyalty), 2);
    let mut with_energy = Scenario::new()
        .hand(P0, &[MAULFIST_REVOLUTIONARY])
        .mana(P0, ManaType::Green, 3)
        .build();
    with_energy.player_mut(P0).set_energy(2);
    let s = resolve_top(&cast(
        &with_energy,
        P0,
        &MAULFIST_REVOLUTIONARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, P0, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).energy(), 3);
}

/// Peema Aether-Seer: {E} equal to the greatest power among your creatures;
/// pay {E}{E}{E}: target creature blocks this turn if able.
#[test]
fn peema_aether_seer_gets_energy_and_forces_a_block() {
    let s = Scenario::new()
        .hand(P0, &[PEEMA_AETHER_SEER])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &PEEMA_AETHER_SEER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 3, "the Hill Giant's power");
    let s = Scenario::new()
        .battlefield(P0, &[PEEMA_AETHER_SEER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let seer = s.find_on_battlefield(P0, &PEEMA_AETHER_SEER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mut s = s;
    s.player_mut(P0).set_energy(3);
    let i = ability_index(&s, seer, "blocks this turn if able");
    let s = settle(
        &activate(
            &s,
            P0,
            seer,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).energy(), 0);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let no_block = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(no_block.is_err(), "the Bears must block");
    let _ = angel;
}

/// Monstrous Onslaught: "X damage divided as you choose among any number of
/// target creatures". Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total: with Hill Giant's 3 power it may be cast with no
/// targets.
#[test]
fn monstrous_onslaught_may_have_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[MONSTROUS_ONSLAUGHT])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONSTROUS_ONSLAUGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &MONSTROUS_ONSLAUGHT).is_some(),
        "it resolved"
    );
    assert_eq!(s.object(bears).unwrap().damage, 0);
}
