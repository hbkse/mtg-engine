//! Behaviour tests for the multicolor Aetherdrift (DFT) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Broodheart Engine: "{2}{B}{G}, {T}, Sacrifice this artifact: Return
/// target creature or Vehicle card from your graveyard to the battlefield.
/// Activate only as a sorcery."
#[test]
fn broodheart_engine_returns_a_creature_or_vehicle_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BROODHEART_ENGINE])
        .graveyard(P0, &[BEAR_CUB, GREAT_GILDED_BOAT, CHROMATIC_SPHERE, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let engine = s.find_on_battlefield(P0, &BROODHEART_ENGINE).unwrap();
    let i = ability_index(&s, engine, "Return target creature or Vehicle card");
    for refused in [CHROMATIC_SPHERE, FOREST] {
        let id = s.find_in_graveyard(P0, &refused).unwrap();
        assert!(
            activate(
                &s,
                P0,
                engine,
                i,
                vec![Target::Object(id)],
                Payment::from_pool()
            )
            .is_err(),
            "{refused} is neither a creature nor a Vehicle card"
        );
    }
    for returned in [BEAR_CUB, GREAT_GILDED_BOAT] {
        let id = s.find_in_graveyard(P0, &returned).unwrap();
        let a = resolve_top(
            &activate(
                &s,
                P0,
                engine,
                i,
                vec![Target::Object(id)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(a.find_on_battlefield(P0, &returned).is_some());
        assert!(a.find_on_battlefield(P0, &BROODHEART_ENGINE).is_none());
    }
}

/// Broodheart Engine: "At the beginning of your upkeep, surveil 1."
#[test]
fn broodheart_engine_surveils_in_your_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Untap)
        .battlefield(P0, &[BROODHEART_ENGINE])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Helpers ---------------------------------------------------------------

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Power and toughness from the characteristics (a noncreature Vehicle has
/// them too, 301.7a).
fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    let c = s.characteristics(id).unwrap();
    (c.power, c.toughness)
}

/// Resolves the stack until a decision is pending or the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

fn tokens_named(s: &GameState, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == name)
        .count()
}

/// Taps `crew` to pay a crew cost.
fn crew_payment(crew: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(crew.to_vec())],
        ..Payment::from_pool()
    }
}

/// Crews `vehicle` with `crew` (from the precombat main phase).
fn crew(s: &GameState, vehicle: ObjectId, crew: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    resolve_top(&activate(s, P0, vehicle, i, vec![], crew_payment(crew)).unwrap())
}

/// Runs to the declare attackers decision.
fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Aatchik, Emerald Radian: "When Aatchik enters, create a 1/1 green Insect
/// creature token for each artifact and/or creature card in your graveyard."
#[test]
fn aatchik_makes_an_insect_for_each_artifact_and_creature_card_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[AATCHIK_EMERALD_RADIAN])
        .graveyard(P0, &[BEAR_CUB, CHROMATIC_SPHERE, FOREST, LIGHTNING_BOLT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &AATCHIK_EMERALD_RADIAN,
        vec![],
        Payment::from_pool(),
    ));
    // The creature and the artifact card; not the land, the instant or the
    // opponent's card.
    assert_eq!(tokens_named(&s, "Insect Token"), 2);
}

/// Aatchik, Emerald Radian: "Whenever another Insect you control dies, put
/// a +1/+1 counter on Aatchik. Each opponent loses 1 life."
#[test]
fn aatchik_grows_and_drains_when_another_insect_dies() {
    let s = Scenario::new()
        .hand(P0, &[AATCHIK_EMERALD_RADIAN, LIGHTNING_BOLT])
        .graveyard(P0, &[BEAR_CUB])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &AATCHIK_EMERALD_RADIAN,
        vec![],
        Payment::from_pool(),
    ));
    let aatchik = bf(&s, P0, &AATCHIK_EMERALD_RADIAN);
    let insect = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Insect Token")
        .unwrap()
        .id;
    let bear = bf(&s, P0, &BEAR_CUB);
    // A Bear dying doesn't count.
    let after = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&after, aatchik), 0);
    assert_eq!(after.player(P1).life, 20);
    // An Insect dying does.
    let after = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(insect)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&after, aatchik), 1);
    assert_eq!(after.player(P1).life, 19);
}

/// Apocalypse Runner: "{T}: Target creature you control with power 2 or
/// less gains lifelink until end of turn and can't be blocked this turn."
#[test]
fn apocalypse_runner_gives_a_small_creature_lifelink_and_evasion() {
    let s = Scenario::new()
        .battlefield(P0, &[APOCALYPSE_RUNNER, BEAR_CUB, SIEGE_WURM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let runner = bf(&s, P0, &APOCALYPSE_RUNNER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let wurm = bf(&s, P0, &SIEGE_WURM);
    let i = ability_index(&s, runner, "lifelink");
    // Power 5 is too much; a Vehicle that isn't a creature isn't a target.
    for refused in [wurm, runner] {
        assert!(
            activate(&s, P0, runner, i, vec![obj(refused)], Payment::from_pool()).is_err(),
            "{refused:?} isn't a creature you control with power 2 or less"
        );
    }
    let s =
        resolve_top(&activate(&s, P0, runner, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(s.object(runner).unwrap().tapped);
    // Unblockable: the opponent's Bear can't block it.
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let grizzly = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: grizzly,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Apocalypse Runner: "Crew 3" (a 6/5 Vehicle).
#[test]
fn apocalypse_runner_crews_three() {
    let s = Scenario::new()
        .battlefield(P0, &[APOCALYPSE_RUNNER, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let runner = bf(&s, P0, &APOCALYPSE_RUNNER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let grizzly = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, runner, "Crew");
    assert!(
        activate(&s, P0, runner, i, vec![], crew_payment(&[bear])).is_err(),
        "power 2 is not enough"
    );
    let s = crew(&s, runner, &[bear, grizzly]);
    assert_eq!((s.power(runner), s.toughness(runner)), (Some(6), Some(5)));
}

/// Boom Scholar: "Exhaust abilities of other permanents you control cost
/// {2} less to activate. Exhaust — {4}{R}{G}: Creatures and Vehicles you
/// control gain trample until end of turn. Put two +1/+1 counters on this
/// creature."
#[test]
fn boom_scholar_makes_other_exhaust_abilities_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[BOOM_SCHOLAR, ROCKETEER_BOOSTBUGGY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let buggy = bf(&s, P0, &ROCKETEER_BOOSTBUGGY);
    let scholar = bf(&s, P0, &BOOM_SCHOLAR);
    // The Boostbuggy's {3} costs {1}.
    let i = ability_index(&s, buggy, "Exhaust");
    let s = resolve_top(&activate(&s, P0, buggy, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, buggy), 1);
    // Its own exhaust ability isn't reduced: five mana isn't enough.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 4)
        .add_to(&s);
    let i = ability_index(&s, scholar, "Exhaust");
    assert!(activate(&s, P0, scholar, i, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    let s = resolve_top(&activate(&s, P0, scholar, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, scholar), 2);
    assert!(s.has_keyword(scholar, Keyword::Trample));
    assert!(s.has_keyword(buggy, Keyword::Trample), "a Vehicle too");
}

/// Boosted Sloop: "Whenever you attack, draw a card, then discard a card."
/// "Menace", "Crew 1".
#[test]
fn boosted_sloop_loots_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BOOSTED_SLOOP, BEAR_CUB])
        .library(P0, &[ISLAND])
        .hand(P0, &[FOREST])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&s);
    // The hand is now Forest and Island: a discard to choose.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // Crewed, it's a 3/3 with menace.
    let s = Scenario::new()
        .battlefield(P0, &[BOOSTED_SLOOP, BEAR_CUB])
        .build();
    let sloop_ = bf(&s, P0, &BOOSTED_SLOOP);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = crew(&s, sloop_, &[bear]);
    assert_eq!((s.power(sloop_), s.toughness(sloop_)), (Some(3), Some(3)));
    assert!(s.has_keyword(sloop_, Keyword::Menace));
}

/// Brightglass Gearhulk: "When this creature enters, you may search your
/// library for up to two artifact, creature, and/or enchantment cards with
/// mana value 1 or less, reveal them, put them into your hand, then
/// shuffle."
#[test]
fn brightglass_gearhulk_searches_for_two_cheap_permanents() {
    let position = || {
        Scenario::new()
            .hand(P0, &[BRIGHTGLASS_GEARHULK])
            .library(
                P0,
                &[
                    BEAR_CUB,
                    ARBOR_ELF,
                    FOREST,
                    CHROMATIC_SPHERE,
                    GREAT_GILDED_BOAT,
                    ARBOR_ELF,
                ],
            )
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = settle(&cast(
        &position(),
        P0,
        &BRIGHTGLASS_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = option(&s, P0, 1);
    // Cards with mana value 2 or more, and lands, aren't choices.
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let boat = find_in_library(&s, P0, &GREAT_GILDED_BOAT).unwrap();
    for refused in [bear, forest, boat] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![refused]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let elf = find_in_library(&s, P0, &ARBOR_ELF).unwrap();
    let sphere = find_in_library(&s, P0, &CHROMATIC_SPHERE).unwrap();
    let s = choose(&s, P0, vec![elf, sphere]);
    assert!(s.find_in_hand(P0, &ARBOR_ELF).is_some());
    assert!(s.find_in_hand(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    // Declining searches nothing.
    let s = settle(&cast(
        &position(),
        P0,
        &BRIGHTGLASS_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &ARBOR_ELF).is_none());
}

/// Brightglass Gearhulk: "First strike, trample", a 4/4 artifact creature.
#[test]
fn brightglass_gearhulk_has_first_strike_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHTGLASS_GEARHULK])
        .build();
    let g = bf(&s, P0, &BRIGHTGLASS_GEARHULK);
    assert!(s.has_keyword(g, Keyword::FirstStrike));
    assert!(s.has_keyword(g, Keyword::Trample));
    assert_eq!((s.power(g), s.toughness(g)), (Some(4), Some(4)));
}

/// Broadside Barrage: "Broadside Barrage deals 5 damage to target creature
/// or planeswalker. Draw a card, then discard a card."
#[test]
fn broadside_barrage_deals_five_and_loots() {
    let s = Scenario::new()
        .hand(P0, &[BROADSIDE_BARRAGE, FOREST])
        .battlefield(P1, &[SIEGE_WURM, CHROMATIC_SPHERE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wurm = bf(&s, P1, &SIEGE_WURM);
    let sphere = bf(&s, P1, &CHROMATIC_SPHERE);
    for refused in [Target::Player(P1), obj(sphere)] {
        assert!(
            try_cast(
                &s,
                P0,
                &BROADSIDE_BARRAGE,
                vec![refused],
                Payment::from_pool()
            )
            .is_err(),
            "only a creature or planeswalker"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &BROADSIDE_BARRAGE,
        vec![obj(wurm)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(wurm).unwrap().damage, 5);
    // Hand: Forest and Island, discard one.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Captain Howler, Sea Scourge: "Ward—{2}, Pay 2 life."
#[test]
fn captain_howler_has_ward_two_and_two_life() {
    let s = Scenario::new()
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[CAPTAIN_HOWLER_SEA_SCOURGE])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let howler = bf(&s, P0, &CAPTAIN_HOWLER_SEA_SCOURGE);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(howler)],
        Payment::from_pool(),
    );
    // Ward triggers (above the Bolt on the stack); the opponent can't pay.
    let s = resolve_top(&s);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) => pay(&s, P1, None),
        _ => s,
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(
        s.object(howler).unwrap().damage,
        0,
        "the Bolt was countered"
    );
}

/// Captain Howler, Sea Scourge: "Whenever you discard one or more cards,
/// target creature gets +2/+0 until end of turn for each card discarded
/// this way. Whenever that creature deals combat damage to a player this
/// turn, you draw a card."
#[test]
fn captain_howler_pumps_for_each_card_discarded_and_draws_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_HOWLER_SEA_SCOURGE, BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[FOREST, ISLAND, FORGET])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let grizzly = bf(&s, P0, &GRIZZLY_BEARS);
    // Forget: target player discards two cards (the two lands, no choice),
    // then draws as many cards as nonland cards discarded.
    let s = cast(
        &s,
        P0,
        &FORGET,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // One trigger for the two cards discarded together.
    let s = trigger_targets(&s, vec![obj(bear)]);
    let s = settle(&s);
    assert_eq!(s.power(bear), Some(2 + 4));
    assert_eq!(s.power(grizzly), Some(2));
    // The bear deals combat damage to the opponent: draw a card; the other
    // creature doesn't draw.
    let before = s.player(P0).hand.len();
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[bear, grizzly], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1, "only the pumped creature's damage draws");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), before + 1);
}

/// Caradora, Heart of Alacria: "When Caradora enters, you may search your
/// library for a Mount or Vehicle card, reveal it, put it into your hand,
/// then shuffle."
#[test]
fn caradora_searches_for_a_vehicle() {
    let position = || {
        Scenario::new()
            .hand(P0, &[CARADORA_HEART_OF_ALACRIA])
            .library(P0, &[BEAR_CUB, CHROMATIC_SPHERE, GREAT_GILDED_BOAT])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = settle(&cast(
        &position(),
        P0,
        &CARADORA_HEART_OF_ALACRIA,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    // Only a Mount or Vehicle card.
    let sphere = find_in_library(&s, P0, &CHROMATIC_SPHERE).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![sphere]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let boat = find_in_library(&s, P0, &GREAT_GILDED_BOAT).unwrap();
    let s = choose(&s, P0, vec![boat]);
    assert!(s.find_in_hand(P0, &GREAT_GILDED_BOAT).is_some());
    // Declined: nothing is fetched.
    let s = settle(&cast(
        &position(),
        P0,
        &CARADORA_HEART_OF_ALACRIA,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &GREAT_GILDED_BOAT).is_none());
}

/// Caradora, Heart of Alacria: "If one or more +1/+1 counters would be put
/// on a creature or Vehicle you control, that many plus one +1/+1 counters
/// are put on it instead." Cloudspire Skycycle's two counters, one on a
/// creature and one on a Vehicle, become two each.
#[test]
fn caradora_adds_a_counter_to_creatures_and_vehicles_you_control() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDSPIRE_SKYCYCLE])
        .battlefield(
            P0,
            &[CARADORA_HEART_OF_ALACRIA, BEAR_CUB, GREAT_GILDED_BOAT],
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    let s = settle(&cast(
        &s,
        P0,
        &CLOUDSPIRE_SKYCYCLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = trigger_targets(&s, vec![obj(bear), obj(boat)]);
    let s = settle(&s);
    assert_eq!(counters(&s, bear), 2);
    assert_eq!(counters(&s, boat), 2);
}

/// Cloudspire Skycycle: "When this Vehicle enters, distribute two +1/+1
/// counters among one or two other target Vehicles and/or creatures you
/// control." "Flying", "Crew 1".
#[test]
fn cloudspire_skycycle_distributes_two_counters() {
    let position = || {
        Scenario::new()
            .hand(P0, &[CLOUDSPIRE_SKYCYCLE])
            .battlefield(P0, &[BEAR_CUB, GREAT_GILDED_BOAT, CHROMATIC_SPHERE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = settle(&cast(
        &position(),
        P0,
        &CLOUDSPIRE_SKYCYCLE,
        vec![],
        Payment::from_pool(),
    ));
    let bear = bf(&s, P0, &BEAR_CUB);
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    let sphere = bf(&s, P0, &CHROMATIC_SPHERE);
    let cycle = bf(&s, P0, &CLOUDSPIRE_SKYCYCLE);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Not another player's creature, not itself, not a non-Vehicle artifact.
    for refused in [theirs, cycle, sphere] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(refused), obj(bear)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{refused:?} isn't another Vehicle or creature you control"
        );
    }
    // One on a creature, one on a noncreature Vehicle.
    let a = settle(&choose_targets(&s, P0, vec![obj(bear), obj(boat)]));
    assert_eq!(counters(&a, bear), 1);
    assert_eq!(counters(&a, boat), 1);
    assert_eq!(pt(&a, boat), (Some(5), Some(5)));
    // Both on one.
    let b = settle(&choose_targets(&s, P0, vec![obj(bear), obj(bear)]));
    assert_eq!(counters(&b, bear), 2);
    assert_eq!(counters(&b, boat), 0);
    // Flying and crew 1.
    assert!(b.has_keyword(cycle, Keyword::Flying));
    let c = crew(&b, cycle, &[bear]);
    assert_eq!((c.power(cycle), c.toughness(cycle)), (Some(2), Some(3)));
}

/// Coalstoke Gearhulk: "When this creature enters, put target creature card
/// with mana value 4 or less from a graveyard onto the battlefield under
/// your control with a finality counter on it. That creature gains menace,
/// deathtouch, and haste. At the beginning of your next end step, exile
/// that creature."
#[test]
fn coalstoke_gearhulk_reanimates_a_cheap_creature_until_end_step() {
    let s = Scenario::new()
        .hand(P0, &[COALSTOKE_GEARHULK])
        .graveyard(P0, &[SIEGE_WURM, CHROMATIC_SPHERE])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COALSTOKE_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let wurm = s.find_in_graveyard(P0, &SIEGE_WURM).unwrap();
    let sphere = s.find_in_graveyard(P0, &CHROMATIC_SPHERE).unwrap();
    for refused in [wurm, sphere] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(refused)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "mana value 7, or not a creature"
        );
    }
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![obj(bear)]));
    // Under P0's control, with a finality counter and the three keywords.
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(bear).unwrap().counter(&CounterKind::finality()) == 1);
    for k in [Keyword::Menace, Keyword::Deathtouch, Keyword::Haste] {
        assert!(s.has_keyword(bear, k));
    }
    // Exiled at the beginning of P0's next end step.
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.exile.iter().any(|&id| {
        s.object(id)
            .is_some_and(|o| o.card.oracle_id == Some(BEAR_CUB))
    }));
    assert!(s.find_on_battlefield(P0, &COALSTOKE_GEARHULK).is_some());
}

/// Debris Beetle: "Trample. When this Vehicle enters, each opponent loses 3
/// life and you gain 3 life. Crew 2."
#[test]
fn debris_beetle_drains_three_and_crews_two() {
    let s = Scenario::new()
        .hand(P0, &[DEBRIS_BEETLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &DEBRIS_BEETLE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P1).life, 17);
    let beetle = bf(&s, P0, &DEBRIS_BEETLE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = crew(&s, beetle, &[bears]);
    assert_eq!((s.power(beetle), s.toughness(beetle)), (Some(6), Some(6)));
    assert!(s.has_keyword(beetle, Keyword::Trample));
}

/// Dune Drifter: "When this Vehicle enters, return target artifact or
/// creature card with mana value X or less from your graveyard to the
/// battlefield." "Crew 2".
#[test]
fn dune_drifter_returns_an_artifact_or_creature_with_mana_value_x_or_less() {
    let position = || {
        Scenario::new()
            .hand(P0, &[DUNE_DRIFTER])
            .graveyard(P0, &[BEAR_CUB, GREAT_GILDED_BOAT, FOREST, SIEGE_WURM])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    // X = 2: the Bear Cub (mana value 2), not the Boat (3), the land or the
    // opponent's card.
    let s = cast_x(
        &position(),
        P0,
        &DUNE_DRIFTER,
        vec![],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    for refused in [
        s.find_in_graveyard(P0, &GREAT_GILDED_BOAT).unwrap(),
        s.find_in_graveyard(P0, &FOREST).unwrap(),
        s.find_in_graveyard(P0, &SIEGE_WURM).unwrap(),
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap(),
    ] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(refused)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // X = 3: the Boat is a legal target.
    let s = cast_x(
        &position(),
        P0,
        &DUNE_DRIFTER,
        vec![],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let boat = s.find_in_graveyard(P0, &GREAT_GILDED_BOAT).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![obj(boat)]));
    assert!(s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).is_some());
}

/// Explosive Getaway: "Exile up to one target artifact or creature. Return
/// it to the battlefield under its owner's control at the beginning of the
/// next end step. Explosive Getaway deals 4 damage to each creature."
#[test]
fn explosive_getaway_blinks_one_and_damages_the_rest() {
    let position = || {
        Scenario::new()
            .hand(P0, &[EXPLOSIVE_GETAWAY])
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .battlefield(P1, &[SIEGE_WURM, CHROMATIC_SPHERE])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = position();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_GETAWAY,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    // The exiled creature misses the damage; the other creature dies and
    // the 5/5 survives.
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let wurm = bf(&s, P1, &SIEGE_WURM);
    assert_eq!(s.object(wurm).unwrap().damage, 4);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // No target: everything else takes 4, an artifact that isn't a creature
    // doesn't.
    let s = position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_GETAWAY,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_some());
    // The artifact is a legal target too.
    let s = position();
    let sphere = bf(&s, P1, &CHROMATIC_SPHERE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_GETAWAY,
        vec![obj(sphere)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_none());
}

/// Fearless Swashbuckler: "Haste. Vehicles you control have haste."
#[test]
fn fearless_swashbuckler_gives_vehicles_haste() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FEARLESS_SWASHBUCKLER, DEBRIS_BEETLE, CHROMATIC_SPHERE],
        )
        .battlefield(P1, &[GREAT_GILDED_BOAT])
        .build();
    let swash = bf(&s, P0, &FEARLESS_SWASHBUCKLER);
    assert!(s.has_keyword(swash, Keyword::Haste));
    assert!(s.has_keyword(bf(&s, P0, &DEBRIS_BEETLE), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P0, &CHROMATIC_SPHERE), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &GREAT_GILDED_BOAT), Keyword::Haste));
}

/// Fearless Swashbuckler: "Whenever you attack, if a Pirate and a Vehicle
/// attacked this combat, draw three cards, then discard two cards."
#[test]
fn fearless_swashbuckler_draws_when_a_pirate_and_a_vehicle_attack() {
    let position = || {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    FEARLESS_SWASHBUCKLER,
                    DEBRIS_BEETLE,
                    GRIZZLY_BEARS,
                    BEAR_CUB,
                ],
            )
            .unknown_library(P0, 6)
            .build()
    };
    // Pirate and Vehicle together: the trigger.
    let s = position();
    let swash = bf(&s, P0, &FEARLESS_SWASHBUCKLER);
    let beetle = bf(&s, P0, &DEBRIS_BEETLE);
    let s = crew(&s, beetle, &[bf(&s, P0, &GRIZZLY_BEARS)]);
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[swash, beetle], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    // A Pirate alone: no trigger.
    let s = position();
    let swash = bf(&s, P0, &FEARLESS_SWASHBUCKLER);
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[swash], P1);
    assert!(s.stack.is_empty());
    // A Vehicle and a non-Pirate: no trigger.
    let s = position();
    let beetle = bf(&s, P0, &DEBRIS_BEETLE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = crew(&s, beetle, &[bf(&s, P0, &GRIZZLY_BEARS)]);
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[beetle, bear], P1);
    assert!(s.stack.is_empty());
}

/// Guidelight Pathmaker: "When this Vehicle enters, you may search your
/// library for an artifact card and reveal it. Put it onto the battlefield
/// if its mana value is 2 or less. Otherwise, put it into your hand. If you
/// search your library this way, shuffle." "Vigilance", "Crew 2".
#[test]
fn guidelight_pathmaker_puts_a_cheap_artifact_onto_the_battlefield_and_others_in_hand() {
    let position = || {
        Scenario::new()
            .hand(P0, &[GUIDELIGHT_PATHMAKER])
            .library(P0, &[BEAR_CUB, GREAT_GILDED_BOAT, CHROMATIC_SPHERE, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let cast_it = || {
        let s = settle(&cast(
            &position(),
            P0,
            &GUIDELIGHT_PATHMAKER,
            vec![],
            Payment::from_pool(),
        ));
        option(&s, P0, 1)
    };
    // Mana value 1: onto the battlefield.
    let s = cast_it();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not an artifact"
    );
    let sphere = find_in_library(&s, P0, &CHROMATIC_SPHERE).unwrap();
    let s = choose(&s, P0, vec![sphere]);
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.find_in_hand(P0, &CHROMATIC_SPHERE).is_none());
    // Mana value 3: into the hand.
    let s = cast_it();
    let boat = find_in_library(&s, P0, &GREAT_GILDED_BOAT).unwrap();
    let s = choose(&s, P0, vec![boat]);
    assert!(s.find_in_hand(P0, &GREAT_GILDED_BOAT).is_some());
    assert!(s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).is_none());
    // Declined.
    let s = settle(&cast(
        &position(),
        P0,
        &GUIDELIGHT_PATHMAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &CHROMATIC_SPHERE).is_none());
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_none());
    let pathmaker = bf(&s, P0, &GUIDELIGHT_PATHMAKER);
    assert!(s.has_keyword(pathmaker, Keyword::Vigilance));
}

/// Haunt the Network: "Choose target opponent. Create two 1/1 colorless
/// Thopter artifact creature tokens with flying. Then the chosen player
/// loses X life and you gain X life, where X is the number of artifacts you
/// control."
#[test]
fn haunt_the_network_drains_for_each_artifact() {
    let s = Scenario::new()
        .hand(P0, &[HAUNT_THE_NETWORK])
        .battlefield(P0, &[CHROMATIC_SPHERE])
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &HAUNT_THE_NETWORK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAUNT_THE_NETWORK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, "Thopter Token"), 2);
    // Your Sphere and the two Thopters, not theirs.
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Haunted Hellride: "Whenever you attack, target creature you control gets
/// +1/+0 and gains deathtouch until end of turn. Untap it." "Crew 1".
#[test]
fn haunted_hellride_pumps_and_untaps_a_creature_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_HELLRIDE, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.object(bear).unwrap().tapped);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(!s.object(bear).unwrap().tapped);
    // Crew 1 makes it a 3/3.
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_HELLRIDE, BEAR_CUB])
        .build();
    let ride_ = bf(&s, P0, &HAUNTED_HELLRIDE);
    let s = crew(&s, ride_, &[bf(&s, P0, &BEAR_CUB)]);
    assert_eq!((s.power(ride_), s.toughness(ride_)), (Some(3), Some(3)));
}

/// Ketramose, the New Dawn: "Menace, lifelink, indestructible. Ketramose
/// can't attack or block unless there are seven or more cards in exile."
#[test]
fn ketramose_attacks_and_blocks_only_with_seven_cards_in_exile() {
    let position = |exiled: usize, active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[KETRAMOSE_THE_NEW_DAWN])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .exile(P1, &vec![FOREST; exiled])
            .build()
    };
    let attacks = |s: &GameState, ketramose: ObjectId| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: ketramose,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let ketramose_in = |s: &GameState| bf(s, P0, &KETRAMOSE_THE_NEW_DAWN);
    for (exiled, may) in [(6, false), (7, true)] {
        let s = position(exiled, P0);
        let k = ketramose_in(&s);
        let s = to_attackers(&s);
        assert_eq!(
            attacks(&s, k).is_ok(),
            may,
            "attacking with {exiled} in exile"
        );
    }
    // Blocking: the opponent attacks with the Bear.
    for (exiled, may) in [(6, false), (7, true)] {
        let s = position(exiled, P1);
        let k = ketramose_in(&s);
        let bear = bf(&s, P1, &GRIZZLY_BEARS);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P1, &[bear], P0);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let blocked = apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: k,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(blocked.is_ok(), may, "blocking with {exiled} in exile");
    }
    let s = position(0, P0);
    let k = ketramose_in(&s);
    for kw in [Keyword::Menace, Keyword::Lifelink, Keyword::Indestructible] {
        assert!(s.has_keyword(k, kw));
    }
}

/// Ketramose, the New Dawn: "Whenever one or more cards are put into exile
/// from graveyards and/or the battlefield during your turn, you draw a card
/// and lose 1 life."
#[test]
fn ketramose_draws_when_cards_are_exiled_during_your_turn() {
    // From the battlefield (Explosive Getaway blinks a creature).
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .hand(active, &[EXPLOSIVE_GETAWAY])
            .battlefield(P0, &[KETRAMOSE_THE_NEW_DAWN])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 4)
            .mana(active, ManaType::Red, 1)
            .mana(active, ManaType::White, 1)
            .mana(active, ManaType::Colorless, 3)
            .build()
    };
    let s = position(P0);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &EXPLOSIVE_GETAWAY,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
    // During the opponent's turn: nothing.
    let s = position(P1);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P1,
        &EXPLOSIVE_GETAWAY,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).life, 20);
    // Two cards from a graveyard at once (Winter's exhaust cost): one draw.
    let s = Scenario::new()
        .battlefield(P0, &[KETRAMOSE_THE_NEW_DAWN, WINTER_CURSED_RIDER])
        .graveyard(P0, &[CHROMATIC_SPHERE, GREAT_GILDED_BOAT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let winter = bf(&s, P0, &WINTER_CURSED_RIDER);
    let i = ability_index(&s, winter, "Exhaust");
    let exiled: Vec<AdditionalCost> = [CHROMATIC_SPHERE, GREAT_GILDED_BOAT]
        .iter()
        .map(|c| AdditionalCost::Exile(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    let s = activate(
        &s,
        P0,
        winter,
        i,
        vec![],
        Payment {
            additional: exiled,
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "Ketramose's trigger above the ability");
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Loot, the Pathfinder: "Exhaust — {G}, {T}: Add three mana of any one
/// color." is a mana ability (no stack) that still counts as activating an
/// exhaust ability (Rangers' Refueler draws). "Exhaust — {U}, {T}: Draw
/// three cards." "Exhaust — {R}, {T}: Loot deals 3 damage to any target."
#[test]
fn loot_the_pathfinder_has_three_exhaust_abilities() {
    let position = |mana: ManaType| {
        Scenario::new()
            .battlefield(P0, &[LOOT_THE_PATHFINDER, RANGERS_REFUELER])
            .unknown_library(P0, 6)
            .mana(P0, mana, 1)
            .build()
    };
    let s = position(ManaType::Green);
    let loot = bf(&s, P0, &LOOT_THE_PATHFINDER);
    let mana_index = s
        .abilities_of(loot)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, loot, mana_index)
            .mana_choice(ManaType::Red)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    assert_eq!(s.stack.len(), 1, "only Rangers' Refueler's trigger");
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = position(ManaType::Blue);
    let i = ability_index(&s, loot, "Draw three");
    let s = settle(&activate(&s, P0, loot, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.player(P0).hand.len(),
        4,
        "three, and one for the Refueler"
    );

    let s = position(ManaType::Red);
    let i = ability_index(&s, loot, "3 damage");
    let s = settle(
        &activate(
            &s,
            P0,
            loot,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Mimeoplasm, Revered One: "As Mimeoplasm enters, exile up to X creature
/// cards from your graveyard. It enters with three +1/+1 counters on it for
/// each creature card exiled this way. {2}: Mimeoplasm becomes a copy of
/// target creature card exiled with it, except it's 0/0 and has this
/// ability."
#[test]
fn mimeoplasm_exiles_up_to_x_and_becomes_a_copy_of_one() {
    let name = |s: &GameState, id: ObjectId| s.characteristics(id).unwrap().name;
    let s = Scenario::new()
        .hand(P0, &[MIMEOPLASM_REVERED_ONE])
        .graveyard(P0, &[BEAR_CUB, CRAW_WURM, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let card = s.find_in_hand(P0, &MIMEOPLASM_REVERED_ONE).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_in_graveyard(P0, &CRAW_WURM).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let three = GameAction::ChooseObjects {
        player: P0,
        objects: vec![cub, wurm, lions],
    };
    assert!(apply(&s, three, &ApplyFlags::NONE).is_err(), "up to X = 2");
    let s = choose(&s, P0, vec![cub, wurm]);
    let ooze = bf(&s, P0, &MIMEOPLASM_REVERED_ONE);
    assert_eq!(counters(&s, ooze), 6);
    assert_eq!(pt(&s, ooze), (Some(6), Some(6)));
    // {2}: a copy of the exiled Craw Wurm, 0/0 with its six counters.
    let i = ability_index(&s, ooze, "becomes a copy");
    let wurm = s
        .exile
        .iter()
        .copied()
        .find(|id| name(&s, *id) == "Craw Wurm")
        .unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Colorless, 4).add_to(&s);
    assert!(
        activate(&s, P0, ooze, i, vec![obj(lions)], Payment::from_pool()).is_err(),
        "not exiled with it"
    );
    let s = resolve_top(&activate(&s, P0, ooze, i, vec![obj(wurm)], Payment::from_pool()).unwrap());
    assert_eq!(name(&s, ooze), "Craw Wurm");
    assert_eq!(pt(&s, ooze), (Some(6), Some(6)));
    // It keeps the ability: now a copy of the Bear Cub.
    let i = ability_index(&s, ooze, "becomes a copy");
    let cub = s
        .exile
        .iter()
        .copied()
        .find(|id| name(&s, *id) == "Bear Cub")
        .unwrap();
    let s = resolve_top(&activate(&s, P0, ooze, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(name(&s, ooze), "Bear Cub");
}

/// Oildeep Gearhulk: "Lifelink, ward {1}. When this creature enters, look at
/// target player's hand. You may choose a card from it. If you do, that
/// player discards that card, then draws a card."
#[test]
fn oildeep_gearhulk_makes_a_player_discard_a_chosen_card_and_draw() {
    let position = || {
        Scenario::new()
            .hand(P0, &[OILDEEP_GEARHULK])
            .hand(P1, &[BEAR_CUB, FOREST])
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = position();
    let s = cast(&s, P0, &OILDEEP_GEARHULK, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 2, "Forest and the drawn card");
    assert_eq!(s.player(P1).library.len(), 2);
    // Choosing nothing: no discard and no draw.
    let s = position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OILDEEP_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).library.len(), 3);
    // Lifelink and ward {1}: an opponent's Bolt is countered unless paid.
    let g = bf(&s, P0, &OILDEEP_GEARHULK);
    assert!(s.has_keyword(g, Keyword::Lifelink));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OILDEEP_GEARHULK])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let g = bf(&s, P0, &OILDEEP_GEARHULK);
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![obj(g)], Payment::from_pool());
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    let s = settle(&s);
    assert_eq!(s.object(g).unwrap().damage, 0, "countered by ward");
}

/// Oildeep Gearhulk: "that player discards that card" — a discard its
/// controller's ability causes, so the opponent's Obstinate Baloth enters
/// the battlefield instead (rule 701.9a, 614.1a); the player still draws.
#[test]
fn oildeep_gearhulk_discard_is_caused_by_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[OILDEEP_GEARHULK])
        .hand(P1, &[OBSTINATE_BALOTH])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(&s, P0, &OILDEEP_GEARHULK, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let baloth = s.find_in_hand(P1, &OBSTINATE_BALOTH).unwrap();
    let s = choose(&s, P0, vec![baloth]);
    assert!(s.find_on_battlefield(P1, &OBSTINATE_BALOTH).is_some());
    assert_eq!(s.player(P1).hand.len(), 1, "drew a card");
}

/// Pyrewood Gearhulk: "Vigilance, menace. When this creature enters, other
/// creatures you control get +2/+2 and gain vigilance and menace until end
/// of turn. Damage can't be prevented this turn."
#[test]
fn pyrewood_gearhulk_pumps_the_other_creatures_you_control() {
    let s = Scenario::new()
        .hand(P0, &[PYREWOOD_GEARHULK])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &PYREWOOD_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let gearhulk = bf(&s, P0, &PYREWOOD_GEARHULK);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(s.has_keyword(bear, Keyword::Menace));
    // Not itself, not the opponent's.
    assert_eq!(
        (s.power(gearhulk), s.toughness(gearhulk)),
        (Some(7), Some(7))
    );
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
    assert!(!s.has_keyword(theirs, Keyword::Menace));
    assert!(s.command.iter().any(|&id| {
        s.object(id).unwrap().card.abilities.iter().any(|a| {
            matches!(
                a,
                Ability::Static(StaticAbility::DamageCantBePrevented { .. })
            )
        })
    }));
    // The pump ends with the turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Menace));
}

/// Redshift, Rocketeer Chief: "Vigilance. {T}: Add X mana of any one color,
/// where X is Redshift's power. Spend this mana only to activate
/// abilities."
#[test]
fn redshift_adds_mana_for_its_power_to_spend_on_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[REDSHIFT_ROCKETEER_CHIEF])
        .hand(P0, &[THUNDERING_BROODWAGON, LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .build();
    let redshift = bf(&s, P0, &REDSHIFT_ROCKETEER_CHIEF);
    assert!(s.has_keyword(redshift, Keyword::Vigilance));
    let i = s
        .object(redshift)
        .unwrap()
        .card
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, redshift, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    // Not for a spell.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    // For an ability: cycling {2}.
    let wagon = s.find_in_hand(P0, &THUNDERING_BROODWAGON).unwrap();
    let c = ability_index(&s, wagon, "Cycling");
    let s = resolve_top(&activate(&s, P0, wagon, c, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Redshift, Rocketeer Chief: "Exhaust — {10}{R}{G}: Put any number of
/// permanent cards from your hand onto the battlefield."
#[test]
fn redshift_puts_any_number_of_permanent_cards_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[REDSHIFT_ROCKETEER_CHIEF])
        .hand(P0, &[BEAR_CUB, FOREST, LIGHTNING_BOLT, CHROMATIC_SPHERE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let redshift = bf(&s, P0, &REDSHIFT_ROCKETEER_CHIEF);
    let i = ability_index(&s, redshift, "Exhaust");
    let s = resolve_top(&activate(&s, P0, redshift, i, vec![], Payment::from_pool()).unwrap());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a permanent card"
    );
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![bear, forest]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    // Only once.
    let s = Scenario::new()
        .battlefield(P0, &[REDSHIFT_ROCKETEER_CHIEF])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 20)
        .build();
    let redshift = bf(&s, P0, &REDSHIFT_ROCKETEER_CHIEF);
    let i = ability_index(&s, redshift, "Exhaust");
    let s = resolve_top(&activate(&s, P0, redshift, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&s);
    assert!(activate(&s, P0, redshift, i, vec![], Payment::from_pool()).is_err());
}

/// Riptide Gearhulk: "Double strike. Prowess. When this creature enters,
/// for each opponent, put up to one target nonland permanent that player
/// controls into its owner's library third from the top."
#[test]
fn riptide_gearhulk_puts_a_nonland_permanent_third_from_the_top() {
    let position = || {
        Scenario::new()
            .hand(P0, &[RIPTIDE_GEARHULK])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .library(P1, &[ISLAND, MOUNTAIN, PLAINS, SWAMP])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = resolve_top(&cast(
        &position(),
        P0,
        &RIPTIDE_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let mine = bf(&s, P0, &BEAR_CUB);
    for refused in [forest, mine] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(refused)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a nonland permanent an opponent controls"
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let lib = &s.player(P1).library;
    assert_eq!(lib.len(), 5);
    assert_eq!(
        s.object(lib[2]).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS),
        "third from the top"
    );
    // Up to one: no target.
    let s = resolve_top(&cast(
        &position(),
        P0,
        &RIPTIDE_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // Double strike and prowess.
    let g = bf(&s, P0, &RIPTIDE_GEARHULK);
    assert!(s.has_keyword(g, Keyword::DoubleStrike));
    assert_eq!((s.power(g), s.toughness(g)), (Some(2), Some(5)));
}

/// Riptide Gearhulk: "Prowess".
#[test]
fn riptide_gearhulk_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[RIPTIDE_GEARHULK])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let g = bf(&s, P0, &RIPTIDE_GEARHULK);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(6)));
}

/// Rocketeer Boostbuggy: "Whenever this Vehicle attacks, create a Treasure
/// token." "Crew 1".
#[test]
fn rocketeer_boostbuggy_makes_a_treasure_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[ROCKETEER_BOOSTBUGGY, BEAR_CUB])
        .build();
    let buggy = bf(&s, P0, &ROCKETEER_BOOSTBUGGY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = crew(&s, buggy, &[bear]);
    assert_eq!((s.power(buggy), s.toughness(buggy)), (Some(3), Some(2)));
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[buggy], P1);
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, "Treasure Token"), 1);
}

/// Rocketeer Boostbuggy: "Exhaust — {3}: This Vehicle becomes an artifact
/// creature. Put a +1/+1 counter on it." (no duration; once)
#[test]
fn rocketeer_boostbuggy_becomes_a_creature_for_good_once() {
    let s = Scenario::new()
        .battlefield(P0, &[ROCKETEER_BOOSTBUGGY])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let buggy = bf(&s, P0, &ROCKETEER_BOOSTBUGGY);
    assert_eq!(s.power(buggy), None, "not a creature");
    let i = ability_index(&s, buggy, "Exhaust");
    let s = resolve_top(&activate(&s, P0, buggy, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(buggy), s.toughness(buggy)), (Some(4), Some(3)));
    assert!(activate(&s, P0, buggy, i, vec![], Payment::from_pool()).is_err());
    // Still a creature on the next turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!((s.power(buggy), s.toughness(buggy)), (Some(4), Some(3)));
}

/// Sab-Sunen, Luxa Embodied: "Reach, trample, indestructible. Sab-Sunen
/// can't attack or block unless it has an even number of counters on it."
#[test]
fn sab_sunen_attacks_only_with_an_even_number_of_counters() {
    for (counters_on, may) in [(0, true), (1, false), (2, true), (3, false)] {
        let mut scenario = Scenario::new().battlefield(P0, &[SAB_SUNEN_LUXA_EMBODIED]);
        if counters_on > 0 {
            scenario = scenario.counters(
                P0,
                &SAB_SUNEN_LUXA_EMBODIED,
                CounterKind::PlusOnePlusOne,
                counters_on,
            );
        }
        let s = to_attackers(&scenario.build());
        let sab = bf(&s, P0, &SAB_SUNEN_LUXA_EMBODIED);
        let result = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: sab,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(result.is_ok(), may, "attacking with {counters_on} counters");
    }
    let s = Scenario::new()
        .battlefield(P0, &[SAB_SUNEN_LUXA_EMBODIED])
        .build();
    let sab = bf(&s, P0, &SAB_SUNEN_LUXA_EMBODIED);
    for kw in [Keyword::Reach, Keyword::Trample, Keyword::Indestructible] {
        assert!(s.has_keyword(sab, kw));
    }
}

/// Sab-Sunen, Luxa Embodied: "At the beginning of your first main phase,
/// put a +1/+1 counter on Sab-Sunen. Then if it has an odd number of
/// counters on it, draw two cards."
#[test]
fn sab_sunen_grows_and_draws_two_when_the_count_is_odd() {
    // Draw step: 1 card, first main phase: the trigger.
    for (before, hand) in [(0u32, 3usize), (1, 1), (2, 3)] {
        let mut scenario = Scenario::new()
            .turn(2)
            .step(Step::Untap)
            .battlefield(P0, &[SAB_SUNEN_LUXA_EMBODIED])
            .unknown_library(P0, 8);
        if before > 0 {
            scenario = scenario.counters(
                P0,
                &SAB_SUNEN_LUXA_EMBODIED,
                CounterKind::PlusOnePlusOne,
                before,
            );
        }
        let s = scenario.build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        let sab = bf(&s, P0, &SAB_SUNEN_LUXA_EMBODIED);
        assert_eq!(counters(&s, sab), before + 1);
        assert_eq!(s.player(P0).hand.len(), hand, "from {before} counters");
    }
}

/// Sita Varma, Masked Racer: "Exhaust — {X}{G}{G}{U}: Put X +1/+1 counters
/// on Sita Varma. Then you may have the base power and toughness of each
/// other creature you control become equal to Sita Varma's power until end
/// of turn."
#[test]
fn sita_varma_puts_x_counters_and_may_set_the_others_base_power_and_toughness() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[SITA_VARMA_MASKED_RACER, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = position();
    let sita = bf(&s, P0, &SITA_VARMA_MASKED_RACER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, sita, "Exhaust");
    let a = resolve_top(&activate_x(&s, P0, sita, i, vec![], Payment::from_pool(), 2).unwrap());
    let a = option(&a, P0, 1);
    assert_eq!(counters(&a, sita), 2);
    // Sita is 4/5 now; the other creature you control becomes 4/4, the
    // opponent's is unchanged.
    assert_eq!((a.power(sita), a.toughness(sita)), (Some(4), Some(5)));
    assert_eq!((a.power(bear), a.toughness(bear)), (Some(4), Some(4)));
    assert_eq!((a.power(theirs), a.toughness(theirs)), (Some(2), Some(2)));
    // Declined: the counters only.
    let b = resolve_top(&activate_x(&s, P0, sita, i, vec![], Payment::from_pool(), 2).unwrap());
    let b = option(&b, P0, 0);
    assert_eq!(counters(&b, sita), 2);
    assert_eq!((b.power(bear), b.toughness(bear)), (Some(2), Some(2)));
    // X = 0 is allowed.
    let s = Scenario::new()
        .battlefield(P0, &[SITA_VARMA_MASKED_RACER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sita = bf(&s, P0, &SITA_VARMA_MASKED_RACER);
    let i = ability_index(&s, sita, "Exhaust");
    let s = resolve_top(&activate(&s, P0, sita, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, sita), 0);
}

/// Skyserpent Seeker: "Flying, deathtouch. Exhaust — {4}: Reveal cards from
/// the top of your library until you reveal two land cards. Put those land
/// cards onto the battlefield tapped and the rest on the bottom of your
/// library in a random order. Put a +1/+1 counter on this creature."
#[test]
fn skyserpent_seeker_puts_two_lands_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYSERPENT_SEEKER])
        .library(
            P0,
            &[BEAR_CUB, FOREST, GRIZZLY_BEARS, ISLAND, MOUNTAIN, PLAINS],
        )
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let seeker = bf(&s, P0, &SKYSERPENT_SEEKER);
    assert!(s.has_keyword(seeker, Keyword::Flying));
    assert!(s.has_keyword(seeker, Keyword::Deathtouch));
    let i = ability_index(&s, seeker, "Exhaust");
    let s = resolve_top(&activate(&s, P0, seeker, i, vec![], Payment::from_pool()).unwrap());
    let forest = bf(&s, P0, &FOREST);
    let island = bf(&s, P0, &ISLAND);
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.object(island).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert_eq!(counters(&s, seeker), 1);
    // The two nonland cards are on the bottom, the rest of the library on
    // top in order.
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 4);
    let is = |id: ObjectId, card: OracleId| s.object(id).unwrap().card.oracle_id == Some(card);
    assert!(is(lib[0], MOUNTAIN));
    assert!(is(lib[1], PLAINS));
    assert!(
        (is(lib[2], BEAR_CUB) && is(lib[3], GRIZZLY_BEARS))
            || (is(lib[2], GRIZZLY_BEARS) && is(lib[3], BEAR_CUB))
    );
}

/// Thundering Broodwagon: "When this Vehicle enters, destroy target nonland
/// permanent an opponent controls with mana value 4 or less."
#[test]
fn thundering_broodwagon_destroys_a_cheap_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERING_BROODWAGON])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SIEGE_WURM, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THUNDERING_BROODWAGON,
        vec![],
        Payment::from_pool(),
    ));
    for refused in [
        bf(&s, P1, &SIEGE_WURM),
        bf(&s, P1, &FOREST),
        bf(&s, P0, &BEAR_CUB),
    ] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(refused)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "mana value over 4, a land, or your own"
        );
    }
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Thundering Broodwagon: "Reach, menace. Crew 3. Cycling {2}."
#[test]
fn thundering_broodwagon_crews_three_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERING_BROODWAGON, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let wagon = bf(&s, P0, &THUNDERING_BROODWAGON);
    let bear = bf(&s, P0, &BEAR_CUB);
    let grizzly = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, wagon, "Crew");
    assert!(activate(&s, P0, wagon, i, vec![], crew_payment(&[bear])).is_err());
    let s = crew(&s, wagon, &[bear, grizzly]);
    assert_eq!((s.power(wagon), s.toughness(wagon)), (Some(6), Some(5)));
    assert!(s.has_keyword(wagon, Keyword::Reach));
    assert!(s.has_keyword(wagon, Keyword::Menace));
    let s = Scenario::new()
        .hand(P0, &[THUNDERING_BROODWAGON])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let wagon = s.find_in_hand(P0, &THUNDERING_BROODWAGON).unwrap();
    let i = ability_index(&s, wagon, "Cycling");
    let s = resolve_top(&activate(&s, P0, wagon, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &THUNDERING_BROODWAGON).is_some());
}

/// Veteran Beastrider: "At the beginning of your end step, untap each
/// creature you control."
#[test]
fn veteran_beastrider_untaps_your_creatures_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_BEASTRIDER])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert!(s.object(bear).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.object(theirs).unwrap().tapped, "not the opponent's");
}

/// Veteran Beastrider: "{2}{G}{W}: Creatures you control get +1/+1 until end
/// of turn."
#[test]
fn veteran_beastrider_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_BEASTRIDER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let rider = bf(&s, P0, &VETERAN_BEASTRIDER);
    let i = ability_index(&s, rider, "Creatures you control get +1/+1");
    let s = resolve_top(&activate(&s, P0, rider, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(4), Some(5)));
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(3));
    assert_eq!(s.power(bf(&s, P1, &GRIZZLY_BEARS)), Some(2));
}

/// Voyage Home: "Affinity for artifacts. You draw three cards and gain 3
/// life."
#[test]
fn voyage_home_costs_one_less_per_artifact_and_draws_three() {
    let position = |mana: u32| {
        Scenario::new()
            .hand(P0, &[VOYAGE_HOME])
            .battlefield(P0, &[CHROMATIC_SPHERE, GREAT_GILDED_BOAT])
            .battlefield(P1, &[CHROMATIC_SPHERE])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    // Two artifacts of yours: {3}{W}{U} (the opponent's doesn't count).
    assert!(try_cast(&position(2), P0, &VOYAGE_HOME, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &position(3),
        P0,
        &VOYAGE_HOME,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 23);
}

/// Winter, Cursed Rider: "Ward—Pay 2 life. Artifacts you control have
/// 'Ward—Pay 2 life.'"
#[test]
fn winter_and_your_artifacts_have_ward_pay_two_life() {
    let position = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[WINTER_CURSED_RIDER, BRIGHTGLASS_GEARHULK, BEAR_CUB])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    // The artifact creature is warded: the Bolt is countered when the life
    // isn't paid.
    let s = position();
    let gearhulk = bf(&s, P0, &BRIGHTGLASS_GEARHULK);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(gearhulk)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    let s = settle(&s);
    assert_eq!(s.object(gearhulk).unwrap().damage, 0, "countered by ward");
    // Winter itself is warded.
    let s = position();
    let winter = bf(&s, P0, &WINTER_CURSED_RIDER);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(winter)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    // A nonartifact creature isn't: the Bolt is the only thing on the stack.
    let s = position();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Winter, Cursed Rider: "Exhaust — {2}{U}{B}, {T}, Exile X artifact cards
/// from your graveyard: Each other nonartifact creature gets -X/-X until end
/// of turn."
#[test]
fn winter_shrinks_each_other_nonartifact_creature_by_the_cards_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[WINTER_CURSED_RIDER, BEAR_CUB, BRIGHTGLASS_GEARHULK])
        .battlefield(P1, &[GRIZZLY_BEARS, SIEGE_WURM])
        .graveyard(P0, &[CHROMATIC_SPHERE, GREAT_GILDED_BOAT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let winter = bf(&s, P0, &WINTER_CURSED_RIDER);
    let i = ability_index(&s, winter, "Exhaust");
    let exile = |cards: &[OracleId]| Payment {
        additional: cards
            .iter()
            .map(|c| AdditionalCost::Exile(s.find_in_graveyard(P0, c).unwrap()))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, winter, i, vec![], exile(&[FOREST])).is_err(),
        "a land isn't an artifact card"
    );
    let a = resolve_top(
        &activate(
            &s,
            P0,
            winter,
            i,
            vec![],
            exile(&[CHROMATIC_SPHERE, GREAT_GILDED_BOAT]),
        )
        .unwrap(),
    );
    // Both Bears (2/2) die; the artifact creature, the Wurm (5/5 becomes
    // 3/3) and Winter keep going.
    assert!(a.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(a.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let wurm = bf(&a, P1, &SIEGE_WURM);
    assert_eq!((a.power(wurm), a.toughness(wurm)), (Some(3), Some(3)));
    let gearhulk = bf(&a, P0, &BRIGHTGLASS_GEARHULK);
    assert_eq!(
        (a.power(gearhulk), a.toughness(gearhulk)),
        (Some(4), Some(4))
    );
    assert_eq!(a.power(winter), Some(3));
    assert!(a.object(winter).unwrap().tapped);
    // X = 0 is allowed too: nothing changes.
    let b = resolve_top(&activate(&s, P0, winter, i, vec![], exile(&[])).unwrap());
    assert!(b.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Kolodin, Triumph Caster: "Mounts and Vehicles you control have haste.
/// Whenever a Mount you control enters, it becomes saddled until end of
/// turn. Whenever a Vehicle you control enters, it becomes an artifact
/// creature until end of turn."
#[test]
fn kolodin_saddles_entering_mounts_and_animates_entering_vehicles() {
    let s = Scenario::new()
        .battlefield(P0, &[KOLODIN_TRIUMPH_CASTER])
        .hand(P0, &[GILDED_GHODA, GREAT_GILDED_BOAT])
        // The Boat's attack trigger draws a card.
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(&s, P0, &GILDED_GHODA, vec![], Payment::from_pool()));
    let ghoda = bf(&s, P0, &GILDED_GHODA);
    assert!(s.object(ghoda).unwrap().saddled);
    assert!(s.has_keyword(ghoda, Keyword::Haste));
    let s = settle(&cast(
        &s,
        P0,
        &GREAT_GILDED_BOAT,
        vec![],
        Payment::from_pool(),
    ));
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    assert!(s.is_creature(boat));
    assert!(s.has_keyword(boat, Keyword::Haste));
    // Both attack the turn they entered; the Mount attacks saddled.
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[ghoda, boat], P1);
    let s = settle(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.object(ghoda).unwrap().saddled);
    assert!(!s.is_creature(boat));
}

// ----- Speed, saddle and Pilot cards ---------------------------------------------

/// Saddles `mount` with `with` and runs to the declare attackers decision.
fn saddle_to_attackers(s: &GameState, mount: ObjectId, with: &[ObjectId]) -> GameState {
    let i = ability_index(s, mount, "Saddle");
    let s = resolve_top(&activate(s, P0, mount, i, vec![], crew_payment(with)).unwrap());
    assert!(s.object(mount).unwrap().saddled);
    to_attackers(&s)
}

/// Cloudspire Coordinator: "When this creature enters, scry 2."
#[test]
fn cloudspire_coordinator_scries_two_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDSPIRE_COORDINATOR])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSPIRE_COORDINATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Cloudspire Coordinator: "{T}: Create X 1/1 colorless Pilot creature
/// tokens, where X is the number of Mounts and/or Vehicles that entered the
/// battlefield under your control this turn."
#[test]
fn cloudspire_coordinator_makes_a_pilot_for_each_mount_or_vehicle_entered() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSPIRE_COORDINATOR, GRIZZLY_BEARS])
        .hand(P0, &[GREAT_GILDED_BOAT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let coordinator = bf(&s, P0, &CLOUDSPIRE_COORDINATOR);
    let i = ability_index(&s, coordinator, "Create X 1/1");
    // Nothing entered yet: X is 0.
    let none = resolve_top(&activate(&s, P0, coordinator, i, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&none, "Pilot Token"), 0);

    let s = resolve_top(&cast(
        &s,
        P0,
        &GREAT_GILDED_BOAT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&activate(&s, P0, coordinator, i, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, "Pilot Token"), 1);
}

/// Cloudspire Coordinator: "entered the battlefield under your control
/// this turn" is who controlled the Vehicle as it entered (rule 110.2), not
/// who controls it now: a Vehicle that entered under your control and was
/// then traded away still counts.
#[test]
fn cloudspire_coordinator_counts_what_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSPIRE_COORDINATOR])
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .hand(P0, &[GREAT_GILDED_BOAT, TRADE_THE_HELM])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let coordinator = bf(&s, P0, &CLOUDSPIRE_COORDINATOR);
    let sphere = bf(&s, P1, &CHROMATIC_SPHERE);
    let i = ability_index(&s, coordinator, "Create X 1/1");
    let s = resolve_top(&cast(
        &s,
        P0,
        &GREAT_GILDED_BOAT,
        vec![],
        Payment::from_pool(),
    ));
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRADE_THE_HELM,
        vec![Target::Object(boat), Target::Object(sphere)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(boat).unwrap().controller, P1);
    let s = resolve_top(&activate(&s, P0, coordinator, i, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, "Pilot Token"), 1);
}

/// Embalmed Ascendant: "When this creature enters, create a 2/2 black
/// Zombie creature token."
#[test]
fn embalmed_ascendant_starts_engines_and_makes_a_zombie() {
    let s = Scenario::new()
        .hand(P0, &[EMBALMED_ASCENDANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &EMBALMED_ASCENDANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).speed, Some(1));
    assert_eq!(tokens_named(&s, "Zombie Token"), 1);
}

/// Embalmed Ascendant: "Max speed — Whenever a creature you control dies,
/// each opponent loses 1 life and you gain 1 life."
#[test]
fn embalmed_ascendant_drains_when_your_creature_dies_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[EMBALMED_ASCENDANT, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .speed(P0, speed)
            .build()
    };
    let bolt = |s: &GameState, target: ObjectId| {
        settle(&resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![obj(target)],
            Payment::from_pool(),
        )))
    };
    let s = position(4);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = bolt(&s, bears);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));

    let s = position(3);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = bolt(&s, bears);
    assert_eq!(
        (s.player(P0).life, s.player(P1).life),
        (20, 20),
        "no max speed"
    );

    // An opponent's creature dying doesn't trigger it.
    let s = position(4);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = bolt(&s, theirs);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Far Fortune, End Boss: "Whenever you attack, Far Fortune deals 1 damage
/// to each opponent."
#[test]
fn far_fortune_pings_each_opponent_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[FAR_FORTUNE_END_BOSS])
        .build();
    let boss = bf(&s, P0, &FAR_FORTUNE_END_BOSS);
    let s = to_attackers(&s);
    let s = settle(&attack(&s, P0, &[boss], P1));
    assert_eq!(s.player(P1).life, 19);
}

/// Far Fortune, End Boss: "Max speed — If a source you control would deal
/// damage to an opponent or a permanent an opponent controls, it deals that
/// much damage plus 1 instead."
#[test]
fn far_fortune_adds_one_damage_to_opponents_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[FAR_FORTUNE_END_BOSS, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .speed(P0, speed)
            .build()
    };
    let bolt = |s: &GameState, target: Target| {
        settle(&resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![target],
            Payment::from_pool(),
        )))
    };
    let s = position(4);
    let s1 = bolt(&s, Target::Player(P1));
    assert_eq!(s1.player(P1).life, 16);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s2 = bolt(&s, obj(angel));
    assert!(s2.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "4 damage");
    // Your own permanents and you are not opponents.
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s3 = bolt(&s, Target::Player(P0));
    assert_eq!(s3.player(P0).life, 17);
    let s4 = bolt(&s, obj(bears));
    assert!(s4.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let s = position(3);
    let s1 = bolt(&s, Target::Player(P1));
    assert_eq!(s1.player(P1).life, 17);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s2 = bolt(&s, obj(angel));
    assert!(s2.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Gastal Thrillseeker: "When this creature enters, it deals 1 damage to
/// target opponent and you gain 1 life. Max speed — This creature has
/// deathtouch and haste."
#[test]
fn gastal_thrillseeker_pings_an_opponent_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[GASTAL_THRILLSEEKER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &GASTAL_THRILLSEEKER, vec![], Payment::from_pool());
    let s = settle(&resolve_top(&s));
    let s = trigger_targets(&s, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    // Start your engines! gave speed 1; the opponent losing life on your
    // turn raised it (702.179d).
    assert_eq!(s.player(P0).speed, Some(2));
}

#[test]
fn gastal_thrillseeker_has_deathtouch_and_haste_at_max_speed() {
    for (speed, has) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[GASTAL_THRILLSEEKER])
            .speed(P0, speed)
            .build();
        let id = bf(&s, P0, &GASTAL_THRILLSEEKER);
        assert_eq!(s.has_keyword(id, Keyword::Deathtouch), has, "speed {speed}");
        assert_eq!(s.has_keyword(id, Keyword::Haste), has, "speed {speed}");
    }
}

/// Lagorin, Soul of Alacria: "Whenever Lagorin attacks while saddled, put a
/// +1/+1 counter on each of up to two target Mounts and/or Vehicles."
#[test]
fn lagorin_puts_counters_on_mounts_and_vehicles_when_saddled() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LAGORIN_SOUL_OF_ALACRIA,
                GRIZZLY_BEARS,
                SKYBOX_FERRY,
                ALACRIAN_JAGUAR,
            ],
        )
        .build();
    let lagorin = bf(&s, P0, &LAGORIN_SOUL_OF_ALACRIA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let boat = bf(&s, P0, &SKYBOX_FERRY);
    let jaguar = bf(&s, P0, &ALACRIAN_JAGUAR);
    let s = saddle_to_attackers(&s, lagorin, &[bears]);
    let s = attack(&s, P0, &[lagorin], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a Mount or Vehicle"
    );
    let s = choose_targets(&s, P0, vec![obj(boat), obj(jaguar)]);
    let s = settle(&s);
    assert_eq!((counters(&s, boat), counters(&s, jaguar)), (1, 1));
    assert_eq!(counters(&s, lagorin), 0);

    // Not saddled: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[LAGORIN_SOUL_OF_ALACRIA])
        .build();
    let lagorin = bf(&s, P0, &LAGORIN_SOUL_OF_ALACRIA);
    let s = attack(&to_attackers(&s), P0, &[lagorin], P1);
    assert!(s.stack.is_empty());
}

/// Mendicant Core, Guidelight: "Mendicant Core's power is equal to the number
/// of artifacts you control."
#[test]
fn mendicant_core_counts_your_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[MENDICANT_CORE_GUIDELIGHT])
        .battlefield(P1, &[GREAT_GILDED_BOAT])
        .build();
    let core = bf(&s, P0, &MENDICANT_CORE_GUIDELIGHT);
    assert_eq!((s.power(core), s.toughness(core)), (Some(1), Some(3)));
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MENDICANT_CORE_GUIDELIGHT,
                GREAT_GILDED_BOAT,
                CHROMATIC_SPHERE,
            ],
        )
        .build();
    let core = bf(&s, P0, &MENDICANT_CORE_GUIDELIGHT);
    assert_eq!((s.power(core), s.toughness(core)), (Some(3), Some(3)));
}

/// Mendicant Core's copy says nothing about new targets (rule 707.10): a
/// copy of an artifact Aura spell enchants the same creature.
#[test]
fn mendicant_core_copy_keeps_the_originals_target() {
    let mut aura = CardDefinition::aura(
        OracleId::new("test-artifact-aura"),
        "Test Artifact Aura",
        "{0}",
        ObjectFilter::creature(),
    );
    aura.types.insert(0, CardType::Artifact);
    let s = Scenario::new()
        .battlefield(P0, &[MENDICANT_CORE_GUIDELIGHT, GRIZZLY_BEARS])
        .card_in_hand(P0, aura)
        .mana(P0, ManaType::Colorless, 1)
        .speed(P0, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Artifact Aura").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert!(s.pending.is_none(), "no new targets are offered");
    assert_eq!(s.stack.len(), 2, "the copy above the spell");
    assert_eq!(s.stack[1].targets, vec![Target::Object(bears)]);
}

/// Mendicant Core: "Max speed — Whenever you cast an artifact spell, you may
/// pay {1}. If you do, copy it."
#[test]
fn mendicant_core_copies_an_artifact_spell_for_one_at_max_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[MENDICANT_CORE_GUIDELIGHT])
            .hand(P0, &[CHROMATIC_SPHERE])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .speed(P0, speed)
            .build()
    };
    let spheres = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| {
                s.object(**id)
                    .is_some_and(|o| o.card.name == "Chromatic Sphere")
            })
            .count()
    };
    let s = cast(
        &position(4),
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger above the spell");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(spheres(&s), 2);

    // Declined.
    let s = cast(
        &position(4),
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(spheres(&s), 1);

    // No max speed: no trigger.
    let s = cast(
        &position(3),
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Samut, the Driving Force: "Other creatures you control get +X/+0, where X
/// is your speed."
#[test]
fn samut_pumps_other_creatures_by_your_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_THE_DRIVING_FORCE, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .speed(P0, 3)
        .build();
    let samut = bf(&s, P0, &SAMUT_THE_DRIVING_FORCE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(pt(&s, bears), (Some(5), Some(2)));
    assert_eq!(pt(&s, samut), (Some(4), Some(5)));
    assert_eq!(pt(&s, angel), (Some(4), Some(4)));
    for k in [Keyword::FirstStrike, Keyword::Vigilance, Keyword::Haste] {
        assert!(s.has_keyword(samut, k));
    }
}

/// Samut, the Driving Force: "Noncreature spells you cast cost {X} less to
/// cast, where X is your speed."
#[test]
fn samut_makes_noncreature_spells_cheaper_by_your_speed() {
    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[SAMUT_THE_DRIVING_FORCE])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[ABRADE, BEAR_CUB])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .speed(P0, speed)
            .build()
    };
    // Abrade costs {1}{R}: one less with speed 1.
    let s = position(1);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(try_cast_modal(&s, &ABRADE, vec![obj(angel)], 0, Payment::from_pool()).is_ok());
    // A creature spell isn't discounted (Bear Cub is {1}{G}).
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_THE_DRIVING_FORCE])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .speed(P0, 3)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

fn try_cast_modal(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(payment)
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Zahur, Glory's Past: "Sacrifice another creature: Surveil 1. Activate
/// only once each turn."
#[test]
fn zahur_sacrifices_another_creature_to_surveil_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ZAHUR_GLORYS_PAST, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let zahur = bf(&s, P0, &ZAHUR_GLORYS_PAST);
    let bears: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id == Some(GRIZZLY_BEARS))
        })
        .collect();
    let i = ability_index(&s, zahur, "Surveil 1");
    let sacrifice = |victim: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, zahur, i, vec![], sacrifice(zahur)).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, zahur, i, vec![], sacrifice(bears[0])).unwrap());
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        activate(&s, P0, zahur, i, vec![], sacrifice(bears[1])).is_err(),
        "once each turn"
    );
    assert_eq!(tokens_named(&s, "Zombie Token"), 0, "no max speed");
}

/// Zahur, Glory's Past: "Max speed — Whenever a nontoken creature you
/// control dies, create a tapped 2/2 black Zombie creature token."
#[test]
fn zahur_makes_a_tapped_zombie_when_a_nontoken_creature_dies_at_max_speed() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[ZAHUR_GLORYS_PAST, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .speed(P0, 4)
            .build()
    };
    let s = position();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    )));
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert!(s.object(zombie).unwrap().tapped);

    // An opponent's creature doesn't count.
    let s = position();
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(theirs)],
        Payment::from_pool(),
    )));
    assert_eq!(tokens_named(&s, "Zombie Token"), 0);
}

/// Rangers' Aetherhive: "Vigilance. Whenever you activate an exhaust
/// ability, create a 1/1 colorless Thopter artifact creature token with
/// flying. Crew 1."
#[test]
fn rangers_aetherhive_makes_a_thopter_when_you_activate_exhaust() {
    let s = Scenario::new()
        .battlefield(P0, &[RANGERS_AETHERHIVE, GREENBELT_GUARDIAN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let hive = bf(&s, P0, &RANGERS_AETHERHIVE);
    let guardian = bf(&s, P0, &GREENBELT_GUARDIAN);
    assert_eq!(pt(&s, hive), (Some(3), Some(5)));
    assert!(s.has_keyword(hive, Keyword::Vigilance));
    let j = ability_index(&s, guardian, "Exhaust");
    let s = settle(&activate(&s, P0, guardian, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, "Thopter Token"), 1);
    assert_eq!(counters(&s, guardian), 3);
}

#[test]
fn rangers_aetherhive_ignores_other_abilities_and_opponents_exhaust() {
    let s = Scenario::new()
        .battlefield(P0, &[RANGERS_AETHERHIVE, GREENBELT_GUARDIAN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let guardian = bf(&s, P0, &GREENBELT_GUARDIAN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, guardian, "gains trample");
    let s = settle(&activate(&s, P0, guardian, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, "Thopter Token"), 0);

    let s = Scenario::new()
        .battlefield(P0, &[RANGERS_AETHERHIVE])
        .battlefield(P1, &[GREENBELT_GUARDIAN])
        .active_player(P1)
        .mana(P1, ManaType::Green, 4)
        .build();
    let guardian = bf(&s, P1, &GREENBELT_GUARDIAN);
    let j = ability_index(&s, guardian, "Exhaust");
    let s = settle(&activate(&s, P1, guardian, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, "Thopter Token"), 0);
}
